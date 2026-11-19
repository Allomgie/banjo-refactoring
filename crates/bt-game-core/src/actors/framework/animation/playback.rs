//! A kind's animation table and the actor's controller (`core2/1EDB4D0.c`,
//! `animation.md` C10 to C35, F12 to F35). The types of the table (T1 to T4,
//! T13) are here. Step K0-g1 ported the actor's freeze (`func_80102190`,
//! [`Actor::freeze_animation`]); step K1 ports the table-driven start
//! (`func_80102394`, `func_80101BE0`, `func_80101F64`, `func_80101FDC`,
//! `func_80102424`) and one reader of the actor's controller
//! (`func_80101E14`). The other readers and setters of the actor's controller
//! belong to the plan's rest.
//!
//! - **\[A\]** The entry of the kind's table is read with the whole index
//!   (the index is a `u32`, the original reads `table + index * 8`); an
//!   index beyond the table panics (the original reads behind the table).
//!   The six low bits of the index are what the actor stores (the kind
//!   state, [`TerritoryFlags::set_kind_state`](crate::actors::framework::flags::TerritoryFlags::set_kind_state)).

use crate::actors::framework::animation::pool::{
    acquire_animation, release_animation, with_controller,
};
use crate::actors::framework::array::{Actor, ActorIndex};
use crate::actors::framework::kind::{AnimationTableRef, actor_info};
use crate::actors::framework::messages::{Message, ReplyRef, send_message};
use crate::actors::framework::world::{ActorWorld, AnimationWorld, EngineWorld};
use bt_core::math::rng::Rng;
use bt_render::animation::AnimationEvaluator;
use bt_render::animation::controller::{AnimationController, Direction, PlaybackType};

impl Actor {
    /// Freezes the actor's animation (`true`: the update does not run it) or
    /// lets it run again (`false`): the animates bit of the behaviour word,
    /// cleared or set. The original's parameter is only tested (O1).
    #[doc(alias = "func_80102190")]
    pub fn freeze_animation(&mut self, freeze: bool) {
        self.behaviour.set_animates(!freeze);
    }
}

/// An entry of a kind's animation table, by its index. The "none" of the
/// callers that have one (-1) is an `Option` (O4).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct AnimationIndex(pub u32);

/// The flags of an animation entry (+0x06): a mask (N32). The cascade of
/// the playback set-up tests bits, and values pass through (O2).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct AnimationEntryFlags(pub u16);

impl AnimationEntryFlags {
    /// The animation loops.
    pub const LOOP: u16 = 0x1;
    /// The animation plays once.
    pub const ONCE: u16 = 0x2;
    /// The animation starts stopped.
    pub const STOPPED: u16 = 0x4;
    /// The animation plays forward.
    pub const FORWARD: u16 = 0x8;
    /// The animation plays backward.
    pub const BACKWARD: u16 = 0x10;
    /// The animation is frozen.
    pub const FROZEN: u16 = 0x20;
    /// The animation starts at its start.
    pub const FROM_START: u16 = 0x40;
    /// The animation starts at its end.
    pub const FROM_END: u16 = 0x80;
    /// The animation is not restarted when it is already playing.
    pub const NO_RESTART: u16 = 0x100;
    /// The animation starts without a transition.
    pub const NO_TRANSITION: u16 = 0x200;
    /// The animation starts at a random time.
    pub const RANDOM_START: u16 = 0x400;
    /// The animation plays in a random direction.
    pub const RANDOM_DIRECTION: u16 = 0x800;

    /// Whether any bit of the flag is set.
    pub fn has(self, flag: u16) -> bool {
        self.0 & flag != 0
    }
}

/// An entry of an animation table (8 bytes; ROM content, loaded at run
/// time).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct AnimationEntry {
    /// The animation's duration (+0x00).
    pub duration: f32,
    /// The animation asset (+0x04); 0 for no animation (the controller is
    /// released).
    pub animation: u16,
    /// The entry's flags (+0x06).
    pub flags: AnimationEntryFlags,
}

/// The three numbers `set_duration_by_speed` gets as one vector by value
/// (T13).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpeedDuration {
    /// The duration at speed 0.
    pub base: f32,
    /// The change of duration per unit of speed.
    pub per_unit: f32,
    /// The shortest duration.
    pub minimum: f32,
}

/// The table of animations of the actor's kind: the kind's reply to
/// [`Message::ANIMATION_TABLE`] when the actor asks for it by message
/// (presentation bit 19), else the descriptor's table.
///
/// # Panics
///
/// If the reply is not a table (the original reads the pointer as one), and
/// if the actor has no kind.
#[doc(alias = "func_80102394")]
pub fn animation_table_of<W: ActorWorld>(
    world: &mut W,
    actor: ActorIndex,
) -> Option<AnimationTableRef> {
    if world
        .actors()
        .get(actor)
        .presentation
        .animation_table_by_message()
    {
        send_message(world, actor, Message::ANIMATION_TABLE, 0);
        return match world.replies().pointer() {
            None => None,
            Some(ReplyRef::AnimationTable(table)) => Some(table),
            Some(_) => panic!("animation_table_of: the reply to message 0x99 is no table"),
        };
    }
    actor_info(world, actor).animations
}

