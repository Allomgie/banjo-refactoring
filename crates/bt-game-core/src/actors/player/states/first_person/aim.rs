//! `actors::player::states::first_person::aim` (TU `bs/firstp.c`): the egg cursor's state
//! machine, the pitch and the automatic pitch of the first person.
//!
//! Wave 4d's step K-S5 ported the functions the cycle's other units call forward: the cursor's
//! request and its five changes ([`request_cursor`]), the aim flag ([`set_cursor_aim`]), the
//! pitch's reset ([`reset_pitch`]) and the automatic pitch's target and state
//! ([`auto_pitch_target`], [`set_auto_pitch`]). Unit s5/aim ported the rest of the aim: the
//! cursor's toggle and movement ([`update_cursor`]), the stick trends ([`update_trends`],
//! [`StickTrend::push`]), the pitch ([`update_pitch`]), the yaw ([`update_yaw`]) and the automatic
//! pitch's look-ahead ([`update_auto_pitch`]). The cursor, the pitch and the automatic pitch are
//! fields of [`FirstPersonMemory`](super::FirstPersonMemory); the cursor's display is the
//! player's egg cursor (4c). What the aim asks of the game and the player's neighbours (the
//! input, the floor, the map's segment query, the retrace count) is the narrow trait
//! [`AimServices`].
//!
//! Equivalence decisions:
//! - The cursor's four requests are the closed enum [`CursorRequest`] (the original's `switch`
//!   on the literals 0 to 3 ignores any other value; the callers pass literals).
//! - The functions that return through pointers return tuples or arrays (O6): [`aim_buttons`], [`step_key_axis`]; the segment query's buffers stay the caller's.
//! - `func_80801AC4` has no `return` and is void (its callers ignore the value \[D\]); `func_808069FC` has none either and returns the integrator's result (Q-4dS5-12).
//! - `func_80802438` stores its argument as a word; the callers pass 0 and 1, so the port takes
//!   a `bool`.

use super::movement::{MovementServices, halve_into_carry, set_movement_mode, spring_travel};
use super::{
    AutoPitch, FirstPersonStateBounds, MovementMode, StickTrend, character, memory, memory_mut,
    tables,
};
use crate::actors::player::abilities::eggs::cursor::{EggCursorMode, set_egg_cursor_mode};
use crate::actors::player::{PlayerSlot, PlayersState};
use crate::world::spatial::SurfaceFlags;
use bt_core::math::angle::slope_pitch_and_roll;
use bt_core::math::scalar::{abs_f32, clamp_symmetric, lerp_mirrored, sign_or_zero};
use bt_core::math::trig::{
    SinCos, atan2_degrees, normalize_degrees, normalize_degrees_signed, sin_cos_degrees,
};
use bt_core::math::vec3::{Vec3, add_scaled, length_squared_xz, length_xz, subtract};
use bt_input::mapping::ControllerButton;

/// The centre of the cursor's screen (`func_80801D70`'s literals).
const CURSOR_CENTRE: [f32; 2] = [152.0, 114.0];

/// What [`request_cursor`] asks of the cursor \[O2: closed, the four literals of the callers\].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CursorRequest {
    /// Closes the cursor and recentres it.
    Reset = 0,
    /// Opens the cursor.
    Start = 1,
    /// Parks an open cursor.
    Suspend = 2,
    /// Takes a parked cursor back.
    Resume = 3,
}

/// Changes the cursor's state (`func_80801B64`).
#[doc(alias = "func_80801B64_bsfirstp")]
pub fn request_cursor<W: PlayersState>(world: &mut W, player: PlayerSlot, request: CursorRequest) {
    match request {
        CursorRequest::Reset => reset_cursor(world, player),
        CursorRequest::Start => start_cursor(world, player),
        CursorRequest::Suspend => suspend_cursor(world, player),
        CursorRequest::Resume => resume_cursor(world, player),
    }
}

/// Closes the cursor: idle display, centred, state off (`func_80801BDC`).
#[doc(alias = "func_80801BDC_bsfirstp")]
pub fn reset_cursor<W: PlayersState>(world: &mut W, player: PlayerSlot) {
    set_egg_cursor_mode(world, player, EggCursorMode::Idle);
    recentre_cursor(world, player);
    memory_mut(world, player).cursor_state = 0;
}

/// Parks an open cursor: the state and the aim are saved and the cursor is idle
/// (`func_80801C18`). A cursor that is off or parked stays as it is.
#[doc(alias = "func_80801C18_bsfirstp")]
pub fn suspend_cursor<W: PlayersState>(world: &mut W, player: PlayerSlot) {
    let state = memory(world, player).cursor_state;
    if state == 0 || state == 2 {
        return;
    }
    set_egg_cursor_mode(world, player, EggCursorMode::Idle);
    let block = memory_mut(world, player);
    block.saved_cursor_state = state;
    block.cursor_state = 2;
    block.saved_cursor_aim = block.cursor_aim;
    block.cursor_aim = 0;
}

/// Takes a parked cursor back (`func_80801C74`): off stays off; on is recentred and gets its
/// aim back. Any other saved state, and a cursor that is not parked, change nothing.
#[doc(alias = "func_80801C74_bsfirstp")]
pub fn resume_cursor<W: PlayersState>(world: &mut W, player: PlayerSlot) {
    let block = memory_mut(world, player);
    if block.cursor_state != 2 {
        return;
    }
    match block.saved_cursor_state {
        0 => block.cursor_state = 0,
        1 => {
            block.cursor_state = 1;
            recentre_cursor(world, player);
            match memory(world, player).saved_cursor_aim {
                0 => {
                    set_egg_cursor_mode(world, player, EggCursorMode::Idle);
                    set_cursor_aim(world, player, false);
                }
                1 => {
                    set_egg_cursor_mode(world, player, EggCursorMode::Aiming);
                    set_cursor_aim(world, player, true);
                }
                _ => {}
            }
        }
        _ => {}
    }
}

/// Opens the cursor: on, the toggle at its first step, idle display, no aim
/// (`func_80801D30`).
#[doc(alias = "func_80801D30_bsfirstp")]
pub fn start_cursor<W: PlayersState>(world: &mut W, player: PlayerSlot) {
    let block = memory_mut(world, player);
    block.cursor_state = 1;
    block.cursor_toggle = 0;
    set_egg_cursor_mode(world, player, EggCursorMode::Idle);
    set_cursor_aim(world, player, false);
}

/// Puts the cursor in the middle of the screen and clears its blend and its edge push
/// (`func_80801D70`).
#[doc(alias = "func_80801D70_bsfirstp")]
pub fn recentre_cursor<W: PlayersState>(world: &mut W, player: PlayerSlot) {
    let block = memory_mut(world, player);
    block.cursor = CURSOR_CENTRE;
    block.cursor_blend = 0.0;
    block.edge_push = [0.0, 0.0];
    let [x, y] = CURSOR_CENTRE;
    world.player_mut(player).egg_cursor.set_position(x, y);
}

/// Sets whether the cursor aims (`func_80802438`).
#[doc(alias = "func_80802438_bsfirstp")]
pub fn set_cursor_aim<W: PlayersState>(world: &mut W, player: PlayerSlot, aims: bool) {
    memory_mut(world, player).cursor_aim = i32::from(aims);
}

/// Resets the pitch to the automatic pitch's target, without a rate (`func_808067B0`).
#[doc(alias = "func_808067B0_bsfirstp")]
pub fn reset_pitch<W: PlayersState>(world: &mut W, player: PlayerSlot) {
    let block = memory_mut(world, player);
    block.pitch = block.auto_pitch.target;
    block.pitch_rate = [0.0, 0.0];
}

