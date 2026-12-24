//! The flash at [Mingy Jongo](super)'s hand when he casts (`overlays/ch/evilmumbo.c`, target 4):
//! it grows bright, flickers, fades and is gone within two thirds of a second.
//!
//! | Original | Rust |
//! |---|---|
//! | `chevilmumbo_entrypoint_3` | [`entry`] |
//! | `func_8080398C_chevilmumbo` | [`draw`] |
//! | `func_80803A24_chevilmumbo` | [`set_step`] |
//! | `func_80803B28_chevilmumbo` | [`first_update`] |
//! | `func_80803B48_chevilmumbo` | [`on_remove`] |
//! | `func_80803B50_chevilmumbo` | [`update`] |
//! | `func_80803C88_chevilmumbo` | [`on_message`] |

use super::shared::{MingyPartsWorld, boss_of};
use super::{OVERLAY, fetch, marker_of, mingy, state_of};
use crate::actor_ids::MINGY_JONGO_FLASH;
use crate::interactables::kind_data;
use crate::kind::{ActorInfo, KindDataRef, KindEntry, KindState, local, local_mut};
use bt_core::math::float::truncate_to_i32;
use bt_core::math::scalar::remap_clamped;
use bt_core::math::vec3::Vec3;
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::draw::DrawHook;
use bt_game_core::actors::framework::kind::{ActorHook, MessageHook};
use bt_game_core::actors::framework::messages::Message;
use bt_game_core::actors::framework::world::ActorWorld;
use bt_render::gfx::display_list::DisplayList;

#[cfg(test)]
mod tests;

/// The descriptor of the flash (`D_8080458C_chevilmumbo`).
pub const DESCRIPTOR: KindDataRef = kind_data(OVERLAY, 0x8080_458C);

/// The steps of the flash (the territory word's kind state; no animation belongs to them).
pub mod step {
    /// It grows bright.
    pub const GROWING: u32 = 2;
    /// It flickers between two sizes.
    pub const FLICKERING: u32 = 3;
    /// It fades.
    pub const FADING: u32 = 4;
    /// It is over and removes itself.
    pub const DONE: u32 = 5;
}

const GROW_TIME: f32 = 0.3;
const FLICKER_TIME: f32 = 0.15;
const FADE_TIME: f32 = 0.2;
/// The timer of a fade that would last no time at all.
const SHORTEST_FADE: f32 = 0.01;
/// The two sizes of the flicker.
const LARGE: f32 = 1.0;
const SMALL: f32 = 0.75;
const RENDER_MODE: u32 = 2;

/// The local block (R-local).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FlashLocal {
    /// +0x28: the time left of the step.
    pub timer: f32,
    /// +0x2C: the brightness, 0 to 1.
    pub brightness: f32,
}

impl KindState for FlashLocal {}

fn flash_mut<W: ActorWorld>(world: &mut W, actor: ActorIndex) -> &mut FlashLocal {
    local_mut::<W, FlashLocal>(world, actor)
}

/// Draws the flash at the hand of its boss.
///
/// # Panics
///
/// If the flash has no boss or no marker.
#[doc(alias = "func_8080398C_chevilmumbo")]
pub fn draw<W: MingyPartsWorld>(world: &mut W, actor: ActorIndex, list: &mut DisplayList) {
    let boss = boss_of(world, actor);
    fetch(world, boss);
    let hand = mingy(world, boss).hand;
    world.actors_mut().get_mut(actor).position = hand;
    world.set_pre_draw_by_message(actor);
    let marker = marker_of(world, actor).expect("the flash has a marker");
    let model = world.model_of(marker);
    let this = world.actors().get(actor);
    let (position, scale) = (this.position, this.scale);
    let upright = Vec3::default();
    world.draw_model(list, Some(&position), Some(&upright), scale, None, model);
}

