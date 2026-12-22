//! The door that opens for the small T. rex (`overlays/ch/smalltrexdoor.c`, overlay
//! `chsmalltrexdoor`): a rolling door in Terrydactyland. It opens when the small T. rex is near
//! and when it roars, and closes once the roar's time is out and the player is away.
//!
//! | Original | Rust |
//! |---|---|
//! | `chsmalltrexdoor_entrypoint_0` | [`small_trex_door_info`] |
//! | `func_80800000_chsmalltrexdoor` | [`small_trex_door_first_update`] |
//! | `func_80800150_chsmalltrexdoor` | [`small_trex_door_update`] |
//! | `func_80800244_chsmalltrexdoor` | [`small_trex_door_on_message`] |
//!
//! - **\[D\] The door's message hook returns the library's reply**; the original declares it
//!   without a result.

use crate::interactables::door::{self, DoorOptions};
use crate::interactables::ice_key_vault_door::PuzzleDoorsServices;
use crate::interactables::kind_data;
use crate::kind::{ActorInfo, KindEntry, KindState, local, local_mut};
use bt_core::math::angle::{angle_difference_magnitude, yaw_between_points};
use bt_core::math::vec3;
use bt_game_core::actors::framework::animation::playback::start_animation;
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::kind::{ActorHook, ActorId, MessageHook};
use bt_game_core::actors::framework::messages::{Message, send_message};
use bt_game_core::actors::framework::metrics::scaled_model_radius;
use bt_game_core::actors::player::api::PlayerWorld;
use bt_game_core::actors::player::{AttackKind, TransformationId};
use bt_game_core::world::spatial::SurfaceFlags;

/// The actor id of the door.
pub const SMALL_TREX_DOOR: ActorId = ActorId(0x28F);

/// The distance within which the small T. rex makes the door open at its first update.
const NEAR_AT_START: f32 = 500.0;
/// How far the probe starts above the door and how far it reaches below it.
const PROBE_HEIGHT: f32 = 100.0;
/// The distance within which the player keeps the door open, and the angle (degrees) off the door's
/// front within which it counts.
const NEAR_WHILE_OPEN: f32 = 400.0;
const FRONT_ANGLE: f32 = 30.0;
/// The seconds the door stays open after a roar.
const HOLD_SECONDS: f32 = 4.0;
/// The roll: the door rolls a quarter turn aside, its distance per scale.
const ROLL_DISTANCE: f32 = 200.0;
/// The seconds of a move, of the delay before it and the sound preset.
const MOVE_SECONDS: f32 = 1.0;
const OPEN_DELAY_SECONDS: f32 = 0.5;
const SOUND_PRESET: usize = 5;

/// The door's local state: the seconds it is held open after a roar (word 7).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SmallTrexDoor {
    /// The seconds left of the hold.
    pub hold_timer: f32,
}

impl KindState for SmallTrexDoor {}

/// The kind's entry for the registry.
pub fn small_trex_door_entry<W: PuzzleDoorsServices>() -> KindEntry<W> {
    KindEntry {
        data: kind_data(574, 0x8080_02E0),
        info: small_trex_door_info::<W>,
    }
}

/// The descriptor with the kind's hooks (the overlay's getter).
#[doc(alias = "chsmalltrexdoor_entrypoint_0")]
pub fn small_trex_door_info<W: PuzzleDoorsServices>() -> ActorInfo<W> {
    ActorInfo {
        update: Some(small_trex_door_update::<W> as ActorHook<W>),
        first_update: Some(small_trex_door_first_update::<W> as ActorHook<W>),
        on_message: Some(small_trex_door_on_message::<W> as MessageHook<W>),
        ..ActorInfo::default()
    }
}

/// A small T. rex near the door at its start opens it (the kind's latch is set, and the door is
/// in its open state). The door is put on the floor below it: a probe from above to below, the
/// height of the model's radius over the hit (or over the lowered position if it missed). Then it
/// is built as a rolling door beside the doorway.
///
/// # Panics
///
/// As the door library's builder.
#[doc(alias = "func_80800000_chsmalltrexdoor")]
pub fn small_trex_door_first_update<W: PuzzleDoorsServices>(world: &mut W, actor: ActorIndex) {
    let main = world.main_player();
    if PlayerWorld::transformation_of(world, main) == TransformationId::TREX_SMALL {
        let main = world.main_player();
        let player = world.player_position_of(main);
        let position = world.actors().get(actor).position;
        if vec3::distance(&player, &position) < NEAR_AT_START {
            world
                .actors_mut()
                .get_mut(actor)
                .lifecycle
                .set_kind_latch(true);
            start_animation(world, actor, door::OPEN);
        }
    }
    let mut from = world.actors().get(actor).position;
    from.y += PROBE_HEIGHT;
    let mut to = world.actors().get(actor).position;
    to.y -= PROBE_HEIGHT;
    let mut normal = vec3::Vec3::default();
    world.map_segment_hit(&from, &mut to, &mut normal, SurfaceFlags::default());
    let radius = scaled_model_radius(world, actor);
    let this = world.actors_mut().get_mut(actor);
    this.position = to;
    this.position.y += radius;
    let (yaw, scale) = (this.rotation.y, this.scale);
    door::make_rolling(
        world,
        actor,
        yaw + 90.0,
        0.0,
        scale * ROLL_DISTANCE,
        DoorOptions::CLOSES.with(DoorOptions::STAYS_ACTIVE),
        None,
    );
    door::set_move_time(world, actor, MOVE_SECONDS);
    door::set_open_delay(world, actor, OPEN_DELAY_SECONDS);
    door::use_sound_preset(world, actor, SOUND_PRESET);
}

/// An open door counts its hold down; when it is out it is told to close if the player is far
/// away, or not in front of the door. Then the library's update.
#[doc(alias = "func_80800150_chsmalltrexdoor")]
pub fn small_trex_door_update<W: PuzzleDoorsServices>(world: &mut W, actor: ActorIndex) {
    if door::run::kind_state(world, actor) == door::OPEN {
        let mut timer = local::<W, SmallTrexDoor>(world, actor).hold_timer;
        let expired = world.frame_time().step_timer_or_expire(&mut timer);
        local_mut::<W, SmallTrexDoor>(world, actor).hold_timer = timer;
        if expired {
            let main = world.main_player();
            let player = world.player_position_of(main);
            let this = world.actors().get(actor);
            let (position, yaw) = (this.position, this.rotation.y);
            let towards = yaw_between_points(&position, &player);
            let near = vec3::distance(&player, &position) < NEAR_WHILE_OPEN;
            if !near || angle_difference_magnitude(yaw - 90.0, towards) > FRONT_ANGLE {
                send_message(world, actor, door::messages::CLOSE, 0);
            }
        }
    }
    door::update(world, actor);
}

/// The small T. rex's roar (either of its two messages) opens the door and holds it open; any
/// other message is the library's.
#[doc(alias = "func_80800244_chsmalltrexdoor")]
pub fn small_trex_door_on_message<W: PuzzleDoorsServices>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    argument: i32,
) -> i32 {
    if message == Message::SMALL_ROAR_SHORT || message == Message::SMALL_ROAR_LONG {
        let marker = world.actors().get(actor).marker;
        let main = world.main_player();
        if world.attack_on(main, marker) == AttackKind::TREX_SMALL_ROAR {
            local_mut::<W, SmallTrexDoor>(world, actor).hold_timer = HOLD_SECONDS;
            return door::on_message(world, actor, door::messages::OPEN, 0);
        }
    }
    door::on_message(world, actor, message, argument)
}