/// The automatic pitch's target (`func_80809D94`).
#[must_use]
#[doc(alias = "func_80809D94_bsfirstp")]
pub fn auto_pitch_target<W: PlayersState>(world: &W, player: PlayerSlot) -> f32 {
    memory(world, player).auto_pitch.target
}

/// Sets the automatic pitch's state and clears its latch (`func_80809DA0`). State 0 is taken
/// only while the state is negative.
#[doc(alias = "func_80809DA0_bsfirstp")]
pub fn set_auto_pitch<W: PlayersState>(world: &mut W, player: PlayerSlot, state: i32) {
    let auto_pitch = &mut memory_mut(world, player).auto_pitch;
    if state == 0 && auto_pitch.state >= 0 {
        return;
    }
    auto_pitch.state = state;
    auto_pitch.latch = 0;
}

// ================================================================== tables and services

/// The aim's ROM tables (T1; D-11, R-1.10: no value of them is in the code): the two cursor
/// presets and the two toggle sounds.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AimTables {
    /// `D_8080A5D0` (96 bytes): the two presets of the cursor's movement, twelve floats each. A
    /// preset is two rows of six (range, margin and speed of both axes): the cursor's rest and
    /// its aiming.
    pub presets: [[f32; 12]; 2],
    /// `D_8080A630` (16 bytes): the script of the sound the cursor makes when it opens.
    pub opening_sound: Vec<i16>,
    /// `D_8080A640` (16 bytes): the script of the sound the cursor makes when it closes.
    pub closing_sound: Vec<i16>,
}

/// Which of the two toggle sounds [`AimServices::play_cursor_sound`] plays.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CursorSound {
    /// [`AimTables::opening_sound`].
    Opening,
    /// [`AimTables::closing_sound`].
    Closing,
}

/// What the aim asks of the rest of the game and of the player's neighbours, and the player's
/// data does not answer. The concrete world implements it by calling the owners.
pub trait AimServices {
    /// Whether the player's input is noticed (`func_800F424C`).
    fn is_noticeable(&mut self, player: PlayerSlot) -> bool;

    /// The state of the aim button (`func_80097B28`, the input record's seventh function): not
    /// 0 while the button is held.
    fn aim_button(&mut self, player: PlayerSlot) -> i32;

    /// Plays a toggle sound on the channel pool's category 12 without a position
    /// (`func_8010D930`); the owner passes the table's row by reference (O14).
    fn play_cursor_sound(&mut self, sound: CursorSound);

    /// The number of retraces of the frame (`func_800D8FEC`, `FrameTime::vi_frames`).
    fn vi_frames(&mut self) -> u32;

    /// The aspect ratio of the player's pane (`func_800A8AF0` of `func_800A4C68`).
    fn pane_aspect(&mut self, player: PlayerSlot) -> f32;

    /// Whether a button of the player's pad is held (`bakey_held`).
    fn key_held(&mut self, player: PlayerSlot, button: ControllerButton) -> bool;

    /// The stick's x (`bastick_getX`).
    fn stick_x(&mut self, player: PlayerSlot) -> f32;

    /// The stick's y (`bastick_getY`).
    fn stick_y(&mut self, player: PlayerSlot) -> f32;

    /// The flags of the floor's triangle (`func_80096628`).
    fn floor_flags(&mut self, player: PlayerSlot) -> SurfaceFlags;

    /// The normal of the floor (`func_800963C0`).
    fn floor_normal(&mut self, player: PlayerSlot) -> Vec3;

    /// The map's segment query (`func_800BEF00`, `map_segment_hit`): the flags of the triangle
    /// the segment from `from` to `to` hits first, which shortens `to` and writes the
    /// `normal`; `None` for no hit. The two buffers are the caller's (O6 exception: they are
    /// passed on to the query).
    fn segment_hit(
        &mut self,
        from: &Vec3,
        to: &mut Vec3,
        normal: &mut Vec3,
        skip: SurfaceFlags,
    ) -> Option<SurfaceFlags>;
}

/// The bound of the aim's functions: the first person's bundle, the mover's services (the
/// frame's time step) and the aim's own.
pub trait AimBounds: FirstPersonStateBounds + MovementServices + AimServices {}

impl<W> AimBounds for W where W: FirstPersonStateBounds + MovementServices + AimServices {}

/// The fixed step of the integrators: `1.0f / 30.0f`.
const FIXED_STEP: f32 = 1.0 / 30.0;

/// The bit of the floor's flags that is set on a floor the look-ahead does not count (27).
const FLOOR_SKIPS_SLOPE: u32 = 1 << 27;

/// The bit of the floor's flags (and of a hit triangle's) that makes the class 2 or 3 (28).
const FLOOR_STEEP: u32 = 1 << 28;

/// The surface flags the look-ahead's probe skips (`0x8020020` of the original).
const PROBE_SKIP: SurfaceFlags = SurfaceFlags(0x0802_0020);

// ================================================================== the cursor

/// Opens the cursor's session: no aim, then the cursor is reset (`func_80801AC4`; the original
/// is `int` without a `return`: its callers ignore the value \[D\]).
#[doc(alias = "func_80801AC4_bsfirstp")]
pub fn enter_cursor<W: PlayersState>(world: &mut W, player: PlayerSlot) {
    memory_mut(world, player).cursor_aim = 0;
    request_cursor(world, player, CursorRequest::Reset);
}

/// Closes the cursor's session: the cursor is reset (`func_80801AEC`).
#[doc(alias = "func_80801AEC_bsfirstp")]
pub fn leave_cursor<W: PlayersState>(world: &mut W, player: PlayerSlot) {
    request_cursor(world, player, CursorRequest::Reset);
}

/// Whether the cursor aims (`func_80802444`).
#[must_use]
#[doc(alias = "func_80802444_bsfirstp")]
pub fn cursor_aim<W: PlayersState>(world: &W, player: PlayerSlot) -> bool {
    memory(world, player).cursor_aim == 1
}

/// The aim button's two readings (`func_80801B0C`): both the same state, 0 and 0 while the
/// player's input is not noticed. The original is `int` without a `return` and hands both out
/// through pointers (O6).
#[doc(alias = "func_80801B0C_bsfirstp")]
pub fn aim_buttons<W: AimServices>(world: &mut W, player: PlayerSlot) -> (i32, i32) {
    if world.is_noticeable(player) {
        let state = world.aim_button(player);
        (state, state)
    } else {
        (0, 0)
    }
}

/// One frame of the open cursor (`func_80801DC0`): the toggle, the movement with the preset of
/// the control scheme and the angles; nothing while the cursor is off.
#[doc(alias = "func_80801DC0_bsfirstp")]
pub fn update_cursor<W: AimBounds>(world: &mut W, player: PlayerSlot) {
    let block = memory(world, player);
    if block.cursor_state == 1 || block.cursor_state == 2 {
        let preset = block.control_scheme;
        step_cursor_toggle(world, player);
        move_cursor(world, player, preset);
        project_cursor(world, player);
    }
}

