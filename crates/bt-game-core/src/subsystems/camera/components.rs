//! Seven of the dynamic camera's components: the target, the roll, the yaw,
//! the C-button turn, the distance, the pitch and the sway
//! (`core2/1EEBA50.c`, `1EEBEA0.c`, `1EEC090.c`, `1EEE680.c`, `1EEEC40.c`,
//! `1EEEF00.c`, `1EEF790.c`).
//!
//! Wave 4b's step K0-D declared the records `g3/components.md` T1 to T10; step
//! K0-camera (unit `k0_camera_a`) ports the plan's 21 functions of level 0 (the
//! ones another plan of the module calls and that call no other core
//! function): 20 of them are here, as methods of the component records. The
//! rest of the plan's functions are ported by the later steps (K1a, K1b and the
//! plan's rest). The plan puts each component in a file of its own
//! (`components/{target,roll,yaw,c_button,distance,pitch,sway}.rs`); the
//! mapping's tree check allows one file. The collision (component 10) is
//! [`collision`](super::collision), the spring (13) is in
//! [`dynamic`](super::dynamic).
//!
//! # What is ported here
//!
//! | Original | Rust |
//! |---|---|
//! | `func_80112524` (and `func_80115484`, its merged copy) | [`Target::focus`] |
//! | `func_801125B8`, `func_801125D8` | [`Roll::reset`], [`Roll::set_factor`] |
//! | `func_801125F4` | [`player_rolls`] |
//! | `func_80112D08`, `func_80112E50`, `func_80112E84` | [`Yaw::set_limit`], [`Yaw::nudge`], [`Yaw::request_kind`] |
//! | `func_80114D98` | [`CButtonTurn::press`] |
//! | `func_80115428`, `func_80115460`, `func_8011546C`, `func_80115478`, `func_80115564` | [`Distance::set_range`], [`Distance::height`], [`Distance::near`], [`Distance::far`], [`Distance::reset_current`] |
//! | `func_80115828`, `func_80115864`, `func_801158B0`, `func_80115E88` | [`Pitch::set_limits`], [`Pitch::set_slope_suppressed`], [`Pitch::set_band`], [`Pitch::high`] |
//! | `func_80115FB0`, `func_80116050`, `func_8011607C`, `func_801160DC` | [`Sway::reset`], [`Sway::set_amount`], [`Sway::set_enabled`], [`Sway::set_override`] |
//!
//! Step K0-D-b (unit `k0d_b`) ported `func_801125F4` ([`player_rolls`], F8): it
//! asks the player for two words (the turn mode, `func_8009D2E4`, and the
//! physics mode, `func_8009BAF4`), which `PlayerWorld::player_roll_kinds`
//! answers. `func_80115484` is the plan's merge into [`Target::focus`] (plan
//! section 7); its alias is kept here, its comparison with the original is that
//! of the step that ports `func_80115484` (K1a).
//!
//! # Original globals and fields
//!
//! Every function works on one component of the dynamic camera, reached
//! through the pointers at +0x00 to +0x60 of the camera's header (the
//! pointer is the `+0x04` sway, `+0x08` C-button turn, `+0x14` distance,
//! `+0x30` target, `+0x3C` pitch, `+0x4C` roll and `+0x60` yaw; D-20 makes the
//! components typed fields of [`DynamicCamera`](super::dynamic::DynamicCamera)).
//! No function reads or writes a global.
//!
//! # Equivalence decisions
//!
//! - **Stores of narrower words.** `Sway::set_enabled` and
//!   `Pitch::set_slope_suppressed` receive the original's `s32` and keep the
//!   low half or byte, as the original's `s16` and `s8` stores do.
//! - **The press of a C button.** `func_80114D98` is a K&R function whose
//!   caller passes the action through; the Rust method takes the direction as
//!   an `i32` and does nothing for a value other than 0 or 1, as the original.
//!   The held count is an `s16` and wraps.
//! - **Priority of a nudge.** `func_80112E50` compares its `s32` priority with
//!   a halfword; the plan's `priority: i16` is the callers' literals (O5).
//! - **Subnormal results (B-10).** `Sway::set_amount` multiplies by 0.5 and
//!   `Yaw::nudge` adds two floats; where a result is subnormal the console flushes
//!   it to zero and the host keeps it (DEVIATIONS section 5).
use crate::actors::framework::world::PlayerWorld;
use crate::actors::player::PlayerSlot;
use bt_core::math::vec3::Vec3;