/// The actor's controller, to change it.
fn controller_of<W: AnimationWorld>(
    world: &mut W,
    actor: ActorIndex,
) -> Option<&mut AnimationController<W>> {
    let id = world.actors().get(actor).animation;
    world.animations_mut().get_mut(id)
}

/// The entry of a table.
///
/// # Panics
///
/// If the index lies beyond the table.
fn entry_of<W: AnimationWorld>(
    world: &W,
    table: AnimationTableRef,
    index: AnimationIndex,
) -> AnimationEntry {
    let entries = world.animation_table(table);
    *entries.get(index.0 as usize).unwrap_or_else(|| {
        panic!(
            "animation entry {} lies beyond the table of {} entries",
            index.0,
            entries.len()
        )
    })
}

/// Makes entry `index` of the kind's table the actor's current animation:
/// stores the index (its six low bits) as the actor's kind state, and, if
/// the entry has an animation, gives the actor a controller if it has none
/// (reset), turns a stopped controller into a looping one, and sets the
/// animation, the duration and the forward direction; an entry without an
/// animation releases the controller. Returns whether the kind has a table.
/// The animation does not start (see [`start_animation`]).
///
/// # Panics
///
/// If the index lies beyond the table (the state is stored before).
#[doc(alias = "func_80101BE0")]
pub fn load_animation<W>(world: &mut W, actor: ActorIndex, index: AnimationIndex) -> bool
where
    W: AnimationWorld + EngineWorld,
{
    let table = animation_table_of(world, actor);
    world
        .actors_mut()
        .get_mut(actor)
        .territory
        .set_kind_state(index.0);
    let Some(table) = table else {
        return false;
    };
    let entry = entry_of(world, table, index);
    if entry.animation != 0 {
        if controller_of(world, actor).is_none() {
            acquire_animation(world, actor);
            let settings = *world.animation_settings();
            controller_of(world, actor)
                .expect("the controller was just acquired")
                .reset(&settings);
        }
        let controller = controller_of(world, actor).expect("the actor has a controller");
        if controller.playback_type() == PlaybackType::Stopped {
            controller.set_playback_type(PlaybackType::Loop);
        }
        controller.set_animation_index(entry.animation as i16);
        controller.set_duration(entry.duration);
        controller.set_direction(Direction::Forward);
    } else {
        release_animation(world, actor);
    }
    true
}

/// Whether entry `index` of the kind's table is not the animation the
/// actor's controller plays (the asset id of its animation object, which
/// [`AnimationController::start`] sets from the controller's index): true
/// without a controller and without a table.
/// The kind's table is fetched before the controller (the message of a kind
/// that gives its table by message goes first).
///
/// # Panics
///
/// If there is a controller and a table, and the index lies beyond the table.
#[doc(alias = "func_80101F64")]
pub fn animation_differs<W: AnimationWorld>(
    world: &mut W,
    actor: ActorIndex,
    index: AnimationIndex,
) -> bool {
    let table = animation_table_of(world, actor);
    let id = world.actors().get(actor).animation;
    let Some(playing) = world.animations().get(id).map(|c| c.animation_id()) else {
        return true;
    };
    match table {
        Some(table) => playing != i32::from(entry_of(world, table, index).animation),
        None => true,
    }
}

/// Starts entry `index` of the kind's table: loads it
/// ([`load_animation`]), and starts the controller if the animation was not
/// the one the controller had.
///
/// # Panics
///
/// As [`load_animation`].
#[doc(alias = "func_80101FDC")]
pub fn start_animation<W>(world: &mut W, actor: ActorIndex, index: AnimationIndex)
where
    W: AnimationWorld + EngineWorld,
{
    let differs = animation_differs(world, actor, index);
    if load_animation(world, actor, index)
        && differs
        && let Some(controller) = controller_of(world, actor)
    {
        controller.start();
    }
}

/// The playback set-up an entry's flags ask for, in the original's order: loop
/// (and whether it restarts), once, stopped, forward, backward, a random
/// direction, from the start, from the end, from a random start. Both
/// the table-driven start and the shared animations use it (O7); the
/// flags 0x20 and 0x200 are the callers' (not part of it).
pub(crate) fn apply_entry_flags<E: AnimationEvaluator>(
    controller: &mut AnimationController<E>,
    flags: AnimationEntryFlags,
    rng: &mut Rng,
) {
    if flags.has(AnimationEntryFlags::LOOP) {
        controller.set_playback_type(PlaybackType::Loop);
        controller.set_looping(!flags.has(AnimationEntryFlags::NO_RESTART));
    }
    if flags.has(AnimationEntryFlags::ONCE) {
        controller.set_playback_type(PlaybackType::Once);
    }
    if flags.has(AnimationEntryFlags::STOPPED) {
        controller.set_playback_type(PlaybackType::Stopped);
    }
    if flags.has(AnimationEntryFlags::FORWARD) {
        controller.set_direction(Direction::Forward);
    }
    if flags.has(AnimationEntryFlags::BACKWARD) {
        controller.set_direction(Direction::Backward);
    }
    if flags.has(AnimationEntryFlags::RANDOM_DIRECTION) {
        let forward = rng.chance(0.5);
        controller.set_direction(if forward {
            Direction::Forward
        } else {
            Direction::Backward
        });
    }
    if flags.has(AnimationEntryFlags::FROM_START) {
        controller.set_animation_timer(0.0);
    }
    if flags.has(AnimationEntryFlags::FROM_END) {
        controller.set_animation_timer(0.999);
    }
    if flags.has(AnimationEntryFlags::RANDOM_START) {
        let start = rng.next_unit();
        controller.set_animation_timer(start);
    }
}