/// The toggle's six steps (`func_80801E18`): 0 waits for the button; 1 opens the cursor and
/// waits for it to be active (the button released first goes to 3); 2 waits for the button's
/// release; 3 waits for the cursor to be active; 4 closes it; 5 waits for it to be closed.
#[doc(alias = "func_80801E18_bsfirstp")]
pub fn step_cursor_toggle<W: AimServices + PlayersState>(world: &mut W, player: PlayerSlot) {
    let (pressed, held) = aim_buttons(world, player);
    match memory(world, player).cursor_toggle {
        0 => {
            if pressed != 0 {
                let [x, y] = memory(world, player).cursor;
                memory_mut(world, player).cursor_toggle = 1;
                world.player_mut(player).egg_cursor.set_position(x, y);
                set_egg_cursor_mode(world, player, EggCursorMode::Opening);
                world.play_cursor_sound(CursorSound::Opening);
            }
        }
        1 => {
            if world.player(player).egg_cursor.is_active() {
                memory_mut(world, player).cursor_toggle = 2;
                set_cursor_aim(world, player, true);
            } else if held == 0 {
                memory_mut(world, player).cursor_toggle = 3;
            }
        }
        2 => {
            if held == 0 {
                memory_mut(world, player).cursor_toggle = 5;
                set_egg_cursor_mode(world, player, EggCursorMode::Closing);
                world.play_cursor_sound(CursorSound::Closing);
            }
        }
        3 => {
            if world.player(player).egg_cursor.is_active() {
                memory_mut(world, player).cursor_toggle = 4;
                set_cursor_aim(world, player, true);
            }
        }
        4 => {
            memory_mut(world, player).cursor_toggle = 5;
            set_egg_cursor_mode(world, player, EggCursorMode::Closing);
            world.play_cursor_sound(CursorSound::Closing);
        }
        5 if world.player(player).egg_cursor.mode() != EggCursorMode::Closing => {
            memory_mut(world, player).cursor_toggle = 0;
            set_cursor_aim(world, player, false);
        }
        _ => {}
    }
}

/// Moves the cursor towards the stick's target (`func_80801FD0`): the blend between the
/// preset's two rows follows the aim at 4 per second, the target is the stick's trend times the
/// range around the screen's centre, the cursor approaches it, and the edge push says how far
/// into the margin it is.
///
/// # Panics
///
/// For a preset beyond the two (`control_scheme`: the original reads past the table; only 0
/// is stored, the callers' domain is 0 and 1; a glitch candidate).
#[doc(alias = "func_80801FD0_bsfirstp")]
pub fn move_cursor<W: AimBounds>(world: &mut W, player: PlayerSlot, preset: i32) {
    let mut blend = memory(world, player).cursor_blend;
    let delta = world.unclamped_delta();
    match memory(world, player).cursor_aim {
        0 => {
            blend -= delta * 4.0;
            if blend < 0.0 {
                blend = 0.0;
            }
        }
        1 => {
            blend += delta * 4.0;
            if blend >= 1.0 {
                blend = 1.0;
            }
        }
        _ => {}
    }
    memory_mut(world, player).cursor_blend = blend;
    let row = usize::try_from(preset)
        .ok()
        .and_then(|row| tables(world).aim.presets.get(row))
        .unwrap_or_else(|| panic!("first_person: the cursor preset {preset} is outside the table"));
    let mix = |near: f32, far: f32| near + (far - near) * blend;
    let range = [mix(row[0], row[6]), mix(row[1], row[7])];
    let margin = [mix(row[2], row[8]), mix(row[3], row[9])];
    let speed = [mix(row[4], row[10]), mix(row[5], row[11])];
    let block = memory(world, player);
    let input = if block.cursor_state == 1 {
        [block.trends[2].curve, block.trends[3].curve]
    } else {
        [0.0, 0.0]
    };
    let target = [
        input[0] * range[0] + CURSOR_CENTRE[0],
        input[1] * range[1] + CURSOR_CENTRE[1],
    ];
    let frames = world.vi_frames();
    let mut cursor = memory(world, player).cursor;
    cursor[0] = approach_cursor(cursor[0], target[0], speed[0], frames);
    cursor[1] = approach_cursor(cursor[1], target[1], speed[1], frames);
    memory_mut(world, player).cursor = cursor;
    world
        .player_mut(player)
        .egg_cursor
        .set_position(cursor[0], cursor[1]);
    memory_mut(world, player).edge_push = [
        edge_push(cursor[0] - CURSOR_CENTRE[0], range[0], margin[0]),
        edge_push(cursor[1] - CURSOR_CENTRE[1], range[1], margin[1]),
    ];
}

/// Moves a value towards a target by the clamped fifth of the way, five times per retrace of
/// the frame; when the last step was smaller than 0.02 the value is the target
/// (`func_8080222C`; the original reads the retraces again for every step).
///
/// # Panics
///
/// With "first_person: cursor step without a frame" for no frame (the original reads its
/// last step, which was never written; `frames` is at least 1 in the game \[D\]).
#[must_use]
#[doc(alias = "func_8080222C_bsfirstp")]
pub fn approach_cursor(value: f32, target: f32, max_step: f32, frames: u32) -> f32 {
    let mut value = value;
    let mut last = None;
    for _ in 0..frames * 5 {
        let step = clamp_symmetric((target - value) * 0.04, max_step);
        value += step;
        last = Some(step);
    }
    let last = last.expect("first_person: cursor step without a frame");
    if abs_f32(last) < 0.02 {
        value = target;
    }
    value
}

/// How far into the margin at the edge of the range the cursor is, from -1 to 1
/// (`func_80802304`): 0 for a margin of 0 or a value inside the range's inner part.
#[must_use]
#[doc(alias = "func_80802304_bsfirstp")]
pub fn edge_push(value: f32, limit: f32, margin: f32) -> f32 {
    let mut result = 0.0;
    if margin != 0.0 {
        let edge = limit - margin;
        let inverse = 1.0 / margin;
        if edge < value {
            result = (value - edge) * inverse;
        } else if value < -edge {
            result = (value + edge) * inverse;
        }
        result = clamp_symmetric(result, 1.0);
    }
    result
}

/// The cursor's two angles, vertical and horizontal, from its place on the screen and the
/// pane's aspect (`func_808023A0`).
#[doc(alias = "func_808023A0_bsfirstp")]
pub fn project_cursor<W: AimServices + PlayersState>(world: &mut W, player: PlayerSlot) {
    let [x, y] = memory(world, player).cursor;
    let aspect = world.pane_aspect(player);
    let mut x_offset = CURSOR_CENTRE[0] - x;
    let scale = aspect * 0.75;
    x_offset *= scale;
    let block = memory_mut(world, player);
    block.cursor_angles[1] = normalize_degrees_signed(atan2_degrees(x_offset, CURSOR_CENTRE[0]));
    block.cursor_angles[0] =
        normalize_degrees_signed(atan2_degrees(CURSOR_CENTRE[1] - y, CURSOR_CENTRE[1]));
}

// ================================================================== the trends