// =================================================================== target (component 12, 0x34 bytes)

/// T1 \[fixed\]. How the target is found (`s32` at +0x00) [O2: a newtype;
/// stored by `set_mode`, whose callers are the leaves (4d) and the reset].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TargetMode(pub i32);

impl TargetMode {
    pub const RESET: Self = Self(0);
    /// 1 and 5: the player's target sphere.
    pub const PLAYER: Self = Self(1);
    /// 2: the sphere with the other player's flat position.
    pub const SHARED: Self = Self(2);
    /// 3: the sphere raised by a pitch- and distance-dependent offset.
    pub const RAISED: Self = Self(3);
    /// 4: the player's position.
    pub const POSITION: Self = Self(4);
    pub const PLAYER_ALSO: Self = Self(5);
    /// 6: the sphere with the flat position stored at the switch.
    pub const HELD: Self = Self(6);
}

/// T2 \[fixed\]. Component 12, the target.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Target {
    /// +0x00.
    pub mode: TargetMode,
    /// +0x04: the focus the camera looks at.
    pub focus: Vec3,
    /// +0x10, +0x14: the flat speed and the height's velocity of the focus's
    /// approach.
    pub speed: f32,
    pub height_velocity: f32,
    /// +0x18, +0x24: stored by `set_extra` (callers: the leaves); no reader
    /// in the core (Q-4b3-10).
    pub unknown_18: Vec3,
    pub unknown_24: f32,
    /// +0x28: the held point (mode 6).
    pub held: Vec3,
}

impl Target {
    /// F6 \[fixed\]. The focus the camera looks at. `func_80115484` is the same
    /// function (merged, plan section 7; its comparison is the step's that ports
    /// it).
    #[doc(alias = "func_80112524")]
    #[doc(alias = "func_80115484")]
    pub fn focus(&self) -> Vec3 {
        self.focus
    }
}

// =================================================================== roll (component 19, 0x10 bytes)

/// T3 \[fixed\]. Component 19, the roll.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Roll {
    /// +0x0: the player's lean, folded into -90 to 90.
    pub lean: f32,
    /// +0x4: the player's speed factor, 0 when standing.
    pub speed: f32,
    /// +0x8: the factor (`set_factor`).
    pub factor: f32,
    /// +0xC: the roll.
    pub roll: f32,
}

impl Roll {
    /// F7 \[fixed\]. The lean, the speed and the factor cleared; the roll stays.
    #[doc(alias = "func_801125B8")]
    pub fn reset(&mut self) {
        self.lean = 0.0;
        self.speed = 0.0;
        self.factor = 0.0;
    }

    /// Stores the factor.
    #[doc(alias = "func_801125D8")]
    pub fn set_factor(&mut self, factor: f32) {
        self.factor = factor;
    }
}

/// F8 \[fixed\]. Whether the player is in the one state of two kinds the roll
/// needs: the turn mode is 1 and the physics mode is 2. Both are asked, in
/// that order, whatever the first answers. \[D: declared without parameters;
/// the caller's player passes through to the record's lookup.\]
#[doc(alias = "func_801125F4")]
pub fn player_rolls<W: PlayerWorld>(world: &mut W, player: PlayerSlot) -> bool {
    let (turn_mode, physics_mode) = world.player_roll_kinds(player);
    turn_mode == 1 && physics_mode == 2
}

// =================================================================== yaw (component 24, 0x24 bytes)

