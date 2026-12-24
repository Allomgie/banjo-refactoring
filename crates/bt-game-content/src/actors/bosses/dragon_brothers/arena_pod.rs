//! The four pods around the arena of the [dragon brothers](super) (`ch/dragonbrothers.c`, actor
//! 0x378): the dragon raises them when it fights. An egg of the player's that lands in an open pod
//! is thrown on at the dragon as an [egg shot](super::egg_shot).
//!
//! | Original | Rust |
//! |---|---|
//! | `chdragonbrothers_entrypoint_1` | [`entry`] |
//! | `func_80803574_chdragonbrothers` | [`first_update`] |
//! | `func_808036E4_chdragonbrothers` | [`on_remove`] |
//! | `func_808036EC_chdragonbrothers` | [`set_state`] |
//! | `func_808037B0_chdragonbrothers` | [`egg_landed`] |
//! | `func_808038AC_chdragonbrothers` | [`update`] |
//! | `func_80803DC4_chdragonbrothers` | [`on_message`] |
//! | `func_80803EFC_chdragonbrothers` | [`draw`] |

use super::shared::{
    DragonPartsServices, brother_beaten, dragon_of, join_dragon, take_brother_from_map,
};
use super::{
    FIRST_PLACEMENT, OVERLAY, POD_HITS, PodCommand, argument_marker, dragon, dragon_mut, pods_open,
    position, state, yaw,
};
use crate::interactables::kind_data;
use crate::kind::{ActorInfo, KindDataRef, KindEntry, KindState, local, local_mut};
use bt_core::math::vec3::{Vec3, add, rotate_y, set_xz_direction_keep_y};
use bt_game_core::actors::framework::animation::playback::AnimationIndex;
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::kind::ActorId;
use bt_game_core::actors::framework::kit::audio::SoundDesc;
use bt_game_core::actors::framework::markers::{HandlersRef, set_collidable};
use bt_game_core::actors::framework::messages::{Message, send_to_marker};
use bt_game_core::actors::framework::spawn::spawn_at_actor;
use bt_game_core::actors::framework::world::ActorWorld;
use bt_game_core::actors::player::abilities::eggs::common::is_egg;
use bt_render::gfx::display_list::DisplayList;

/// The actor id the pods are registered under.
pub const ARENA_POD: ActorId = ActorId(0x378);
/// Where the descriptor lies: `D_8080574C_chdragonbrothers`.
pub const ARENA_POD_DATA: KindDataRef = kind_data(OVERLAY, 0x8080_574C);

/// The states of a pod: the animation entries of its table.
pub mod states {
    use bt_game_core::actors::framework::animation::playback::AnimationIndex;

    /// Out of the fight, below its place.
    pub const LOWERED: AnimationIndex = AnimationIndex(1);
    pub const RISING: AnimationIndex = AnimationIndex(2);
    pub const OPENING: AnimationIndex = AnimationIndex(3);
    /// Waiting for an egg.
    pub const OPEN: AnimationIndex = AnimationIndex(4);
    /// Throwing an egg on.
    pub const THROWING: AnimationIndex = AnimationIndex(5);
    pub const CLOSING: AnimationIndex = AnimationIndex(6);
    /// As [`CLOSING`]; nothing puts a pod into it.
    pub const CLOSING_AGAIN: AnimationIndex = AnimationIndex(7);
    /// Going down, and waiting there.
    pub const SINKING: AnimationIndex = AnimationIndex(8);
    /// Going down out of sight, and waiting there.
    pub const HIDING: AnimationIndex = AnimationIndex(9);
}

use states::*;

/// How far below its place a lowered pod waits, and a hidden one.
const LOWERED_DEPTH: f32 = 310.0;
const HIDDEN_DEPTH: f32 = 450.0;
/// The speeds a pod starts to rise and to sink with.
const RISE_SPEED: f32 = 200.0;
const SINK_SPEED: f32 = 400.0;
/// The share of its speed a pod loses in a second at the end of its way up, and gains going down.
const BRAKING: f32 = 3.5;
const GAINING: f32 = 1.5;
/// How far the pods stand from the arena's middle, and the angle between two of them.
const CIRCLE: f32 = 2700.0;
const QUARTER_TURN: i32 = 90;
/// The marker kind before the first egg's: an egg's type is the distance from it.
const BEFORE_FIRST_EGG: u32 = 0x26B;
/// The pitch an egg shot leaves a pod with, and the one it would turn to.
const THROW_PITCH: f32 = 153.5;
const THROW_TARGET_PITCH: f32 = 63.5;
/// The model part that shows the pod's inside.
const INSIDE_PART: i32 = 1;