impl StickTrend {
    /// Takes a new reading of the stick or the keys (`func_808045FC`): the direction it moves
    /// in (-1, 0, 1) with the lowest and highest value of the current swing, its range, and the
    /// curve of the value (the cube of one more than its magnitude, less one, over seven).
    #[doc(alias = "func_808045FC_bsfirstp")]
    pub fn push(&mut self, value: f32) {
        match self.direction {
            -1 => {
                if value < self.value {
                    self.low = value;
                }
                if value == self.value && value == 0.0 {
                    self.direction = 0;
                }
                if value > self.value && value > self.previous {
                    self.high = value;
                    self.direction = 1;
                }
            }
            0 => {
                if value < 0.0 {
                    self.direction = -1;
                    self.low = value;
                    self.high = 0.0;
                } else if value > 0.0 {
                    self.direction = 1;
                    self.low = 0.0;
                    self.high = value;
                }
            }
            1 => {
                if value > self.value {
                    self.high = value;
                }
                if value == self.value && value == 0.0 {
                    self.direction = 0;
                }
                if value < self.value && value < self.previous {
                    self.low = value;
                    self.direction = -1;
                }
            }
            _ => {}
        }
        self.previous = self.value;
        self.value = value;
        self.range = self.high - self.low;
        let sign = sign_or_zero(value);
        let base = value * sign + 1.0;
        let square = base * base;
        self.curve = (base * square - 1.0) * (sign / 7.0);
    }
}

/// Eases a key axis towards -1, 0 or 1 by the keys held (`func_80804488`): the axis is its
/// value and its last target, and comes back the same way (O6). Both keys are always asked, the
/// negative one first.
#[must_use]
#[doc(alias = "func_80804488_bsfirstp")]
pub fn step_key_axis<W: AimServices>(
    world: &mut W,
    player: PlayerSlot,
    negative: ControllerButton,
    positive: ControllerButton,
    axis: [f32; 2],
) -> [f32; 2] {
    let mut held = i32::from(world.key_held(player, negative));
    held += if world.key_held(player, positive) {
        2
    } else {
        0
    };
    let target = match held {
        1 => -1.0,
        2 => 1.0,
        _ => 0.0,
    };
    let step = if target == -axis[1] {
        0.667
    } else if target == 0.0 {
        0.5
    } else {
        0.333
    };
    let [mut value, mut last] = axis;
    if abs_f32(target - value) < step {
        value = target;
        last = target;
    } else if value < target {
        value += step;
    } else {
        value -= step;
    }
    [value, last]
}

/// Clears the four trends and takes the first reading of the control scheme's mode
/// (`func_808047EC`). The key axes keep their values.
#[doc(alias = "func_808047EC_bsfirstp")]
pub fn reset_trends<W: AimServices + PlayersState>(world: &mut W, player: PlayerSlot) {
    let block = memory_mut(world, player);
    block.trends = [StickTrend::default(); 4];
    let mode = block.control_scheme;
    update_trends(world, player, mode);
}

/// Swaps the stick's two axes between the key trends and the stick trends (`func_8080483C`).
#[doc(alias = "func_8080483C_bsfirstp")]
pub fn set_stick_swap<W: PlayersState>(world: &mut W, player: PlayerSlot, swapped: bool) {
    memory_mut(world, player).stick_swap = i32::from(swapped);
}

/// One frame of the trends (`func_80804848`): the two key axes, then by `mode` the four trends:
/// -1 feeds them zeros, 0 and 1 the keys and the stick (0 takes the vertical from the stick or
/// the second key axis, 1 from the stick), the swap choosing which of the two goes where. A
/// mode beyond -1 to 1 leaves the trends alone, as the original's `switch` does.
///
/// The stick is read in the original's order: the vertical first where the swap asks for it,
/// the horizontal as the third trend takes it.
#[doc(alias = "func_80804848_bsfirstp")]
pub fn update_trends<W: AimServices + PlayersState>(world: &mut W, player: PlayerSlot, mode: i32) {
    let horizontal = step_key_axis(
        world,
        player,
        ControllerButton::CLeft,
        ControllerButton::CRight,
        memory(world, player).key_axes[0],
    );
    memory_mut(world, player).key_axes[0] = horizontal;
    let vertical = step_key_axis(
        world,
        player,
        ControllerButton::CDown,
        ControllerButton::CUp,
        memory(world, player).key_axes[1],
    );
    memory_mut(world, player).key_axes[1] = vertical;
    let swapped = memory(world, player).stick_swap != 0;
    match mode {
        -1 => {
            for trend in &mut memory_mut(world, player).trends {
                trend.push(0.0);
            }
        }
        0 => {
            let second = if swapped { 0.0 } else { world.stick_y(player) };
            let fourth = if swapped {
                world.stick_y(player)
            } else {
                memory(world, player).key_axes[1][0]
            };
            let first = memory(world, player).key_axes[0][0];
            memory_mut(world, player).trends[0].push(first);
            memory_mut(world, player).trends[1].push(second);
            let third = world.stick_x(player);
            memory_mut(world, player).trends[2].push(third);
            memory_mut(world, player).trends[3].push(fourth);
        }
        1 => {
            let second = if swapped {
                0.0
            } else {
                memory(world, player).key_axes[1][0]
            };
            let first = memory(world, player).key_axes[0][0];
            memory_mut(world, player).trends[0].push(first);
            memory_mut(world, player).trends[1].push(second);
            let third = world.stick_x(player);
            memory_mut(world, player).trends[2].push(third);
            let fourth = world.stick_y(player);
            memory_mut(world, player).trends[3].push(fourth);
        }
        _ => {}
    }
}

// ================================================================== the pitch

/// Takes the character's pitch limits and rates from its profile and resets the pitch
/// (`func_808067E8`): eight floats from the profile row's byte 0x54.
#[doc(alias = "func_808067E8_bsfirstp")]
pub fn init_pitch<W: FirstPersonStateBounds>(world: &mut W, player: PlayerSlot) {
    let row = tables(world).profile(character(world, player));
    let params = std::array::from_fn(|index| f32::from_bits(row.words[21 + index]));
    memory_mut(world, player).pitch_params = params;
    reset_pitch(world, player);
}

/// One frame of the pitch (`func_8080682C`): the control scheme's step added to the pitch, which
/// then stays between the automatic pitch's target plus the profile's lower limit and the
/// profile's upper limit.
///
/// # Panics
///
/// With "first_person: the pitch step of a control scheme beyond 1" for a scheme other than 0
/// and 1 (the original's step is a local that was never written; only 0 is stored; a glitch
/// candidate).
#[doc(alias = "func_8080682C_bsfirstp")]
pub fn update_pitch<W: AimBounds>(world: &mut W, player: PlayerSlot) {
    let delta = match memory(world, player).control_scheme {
        0 => pitch_step(world, player),
        1 => pitch_step_fixed(world, player),
        _ => panic!("first_person: the pitch step of a control scheme beyond 1"),
    };
    let target = auto_pitch_target(world, player);
    let block = memory_mut(world, player);
    block.pitch = normalize_degrees_signed(block.pitch + delta);
    let lowest = block.pitch_params[1] + target;
    let highest = block.pitch_params[0];
    if block.pitch < lowest {
        block.pitch = lowest;
    }
    if highest < block.pitch {
        block.pitch = highest;
    }
}

/// The pitch's step of the control scheme 0 (`func_808068E8`): towards the automatic pitch's
/// target while it is engaged, else by the stick.
#[must_use]
#[doc(alias = "func_808068E8_bsfirstp")]
pub fn pitch_step<W: AimBounds>(world: &mut W, player: PlayerSlot) -> f32 {
    if auto_pitch_engaged(world, player) {
        pitch_step_auto(world, player)
    } else {
        pitch_step_input(world, player)
    }
}

