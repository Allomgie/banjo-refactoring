//! Area 51's gate (TU `ch/area51gate.c`, overlay `charea51gate`, 6 functions): the electrified
//! gate of the Space Zone; touching it shocks the player unless protected, an explosion blows
//! it up and sets a flag.
//!
//! | Original | Rust |
//! |---|---|
//! | `func_8080000C_charea51gate` | [`first_update`] |
//! | `func_80800054_charea51gate` | [`update`] |
//! | `func_808000A0_charea51gate` | [`on_message`] |
//! | `func_80800228_charea51gate` | `blow_up` (private) |
//! | `charea51gate_entrypoint_0` | [`info`], [`entry`] |
//!
//! # Equivalence decisions
//!
//! - **\[D\] The first update** has no `return` in the C; its value is unused.
//! - **\[D\] The hit's second marker:** `func_800F79DC` is given the contact's marker as a fourth
//!   argument next to the gate's own; the port's hit source names the gate's marker only.
//! - **\[D\] The services.** One method per callee that leaves the content
//!   ([`Area51GateServices`]).

use crate::interactables::electric_fence::{FieldBox, store_box};
use crate::interactables::kind_data;
use crate::kind::{ActorInfo, KindEntry, local_mut};
use crate::state::ContentWorld;
use bt_core::math::vec3::Vec3;
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::deferred::word_marker;
use bt_game_core::actors::framework::kind::{ActorHook, ActorId, MessageHook};
use bt_game_core::actors::framework::kit::audio::SoundDesc;
use bt_game_core::actors::framework::markers::{prop_position, prop_position_f32, set_draw_layer};
use bt_game_core::actors::framework::messages::{Message, ReplyRef};
use bt_game_core::actors::framework::world::ActorWorld;
use bt_game_core::actors::player::state_machine::HitSource;
use bt_game_core::actors::player::{PlayerSlot, TransformationMask};
use bt_game_core::subsystems::effects::exploder::kind::ExploderOptions;
use bt_game_core::subsystems::progress::GameFlag;
use bt_game_core::world::scene::DrawLayer;

/// The gate's actor id.
pub const AREA51_GATE: ActorId = ActorId(0x342);
/// The overlay `charea51gate`'s place in the overlay table and where the descriptor lies in it
/// (`D_80800290_charea51gate`).
const OVERLAY: u16 = 250;
const DESCRIPTOR: u32 = 0x8080_0290;

/// The flag that says the gate is blown up.
const BLOWN_UP: GameFlag = GameFlag(0xA7);
/// How likely a frame an arc crackles in.
const ARC_CHANCE: f32 = 0.15;
/// The forms the gate does not hit: the ones the mask 0x8000 names.
const IMMUNE: TransformationMask = TransformationMask(0x8000);
/// The kind of hit the gate deals, and the mask of frames (every fourth) a protected player is
/// still shocked on.
const HIT_KIND: i32 = 5;
const SHOCK_FRAMES: i32 = 3;
/// The depth the box of the gate gets in its model's z, and the layer the gate is a target of.
const THICKNESS: f32 = 40.0;
const TARGET_LAYER: DrawLayer = DrawLayer(2);
/// What the explosion makes of the gate's pieces: the options and the radius.
const EXPLOSION: ExploderOptions = ExploderOptions::SHAKE;
const PIECE_RADIUS: i32 = 0x3C;

/// The gate's ROM content.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Area51GateData {
    /// `D_808002D8_charea51gate`: the sound of the blow-up.
    pub blow_up_sound: SoundDesc,
}

/// What the gate asks of the game outside the content, one method per original callee that
/// leaves it (D-W5-41).
pub trait Area51GateServices: ActorWorld + ContentWorld {
    /// `func_80104004`: the corners of the model's box at the actor's scale
    /// (`metrics::scaled_model_bounds`; bound `ResourceWorld`).
    fn scaled_model_bounds(&mut self, actor: ActorIndex) -> Option<(Vec3, Vec3)>;

    /// `func_800DC298`: true with a probability (`Rng::chance`).
    fn chance(&mut self, probability: f32) -> bool;

    /// `chelectricfence_entrypoint_2`: a spark arc between two points of a box
    /// (`electric_sparks::electric_arc`; bound `ElectricSparkBounds`).
    fn electric_arc(&mut self, actor: ActorIndex, box_min: &Vec3, box_max: &Vec3);

    /// `chelectricfence_entrypoint_1`: the zap at a position (`electric_sparks::electric_zap`;
    /// bound `ElectricSparkBounds`).
    fn electric_zap(&mut self, actor: ActorIndex, position: &Vec3);

    /// `func_800F64A4`: whether the player's form is one of a mask's
    /// (`PlayerWorld::has_transformation_in`).
    fn has_transformation_in(&mut self, player: PlayerSlot, forms: TransformationMask) -> bool;

