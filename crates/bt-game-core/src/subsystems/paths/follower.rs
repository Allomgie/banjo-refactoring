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
//! `func_800D7900` (empty, called once by `func_800D7948`) is dropped.
//!
//! The part `rest_paths_b` ports the pool of followers and the functions of
//! the actor's path (`core2/1EDED00.c`, F30 to F51):
//!
//! | Original | Rust |
//! |---|---|
//! | `func_80105410`, `func_80105438` | [`init_path_followers`], [`free_path_followers`] |
//! | `func_8010545C` | dropped (the pool's defragmentation, D-20) |
//! | `func_80105494` | [`follower`], [`follower_mut`] |
//! | `func_801054D4` | [`step_path`] |
//! | `func_8010556C`, `func_80105634` | [`acquire_path_follower`], [`release_path_follower`] |
//! | `func_8010568C` | [`has_path`] |
//! | `func_801056EC` | [`set_path_parameter`] |
//! | `func_8010573C` | [`place_and_orient`] |
//! | `func_80105834` | [`follow_path`] |
//! | `func_80105854` | [`follow_path_to_end`] |
//! | `func_8010588C` | [`follow_path_uncollidable`] |
//! | `func_801058C4` | [`start_path`] |
//! | `func_80105998` | [`parameter_passed`] |
//! | `func_80105A5C` | [`at_path_end`] |
//! | `func_80105A9C`, `func_80105AC4`, `func_80105AE8` | [`set_path_speed`], [`path_speed`], [`follower_parameter`] |
//! | `func_80105B0C` | [`path_yaw`] |
//! | `func_80105BAC`, `func_80105BE0` | [`set_snap_to_floor`], [`set_delete_at_end`] |
//!
//! `func_800D8808` (F29) is [`release_path_focus`](super::registry::release_path_focus).
//!
//! # The follower of an actor
//!
//! The original reaches the follower through `func_80105494` ([`follower`]),
//! which gives the pool's element of the actor's follower id, or NULL for
//! the id 0; most functions then read or write through the pointer without
//! a test. The functions of this file reach it through [`follower`] and stop
//! with `paths: <function> on an actor without a follower` (G11: the
//! original reads or writes through NULL), or with `paths: no follower pool`
//! when the pool does not exist. A function that the original lets pass
//! without touching the follower (an unknown mode, a node walk of a path
//! without nodes, [`set_snap_to_floor`], [`set_delete_at_end`], [`has_path`])
//! does not stop.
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
//!   stop ([`Paths::node_nudge`](super::Paths::node_nudge), `D_8011B920`) is
//!   off in the data.
//! - **The calls into 4d** are [`PathLeafWorld`] methods (the node events,
//!   the script, the intro's clock, the sequence flag, the camera pod's
//!   clock); the game flags are [`ProgressWorld`](crate::subsystems::progress::ProgressWorld)'s, the player's position
//!   [`PlayerWorld`](crate::actors::framework::world::PlayerWorld)'s, the actors' positions and angles the framework's.
//! - **Order of the stores** of a step: the previous parameter, the
//!   parameter, the actor's position, then the first-step copy of the angles
//!   to the rotation and the orientation (the yaw before the pitch).
//! - **The pool** (`D_80136EC0`, D-20): the original makes it with
//!   `freelist_new(0x48, 8)` and frees it with `freelist_free`, which leaves
//!   the global pointing at the freed block. The port has `followers` as
//!   `Some(pool)` and `None` after the free; a call that reaches the pool
//!   after its free stops (`paths: no follower pool`) where the original
//!   reads the stale block \[A\]. A second free does nothing.
//! - **The move step** of a follower that snaps to the floor
//!   (`func_8010B990(actor, 0x6000)`) moves the actor with the `Motion` of
//!   its local block: [`step_path`] reads the 0x20 bytes of the actor's
//!   `local` as a [`Motion`] (big-endian floats, Q-4b2-25, answered (b): a
//!   kind that snaps to the floor keeps `Motion` as its local block), calls
//!   [`PhysicsWorld::move_actor`](crate::actors::framework::world::PhysicsWorld::move_actor) and stores the block back.
//! - **The marker's path bit** (F42): the plan names marker +0x28 bit 10
//!   `path_steered` (N10, "read by no function found"). It is bit 10 of the
//!   marker's packed word, which stage F names
//!   [`MarkerPacked::touches_triggers`](crate::actors::framework::markers::MarkerPacked::touches_triggers)
//!   and `move_to` reads: a steered marker sets off the triggers it touches.
//!   [`follow_path_uncollidable`] sets that bit (the marker has no setter
//!   for it) and no `path_steered` is declared.
//! - **Bitfield stores** (`func_8010556C`, `func_80105BE0`): a one-bit field
//!   takes the low bit of the stored `int` (`motion.intro_sync` the low bit
//!   of the animation settings' flag byte; `delete_at_end` of `on`).