/// T4 \[fixed\]. The yaw's limit (`s32` at +0x08) [O2: values 0 to 5 written
/// by the yaw's update (0, 5) and by the leaves through `set_limit`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct YawLimit(pub i32);

/// T5 \[fixed\]. Component 24, the yaw.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Yaw {
    /// +0x00, +0x04, +0x08: the limit's two angles and its kind.
    pub limit_from: f32,
    pub limit_to: f32,
    pub limit: YawLimit,
    /// +0x0C: the request's kind (0 none, 1 by the profile, else by
    /// acceleration) [O2: the raw `s16`; `mode()` returns it].
    pub request: i16,
    /// +0x0E.
    pub priority: i16,
    /// +0x10 to +0x20.
    pub target_yaw: f32,
    pub yaw: f32,
    pub speed: f32,
    pub elapsed: f32,
    pub duration: f32,
}

impl Yaw {
    /// F13 \[fixed\]. Stores the limit: its kind and its two angles.
    #[doc(alias = "func_80112D08")]
    pub fn set_limit(&mut self, limit: YawLimit, from: f32, to: f32) {
        self.limit = limit;
        self.limit_from = from;
        self.limit_to = to;
    }

    /// A nudge of the target while a request of `priority` runs: with a request
    /// (its kind is not 0) of that very priority, the target is the yaw plus
    /// `offset`.
    #[doc(alias = "func_80112E50")]
    pub fn nudge(&mut self, offset: f32, priority: i16) {
        if self.request != 0 && priority == self.priority {
            self.target_yaw = self.yaw + offset;
        }
    }

    /// The request's kind (0 none, 1 by the profile, else by acceleration).
    #[doc(alias = "func_80112E84")]
    pub fn request_kind(&self) -> i16 {
        self.request
    }
}

// =================================================================== C-button turn (component 2, 8 bytes)

/// T6 \[fixed\]. Component 2: per direction (left, right) the frames held and
/// whether it was pressed this frame [O1: the pressed halfwords are stored
/// 1 or copied; kept as `i16` with the counts].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CButtonTurn {
    pub held: [i16; 2],
    pub pressed: [i16; 2],
}

impl CButtonTurn {
    /// F14 \[fixed\]. A press of direction 0 or 1 (left, right): the direction's
    /// pressed flag is set and its held count grows by one (an `s16`, it
    /// wraps). Any other direction does nothing. \[D: K&R, the direction is the
    /// caller's action.\]
    #[doc(alias = "func_80114D98")]
    pub fn press(&mut self, direction: i32) {
        if direction == 0 || direction == 1 {
            let direction = direction as usize;
            self.pressed[direction] = 1;
            self.held[direction] = self.held[direction].wrapping_add(1);
        }
    }
}

// =================================================================== distance (component 5, 0x1C bytes)

/// T7 \[fixed\]. Component 5, the distance.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Distance {
    /// +0x00 to +0x08: the near and far flat distance and the height.
    pub near: f32,
    pub far: f32,
    pub height: f32,
    /// +0x0C, +0x10: the range this frame.
    pub current_min: f32,
    pub current_max: f32,
    /// +0x14, +0x18: the range.
    pub min: f32,
    pub max: f32,
}

impl Distance {
    /// F17 \[fixed\]. Stores the range (not the frame's).
    #[doc(alias = "func_80115428")]
    pub fn set_range(&mut self, min: f32, max: f32) {
        self.min = min;
        self.max = max;
    }

    /// The height.
    #[doc(alias = "func_80115460")]
    pub fn height(&self) -> f32 {
        self.height
    }

    /// The near flat distance.
    #[doc(alias = "func_8011546C")]
    pub fn near(&self) -> f32 {
        self.near
    }

    /// The far flat distance.
    #[doc(alias = "func_80115478")]
    pub fn far(&self) -> f32 {
        self.far
    }

    /// The frame's range is the range.
    #[doc(alias = "func_80115564")]
    pub fn reset_current(&mut self) {
        self.current_min = self.min;
        self.current_max = self.max;
    }
}

