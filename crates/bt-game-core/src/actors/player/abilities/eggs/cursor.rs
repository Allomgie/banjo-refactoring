//! The egg cursor (`EggCursor`, `ba/egg/cursor.c`): the crosshair's position, mode, blink, alpha
//! and scale; it is drawn every frame and changes its mode when the aim opens, closes or fires.
//!
//! Equivalence decisions:
//! - The curve table (`D_80800690_baeggcursor`) holds one curve and three null entries; only the
//!   curve 0 is ever selected (the only writer of the byte is [`set_egg_cursor_mode`]'s literal),
//!   so the port's table holds the one curve and a lookup beyond it panics (N-1).
//! - The curve walk reads the point before the one it stops at: a curve whose first time is above
//!   the timer reads before the table (N-2, panic).
//! - The sprite renderer's six calls of the draw are one service call
//!   ([`FirstPersonServices::draw_cursor_sprite`](super::super::first_person::FirstPersonServices::draw_cursor_sprite)).

use crate::actors::player::abilities::first_person::FirstPersonBounds;
use crate::actors::player::{OptionalComponent, PlayerSlot, PlayersState};
use bt_core::math::float::truncate_to_i32;
use bt_core::math::scalar::remap_clamped;

/// U3 T3. +0x68 (0x1C bytes).
#[derive(Default)]
pub struct EggCursor {
    pub x: f32,
    pub y: f32,
    pub visible: bool,
    pub mode: EggCursorMode,
    pub enabled: u8,
    pub timer: f32,
    pub curve: u8,
    pub alpha: i32,
    pub scale: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
#[repr(u8)]
pub enum EggCursorMode {
    #[default]
    Off = 0,
    Idle = 1,
    Aiming = 2,
    Opening = 3,
    Closing = 4,
    Pulse = 5,
}

/// One point of a cursor curve.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CursorCurvePoint {
    /// The time the point is reached at.
    pub time: f32,
    /// The scale at that time; 0 ends the curve.
    pub value: f32,
}

/// U3 T6. The cursor's curves (`D_80800690_baeggcursor`, ROM content).
#[derive(Clone, Copy, Debug)]
pub struct CursorCurves(pub &'static [&'static [CursorCurvePoint]]);

/// The pulse's curve (`D_80800670_baeggcursor`).
const PULSE_CURVE: [CursorCurvePoint; 4] = [
    CursorCurvePoint {
        time: 0.0,
        value: 1.0,
    },
    CursorCurvePoint {
        time: 0.08,
        value: 0.5,
    },
    CursorCurvePoint {
        time: 0.3,
        value: 1.0,
    },
    CursorCurvePoint {
        time: 0.0,
        value: 0.0,
    },
];

/// The curves the game has.
pub const CURSOR_CURVES: CursorCurves = CursorCurves(&[&PULSE_CURVE]);

impl CursorCurves {
    /// The curve of an index (`func_80800000_baeggcursor`).
    ///
    /// # Panics
    ///
    /// "egg cursor: curve … is beyond the table" for an index the table does not have (N-1: the
    /// original reads past its table).
    #[must_use]
    #[doc(alias = "func_80800000_baeggcursor")]
    pub fn curve(&self, index: u8) -> &'static [CursorCurvePoint] {
        self.0
            .get(usize::from(index))
            .copied()
            .unwrap_or_else(|| panic!("egg cursor: curve {index} is beyond the table"))
    }
}

impl EggCursor {
    /// The cursor's mode (`baeggcursor_entrypoint_2`).
    #[must_use]
    #[doc(alias = "baeggcursor_entrypoint_2")]
    pub fn mode(&self) -> EggCursorMode {
        self.mode
    }

    /// Where the cursor is (`baeggcursor_entrypoint_3`; the original hands out two pointers).
    #[must_use]
    #[doc(alias = "baeggcursor_entrypoint_3")]
    pub fn position(&self) -> (f32, f32) {
        (self.x, self.y)
    }

    /// Stores the byte that enables the cursor's drawing (`baeggcursor_entrypoint_6`).
    #[doc(alias = "baeggcursor_entrypoint_6")]
    pub fn set_enabled(&mut self, enabled: u8) {
        self.enabled = enabled;
    }

    /// Whether the cursor is on screen in a mode other than off, idle and closing
    /// (`baeggcursor_entrypoint_9`).
    #[must_use]
    #[doc(alias = "baeggcursor_entrypoint_9")]
    pub fn is_active(&self) -> bool {
        !matches!(
            self.mode,
            EggCursorMode::Off | EggCursorMode::Idle | EggCursorMode::Closing
        )
    }