/// Starts a step with its time, brightness and size.
#[doc(alias = "func_80803A24_chevilmumbo")]
pub fn set_step<W: ActorWorld>(world: &mut W, actor: ActorIndex, step: u32) {
    match step {
        step::GROWING => {
            *flash_mut(world, actor) = FlashLocal {
                timer: GROW_TIME,
                brightness: 0.0,
            };
        }
        step::FLICKERING => {
            *flash_mut(world, actor) = FlashLocal {
                timer: FLICKER_TIME,
                brightness: 1.0,
            };
            world.actors_mut().get_mut(actor).scale = LARGE;
        }
        step::FADING => {
            let flash = flash_mut(world, actor);
            flash.timer = remap_clamped(flash.brightness, 0.0, 1.0, 0.0, FADE_TIME);
            if flash.timer == 0.0 {
                flash.timer += SHORTEST_FADE;
            }
            world.actors_mut().get_mut(actor).scale = LARGE;
        }
        step::DONE => flash_mut(world, actor).brightness = 0.0,
        _ => {}
    }
    let this = world.actors_mut().get_mut(actor);
    this.territory.set_kind_state(step);
}

/// The first update: the flash starts to grow.
#[doc(alias = "func_80803B28_chevilmumbo")]
pub fn first_update<W: ActorWorld>(world: &mut W, actor: ActorIndex) {
    set_step(world, actor, step::GROWING);
}

/// The removal: nothing to do.
#[doc(alias = "func_80803B48_chevilmumbo")]
pub fn on_remove<W: ActorWorld>(_world: &mut W, _actor: ActorIndex) {}

/// A frame of the step.
#[doc(alias = "func_80803B50_chevilmumbo")]
pub fn update<W: MingyPartsWorld>(world: &mut W, actor: ActorIndex) {
    match state_of(world, actor) {
        step::GROWING => {
            let flash = flash_mut(world, actor);
            flash.brightness = remap_clamped(flash.timer, 0.0, GROW_TIME, 1.0, 0.0);
            count_down(world, actor, step::FLICKERING);
        }
        step::FLICKERING => {
            let scale = &mut world.actors_mut().get_mut(actor).scale;
            *scale = if *scale == LARGE { SMALL } else { LARGE };
            count_down(world, actor, step::FADING);
        }
        step::FADING => {
            let flash = flash_mut(world, actor);
            flash.brightness = remap_clamped(flash.timer, 0.0, FADE_TIME, 0.0, 1.0);
            count_down(world, actor, step::DONE);
        }
        step::DONE => world.framework_mut().mark_for_deletion(actor),
        _ => {}
    }
}

/// Counts the step's time down; when it is out, the next step starts.
fn count_down<W: MingyPartsWorld>(world: &mut W, actor: ActorIndex, next: u32) {
    let mut timer = flash_mut(world, actor).timer;
    let done = world.step_timer(&mut timer);
    flash_mut(world, actor).timer = timer;
    if done {
        set_step(world, actor, next);
    }
}

/// Answers the pre-draw: the brightness is the alpha of the draw.
#[doc(alias = "func_80803C88_chevilmumbo")]
pub fn on_message<W: MingyPartsWorld>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    _argument: i32,
) -> i32 {
    if message != Message::PRE_DRAW {
        return 0;
    }
    let brightness = local::<W, FlashLocal>(world, actor).brightness;
    let alpha = remap_clamped(brightness, 0.0, 1.0, 0.0, 255.0);
    world.set_env_alpha(truncate_to_i32(alpha));
    world.set_render_mode(RENDER_MODE);
    1
}

/// The descriptor's second update: the path follower (`func_80105834`).
fn follow_path_hook<W: MingyPartsWorld>(world: &mut W, actor: ActorIndex) {
    world.follow_path(actor);
}

/// The descriptor's hooks: those of this module and the path follower.
pub fn info<W: MingyPartsWorld>() -> ActorInfo<W> {
    ActorInfo {
        actor_id: MINGY_JONGO_FLASH,
        update: Some(update::<W> as ActorHook<W>),
        alternative_update: Some(follow_path_hook::<W>),
        draw: Some(draw::<W> as DrawHook<W>),
        on_remove: Some(on_remove::<W>),
        first_update: Some(first_update::<W>),
        on_message: Some(on_message::<W> as MessageHook<W>),
        ..ActorInfo::default()
    }
}

/// The registry's entry of the flash: the descriptor and the hooks.
#[doc(alias = "chevilmumbo_entrypoint_3")]
pub fn entry<W: MingyPartsWorld>() -> KindEntry<W> {
    KindEntry {
        data: DESCRIPTOR,
        info: info::<W>,
    }
}
