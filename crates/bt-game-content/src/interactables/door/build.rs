//! The door's builders and setters (`overlays/ch/doormake.c`): what a kind
//! calls in its first update to make its door.
//!
//! A builder makes the door's block ([`make_block`]), stores the poses of its
//! motion in the original's order, and then either deletes the door, puts it
//! in its open pose, or leaves it closed ([`finish_build`]). The setters
//! follow it, each with the seconds of the original.

use bt_core::math::float::truncate_to_i32;
use bt_core::math::vec3::{self, ShortVec3, Vec3};
use bt_game_core::actors::framework::animation::playback::start_animation;
use bt_game_core::actors::framework::body::sync_marker_rotation;
use bt_game_core::actors::framework::markers::{clear_prop_flag, set_prop_flag};
use bt_game_core::actors::framework::{ActorIndex, ActorWorld, block, block_mut};
use bt_game_core::subsystems::progress::GameFlag;

use super::{CLOSED, Door, DoorMotion, DoorOptions, DoorStart, DoorWorld, OPEN, run::kind_state};

/// The seconds of a time, in 1/256 s, as the block keeps it: the product is
/// truncated and the low 16 bits are stored (`256.0f * seconds` converted to
/// an `s16`; a time of 128 s or more wraps).
///
/// # Panics
///
/// If the product does not fit an `i32` (the original's conversion stops).
pub fn to_ticks(seconds: f32) -> i16 {
    // The original's `(s16)` conversion: a truncation, then the low sixteen bits.
    truncate_to_i32(256.0 * seconds) as i16 // lint: allow(float-as-int) the original's `(s16)` conversion
}

/// A door that slides `distance` along the yaw and the pitch from where it
/// stands, to its open pose (`chdoormake_entrypoint_3`, 50 call sites).
///
/// The closed pose is the actor's position, the open pose the point that
/// lies `distance` away in the direction of the two angles. Answers whether
/// the door exists: it does not if it is open at its build and
/// [`DoorOptions::DELETE_WHEN_OPEN`] is set.
///
/// # Panics
///
/// If a position does not fit 16 bits as a whole number, and as the
/// callees.
#[doc(alias = "chdoormake_entrypoint_3")]
pub fn make_sliding<W: DoorWorld>(
    world: &mut W,
    actor: ActorIndex,
    yaw: f32,
    pitch: f32,
    distance: f32,
    options: DoorOptions,
    flag: Option<GameFlag>,
) -> DoorStart {
    make_block(world, actor, DoorMotion::SLIDE, options, flag);
    let closed = world.actors().get(actor).position;
    store_position(world, actor, 0, &closed);
    let mut open = closed;
    vec3::add_assign_direction(&mut open, pitch, yaw, distance);
    store_position(world, actor, 3, &open);
    finish_build(world, actor, options, true, |world, actor| {
        world.actors_mut().get_mut(actor).position = open;
    })
}

/// Stores a position as three whole numbers into the pose, from the word
/// `at` on, each as its conversion succeeds.
pub fn store_position<W: ActorWorld>(world: &mut W, actor: ActorIndex, at: usize, position: &Vec3) {
    let door = block_mut::<W, Door>(world, actor, 0);
    let mut whole = ShortVec3::default();
    vec3::float_to_short(&mut whole, position);
    door.pose[at..at + 3].copy_from_slice(&[whole.x, whole.y, whole.z]);
}

/// Makes the door's block and fills what all motions share
/// (`func_80800000_chdoormake`): the motion, the options, the flag, the
/// default time of a motion, both delays 0, and both events without a shot
/// and without a cutscene. A block the actor has already keeps every other
/// byte. A door that follows its flag stays active.
#[doc(alias = "func_80800000_chdoormake")]
pub fn make_block<W: DoorWorld>(
    world: &mut W,
    actor: ActorIndex,
    motion: DoorMotion,
    options: DoorOptions,
    flag: Option<GameFlag>,
) {
    let this = world.actors_mut().get_mut(actor);
    let door: &mut Door = this.local_data[0].or_default();
    door.motion = motion;
    door.options = options;
    door.flag = flag;
    door.move_time = Door::DEFAULT_MOVE_TIME;
    door.open_delay = 0;
    door.close_delay = 0;
    for event in &mut door.events {
        event.armed = false;
        event.cutscene = 0;
    }
    if options.has(DoorOptions::FOLLOWS_FLAG) {
        this.set_active(true);
    }
}