/// The ROM content of the pods.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ArenaPodData {
    /// An egg lands in the pod (`D_8080543C`).
    pub egg_sound: SoundDesc,
    /// Where an egg shot starts, before the pod's turn (`D_80805740`).
    pub throw_offset: Vec3,
}

/// The pod's local block.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ArenaPodLocal {
    /// Where the pod was placed: the height it rises to.
    pub home: Vec3,
    /// How fast it rises or sinks, in units per second.
    pub speed: f32,
}

impl KindState for ArenaPodLocal {}

/// The pods' descriptor.
pub fn info<W: DragonPartsServices>() -> ActorInfo<W> {
    ActorInfo {
        actor_id: ARENA_POD,
        update: Some(update::<W>),
        alternative_update: Some(|world, actor| world.follow_path(actor)),
        draw: Some(draw::<W>),
        on_remove: Some(on_remove::<W>),
        handlers: Some(HandlersRef::DAMAGEABLE),
        first_update: Some(first_update::<W>),
        on_message: Some(on_message::<W>),
        ..ActorInfo::default()
    }
}

/// The registry's entry of the pods.
#[doc(alias = "chdragonbrothers_entrypoint_1")]
pub fn entry<W: DragonPartsServices>() -> KindEntry<W> {
    KindEntry {
        data: ARENA_POD_DATA,
        info: info::<W>,
    }
}

/// Which of the four pods it is.
fn pod_index<W: ActorWorld>(world: &W, actor: ActorIndex) -> usize {
    world.actors().get(actor).behaviour.placement_value() as usize
}

/// What the dragon tells the pod.
fn command<W: ActorWorld>(world: &W, actor: ActorIndex) -> PodCommand {
    dragon(world, dragon_of(world, actor)).pod_commands[pod_index(world, actor)]
}

fn home_height<W: ActorWorld>(world: &W, actor: ActorIndex) -> f32 {
    local::<W, ArenaPodLocal>(world, actor).home.y
}

/// The pod takes its place on the circle, lowered; after its dragon's defeat it is gone.
#[doc(alias = "func_80803574_chdragonbrothers")]
pub fn first_update<W: DragonPartsServices>(world: &mut W, actor: ActorIndex) {
    let this = world.actors_mut().get_mut(actor);
    let pod = this.behaviour.placement_value();
    this.behaviour
        .set_placement_value(pod.wrapping_sub(FIRST_PLACEMENT));
    let home = this.position;
    this.position.y = home.y - LOWERED_DEPTH;
    local_mut::<W, ArenaPodLocal>(world, actor).home = home;
    take_brother_from_map(world, actor);
    if brother_beaten(world, actor) {
        world.framework_mut().mark_for_deletion(actor);
        return;
    }
    join_dragon(world, actor);
    let this = world.actors_mut().get_mut(actor);
    let yaw = (this.behaviour.placement_value().cast_signed() * QUARTER_TURN) as f32;
    set_xz_direction_keep_y(&mut this.position, yaw, CIRCLE);
    this.rotation.y = yaw;
}

/// The removal: nothing to do.
#[doc(alias = "func_808036E4_chdragonbrothers")]
pub fn on_remove<W: ActorWorld>(_world: &mut W, _actor: ActorIndex) {}

/// Puts the pod into a state. Only an open pod can be hit.
#[doc(alias = "func_808036EC_chdragonbrothers")]
pub fn set_state<W: DragonPartsServices>(
    world: &mut W,
    actor: ActorIndex,
    new_state: AnimationIndex,
) {
    if state(world, actor) == OPEN {
        set_collidable(world, actor, false);
    }
    world.play_animation(actor, new_state);
    match state(world, actor) {
        RISING => local_mut::<W, ArenaPodLocal>(world, actor).speed = RISE_SPEED,
        OPEN => {
            set_collidable(world, actor, true);
        }
        THROWING => world.actors_mut().get_mut(actor).timer = 0.0,
        SINKING | HIDING => local_mut::<W, ArenaPodLocal>(world, actor).speed = SINK_SPEED,
        _ => {}
    }
}

