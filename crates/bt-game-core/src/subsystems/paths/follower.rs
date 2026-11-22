//! The path follower: an actor's record of where it is on a path, and a
//! frame of following it (`D_80136EC0`, `core2/1EB0AD0.c`, `core2/1EAF950.c`,
//! `core2/1EDED00.c`).
//!
//! The record is `g2/paths.md` T7, 0x48 bytes of six packed words and the
//! floats between them (it replaces 4a's `PathFollowerState([u8; 0x48])`; the
//! committed methods of [`PathWorld`](super::PathWorld) keep that form until
//! 4a's snapshot unit switches).
//!
//! The part `rest_paths_a` of the plan's rest ports the stepping and the
//! orientation here (F13 to F20 of the plan, with the helpers F52 to F54;
//! the original names are the `doc(alias)` of each item):
//!
//! | Original | Rust |
//! |---|---|
//! | `func_800D7754` | [`set_orientation_mode`] |
//! | `func_800D7908` | [`face_point`] |
//! | `func_800D7948` | [`orient_follower`] |
//! | `func_800D7DE8` | [`orientation_flags`] |
//! | `func_800D7E38` | [`trigger_nodes`] |
//! | `func_800D8070` | [`advance_follower`] (with the helpers `hold_follower`, `trigger_passed_nodes`) |
//! | `func_800D8588` | [`step_follower`] |
//!
//! `func_800D7900` (empty, called once by `func_800D7948`) is dropped. The
//! functions from `func_80105410` on (F30 to F51) are the next part's.
//!
//! # The follower of an actor
//!
//! The original reaches the follower through `func_80105494` (F33, the next
//! part), which gives the pool's element of the actor's follower id, or NULL
//! for the id 0; every function here then reads or writes through the
//! pointer without a test. The functions here reach it through a private
//! accessor that stops with `paths: <function> on an actor without a
//! follower` (G11: the original reads or writes through NULL), or with `paths:
//! no follower pool` when the pool does not exist. A function that the
//! original lets pass without touching the follower (an unknown mode, a node
//! walk of a path without nodes) does not stop.
//!
//! # Equivalence decisions
//!
//! - **The 9-bit angles** of the blend (`yaw_end`, `yaw_start`,
//!   `pitch_start`, `pitch_end`) are converted to floats, whole degrees,
//!   before the angle difference.
//! - **The follow target's actor.** `D_8012BF70[follow]` holds the marker of
//!   the followed actor; `func_80106790` (`Actors::of_marker`) gives its
//!   actor, whose position the follower faces. A slot without a marker, and a
//!   focus slot of the registry without the marker it needs, stop (the
//!   original reads through NULL): `paths: follow slot <n> has no marker`,
//!   `paths: focus <n> has no marker`.
//! - **The focus numbers** run from 1 to the number of focus slots of the
//!   registry (G14): a number beyond stops with `paths: focus <n> beyond the
//!   slots`.
//! - **The node walk** ([`trigger_nodes`]) takes the directions +1 and -1
//!   only (every caller passes a literal); the original steps by `direction`
//!   nodes of 20 bytes. A walk that leaves the node list stops (G15): `paths:
//!   node walk leaves the node list`. The nudge of the parameter after a
//!   stop ([`node_nudge`]) is off in the data.
//! - **The calls into 4d** are [`PathLeafWorld`] methods (the node events,
//!   the script, the intro's clock, the sequence flag, the camera pod's
//!   clock); the game flags are [`ProgressWorld`](crate::subsystems::progress::ProgressWorld)'s, the player's position
//!   [`PlayerWorld`](crate::actors::framework::world::PlayerWorld)'s, the actors' positions and angles the framework's.
//! - **Order of the stores** of a step: the previous parameter, the
//!   parameter, the actor's position, then the first-step copy of the angles
//!   to the rotation and the orientation (the yaw before the pitch).

use crate::actors::framework::array::ActorIndex;
use crate::actors::framework::world::ActorWorld;
use crate::subsystems::paths::registry::{
    PathLeafWorld, PathsEnv, SplinePath, cache_loop_parameter, node_nudge, nodes_passed,
    untested_nodes, untested_path, untested_path_mut, wrapped_step,
};
use crate::subsystems::paths::{PathId, PathState};
use bt_core::math::angle::signed_angle_difference;
use bt_core::math::spatial::look_rotation;
use bt_core::math::spline_path::{position, tangent_and_angles};
use bt_core::math::trig::normalize_degrees;
use bt_core::math::vec3::Vec3;

/// The bits `width` wide of a word with their lowest bit at `low`.
const fn bit_field(word: u32, low: u32, width: u32) -> u32 {
    (word >> low) & ((1 << width) - 1)
}

/// A word with the bits `width` wide at `low` replaced by the low bits of
/// `value`.
const fn with_field(word: u32, low: u32, width: u32, value: u32) -> u32 {
    let mask = ((1 << width) - 1) << low;
    (word & !mask) | ((value << low) & mask)
}

/// A word with one bit set or cleared.
const fn with_flag(word: u32, bit: u32, on: bool) -> u32 {
    with_field(word, bit, 1, on as u32)
}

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

impl FollowerHead {
    /// Bits 31 to 24: the script of the follower (L8; nonzero runs the
    /// script after a step).
    pub fn script(self) -> u8 {
        bit_field(self.0, 24, 8) as u8
    }

    /// Bits 23 to 11: the script command's word index (L8, Q-4dL8-11 (c)).
    pub fn command(self) -> u32 {
        bit_field(self.0, 11, 13)
    }

    /// Bits 10 to 1: the path, signed; -1 for none.
    pub fn path(self) -> PathId {
        PathId(((self.0 << 21) as i32) >> 22)
    }

    /// Stores the path in bits 10 to 1 (its low ten bits).
    pub fn set_path(&mut self, path: PathId) {
        self.0 = with_field(self.0, 1, 10, path.0 as u32);
    }

    /// Bit 0: the follower has made its first step.
    pub fn started(self) -> bool {
        self.0 & 1 != 0
    }

    pub fn set_started(&mut self, on: bool) {
        self.0 = with_flag(self.0, 0, on);
    }
}

impl FollowerMotion {
    /// Bit 31: a physics step puts the actor on the floor after each step.
    pub fn snap_to_floor(self) -> bool {
        self.0 >> 31 != 0
    }

    /// Bit 30: the follower's waits use the intro's time.
    pub fn intro_sync(self) -> bool {
        self.0 >> 30 & 1 != 0
    }
}

impl FollowerOptions {
    /// Bit 15: the yaw follows the blend over the window (else the tangent).
    pub fn interpolates_yaw(self) -> bool {
        self.0 >> 15 & 1 != 0
    }

    pub fn set_interpolates_yaw(&mut self, on: bool) {
        self.0 = with_flag(self.0, 15, on);
    }

    /// Bit 14: the pitch follows the blend over the window.
    pub fn interpolates_pitch(self) -> bool {
        self.0 >> 14 & 1 != 0
    }

    pub fn set_interpolates_pitch(&mut self, on: bool) {
        self.0 = with_flag(self.0, 14, on);
    }

    /// Bit 13: the follower faces the player.
    pub fn faces_player(self) -> bool {
        self.0 >> 13 & 1 != 0
    }

    pub fn set_faces_player(&mut self, on: bool) {
        self.0 = with_flag(self.0, 13, on);
    }

    /// Bits 12 to 9: the wait mode (nonzero holds the follower).
    pub fn wait_mode(self) -> u32 {
        bit_field(self.0, 9, 4)
    }

