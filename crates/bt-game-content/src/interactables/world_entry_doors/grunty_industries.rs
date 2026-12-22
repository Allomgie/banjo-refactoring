//! Grunty Industries' entrance (`overlays/ch/factory/entrydoors.c`, overlay
//! `chfactoryentrydoors`): the two doors (one descriptor, told apart by the actor's variant) and
//! the lock that holds them shut until the world's opening sequence sends it the message.
//!
//! | Original | Rust |
//! |---|---|
//! | `chfactoryentrydoors_entrypoint_0` | [`gi_door_info`] |
//! | `func_80800000_chfactoryentrydoors` | [`gi_door_first_update`] |
//! | `func_808000CC_chfactoryentrydoors` | [`gi_door_on_message`] |
//! | `chfactoryentrydoors_entrypoint_1` | [`gi_lock_info`] |
//! | `func_8080014C_chfactoryentrydoors` | [`gi_lock_first_update`] |
//! | `func_808001A0_chfactoryentrydoors` | [`gi_lock_update`] |
//! | `func_808001F0_chfactoryentrydoors` | [`gi_lock_on_message`] |

use super::{
    GI_DOORS, GI_DOORS_PARAMS, PROGRESS_OPENED_WORLD_GI, WorldEntryServices, gate_flag,
    is_first_leaf, leaf_on_message, mark_for_deletion, step_actor_timer_or_expire,
};
use crate::interactables::door::{self, DoorOptions};
use crate::kind::{ActorInfo, KindState, local, local_mut};
use bt_core::math::float::truncate_to_i32;
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::kind::{ActorHook, MessageHook};
use bt_game_core::actors::framework::messages::{Message, send_to_actor_id};
use bt_game_core::subsystems::cheats::Cheat;
use bt_render::particles::manager::EmitterId;

/// How far each leaf swings: the first of the pair the one way, the second the other.
const SWING: f32 = 75.0;
/// The models the doors take when they are activated: the first door's and the second's.
const MODELS: [u16; 2] = [0x971, 0x972];
/// The sound preset of the doors.
const SOUND_PRESET: usize = 1;

/// The lock's local state: the seconds the lock waits before it tells the doors to open (word 7).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GiEntryLock {
    /// The seconds the doors are told to open in (the argument of the message that starts the
    /// lock, as a float).
    pub opening_time: f32,
}

impl KindState for GiEntryLock {}

/// The doors' descriptor with the kind's hooks (the overlay's getter).
#[doc(alias = "chfactoryentrydoors_entrypoint_0")]
pub fn gi_door_info<W: WorldEntryServices>() -> ActorInfo<W> {
    ActorInfo {
        update: Some(door::update::<W> as ActorHook<W>),
        first_update: Some(gi_door_first_update::<W> as ActorHook<W>),
        on_message: Some(gi_door_on_message::<W> as MessageHook<W>),
        ..ActorInfo::default()
    }
}

/// The first update of a door: built as a door that turns 75 degrees, the first door the other
/// way from Witchyworld's gates.
#[doc(alias = "func_80800000_chfactoryentrydoors")]
pub fn gi_door_first_update<W: WorldEntryServices>(world: &mut W, actor: ActorIndex) {
    let flag = gate_flag(world, actor, &GI_DOORS_PARAMS);
    let angle = if is_first_leaf(world, actor) {
        -SWING
    } else {
        SWING
    };
    door::make_yaw(world, actor, angle, DoorOptions::NONE, flag);
    door::use_sound_preset(world, actor, SOUND_PRESET);
    door::set_move_time(world, actor, 0.0);
}

/// A door that is activated takes the model of its leaf; the library answers the message.
#[doc(alias = "func_808000CC_chfactoryentrydoors")]
pub fn gi_door_on_message<W: WorldEntryServices>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    argument: i32,
) -> i32 {
    leaf_on_message(world, actor, message, argument, MODELS)
}

/// The lock's descriptor with the kind's hooks (the overlay's getter).
#[doc(alias = "chfactoryentrydoors_entrypoint_1")]
pub fn gi_lock_info<W: WorldEntryServices>() -> ActorInfo<W> {
    ActorInfo {
        update: Some(gi_lock_update::<W> as ActorHook<W>),
        first_update: Some(gi_lock_first_update::<W> as ActorHook<W>),
        on_message: Some(gi_lock_on_message::<W> as MessageHook<W>),
        ..ActorInfo::default()
    }
}

/// The lock goes away at once when the world is open or the cheat opens it, unless the world's
/// opening cutscene runs.
#[doc(alias = "func_8080014C_chfactoryentrydoors")]
pub fn gi_lock_first_update<W: WorldEntryServices>(world: &mut W, actor: ActorIndex) {
    let open =
        world.progress_flag(PROGRESS_OPENED_WORLD_GI) || world.cheat_active(Cheat::OPEN_ALL_WORLDS);
    if open && !world.cutscene_runs(GI_DOORS_PARAMS.opening_cutscene) {
        mark_for_deletion(world, actor);
    }
}

/// When the lock's time is up it tells the doors to open in the seconds it was told, as a whole
/// number, and goes away.
///
/// # Panics
///
/// For seconds that do not fit a whole number (the original stops there).
#[doc(alias = "func_808001A0_chfactoryentrydoors")]
pub fn gi_lock_update<W: WorldEntryServices>(world: &mut W, actor: ActorIndex) {
    if step_actor_timer_or_expire(world, actor) {
        let seconds = truncate_to_i32(local::<W, GiEntryLock>(world, actor).opening_time);
        send_to_actor_id(world, i32::from(GI_DOORS.0), door::messages::OPEN, seconds);
        mark_for_deletion(world, actor);
    }
}

/// The message that opens the world starts the lock: a burst of debris and a crash at the lock,
/// the lock hidden and active for two seconds, the seconds the doors will open in as given.
#[doc(alias = "func_808001F0_chfactoryentrydoors")]
pub fn gi_lock_on_message<W: WorldEntryServices>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    argument: i32,
) -> i32 {
    /// The seconds the lock waits.
    const WAIT: f32 = 2.0;
    if message != door::messages::OPEN {
        return 0;
    }
    let burst = world.content().interactables.world_entry_doors.lock;
    let (position, scale) = {
        let this = world.actors().get(actor);
        (this.position, this.scale)
    };
    world.run_particle_script(
        EmitterId(0),
        Some(&position),
        Some(&position),
        scale,
        burst.debris,
    );
    world.play_sound_script(Some(&position), Some(burst.crash));
    let this = world.actors_mut().get_mut(actor);
    this.lifecycle.set_visible(false);
    this.timer = WAIT;
    this.set_active(true);
    local_mut::<W, GiEntryLock>(world, actor).opening_time = argument as f32;
    1
}