use crate::actors::framework::array::ActorIndex;
use crate::actors::framework::components::PathFollowerId;
use crate::actors::framework::markers::set_collidable;
use crate::actors::framework::world::{ActorWorld, EngineWorld};
use crate::subsystems::paths::registry::{
    PathLeafWorld, PathsEnv, SplinePath, cache_loop_parameter, nodes_passed, place_on_path,
    set_path_start, untested_nodes, untested_path, untested_path_mut, wrapped_step,
};
use crate::subsystems::paths::{PathId, PathState};
use crate::subsystems::physics::steps::{Motion, MoveSteps};
use bt_core::collections::FreeListPool;
use bt_core::math::angle::signed_angle_difference;
use bt_core::math::spatial::look_rotation;
use bt_core::math::spline_path::{position, tangent_and_angles};
use bt_core::math::trig::normalize_degrees;
use bt_core::math::vec3::Vec3;

/// The bits `width` wide of a word with their lowest bit at `low`.
pub(crate) const fn bit_field(word: u32, low: u32, width: u32) -> u32 {
    (word >> low) & ((1 << width) - 1)
}

/// A word with the bits `width` wide at `low` replaced by the low bits of
/// `value`.
pub(crate) const fn with_field(word: u32, low: u32, width: u32, value: u32) -> u32 {
    let mask = ((1 << width) - 1) << low;
    (word & !mask) | ((value << low) & mask)
}

/// A word with one bit set or cleared.
pub(crate) const fn with_flag(word: u32, bit: u32, on: bool) -> u32 {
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

    pub fn set_snap_to_floor(&mut self, on: bool) {
        self.0 = with_flag(self.0, 31, on);
    }

    pub fn set_intro_sync(&mut self, on: bool) {
        self.0 = with_flag(self.0, 30, on);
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

    pub fn set_delete_at_end(&mut self, on: bool) {
        self.0 = with_flag(self.0, 5, on);
    }
}

impl FollowerHolds {
    /// Bits 31 to 29: the speed class.
    pub fn speed_class(self) -> u32 {
        bit_field(self.0, 29, 3)
    }

    pub fn set_speed_class(&mut self, class: u32) {
        self.0 = with_field(self.0, 29, 3, class);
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

/// F33. The path follower of an actor: the pool's element of the follower id
/// in the actor's word at +0x7C, or `None` for the id 0 (the original's
/// NULL).
///
/// # Panics
///
/// For an actor that has a follower id while the pool does not exist
/// (`paths: no follower pool`).
#[doc(alias = "func_80105494")]
pub fn follower<W: ActorWorld + PathState>(world: &W, actor: ActorIndex) -> Option<&PathFollower> {
    let id = world.actors().get(actor).activity.path_follower()?;
    let pool = world
        .paths()
        .followers
        .as_ref()
        .expect("paths: no follower pool");
    Some(pool.at(i32::from(id.0.get())))
}

/// F33. [`follower`], to change.
///
/// # Panics
///
/// As [`follower`].
#[doc(alias = "func_80105494")]
pub fn follower_mut<W: ActorWorld + PathState>(
    world: &mut W,
    actor: ActorIndex,
) -> Option<&mut PathFollower> {
    let id = world.actors().get(actor).activity.path_follower()?;
    let pool = world
        .paths_mut()
        .followers
        .as_mut()
        .expect("paths: no follower pool");
    Some(pool.at_mut(i32::from(id.0.get())))
}

/// The follower of an actor, or the stop of the original on its NULL (G11).
fn record<'w, W: ActorWorld + PathState>(
    world: &'w W,
    actor: ActorIndex,
    who: &'static str,
) -> &'w PathFollower {
    follower(world, actor).unwrap_or_else(|| panic!("paths: {who} on an actor without a follower"))
}

/// The follower of an actor to change (G11).
fn record_mut<'w, W: ActorWorld + PathState>(
    world: &'w mut W,
    actor: ActorIndex,
    who: &'static str,
) -> &'w mut PathFollower {
    follower_mut(world, actor)
        .unwrap_or_else(|| panic!("paths: {who} on an actor without a follower"))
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
/// cleared. With the nudge set ([`Paths::node_nudge`](super::Paths::node_nudge)) a walk that ended on a stop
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
        world.paths().node_nudge,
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

/// F30. Makes the pool of followers, eight to start with (it grows when they
/// are taken). A pool that exists is replaced (the original loses it).
#[doc(alias = "func_80105410")]
pub fn init_path_followers<W: PathState>(world: &mut W) {
    world.paths_mut().followers = Some(FreeListPool::new(8));
}

/// F31. Frees the pool of followers. The original leaves the global pointing
/// at the freed block; the port has no pool afterwards (see the module
/// documentation). Nothing happens without a pool.
#[doc(alias = "func_80105438")]
pub fn free_path_followers<W: PathState>(world: &mut W) {
    if let Some(pool) = world.paths_mut().followers.take() {
        pool.free();
    }
}

/// The 0x20 bytes of an actor's local block as the `Motion` the move steps
/// take (eight big-endian floats, `Motion`'s fields in order).
fn motion_of(local: &[u8]) -> Motion {
    let float = |index: usize| {
        f32::from_be_bytes(
            local[4 * index..4 * index + 4]
                .try_into()
                .expect("four bytes"),
        )
    };
    Motion {
        anchor: Vec3 {
            x: float(0),
            y: float(1),
            z: float(2),
        },
        speed: float(3),
        velocity: Vec3 {
            x: float(4),
            y: float(5),
            z: float(6),
        },
        vertical: float(7),
    }
}

