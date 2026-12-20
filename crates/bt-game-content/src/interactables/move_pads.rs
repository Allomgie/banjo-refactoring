//! The move pads of Isle o' Hags: the Shock Spring pad and the Flight pad (TU `ch/shockjump.c`,
//! overlay `chshockjump`, 7 functions). Standing on a pad sends the player the interrupt of the
//! move; the pad glows while the move is learned and the player is Banjo-Kazooie or Kazooie; a
//! pad that is hit by an exploder takes its pieces' speed and gravity from the pad and can be
//! shattered by Hell Ter Skelter.
//!
//! | Original | Rust |
//! |---|---|
//! | `chshockjump_entrypoint_0` | [`shock_spring_info`] |
//! | `chshockjump_entrypoint_1` | [`flight_info`] |
//! | `chshockjump_entrypoint_2` | [`shatter`] |
//! | `func_80800018_chshockjump` | [`shock_spring_on_message`] |
//! | `func_808000AC_chshockjump` | [`flight_on_message`] |
//! | `func_80800148_chshockjump` | [`draw`] |
//! | `func_80800228_chshockjump` | [`first_update`] |
//!
//! # Equivalence decisions
//!
//! - **\[D\] The reply of the exploder.** The original passes its message's argument to
//!   `func_80101080`, which takes none; the exploder is the marker the reply register names
//!   (`MessageReplies::pointer`).
//! - **\[D\] The shatter's pad.** `chshockjump_entrypoint_2` declares no parameter and reads the
//!   pad from its first argument register: [`shatter`] takes the pad's marker.
//! - **\[O9\]** The approached alpha is truncated to a whole number before it is stored.
//! - **The standard slots.** The descriptor's other slots hold the framework's functions
//!   (`func_80102EC0`, `func_80105834`, `func_80108ED0`, `func_80107C2C`); the kind sets only its
//!   own hooks, as the other kinds of the content do.

use crate::interactables::kind_data;
use crate::kind::{ActorInfo, KindEntry, KindState, local_mut};
use bt_core::math::scalar::approach;
use bt_core::math::vec3::Vec3;
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::kind::ActorId;
use bt_game_core::actors::framework::markers::{MarkerId, replace_prop_flag};
use bt_game_core::actors::framework::messages::{Message, ReplyRef};
use bt_game_core::actors::framework::world::ActorWorld;
use bt_game_core::actors::player::{
    AbilityId, InterruptId, InterruptReply, PlayerSlot, TransformationMask,
};
use bt_game_core::subsystems::effects::exploder::kind::ExploderOptions;
use bt_game_core::subsystems::progress::GameFlag;
use bt_render::gfx::display_list::DisplayList;

/// The overlay `chshockjump`'s place in the overlay table.
const OVERLAY: u16 = 174;
/// Where the descriptors lie: `D_808002B0_chshockjump` and `D_808002F8_chshockjump`.
const SHOCK_SPRING_DESCRIPTOR: u32 = 0x8080_02B0;
const FLIGHT_DESCRIPTOR: u32 = 0x8080_02F8;
/// The actor ids the kinds are registered under.
const SHOCK_SPRING: ActorId = ActorId(0x210);
const FLIGHT: ActorId = ActorId(0x234);

/// The pieces' speed and gravity of a shattered pad: the ranges the exploder takes.
const PIECE_SPEED: (f32, f32) = (400.0, 600.0);
const PIECE_GRAVITY: (f32, f32) = (-600.0, -400.0);
/// The interrupts the pads send the player that stands on them.
const SHOCK_SPRING_INTERRUPT: InterruptId = InterruptId(0x49);
const FLIGHT_INTERRUPT: InterruptId = InterruptId(0x4A);
/// The model the shattered pad breaks into pieces of, and what the shattering does with the pad
/// (the pad is detached and removed).
const PAD_MODEL: i32 = 0x756;
const SHATTER_OPTIONS: ExploderOptions = ExploderOptions(0xC);
/// The alphas the pad fades to while the move is learned and while it is not, and the step.
const GLOW_ALPHA: f32 = 255.0;
const DIM_ALPHA: f32 = 90.0;
const ALPHA_STEP: f32 = 5.0;
/// Banjo-Kazooie or Kazooie: the forms that can use the pads.
const PAD_FORMS: TransformationMask = TransformationMask::PAIR_OR_KAZOOIE;
/// The flag that keeps the pad's prop solid.
const SOLID_FLAG: GameFlag = GameFlag(0x661);
/// The placement value that is a pad on a section's ground.
const GROUND_VARIANT: u32 = 0x33;
/// What the message hooks answer.
const HANDLED: i32 = 1;
const UNKNOWN: i32 = 0;

