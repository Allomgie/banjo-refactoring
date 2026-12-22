//! The doors of Grunty Industries' lift shafts (`overlays/ch/factory/liftdoor.c`, overlay
//! `chfactoryliftdoor`): the door of a shaft and the call switch that sends the lift (the lift
//! itself is the door's id: the switch tells it to open).
//!
//! The door follows a game flag, the placement value plus `FLAG_BASE`; the switch is the switch
//! library's timed switch on the same flag.
//!
//! | Original | Rust |
//! |---|---|
//! | `chfactoryliftdoor_entrypoint_0` | [`lift_door_info`] |
//! | `chfactoryliftdoor_entrypoint_1` | [`lift_call_switch_info`] |
//! | `func_80800018_chfactoryliftdoor` | [`lift_door_first_update`] |
//! | `func_8080008C_chfactoryliftdoor` | [`lift_call_switch_first_update`] |
//! | `func_808000F0_chfactoryliftdoor` | [`lift_call_switch_on_message`] |
//!
//! - **\[D\] The call switch's message hook answers 0 for every message but the request to open**:
//!   it does not forward to the switch library.

use super::door::{self, DoorOptions, DoorWorld};
use super::kind_data;
use super::switch::{self, Switch, SwitchServices, SwitchWorld};
use crate::handlers::SWITCH_TOGGLE;
use crate::kind::{ActorInfo, KindEntry};
use bt_game_core::actors::framework::ActorIndex;
use bt_game_core::actors::framework::kind::{ActorHook, ActorId, KindDataRef, MessageHook};
use bt_game_core::actors::framework::markers::{set_collidable, set_draw_layer};
use bt_game_core::actors::framework::messages::{Message, send_to_actor_id};
use bt_game_core::subsystems::progress::GameFlag;
use bt_game_core::world::scene::DrawLayer;

/// The overlay `chfactoryliftdoor`'s place in the overlay table.
pub const OVERLAY: u16 = 289;
/// Where the descriptors lie: `D_80800140_chfactoryliftdoor` and `D_80800188_chfactoryliftdoor`.
pub const LIFT_DOOR_DATA: KindDataRef = kind_data(OVERLAY, 0x8080_0140);
pub const LIFT_CALL_SWITCH_DATA: KindDataRef = kind_data(OVERLAY, 0x8080_0188);
/// The actor ids of the door and of the call switch.
pub const LIFT_DOOR: ActorId = ActorId(0x3B8);
pub const LIFT_CALL_SWITCH: ActorId = ActorId(0x3B9);

/// What the call switch asks of the game besides the switch library's services: one method per
/// callee whose port item's bound lies outside them (rule 19a).
pub trait LiftDoorsServices: SwitchServices {
    /// Casts a segment ahead of the actor to the floor and keeps what it hits, for the actor's
    /// tint (`func_80105010`; `floor::probe_floor_ahead`, `ActorWorld + SpatialWorld`).
    fn probe_floor_ahead(&mut self, actor: ActorIndex) -> bool;
}

/// What the call switch needs: the library's world and the services.
pub trait LiftDoorsWorld: LiftDoorsServices + SwitchWorld {}

impl<W: LiftDoorsServices + SwitchWorld> LiftDoorsWorld for W {}

/// The flag of the shaft with placement value 0: the shaft's flag is the placement value on top.
const FLAG_BASE: u16 = 0xC;
/// The door's slide: yaw and pitch of the direction (straight up), distance.
const SLIDE: (f32, f32, f32) = (0.0, 90.0, 300.0);
/// The seconds a motion takes and the sound preset.
const MOVE_SECONDS: f32 = 1.5;
const SOUND_PRESET: usize = 4;
/// The hit sources the call switch ignores.
const IGNORED_HIT_SOURCES: u32 = 0x40;

/// The flag a shaft's door and call switch follow, by their placement value (the original adds
/// the number to a literal).
pub fn lift_flag(variant: u32) -> GameFlag {
    GameFlag(variant.wrapping_add(u32::from(FLAG_BASE)) as u16)
}