/// An egg has landed in the pod: an open pod throws it on, unless the eggs it has thrown and those
/// on their way already are enough to close it.
#[doc(alias = "func_808037B0_chdragonbrothers")]
pub fn egg_landed<W: DragonPartsServices>(world: &mut W, actor: ActorIndex, marker_kind: u32) {
    let boss = dragon_of(world, actor);
    let pod = pod_index(world, actor);
    let state_of_fight = dragon(world, boss);
    let eggs = i32::from(state_of_fight.pod_hits[pod]) + i32::from(state_of_fight.eggs_at_pod[pod]);
    if eggs >= i32::from(POD_HITS)
        || !matches!(state(world, actor), OPEN | THROWING)
        || !pods_open(world, boss)
    {
        return;
    }
    let sound = world.content().bosses.dragon_brothers.arena_pod.egg_sound;
    let position = position(world, actor);
    world.play_one_shot(actor, Some(&position), sound);
    let presentation = &mut world.actors_mut().get_mut(actor).presentation;
    presentation.set_kind_index(marker_kind.wrapping_sub(BEFORE_FIRST_EGG));
    let egg_type = presentation.kind_index();
    dragon_mut(world, boss).last_egg_type = egg_type as u8;
    set_state(world, actor, THROWING);
    let eggs = &mut dragon_mut(world, boss).eggs_at_pod[pod];
    *eggs = eggs.wrapping_add(1);
}

/// A frame of the pod.
#[doc(alias = "func_808038AC_chdragonbrothers")]
pub fn update<W: DragonPartsServices>(world: &mut W, actor: ActorIndex) {
    let delta = world.frame_delta();
    show_by_height(world, actor);
    let home = home_height(world, actor);
    let state = state(world, actor);
    match state {
        RISING => return rise(world, actor, delta),
        OPENING => {
            if world.is_stopped(actor) {
                set_state(world, actor, OPEN);
            }
            return;
        }
        THROWING => return throw(world, actor),
        CLOSING | CLOSING_AGAIN if !world.is_stopped(actor) => return,
        SINKING => sink(world, actor, delta, home - LOWERED_DEPTH, home - 75.0),
        HIDING => {
            let bottom = home - HIDDEN_DEPTH;
            sink(world, actor, delta, bottom, bottom - 150.0);
        }
        _ => {}
    }
    if let Some(next) = next_state(state, command(world, actor)) {
        set_state(world, actor, next);
    }
}

/// Where a command of the dragon's leads from a state that listens to it.
fn next_state(state: AnimationIndex, command: PodCommand) -> Option<AnimationIndex> {
    match (state, command) {
        (LOWERED | SINKING | HIDING, PodCommand::RAISED) => Some(RISING),
        (LOWERED | OPEN | CLOSING | CLOSING_AGAIN | SINKING, PodCommand::HIDDEN) => Some(HIDING),
        (OPEN | HIDING, PodCommand::LOWERED) => Some(CLOSING),
        (CLOSING | CLOSING_AGAIN, PodCommand::LOWERED) => Some(SINKING),
        _ => None,
    }
}

/// Shows the pod above the depth of a hidden one, and its inside above that of a lowered one.
fn show_by_height<W: ActorWorld>(world: &mut W, actor: ActorIndex) {
    let home = home_height(world, actor);
    let this = world.actors_mut().get_mut(actor);
    let height = this.position.y;
    this.lifecycle.set_visible(height > home - HIDDEN_DEPTH);
    this.lifecycle.set_kind_latch(height > home - LOWERED_DEPTH);
}

/// The pod rises to its home, slower at the end, and opens there.
fn rise<W: DragonPartsServices>(world: &mut W, actor: ActorIndex, delta: f32) {
    let ArenaPodLocal { home, speed } = *local(world, actor);
    let height = &mut world.actors_mut().get_mut(actor).position.y;
    if *height >= home.y {
        set_state(world, actor, OPENING);
        return;
    }
    *height += speed * delta;
    if home.y - 40.0 < *height {
        local_mut::<W, ArenaPodLocal>(world, actor).speed *= 1.0 - BRAKING * delta;
    }
    play_move_sound(world, actor);
}