/// The pad's local block: the map section it stands on (word 4; -1 for none).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct MovePad {
    /// The section of the map the pad stands on.
    pub section: i32,
}

impl KindState for MovePad {}

/// What the move pads ask of the world besides the actors, one method per original callee that
/// leaves the content. Each takes the signature of the port item it stands for.
pub trait MovePadsServices {
    /// `func_800DA298` (`Progress::get`): whether a game flag is set.
    fn flag_is_set(&mut self, flag: GameFlag) -> bool;
    /// `func_800C6E38` (`Progress::ability_learned`): whether an ability is learned.
    fn ability_learned(&mut self, ability: AbilityId) -> bool;
    /// `func_800F54E4` (`Roster::main`): the main player.
    fn main_player(&mut self) -> PlayerSlot;
    /// `func_800F64A4` (`has_transformation_in`): whether the player is one of the forms.
    fn has_transformation_in(&mut self, player: PlayerSlot, forms: TransformationMask) -> bool;
    /// `func_800F7B9C` (`send_interrupt`): sends a player an interrupt.
    fn send_interrupt(&mut self, player: PlayerSlot, interrupt: InterruptId) -> InterruptReply;
    /// `_subaddiesect_entrypoint_1` (`section_of`): the map section that holds the actor.
    fn section_of(&mut self, actor: ActorIndex) -> i32;
    /// `func_80102E08` (`align_to_floor`): puts the actor on the floor under it.
    fn align_to_floor(&mut self, actor: ActorIndex) -> bool;
    /// `_subaddiesect_entrypoint_2` (`probe_section_floor`): casts to the floor of a section.
    fn probe_section_floor(&mut self, actor: ActorIndex, section: i32, snap_to_floor: bool)
    -> bool;
    /// `_chexploder_entrypoint_6` (`set_exploder_speed`).
    fn set_exploder_speed(&mut self, actor: ActorIndex, min: f32, max: f32);
    /// `_chexploder_entrypoint_7` (`set_exploder_gravity`).
    fn set_exploder_gravity(&mut self, actor: ActorIndex, min: f32, max: f32);
    /// `_chexploder_entrypoint_5` (`explode_model`): starts the explosion of a model.
    fn explode_model(
        &mut self,
        source: Option<ActorIndex>,
        model: i32,
        position: &Vec3,
        yaw: f32,
        scale: f32,
        options: ExploderOptions,
    );
    /// `_subaddieaudioquick_entrypoint_2` (`play_one_shot`) with the shattering's sound
    /// (`D_80800340_chshockjump`, ROM content): plays it at a position.
    fn play_shatter_sound(&mut self, actor: ActorIndex, position: &Vec3);
    /// `func_80101870` (`set_standard_draw`): the standard draw of an actor.
    fn standard_draw(&mut self, actor: ActorIndex, list: &mut DisplayList);
}

/// What the move pads' functions need of the world.
pub trait MovePadsBounds: ActorWorld + MovePadsServices {}

impl<W> MovePadsBounds for W where W: ActorWorld + MovePadsServices {}

/// The descriptor of the Shock Spring pad (`chshockjump_entrypoint_0`).
#[doc(alias = "chshockjump_entrypoint_0")]
pub fn shock_spring_info<W: MovePadsBounds>() -> ActorInfo<W> {
    ActorInfo {
        draw: Some(draw::<W>),
        first_update: Some(first_update::<W>),
        on_message: Some(shock_spring_on_message::<W>),
        ..ActorInfo::default()
    }
}

/// The descriptor of the Flight pad (`chshockjump_entrypoint_1`).
#[doc(alias = "chshockjump_entrypoint_1")]
pub fn flight_info<W: MovePadsBounds>() -> ActorInfo<W> {
    ActorInfo {
        draw: Some(draw::<W>),
        first_update: Some(first_update::<W>),
        on_message: Some(flight_on_message::<W>),
        ..ActorInfo::default()
    }
}

/// The kinds of the module with the actor id each is registered under.
pub fn move_pads_kinds<W: MovePadsBounds>() -> Vec<(ActorId, KindEntry<W>)> {
    vec![
        (
            SHOCK_SPRING,
            KindEntry {
                data: kind_data(OVERLAY, SHOCK_SPRING_DESCRIPTOR),
                info: shock_spring_info::<W>,
            },
        ),
        (
            FLIGHT,
            KindEntry {
                data: kind_data(OVERLAY, FLIGHT_DESCRIPTOR),
                info: flight_info::<W>,
            },
        ),
    ]
}

