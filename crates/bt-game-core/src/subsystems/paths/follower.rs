//! The path follower: an actor's record of where it is on a path, and a
//! frame of following it (`D_80136EC0`, `core2/1EB0AD0.c`, `func_80105834`).
//!
//! Skeleton of wave 4b's step K0-D: the record `g2/paths.md` T7, 0x48 bytes
//! of six packed words and the floats between them (it replaces 4a's
//! `PathFollowerState([u8; 0x48])`; the committed methods of
//! [`PathWorld`](super::PathWorld) keep that form until 4a's snapshot unit
//! switches). The views of the packed words (`script()`, `path()`, ...) and the
//! functions (F13 to F20 and F30 to F54) are ported by the rest of that plan.

/// T7 [fixed; replaces 4a's `PathFollowerState([u8; 0x48])`]. A follower
/// (0x48 bytes). The script leaf (L8) shares the record; the fields only
/// it reads keep its provisional names.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PathFollower {
    /// +0x00: `script()` (31..24), `command()` (23..11, L8), `path()`
    /// (10..1, signed, -1 none), `started()` (0).
    pub head: FollowerHead,
    /// +0x04, +0x08 (L8).
    pub start_time: f32,
    pub saved_elapsed: f32,
    /// +0x0C, +0x10, +0x14.
    pub t: f32,
    pub previous_t: f32,
    pub speed: f32,
    /// +0x18: `snap_to_floor()` (31), `intro_sync()` (30); never read as
    /// a float (L8, Q-4b2-28).
    pub motion: FollowerMotion,
    /// +0x1C (L8).
    pub animation_duration: f32,
    /// +0x20: the wait in seconds.
    pub wait: f32,
    /// +0x24: `animation()` (31..17, L8), `interpolates_yaw()` (15),
    /// `interpolates_pitch()` (14), `faces_player()` (13), `wait_mode()`
    /// (12..9), `focus()` (8..6), `delete_at_end()` (5).
    pub options: FollowerOptions,
    /// +0x28: `speed_class()` (31..29), `node_link_bit()` (28),
    /// `travel_mode()` (27..26, L8), `event()` (25..18), `sequence()`
    /// (15..7), `reset_sequence()` (6), `follow()` (5..0).
    pub holds: FollowerHolds,
    /// +0x2C: the camera pod's time it waits for.
    pub cap: f32,
    /// +0x30 to +0x3C: the window of interpolation and its speeds.
    pub start_speed: f32,
    pub end_speed: f32,
    pub window_start: f32,
    pub window_end: f32,
    /// +0x40: `yaw_end()` (31..23), `yaw_start()` (22..14), `pitch_start()` (13..5).
    pub angles: FollowerAngles,
    /// +0x44: `on_clock()` (31), `blend_mode()` (30..29), `pitch_end()` (28..20).
    pub blend: FollowerBlend,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FollowerHead(pub u32);

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FollowerMotion(pub u32);

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FollowerOptions(pub u32);

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FollowerHolds(pub u32);

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FollowerAngles(pub u32);

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FollowerBlend(pub u32);
