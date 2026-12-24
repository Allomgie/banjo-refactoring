//! The platform of [Mingy Jongo](super)'s arena (`overlays/ch/evilmumbo.c`, target 3): it waits
//! out of sight at its raised place, slides to the origin when the boss's first line has ended and
//! back when the fight is over. Each move ends with a thud.
//!
//! | Original | Rust |
//! |---|---|
//! | `chevilmumbo_entrypoint_2` | [`entry`] |
//! | `func_8080362C_chevilmumbo` | [`enter_state`] |
//! | `func_80803700_chevilmumbo` | [`update`] |
//! | `func_80803918_chevilmumbo` | [`on_remove`] |
//! | `func_80803920_chevilmumbo` | [`first_update`] |
//! | `func_8080395C_chevilmumbo` | [`on_message`] |

use super::shared::MingyPartsWorld;
use super::{
    ARENA_DOWN, LINE_ENDED, OVERLAY, data, retry_flag, set_retry_flag, set_timer, set_visible,
    state_of, timer_of,
};
use crate::actor_ids::MINGY_JONGO_ARENA_PROP;
use crate::interactables::kind_data;
use crate::kind::{ActorInfo, KindDataRef, KindEntry, KindState, local, local_mut};
use bt_core::math::scalar::remap_clamped;
use bt_core::math::vec3::{Vec3, scale_into};
use bt_game_core::actors::framework::animation::playback::AnimationIndex;
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::draw::DrawHook;
use bt_game_core::actors::framework::kind::{ActorHook, MessageHook};
use bt_game_core::actors::framework::kit::audio::SoundDesc;
use bt_game_core::actors::framework::messages::Message;
use bt_game_core::actors::framework::world::ActorWorld;
use bt_game_core::subsystems::progress::GameFlag;
use bt_render::gfx::display_list::DisplayList;

#[cfg(test)]
mod tests;

/// The descriptor of the platform (`D_80804544_chevilmumbo`).
pub const DESCRIPTOR: KindDataRef = kind_data(OVERLAY, 0x8080_4544);

/// The states of the platform (the territory word's kind state).
pub mod state {
    use super::AnimationIndex;

    /// It waits out of sight at its raised place.
    pub const RAISED: AnimationIndex = AnimationIndex(1);
    /// It slides to the origin.
    pub const LOWERING: AnimationIndex = AnimationIndex(2);
    /// It lies at the origin.
    pub const LOWERED: AnimationIndex = AnimationIndex(3);
    /// It slides back to its raised place.
    pub const RAISING: AnimationIndex = AnimationIndex(4);
}

/// The game flag that lowers the platform, and the one that raises it: the boss sets them, the
/// platform clears each when it has arrived.
const LOWER: GameFlag = LINE_ENDED;
const RAISE: GameFlag = ARENA_DOWN;
const RAISED_AT: Vec3 = Vec3::new(-130.0, 0.0, -430.0);
/// The packed distances of the thud.
const THUD_DISTANCES: i32 = 0x1388_09C4;
/// The answer to the end of a shot.
const SHOT_ENDS_HERE: i32 = 3;

/// The ROM content of the platform.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ArenaPropData {
    /// `D_80804234_chevilmumbo`: the loop of a move.
    pub move_sound: SoundDesc,
    /// `D_80804538_chevilmumbo`: where the platform's sounds come from.
    pub sound_point: Vec3,
}

/// The local block (R-local).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ArenaPropLocal {
    /// +0x18: the raised place.
    pub raised_at: Vec3,
}

impl KindState for ArenaPropLocal {}

/// One of the platform's two moves.
#[derive(Clone, Copy)]
struct Slide {
    duration: f32,
    /// How far it is from the origin at the start and at the end (1.0: its raised place).
    from: f32,
    to: f32,
    /// The packed sound of its arrival.
    thud: i32,
    /// The state it arrives in.
    next: AnimationIndex,
}

const LOWER_SLIDE: Slide = Slide {
    duration: 2.5,
    from: 1.0,
    to: 0.0,
    thud: 0x6651_94CC,
    next: state::LOWERED,
};
const RAISE_SLIDE: Slide = Slide {
    duration: 3.0,
    from: 0.0,
    to: 1.0,
    thud: 0x7FEB_BCCC,
    next: state::RAISED,
};

/// Lifecycle bit 19 (`kind_latch_2`; the boss's retry flag): the move's thud is still to come.
fn set_thud_pending<W: ActorWorld>(world: &mut W, actor: ActorIndex, on: bool) {
    set_retry_flag(world, actor, on);
}

fn thud_pending<W: ActorWorld>(world: &W, actor: ActorIndex) -> bool {
    retry_flag(world, actor)
}

