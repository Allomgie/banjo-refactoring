//! `subsystems::ui::screen_adjust` (TU `ch/screenadjust.c`, overlay `chscreenadjust`, five functions): the options
//! screen's picture offset, moved with the stick, stored in the global settings and drawn as two sets of corner
//! brackets (kind 0x1E8). Wave 4d, unit `l4/screen_text`, plan `plans/4d/l4/screen_text.md` F12 to F15.
//!
//! The actor's local block (+0x18) holds the offset as two floats ([`ScreenAdjust`]); the settings keep it as two
//! integers (`glglobalsettings_entrypoint_5` and `_6`, one service method each: [`ScreenAdjustServices`]).
//!
//! **Equivalence decisions.**
//!
//! - \[D\] `func_8080016C` passes the actor as a third argument to the settings' `screen_offset`, which ignores
//!   it; dropped. The two out-parameters become a returned pair ([`ScreenAdjustServices::screen_offset`]).
//! - \[E\] The settings' two entry points are services, not the ported `progress::global_settings` functions: those
//!   need the world of the whole progress state and the video backend, and are verified by their own unit; here
//!   their arguments and results are what is compared.
//! - \[E\] The offset goes to the settings truncated to an `int` (`truncate_to_i32`: a NaN offset (a NaN stick)
//!   stops where the console stops).
//! - The kind's other descriptor fields are stage F's; [`kind`] sets the actor id and the three hooks.

use crate::actors::framework::array::{Actor, ActorIndex};
use crate::actors::framework::draw::DrawHook;
use crate::actors::framework::kind::{ActorId, ActorInfo, MessageHook};
use crate::actors::framework::messages::Message;
use crate::actors::framework::world::ActorWorld;
use bt_core::math::float::truncate_to_i32;
use bt_core::math::scalar::abs_f32;
use bt_core::time::FrameTime;
use bt_render::gfx::display_list::DisplayList;

/// The kind's actor id.
pub const SCREEN_ADJUST_ACTOR: ActorId = ActorId(0x1E8);
/// The message that asks the actor to reload the settings' offset.
pub const RELOAD_OFFSET: Message = Message(0x95);
/// The stick's dead zone: an axis at or below it does not move the picture.
const DEAD_ZONE: f32 = 0.05;
/// Pixels per second at full stick.
const SPEED: f32 = 64.0;
/// The horizontal limits of the offset.
const X_LIMITS: (f32, f32) = (-32.0, 32.0);
/// The vertical limits of the offset.
const Y_LIMITS: (f32, f32) = (-40.0, 24.0);
/// The outer guide brackets: the rectangle (left, top, right, bottom), the arm's length and the thickness.
const OUTER_RECT: [i32; 4] = [0, 0, 0x130, 0xE4];
const OUTER_ARM: i32 = 0x40;
const OUTER_THICKNESS: i32 = 0xA;
/// The inner guide brackets.
const INNER_RECT: [i32; 4] = [0x20, 0x20, 0x110, 0xC4];
const INNER_ARM: i32 = 0x20;
const INNER_THICKNESS: i32 = 5;
/// The brackets' colour (red, green, blue): red.
const RED: [i32; 3] = [0xFF, 0, 0];
/// The pad the stick is read from.
const PAD: usize = 0;

/// T2 \[fixed\]. The screen adjust's local block (+0x18): the offset in pixels.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ScreenAdjust {
    /// The offset's x and y.
    pub offset: [f32; 2],
}

impl ScreenAdjust {
    /// Reads the block of an actor.
    pub fn of(actor: &Actor) -> Self {
        let float = |word: usize| {
            f32::from_be_bytes(
                actor.local[4 * word..4 * word + 4]
                    .try_into()
                    .expect("four bytes"),
            )
        };
        ScreenAdjust {
            offset: [float(0), float(1)],
        }
    }

    /// Stores the block into an actor.
    pub fn store(&self, actor: &mut Actor) {
        for (word, value) in self.offset.iter().enumerate() {
            actor.local[4 * word..4 * word + 4].copy_from_slice(&value.to_be_bytes());
        }
    }
}

/// The callees of the screen adjust that lie outside the TU, one method each.
pub trait ScreenAdjustServices {
    /// The frame's time step (`func_800D8FF8`).
    fn frame_time(&self) -> &FrameTime;
    /// `func_80016068`: the normalised stick of a pad.
    fn stick(&mut self, pad: usize) -> [f32; 2];
    /// `glglobalsettings_entrypoint_6`: stores the screen offset.
    fn set_screen_offset(&mut self, x: i32, y: i32);
    /// `glglobalsettings_entrypoint_5`: the stored screen offset.
    fn screen_offset(&mut self) -> (i32, i32);
    /// `func_800BC474`: fills a rectangle (left, top, width, height) with a colour.
    #[allow(clippy::too_many_arguments)]
    fn fill_rectangle(
        &mut self,
        gfx: &mut DisplayList,
        left: i32,
        top: i32,
        width: i32,
        height: i32,
        red: i32,
        green: i32,
        blue: i32,
    );
}

