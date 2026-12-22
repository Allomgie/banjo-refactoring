//! The electric fence (TU `ch/electricfence.c`, overlay `chelectricfence`, 5 functions): crackles
//! with random spark arcs and shocks the player on contact. Its zap and arc
//! (`chelectricfence_entrypoint_1`, `_2`) are the effects' own and live in
//! [`electric_sparks`](bt_game_core::subsystems::effects::electric_sparks).
//!
//! | Original | Rust |
//! |---|---|
//! | `func_8080000C_chelectricfence` | [`first_update`] |
//! | `func_80800060_chelectricfence` | [`update`] |
//! | `func_8080010C_chelectricfence` | [`on_message`] |
//! | `chelectricfence_entrypoint_0` | [`info`], [`entry`] |
//!
//! # Equivalence decisions
//!
//! - **\[D\] The first update** has no `return` in the C; its value is unused.
//! - **\[D\] The strike's empty test:** the contact kind is tested with an empty body; nothing
//!   follows from it.
//! - **\[D\] The services.** One method per callee that leaves the content
//!   ([`ElectricFenceServices`]).

use crate::interactables::kind_data;
use crate::kind::{ActorInfo, KindEntry, KindState, local_mut};
use crate::state::ContentWorld;
use bt_core::math::vec3::Vec3;
use bt_game_core::actors::framework::MarkerId;
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::deferred::word_marker;
use bt_game_core::actors::framework::kind::{ActorHook, ActorId, MessageHook};
use bt_game_core::actors::framework::kit::audio::SoundDesc;
use bt_game_core::actors::framework::markers::{clear_prop_flag, set_collidable};
use bt_game_core::actors::framework::messages::Message;
use bt_game_core::actors::framework::world::ActorWorld;
use bt_game_core::actors::player::{PlayerSlot, TransformationMask};
use bt_game_core::world::manager::MapId;

/// The fence's actor id.
pub const ELECTRIC_FENCE: ActorId = ActorId(0x3D3);
/// The overlay `chelectricfence`'s place in the overlay table and where the descriptor lies in it
/// (`D_808004C0_chelectricfence`).
const OVERLAY: u16 = 301;
const DESCRIPTOR: u32 = 0x8080_04C0;

/// The map in which the fence is off (the Saucer of Peril).
const SAUCER_OF_PERIL: MapId = MapId(0x124);
/// The state in which the fence hums (the state of the territory bits).
const HUMMING: u32 = 1;
/// How likely a frame an arc crackles in.
const ARC_CHANCE: f32 = 0.2;
/// How long the fence is off after a strike (seconds).
const STUN: f32 = 0.2;
/// The forms the fence does not shock: the ones the mask 0x8000 names.
const IMMUNE: TransformationMask = TransformationMask(0x8000);

/// The fence's ROM content.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ElectricFenceData {
    /// `D_80800508_chelectricfence`: the fence's loop sound.
    pub loop_sound: SoundDesc,
}

/// The local block of the fence and of the gate: the box of the model, scaled (words 0 to 2 and 4
/// to 6; word 3 is not used).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FieldBox {
    /// Words 0 to 2: the lowest corner.
    pub low: Vec3,
    /// Words 4 to 6: the highest corner.
    pub high: Vec3,
}

impl KindState for FieldBox {}

/// What the fence asks of the game outside the content, one method per original callee that
/// leaves it (D-W5-41).
pub trait ElectricFenceServices: ActorWorld + ContentWorld {
    /// `func_800EA05C`: the current map (`WorldManager::current_map`).
    fn current_map(&mut self) -> MapId;

    /// `func_80104004`: the corners of the model's box at the actor's scale
    /// (`metrics::scaled_model_bounds`; bound `ResourceWorld`).
    fn scaled_model_bounds(&mut self, actor: ActorIndex) -> Option<(Vec3, Vec3)>;

    /// `func_800D9078`: counts a timer down by the frame's time; whether it reached zero
    /// (`FrameTime::step_timer`).
    fn step_timer(&mut self, timer: &mut f32) -> bool;

    /// `_subaddieaudioloop_entrypoint_5`: updates the actor's loop sound, stopped out of range
    /// (`audio::update_loop_sound_in_range`; bound
    /// `ActorWorld + SoundWorld + PlayerWorld + CutsceneWorld + ViewWorld`).
    fn update_loop_sound_in_range(
        &mut self,
        actor: ActorIndex,
        position: &Vec3,
        enable: bool,
        range: Option<i32>,
        sound: SoundDesc,
    );

    /// `func_800DC298`: true with a probability (`Rng::chance`).
    fn chance(&mut self, probability: f32) -> bool;

    /// `chelectricfence_entrypoint_2`: a spark arc between two points of a box
    /// (`electric_sparks::electric_arc`; bound `ElectricSparkBounds`).
    fn electric_arc(&mut self, actor: ActorIndex, box_min: &Vec3, box_max: &Vec3);