/// The pitch's step of the control scheme 1 (`func_80806928`): the target is the vertical
/// trend's curve times the upper limit (below zero the lower one), plus the automatic pitch's
/// target when it is enabled; a twelfth of the way there.
#[must_use]
#[doc(alias = "func_80806928_bsfirstp")]
pub fn pitch_step_fixed<W: PlayersState>(world: &mut W, player: PlayerSlot) -> f32 {
    let block = memory(world, player);
    let curve = block.trends[3].curve;
    let mut target = if -curve < 0.0 {
        block.pitch_params[0] * -curve
    } else {
        -block.pitch_params[1] * -curve
    };
    if block.auto_pitch_enabled != 0 {
        target += auto_pitch_target(world, player);
    }
    let block = memory_mut(world, player);
    block.target_pitch = target;
    normalize_degrees_signed(target - block.pitch) / 12.0
}

/// The pitch's step towards the automatic pitch's target (`func_808069BC`): a sixth of the way.
#[must_use]
#[doc(alias = "func_808069BC_bsfirstp")]
pub fn pitch_step_auto<W: PlayersState>(world: &mut W, player: PlayerSlot) -> f32 {
    let target = auto_pitch_target(world, player);
    let block = memory_mut(world, player);
    block.target_pitch = target;
    normalize_degrees_signed(target - block.pitch) / 6.0
}

/// The pitch's step by the input (`func_808069FC`): the vertical trend's value while the cursor
/// is off, else the cursor's edge push, through the profile's rates, integrated. The original
/// has no `return`: its result is the integrator's, left in the float register (Q-4dS5-12).
#[must_use]
#[doc(alias = "func_808069FC_bsfirstp")]
pub fn pitch_step_input<W: AimBounds>(world: &mut W, player: PlayerSlot) -> f32 {
    let block = memory(world, player);
    let params = block.pitch_params;
    let (target, rate) = if block.cursor_state == 0 {
        let trend = block.trends[3];
        let rate = if trend.direction != 0 {
            params[4] / (1.0 + trend.range)
        } else {
            params[6]
        };
        (lerp_mirrored(-trend.value, 0.0, params[2]), rate)
    } else {
        let push = block.edge_push[1];
        let rate = if push != 0.0 { params[5] } else { params[7] };
        (lerp_mirrored(-push, 0.0, params[3]), rate)
    };
    integrate_pitch(world, player, target, rate)
}

/// Steps the pitch's rate towards a target for the frame (`func_80806AD0`): one fixed step of a
/// thirtieth of a second and the rest of the frame, the rest's half going to the carry. The
/// pitch's change.
#[must_use]
#[doc(alias = "func_80806AD0_bsfirstp")]
pub fn integrate_pitch<W: AimBounds>(
    world: &mut W,
    player: PlayerSlot,
    target: f32,
    rate: f32,
) -> f32 {
    let distance = memory(world, player).pitch_params[2];
    let delta = world.unclamped_delta();
    let extra_time = delta - FIXED_STEP;
    let [position, carry] = memory(world, player).pitch_rate;
    let (step, position) = spring_travel(position, target, distance, FIXED_STEP, rate);
    let (extra_step, position) = if extra_time != 0.0 {
        spring_travel(position, target, distance, extra_time, rate)
    } else {
        (0.0, position)
    };
    let (extra_step, carry) = halve_into_carry(extra_step, carry);
    memory_mut(world, player).pitch_rate = [position, carry];
    step + extra_step
}

// ================================================================== the yaw

/// Makes the cursor's aim mode the movement, the automatic pitch, the stick swap and the yaw
/// mode of the aim (`func_80808DB0`): when it has changed, strafe with the stick yaw and the
/// automatic pitch ready for the cursor off, orbit with the cursor yaw and the automatic pitch
/// off for the cursor aiming.
#[doc(alias = "func_80808DB0_bsfirstp")]
pub fn apply_cursor_aim_mode<W: FirstPersonStateBounds>(world: &mut W, player: PlayerSlot) {
    let aims = cursor_aim(world, player);
    if i32::from(aims) != memory(world, player).applied_cursor_aim {
        memory_mut(world, player).applied_cursor_aim = i32::from(aims);
        if cursor_aim(world, player) {
            set_movement_mode(world, player, MovementMode::Orbit);
            set_auto_pitch(world, player, -1);
            set_stick_swap(world, player, true);
            set_yaw_mode(world, player, 2);
        } else {
            set_movement_mode(world, player, MovementMode::Strafe);
            set_auto_pitch(world, player, 0);
            set_stick_swap(world, player, false);
            set_yaw_mode(world, player, 1);
        }
    }
}

/// Sets how the yaw turns: 0 not at all, 1 by the stick, 2 by the cursor (`func_808099A8`).
#[doc(alias = "func_808099A8_bsfirstp")]
pub fn set_yaw_mode<W: PlayersState>(world: &mut W, player: PlayerSlot, mode: i16) {
    memory_mut(world, player).yaw_mode = mode;
}

/// One frame of the yaw (`func_808099B4`): by the stick or by the cursor, by the yaw mode. The
/// original calls both steps without the player, which they read from the register
/// the caller left \[D\]: the port passes it.
#[doc(alias = "func_808099B4_bsfirstp")]
pub fn update_yaw<W: AimBounds>(world: &mut W, player: PlayerSlot) {
    match memory(world, player).yaw_mode {
        1 => yaw_from_stick(world, player),
        2 => yaw_from_cursor(world, player),
        _ => {}
    }
}

/// The yaw's step by the horizontal trend (`func_80809A10`).
#[doc(alias = "func_80809A10_bsfirstp")]
pub fn yaw_from_stick<W: AimBounds>(world: &mut W, player: PlayerSlot) {
    let block = memory(world, player);
    let trend = block.trends[2];
    let params = block.turn_params;
    let distance = params[0];
    let target = -distance * trend.curve;
    let rate = if trend.direction != 0 {
        params[2] / (1.0 + trend.range)
    } else {
        params[4]
    };
    integrate_yaw(world, player, target, rate, distance);
}

/// The yaw's step by the cursor's edge push (`func_80809A7C`). The original calls without the
/// player \[D\], as [`update_yaw`].
#[doc(alias = "func_80809A7C_bsfirstp")]
pub fn yaw_from_cursor<W: AimBounds>(world: &mut W, player: PlayerSlot) {
    let block = memory(world, player);
    let params = block.turn_params;
    let push = block.edge_push[0];
    let target = lerp_mirrored(-push, 5.0, params[1]);
    let rate = if push != 0.0 { params[3] } else { params[5] };
    integrate_yaw(world, player, target, rate, params[1]);
}

/// Turns the yaw by a step of the yaw's rate towards a target for the frame
/// (`func_80809AF8`), as [`integrate_pitch`]: the new facing is the ideal and the facing.
#[doc(alias = "func_80809AF8_bsfirstp")]
pub fn integrate_yaw<W: AimBounds>(
    world: &mut W,
    player: PlayerSlot,
    target: f32,
    rate: f32,
    distance: f32,
) {
    let extra_time = world.unclamped_delta() - FIXED_STEP;
    let [position, carry] = memory(world, player).yaw_rate;
    let (step, position) = spring_travel(position, target, distance, FIXED_STEP, rate);
    let (extra_step, position) = if extra_time != 0.0 {
        spring_travel(position, target, distance, extra_time, rate)
    } else {
        (0.0, position)
    };
    let (extra_step, carry) = halve_into_carry(extra_step, carry);
    memory_mut(world, player).yaw_rate = [position, carry];
    let delta = step + extra_step;
    let yaw = world.player(player).yaw.get();
    let facing = normalize_degrees(yaw + delta);
    world.player_mut(player).yaw.set_ideal(facing);
    world.player_mut(player).yaw.set(facing);
}

// ================================================================== the automatic pitch