/// The pod sinks to a height, ever faster while it is above another one.
fn sink<W: DragonPartsServices>(
    world: &mut W,
    actor: ActorIndex,
    delta: f32,
    bottom: f32,
    faster_above: f32,
) {
    let speed = local::<W, ArenaPodLocal>(world, actor).speed;
    let height = &mut world.actors_mut().get_mut(actor).position.y;
    if *height <= bottom {
        return;
    }
    let lower = *height - speed * delta;
    *height = lower.max(bottom);
    if faster_above < lower {
        local_mut::<W, ArenaPodLocal>(world, actor).speed *= 1.0 + GAINING * delta;
    }
    play_move_sound(world, actor);
}

/// The grinding of a moving pod.
fn play_move_sound<W: DragonPartsServices>(world: &mut W, actor: ActorIndex) {
    let sound = world.content().bosses.dragon_brothers.move_sound;
    let position = position(world, actor);
    world.update_loop_sound(actor, &position, true, sound);
}

/// A frame of the throw: half way through its animation the egg shot is asked for, if the pod is
/// drawn; the pod opens again when the animation has ended.
fn throw<W: DragonPartsServices>(world: &mut W, actor: ActorIndex) {
    if world.has_passed(actor, 0.5) {
        let this = world.actors().get(actor);
        let egg_type = this.presentation.kind_index();
        if this.activity.drawn_this_frame() {
            world.defer_message(actor, egg_type);
        }
    }
    if world.is_stopped(actor) {
        if world.actors().get(actor).timer > 0.0 {
            let delta = world.frame_delta();
            world.actors_mut().get_mut(actor).timer -= delta;
        } else {
            set_state(world, actor, OPEN);
        }
    }
}

/// Throws the egg on: an egg shot starts from the pod, of the egg's type and the pod's number.
///
/// # Panics
///
/// If the egg shot could not be spawned (the original writes through the null pointer).
fn spawn_egg_shot<W: DragonPartsServices>(world: &mut W, actor: ActorIndex) {
    let mut offset = world
        .content()
        .bosses
        .dragon_brothers
        .arena_pod
        .throw_offset;
    let start = offset;
    rotate_y(&mut offset, &start, yaw(world, actor));
    let egg = spawn_at_actor(world, super::egg_shot::EGG_SHOT, actor)
        .expect("the pod's egg shot is spawned");
    let pod = world.actors().get(actor);
    let from = pod.position;
    let egg_type = pod.presentation.kind_index();
    let number = pod.behaviour.placement_value();
    let egg = world.actors_mut().get_mut(egg);
    egg.rotation.x = THROW_PITCH;
    egg.target_pitch = THROW_TARGET_PITCH;
    egg.presentation.set_kind_index(egg_type);
    egg.behaviour.set_placement_value(number);
    add(&mut egg.position, &from, &offset);
}

/// Answers its own deferred message with the throw, and an egg that touches it by taking it.
#[doc(alias = "func_80803DC4_chdragonbrothers")]
pub fn on_message<W: DragonPartsServices>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    argument: i32,
) -> i32 {
    match message {
        Message::AFTER_LOOP => spawn_egg_shot(world, actor),
        Message::TOUCHED => {
            let toucher = argument_marker(argument);
            if is_egg(world, toucher) {
                send_to_marker(world, toucher, Message::OWNER_GONE, 0);
                let kind = world.markers().get(toucher).packed.kind();
                egg_landed(world, actor, kind);
            }
        }
        _ => return 0,
    }
    1
}

/// Draws the pod, with its inside when it is raised.
#[doc(alias = "func_80803EFC_chdragonbrothers")]
pub fn draw<W: DragonPartsServices>(world: &mut W, actor: ActorIndex, list: &mut DisplayList) {
    let shows_inside = world.actors().get(actor).lifecycle.kind_latch();
    world.set_part_selector(INSIDE_PART, i32::from(shows_inside));
    world.set_standard_draw(actor, list);
}

#[cfg(test)]
mod tests;