    /// `chelectricfence_entrypoint_1`: the zap at a position (`electric_sparks::electric_zap`;
    /// bound `ElectricSparkBounds`).
    fn electric_zap(&mut self, actor: ActorIndex, position: &Vec3);

    /// `func_800EC75C`: the radius and the centre of a marker's sphere (`markers::bounds`; bound
    /// `ActorWorld + ModelWorld`).
    fn bounds(&mut self, marker: MarkerId) -> (f32, Vec3);

    /// `func_800F54E4`: the main player (`PartyWorld::main_player`).
    fn main_player(&mut self) -> PlayerSlot;

    /// `func_800F6438`: the word that says whether the slot holds a player in play
    /// (`queries::is_present`; bound `PlayersState`).
    fn is_present(&mut self, player: PlayerSlot) -> i32;

    /// `func_800F64A4`: whether the player's form is one of a mask's
    /// (`PlayerWorld::has_transformation_in`).
    fn has_transformation_in(&mut self, player: PlayerSlot, forms: TransformationMask) -> bool;
}

/// The fence's entry for the registry.
pub fn entry<W: ElectricFenceServices>() -> KindEntry<W> {
    KindEntry {
        data: kind_data(OVERLAY, DESCRIPTOR),
        info: info::<W>,
    }
}

/// The kinds of this module with their actor ids.
pub fn electric_fence_kinds<W: ElectricFenceServices>() -> Vec<(ActorId, KindEntry<W>)> {
    vec![(ELECTRIC_FENCE, entry::<W>())]
}

/// The fence's descriptor: the hooks of this module.
#[doc(alias = "chelectricfence_entrypoint_0")]
pub fn info<W: ElectricFenceServices>() -> ActorInfo<W> {
    ActorInfo {
        update: Some(update::<W> as ActorHook<W>),
        first_update: Some(first_update::<W> as ActorHook<W>),
        on_message: Some(on_message::<W> as MessageHook<W>),
        ..ActorInfo::default()
    }
}

/// The first update: in the Saucer of Peril the fence is off (not solid, not collidable); the
/// box of its model is kept.
#[doc(alias = "func_8080000C_chelectricfence")]
pub fn first_update<W: ElectricFenceServices>(world: &mut W, actor: ActorIndex) {
    if world.current_map() == SAUCER_OF_PERIL {
        clear_prop_flag(world, actor);
        set_collidable(world, actor, false);
    }
    let bounds = world.scaled_model_bounds(actor);
    store_box(world, actor, bounds);
}

/// Keeps the box of the actor's model, scaled, in the local block; a model without one leaves
/// it as it is.
pub fn store_box<W: ActorWorld>(world: &mut W, actor: ActorIndex, bounds: Option<(Vec3, Vec3)>) {
    if let Some((low, high)) = bounds {
        let field = local_mut::<W, FieldBox>(world, actor);
        field.low = low;
        field.high = high;
    }
}

/// A frame: the timer of a struck fence counts down and the fence is collidable again when it
/// ends; the loop sound hums while the fence is in its first state; then, on a frame the
/// fence is in view, now and then an arc crackles.
#[doc(alias = "func_80800060_chelectricfence")]
pub fn update<W: ElectricFenceServices>(world: &mut W, actor: ActorIndex) {
    let mut timer = world.actors().get(actor).timer;
    let ended = world.step_timer(&mut timer);
    world.actors_mut().get_mut(actor).timer = timer;
    if ended {
        set_collidable(world, actor, true);
    }
    let (position, humming, in_view) = {
        let this = world.actors().get(actor);
        (
            this.position,
            this.territory.kind_state() == HUMMING,
            this.activity.drawn_this_frame(),
        )
    };
    let sound = world.content().interactables.electric_fence.loop_sound;
    world.update_loop_sound_in_range(actor, &position, humming, None, sound);
    if humming && in_view && world.chance(ARC_CHANCE) {
        let field = local_mut::<W, FieldBox>(world, actor).clone();
        world.electric_arc(actor, &field.low, &field.high);
    }
}

/// The messages: a strike zaps at the contact, turns the fence off for a moment, and answers 1;
/// the activation makes the fence collidable for a player in play who is not immune, and
/// answers 1; the others answer 0.
#[doc(alias = "func_8080010C_chelectricfence")]
pub fn on_message<W: ElectricFenceServices>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    argument: i32,
) -> i32 {
    match message {
        Message::STRUCK => {
            let contact = word_marker(argument as u32).expect("a strike has a marker");
            let (_, position) = world.bounds(contact);
            world.electric_zap(actor, &position);
            world.actors_mut().get_mut(actor).timer = STUN;
            set_collidable(world, actor, false);
        }
        Message::ACTIVATED => {
            let main = world.main_player();
            // The original asks for the main player a second time for the transformation.
            let collidable = world.is_present(main) != 0 && {
                let main = world.main_player();
                !world.has_transformation_in(main, IMMUNE)
            };
            set_collidable(world, actor, collidable);
        }
        _ => return 0,
    }
    1
}