// =================================================================== pitch (component 15, 0x38 bytes)

/// T8 \[fixed\]. The pitch's band (`s32` at +0x0C) [O2: 1 the stored band,
/// 2 the wide band; others none; stored by the leaves through `set_band_mode`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PitchBand(pub i32);

/// T9 \[fixed\]. Component 15, the pitch.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Pitch {
    /// +0x00, +0x04: the frame's minimum and maximum.
    pub min: f32,
    pub max: f32,
    /// +0x08: the slope's offset.
    pub slope_offset: f32,
    /// +0x0C.
    pub band: PitchBand,
    /// +0x10: the slope limit is on [O1: stored 0/1 by `set_slope_offset`].
    pub slope_on: bool,
    /// +0x11, +0x12 \[O1\].
    pub has_min: bool,
    pub has_max: bool,
    /// +0x14, +0x18: the band.
    pub low: f32,
    pub high: f32,
    /// +0x1C: suppresses the slope limit [O1: stored as the caller's word
    /// (`func_80115864` through `func_80110D08`), kept as the byte].
    pub slope_suppressed: u8,
    /// +0x1D: a request runs \[O1\].
    pub turning: bool,
    /// +0x20 to +0x30: the request.
    pub target: f32,
    pub current: f32,
    pub velocity: f32,
    pub elapsed: f32,
    pub duration: f32,
}

impl Pitch {
    /// F24 \[fixed\]. Stores the frame's minimum and maximum and marks both as
    /// set.
    #[doc(alias = "func_80115828")]
    pub fn set_limits(&mut self, min: f32, max: f32) {
        self.min = min;
        self.max = max;
        self.has_min = true;
        self.has_max = true;
    }

    /// Stores the caller's word as the byte (`func_80115864` through
    /// `func_80110D08`).
    #[doc(alias = "func_80115864")]
    pub fn set_slope_suppressed(&mut self, value: i32) {
        self.slope_suppressed = value as u8;
    }

    /// Stores the band.
    #[doc(alias = "func_801158B0")]
    pub fn set_band(&mut self, low: f32, high: f32) {
        self.low = low;
        self.high = high;
    }

    /// The band's upper end.
    #[doc(alias = "func_80115E88")]
    pub fn high(&self) -> f32 {
        self.high
    }
}

// =================================================================== sway (component 1, 0x5C bytes)

/// T10 \[fixed\]. Component 1, the sway [L1: the bytes +0x00 to +0x27 that
/// this unit touches are named by their stores; O3: +0x04 is both the
/// second word of the vector the reset clears and the amount].
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Sway {
    /// +0x00: cleared by the reset; +0x04 is the amount (`set_amount`).
    pub unknown_00: [f32; 3],
    /// +0x0C, +0x10: copies of the override (`set_override`); no reader in
    /// the core (Q-4b3-10).
    pub unknown_0c: f32,
    pub unknown_10: u8,
    /// +0x14: cleared by the reset; +0x18 is half the amount.
    pub unknown_14: [f32; 3],
    /// +0x20, +0x24: the override's value and flag as stored first.
    pub unknown_20: f32,
    pub unknown_24: u8,
    /// +0x28, +0x2C: the reference yaw and whether it is set this frame.
    pub reference_yaw: f32,
    pub has_reference_yaw: bool,
    /// +0x2E \[O1: stored as the caller's word, tested; kept\].
    pub enabled: i16,
    /// +0x34, +0x3C: the offset and its velocity.
    pub offset: f32,
    pub offset_velocity: f32,
    /// +0x40: the target (the amount).
    pub target: f32,
    /// +0x44, +0x48: the override for one frame.
    pub override_target: f32,
    pub override_set: bool,
    /// +0x4C, +0x50: the flat speed and position of the sway.
    pub speed: f32,
    pub position: [f32; 2],
    /// +0x58.
    pub scale: f32,
}