/// The end of every builder: a door that is open already (its flag says so,
/// or its state is) is deleted or put in its open pose by `place_open`; any
/// door gets the prop and the visibility of its resting state.
/// `sync_marker` says whether the marker follows the open pose.
pub fn finish_build<W: DoorWorld>(
    world: &mut W,
    actor: ActorIndex,
    options: DoorOptions,
    sync_marker: bool,
    place_open: impl FnOnce(&mut W, ActorIndex),
) -> DoorStart {
    if flag_says_open(world, actor) || kind_state(world, actor) == OPEN {
        if options.has(DoorOptions::DELETE_WHEN_OPEN) {
            world.framework_mut().mark_for_deletion(actor);
            return DoorStart::Deleted;
        }
        place_open(world, actor);
        start_animation(world, actor, OPEN);
        if sync_marker {
            sync_marker_rotation(world, actor);
        }
        apply_rest_state(world, actor);
        return DoorStart::Open;
    }
    apply_rest_state(world, actor);
    DoorStart::Closed
}

/// Gives the prop its solidity and the actor its visibility for the resting
/// state: closed doors are solid and shown, open ones are not
/// (`func_808000B8_chdoormake`); any other state changes nothing.
#[doc(alias = "func_808000B8_chdoormake")]
pub fn apply_rest_state<W: DoorWorld>(world: &mut W, actor: ActorIndex) {
    let options = door_options(world, actor);
    let state = kind_state(world, actor);
    if state == CLOSED {
        if options.has(DoorOptions::SOLID_PROP) {
            set_prop_flag(world, actor);
        }
        if options.has(DoorOptions::HIDDEN_WHEN_OPEN) {
            world
                .actors_mut()
                .get_mut(actor)
                .lifecycle
                .set_visible(true);
        }
    } else if state == OPEN {
        if options.has(DoorOptions::SOLID_PROP) {
            clear_prop_flag(world, actor);
        }
        if options.has(DoorOptions::HIDDEN_WHEN_OPEN) {
            world
                .actors_mut()
                .get_mut(actor)
                .lifecycle
                .set_visible(false);
        }
    }
}

/// The options of the actor's door.
pub fn door_options<W: ActorWorld>(world: &W, actor: ActorIndex) -> DoorOptions {
    block::<W, Door>(world, actor, 0).options
}

/// Whether the door's flag says that the door is open
/// (`func_808008C4_chdoormake`): a door without a flag is not; with
/// [`DoorOptions::FLAG_MEANS_CLOSED`] it is when the flag is clear;
/// otherwise when the flag is set and so is [`GameFlag::DOORS_MAY_OPEN`]
/// (asked only if the first is).
#[doc(alias = "func_808008C4_chdoormake")]
pub fn flag_says_open<W: DoorWorld>(world: &mut W, actor: ActorIndex) -> bool {
    let door = block::<W, Door>(world, actor, 0);
    let (options, flag) = (door.options, door.flag);
    let Some(flag) = flag else {
        return false;
    };
    if options.has(DoorOptions::FLAG_MEANS_CLOSED) {
        return !world.progress_flag(flag);
    }
    world.progress_flag(flag) && world.progress_flag(GameFlag::DOORS_MAY_OPEN)
}

/// Sets the time a motion takes, in seconds (`chdoormake_entrypoint_5`).
///
/// # Panics
///
/// If the actor has no door block, and as [`to_ticks`].
#[doc(alias = "chdoormake_entrypoint_5")]
pub fn set_move_time<W: DoorWorld>(world: &mut W, actor: ActorIndex, seconds: f32) {
    let ticks = to_ticks(seconds);
    block_mut::<W, Door>(world, actor, 0).move_time = ticks;
}

/// Sets the delay before the door opens, in seconds
/// (`chdoormake_entrypoint_6`).
///
/// # Panics
///
/// As [`set_move_time`].
#[doc(alias = "chdoormake_entrypoint_6")]
pub fn set_open_delay<W: DoorWorld>(world: &mut W, actor: ActorIndex, seconds: f32) {
    let ticks = to_ticks(seconds);
    block_mut::<W, Door>(world, actor, 0).open_delay = ticks;
}

/// Gives the door the sounds of a preset (`chdoormake_entrypoint_8`, 40 call
/// sites).
///
/// # Panics
///
/// If the actor has no door block or the preset is not one of the content's
/// rows (the original reads beside its tables).
#[doc(alias = "chdoormake_entrypoint_8")]
pub fn use_sound_preset<W: DoorWorld>(world: &mut W, actor: ActorIndex, preset: usize) {
    let sounds = world.content().interactables.door.sound_presets[preset];
    let door = block_mut::<W, Door>(world, actor, 0);
    door.loop_sound = sounds.loop_sound;
    door.start_sound = sounds.start_sound;
    door.end_sound = sounds.end_sound;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn times_are_truncated_in_256ths_and_wrap_in_sixteen_bits() {
        assert_eq!(to_ticks(2.0), 0x200);
        assert_eq!(to_ticks(0.0), 0);
        assert_eq!(to_ticks(0.999), 255);
        assert_eq!(to_ticks(-1.5), -384);
        assert_eq!(to_ticks(128.0), i16::MIN);
        assert_eq!(to_ticks(257.0), 256);
    }
}