/// The look-ahead's start: the probe's distance and its step, no target and no earlier hit
/// (`func_80809CD8` and `func_80809CF8`; the first calls the second without the player
/// \[D\]).
#[doc(alias = "func_80809CD8_bsfirstp")]
#[doc(alias = "func_80809CF8_bsfirstp")]
pub fn reset_look_ahead<W: PlayersState>(world: &mut W, player: PlayerSlot) {
    let auto_pitch = &mut memory_mut(world, player).auto_pitch;
    auto_pitch.distance = 162.5;
    auto_pitch.distance_step = 8.0;
    auto_pitch.target = 0.0;
    auto_pitch.previous_hit = 0;
}

/// One frame of the automatic pitch (`func_80809D24`): its state, the floor's slope, the
/// look-ahead, the choice of the target and the probe's distance.
#[doc(alias = "func_80809D24_bsfirstp")]
pub fn update_auto_pitch<W: AimServices + PlayersState>(world: &mut W, player: PlayerSlot) {
    step_auto_pitch_state(world, player);
    floor_slope(world, player);
    look_ahead(world, player);
    memory_mut(world, player).auto_pitch.choose_target();
    memory_mut(world, player).auto_pitch.update_distance();
}

/// Whether the automatic pitch is engaged (`func_80809D6C`): its state is 1.
#[must_use]
#[doc(alias = "func_80809D6C_bsfirstp")]
pub fn auto_pitch_engaged<W: PlayersState>(world: &W, player: PlayerSlot) -> bool {
    memory(world, player).auto_pitch.state == 1
}

/// The automatic pitch's state by the vertical input (`func_80809DD0`): the cursor's edge push
/// while it aims, else the enabled automatic pitch watches the vertical trend. With it
/// disabled the state is 0; a push beyond 0.01 clears it and latches whether the key trend is
/// beyond a half; at rest it engages when the key trend passes three quarters (a quarter
/// while latched).
#[doc(alias = "func_80809DD0_bsfirstp")]
pub fn step_auto_pitch_state<W: PlayersState>(world: &mut W, player: PlayerSlot) {
    let block = memory_mut(world, player);
    let mut enabled = 0;
    let push = if block.cursor_aim == 1 {
        block.edge_push[1]
    } else {
        enabled = block.auto_pitch_enabled;
        block.trends[3].value
    };
    match enabled {
        0 => block.auto_pitch.state = 0,
        1 => {
            let keys = abs_f32(block.trends[1].value);
            if abs_f32(push) > 0.01 {
                block.auto_pitch.latch = i32::from(keys > 0.5);
                block.auto_pitch.state = 0;
            } else if block.auto_pitch.state == 0 {
                if block.auto_pitch.latch != 0 {
                    if keys < 0.25 {
                        block.auto_pitch.state = 1;
                    }
                } else if keys > 0.75 {
                    block.auto_pitch.state = 1;
                }
            }
        }
        _ => {}
    }
}

/// The vertical probe of the look-ahead (`func_80809EF8`): a segment from 300 above the point
/// to 300 below it, asked of the map for what it hits (flags of the hit triangle, `end` and
/// `normal` as the query leaves them; O6 exception: the buffers are the query's).
pub fn probe_vertical<W: AimServices>(
    world: &mut W,
    position: &Vec3,
    end: &mut Vec3,
    normal: &mut Vec3,
) -> Option<SurfaceFlags> {
    let mut top = *position;
    top.y += 300.0;
    *end = *position;
    end.y += -300.0;
    world.segment_hit(&top, end, normal, PROBE_SKIP)
}

/// The slope of the floor under the player (`func_80809F74`): the pitch it gives and its class
/// (0 flat, 1 sloped, 2 steep and flat, 3 steep and sloped).
#[doc(alias = "func_80809F74_bsfirstp")]
pub fn floor_slope<W: AimServices + PlayersState>(world: &mut W, player: PlayerSlot) {
    let flags = world.floor_flags(player).0;
    let yaw = world.player(player).yaw.get();
    let normal = world.floor_normal(player);
    let mut angles = Vec3::default();
    let steep = flags & FLOOR_STEEP != 0;
    let block = &mut memory_mut(world, player).auto_pitch;
    if slope_pitch_and_roll(&mut angles, &normal, yaw, 1.0) && flags & FLOOR_SKIPS_SLOPE == 0 {
        block.slope_pitch = -angles.x;
        block.near_class = if steep { 3 } else { 1 };
    } else {
        block.slope_pitch = 0.0;
        block.near_class = if steep { 2 } else { 0 };
    }
}

/// The look-ahead (`func_8080A03C`): the point ahead of the player by the probe's distance,
/// the vertical probe there and the pitch to the point it hits, up to 30 degrees.
#[doc(alias = "func_8080A03C_bsfirstp")]
pub fn look_ahead<W: AimServices + PlayersState>(world: &mut W, player: PlayerSlot) {
    let position = world.player(player).position.get();
    let distance = memory(world, player).auto_pitch.distance;
    let SinCos { sin, cos } = sin_cos_degrees(world.player(player).yaw.get());
    let direction = Vec3::new(sin, 0.0, cos);
    let mut probe = Vec3::default();
    add_scaled(&mut probe, &position, &direction, distance);
    let mut end = memory(world, player).auto_pitch.probe_end;
    let mut normal = memory(world, player).auto_pitch.probe_normal;
    let hit = probe_vertical(world, &probe, &mut end, &mut normal);
    let block = &mut memory_mut(world, player).auto_pitch;
    block.probe = probe;
    block.probe_end = end;
    block.probe_normal = normal;
    if let Some(flags) = hit {
        let steep = flags.0 & FLOOR_STEEP != 0;
        block.hit = 1;
        block.far_class = if length_squared_xz(&normal) > 0.01 {
            if steep { 3 } else { 1 }
        } else if steep {
            2
        } else {
            0
        };
    } else {
        block.hit = 0;
        block.far_class = 0;
    }
    let mut difference = Vec3::default();
    subtract(&mut difference, &end, &position);
    let angle = normalize_degrees_signed(atan2_degrees(difference.y, length_xz(&difference)));
    block.ahead_pitch = clamp_symmetric(angle, 30.0);
}

impl AutoPitch {
    /// Chooses the target (`func_8080A194`): a hit that the classes of the floor under the
    /// player and of the floor ahead disagree on is dropped; with a hit the target is the pitch
    /// to the point ahead; without one, a probe at its shortest distance for five frames takes
    /// the floor's slope.
    #[doc(alias = "func_8080A194_bsfirstp")]
    pub fn choose_target(&mut self) {
        let near_3 = self.near_class == 3;
        let near_up = near_3 || self.near_class == 2;
        let far_3 = self.far_class == 3;
        if far_3 && !near_up {
            self.hit = 0;
        }
        let far_up = far_3 || self.far_class == 2;
        if !far_up && near_3 {
            self.hit = 0;
        }
        if self.hit != 0 {
            self.target = self.ahead_pitch;
            return;
        }
        if self.distance == 25.0 && self.counter >= 5 {
            self.target = self.slope_pitch;
        }
    }