impl Sway {
    /// F25 \[fixed\]. The reset: the two vectors and the flat speed and position
    /// cleared (`func_80115F98` is the vector's clear), the enable word 0, the
    /// scale 1.
    #[doc(alias = "func_80115FB0")]
    pub fn reset(&mut self) {
        self.unknown_00 = [0.0; 3];
        self.unknown_14 = [0.0; 3];
        self.speed = 0.0;
        self.position = [0.0; 2];
        self.enabled = 0;
        self.scale = 1.0;
    }

    /// Stores the amount at +0x04, half of it at +0x18 and the target.
    #[doc(alias = "func_80116050")]
    pub fn set_amount(&mut self, amount: f32) {
        self.unknown_00[1] = amount;
        self.unknown_14[1] = amount * 0.5;
        self.target = amount;
    }

    /// Stores the caller's word as the halfword (the sway's enable word, 0 after
    /// the reset).
    #[doc(alias = "func_8011607C")]
    pub fn set_enabled(&mut self, enabled: i32) {
        self.enabled = enabled as i16;
    }

    /// The sway's override for one frame: the value and its flag are stored
    /// first at +0x20 and +0x24 and copied to +0x0C and +0x10; the override's
    /// target and its flag are the value and 1.
    #[doc(alias = "func_801160DC")]
    pub fn set_override(&mut self, value: f32) {
        self.unknown_20 = value;
        self.unknown_0c = self.unknown_20;
        self.unknown_24 = 1;
        self.unknown_10 = self.unknown_24;
        self.override_target = value;
        self.override_set = true;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_target_gives_its_focus() {
        let target = Target {
            focus: Vec3 {
                x: 1.0,
                y: 2.0,
                z: 3.0,
            },
            held: Vec3 {
                x: 4.0,
                y: 5.0,
                z: 6.0,
            },
            ..Target::default()
        };
        assert_eq!(
            target.focus(),
            Vec3 {
                x: 1.0,
                y: 2.0,
                z: 3.0
            }
        );
    }

    #[test]
    fn the_roll_reset_keeps_the_roll() {
        let mut roll = Roll {
            lean: 1.0,
            speed: 2.0,
            factor: 3.0,
            roll: 4.0,
        };
        roll.reset();
        assert_eq!(
            roll,
            Roll {
                lean: 0.0,
                speed: 0.0,
                factor: 0.0,
                roll: 4.0
            }
        );
        roll.set_factor(0.5);
        assert_eq!(roll.factor, 0.5);
    }

    #[test]
    fn the_yaw_limit_is_stored_whole() {
        let mut yaw = Yaw::default();
        yaw.set_limit(YawLimit(3), 10.0, 20.0);
        assert_eq!(
            (yaw.limit, yaw.limit_from, yaw.limit_to),
            (YawLimit(3), 10.0, 20.0)
        );
    }

    #[test]
    fn a_nudge_needs_a_request_of_its_priority() {
        let mut yaw = Yaw {
            request: 1,
            priority: 2,
            yaw: 100.0,
            target_yaw: 7.0,
            ..Yaw::default()
        };
        yaw.nudge(5.0, 1);
        assert_eq!(yaw.target_yaw, 7.0, "another priority");
        yaw.nudge(5.0, 2);
        assert_eq!(yaw.target_yaw, 105.0);
        yaw.nudge(-5.0, 2);
        assert_eq!(yaw.target_yaw, 95.0);
        yaw.request = 0;
        yaw.nudge(5.0, 2);
        assert_eq!(yaw.target_yaw, 95.0, "no request");
        yaw.request = -1;
        assert_eq!(yaw.request_kind(), -1);
        yaw.nudge(1.0, 2);
        assert_eq!(yaw.target_yaw, 101.0, "any request but 0 counts");
    }

    #[test]
    fn a_press_counts_only_the_two_directions() {
        let mut turn = CButtonTurn::default();
        turn.press(1);
        turn.press(1);
        turn.press(0);
        assert_eq!(turn.held, [1, 2]);
        assert_eq!(turn.pressed, [1, 1]);
        let before = turn;
        for direction in [-1, 2, 3, i32::MIN, i32::MAX] {
            turn.press(direction);
            assert_eq!(turn, before, "direction {direction}");
        }
    }

    #[test]
    fn the_held_count_of_a_press_wraps() {
        let mut turn = CButtonTurn {
            held: [i16::MAX, 0],
            pressed: [0, 0],
        };
        turn.press(0);
        assert_eq!(turn.held, [i16::MIN, 0]);
    }

    #[test]
    fn the_distance_keeps_its_three_values_and_the_range() {
        let mut distance = Distance {
            near: 1.0,
            far: 2.0,
            height: 3.0,
            current_min: 4.0,
            current_max: 5.0,
            min: 6.0,
            max: 7.0,
        };
        assert_eq!(
            (distance.near(), distance.far(), distance.height()),
            (1.0, 2.0, 3.0)
        );
        distance.reset_current();
        assert_eq!((distance.current_min, distance.current_max), (6.0, 7.0));
        distance.set_range(8.0, 9.0);
        assert_eq!((distance.min, distance.max), (8.0, 9.0));
        assert_eq!((distance.current_min, distance.current_max), (6.0, 7.0));
    }

    #[test]
    fn the_pitch_limits_mark_both_ends_as_set() {
        let mut pitch = Pitch::default();
        pitch.set_limits(-10.0, 20.0);
        assert_eq!((pitch.min, pitch.max), (-10.0, 20.0));
        assert!(pitch.has_min && pitch.has_max);
        assert!(!pitch.slope_on);
        pitch.set_band(1.0, 2.0);
        assert_eq!((pitch.low, pitch.high()), (1.0, 2.0));
    }

    #[test]
    fn the_slope_flag_keeps_the_low_byte_of_the_word() {
        let mut pitch = Pitch::default();
        for (word, byte) in [(0, 0), (1, 1), (0x1FF, 0xFF), (-1, 0xFF), (0x100, 0)] {
            pitch.set_slope_suppressed(word);
            assert_eq!(pitch.slope_suppressed, byte, "word {word}");
        }
    }

    #[test]
    fn the_sway_reset_clears_and_scales() {
        let mut sway = Sway {
            unknown_00: [1.0; 3],
            unknown_14: [2.0; 3],
            speed: 3.0,
            position: [4.0; 2],
            enabled: 5,
            scale: 6.0,
            offset: 7.0,
            target: 8.0,
            ..Sway::default()
        };
        sway.reset();
        assert_eq!(sway.unknown_00, [0.0; 3]);
        assert_eq!(sway.unknown_14, [0.0; 3]);
        assert_eq!((sway.speed, sway.position), (0.0, [0.0; 2]));
        assert_eq!((sway.enabled, sway.scale), (0, 1.0));
        assert_eq!((sway.offset, sway.target), (7.0, 8.0));
    }

    #[test]
    fn the_sway_amount_is_stored_three_times() {
        let mut sway = Sway::default();
        sway.set_amount(3.0);
        assert_eq!(sway.unknown_00, [0.0, 3.0, 0.0]);
        assert_eq!(sway.unknown_14, [0.0, 1.5, 0.0]);
        assert_eq!(sway.target, 3.0);
    }

    #[test]
    fn the_sway_enable_word_keeps_the_low_half() {
        let mut sway = Sway::default();
        sway.set_enabled(0x1_0001);
        assert_eq!(sway.enabled, 1);
        sway.set_enabled(-1);
        assert_eq!(sway.enabled, -1);
    }

    #[test]
    fn the_sway_override_is_stored_with_its_flags() {
        let mut sway = Sway::default();
        sway.set_override(2.5);
        assert_eq!((sway.unknown_20, sway.unknown_0c), (2.5, 2.5));
        assert_eq!((sway.unknown_24, sway.unknown_10), (1, 1));
        assert_eq!((sway.override_target, sway.override_set), (2.5, true));
    }
}