/// Stores a `Motion` back into the local block it came from.
fn store_motion(local: &mut [u8], motion: &Motion) {
    let floats = [
        motion.anchor.x,
        motion.anchor.y,
        motion.anchor.z,
        motion.speed,
        motion.velocity.x,
        motion.velocity.y,
        motion.velocity.z,
        motion.vertical,
    ];
    for (index, value) in floats.into_iter().enumerate() {
        local[4 * index..4 * index + 4].copy_from_slice(&value.to_be_bytes());
    }
}

/// Runs `step` on the `Motion` of the actor's local block, which it then
/// stores back (Q-4b2-25 (a)).
fn with_motion<W: ActorWorld>(
    world: &mut W,
    actor: ActorIndex,
    step: impl FnOnce(&mut W, &mut Motion),
) {
    let mut motion = motion_of(world.actors().get(actor).local_raw());
    step(world, &mut motion);
    store_motion(world.actors_mut().get_mut(actor).local_raw_mut(), &motion);
}

/// The move word of a follower that snaps to the floor.
const SNAP_STEPS: MoveSteps = MoveSteps(0x6000);

/// F34. One step of the actor's follower ([`step_follower`] with the flags
/// of [`orientation_flags`]); then, for a follower that snaps to the floor,
/// one move step of the actor ([`PhysicsWorld::move_actor`](crate::actors::framework::world::PhysicsWorld::move_actor) with the word
/// `0x6000`, on the `Motion` of the actor's local block), and, for a
/// follower that deletes its actor at the path's end, the actor marked for
/// deletion once the parameter is 1. Whether the step had a path.
///
/// # Panics
///
/// For an actor without a follower (G11) and as [`step_follower`].
#[doc(alias = "func_801054D4")]
pub fn step_path<W: PathsEnv>(world: &mut W, actor: ActorIndex) -> bool {
    let flags = orientation_flags(world, actor);
    let result = step_follower(world, actor, flags);
    let follower = record(world, actor, "step_path");
    let (snaps, deletes) = (
        follower.motion.snap_to_floor(),
        follower.options.delete_at_end(),
    );
    if snaps {
        with_motion(world, actor, |world, motion| {
            world.move_actor(actor, motion, SNAP_STEPS);
        });
    }
    if deletes && at_path_end(world, actor) {
        world.framework_mut().mark_for_deletion(actor);
    }
    result
}

/// F35. Gives the actor a new follower: the pool's next slot, zeroed, with no
/// path (-1), speed 100, speed class 7 (all set), and the intro flag of the
/// animation settings (`func_800E6A00`, its low bit). The actor's follower
/// id becomes the slot (its low twelve bits).
///
/// # Panics
///
/// Without a pool (`paths: no follower pool`).
#[doc(alias = "func_8010556C")]
pub fn acquire_path_follower<W: ActorWorld + PathState + EngineWorld>(
    world: &mut W,
    actor: ActorIndex,
) -> &mut PathFollower {
    let intro_flag = world.animation_settings().default_mode_flag() & 1 != 0;
    acquire_with(world, actor, intro_flag)
}

/// F35 with the intro flag given.
fn acquire_with<W: ActorWorld + PathState>(
    world: &mut W,
    actor: ActorIndex,
    intro_flag: bool,
) -> &mut PathFollower {
    let pool = world
        .paths_mut()
        .followers
        .as_mut()
        .expect("paths: no follower pool");
    let (index, record) = pool.take_slot();
    *record = PathFollower::default();
    record.head.set_path(PathId(-1));
    record.holds.set_speed_class(7);
    record.speed = 100.0;
    record.motion.set_intro_sync(intro_flag);
    world
        .actors_mut()
        .get_mut(actor)
        .activity
        .set_path_follower(PathFollowerId::from_raw((index & 0xFFF) as u16));
    follower_mut(world, actor).expect("the follower just given")
}

/// F36. Gives the actor's follower back: the slot is erased, the actor's
/// follower id cleared (the other bits of the word stay) and its behaviour
/// bit 4 ([`alternative_update`](crate::actors::framework::flags::BehaviourFlags::alternative_update))
/// cleared. An actor without a follower is left alone.
///
/// # Panics
///
/// For a follower id while the pool does not exist (`paths: no follower pool`).
#[doc(alias = "func_80105634")]
pub fn release_path_follower<W: ActorWorld + PathState>(world: &mut W, actor: ActorIndex) {
    let Some(id) = world.actors().get(actor).activity.path_follower() else {
        return;
    };
    world
        .paths_mut()
        .followers
        .as_mut()
        .expect("paths: no follower pool")
        .erase(i32::from(id.0.get()));
    let actor = world.actors_mut().get_mut(actor);
    actor.activity.set_path_follower(None);
    actor.behaviour.set_alternative_update(false);
}

/// F37. Whether the actor has a follower with a path (the path -1 is none);
/// otherwise false, and the actor is marked for deletion if `delete_if_not`.
///
/// # Panics
///
/// As [`follower`].
#[doc(alias = "func_8010568C")]
pub fn has_path<W: ActorWorld + PathState>(
    world: &mut W,
    actor: ActorIndex,
    delete_if_not: bool,
) -> bool {
    if follower(world, actor).is_some_and(|follower| follower.head.path() != PathId(-1)) {
        return true;
    }
    if delete_if_not {
        world.framework_mut().mark_for_deletion(actor);
    }
    false
}