/// The kinds of the module with the actor id each is registered under.
pub fn lift_doors_kinds<W: LiftDoorsWorld + DoorWorld>() -> Vec<(ActorId, KindEntry<W>)> {
    vec![
        (
            LIFT_DOOR,
            KindEntry {
                data: LIFT_DOOR_DATA,
                info: lift_door_info::<W>,
            },
        ),
        (
            LIFT_CALL_SWITCH,
            KindEntry {
                data: LIFT_CALL_SWITCH_DATA,
                info: lift_call_switch_info::<W>,
            },
        ),
    ]
}

/// The descriptor of the door (`chfactoryliftdoor_entrypoint_0`): the library's update and message
/// hook.
#[doc(alias = "chfactoryliftdoor_entrypoint_0")]
pub fn lift_door_info<W: DoorWorld>() -> ActorInfo<W> {
    ActorInfo {
        update: Some(door::update::<W> as ActorHook<W>),
        first_update: Some(lift_door_first_update::<W> as ActorHook<W>),
        on_message: Some(door::on_message::<W> as MessageHook<W>),
        ..ActorInfo::default()
    }
}

/// The descriptor of the call switch (`chfactoryliftdoor_entrypoint_1`): the timed switch.
#[doc(alias = "chfactoryliftdoor_entrypoint_1")]
pub fn lift_call_switch_info<W: LiftDoorsWorld>() -> ActorInfo<W> {
    ActorInfo {
        update: Some(switch::update_timed::<W, Switch> as ActorHook<W>),
        handlers: Some(SWITCH_TOGGLE),
        first_update: Some(lift_call_switch_first_update::<W> as ActorHook<W>),
        on_message: Some(lift_call_switch_on_message::<W> as MessageHook<W>),
        ..ActorInfo::default()
    }
}

/// The door is built as a slider that is deleted once it is open, following the shaft's flag, and
/// is moved to its draw layer 0.
#[doc(alias = "func_80800018_chfactoryliftdoor")]
pub fn lift_door_first_update<W: DoorWorld>(world: &mut W, actor: ActorIndex) {
    let variant = world.actors().get(actor).behaviour.placement_value();
    let (yaw, pitch, distance) = SLIDE;
    if door::make_sliding(
        world,
        actor,
        yaw,
        pitch,
        distance,
        DoorOptions::DELETE_WHEN_OPEN,
        Some(lift_flag(variant)),
    )
    .exists()
    {
        door::set_move_time(world, actor, MOVE_SECONDS);
        door::use_sound_preset(world, actor, SOUND_PRESET);
    }
    set_draw_layer(world.framework_mut(), actor, DrawLayer(0));
}

/// The call switch is bound to the shaft's flag as a timed switch, ignores some hit sources and
/// probes the floor; with the flag set it is not solid.
#[doc(alias = "func_8080008C_chfactoryliftdoor")]
pub fn lift_call_switch_first_update<W: LiftDoorsWorld>(world: &mut W, actor: ActorIndex) {
    let flag = lift_flag(world.actors().get(actor).behaviour.placement_value());
    switch::bind_timed::<W, Switch>(world, actor, flag);
    world
        .actors_mut()
        .get_mut(actor)
        .lifecycle
        .set_ignored_hit_sources(IGNORED_HIT_SOURCES);
    world.probe_floor_ahead(actor);
    if world.progress_flag(flag) {
        set_collidable(world, actor, false);
    }
}

/// The request to open tells the shaft's door and makes the switch not solid; the reply is 1. Any
/// other message is answered 0.
#[doc(alias = "func_808000F0_chfactoryliftdoor")]
pub fn lift_call_switch_on_message<W: LiftDoorsWorld>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    _argument: i32,
) -> i32 {
    if message != door::messages::OPEN {
        return 0;
    }
    send_to_actor_id(world, i32::from(LIFT_DOOR.0), door::messages::OPEN, 0);
    set_collidable(world, actor, false);
    1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_flag_of_a_shaft_is_its_placement_value_on_top_of_the_base() {
        assert_eq!(lift_flag(0), GameFlag(0xC));
        assert_eq!(lift_flag(3), GameFlag(0xF));
    }
}