    /// Bits 8 to 6: the focus slot the follower faces, from 1; 0 for none.
    pub fn focus(self) -> u32 {
        bit_field(self.0, 6, 3)
    }

    pub fn set_focus(&mut self, focus: u32) {
        self.0 = with_field(self.0, 6, 3, focus);
    }

    /// Bit 5: the actor is deleted when it reaches the path's end.
    pub fn delete_at_end(self) -> bool {
        self.0 >> 5 & 1 != 0
    }
}

impl FollowerHolds {
    /// Bits 31 to 29: the speed class.
    pub fn speed_class(self) -> u32 {
        bit_field(self.0, 29, 3)
    }

    /// Bit 28 (L8, Q-4dL8-11 (c)).
    pub fn node_link_bit(self) -> bool {
        self.0 >> 28 & 1 != 0
    }

    /// Bits 27 to 26 (L8, Q-4dL8-11 (c)).
    pub fn travel_mode(self) -> u32 {
        bit_field(self.0, 26, 2)
    }

    /// Bits 25 to 18: the script variable (from 1) the follower waits on;
    /// 0 for none.
    pub fn event(self) -> u32 {
        bit_field(self.0, 18, 8)
    }

    pub fn set_event(&mut self, event: u32) {
        self.0 = with_field(self.0, 18, 8, event);
    }

    /// Bits 15 to 7: the sequence (from 1) whose game flag the follower
    /// waits for; 0 for none.
    pub fn sequence(self) -> u32 {
        bit_field(self.0, 7, 9)
    }

    pub fn set_sequence(&mut self, sequence: u32) {
        self.0 = with_field(self.0, 7, 9, sequence);
    }

    /// Bit 6: the sequence's game flag is cleared when the wait ends.
    pub fn reset_sequence(self) -> bool {
        self.0 >> 6 & 1 != 0
    }

    pub fn set_reset_sequence(&mut self, on: bool) {
        self.0 = with_flag(self.0, 6, on);
    }

    /// Bits 5 to 0: the follow target slot, from 1; 0 for none.
    pub fn follow(self) -> u32 {
        bit_field(self.0, 0, 6)
    }

    pub fn set_follow(&mut self, follow: u32) {
        self.0 = with_field(self.0, 0, 6, follow);
    }
}

impl FollowerAngles {
    /// Bits 31 to 23: the whole degrees of the yaw at the window's end.
    pub fn yaw_end(self) -> u32 {
        bit_field(self.0, 23, 9)
    }

    /// Bits 22 to 14: the whole degrees of the yaw at the window's start.
    pub fn yaw_start(self) -> u32 {
        bit_field(self.0, 14, 9)
    }

    /// Bits 13 to 5: the whole degrees of the pitch at the window's start.
    pub fn pitch_start(self) -> u32 {
        bit_field(self.0, 5, 9)
    }
}

impl FollowerBlend {
    /// Bit 31: the window is in the path clock's ticks (else the
    /// parameter).
    pub fn on_clock(self) -> bool {
        self.0 >> 31 != 0
    }

    pub fn set_on_clock(&mut self, on: bool) {
        self.0 = with_flag(self.0, 31, on);
    }

    /// Bits 30 to 29: bit 0 blends the angles, bit 1 the speed.
    pub fn blend_mode(self) -> u32 {
        bit_field(self.0, 29, 2)
    }

    /// Bits 28 to 20: the whole degrees of the pitch at the window's end.
    pub fn pitch_end(self) -> u32 {
        bit_field(self.0, 20, 9)
    }
}

/// T8 \[fixed\]. The orientation flags (`func_800D7948`'s second argument).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OrientFlags(pub u32);

impl OrientFlags {
    /// Bit 0: the tangent as it is (else turned by 180 degrees, pitch mirrored).
    pub const FORWARD: u32 = 0x1;
    pub const TANGENT_YAW: u32 = 0x100;
    pub const TANGENT_PITCH: u32 = 0x200;
    pub const BLENDED_YAW: u32 = 0x800;
    pub const BLENDED_PITCH: u32 = 0x1000;
    /// The bits the step compares.
    pub const MODE_MASK: u32 = 0x3F00;
}

/// T9 \[preferred\]. A node index of the walk: an index, or the end marker
/// (-9999: the last node as a start, the count plus the offset as an end).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NodeIndex {
    At(i32),
    End,
}

/// The follower of an actor, or the stop of the original on its NULL (G11).
fn record<'w, W: ActorWorld + PathState>(
    world: &'w W,
    actor: ActorIndex,
    who: &'static str,
) -> &'w PathFollower {
    let id = world
        .actors()
        .get(actor)
        .activity
        .path_follower()
        .unwrap_or_else(|| panic!("paths: {who} on an actor without a follower"));
    let pool = world
        .paths()
        .followers
        .as_ref()
        .expect("paths: no follower pool");
    pool.at(i32::from(id.0.get()))
}

/// The follower of an actor to change (G11).
fn record_mut<'w, W: ActorWorld + PathState>(
    world: &'w mut W,
    actor: ActorIndex,
    who: &'static str,
) -> &'w mut PathFollower {
    let id = world
        .actors()
        .get(actor)
        .activity
        .path_follower()
        .unwrap_or_else(|| panic!("paths: {who} on an actor without a follower"));
    let pool = world
        .paths_mut()
        .followers
        .as_mut()
        .expect("paths: no follower pool");
    pool.at_mut(i32::from(id.0.get()))
}

/// F13. Sets the follower's orientation options for the mode 1 to 7: no
/// focus and no follow target, and the player, the yaw's and the pitch's
/// blend bits as the mode says (1: player, both blends; 2: no player, no yaw
/// blend; 3: no player, yaw blend; 4: no player, no pitch blend; 5: no
/// player, pitch blend; 6: none of them; 7: no player, both blends). Any
/// other mode does nothing.
///
/// # Panics
///
/// For a mode 1 to 7 on an actor without a follower (G11).
#[doc(alias = "func_800D7754")]
pub fn set_orientation_mode<W: ActorWorld + PathState>(
    world: &mut W,
    actor: ActorIndex,
    mode: i32,
) {
    if !(1..=7).contains(&mode) {
        return;
    }
    let follower = record_mut(world, actor, "set_orientation_mode");
    follower.holds.set_follow(0);
    follower.options.set_focus(0);
    let options = &mut follower.options;
    if mode == 1 {
        options.set_faces_player(true);
        options.set_interpolates_yaw(true);
        options.set_interpolates_pitch(true);
        return;
    }
    options.set_faces_player(false);
    match mode {
        2 => options.set_interpolates_yaw(false),
        3 => options.set_interpolates_yaw(true),
        4 => options.set_interpolates_pitch(false),
        5 => options.set_interpolates_pitch(true),
        6 => {
            options.set_interpolates_yaw(false);
            options.set_interpolates_pitch(false);
        }
        _ => {
            options.set_interpolates_yaw(true);
            options.set_interpolates_pitch(true);
        }
    }
}

/// F15. Turns the actor's target angles towards a point: the yaw and the
/// pitch of the line from the actor to the point ([`look_rotation`], which
/// the original calls with the point first and the actor's position second).
///
/// # Panics
///
/// As [`look_rotation`], before the target angles are stored.
#[doc(alias = "func_800D7908")]
pub fn face_point<W: ActorWorld>(world: &mut W, actor: ActorIndex, point: &Vec3) {
    let actor = world.actors_mut().get_mut(actor);
    let mut angles = Vec3::ZERO;
    look_rotation(&mut angles, point, &actor.position);
    actor.target_yaw = angles.y;
    actor.target_pitch = angles.x;
}