/// F38. Puts the actor's follower at the parameter `t` and the actor on the
/// path there: the previous parameter becomes the old one, then `t`, then
/// the position.
///
/// # Panics
///
/// For an actor without a follower (G11), a path id the registry does not
/// have (-1 included, G12) and as [`place_on_path`].
#[doc(alias = "func_801056EC")]
pub fn set_path_parameter<W: ActorWorld + PathState>(world: &mut W, actor: ActorIndex, t: f32) {
    let follower = record_mut(world, actor, "set_path_parameter");
    follower.previous_t = follower.t;
    follower.t = t;
    let path = follower.head.path();
    place_actor(world, actor, path, t);
}

/// The actor's position set to the point of a path at `t`.
fn place_actor<W: ActorWorld + PathState>(world: &mut W, actor: ActorIndex, path: PathId, t: f32) {
    let mut position = world.actors().get(actor).position;
    place_on_path(&world.paths().registry, path, t, &mut position);
    world.actors_mut().get_mut(actor).position = position;
}

/// F39. [`set_path_parameter`] and the actor's angles from the path's
/// tangent there, for the bits [`orientation_flags`] gives (a source that is
/// the blend leaves its angle alone): the tangent's yaw turned by 180
/// degrees and its pitch mirrored; the rotation then becomes the target
/// angles (the yaw first).
///
/// # Panics
///
/// As [`set_path_parameter`] (the follower is read before the stores), and as
/// the tangent's angles.
#[doc(alias = "func_8010573C")]
pub fn place_and_orient<W: ActorWorld + PathState>(world: &mut W, actor: ActorIndex, t: f32) {
    let flags = orientation_flags(world, actor);
    let follower = record_mut(world, actor, "place_and_orient");
    follower.previous_t = follower.t;
    follower.t = t;
    let path = follower.head.path();
    place_actor(world, actor, path, t);
    let (yaw, pitch) = tangent_angles(untested_path(&world.paths().registry, path), t, false);
    let actor = world.actors_mut().get_mut(actor);
    if flags.0 & OrientFlags::TANGENT_YAW != 0 {
        actor.target_yaw = yaw;
    }
    if flags.0 & OrientFlags::TANGENT_PITCH != 0 {
        actor.target_pitch = pitch;
    }
    actor.rotation.y = actor.target_yaw;
    actor.rotation.x = actor.target_pitch;
}

/// F40. The actor's follower steps ([`step_path`]); the shadow kind's
/// alternative update. The original is declared without an argument and
/// passes its caller's.
///
/// # Panics
///
/// As [`step_path`].
#[doc(alias = "func_80105834")]
pub fn follow_path<W: PathsEnv>(world: &mut W, actor: ActorIndex) {
    step_path(world, actor);
}

/// F41. [`step_path`], then the actor is marked for deletion if its follower
/// is at the path's end (whatever the follower's own delete bit says).
///
/// # Panics
///
/// As [`step_path`].
#[doc(alias = "func_80105854")]
pub fn follow_path_to_end<W: PathsEnv>(world: &mut W, actor: ActorIndex) {
    step_path(world, actor);
    if at_path_end(world, actor) {
        world.framework_mut().mark_for_deletion(actor);
    }
}

/// F42. Makes the actor's marker not collidable and sets its bit 10 (the
/// triggers bit: see the module documentation), then [`step_path`].
///
/// # Panics
///
/// For an actor without a marker, and as [`step_path`].
#[doc(alias = "func_8010588C")]
pub fn follow_path_uncollidable<W: PathsEnv>(world: &mut W, actor: ActorIndex) {
    set_collidable(world, actor, false);
    let marker = world
        .actors()
        .get(actor)
        .marker
        .expect("paths: follow_path_uncollidable on an actor without a marker");
    world.markers_mut().get_mut(marker).packed.0 |= 1 << 10;
    step_path(world, actor);
}

/// F43. Starts the actor on a path: the follower (made if the actor has
/// none) takes the path unless it is -1; when `to_start`, the path's first
/// point is set to the actor's position ([`set_path_start`]: the original
/// moves the path start to the actor, not the actor to the start); the
/// parameter and the previous one become 0, the speed `speed`, the actor's
/// path bit (behaviour bit 4) is set, the follower is started and its speed
/// class is 0.
///
/// # Panics
///
/// For an actor without a follower while the pool does not exist, and for
/// `to_start` on no path or a path the registry does not have (G12).
#[doc(alias = "func_801058C4")]
pub fn start_path<W: ActorWorld + PathState + EngineWorld>(
    world: &mut W,
    actor: ActorIndex,
    path: PathId,
    speed: f32,
    to_start: bool,
) {
    if follower(world, actor).is_none() {
        acquire_path_follower(world, actor);
    }
    begin_path(world, actor, path, speed, to_start);
}

/// F43 for an actor that has a follower.
fn begin_path<W: ActorWorld + PathState>(
    world: &mut W,
    actor: ActorIndex,
    path: PathId,
    speed: f32,
    to_start: bool,
) {
    let follower = record_mut(world, actor, "start_path");
    if path != PathId(-1) {
        follower.head.set_path(path);
    }
    let path = follower.head.path();
    if to_start {
        let position = world.actors().get(actor).position;
        set_path_start(&mut world.paths_mut().registry, path, &position);
    }
    let follower = record_mut(world, actor, "start_path");
    follower.t = 0.0;
    follower.previous_t = 0.0;
    follower.speed = speed;
    world
        .actors_mut()
        .get_mut(actor)
        .behaviour
        .set_alternative_update(true);
    let follower = record_mut(world, actor, "start_path");
    follower.head.set_started(true);
    follower.holds.set_speed_class(0);
}