/// Plays entry `index` of the kind's table with the entry's flags: the smooth
/// transition (not with [`AnimationEntryFlags::NO_TRANSITION`]; only if the
/// actor has a controller and the kind a table), the start
/// ([`start_animation`]), then the playback set-up of the flags
/// (`apply_entry_flags`) and the freeze (flag 0x20: the actor's animation
/// does not run). The table is the one fetched first; with a message-given
/// table the kind is asked three times in all.
///
/// # Panics
///
/// If the index lies beyond the table where the entry is read, and if the
/// actor has a controller after the start but the kind has no table (the
/// original reads through NULL).
#[doc(alias = "func_80102424")]
pub fn play_animation<W>(world: &mut W, actor: ActorIndex, index: AnimationIndex)
where
    W: AnimationWorld + EngineWorld,
{
    let table = animation_table_of(world, actor);
    if let Some(table) = table
        && controller_of(world, actor).is_some()
    {
        let flags = entry_of(world, table, index).flags;
        let smooth = !flags.has(AnimationEntryFlags::NO_TRANSITION);
        controller_of(world, actor)
            .expect("the actor has a controller")
            .set_smooth_transition(smooth);
    }
    start_animation(world, actor, index);
    if let Some(id) = world.actors().get(actor).animation
        && world.animations().get(Some(id)).is_some()
    {
        let table = table.expect("an actor with a controller has the kind's table");
        let flags = entry_of(world, table, index).flags;
        with_controller(world, id, |controller, _, world| {
            apply_entry_flags(controller, flags, world.rng_mut());
        });
        let freeze = flags.has(AnimationEntryFlags::FROZEN);
        world.actors_mut().get_mut(actor).freeze_animation(freeze);
    }
}

/// Whether the animation time `time` has been passed since the last update, as
/// the actor's controller says ([`AnimationController::has_passed`]); false
/// without a controller.
#[doc(alias = "func_80101E14")]
pub fn has_passed<W: AnimationWorld>(world: &W, actor: ActorIndex, time: f32) -> bool {
    world
        .animations()
        .of_actor(world.actors().get(actor))
        .is_some_and(|controller| controller.has_passed(time))
}

#[cfg(test)]
mod playback_tests {
    use super::*;

    #[test]
    fn an_entry_flag_is_a_mask_of_the_flags_word() {
        let flags = AnimationEntryFlags(AnimationEntryFlags::LOOP | AnimationEntryFlags::FROM_END);
        assert!(flags.has(AnimationEntryFlags::LOOP));
        assert!(flags.has(AnimationEntryFlags::FROM_END));
        assert!(!flags.has(AnimationEntryFlags::ONCE));
        assert!(!AnimationEntryFlags(0).has(AnimationEntryFlags::RANDOM_DIRECTION));
        assert!(flags.has(AnimationEntryFlags::LOOP | AnimationEntryFlags::ONCE));
    }

    #[test]
    fn the_flag_constants_are_the_twelve_bits() {
        let all = [
            AnimationEntryFlags::LOOP,
            AnimationEntryFlags::ONCE,
            AnimationEntryFlags::STOPPED,
            AnimationEntryFlags::FORWARD,
            AnimationEntryFlags::BACKWARD,
            AnimationEntryFlags::FROZEN,
            AnimationEntryFlags::FROM_START,
            AnimationEntryFlags::FROM_END,
            AnimationEntryFlags::NO_RESTART,
            AnimationEntryFlags::NO_TRANSITION,
            AnimationEntryFlags::RANDOM_START,
            AnimationEntryFlags::RANDOM_DIRECTION,
        ];
        for (bit, flag) in all.iter().enumerate() {
            assert_eq!(*flag, 1 << bit);
        }
    }
}

#[cfg(test)]
mod freeze_tests {
    use super::*;

    #[test]
    fn freezing_clears_the_animates_bit_and_nothing_else() {
        let mut actor = Actor::default();
        actor.behaviour.0 = 0xFFFF_FFFF;
        actor.freeze_animation(true);
        assert_eq!(actor.behaviour.0, !(1u32 << 27));
        assert!(!actor.behaviour.animates());
        actor.freeze_animation(false);
        assert_eq!(actor.behaviour.0, 0xFFFF_FFFF);
        actor.behaviour.0 = 0;
        actor.freeze_animation(false);
        assert_eq!(actor.behaviour.0, 1 << 27);
        actor.freeze_animation(true);
        assert_eq!(actor.behaviour.0, 0);
    }
}