/// F54. The yaw and the pitch of the path's tangent at `t`; turned by 180
/// degrees (the pitch mirrored) unless the tangent is taken as it is.
///
/// # Panics
///
/// As [`tangent_and_angles`].
fn tangent_angles(path: &SplinePath, t: f32, forward: bool) -> (f32, f32) {
    let mut tangent = Vec3::ZERO;
    let mut angles = Vec3::ZERO;
    tangent_and_angles(path.subtype, &path.points, t, &mut tangent, &mut angles);
    if forward {
        (angles.y, angles.x)
    } else {
        let yaw = if angles.y >= 180.0 {
            angles.y - 180.0
        } else {
            angles.y + 180.0
        };
        (yaw, 360.0 - angles.x)
    }
}

/// The position a focus slot makes the follower face: the slot's own point
/// when it is fixed, else the position of the prop of the slot's marker.
///
/// # Panics
///
/// For a focus beyond the slots (G14), and for a slot without the marker it
/// needs.
fn focus_position<W: ActorWorld + PathState>(world: &W, focus: u32) -> Vec3 {
    let slot = world
        .paths()
        .registry
        .focus
        .get(focus as usize - 1)
        .unwrap_or_else(|| panic!("paths: focus {focus} beyond the slots"));
    let point = if slot.fixed {
        slot.position
    } else {
        let marker = slot
            .marker
            .unwrap_or_else(|| panic!("paths: focus {focus} has no marker"));
        let prop = world
            .markers()
            .get(marker)
            .prop
            .unwrap_or_else(|| panic!("paths: focus {focus} has a marker without a prop"));
        world.framework().props.prop(prop).position
    };
    Vec3 {
        x: f32::from(point.x),
        y: f32::from(point.y),
        z: f32::from(point.z),
    }
}

/// F16. Sets the actor's target angles for the follower's place on the path:
/// from the tangent (the bits of `flags`), then towards the follower's focus,
/// else its follow target, else the player; or else, over the window of the
/// follower, the blend of the angles and of the speed. The rotation then
/// becomes the target angles (the yaw first).
///
/// The window is read in the path's parameter, or in the path clock's ticks
/// when the follower says so; a window with a bound other than 0 that the
/// time has left is cleared.
///
/// # Panics
///
/// For an actor without a follower (G11), a path id the registry does not
/// have (when `flags` take the tangent, G12), a focus beyond the slots (G14),
/// a follow slot beyond the table (G13) or without a marker, and as the angle
/// functions of `bt_core` do (the tangent's, the blend's).
#[doc(alias = "func_800D7948")]
pub fn orient_follower<W: PathsEnv>(world: &mut W, actor: ActorIndex, flags: OrientFlags) {
    let who = "orient_follower";
    let follower = *record(world, actor, who);
    if flags.0 & (OrientFlags::TANGENT_YAW | OrientFlags::TANGENT_PITCH) != 0 {
        let path = untested_path(&world.paths().registry, follower.head.path());
        let (yaw, pitch) = tangent_angles(path, follower.t, flags.0 & OrientFlags::FORWARD != 0);
        let actor = world.actors_mut().get_mut(actor);
        if flags.0 & OrientFlags::TANGENT_YAW != 0 {
            actor.target_yaw = yaw;
        }
        if flags.0 & OrientFlags::TANGENT_PITCH != 0 {
            actor.target_pitch = pitch;
        }
    }
    if follower.options.focus() != 0 {
        let point = focus_position(world, follower.options.focus());
        face_point(world, actor, &point);
    } else if follower.holds.follow() != 0 {
        let slot = follower.holds.follow() as usize;
        let marker = super::registry::follow_target(world, slot)
            .unwrap_or_else(|| panic!("paths: follow slot {slot} has no marker"));
        let followed = world.actors().of_marker(world.markers(), marker);
        let point = world.actors().get(followed).position;
        face_point(world, actor, &point);
    } else if follower.options.faces_player() {
        let point = world.player_position();
        face_point(world, actor, &point);
    } else {
        blend_window(world, actor, flags, &follower);
    }
    let actor = world.actors_mut().get_mut(actor);
    actor.rotation.y = actor.target_yaw;
    actor.rotation.x = actor.target_pitch;
}

/// F16's last branch: the blend of the angles and of the speed over the
/// follower's window.
fn blend_window<W: ActorWorld + PathState>(
    world: &mut W,
    actor: ActorIndex,
    flags: OrientFlags,
    follower: &PathFollower,
) {
    let time = if follower.blend.on_clock() {
        world.paths().registry.clock
    } else {
        follower.t
    };
    if follower.window_start <= time && time < follower.window_end {
        let blend = (time - follower.window_start) / (follower.window_end - follower.window_start);
        if follower.blend.blend_mode() & 1 != 0 {
            let angles = follower.angles;
            if flags.0 & OrientFlags::BLENDED_YAW != 0 {
                let start = angles.yaw_start() as f32;
                let yaw = normalize_degrees(
                    signed_angle_difference(angles.yaw_end() as f32, start) * blend + start,
                );
                world.actors_mut().get_mut(actor).target_yaw = yaw;
            }
            if flags.0 & OrientFlags::BLENDED_PITCH != 0 {
                let start = angles.pitch_start() as f32;
                let pitch = normalize_degrees(
                    signed_angle_difference(follower.blend.pitch_end() as f32, start) * blend
                        + start,
                );
                world.actors_mut().get_mut(actor).target_pitch = pitch;
            }
        }
        if follower.blend.blend_mode() & 2 != 0 {
            let speed = (follower.end_speed - follower.start_speed) * blend + follower.start_speed;
            record_mut(world, actor, "orient_follower").speed = speed;
        }
    } else if follower.window_start != 0.0 || follower.window_end != 0.0 {
        let follower = record_mut(world, actor, "orient_follower");
        follower.window_start = 0.0;
        follower.blend.set_on_clock(false);
        follower.window_end = 0.0;
    }
}

/// F17. The yaw's and the pitch's sources as orientation flags: the blend's
/// when the follower interpolates it, else the tangent's.
///
/// # Panics
///
/// For an actor without a follower (G11).
#[doc(alias = "func_800D7DE8")]
pub fn orientation_flags<W: ActorWorld + PathState>(world: &W, actor: ActorIndex) -> OrientFlags {
    let options = record(world, actor, "orientation_flags").options;
    let yaw = if options.interpolates_yaw() {
        OrientFlags::BLENDED_YAW
    } else {
        OrientFlags::TANGENT_YAW
    };
    let pitch = if options.interpolates_pitch() {
        OrientFlags::BLENDED_PITCH
    } else {
        OrientFlags::TANGENT_PITCH
    };
    OrientFlags(yaw + pitch)
}