    /// `func_800F79DC`: a hit of a kind on a player (`StateMachineWorld::hit`).
    fn hit(&mut self, player: PlayerSlot, kind: i32, from: HitSource<'_>) -> bool;

    /// `func_8001210C`: the frame counter masked (`FrameCounter::masked`).
    fn frame_masked(&mut self, mask: i32) -> i32;

    /// `chexploder_entrypoint_4`: an explosion at a position of halfwords
    /// (`exploder::explode_at`; bound `ExploderBounds`).
    fn explode_at(
        &mut self,
        source: ActorIndex,
        position: &bt_core::math::vec3::ShortVec3,
        options: ExploderOptions,
    );

    /// `chexploder_entrypoint_12`: sets the radius of the pieces' collision sphere
    /// (`exploder::set_exploder_radius`; bound `ExploderBounds`).
    fn set_exploder_radius(&mut self, actor: ActorIndex, radius: i32);

    /// `_subaddieaudioquick_entrypoint_2`: plays a one-shot sound of the actor
    /// (`audio::play_one_shot`; bound `ActorWorld + SoundWorld`).
    fn play_one_shot(&mut self, actor: ActorIndex, position: Option<&Vec3>, sound: SoundDesc);

    /// `func_800DA544`: sets a progress flag.
    fn set_flag(&mut self, flag: GameFlag);

    /// `func_800F54E4`: the main player (`PartyWorld::main_player`).
    fn main_player(&mut self) -> PlayerSlot;

    /// `func_800F6438`: the word that says whether the slot holds a player in play
    /// (`queries::is_present`; bound `PlayersState`).
    fn is_present(&mut self, player: PlayerSlot) -> i32;
}

/// The gate's entry for the registry.
pub fn entry<W: Area51GateServices>() -> KindEntry<W> {
    KindEntry {
        data: kind_data(OVERLAY, DESCRIPTOR),
        info: info::<W>,
    }
}

/// The kinds of this module with their actor ids.
pub fn area51_gate_kinds<W: Area51GateServices>() -> Vec<(ActorId, KindEntry<W>)> {
    vec![(AREA51_GATE, entry::<W>())]
}

/// The gate's descriptor: the hooks of this module.
#[doc(alias = "charea51gate_entrypoint_0")]
pub fn info<W: Area51GateServices>() -> ActorInfo<W> {
    ActorInfo {
        update: Some(update::<W> as ActorHook<W>),
        first_update: Some(first_update::<W> as ActorHook<W>),
        on_message: Some(on_message::<W> as MessageHook<W>),
        ..ActorInfo::default()
    }
}

/// The first update: the box of the model is kept, its far side as deep as the near one plus 40;
/// the gate is a target of the second layer.
#[doc(alias = "func_8080000C_charea51gate")]
pub fn first_update<W: Area51GateServices>(world: &mut W, actor: ActorIndex) {
    let bounds = world.scaled_model_bounds(actor);
    store_box(world, actor, bounds);
    let field = local_mut::<W, FieldBox>(world, actor);
    field.high.z = field.low.z + THICKNESS;
    set_draw_layer(world.framework_mut(), actor, TARGET_LAYER);
}

/// A frame: in view, now and then an arc crackles over the gate's box.
#[doc(alias = "func_80800054_charea51gate")]
pub fn update<W: Area51GateServices>(world: &mut W, actor: ActorIndex) {
    if world.actors().get(actor).activity.drawn_this_frame() && world.chance(ARC_CHANCE) {
        let field = local_mut::<W, FieldBox>(world, actor).clone();
        world.electric_arc(actor, &field.low, &field.high);
    }
}

/// The messages: a touch shocks the player (a hit for a player that is not immune; a protected
/// one is shocked on every fourth frame only) and answers 1; a shot explodes at the shot's
/// prop; the explosion of the exploder blows the gate up; the activation makes the gate heed
/// the hit source 1 for a player in play who is not immune, and ignore it otherwise; they all
/// answer 1, the others 0.
#[doc(alias = "func_808000A0_charea51gate")]
pub fn on_message<W: Area51GateServices>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    argument: i32,
) -> i32 {
    match message {
        Message::TOUCHED => {
            let contact = word_marker(argument as u32).expect("a touch has a marker");
            let position = prop_position_f32(world, contact);
            let mut shock = true;
            let marker = world.markers().get(contact);
            if marker.packed.kind() == 0 {
                let player = marker.player();
                if !world.has_transformation_in(player, IMMUNE) {
                    let own = world.actors().get(actor).marker;
                    world.hit(player, HIT_KIND, HitSource::Marker(own));
                } else {
                    shock = world.frame_masked(SHOCK_FRAMES) == 0;
                }
            }
            if shock {
                world.electric_zap(actor, &position);
            }
            return 1;
        }
        Message::SHOT => {
            let attacker = word_marker(argument as u32).expect("a shot has an attacker");
            let position = prop_position(world, attacker);
            world.explode_at(actor, &position, EXPLOSION);
        }
        Message::EXPLODED => blow_up(world, actor),
        Message::ACTIVATED => {
            let main = world.main_player();
            // The original asks for the main player a second time for the transformation.
            let protected = world.is_present(main) != 0 && {
                let main = world.main_player();
                !world.has_transformation_in(main, IMMUNE)
            };
            let lifecycle = &mut world.actors_mut().get_mut(actor).lifecycle;
            if protected {
                lifecycle.heed_hit_sources(1);
            } else {
                lifecycle.ignore_hit_sources(1);
            }
        }
        _ => return 0,
    }
    1
}

/// The blow-up: the pieces of the exploder in the reply register get their radius, the blow-up
/// sound plays, the gate is removed and its flag is set.
#[doc(alias = "func_80800228_charea51gate")]
fn blow_up<W: Area51GateServices>(world: &mut W, actor: ActorIndex) {
    let Some(ReplyRef::Marker(marker)) = world.replies().pointer() else {
        panic!("the gate's exploder: the reply register holds no marker");
    };
    let exploder = world.actors().of_marker(world.markers(), marker);
    world.set_exploder_radius(exploder, PIECE_RADIUS);
    let position = world.actors().get(actor).position;
    let sound = world.content().interactables.area51_gate.blow_up_sound;
    world.play_one_shot(actor, Some(&position), sound);
    world.framework_mut().mark_for_deletion(actor);
    world.set_flag(BLOWN_UP);
}
