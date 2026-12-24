//! A kind's animation table and the actor's controller (`core2/1EDB4D0.c`,
//! `animation.md` C10 to C35, F12 to F35). The types of the table (T1 to T4,
//! T13) are here. Step K0-g1 ported the actor's freeze (`func_80102190`,
//! [`Actor::freeze_animation`]); step K1 ports the table-driven start
//! (`func_80102394`, `func_80101BE0`, `func_80101F64`, `func_80101FDC`,
//! `func_80102424`) and one reader of the actor's controller
//! (`func_80101E14`). The rest step ports the other readers and setters of
//! the actor's controller (F21 to F34), the three readers of a table entry
//! (F18 to F20), the chance-gated play (F17) and the speed-driven duration
//! (F27); the vertex pose outside the draw (F36) is in
//! [`posing`](super::posing).
//!
//! - **\[E\]** The functions of F21 to F34 are free functions over the world
//!   and the actor's index: the controller is not a part of the actor, and a
//!   method would need the pool as a parameter at every call of wave 5. An
//!   actor without a controller gives the default of the reader (0, 0.0,
//!   false) and is left as it is by a setter.
//! - **\[E\]** `func_80101D4C` and `func_80101D7C` differ in one constant and
//!   are merged into [`set_playback_type`]; `func_80102078` and
//!   `func_801020A8` stay two functions ([`set_transition_duration`],
//!   [`set_default_transition_duration`]).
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
use crate::subsystems::cheats::{Cheat, CheatWorld};
use bt_core::math::rng::Rng;
use bt_render::animation::AnimationEvaluator;
use bt_render::animation::controller::{
    AnimationController, DEFAULT_TRANSITION_SECONDS, Direction, PlaybackType,
};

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

    /// These flags and those of `extra`.
    fn with(self, extra: u16) -> Self {
        Self(self.0 | extra)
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
    play_entry(world, actor, index, 0);
}

/// Plays entry `index` of the kind's table as [`play_animation`] does, but as
/// if the entry had the flag [`AnimationEntryFlags::NO_TRANSITION`]: the
/// actor's controller goes to the animation at once.
///
/// The original has no such function: `ch/dino/boss.c` sets the flag in its
/// own table for the time of one call of `func_80102424` and clears it again.
/// The port's tables are ROM content and do not change.
///
/// # Panics
///
/// As [`play_animation`].
pub fn play_animation_without_transition<W>(world: &mut W, actor: ActorIndex, index: AnimationIndex)
where
    W: AnimationWorld + EngineWorld,
{
    play_entry(world, actor, index, AnimationEntryFlags::NO_TRANSITION);
}