/// F18. Triggers the nodes of a path from `first` to before `end` (the end
/// marker [`NodeIndex::End`] is the last node as a start and the node count
/// plus `end_offset` as an end), by `direction` (+1 or -1): forward the nodes
/// not marked backward, backward the marked ones; the walk stops after a
/// node whose event answers 1, and the answer is the last node's. After each
/// node that ran, a window of the follower that the parameter has left is
/// cleared. With the nudge set ([`node_nudge`]) a walk that ended on a stop
/// moves the follower's parameter 0.00001 past the value it had before the
/// last node ran.
///
/// A path without nodes answers 0 and touches nothing.
///
/// # Panics
///
/// For a path id the registry does not have (G12), a direction other than
/// +1 and -1, a walk that leaves the node list (G15), and, once a node has
/// run, an actor without a follower (G11).
#[doc(alias = "func_800D7E38")]
pub fn trigger_nodes<W: ActorWorld + PathState + PathLeafWorld>(
    world: &mut W,
    actor: ActorIndex,
    path: PathId,
    first: NodeIndex,
    end: NodeIndex,
    end_offset: i32,
    direction: i32,
) -> i32 {
    walk_nodes(
        world,
        actor,
        path,
        first,
        end,
        end_offset,
        direction,
        node_nudge(),
    )
}

/// F18 with the nudge given (the data's flag is off).
#[allow(clippy::too_many_arguments)]
fn walk_nodes<W: ActorWorld + PathState + PathLeafWorld>(
    world: &mut W,
    actor: ActorIndex,
    path: PathId,
    first: NodeIndex,
    end: NodeIndex,
    end_offset: i32,
    direction: i32,
    nudge: bool,
) -> i32 {
    assert!(
        direction == 1 || direction == -1,
        "trigger_nodes: a node walk steps by 1 or -1, not {direction}"
    );
    let who = "trigger_nodes";
    let count = untested_nodes(&world.paths().registry, path).len() as i32;
    if count == 0 {
        return 0;
    }
    let mut index = match first {
        NodeIndex::End => count - 1,
        NodeIndex::At(index) => index,
    };
    let end_index = match end {
        NodeIndex::End => count + end_offset,
        NodeIndex::At(index) => index,
    };
    let mut result = 0;
    let mut saved_position = 0.0;
    while index != end_index && result != 1 {
        assert!(
            (0..count).contains(&index),
            "paths: node walk leaves the node list"
        );
        let node = untested_nodes(&world.paths().registry, path)[index as usize];
        if (direction > 0 && !node.link.triggers_backward())
            || (direction < 0 && node.link.triggers_backward())
        {
            if nudge {
                saved_position = record(world, actor, who).t;
            }
            result = world.run_node(actor, path, index as usize);
            let follower = record_mut(world, actor, who);
            if (follower.window_start != 0.0 || follower.window_end != 0.0)
                && !(follower.t >= follower.window_start && follower.t < follower.window_end)
            {
                follower.window_start = 0.0;
                follower.window_end = 0.0;
            }
        }
        index += direction;
    }
    if nudge && result == 1 {
        record_mut(world, actor, who).t = 1e-05 + saved_position;
    }
    result
}

/// F52. The waits that hold a follower in place for a step: the wait in
/// seconds counts down (on the intro's time when the follower says so), a
/// sequence ends when its game flag is set (and clears the flag if the
/// follower asks), a script variable that is 0 ends the follower's wait on
/// it, and the camera pod's time ends the wait for it.
fn hold_follower<W: PathsEnv>(world: &mut W, actor: ActorIndex) {
    let who = "advance_follower";
    let follower = *record(world, actor, who);
    if follower.wait != 0.0 {
        let delta = if follower.motion.intro_sync() {
            world.scaled_frame_time()
        } else {
            world.frame_time().delta()
        };
        let follower = record_mut(world, actor, who);
        follower.wait -= delta;
        if follower.wait < 0.0 {
            follower.wait = 0.0;
        }
    }
    let sequence = follower.holds.sequence();
    if sequence != 0 {
        let flag = world.sequence_flag(sequence as i32 - 1);
        if world.progress_flag(flag) {
            if follower.holds.reset_sequence() {
                record_mut(world, actor, who)
                    .holds
                    .set_reset_sequence(false);
                let flag = world.sequence_flag(sequence as i32 - 1);
                world.clear_progress_flag(flag);
            }
            record_mut(world, actor, who).holds.set_sequence(0);
        }
    }
    let event = follower.holds.event();
    if event != 0 && world.paths().registry.script_variable(event as usize - 1) == 0 {
        record_mut(world, actor, who).holds.set_event(0);
    }
    if follower.cap > 0.0 && world.pod_reached(follower.cap) {
        record_mut(world, actor, who).cap = 0.0;
    }
}

/// F53. Triggers the nodes a step passed, by the direction of travel (the
/// sign of the speed) and whether the parameter wrapped: forward over the
/// nodes from `before` to `after` (a wrap: to the end, then, if that walk
/// ended without an answer, from the loop parameter's node to `after`), and
/// backward the same way from the node before `before` (and from the last
/// node). A node that answers 2 in a forward step asks for another step. A
/// speed of 0 triggers nothing.
fn trigger_passed_nodes<W: ActorWorld + PathState + PathLeafWorld>(
    world: &mut W,
    actor: ActorIndex,
    path: PathId,
    speed: f32,
    before: i32,
    after: i32,
    wrapped: bool,
) {
    if speed > 0.0 {
        if !wrapped {
            let answer = trigger_nodes(
                world,
                actor,
                path,
                NodeIndex::At(before),
                NodeIndex::At(after),
                0,
                1,
            );
            if answer == 2 {
                world.paths_mut().registry.step_again = true;
            }
        } else if trigger_nodes(
            world,
            actor,
            path,
            NodeIndex::At(before),
            NodeIndex::End,
            0,
            1,
        ) == 0
        {
            let looped =
                cache_loop_parameter(untested_path_mut(&mut world.paths_mut().registry, path));
            let from = nodes_passed(&world.paths().registry, path, looped);
            trigger_nodes(
                world,
                actor,
                path,
                NodeIndex::At(from),
                NodeIndex::At(after),
                0,
                1,
            );
        }
    } else if speed < 0.0 {
        if !wrapped {
            trigger_nodes(
                world,
                actor,
                path,
                NodeIndex::At(before - 1),
                NodeIndex::At(after - 1),
                0,
                -1,
            );
        } else if trigger_nodes(
            world,
            actor,
            path,
            NodeIndex::At(before - 1),
            NodeIndex::At(-1),
            0,
            -1,
        ) == 0
        {
            trigger_nodes(
                world,
                actor,
                path,
                NodeIndex::End,
                NodeIndex::At(after - 1),
                0,
                -1,
            );
        }
    }
}

/// The flags of the orientation after the nodes of a step ran: the flags the
/// caller passed, except that when the follower's orientation sources changed
/// (`before` to `after`) from the ones the flags held, the new sources replace
/// the old.
fn sources_after_nodes(before: OrientFlags, after: OrientFlags, flags: OrientFlags) -> OrientFlags {
    if before == after || before.0 != flags.0 & OrientFlags::MODE_MASK {
        flags
    } else {
        OrientFlags(flags.0 & !OrientFlags::MODE_MASK | after.0 & OrientFlags::MODE_MASK)
    }
}

/// Whether a step passed nodes: the node counts differ, or the parameter
/// wrapped (the nodes at both ends of the path are then walked).
fn nodes_between(before: i32, after: i32, wrapped: bool) -> bool {
    before != after || wrapped
}