/// Enters a state: a move arms its thud; an arrival clears the flag that asked for the move and
/// puts the platform exactly at its place.
#[doc(alias = "func_8080362C_chevilmumbo")]
pub fn enter_state<W: MingyPartsWorld>(world: &mut W, actor: ActorIndex, new: AnimationIndex) {
    world.play_animation(actor, new);
    match AnimationIndex(state_of(world, actor)) {
        state::RAISING => set_thud_pending(world, actor, true),
        state::LOWERING => {
            set_visible(world, actor, true);
            set_thud_pending(world, actor, true);
        }
        state::LOWERED => {
            world.clear_progress_flag(LOWER);
            world.actors_mut().get_mut(actor).position = Vec3::default();
        }
        state::RAISED => {
            world.clear_progress_flag(RAISE);
            let raised_at = local::<W, ArenaPropLocal>(world, actor).raised_at;
            world.actors_mut().get_mut(actor).position = raised_at;
            set_visible(world, actor, false);
        }
        _ => {}
    }
    set_timer(world, actor, 0.0);
}

/// A frame: at rest the platform waits for its flag, else it slides on.
#[doc(alias = "func_80803700_chevilmumbo")]
pub fn update<W: MingyPartsWorld>(world: &mut W, actor: ActorIndex) {
    let delta = world.frame_delta();
    match AnimationIndex(state_of(world, actor)) {
        state::RAISED => {
            if world.progress_flag(LOWER) {
                enter_state(world, actor, state::LOWERING);
            }
        }
        state::LOWERING => slide(world, actor, LOWER_SLIDE, delta),
        state::LOWERED => {
            if world.progress_flag(RAISE) {
                enter_state(world, actor, state::RAISING);
            }
        }
        state::RAISING => slide(world, actor, RAISE_SLIDE, delta),
        _ => {}
    }
}

/// A frame of a move; after its time the thud and the state it arrives in.
fn slide<W: MingyPartsWorld>(world: &mut W, actor: ActorIndex, slide: Slide, delta: f32) {
    let ArenaPropData {
        move_sound,
        sound_point,
    } = data(world).arena_prop;
    let time = timer_of(world, actor);
    if time <= slide.duration {
        let raised_at = local::<W, ArenaPropLocal>(world, actor).raised_at;
        let share = remap_clamped(time, 0.0, slide.duration, slide.from, slide.to);
        let position = &mut world.actors_mut().get_mut(actor).position;
        scale_into(position, &raised_at, share);
        set_timer(world, actor, time + delta);
        world.update_loop_sound(actor, &sound_point, true, move_sound);
        return;
    }
    if thud_pending(world, actor) {
        world.play_packed_positional_sound(slide.thud, &sound_point, THUD_DISTANCES);
        set_thud_pending(world, actor, false);
    }
    enter_state(world, actor, slide.next);
}

/// The removal: nothing to do.
#[doc(alias = "func_80803918_chevilmumbo")]
pub fn on_remove<W: ActorWorld>(_world: &mut W, _actor: ActorIndex) {}

/// The first update: the platform waits at its raised place.
#[doc(alias = "func_80803920_chevilmumbo")]
pub fn first_update<W: MingyPartsWorld>(world: &mut W, actor: ActorIndex) {
    local_mut::<W, ArenaPropLocal>(world, actor).raised_at = RAISED_AT;
    enter_state(world, actor, state::RAISED);
}

/// Answers the end of a shot: shots end at the platform.
#[doc(alias = "func_8080395C_chevilmumbo")]
pub fn on_message<W: ActorWorld>(
    _world: &mut W,
    _actor: ActorIndex,
    message: Message,
    _argument: i32,
) -> i32 {
    if message == Message::SHOT_END {
        SHOT_ENDS_HERE
    } else {
        0
    }
}

/// The descriptor's draw: the standard draw (`func_80101870`).
fn draw_hook<W: MingyPartsWorld>(world: &mut W, actor: ActorIndex, list: &mut DisplayList) {
    world.set_standard_draw(actor, list);
}

/// The descriptor's second update: the path follower (`func_80105834`).
fn follow_path_hook<W: MingyPartsWorld>(world: &mut W, actor: ActorIndex) {
    world.follow_path(actor);
}

/// The descriptor's hooks: those of this module, the path follower and the standard draw.
pub fn info<W: MingyPartsWorld>() -> ActorInfo<W> {
    ActorInfo {
        actor_id: MINGY_JONGO_ARENA_PROP,
        update: Some(update::<W> as ActorHook<W>),
        alternative_update: Some(follow_path_hook::<W>),
        draw: Some(draw_hook::<W> as DrawHook<W>),
        on_remove: Some(on_remove::<W>),
        first_update: Some(first_update::<W>),
        on_message: Some(on_message::<W> as MessageHook<W>),
        ..ActorInfo::default()
    }
}

/// The registry's entry of the platform: the descriptor and the hooks.
#[doc(alias = "chevilmumbo_entrypoint_2")]
pub fn entry<W: MingyPartsWorld>() -> KindEntry<W> {
    KindEntry {
        data: DESCRIPTOR,
        info: info::<W>,
    }
}