/// What the screen adjust needs of a world.
pub trait ScreenAdjustBounds: ActorWorld + ScreenAdjustServices {}

impl<W: ActorWorld + ScreenAdjustServices> ScreenAdjustBounds for W {}

/// F12. The kind's descriptor: the actor id and the three hooks (the rest is stage F's).
#[doc(alias = "chscreenadjust_entrypoint_0")]
#[doc(alias = "_chscreenadjust_entrypoint_0")]
pub fn kind<W: ScreenAdjustBounds>() -> ActorInfo<W> {
    let update: fn(&mut W, ActorIndex) = update::<W>;
    let draw: DrawHook<W> = draw::<W>;
    let on_message: MessageHook<W> = on_message::<W>;
    ActorInfo {
        actor_id: SCREEN_ADJUST_ACTOR,
        update: Some(update),
        draw: Some(draw),
        on_message: Some(on_message),
        ..ActorInfo::default()
    }
}

/// Moves one axis with its stick value: an axis beyond the dead zone adds `stick * time * speed` (the sign is
/// the speed's), then the result is clamped to the limits.
fn move_axis(offset: f32, stick: f32, time: f32, speed: f32, limits: (f32, f32)) -> f32 {
    let mut offset = offset;
    if abs_f32(stick) > DEAD_ZONE {
        offset += stick * time * speed;
    }
    if offset < limits.0 {
        limits.0
    } else if offset > limits.1 {
        limits.1
    } else {
        offset
    }
}

/// F13. The update: the stick moves the offset (x with `+64`, y with `-64` pixels per second at full stick) within
/// its limits, and the settings get it truncated.
///
/// # Panics
///
/// If the offset is NaN or does not fit an `int` (the console's float-to-int trap).
#[doc(alias = "func_80800000_chscreenadjust")]
pub fn update<W: ScreenAdjustBounds>(world: &mut W, actor: ActorIndex) {
    let time = world.frame_time().delta();
    let stick = world.stick(PAD);
    let mut block = ScreenAdjust::of(world.actors().get(actor));
    block.offset[0] = move_axis(block.offset[0], stick[0], time, SPEED, X_LIMITS);
    block.offset[1] = move_axis(block.offset[1], stick[1], time, -SPEED, Y_LIMITS);
    block.store(world.actors_mut().get_mut(actor));
    world.set_screen_offset(
        truncate_to_i32(block.offset[0]),
        truncate_to_i32(block.offset[1]),
    );
}

/// F14. The message hook: the message 0x95 loads the settings' offset into the block and answers 1; any other
/// message answers 0.
#[doc(alias = "func_8080016C_chscreenadjust")]
pub fn on_message<W: ScreenAdjustBounds>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    _argument: i32,
) -> i32 {
    if message != RELOAD_OFFSET {
        return 0;
    }
    let (x, y) = world.screen_offset();
    ScreenAdjust {
        offset: [x as f32, y as f32],
    }
    .store(world.actors_mut().get_mut(actor));
    1
}

/// F15. Draws the four corner brackets of a rectangle (left, top, right, bottom): for each corner, a horizontal
/// and a vertical arm.
#[doc(alias = "func_808001E0_chscreenadjust")]
pub fn draw_brackets<W: ScreenAdjustBounds>(
    world: &mut W,
    gfx: &mut DisplayList,
    rect: [i32; 4],
    arm: i32,
    thickness: i32,
    colour: [i32; 3],
) {
    let [left, top, right, bottom] = rect;
    let [red, green, blue] = colour;
    let mut fill = |x: i32, y: i32, width: i32, height: i32| {
        world.fill_rectangle(gfx, x, y, width, height, red, green, blue);
    };
    fill(left, top, arm, thickness);
    fill(left, top, thickness, arm);
    fill(right - arm, top, arm, thickness);
    fill(right - thickness, top, thickness, arm);
    fill(left, bottom - thickness, arm, thickness);
    fill(left, bottom - arm, thickness, arm);
    fill(right - arm, bottom - thickness, arm, thickness);
    fill(right - thickness, bottom - arm, thickness, arm);
}

/// F15. The draw hook: the outer and then the inner guide brackets.
#[doc(alias = "func_8080037C_chscreenadjust")]
pub fn draw<W: ScreenAdjustBounds>(world: &mut W, _actor: ActorIndex, gfx: &mut DisplayList) {
    draw_brackets(world, gfx, OUTER_RECT, OUTER_ARM, OUTER_THICKNESS, RED);
    draw_brackets(world, gfx, INNER_RECT, INNER_ARM, INNER_THICKNESS, RED);
}

#[cfg(test)]
mod tests;