/// F19. One step of the follower along its path: the parameter moves on
/// unless a wait holds it (`hold_follower`), the actor is put on the path,
/// the nodes passed are triggered, and the actor is oriented. The first step
/// copies the target angles into the rotation first. Whether the actor had a
/// path (false for -1, and nothing is stored).
///
/// The orientation takes `flags`; when the nodes changed the follower's
/// orientation sources ([`orientation_flags`] before and after) from the ones
/// `flags` held, the new sources replace them.
///
/// # Panics
///
/// For an actor without a follower (G11), a path id the registry does not
/// have (G12), and as the callees do.
#[doc(alias = "func_800D8070")]
pub fn advance_follower<W: PathsEnv>(world: &mut W, actor: ActorIndex, flags: OrientFlags) -> bool {
    let who = "advance_follower";
    let follower = *record(world, actor, who);
    let speed = follower.speed;
    let path = follower.head.path();
    if path == PathId(-1) {
        return false;
    }
    record_mut(world, actor, who).previous_t = follower.t;
    let nodes_before = nodes_passed(&world.paths().registry, path, follower.t);
    let mut wrapped = false;
    let free = follower.wait == 0.0
        && follower.options.wait_mode() == 0
        && follower.holds.sequence() == 0
        && follower.holds.event() == 0
        && follower.cap == 0.0;
    if free {
        let intro_sync = untested_path(&world.paths().registry, path).intro_sync;
        let delta = if intro_sync {
            world.scaled_frame_time()
        } else {
            world.frame_time().delta()
        };
        let stepped = wrapped_step(
            untested_path_mut(&mut world.paths_mut().registry, path),
            delta,
            follower.t,
            speed,
        );
        wrapped = stepped.1;
        record_mut(world, actor, who).t = stepped.0;
        let route = untested_path(&world.paths().registry, path);
        let point = position(route.subtype, &route.points, stepped.0);
        world.actors_mut().get_mut(actor).position = point;
    } else {
        hold_follower(world, actor);
    }
    let follower = *record(world, actor, who);
    let nodes_after = nodes_passed(&world.paths().registry, path, follower.t);
    if !follower.head.started() {
        record_mut(world, actor, who).head.set_started(true);
        let actor = world.actors_mut().get_mut(actor);
        actor.rotation.y = actor.target_yaw;
        actor.rotation.x = actor.target_pitch;
    }
    if !nodes_between(nodes_before, nodes_after, wrapped) {
        orient_follower(world, actor, flags);
    } else {
        let before = orientation_flags(world, actor);
        trigger_passed_nodes(
            world,
            actor,
            path,
            speed,
            nodes_before,
            nodes_after,
            wrapped,
        );
        let after = orientation_flags(world, actor);
        orient_follower(world, actor, sources_after_nodes(before, after, flags));
    }
    true
}