/// F44. Whether `t` lies in the span the follower's last step covered, from
/// the previous parameter up to (not including) the current one; a span that
/// wrapped (previous above current) is the two ends. Equal parameters cover
/// nothing.
///
/// # Panics
///
/// For an actor without a follower (G11).
#[doc(alias = "func_80105998")]
pub fn parameter_passed<W: ActorWorld + PathState>(world: &W, actor: ActorIndex, t: f32) -> bool {
    let follower = record(world, actor, "parameter_passed");
    let (current, previous) = (follower.t, follower.previous_t);
    if previous == current {
        false
    } else if previous < current {
        previous <= t && t < current
    } else {
        previous <= t || t < current
    }
}

/// F45. Whether the actor's follower is at the path's end: its parameter is
/// exactly 1.0.
///
/// # Panics
///
/// For an actor without a follower (G11).
#[doc(alias = "func_80105A5C")]
pub fn at_path_end<W: ActorWorld + PathState>(world: &W, actor: ActorIndex) -> bool {
    record(world, actor, "at_path_end").t == 1.0
}

/// F46. Sets the speed of the actor's follower.
///
/// # Panics
///
/// For an actor without a follower (G11).
#[doc(alias = "func_80105A9C")]
pub fn set_path_speed<W: ActorWorld + PathState>(world: &mut W, actor: ActorIndex, speed: f32) {
    record_mut(world, actor, "set_path_speed").speed = speed;
}

/// F47. The speed of the actor's follower.
///
/// # Panics
///
/// For an actor without a follower (G11).
#[doc(alias = "func_80105AC4")]
pub fn path_speed<W: ActorWorld + PathState>(world: &W, actor: ActorIndex) -> f32 {
    record(world, actor, "path_speed").speed
}

/// F48. The parameter of the actor's follower.
///
/// # Panics
///
/// For an actor without a follower (G11).
#[doc(alias = "func_80105AE8")]
pub fn follower_parameter<W: ActorWorld + PathState>(world: &W, actor: ActorIndex) -> f32 {
    record(world, actor, "follower_parameter").t
}

/// F49. The yaw of the path's tangent at the follower's parameter, turned by
/// 180 degrees when [`orientation_flags`] takes the yaw from the tangent. (The
/// original's second argument is unused and dropped.)
///
/// # Panics
///
/// For an actor without a follower (G11), a path id the registry does not
/// have (-1 included, G12) and as the tangent's angles.
#[doc(alias = "func_80105B0C")]
pub fn path_yaw<W: ActorWorld + PathState>(world: &W, actor: ActorIndex) -> f32 {
    let t = record(world, actor, "path_yaw").t;
    let flags = orientation_flags(world, actor);
    let path = record(world, actor, "path_yaw").head.path();
    let path = untested_path(&world.paths().registry, path);
    tangent_angles(path, t, flags.0 & OrientFlags::TANGENT_YAW == 0).0
}

/// F50. Makes the actor's follower snap to the floor (see [`step_path`]).
/// Nothing happens for an actor without a follower.
#[doc(alias = "func_80105BAC")]
pub fn set_snap_to_floor<W: ActorWorld + PathState>(world: &mut W, actor: ActorIndex) {
    if let Some(follower) = follower_mut(world, actor) {
        follower.motion.set_snap_to_floor(true);
    }
}