    /// Moves the probe's distance (`func_8080A250`): the step halves while the counter is 0
    /// (down to 1), stays at 1 and doubles beyond (up to 32); a hit lengthens the distance by
    /// the step (up to 300), a miss shortens it by 8 (down to 25); the counter counts the
    /// frames the hit stays as it is and a distance with no hit for five frames is 25.
    #[doc(alias = "func_8080A250_bsfirstp")]
    pub fn update_distance(&mut self) {
        match self.counter {
            0 => {
                self.distance_step *= 0.5;
                if self.distance_step < 1.0 {
                    self.distance_step = 1.0;
                }
            }
            1 => {}
            _ => {
                self.distance_step *= 2.0;
                if self.distance_step > 32.0 {
                    self.distance_step = 32.0;
                }
            }
        }
        if self.hit != 0 {
            self.distance += self.distance_step;
            if self.distance > 300.0 {
                self.distance = 300.0;
            }
        } else {
            self.distance -= 8.0;
            if self.distance < 25.0 {
                self.distance = 25.0;
            }
        }
        if self.previous_hit == self.hit {
            self.counter += 1;
        } else {
            self.counter = 0;
            self.previous_hit = self.hit;
        }
        if self.counter >= 5 && self.hit == 0 {
            self.distance = 25.0;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::testing::{Probe, SLOT};
    use super::*;

    fn state(world: &Probe) -> (i32, i32, i32, i32) {
        let memory = memory(world, SLOT);
        (
            memory.cursor_state,
            memory.cursor_aim,
            memory.saved_cursor_state,
            memory.saved_cursor_aim,
        )
    }

    #[test]
    fn starting_opens_the_cursor_without_aim() {
        let mut world = Probe::new();
        memory_mut(&mut world, SLOT).cursor_aim = 1;
        request_cursor(&mut world, SLOT, CursorRequest::Start);
        assert_eq!(state(&world), (1, 0, 0, 0));
        assert_eq!(world.player(SLOT).egg_cursor.mode, EggCursorMode::Idle);
    }

    #[test]
    fn resetting_recentres_and_turns_the_state_off() {
        let mut world = Probe::new();
        let block = memory_mut(&mut world, SLOT);
        block.cursor_state = 1;
        block.cursor = [1.0, 2.0];
        block.cursor_blend = 0.5;
        block.edge_push = [3.0, 4.0];
        request_cursor(&mut world, SLOT, CursorRequest::Reset);
        let block = memory(&world, SLOT);
        assert_eq!(block.cursor_state, 0);
        assert_eq!(block.cursor, CURSOR_CENTRE);
        assert_eq!(block.cursor_blend, 0.0);
        assert_eq!(block.edge_push, [0.0, 0.0]);
    }

    #[test]
    fn suspending_parks_an_open_cursor_and_resuming_takes_it_back() {
        let mut world = Probe::new();
        request_cursor(&mut world, SLOT, CursorRequest::Start);
        set_cursor_aim(&mut world, SLOT, true);
        request_cursor(&mut world, SLOT, CursorRequest::Suspend);
        assert_eq!(state(&world), (2, 0, 1, 1));
        request_cursor(&mut world, SLOT, CursorRequest::Resume);
        assert_eq!(state(&world), (1, 1, 1, 1));
        assert_eq!(world.player(SLOT).egg_cursor.mode, EggCursorMode::Aiming);
    }

    #[test]
    fn suspending_a_closed_or_parked_cursor_changes_nothing() {
        for closed in [0, 2] {
            let mut world = Probe::new();
            memory_mut(&mut world, SLOT).cursor_state = closed;
            request_cursor(&mut world, SLOT, CursorRequest::Suspend);
            assert_eq!(state(&world), (closed, 0, 0, 0));
        }
    }

    #[test]
    fn resuming_a_cursor_that_is_not_parked_changes_nothing() {
        let mut world = Probe::new();
        memory_mut(&mut world, SLOT).cursor_state = 1;
        request_cursor(&mut world, SLOT, CursorRequest::Resume);
        assert_eq!(state(&world), (1, 0, 0, 0));
    }

    #[test]
    fn the_pitch_resets_to_the_automatic_pitchs_target() {
        let mut world = Probe::new();
        let block = memory_mut(&mut world, SLOT);
        block.auto_pitch.target = 12.5;
        block.pitch = 1.0;
        block.pitch_rate = [2.0, 3.0];
        reset_pitch(&mut world, SLOT);
        assert_eq!(auto_pitch_target(&world, SLOT), 12.5);
        let block = memory(&world, SLOT);
        assert_eq!((block.pitch, block.pitch_rate), (12.5, [0.0, 0.0]));
    }

    #[test]
    fn the_automatic_pitch_state_zero_is_taken_only_below_zero() {
        let mut world = Probe::new();
        memory_mut(&mut world, SLOT).auto_pitch.state = 1;
        memory_mut(&mut world, SLOT).auto_pitch.latch = 5;
        set_auto_pitch(&mut world, SLOT, 0);
        assert_eq!(memory(&world, SLOT).auto_pitch.state, 1);
        assert_eq!(memory(&world, SLOT).auto_pitch.latch, 5);
        memory_mut(&mut world, SLOT).auto_pitch.state = -1;
        set_auto_pitch(&mut world, SLOT, 0);
        assert_eq!(memory(&world, SLOT).auto_pitch.state, 0);
        set_auto_pitch(&mut world, SLOT, 2);
        assert_eq!(memory(&world, SLOT).auto_pitch.state, 2);
        assert_eq!(memory(&world, SLOT).auto_pitch.latch, 0);
    }

    #[test]
    #[should_panic(expected = "first_person: cursor step without a frame")]
    fn approaching_without_a_frame_panics() {
        let _ = approach_cursor(0.0, 1.0, 1.0, 0);
    }

    #[test]
    fn approaching_snaps_to_the_target_when_the_step_is_small() {
        assert_eq!(approach_cursor(10.0, 10.1, 5.0, 1), 10.1);
    }

    #[test]
    fn edge_push_is_zero_without_a_margin_and_clamped_with_one() {
        assert_eq!(edge_push(50.0, 40.0, 0.0), 0.0);
        assert_eq!(edge_push(100.0, 40.0, 10.0), 1.0);
        assert_eq!(edge_push(-100.0, 40.0, 10.0), -1.0);
        assert_eq!(edge_push(0.0, 40.0, 10.0), 0.0);
    }

    #[test]
    fn a_trend_follows_the_swing_of_its_readings() {
        let mut trend = StickTrend::default();
        trend.push(0.5);
        assert_eq!((trend.direction, trend.low, trend.high), (1, 0.0, 0.5));
        trend.push(0.25);
        assert_eq!(trend.direction, 1);
        trend.push(0.0);
        assert_eq!(trend.direction, -1);
        trend.push(0.0);
        assert_eq!(trend.direction, 0);
        assert_eq!(trend.curve, 0.0);
    }

    #[test]
    fn the_probe_distance_grows_with_a_hit_and_resets_after_five_misses() {
        let mut pitch = AutoPitch {
            distance: 100.0,
            distance_step: 8.0,
            hit: 1,
            ..AutoPitch::default()
        };
        pitch.update_distance();
        assert_eq!(pitch.distance, 104.0);
        let mut pitch = AutoPitch {
            distance: 100.0,
            distance_step: 8.0,
            counter: 4,
            ..AutoPitch::default()
        };
        pitch.update_distance();
        assert_eq!((pitch.distance, pitch.counter), (25.0, 5));
    }

    #[test]
    fn a_disagreeing_floor_drops_the_hit() {
        let mut pitch = AutoPitch {
            hit: 1,
            far_class: 3,
            near_class: 0,
            ahead_pitch: 7.0,
            ..AutoPitch::default()
        };
        pitch.choose_target();
        assert_eq!((pitch.hit, pitch.target), (0, 0.0));
    }

    impl MovementServices for Probe {
        fn unclamped_delta(&mut self) -> f32 {
            0.05
        }
        fn is_split_screen_map(&mut self) -> bool {
            false
        }
        fn step_at_frame(&mut self, _: PlayerSlot, _: f32, _: i8) {}
    }

    impl AimServices for Probe {
        fn is_noticeable(&mut self, _: PlayerSlot) -> bool {
            false
        }
        fn aim_button(&mut self, _: PlayerSlot) -> i32 {
            0
        }
        fn play_cursor_sound(&mut self, _: CursorSound) {}
        fn vi_frames(&mut self) -> u32 {
            1
        }
        fn pane_aspect(&mut self, _: PlayerSlot) -> f32 {
            1.0
        }
        fn key_held(&mut self, _: PlayerSlot, button: ControllerButton) -> bool {
            SCENE.with(|scene| scene.borrow().held.contains(&button))
        }
        fn stick_x(&mut self, _: PlayerSlot) -> f32 {
            0.0
        }
        fn stick_y(&mut self, _: PlayerSlot) -> f32 {
            0.0
        }
        fn floor_flags(&mut self, _: PlayerSlot) -> SurfaceFlags {
            SurfaceFlags(SCENE.with(|scene| scene.borrow().flags))
        }
        fn floor_normal(&mut self, _: PlayerSlot) -> Vec3 {
            SCENE.with(|scene| scene.borrow().normal)
        }
        fn segment_hit(
            &mut self,
            _: &Vec3,
            _: &mut Vec3,
            normal: &mut Vec3,
            _: SurfaceFlags,
        ) -> Option<SurfaceFlags> {
            SCENE.with(|scene| {
                scene.borrow().hit.map(|(flags, hit_normal)| {
                    *normal = hit_normal;
                    SurfaceFlags(flags)
                })
            })
        }
    }

    #[test]
    #[should_panic(expected = "the cursor preset 2 is outside the table")]
    fn a_preset_beyond_the_table_panics() {
        let mut world = Probe::new();
        move_cursor(&mut world, SLOT, 2);
    }

    #[test]
    #[should_panic(expected = "first_person: the pitch step of a control scheme beyond 1")]
    fn a_control_scheme_beyond_one_has_no_pitch_step() {
        let mut world = Probe::new();
        memory_mut(&mut world, SLOT).control_scheme = 2;
        update_pitch(&mut world, SLOT);
    }

    use std::cell::RefCell;

    /// What the test world's floor and keys answer.
    #[derive(Default)]
    struct Scene {
        flags: u32,
        normal: Vec3,
        hit: Option<(u32, Vec3)>,
        held: Vec<ControllerButton>,
    }

    thread_local! {
        static SCENE: RefCell<Scene> = RefCell::new(Scene::default());
    }

    fn scene(set: impl FnOnce(&mut Scene)) {
        SCENE.with(|scene| {
            let mut scene = scene.borrow_mut();
            *scene = Scene::default();
            set(&mut scene);
        });
    }

    #[test]
    fn a_key_axis_follows_the_keys_held() {
        let keys = |held: &[ControllerButton], axis: [f32; 2]| {
            scene(|scene| scene.held = held.to_vec());
            let mut world = Probe::new();
            step_key_axis(
                &mut world,
                SLOT,
                ControllerButton::CLeft,
                ControllerButton::CRight,
                axis,
            )
        };
        let (left, right) = (ControllerButton::CLeft, ControllerButton::CRight);
        assert_eq!(keys(&[left], [0.0, 0.0]), [-0.333, 0.0]);
        assert_eq!(keys(&[right], [0.0, 0.0]), [0.333, 0.0]);
        assert_eq!(keys(&[right], [-1.0, -1.0]), [-1.0 + 0.667, -1.0]);
        assert_eq!(keys(&[left], [1.0, 1.0]), [1.0 - 0.667, 1.0]);
        assert_eq!(keys(&[left, right], [0.0, 0.0]), [0.0, 0.0]);
        assert_eq!(keys(&[], [0.3, 1.0]), [0.0, 0.0]);
        assert_eq!(keys(&[], [1.0, 1.0]), [0.5, 1.0]);
        assert_eq!(keys(&[], [0.5, 1.0]), [0.0, 1.0]);
        assert_eq!(keys(&[right], [0.9, 0.9]), [1.0, 1.0]);
        assert_eq!(keys(&[right], [0.0, 1.0]), [0.333, 1.0]);
    }

    #[test]
    fn approaching_does_not_snap_at_exactly_the_snap_step() {
        assert_eq!(
            approach_cursor(0.0, 1000.0, 0.02, 1),
            0.02 + 0.02 + 0.02 + 0.02 + 0.02
        );
    }

    #[test]
    fn a_swing_of_readings_keeps_its_direction_on_equal_readings() {
        let mut down = StickTrend {
            direction: -1,
            value: -0.5,
            previous: -0.8,
            low: -0.9,
            ..StickTrend::default()
        };
        down.push(-0.5);
        assert_eq!((down.direction, down.low), (-1, -0.9));
        let mut down = StickTrend {
            direction: -1,
            value: -0.9,
            previous: -0.5,
            ..StickTrend::default()
        };
        down.push(-0.5);
        assert_eq!(down.direction, -1);
        let mut up = StickTrend {
            direction: 1,
            value: 0.5,
            previous: 0.8,
            high: 0.9,
            ..StickTrend::default()
        };
        up.push(0.5);
        assert_eq!((up.direction, up.high), (1, 0.9));
        let mut up = StickTrend {
            direction: 1,
            value: 0.9,
            previous: 0.5,
            ..StickTrend::default()
        };
        up.push(0.5);
        assert_eq!(up.direction, 1);
    }

    fn auto_state(push: f32, keys: f32, state: i32, latch: i32) -> (i32, i32) {
        let mut world = Probe::new();
        let block = memory_mut(&mut world, SLOT);
        block.auto_pitch_enabled = 1;
        block.trends[3].value = push;
        block.trends[1].value = keys;
        block.auto_pitch.state = state;
        block.auto_pitch.latch = latch;
        step_auto_pitch_state(&mut world, SLOT);
        let block = memory(&world, SLOT);
        (block.auto_pitch.state, block.auto_pitch.latch)
    }

    #[test]
    fn the_automatic_pitch_state_thresholds_are_strict() {
        assert_eq!(auto_state(0.01, 0.0, 1, 0), (1, 0));
        assert_eq!(auto_state(0.02, 1.0, 1, 0), (0, 1));
        assert_eq!(auto_state(0.02, 0.5, 1, 1), (0, 0));
        assert_eq!(auto_state(0.0, 0.25, 0, 1), (0, 1));
        assert_eq!(auto_state(0.0, 0.2, 0, 1), (1, 1));
        assert_eq!(auto_state(0.0, 0.75, 0, 0), (0, 0));
        assert_eq!(auto_state(0.0, 0.8, 0, 0), (1, 0));
    }

    #[test]
    fn the_target_follows_the_slope_only_at_the_shortest_distance() {
        let mut pitch = AutoPitch {
            distance: 50.0,
            counter: 5,
            slope_pitch: 7.0,
            target: 1.0,
            ..AutoPitch::default()
        };
        pitch.choose_target();
        assert_eq!(pitch.target, 1.0);
        pitch.distance = 25.0;
        pitch.choose_target();
        assert_eq!(pitch.target, 7.0);
    }
}