/// F20. Steps the follower ([`advance_follower`]) while a node asks for
/// another step, then runs its script if it has one; whether any step had a
/// path.
///
/// # Panics
///
/// As [`advance_follower`].
#[doc(alias = "func_800D8588")]
pub fn step_follower<W: PathsEnv>(world: &mut W, actor: ActorIndex, flags: OrientFlags) -> bool {
    let mut total = 0i32;
    loop {
        world.paths_mut().registry.step_again = false;
        total += i32::from(advance_follower(world, actor, flags));
        if !world.paths().registry.step_again {
            break;
        }
    }
    if record(world, actor, "step_follower").head.script() != 0 {
        world.run_script(actor);
    }
    total != 0
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::actors::framework::array::{Actor, Actors};
    use crate::actors::framework::components::PathFollowerId;
    use crate::actors::framework::kind::{ActorId, ActorInfo, KindRef};
    use crate::actors::framework::markers::MarkerId;
    use crate::actors::framework::world::Framework;
    use crate::subsystems::paths::registry::{
        PathFocus, PathNode, PathRegistry, follow_target, register_path, set_follow_target,
    };
    use crate::subsystems::paths::{NodeLink, Paths};
    use bt_core::collections::FreeListPool;
    use bt_core::math::vec3::ShortVec3;

    /// A world with one follower on actor 0 and a straight path of two
    /// points from (0, 0, 0) to (100, 0, 0).
    struct TestWorld {
        framework: Framework,
        paths: Paths,
        log: Vec<String>,
        node_answers: Vec<i32>,
    }

    impl PathState for TestWorld {
        fn paths(&self) -> &Paths {
            &self.paths
        }
        fn paths_mut(&mut self) -> &mut Paths {
            &mut self.paths
        }
    }

    impl ActorWorld for TestWorld {
        fn framework(&self) -> &Framework {
            &self.framework
        }
        fn framework_mut(&mut self) -> &mut Framework {
            &mut self.framework
        }
        fn kind_info(&mut self, _: KindRef) -> &ActorInfo<Self> {
            unreachable!("the paths ask no kind")
        }
        fn kind_of(&mut self, _: ActorId) -> Option<KindRef> {
            unreachable!("the paths ask no kind")
        }
    }

    impl PathLeafWorld for TestWorld {
        fn build_paths(&mut self) {
            self.log.push("build_paths".into());
        }
        fn free_path_data(&mut self) {
            self.log.push("free_path_data".into());
        }
        fn load_path_programs(&mut self) {
            self.log.push("load_path_programs".into());
        }
        fn run_script(&mut self, _: ActorIndex) {
            unreachable!("no script")
        }
        fn run_node(&mut self, actor: ActorIndex, path: PathId, node: usize) -> i32 {
            self.log
                .push(format!("run_node {} {} {}", actor.0, path.0, node));
            if self.node_answers.is_empty() {
                0
            } else {
                self.node_answers.remove(0)
            }
        }
        fn scaled_frame_time(&mut self) -> f32 {
            unreachable!("no intro time")
        }
        fn sequence_flag(&mut self, _: i32) -> crate::subsystems::progress::GameFlag {
            unreachable!("no sequence")
        }
        fn pod_reached(&mut self, _: f32) -> bool {
            unreachable!("no pod")
        }
    }

    fn point(x: f32, y: f32, z: f32) -> Vec3 {
        Vec3 { x, y, z }
    }

    fn node(t: f32, backward: bool) -> PathNode {
        PathNode {
            t,
            link: NodeLink(u32::from(backward)),
            ..PathNode::default()
        }
    }

    fn world(nodes: Vec<PathNode>) -> TestWorld {
        let mut registry = PathRegistry::default();
        let path = SplinePath {
            points: vec![point(0.0, 0.0, 0.0), point(100.0, 0.0, 0.0)],
            ..SplinePath::default()
        };
        register_path(&mut registry, path, nodes);
        let mut pool = FreeListPool::<PathFollower>::new(4);
        let (id, follower) = pool.take_slot();
        assert_eq!(id, 1);
        follower.head.set_path(PathId(0));
        follower.speed = 100.0;
        let mut actor = Actor::default();
        actor
            .activity
            .set_path_follower(PathFollowerId::from_raw(1));
        let mut world = TestWorld {
            framework: Framework::default(),
            paths: Paths {
                followers: Some(pool),
                registry,
                ..Paths::default()
            },
            log: Vec::new(),
            node_answers: Vec::new(),
        };
        world.framework.actors = Actors::from_actors(vec![actor]);
        world
    }

    fn follower_of(world: &TestWorld) -> &PathFollower {
        world.paths.followers.as_ref().unwrap().at(1)
    }

    fn follower_mut_of(world: &mut TestWorld) -> &mut PathFollower {
        world.paths.followers.as_mut().unwrap().at_mut(1)
    }

    fn without_follower(world: &mut TestWorld) {
        world
            .framework
            .actors
            .get_mut(A)
            .activity
            .set_path_follower(None);
    }

    const A: ActorIndex = ActorIndex(0);

    #[test]
    fn the_views_read_and_write_their_bits() {
        let mut head = FollowerHead(0xAB00_0000 | 0x7FF);
        assert_eq!(head.script(), 0xAB);
        assert_eq!(head.path(), PathId(-1));
        assert!(head.started());
        head.set_path(PathId(5));
        assert_eq!(head.path(), PathId(5));
        assert_eq!(head.0, 0xAB00_0000 | 0x00B);
        head.set_path(PathId(-512));
        assert_eq!(head.path(), PathId(-512));
        head.set_started(false);
        assert_eq!(head.0 & 1, 0);
        assert_eq!(FollowerHead(0x00FF_F800).command(), 0x1FFF);
        let options = FollowerOptions(0xFFFF_FFFF);
        assert!(options.interpolates_yaw() && options.interpolates_pitch());
        assert!(options.faces_player() && options.delete_at_end());
        assert_eq!((options.wait_mode(), options.focus()), (15, 7));
        let options = FollowerOptions(1 << 15);
        assert!(options.interpolates_yaw() && !options.interpolates_pitch());
        assert_eq!(FollowerOptions(5 << 6).focus(), 5);
        let holds = FollowerHolds(0xFFFF_FFFF);
        assert_eq!((holds.speed_class(), holds.travel_mode()), (7, 3));
        assert_eq!(
            (holds.event(), holds.sequence(), holds.follow()),
            (255, 511, 63)
        );
        assert!(holds.node_link_bit() && holds.reset_sequence());
        assert_eq!(FollowerHolds(0xFF << 18).event(), 255);
        assert_eq!(FollowerHolds(0x1FF << 7).sequence(), 511);
        assert_eq!(FollowerHolds(1 << 6).follow(), 0);
        let angles = FollowerAngles(0x1FF << 23 | 5 << 14 | 7 << 5);
        assert_eq!(
            (angles.yaw_end(), angles.yaw_start(), angles.pitch_start()),
            (511, 5, 7)
        );
        let blend = FollowerBlend(1 << 31 | 3 << 29 | 0x1FF << 20);
        assert!(blend.on_clock());
        assert_eq!((blend.blend_mode(), blend.pitch_end()), (3, 511));
        assert!(FollowerMotion(1 << 31).snap_to_floor());
        assert!(FollowerMotion(1 << 30).intro_sync());
        assert!(!FollowerMotion(1 << 31).intro_sync());
    }

    #[test]
    fn the_modes_set_the_orientation_bits() {
        let mut world = world(vec![]);
        follower_mut_of(&mut world).holds.set_follow(9);
        follower_mut_of(&mut world).options.set_focus(3);
        set_orientation_mode(&mut world, A, 1);
        let options = follower_of(&world).options;
        assert!(
            options.faces_player() && options.interpolates_yaw() && options.interpolates_pitch()
        );
        assert_eq!(
            (options.focus(), follower_of(&world).holds.follow()),
            (0, 0)
        );
        // Each mode on a follower that has the other bits both ways: only
        // the bits the mode names change.
        let modes: [(i32, bool, Option<bool>, Option<bool>); 6] = [
            (2, false, Some(false), None),
            (3, false, Some(true), None),
            (4, false, None, Some(false)),
            (5, false, None, Some(true)),
            (6, false, Some(false), Some(false)),
            (7, false, Some(true), Some(true)),
        ];
        for (mode, player, yaw, pitch) in modes {
            for (start_yaw, start_pitch) in [(false, false), (true, true), (true, false)] {
                let options = &mut follower_mut_of(&mut world).options;
                options.set_faces_player(true);
                options.set_interpolates_yaw(start_yaw);
                options.set_interpolates_pitch(start_pitch);
                set_orientation_mode(&mut world, A, mode);
                let o = follower_of(&world).options;
                assert_eq!(o.faces_player(), player, "mode {mode}");
                assert_eq!(
                    o.interpolates_yaw(),
                    yaw.unwrap_or(start_yaw),
                    "mode {mode}"
                );
                assert_eq!(
                    o.interpolates_pitch(),
                    pitch.unwrap_or(start_pitch),
                    "mode {mode}"
                );
            }
        }
        let before = *follower_of(&world);
        for other in [0, 8, -1, i32::MAX] {
            set_orientation_mode(&mut world, A, other);
            assert_eq!(*follower_of(&world), before);
        }
    }

    #[test]
    #[should_panic(expected = "paths: set_orientation_mode on an actor without a follower")]
    fn g11_a_mode_on_an_actor_without_a_follower_stops() {
        let mut world = world(vec![]);
        without_follower(&mut world);
        set_orientation_mode(&mut world, A, 3);
    }

    #[test]
    fn g11_an_unknown_mode_does_not_touch_the_follower() {
        let mut world = world(vec![]);
        without_follower(&mut world);
        set_orientation_mode(&mut world, A, 9);
    }

    #[test]
    #[should_panic(expected = "paths: orientation_flags on an actor without a follower")]
    fn g11_the_flags_of_an_actor_without_a_follower_stop() {
        let mut world = world(vec![]);
        without_follower(&mut world);
        orientation_flags(&world, A);
    }

    #[test]
    #[should_panic(expected = "paths: no follower pool")]
    fn a_follower_without_a_pool_stops() {
        let mut world = world(vec![]);
        world.paths.followers = None;
        orientation_flags(&world, A);
    }

    #[test]
    fn the_orientation_flags_follow_the_two_blend_bits() {
        let mut world = world(vec![]);
        assert_eq!(orientation_flags(&world, A), OrientFlags(0x100 + 0x200));
        follower_mut_of(&mut world)
            .options
            .set_interpolates_yaw(true);
        assert_eq!(orientation_flags(&world, A), OrientFlags(0x800 + 0x200));
        follower_mut_of(&mut world)
            .options
            .set_interpolates_pitch(true);
        assert_eq!(orientation_flags(&world, A), OrientFlags(0x800 + 0x1000));
        follower_mut_of(&mut world)
            .options
            .set_interpolates_yaw(false);
        assert_eq!(orientation_flags(&world, A), OrientFlags(0x100 + 0x1000));
    }

    #[test]
    fn a_backward_walk_triggers_the_marked_nodes() {
        let nodes = vec![
            node(0.1, true),
            node(0.2, false),
            node(0.3, true),
            node(0.4, true),
        ];
        let mut world = world(nodes);
        let end = NodeIndex::At(-1);
        assert_eq!(
            trigger_nodes(&mut world, A, PathId(0), NodeIndex::At(3), end, 0, -1),
            0
        );
        assert_eq!(
            world.log,
            ["run_node 0 0 3", "run_node 0 0 2", "run_node 0 0 0"]
        );
    }

    #[test]
    fn a_forward_walk_triggers_the_unmarked_nodes_and_stops_after_an_answer_of_one() {
        let nodes = vec![
            node(0.1, false),
            node(0.2, true),
            node(0.3, false),
            node(0.4, false),
        ];
        let mut world = world(nodes);
        world.node_answers = vec![0, 1];
        let answer = trigger_nodes(
            &mut world,
            A,
            PathId(0),
            NodeIndex::At(0),
            NodeIndex::End,
            0,
            1,
        );
        assert_eq!(answer, 1);
        assert_eq!(world.log, ["run_node 0 0 0", "run_node 0 0 2"]);
    }

    #[test]
    fn the_end_marker_is_the_last_node_or_the_count_plus_the_offset() {
        let nodes = vec![node(0.1, false), node(0.2, true), node(0.3, true)];
        let mut world = world(nodes);
        trigger_nodes(
            &mut world,
            A,
            PathId(0),
            NodeIndex::End,
            NodeIndex::At(0),
            0,
            -1,
        );
        assert_eq!(world.log, ["run_node 0 0 2", "run_node 0 0 1"]);
        world.log.clear();
        trigger_nodes(
            &mut world,
            A,
            PathId(0),
            NodeIndex::At(0),
            NodeIndex::End,
            -1,
            1,
        );
        assert_eq!(world.log, ["run_node 0 0 0"]);
    }

    #[test]
    fn a_walk_over_a_path_without_nodes_answers_zero_and_asks_for_no_follower() {
        let mut world = world(vec![]);
        without_follower(&mut world);
        let answer = trigger_nodes(
            &mut world,
            A,
            PathId(0),
            NodeIndex::At(0),
            NodeIndex::End,
            0,
            1,
        );
        assert_eq!(answer, 0);
        assert!(world.log.is_empty());
    }

    #[test]
    fn a_node_that_ran_clears_a_window_the_parameter_has_left() {
        let mut world = world(vec![node(0.1, false), node(0.2, false)]);
        let follower = follower_mut_of(&mut world);
        follower.window_start = 0.4;
        follower.window_end = 0.6;
        follower.t = 0.3;
        let (first, end) = (NodeIndex::At(0), NodeIndex::At(1));
        trigger_nodes(&mut world, A, PathId(0), first, end, 0, 1);
        let follower = follower_of(&world);
        assert_eq!((follower.window_start, follower.window_end), (0.0, 0.0));
        let follower = follower_mut_of(&mut world);
        follower.window_start = 0.2;
        follower.window_end = 0.6;
        trigger_nodes(&mut world, A, PathId(0), first, end, 0, 1);
        assert_eq!(follower_of(&world).window_start, 0.2);
        // The bounds of the window are inclusive at the start only.
        follower_mut_of(&mut world).window_end = 0.3;
        trigger_nodes(&mut world, A, PathId(0), first, end, 0, 1);
        assert_eq!(follower_of(&world).window_end, 0.0);
    }

    #[test]
    fn the_nudge_moves_the_parameter_past_the_saved_one_after_a_stop() {
        let mut world = world(vec![node(0.1, false)]);
        follower_mut_of(&mut world).t = 0.25;
        world.node_answers = vec![1];
        let (first, end) = (NodeIndex::At(0), NodeIndex::End);
        let answer = walk_nodes(&mut world, A, PathId(0), first, end, 0, 1, true);
        assert_eq!(answer, 1);
        assert_eq!(follower_of(&world).t, 1e-05 + 0.25);
        // Without a stop it stays.
        follower_mut_of(&mut world).t = 0.25;
        world.node_answers = vec![0];
        walk_nodes(&mut world, A, PathId(0), first, end, 0, 1, true);
        assert_eq!(follower_of(&world).t, 0.25);
        // The data's flag is off.
        assert!(!node_nudge());
    }

    #[test]
    #[should_panic(expected = "paths: node walk leaves the node list")]
    fn g15_a_walk_whose_end_lies_behind_its_start_leaves_the_list() {
        let mut world = world(vec![node(0.1, false), node(0.2, false)]);
        let (first, end) = (NodeIndex::At(1), NodeIndex::At(0));
        trigger_nodes(&mut world, A, PathId(0), first, end, 0, 1);
    }

    #[test]
    #[should_panic(expected = "paths: no path 3")]
    fn g12_a_walk_of_an_unknown_path_stops() {
        let mut world = world(vec![]);
        let (first, end) = (NodeIndex::At(0), NodeIndex::End);
        trigger_nodes(&mut world, A, PathId(3), first, end, 0, 1);
    }

    #[test]
    #[should_panic(expected = "trigger_nodes: a node walk steps by 1 or -1, not 2")]
    fn a_walk_steps_by_one() {
        let mut world = world(vec![node(0.1, false)]);
        let (first, end) = (NodeIndex::At(0), NodeIndex::End);
        trigger_nodes(&mut world, A, PathId(0), first, end, 0, 2);
    }

    #[test]
    #[should_panic(expected = "paths: trigger_nodes on an actor without a follower")]
    fn g11_a_node_that_ran_needs_the_follower() {
        let mut world = world(vec![node(0.1, false)]);
        without_follower(&mut world);
        let (first, end) = (NodeIndex::At(0), NodeIndex::End);
        trigger_nodes(&mut world, A, PathId(0), first, end, 0, 1);
    }

    #[test]
    fn the_follow_targets_hold_the_actors_marker() {
        let mut world = world(vec![]);
        world.framework.actors.get_mut(A).marker = Some(MarkerId(7));
        set_follow_target(&mut world, A, 0);
        set_follow_target(&mut world, A, 32);
        assert_eq!(follow_target(&world, 32), Some(MarkerId(7)));
        assert_eq!(follow_target(&world, 31), None);
        world.framework.actors.get_mut(A).marker = None;
        set_follow_target(&mut world, A, 32);
        assert_eq!(follow_target(&world, 32), None);
    }

    #[test]
    #[should_panic(expected = "paths: follow slot 33 beyond the table")]
    fn g13_a_follow_slot_beyond_the_table_stops_on_a_write() {
        let mut world = world(vec![]);
        set_follow_target(&mut world, A, 33);
    }

    #[test]
    #[should_panic(expected = "paths: follow slot 63 beyond the table")]
    fn g13_a_follow_slot_beyond_the_table_stops_on_a_read() {
        let world = world(vec![]);
        follow_target(&world, 63);
    }

    #[test]
    #[should_panic(expected = "paths: focus 4 beyond the slots")]
    fn g14_a_focus_beyond_the_slots_stops() {
        let mut world = world(vec![]);
        world.paths.registry.focus = vec![PathFocus::default(); 3];
        focus_position(&world, 4);
    }

    #[test]
    #[should_panic(expected = "paths: focus 1 has no marker")]
    fn a_focus_slot_without_a_marker_stops() {
        let mut world = world(vec![]);
        world.paths.registry.focus = vec![PathFocus::default()];
        focus_position(&world, 1);
    }

    #[test]
    fn a_fixed_focus_is_its_own_point() {
        let mut world = world(vec![]);
        world.paths.registry.focus = vec![
            PathFocus::default(),
            PathFocus {
                fixed: true,
                position: ShortVec3 {
                    x: -3,
                    y: 4,
                    z: 30000,
                },
                ..PathFocus::default()
            },
        ];
        assert_eq!(focus_position(&world, 2), point(-3.0, 4.0, 30000.0));
    }

    #[test]
    fn the_tangent_turns_unless_forward() {
        let path = SplinePath {
            points: vec![point(0.0, 0.0, 0.0), point(100.0, 0.0, 0.0)],
            ..SplinePath::default()
        };
        let (yaw, pitch) = tangent_angles(&path, 0.5, true);
        let (turned_yaw, turned_pitch) = tangent_angles(&path, 0.5, false);
        let expected = if yaw >= 180.0 {
            yaw - 180.0
        } else {
            yaw + 180.0
        };
        assert_eq!(turned_yaw, expected);
        assert_eq!(turned_pitch, 360.0 - pitch);
    }

    #[test]
    fn the_sources_change_only_when_the_flags_held_the_old_ones() {
        let (yaw, pitch) = (OrientFlags::TANGENT_YAW, OrientFlags::TANGENT_PITCH);
        let old = OrientFlags(yaw + pitch);
        let new = OrientFlags(OrientFlags::BLENDED_YAW + pitch);
        let flags = OrientFlags(old.0 | 1);
        // Unchanged sources: the flags stay.
        assert_eq!(sources_after_nodes(old, old, flags), flags);
        // Changed, and the flags held the old ones: the new ones replace them.
        assert_eq!(
            sources_after_nodes(old, new, flags),
            OrientFlags((OrientFlags::BLENDED_YAW + pitch) | 1)
        );
        // Changed, but the flags held other sources: they stay.
        let other = OrientFlags(OrientFlags::BLENDED_PITCH | 1);
        assert_eq!(sources_after_nodes(old, new, other), other);
        // Bits outside the mask are kept, and the old mask bits are dropped.
        let wide = OrientFlags(old.0 | 0x8000_0001 | 0x40);
        assert_eq!(
            sources_after_nodes(old, new, wide),
            OrientFlags(0x8000_0001 | 0x40 | new.0)
        );
        assert_eq!(
            sources_after_nodes(old, new, OrientFlags(old.0)).0 & 0x100,
            0
        );
    }

    #[test]
    fn a_wrap_with_equal_counts_still_walks_the_nodes() {
        assert!(!nodes_between(2, 2, false));
        assert!(nodes_between(2, 2, true));
        assert!(nodes_between(2, 3, false));
        assert!(nodes_between(3, 2, true));
    }

    /// A ring (it ends where it starts, so it loops at 0) with four nodes.
    fn ring_world(backward: bool) -> TestWorld {
        let mut world = world(
            (0..4)
                .map(|i| node(0.3 * i as f32 + 0.1, backward))
                .collect(),
        );
        world.paths.registry.paths[0].path.points = vec![
            point(0.0, 0.0, 0.0),
            point(100.0, 0.0, 0.0),
            point(0.0, 0.0, 0.0),
        ];
        world
    }

    #[test]
    fn a_forward_wrap_walks_to_the_end_then_from_the_loop_point() {
        let mut world = ring_world(false);
        trigger_passed_nodes(&mut world, A, PathId(0), 10.0, 2, 1, true);
        assert_eq!(
            world.log,
            ["run_node 0 0 2", "run_node 0 0 3", "run_node 0 0 0"]
        );
        // A walk to the end that answers 1 ends the step: no second walk.
        let mut world = ring_world(false);
        world.node_answers = vec![1];
        trigger_passed_nodes(&mut world, A, PathId(0), 10.0, 2, 1, true);
        assert_eq!(world.log, ["run_node 0 0 2"]);
    }

    #[test]
    fn a_backward_wrap_walks_to_the_start_then_from_the_last_node() {
        let mut world = ring_world(true);
        trigger_passed_nodes(&mut world, A, PathId(0), -10.0, 1, 2, true);
        assert_eq!(
            world.log,
            ["run_node 0 0 0", "run_node 0 0 3", "run_node 0 0 2"]
        );
        let mut world = ring_world(true);
        world.node_answers = vec![2];
        trigger_passed_nodes(&mut world, A, PathId(0), -10.0, 1, 2, true);
        assert_eq!(world.log, ["run_node 0 0 0"]);
    }

    #[test]
    fn a_step_that_crosses_nodes_without_a_wrap_walks_them_once() {
        let mut world = ring_world(false);
        trigger_passed_nodes(&mut world, A, PathId(0), 10.0, 1, 3, false);
        assert_eq!(world.log, ["run_node 0 0 1", "run_node 0 0 2"]);
        assert!(!world.paths.registry.step_again);
        let mut world = ring_world(false);
        world.node_answers = vec![0, 2];
        trigger_passed_nodes(&mut world, A, PathId(0), 10.0, 1, 3, false);
        assert!(world.paths.registry.step_again);
        let mut world = ring_world(true);
        trigger_passed_nodes(&mut world, A, PathId(0), -10.0, 3, 1, false);
        assert_eq!(world.log, ["run_node 0 0 2", "run_node 0 0 1"]);
        let mut world = ring_world(false);
        trigger_passed_nodes(&mut world, A, PathId(0), 0.0, 1, 3, true);
        assert!(world.log.is_empty());
    }

    #[test]
    fn the_nudge_stays_off_without_a_stop_answer() {
        let mut world = world(vec![node(0.1, false)]);
        follower_mut_of(&mut world).t = 0.25;
        world.node_answers = vec![2];
        let (first, end) = (NodeIndex::At(0), NodeIndex::End);
        walk_nodes(&mut world, A, PathId(0), first, end, 0, 1, true);
        assert_eq!(follower_of(&world).t, 0.25);
    }

    #[test]
    fn a_yaw_of_exactly_180_turns_to_zero() {
        // A path along one of the axes has a yaw of 180 for one direction.
        let mut found = false;
        for end in [
            point(0.0, 0.0, 100.0),
            point(0.0, 0.0, -100.0),
            point(100.0, 0.0, 0.0),
            point(-100.0, 0.0, 0.0),
        ] {
            let path = SplinePath {
                points: vec![Vec3::ZERO, end],
                ..SplinePath::default()
            };
            let (yaw, _) = tangent_angles(&path, 0.5, true);
            if yaw == 180.0 {
                found = true;
                assert_eq!(tangent_angles(&path, 0.5, false).0, 0.0);
            }
        }
        assert!(found);
    }

    #[test]
    fn the_blend_runs_over_the_window() {
        let mut world = world(vec![]);
        let follower = follower_mut_of(&mut world);
        follower.t = 0.5;
        follower.window_start = 0.0;
        follower.window_end = 1.0;
        follower.start_speed = 10.0;
        follower.end_speed = 30.0;
        follower.blend = FollowerBlend(3 << 29 | 90 << 20);
        follower.angles = FollowerAngles(180 << 23 | 90 << 14);
        let snapshot = *follower;
        blend_window(&mut world, A, OrientFlags(0x1800), &snapshot);
        assert_eq!(follower_of(&world).speed, 20.0);
        let actor = world.framework.actors.get(A);
        assert_eq!(actor.target_yaw, 135.0);
        assert_eq!(actor.target_pitch, 45.0);
        // Without the flags only the speed is blended.
        world.framework.actors.get_mut(A).target_yaw = 1.0;
        let before = *follower_of(&world);
        blend_window(&mut world, A, OrientFlags(0), &before);
        assert_eq!(world.framework.actors.get(A).target_yaw, 1.0);
        // The time has left the window: a bound that is not zero is cleared.
        let mut left = *follower_of(&world);
        left.t = 1.0;
        blend_window(&mut world, A, OrientFlags(0x1800), &left);
        let follower = follower_of(&world);
        assert_eq!((follower.window_start, follower.window_end), (0.0, 0.0));
        assert!(!follower.blend.on_clock());
        assert_eq!(follower.blend.blend_mode(), 3);
    }

    #[test]
    fn the_window_may_run_on_the_path_clock() {
        let mut world = world(vec![]);
        world.paths.registry.clock = 30.0;
        let follower = follower_mut_of(&mut world);
        follower.t = 0.0;
        follower.window_start = 20.0;
        follower.window_end = 40.0;
        follower.end_speed = 8.0;
        follower.blend = FollowerBlend(1 << 31 | 2 << 29);
        let snapshot = *follower;
        blend_window(&mut world, A, OrientFlags(0), &snapshot);
        assert_eq!(follower_of(&world).speed, 4.0);
        // The same follower off the clock reads its parameter, 0, which lies
        // before the window: the window is cleared.
        let mut off_clock = *follower_of(&world);
        off_clock.blend = FollowerBlend(2 << 29);
        blend_window(&mut world, A, OrientFlags(0), &off_clock);
        assert_eq!(follower_of(&world).window_start, 0.0);
    }
}