/// F51. Sets whether the actor is deleted when its follower reaches the
/// path's end ([`step_path`]). Nothing happens for an actor without a
/// follower. (The original's argument is an `int` stored into a one-bit
/// field, so its low bit counts; no caller exists, and the port takes the
/// flag.)
#[doc(alias = "func_80105BE0")]
pub fn set_delete_at_end<W: ActorWorld + PathState>(world: &mut W, actor: ActorIndex, on: bool) {
    if let Some(follower) = follower_mut(world, actor) {
        follower.options.set_delete_at_end(on);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::actors::framework::array::{Actor, Actors};
    use crate::actors::framework::components::PathFollowerId;
    use crate::actors::framework::flags::{ActivityFlags, BehaviourFlags};
    use crate::actors::framework::kind::{ActorId, ActorInfo, KindRef};
    use crate::actors::framework::local::KindBlock;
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
        assert!(!Paths::default().node_nudge);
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

    #[test]
    fn the_pool_is_made_with_eight_and_freed() {
        let mut world = world(vec![]);
        init_path_followers(&mut world);
        let pool = world.paths.followers.as_ref().expect("the pool");
        assert_eq!(pool.capacity(), 9);
        assert_eq!(pool.slots[0].next_free, 1);
        free_path_followers(&mut world);
        assert!(world.paths.followers.is_none());
        // A second free does nothing.
        free_path_followers(&mut world);
        assert!(world.paths.followers.is_none());
    }

    #[test]
    fn the_follower_of_an_actor_is_the_pools_element_of_its_id() {
        let mut world = world(vec![]);
        follower_mut_of(&mut world).speed = 7.0;
        assert_eq!(follower(&world, A).map(|f| f.speed), Some(7.0));
        follower_mut(&mut world, A).unwrap().speed = 9.0;
        assert_eq!(follower_of(&world).speed, 9.0);
        without_follower(&mut world);
        assert!(follower(&world, A).is_none());
        assert!(follower_mut(&mut world, A).is_none());
    }

    #[test]
    #[should_panic(expected = "paths: no follower pool")]
    fn a_follower_id_without_a_pool_stops() {
        let mut world = world(vec![]);
        world.paths.followers = None;
        follower(&world, A);
    }

    #[test]
    fn a_new_follower_is_zeroed_with_no_path_speed_100_and_class_7() {
        let mut world = world(vec![]);
        without_follower(&mut world);
        // The slot is taken from the chain: slot 2, the first one free after
        // slot 1 (which `world` took).
        let record = acquire_with(&mut world, A, true);
        assert_eq!(record.head.path(), PathId(-1));
        assert_eq!((record.speed, record.holds.speed_class()), (100.0, 7));
        assert!(record.motion.intro_sync() && !record.motion.snap_to_floor());
        assert_eq!(
            (record.t, record.previous_t, record.options.0),
            (0.0, 0.0, 0)
        );
        assert_eq!(
            world.framework.actors.get(A).activity.path_follower(),
            PathFollowerId::from_raw(2)
        );
        // A slot given back keeps its old bytes until it is taken again: the
        // new follower is zeroed anyway.
        follower_mut_of(&mut world).speed = 3.0;
        release_path_follower(&mut world, A);
        assert!(
            world
                .framework
                .actors
                .get(A)
                .activity
                .path_follower()
                .is_none()
        );
        let record = acquire_with(&mut world, A, false);
        assert_eq!((record.speed, record.t), (100.0, 0.0));
        assert!(!record.motion.intro_sync());
        assert_eq!(
            world.framework.actors.get(A).activity.path_follower(),
            PathFollowerId::from_raw(2)
        );
    }

    #[test]
    fn a_released_follower_clears_its_id_and_the_actors_path_bit_only() {
        let mut world = world(vec![]);
        let actor = world.framework.actors.get_mut(A);
        actor.behaviour = BehaviourFlags(u32::MAX);
        actor.activity = ActivityFlags(actor.activity.0 | 0xFFFF_F000);
        release_path_follower(&mut world, A);
        let actor = world.framework.actors.get(A);
        assert_eq!(actor.behaviour.0, !0x10u32);
        assert_eq!(actor.activity.0, 0xFFFF_F000);
        // The slot is the next one handed out.
        assert_eq!(
            world.paths.followers.as_ref().unwrap().slots[0].next_free,
            1
        );
        // An actor without one is left alone.
        release_path_follower(&mut world, A);
        assert_eq!(world.framework.actors.get(A).behaviour.0, !0x10u32);
    }

    fn world_without_follower() -> TestWorld {
        let mut w = world(vec![]);
        without_follower(&mut w);
        w
    }

    #[test]
    fn an_actor_has_a_path_when_its_follower_has_one() {
        let mut world = world(vec![]);
        assert!(has_path(&mut world, A, true));
        assert_eq!(world.framework.pending_deletes, 0);
        // Only -1 is no path.
        follower_mut_of(&mut world).head.set_path(PathId(-2));
        assert!(has_path(&mut world, A, true));
        follower_mut_of(&mut world).head.set_path(PathId(-1));
        assert!(!has_path(&mut world, A, false));
        assert_eq!(world.framework.pending_deletes, 0);
        assert!(!has_path(&mut world, A, true));
        assert_eq!(world.framework.pending_deletes, 1);
        assert!(world.framework.actors.get(A).lifecycle.pending_delete());
        // No follower: the same.
        let mut world = world_without_follower();
        assert!(!has_path(&mut world, A, false));
        assert_eq!(world.framework.pending_deletes, 0);
        assert!(!has_path(&mut world, A, true));
        assert_eq!(world.framework.pending_deletes, 1);
    }

    #[test]
    fn the_parameter_is_set_and_the_actor_placed() {
        let mut world = world(vec![]);
        follower_mut_of(&mut world).t = 0.25;
        set_path_parameter(&mut world, A, 0.5);
        let follower = follower_of(&world);
        assert_eq!((follower.previous_t, follower.t), (0.25, 0.5));
        assert_eq!(
            world.framework.actors.get(A).position,
            point(50.0, 0.0, 0.0)
        );
    }

    #[test]
    #[should_panic(expected = "paths: set_path_parameter on an actor without a follower")]
    fn g11_setting_the_parameter_of_no_follower_stops() {
        set_path_parameter(&mut world_without_follower(), A, 0.5);
    }

    #[test]
    #[should_panic(expected = "paths: no path -1")]
    fn g12_setting_the_parameter_of_a_follower_without_a_path_stops() {
        let mut world = world(vec![]);
        follower_mut_of(&mut world).head.set_path(PathId(-1));
        set_path_parameter(&mut world, A, 0.5);
    }

    #[test]
    fn placing_and_orienting_turns_the_tangent_for_the_flags_of_the_options() {
        let mut world = world(vec![]);
        let actor = world.framework.actors.get_mut(A);
        actor.target_yaw = 11.0;
        actor.target_pitch = 22.0;
        // Both angles from the tangent (the options blend neither): the line
        // along +x points at yaw 270, pitch 0; turned: yaw 90, pitch 360.
        place_and_orient(&mut world, A, 0.5);
        let actor = world.framework.actors.get(A);
        assert_eq!(actor.position, point(50.0, 0.0, 0.0));
        assert_eq!((actor.target_yaw, actor.target_pitch), (90.0, 360.0));
        assert_eq!((actor.rotation.y, actor.rotation.x), (90.0, 360.0));
        // The yaw blended: its target stays, and the rotation follows it.
        follower_mut_of(&mut world)
            .options
            .set_interpolates_yaw(true);
        world.framework.actors.get_mut(A).target_yaw = 11.0;
        place_and_orient(&mut world, A, 0.75);
        let actor = world.framework.actors.get(A);
        assert_eq!((actor.target_yaw, actor.rotation.y), (11.0, 11.0));
        assert_eq!(actor.target_pitch, 360.0);
        // The pitch blended too.
        follower_mut_of(&mut world)
            .options
            .set_interpolates_pitch(true);
        world.framework.actors.get_mut(A).target_pitch = 5.0;
        place_and_orient(&mut world, A, 0.75);
        let follower = follower_of(&world);
        assert_eq!((follower.previous_t, follower.t), (0.75, 0.75));
        assert_eq!(world.framework.actors.get(A).rotation.x, 5.0);
    }

    #[test]
    #[should_panic(expected = "paths: orientation_flags on an actor without a follower")]
    fn g11_placing_and_orienting_no_follower_stops() {
        place_and_orient(&mut world_without_follower(), A, 0.5);
    }

    #[test]
    fn the_parameter_has_passed_in_the_span_of_the_last_step() {
        let mut world = world(vec![]);
        let set = |world: &mut TestWorld, previous: f32, current: f32| {
            let follower = follower_mut_of(world);
            follower.previous_t = previous;
            follower.t = current;
        };
        set(&mut world, 0.2, 0.6);
        assert!(parameter_passed(&world, A, 0.2));
        assert!(parameter_passed(&world, A, 0.4));
        assert!(!parameter_passed(&world, A, 0.6));
        assert!(!parameter_passed(&world, A, 0.1));
        // Wrapped: the two ends.
        set(&mut world, 0.8, 0.1);
        assert!(parameter_passed(&world, A, 0.8));
        assert!(parameter_passed(&world, A, 0.95));
        assert!(parameter_passed(&world, A, 0.05));
        assert!(!parameter_passed(&world, A, 0.1));
        assert!(!parameter_passed(&world, A, 0.5));
        // Equal: nothing.
        set(&mut world, 0.3, 0.3);
        assert!(!parameter_passed(&world, A, 0.3));
    }

    #[test]
    fn the_path_end_is_exactly_one() {
        let mut world = world(vec![]);
        follower_mut_of(&mut world).t = 0.99999994;
        assert!(!at_path_end(&world, A));
        follower_mut_of(&mut world).t = 1.0;
        assert!(at_path_end(&world, A));
        follower_mut_of(&mut world).t = 1.0000001;
        assert!(!at_path_end(&world, A));
    }

    #[test]
    fn the_speed_and_the_parameter_are_read_and_the_speed_set() {
        let mut world = world(vec![]);
        follower_mut_of(&mut world).t = 0.4;
        set_path_speed(&mut world, A, -12.5);
        assert_eq!(path_speed(&world, A), -12.5);
        assert_eq!(follower_parameter(&world, A), 0.4);
        assert_eq!(follower_of(&world).speed, -12.5);
    }

    #[test]
    #[should_panic(expected = "paths: path_speed on an actor without a follower")]
    fn g11_the_speed_of_no_follower_stops() {
        path_speed(&world_without_follower(), A);
    }

    #[test]
    #[should_panic(expected = "paths: at_path_end on an actor without a follower")]
    fn g11_the_end_of_no_follower_stops() {
        at_path_end(&world_without_follower(), A);
    }

    #[test]
    #[should_panic(expected = "paths: parameter_passed on an actor without a follower")]
    fn g11_the_span_of_no_follower_stops() {
        parameter_passed(&world_without_follower(), A, 0.5);
    }

    #[test]
    #[should_panic(expected = "paths: set_path_speed on an actor without a follower")]
    fn g11_setting_the_speed_of_no_follower_stops() {
        set_path_speed(&mut world_without_follower(), A, 1.0);
    }

    #[test]
    #[should_panic(expected = "paths: follower_parameter on an actor without a follower")]
    fn g11_the_parameter_of_no_follower_stops() {
        follower_parameter(&world_without_follower(), A);
    }

    #[test]
    fn the_path_yaw_is_turned_when_the_tangent_gives_the_yaw() {
        let mut world = world(vec![]);
        follower_mut_of(&mut world).t = 0.5;
        // The line along +x: yaw 270, turned 90.
        assert_eq!(path_yaw(&world, A), 90.0);
        follower_mut_of(&mut world)
            .options
            .set_interpolates_yaw(true);
        assert_eq!(path_yaw(&world, A), 270.0);
    }

    #[test]
    #[should_panic(expected = "paths: path_yaw on an actor without a follower")]
    fn g11_the_yaw_of_no_follower_stops() {
        path_yaw(&world_without_follower(), A);
    }

    #[test]
    #[should_panic(expected = "paths: no path -1")]
    fn g12_the_yaw_of_a_follower_without_a_path_stops() {
        let mut world = world(vec![]);
        follower_mut_of(&mut world).head.set_path(PathId(-1));
        path_yaw(&world, A);
    }

    #[test]
    fn the_snap_and_the_delete_bits_are_set_and_nothing_else() {
        let mut world = world(vec![]);
        follower_mut_of(&mut world).motion = FollowerMotion(0x0123_4567);
        set_snap_to_floor(&mut world, A);
        assert_eq!(follower_of(&world).motion.0, 0x8123_4567);
        set_delete_at_end(&mut world, A, true);
        assert!(follower_of(&world).options.delete_at_end());
        assert_eq!(follower_of(&world).options.0, 1 << 5);
        set_delete_at_end(&mut world, A, false);
        assert_eq!(follower_of(&world).options.0, 0);
        // An actor without a follower is left alone.
        let mut world = world_without_follower();
        set_snap_to_floor(&mut world, A);
        set_delete_at_end(&mut world, A, true);
    }

    #[test]
    fn a_started_path_has_its_start_speed_and_the_actors_path_bit() {
        let mut world = world(vec![]);
        world.framework.actors.get_mut(A).position = point(5.0, 6.0, 7.0);
        let follower = follower_mut_of(&mut world);
        follower.t = 0.5;
        follower.previous_t = 0.25;
        follower.holds.set_speed_class(5);
        begin_path(&mut world, A, PathId(-1), 33.0, false);
        let follower = follower_of(&world);
        assert_eq!(follower.head.path(), PathId(0));
        assert_eq!(
            (follower.t, follower.previous_t, follower.speed),
            (0.0, 0.0, 33.0)
        );
        assert!(follower.head.started());
        assert_eq!(follower.holds.speed_class(), 0);
        assert!(world.framework.actors.get(A).behaviour.alternative_update());
        // The path's start is untouched without `to_start`.
        let first = crate::subsystems::paths::registry::path(&world.paths.registry, PathId(0));
        assert_eq!(first.unwrap().points[0], point(0.0, 0.0, 0.0));
        // A second path: the follower takes it, and `to_start` moves the
        // path's first point to the actor (not the other way round).
        let line = SplinePath {
            points: vec![point(1.0, 1.0, 1.0), point(2.0, 2.0, 2.0)],
            ..SplinePath::default()
        };
        let second = register_path(&mut world.paths.registry, line, vec![]);
        begin_path(&mut world, A, second, 10.0, true);
        assert_eq!(follower_of(&world).head.path(), second);
        let path = crate::subsystems::paths::registry::path(&world.paths.registry, second);
        let path = path.unwrap();
        assert_eq!(path.points[0], point(5.0, 6.0, 7.0));
        assert_eq!(path.points[1], point(2.0, 2.0, 2.0));
        assert_eq!(world.framework.actors.get(A).position, point(5.0, 6.0, 7.0));
    }

    #[test]
    #[should_panic(expected = "paths: no path -1")]
    fn g12_starting_at_the_start_of_no_path_stops() {
        let mut world = world(vec![]);
        follower_mut_of(&mut world).head.set_path(PathId(-1));
        begin_path(&mut world, A, PathId(-1), 1.0, true);
    }

    fn local_with(values: &[f32]) -> [u8; 0x20] {
        let mut local = [0u8; 0x20];
        for (index, value) in values.iter().enumerate() {
            local[4 * index..4 * index + 4].copy_from_slice(&value.to_be_bytes());
        }
        local
    }

    #[test]
    fn the_move_step_runs_on_the_motion_of_the_local_block() {
        let mut world = world(vec![]);
        world.framework.actors.get_mut(A).local =
            KindBlock::raw(&local_with(&[1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]));
        with_motion(&mut world, A, |_, motion| {
            assert_eq!(motion.anchor, point(1.0, 2.0, 3.0));
            assert_eq!(motion.speed, 4.0);
            assert_eq!(motion.velocity, point(5.0, 6.0, 7.0));
            assert_eq!(motion.vertical, 8.0);
            motion.vertical = -9.0;
            motion.velocity.y = 0.5;
        });
        assert_eq!(
            world.framework.actors.get(A).local_raw(),
            local_with(&[1.0, 2.0, 3.0, 4.0, 5.0, 0.5, 7.0, -9.0])
        );
    }

    #[test]
    fn the_marker_bit_of_the_path_is_the_triggers_bit() {
        // Bit 10 of the packed word: byte +0x2A, mask 4 of the original.
        let packed = crate::actors::framework::markers::MarkerPacked(1 << 10);
        assert!(packed.touches_triggers());
    }

    #[test]
    fn a_follower_id_is_the_whole_slot_up_to_twelve_bits() {
        let mut world = world(vec![]);
        world.paths.followers = Some(FreeListPool::new(300));
        without_follower(&mut world);
        for _ in 0..299 {
            acquire_with(&mut world, A, false);
        }
        assert_eq!(
            world.framework.actors.get(A).activity.path_follower(),
            PathFollowerId::from_raw(299)
        );
    }
}