    /// Puts the cursor (`baeggcursor_entrypoint_10`).
    #[doc(alias = "baeggcursor_entrypoint_10")]
    pub fn set_position(&mut self, x: f32, y: f32) {
        self.x = x;
        self.y = y;
    }
}

/// Draws the crosshair on the player's own pane, when it is shown and enabled
/// (`baeggcursor_entrypoint_1`).
#[doc(alias = "baeggcursor_entrypoint_1")]
pub fn draw_egg_cursor<W: FirstPersonBounds>(world: &mut W, player: PlayerSlot) {
    let pane = world.current_pane();
    if world.pane_of(player) == pane
        && world.player(player).egg_cursor.visible
        && world.player(player).egg_cursor.enabled != 0
        && !world.cursor_hidden()
    {
        let cursor = &world.player(player).egg_cursor;
        let (scale, alpha) = (cursor.scale, cursor.alpha);
        let x = truncate_to_i32(cursor.x * 4.0);
        let y = truncate_to_i32(cursor.y * 4.0);
        world.draw_cursor_sprite(scale, alpha, x, y);
    }
}

/// Switches the cursor's mode (`baeggcursor_entrypoint_7`).
#[doc(alias = "baeggcursor_entrypoint_7")]
pub fn set_egg_cursor_mode<W: PlayersState>(
    world: &mut W,
    player: PlayerSlot,
    mode: EggCursorMode,
) {
    let cursor = &mut world.player_mut(player).egg_cursor;
    match cursor.mode {
        EggCursorMode::Off => {
            cursor.visible = false;
            cursor.enabled = 1;
        }
        EggCursorMode::Idle => {
            cursor.visible = true;
            cursor.alpha = 0x78;
        }
        EggCursorMode::Opening => cursor.alpha = 0x78,
        _ => {}
    }
    cursor.mode = mode;
    let block = world.player_mut(player);
    match mode {
        EggCursorMode::Off | EggCursorMode::Idle => {
            block.switches.set(OptionalComponent::EggCursor, 0);
            if block.egg_cursor.visible {
                block.egg_cursor.visible = false;
            }
        }
        EggCursorMode::Aiming => {
            block.switches.set(OptionalComponent::EggCursor, 1);
            block.egg_cursor.scale = 1.0;
            block.egg_cursor.alpha = 0x78;
        }
        EggCursorMode::Opening => {
            block.switches.set(OptionalComponent::EggCursor, 1);
            block.egg_cursor.timer = 0.3;
            block.egg_cursor.set_position(152.0, 114.0);
            block.egg_cursor.scale = 16.0;
            block.egg_cursor.alpha = 0;
        }
        EggCursorMode::Closing => {
            block.switches.set(OptionalComponent::EggCursor, 1);
            block.egg_cursor.timer = 0.2;
        }
        EggCursorMode::Pulse => {
            block.switches.set(OptionalComponent::EggCursor, 1);
            block.egg_cursor.timer = 0.0;
            block.egg_cursor.curve = 0;
        }
    }
}

/// The cursor's free step: the mode off (`baeggcursor_entrypoint_4`; the original is declared
/// `int` without a `return`).
#[doc(alias = "baeggcursor_entrypoint_4")]
pub fn free_egg_cursor<W: FirstPersonBounds>(world: &mut W, player: PlayerSlot) {
    set_egg_cursor_mode(world, player, EggCursorMode::Off);
}

/// The cursor's init: the mode byte zeroed, then the mode idle (`baeggcursor_entrypoint_5`).
#[doc(alias = "baeggcursor_entrypoint_5")]
pub fn init_egg_cursor<W: FirstPersonBounds>(world: &mut W, player: PlayerSlot) {
    world.player_mut(player).egg_cursor.mode = EggCursorMode::Off;
    set_egg_cursor_mode(world, player, EggCursorMode::Idle);
}

/// Starts the pulse when the cursor is in a mode other than off, idle and closing
/// (`baeggcursor_entrypoint_8`).
#[doc(alias = "baeggcursor_entrypoint_8")]
pub fn pulse_egg_cursor<W: FirstPersonBounds>(world: &mut W, player: PlayerSlot) {
    if world.player(player).egg_cursor.is_active() {
        set_egg_cursor_mode(world, player, EggCursorMode::Pulse);
    }
}