/// The actor the message in flight names as its exploder: the marker in the reply register.
///
/// # Panics
///
/// If the reply register holds no marker.
fn exploder_of_reply<W: ActorWorld>(world: &W) -> ActorIndex {
    let Some(ReplyRef::Marker(marker)) = world.replies().pointer() else {
        panic!("the move pad's exploder: the reply register holds no marker");
    };
    world.actors().of_marker(world.markers(), marker)
}

/// The Shock Spring pad's messages: an exploder that hit it takes the pieces' speed and gravity,
/// and the player that stands on it is sent the interrupt of the move.
#[doc(alias = "func_80800018_chshockjump")]
pub fn shock_spring_on_message<W: MovePadsBounds>(
    world: &mut W,
    _actor: ActorIndex,
    message: Message,
    argument: i32,
) -> i32 {
    match message {
        Message::EXPLODED => {
            let exploder = exploder_of_reply(world);
            world.set_exploder_speed(exploder, PIECE_SPEED.0, PIECE_SPEED.1);
            world.set_exploder_gravity(exploder, PIECE_GRAVITY.0, PIECE_GRAVITY.1);
            HANDLED
        }
        Message::STOOD_ON_TALK => {
            world.send_interrupt(PlayerSlot(argument), SHOCK_SPRING_INTERRUPT);
            HANDLED
        }
        _ => UNKNOWN,
    }
}

/// The Flight pad's messages: the player that stands on it is sent the interrupt of the move.
#[doc(alias = "func_808000AC_chshockjump")]
pub fn flight_on_message<W: MovePadsBounds>(
    world: &mut W,
    _actor: ActorIndex,
    message: Message,
    argument: i32,
) -> i32 {
    if message == Message::STOOD_ON_TALK {
        world.send_interrupt(PlayerSlot(argument), FLIGHT_INTERRUPT);
        HANDLED
    } else {
        UNKNOWN
    }
}

/// Shatters a pad (Hell Ter Skelter): the pad's model explodes into pieces, the pad is detached
/// and removed, and its sound plays.
///
/// # Panics
///
/// If the marker belongs to no actor.
#[doc(alias = "chshockjump_entrypoint_2")]
pub fn shatter<W: MovePadsBounds>(world: &mut W, pad: MarkerId) {
    let actor = world.actors().of_marker(world.markers(), pad);
    let this = world.actors().get(actor);
    let (position, yaw, scale) = (this.position, this.rotation.y, this.scale);
    world.explode_model(
        Some(actor),
        PAD_MODEL,
        &position,
        yaw,
        scale,
        SHATTER_OPTIONS,
    );
    world.play_shatter_sound(actor, &position);
}

/// The draw: the pad glows while its move is learned and the player is Banjo-Kazooie or Kazooie,
/// and dims otherwise; then the standard draw.
#[doc(alias = "func_80800148_chshockjump")]
pub fn draw<W: MovePadsBounds>(world: &mut W, actor: ActorIndex, list: &mut DisplayList) {
    let this = world.actors().get(actor);
    let alpha = f32::from(this.alpha());
    let ability = if this.ids.actor_id() == SHOCK_SPRING {
        AbilityId::SHOCK_SPRING_JUMP
    } else {
        AbilityId::FLYING
    };
    let glowing = world.ability_learned(ability) && {
        let player = world.main_player();
        world.has_transformation_in(player, PAD_FORMS)
    };
    let target = if glowing { GLOW_ALPHA } else { DIM_ALPHA };
    world
        .actors_mut()
        .get_mut(actor)
        .set_alpha_clamped(approach(alpha, target, ALPHA_STEP) as i32);
    world.standard_draw(actor, list);
}

/// The first update: finds the map section the pad stands on, puts the pad on the ground (a pad
/// that is not on a section's ground by its variant is snapped to it) and makes its prop solid
/// by the flag.
#[doc(alias = "func_80800228_chshockjump")]
pub fn first_update<W: MovePadsBounds>(world: &mut W, actor: ActorIndex) {
    let section = world.section_of(actor);
    local_mut::<W, MovePad>(world, actor).section = section;
    let snaps = world.actors().get(actor).behaviour.placement_value() != GROUND_VARIANT;
    if section == -1 {
        if snaps {
            world.align_to_floor(actor);
        }
    } else {
        world.probe_section_floor(actor, section, snaps);
    }
    let solid = world.flag_is_set(SOLID_FLAG);
    replace_prop_flag(world, actor, solid);
}