/// The body of [`play_animation`]; the flags of `extra` are added to the
/// entry's wherever they are read.
fn play_entry<W>(world: &mut W, actor: ActorIndex, index: AnimationIndex, extra: u16)
where
    W: AnimationWorld + EngineWorld,
{
    let table = animation_table_of(world, actor);
    if let Some(table) = table
        && controller_of(world, actor).is_some()
    {
        let flags = entry_of(world, table, index).flags.with(extra);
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
        let flags = entry_of(world, table, index).flags.with(extra);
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

/// The actor's controller, to read.
fn controller_ref<W: AnimationWorld>(
    world: &W,
    actor: ActorIndex,
) -> Option<&AnimationController<W>> {
    world.animations().of_actor(world.actors().get(actor))
}

/// Sets the duration of the actor's controller; an actor without one is left
/// as it is.
#[doc(alias = "func_80101CDC")]
pub fn set_duration<W: AnimationWorld>(world: &mut W, actor: ActorIndex, duration: f32) {
    if let Some(controller) = controller_of(world, actor) {
        controller.set_duration(duration);
    }
}

/// The duration of the actor's controller; 0.0 without one.
#[doc(alias = "func_80101D0C")]
pub fn duration<W: AnimationWorld>(world: &W, actor: ActorIndex) -> f32 {
    controller_ref(world, actor).map_or(0.0, |controller| controller.duration())
}

/// Sets the playback type of the actor's controller. The original has one
/// function for [`PlaybackType::Once`] (`func_80101D4C`) and one for
/// [`PlaybackType::Loop`] (`func_80101D7C`).
#[doc(alias = "func_80101D4C")]
#[doc(alias = "func_80101D7C")]
pub fn set_playback_type<W: AnimationWorld>(
    world: &mut W,
    actor: ActorIndex,
    playback: PlaybackType,
) {
    if let Some(controller) = controller_of(world, actor) {
        controller.set_playback_type(playback);
    }
}

/// Sets whether the actor's controller loops its animation. The original
/// keeps the lowest bit of its `s32` parameter; its one caller passes 0 (O5).
#[doc(alias = "func_80101DAC")]
pub fn set_looping<W: AnimationWorld>(world: &mut W, actor: ActorIndex, looping: bool) {
    if let Some(controller) = controller_of(world, actor) {
        controller.set_looping(looping);
    }
}

/// Whether the actor's controller has stopped
/// ([`AnimationController::is_stopped`]); false without one.
#[doc(alias = "func_80101DDC")]
pub fn is_stopped<W: AnimationWorld>(world: &W, actor: ActorIndex) -> bool {
    controller_ref(world, actor).is_some_and(|controller| controller.is_stopped())
}

/// The first of `times` the actor's controller has passed
/// ([`has_passed`]), as its place in the slice; `None` if it has passed none
/// (and for an empty slice). The original walks a list that ends at -1.0 and
/// returns the place plus one, 0 for none; the slice is the part before the
/// terminator (the adapter maps the result to the original's).
#[doc(alias = "func_80101E4C")]
pub fn first_passed<W: AnimationWorld>(
    world: &W,
    actor: ActorIndex,
    times: &[f32],
) -> Option<usize> {
    times
        .iter()
        .position(|&time| has_passed(world, actor, time))
}

/// Sets the animation timer of the actor's controller and then its timer, to
/// the same value ([`AnimationController::set_animation_timer`],
/// [`AnimationController::set_timer`]).
#[doc(alias = "func_80101EE4")]
pub fn set_timer<W: AnimationWorld>(world: &mut W, actor: ActorIndex, timer: f32) {
    if let Some(controller) = controller_of(world, actor) {
        controller.set_animation_timer(timer);
        controller.set_timer(timer);
    }
}

/// The animation timer of the actor's controller; 0.0 without one.
#[doc(alias = "func_80101F24")]
pub fn timer<W: AnimationWorld>(world: &W, actor: ActorIndex) -> f32 {
    controller_ref(world, actor).map_or(0.0, |controller| controller.animation_timer())
}

/// The duration of entry `index` of the kind's table; 0.0 for a kind without a
/// table.
///
/// # Panics
///
/// If the index lies beyond the table.
#[doc(alias = "func_8010203C")]
pub fn entry_duration<W: AnimationWorld>(
    world: &mut W,
    actor: ActorIndex,
    index: AnimationIndex,
) -> f32 {
    animation_table_of(world, actor).map_or(0.0, |table| entry_of(world, table, index).duration)
}

/// Sets the duration of the smooth transition into the actor's animation.
#[doc(alias = "func_80102078")]
pub fn set_transition_duration<W: AnimationWorld>(world: &mut W, actor: ActorIndex, seconds: f32) {
    if let Some(controller) = controller_of(world, actor) {
        controller.set_transition_duration(seconds);
    }
}

/// Sets the duration of the smooth transition to the default of a new
/// controller ([`DEFAULT_TRANSITION_SECONDS`]).
#[doc(alias = "func_801020A8")]
pub fn set_default_transition_duration<W: AnimationWorld>(world: &mut W, actor: ActorIndex) {
    set_transition_duration(world, actor, DEFAULT_TRANSITION_SECONDS);
}

/// Turns the smooth transition of the actor's controller on or off. The
/// original tests its parameter against 1; every caller passes 0 (O5).
#[doc(alias = "func_801020DC")]
pub fn set_smooth_transition<W: AnimationWorld>(world: &mut W, actor: ActorIndex, smooth: bool) {
    if let Some(controller) = controller_of(world, actor) {
        controller.set_smooth_transition(smooth);
    }
}

/// Plays entry `animation` ([`play_animation`]) if the frame counter masked
/// with `frame_mask` is `frame_value` and a random draw of probability
/// `chance` succeeds (the draw is made only when the frame test passes).
/// `None` (the original's -1) plays nothing but still counts as played.
/// Returns whether the two tests passed.
///
/// # Panics
///
/// As [`play_animation`].
#[doc(alias = "func_80102128")]
pub fn play_animation_randomly<W>(
    world: &mut W,
    actor: ActorIndex,
    frame_mask: i32,
    frame_value: i32,
    chance: f32,
    animation: Option<AnimationIndex>,
) -> bool
where
    W: AnimationWorld + EngineWorld,
{
    if world.frame_counter().masked(frame_mask) != frame_value || !world.rng_mut().chance(chance) {
        return false;
    }
    if let Some(index) = animation {
        play_animation(world, actor, index);
    }
    true
}

/// Whether entry `index` of the kind's table has an animation (the kind has a
/// table and the entry's animation is not 0).
///
/// # Panics
///
/// If the index lies beyond the table.
#[doc(alias = "func_801021BC")]
pub fn has_animation_entry<W: AnimationWorld>(
    world: &mut W,
    actor: ActorIndex,
    index: AnimationIndex,
) -> bool {
    animation_table_of(world, actor)
        .is_some_and(|table| entry_of(world, table, index).animation != 0)
}

/// The id of the animation the actor's controller plays
/// ([`AnimationController::animation_id`]); 0 without a controller.
#[doc(alias = "func_801022E4")]
pub fn animation_id<W: AnimationWorld>(world: &W, actor: ActorIndex) -> i32 {
    controller_ref(world, actor).map_or(0, |controller| controller.animation_id())
}

/// Whether the animation timer of the actor's controller is between `start`
/// and `end`, both ends included; false without a controller.
#[doc(alias = "func_80102320")]
pub fn timer_within<W: AnimationWorld>(world: &W, actor: ActorIndex, start: f32, end: f32) -> bool {
    controller_ref(world, actor).is_some_and(|controller| {
        let timer = controller.animation_timer();
        start <= timer && timer <= end
    })
}

/// The flags of entry `index` of the kind's table; none (0) for a kind
/// without a table.
///
/// # Panics
///
/// If the index lies beyond the table.
#[doc(alias = "func_801023E4")]
pub fn entry_flags<W: AnimationWorld>(
    world: &mut W,
    actor: ActorIndex,
    index: AnimationIndex,
) -> AnimationEntryFlags {
    animation_table_of(world, actor).map_or(AnimationEntryFlags(0), |table| {
        entry_of(world, table, index).flags
    })
}

/// Sets the duration of the actor's animation from a speed: below 100 the
/// base, from 100 on the base plus the slope times the excess; at least the
/// minimum. With cheat 8 on, the speed counts one and a half times.
#[doc(alias = "func_801026CC")]
pub fn set_duration_by_speed<W>(
    world: &mut W,
    actor: ActorIndex,
    duration: SpeedDuration,
    speed: f32,
) where
    W: AnimationWorld + CheatWorld,
{
    let speed = if world.cheat_active(Cheat(8)) {
        speed * 1.5
    } else {
        speed
    };
    let seconds = if speed < 100.0 {
        duration.base
    } else {
        (speed - 100.0) * duration.per_unit + duration.base
    };
    let seconds = if seconds < duration.minimum {
        duration.minimum
    } else {
        seconds
    };
    set_duration(world, actor, seconds);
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

#[cfg(test)]
mod rest_tests {
    use super::*;
    use crate::actors::framework::animation::ActorAnimations;
    use crate::actors::framework::animation::pool::acquire_animation;
    use crate::actors::framework::array::Actors;
    use crate::actors::framework::kind::{ActorInfo, KindRef};
    use crate::actors::framework::world::Framework;
    use bt_assets::anim::AnimationSettings;
    use bt_core::time::{FrameCounter, FrameTime};
    use bt_render::animation::pose_cache::PoseCache;
    use bt_render::animation::{PoseBuffers, PoseHandle};

    /// A world with one actor and the pool of controllers, whose pose buffers
    /// and animation assets are never asked for.
    struct World {
        framework: Framework,
        animations: ActorAnimations<Self>,
        cache: PoseCache,
        settings: AnimationSettings,
        rng: Rng,
        counter: FrameCounter,
        cheat: bool,
        cheats_asked: Vec<i32>,
        /// The kind of the actor, once a test gives it one.
        kind: Option<ActorInfo<Self>>,
        table: Vec<AnimationEntry>,
    }

    impl World {
        fn new() -> World {
            let mut animations = ActorAnimations::default();
            animations.init();
            World {
                framework: Framework {
                    actors: Actors::from_actors(vec![Default::default()]),
                    ..Framework::default()
                },
                animations,
                cache: PoseCache::new(),
                settings: AnimationSettings::new(0),
                rng: Rng::default(),
                counter: FrameCounter::from_frames(0),
                cheat: false,
                cheats_asked: Vec::new(),
                kind: None,
                table: Vec::new(),
            }
        }
    }

    impl ActorWorld for World {
        unreached_actor_world!("the unit-test world of the animation rest");
        fn framework(&self) -> &Framework {
            &self.framework
        }
        fn framework_mut(&mut self) -> &mut Framework {
            &mut self.framework
        }
        fn kind_info(&mut self, _: KindRef) -> &ActorInfo<Self> {
            self.kind.as_ref().expect("the test gives the actor a kind")
        }
    }

    impl EngineWorld for World {
        fn actor_lighting(&self) -> &bt_render::model::actor_lighting::ActorLighting {
            unreachable!("nothing is lit")
        }
        fn actor_lighting_mut(&mut self) -> &mut bt_render::model::actor_lighting::ActorLighting {
            unreachable!("nothing is lit")
        }
        fn rng_mut(&mut self) -> &mut Rng {
            &mut self.rng
        }
        fn timed_calls_mut(&mut self) -> &mut bt_core::time::TimedQueue<Self> {
            unreachable!("no timed calls")
        }
        fn frame_time(&self) -> &FrameTime {
            unreachable!("no frame time")
        }
        fn frame_counter(&self) -> &FrameCounter {
            &self.counter
        }
        fn matrix_stack_mut(&mut self) -> &mut bt_core::math::matrix_stack::MatrixStack {
            unreachable!("no matrix stack")
        }
        fn pose_cache_mut(&mut self) -> &mut PoseCache {
            &mut self.cache
        }
        fn animation_settings(&self) -> &AnimationSettings {
            &self.settings
        }
        fn model_points(
            &self,
            _: bt_render::model::settings::ModelPointsHandle,
        ) -> &bt_render::model::points::ModelPoints {
            unreachable!("no point buffers")
        }
        fn add_model_points(
            &mut self,
            _: bt_render::model::points::ModelPoints,
        ) -> bt_render::model::settings::ModelPointsHandle {
            unreachable!("no point buffers")
        }
        fn remove_model_points(
            &mut self,
            _: bt_render::model::settings::ModelPointsHandle,
        ) -> bt_render::model::points::ModelPoints {
            unreachable!("no point buffers")
        }
        unreached_engine_input!("the unit-test world of the animation rest");

        #[allow(unused_variables)]
        fn frame_throttle_mut(&mut self) -> &mut bt_core::time::FrameThrottle {
            unreachable!("EngineWorld::frame_throttle_mut is not called by this test world")
        }
        #[allow(unused_variables)]
        fn frame_pacing_mut(&mut self) -> &mut bt_core::time::FramePacing {
            unreachable!("EngineWorld::frame_pacing_mut is not called by this test world")
        }
        #[allow(unused_variables)]
        fn age_pose_buffers(&mut self) {
            unreachable!("EngineWorld::age_pose_buffers is not called by this test world")
        }
        #[allow(unused_variables)]
        fn release_pose_buffers(&mut self) {
            unreachable!("EngineWorld::release_pose_buffers is not called by this test world")
        }
    }

    impl PoseBuffers for World {
        type Buffer = ();
        fn allocate_pose(&mut self) -> PoseHandle {
            unreachable!("never asked")
        }
        fn release_pose(&mut self, _: PoseHandle) {
            unreachable!("never asked")
        }
        fn pose_buffer(&mut self, _: PoseHandle) -> Self::Buffer {
            unreachable!("never asked")
        }
        fn reset_pose_to_identity(&mut self, _: Self::Buffer) {
            unreachable!("never asked")
        }
        fn blend_poses(&mut self, _: Self::Buffer, _: Self::Buffer, _: Self::Buffer, _: f32) {
            unreachable!("never asked")
        }
    }

    impl AnimationEvaluator for World {
        type Asset = ();
        fn animation_asset(&mut self, _: i16) -> Self::Asset {
            unreachable!("never asked")
        }
        fn evaluate_animation(&mut self, _: Self::Asset, _: f32, _: bool, _: Self::Buffer) {
            unreachable!("never asked")
        }
    }

    impl AnimationWorld for World {
        fn animations(&self) -> &ActorAnimations<Self> {
            &self.animations
        }
        fn animations_mut(&mut self) -> &mut ActorAnimations<Self> {
            &mut self.animations
        }
        fn actors_and_animations_mut(
            &mut self,
        ) -> (
            &mut crate::actors::framework::array::Actors,
            &mut ActorAnimations<Self>,
        ) {
            (&mut self.framework.actors, &mut self.animations)
        }
        fn animation_table(&self, _: AnimationTableRef) -> &[AnimationEntry] {
            &self.table
        }
    }

    impl CheatWorld for World {
        k0d_cheat_world_stubs!("the K0-D additions");
        fn cheat_active(&mut self, cheat: Cheat) -> bool {
            self.cheats_asked.push(cheat.0);
            self.cheat
        }
    }

    const ACTOR: ActorIndex = ActorIndex(0);

    fn controller(world: &World) -> &AnimationController<World> {
        world
            .animations()
            .of_actor(world.actors().get(ACTOR))
            .expect("the actor has a controller")
    }

    const KIND: KindRef = KindRef(0);
    const TABLE: AnimationTableRef = AnimationTableRef(0);

    /// A world whose actor has a controller and a kind with these entries.
    fn world_with_table(table: Vec<AnimationEntry>) -> World {
        let mut world = World::new();
        world.kind = Some(ActorInfo {
            animations: Some(TABLE),
            ..ActorInfo::default()
        });
        world.table = table;
        world.framework.actors.get_mut(ACTOR).kind = Some(KIND);
        acquire_animation(&mut world, ACTOR);
        world
    }

    #[test]
    fn an_entry_without_transition_plays_as_with_the_flag_in_the_table() {
        let entry = |flags| AnimationEntry {
            duration: 2.0,
            animation: 0x163,
            flags: AnimationEntryFlags(flags),
        };
        const ONCE: u16 = AnimationEntryFlags::ONCE | AnimationEntryFlags::FROZEN;
        type Play = fn(&mut World, ActorIndex, AnimationIndex);
        let played = |play: Play, flags: u16| {
            let mut world = world_with_table(vec![entry(0), entry(flags)]);
            play(&mut world, ACTOR, AnimationIndex(1));
            // The table stays as it is.
            assert_eq!(world.table[1], entry(flags));
            let actor = world.actors().get(ACTOR);
            assert_eq!(actor.territory.kind_state(), 1);
            let controller = controller(&world);
            assert_eq!(controller.animation_id(), 0x163);
            let playback = controller.playback_type();
            (controller.smooth_transition(), playback, actor.behaviour)
        };

        let without = played(play_animation_without_transition, ONCE);
        let flagged = ONCE | AnimationEntryFlags::NO_TRANSITION;
        assert_eq!(without, played(play_animation, flagged));
        assert_eq!((without.0, without.1), (false, PlaybackType::Once));

        let smooth = played(play_animation, ONCE);
        assert_eq!(smooth, (true, without.1, without.2));
    }

    #[test]
    fn an_actor_without_a_controller_reads_defaults_and_ignores_setters() {
        let mut world = World::new();
        set_duration(&mut world, ACTOR, 2.0);
        set_playback_type(&mut world, ACTOR, PlaybackType::Once);
        set_looping(&mut world, ACTOR, true);
        set_timer(&mut world, ACTOR, 0.5);
        set_transition_duration(&mut world, ACTOR, 1.0);
        set_default_transition_duration(&mut world, ACTOR);
        set_smooth_transition(&mut world, ACTOR, true);
        set_duration_by_speed(
            &mut world,
            ACTOR,
            SpeedDuration {
                base: 1.0,
                per_unit: 0.0,
                minimum: 0.0,
            },
            10.0,
        );
        assert_eq!(duration(&world, ACTOR), 0.0);
        assert_eq!(timer(&world, ACTOR), 0.0);
        assert_eq!(animation_id(&world, ACTOR), 0);
        assert!(!is_stopped(&world, ACTOR));
        assert!(!has_passed(&world, ACTOR, 0.5));
        assert!(!timer_within(&world, ACTOR, 0.0, 1.0));
        assert_eq!(first_passed(&world, ACTOR, &[0.1, 0.2]), None);
        assert_eq!(first_passed(&world, ACTOR, &[]), None);
        assert!(world.actors().get(ACTOR).animation.is_none());
    }

    #[test]
    fn the_setters_reach_the_actors_controller_and_the_readers_read_it() {
        let mut world = World::new();
        acquire_animation(&mut world, ACTOR);
        set_duration(&mut world, ACTOR, 2.5);
        assert_eq!(duration(&world, ACTOR), 2.5);
        set_playback_type(&mut world, ACTOR, PlaybackType::Once);
        assert_eq!(controller(&world).playback_type(), PlaybackType::Once);
        set_playback_type(&mut world, ACTOR, PlaybackType::Loop);
        assert_eq!(controller(&world).playback_type(), PlaybackType::Loop);
        set_looping(&mut world, ACTOR, false);
        assert!(!controller(&world).looping());
        set_looping(&mut world, ACTOR, true);
        assert!(controller(&world).looping());
        set_smooth_transition(&mut world, ACTOR, false);
        assert!(!controller(&world).smooth_transition());
        set_transition_duration(&mut world, ACTOR, 0.75);
        assert_eq!(controller(&world).transition_duration(), 0.75);
        set_default_transition_duration(&mut world, ACTOR);
        assert_eq!(controller(&world).transition_duration(), 0.2);
    }

    #[test]
    fn the_timer_is_set_twice_and_the_window_includes_both_ends() {
        let mut world = World::new();
        acquire_animation(&mut world, ACTOR);
        set_timer(&mut world, ACTOR, 0.5);
        assert_eq!(timer(&world, ACTOR), 0.5);
        assert_eq!(controller(&world).timer(), 0.5);
        assert!(timer_within(&world, ACTOR, 0.5, 0.5));
        assert!(timer_within(&world, ACTOR, 0.25, 0.5));
        assert!(timer_within(&world, ACTOR, 0.5, 0.75));
        assert!(!timer_within(&world, ACTOR, 0.5001, 1.0));
        assert!(!timer_within(&world, ACTOR, 0.0, 0.4999));
        assert!(!timer_within(&world, ACTOR, 0.75, 0.25));
    }

    #[test]
    fn the_speed_picks_the_base_below_100_and_the_slope_from_100_on() {
        let speed_duration = SpeedDuration {
            base: 2.0,
            per_unit: 0.01,
            minimum: 1.0,
        };
        let run = |cheat: bool, speed: f32, duration: SpeedDuration| {
            let mut world = World::new();
            acquire_animation(&mut world, ACTOR);
            world.cheat = cheat;
            set_duration_by_speed(&mut world, ACTOR, duration, speed);
            assert_eq!(world.cheats_asked, [8]);
            controller(&world).duration()
        };
        assert_eq!(run(false, 0.0, speed_duration), 2.0);
        assert_eq!(run(false, 99.99, speed_duration), 2.0);
        assert_eq!(run(false, 100.0, speed_duration), 2.0);
        assert_eq!(run(false, 150.0, speed_duration), 2.5);
        // Cheat 8: the speed counts one and a half times (a speed of 100
        // becomes 150; the cheat's threshold is a speed of 66.666664).
        assert_eq!(run(true, 100.0, speed_duration), 2.5);
        assert_eq!(run(true, 66.666664, speed_duration), 2.0);
        // The minimum is the floor of the result.
        let falling = SpeedDuration {
            base: 0.5,
            per_unit: -0.01,
            minimum: 1.0,
        };
        assert_eq!(run(false, 50.0, falling), 1.0);
        assert_eq!(run(false, 300.0, falling), 1.0);
        let steep = SpeedDuration {
            base: 3.0,
            per_unit: -0.01,
            minimum: 1.0,
        };
        assert_eq!(run(false, 250.0, steep), 1.5);
    }

    #[test]
    fn the_chance_is_drawn_only_when_the_frame_test_passes() {
        let mut world = World::new();
        world.counter = FrameCounter::from_frames(0b101);
        let seed = world.rng.primary.seed;
        assert!(!play_animation_randomly(
            &mut world, ACTOR, 0b11, 0b00, 1.0, None
        ));
        assert_eq!(
            world.rng.primary.seed, seed,
            "no draw for a failed frame test"
        );
        assert!(play_animation_randomly(
            &mut world, ACTOR, 0b11, 0b01, 1.0, None
        ));
        assert_ne!(world.rng.primary.seed, seed, "one draw for the chance");
        // A chance of 0 never succeeds, but still draws.
        let seed = world.rng.primary.seed;
        assert!(!play_animation_randomly(
            &mut world, ACTOR, 0b11, 0b01, 0.0, None
        ));
        assert_ne!(world.rng.primary.seed, seed);
    }
}