/// Walks a curve to the timer: the scale between the point before the timer and the one after
/// it, and whether the walk met the curve's end (the point with the value 0).
///
/// # Panics
///
/// "egg cursor: curve before its first point" when the timer is below the first point's time
/// (N-2: the original reads before its table).
fn walk_curve(curve: &[CursorCurvePoint], timer: f32) -> (f32, bool) {
    let mut index = 0;
    let mut ended = false;
    while curve[index].time <= timer {
        if curve[index].value == 0.0 {
            ended = true;
            break;
        }
        index += 1;
    }
    assert!(index > 0, "egg cursor: curve before its first point");
    let scale = remap_clamped(
        timer,
        curve[index - 1].time,
        curve[index].time,
        curve[index - 1].value,
        curve[index].value,
    );
    (scale, ended)
}

/// The frame's animation of the cursor's scale and alpha; ends a mode when its animation ends
/// (`baeggcursor_entrypoint_11`).
///
/// # Panics
///
/// As [`CursorCurves::curve`], and "egg cursor: curve before its first point" when the pulse's
/// timer is below the first point's time (N-2).
#[doc(alias = "baeggcursor_entrypoint_11")]
pub fn update_egg_cursor<W: FirstPersonBounds>(world: &mut W, player: PlayerSlot) {
    match world.player(player).egg_cursor.mode {
        EggCursorMode::Opening => {
            let timer = world.player(player).egg_cursor.timer;
            let scale = if timer < 0.1 {
                remap_clamped(timer, 0.0, 0.1, 1.0, 0.8)
            } else {
                remap_clamped(timer, 0.1, 0.3, 0.8, 16.0)
            };
            let cursor = &mut world.player_mut(player).egg_cursor;
            cursor.scale = scale;
            cursor.alpha = truncate_to_i32(remap_clamped(cursor.timer, 0.0, 0.3, 120.0, 0.0));
            let mut timer = cursor.timer;
            let done = world.frame_time().step_timer(&mut timer);
            world.player_mut(player).egg_cursor.timer = timer;
            if done {
                set_egg_cursor_mode(world, player, EggCursorMode::Aiming);
            }
        }
        EggCursorMode::Closing => {
            let cursor = &mut world.player_mut(player).egg_cursor;
            cursor.scale = remap_clamped(cursor.timer, 0.0, 0.2, 16.0, 1.0);
            cursor.alpha = truncate_to_i32(remap_clamped(cursor.timer, 0.0, 0.2, 0.0, 120.0));
            let mut timer = cursor.timer;
            let done = world.frame_time().step_timer(&mut timer);
            world.player_mut(player).egg_cursor.timer = timer;
            if done {
                set_egg_cursor_mode(world, player, EggCursorMode::Idle);
            }
        }
        EggCursorMode::Pulse => {
            let timer = world.player(player).egg_cursor.timer;
            let curve = CURSOR_CURVES.curve(world.player(player).egg_cursor.curve);
            let (scale, ended) = walk_curve(curve, timer);
            if ended {
                set_egg_cursor_mode(world, player, EggCursorMode::Aiming);
            }
            let mut timer = world.player(player).egg_cursor.timer;
            world.player_mut(player).egg_cursor.scale = scale;
            world.frame_time().count_up(&mut timer);
            world.player_mut(player).egg_cursor.timer = timer;
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_pulse_curve_has_the_one_curve() {
        assert_eq!(CURSOR_CURVES.curve(0).len(), 4);
    }

    #[test]
    #[should_panic(expected = "egg cursor: curve 1 is beyond the table")]
    fn a_curve_beyond_the_table_panics() {
        let _ = CURSOR_CURVES.curve(1);
    }

    #[test]
    fn the_walk_scales_between_the_points_around_the_timer() {
        let curve = CURSOR_CURVES.curve(0);
        let (scale, ended) = walk_curve(curve, 0.04);
        assert!(!ended);
        assert!(
            (scale - 0.75).abs() < 1e-6,
            "the halfway point of 1.0 to 0.5: {scale}"
        );
    }

    #[test]
    fn the_walk_meets_the_end_after_the_last_time() {
        let (scale, ended) = walk_curve(CURSOR_CURVES.curve(0), 0.5);
        assert!(ended);
        assert!(
            (scale - 1.0).abs() < 1e-6,
            "clamped to the point before the end: {scale}"
        );
    }

    #[test]
    #[should_panic(expected = "egg cursor: curve before its first point")]
    fn a_timer_before_the_first_point_panics() {
        let curve = [
            CursorCurvePoint {
                time: 0.5,
                value: 1.0,
            },
            CursorCurvePoint {
                time: 1.0,
                value: 0.0,
            },
        ];
        let _ = walk_curve(&curve, 0.25);
    }
}
