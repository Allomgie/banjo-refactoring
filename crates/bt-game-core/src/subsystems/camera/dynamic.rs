//! The dynamic camera: its header, the table of its modes, its update and
//! its spring (`core2/1EE9AB0.c`).
//!
//! Wave 4b's step K0-D declared the records `g3/dynamic.md` T1 to T5. The
//! spring (component 13) is in this file (the plan puts it in
//! `dynamic/spring.rs`, which the mapping's tree check does not allow). The
//! sixteen leaf components are 4d L1's records, provisional here. Step
//! K0-camera (unit `k0_camera_a`) ports the plan's 17 functions of level 0 (the
//! ones another plan of the module calls and that call no other core function):
//! 13 are ported here, one is dropped by the plan, three wait for declarations
//! the coordinator adds. The rest of the plan's functions are ported by the
//! later steps (K1a, K1b and the plan's rest).
//!
//! # What is ported here
//!
//! | Original | Rust |
//! |---|---|
//! | `func_801106A0`, `func_80110720`, `func_80110770`, `func_80110790`, `func_801107F0`, `func_80110840`, `func_80110898` | [`DynamicCamera::mode`], [`set_active`](DynamicCamera::set_active), [`set_position`](DynamicCamera::set_position), [`set_rotation`](DynamicCamera::set_rotation), [`position`](DynamicCamera::position), [`player`](DynamicCamera::player), [`owner`](DynamicCamera::owner) |
//! | `func_801106A8` | [`switch_mode`] (with [`DynamicMode::row`], row V6) |
//! | `func_801107B0` | [`player_position`] |
//! | `func_80110B68`, `func_801112B0` | [`set_player_control`], [`player_back_yaw`] |
//! | `func_80110BF0`, `func_80110C2C` | [`enter_first_person`], [`leave_first_person`] |
//! | `func_801113B8`, `func_80111590`, `func_80111DB0` | [`Spring::clear_vectors`], [`Spring::set_limits`], [`Spring::approach_by_profile`] |
//!
//! `func_80110280` (the 25 component pointers) is dropped by the plan (the
//! components are typed fields, D-20; the adapter derives the layout), so
//! nothing is ported for it.
//!
//! Step K0-D-b (unit `k0d_b`) ported the two the player's appearance blocked:
//! [`set_player_control`] (`func_80110B68`) and [`player_back_yaw`]
//! (`func_801112B0`), over the `PlayerWorld` methods
//! `set_appearance_camera_switch` (`func_80093700` through the player's record
//! `func_800F53D0`) and `appearance_heading` (`func_80092BC4`, `func_80092BD0`).
//!
//! Step K1a (unit `k1a_camera`) ported nine functions of level 1:
//! `func_801104F4` ([`free_dynamic_camera`]), `func_80110A24`
//! ([`DynamicCamera::rotation_from_focus_to`]), the four forwards to the
//! components `func_80110D08`, `func_80110D28`, `func_80110D58`, `func_80110D80`
//! ([`DynamicCamera::set_slope_suppressed`], [`set_sway_amount`](DynamicCamera::set_sway_amount),
//! [`set_roll_factor`](DynamicCamera::set_roll_factor),
//! [`set_avoidance_disabled`](DynamicCamera::set_avoidance_disabled)),
//! `func_80111B8C` and `func_801120CC` ([`set_spring`], [`set_profile`]) and
//! `func_80111F70` ([`approach_flat_and_height`]). `func_80110FCC` (the
//! defragmentation, which the plan drops with D-20) is not ported.
//!
//! Step K1b (unit `k1b_camera_a`) ported five functions of levels 2 and 3:
//! `func_80110CC0` and `func_80110C88` ([`set_distances`],
//! [`set_default_distances`]), `func_80111348` ([`reset_spring`]) and
//! `func_80111018` ([`copy_components`]).
//!
//! Step K1b-b (unit `k1b_camera_b`) ported eleven functions: the creation
//! ([`create_dynamic_camera`], `func_80110424`, over the new constructor
//! [`DynamicCamera::new`]), the frame ([`update_dynamic_camera`], `func_80110588`),
//! the re-seats and placements ([`reset_from_camera`], [`place_behind`],
//! [`reset_from_player`]: `func_801108A0`, `func_80110970`, `func_80110928`), the report
//! of the distance ([`report_distance`], `func_80110F44`, through the two
//! `PlayerWorld` methods `player_camera_blocks` and `store_player_camera_control`,
//! D-4b-8), the turns ([`turn_by`], [`c_button_turn`], [`c_button_turn_if_allowed`],
//! [`request_yaw`], [`request_pitch`]: `func_801111D0`, `func_80110E00`,
//! `func_80110EFC`, `func_80111154`, `func_80111198`). Deviations: the plan's
//! `request_yaw` and `request_pitch` are functions of the camera (the request's start
//! asks the player's sphere), not methods; [`WaypointList`] has the field `count`
//! the frame tests (K0-D's provisional record had none); `D_80126540`, the float
//! 0.2 of [`turn_by`], is a literal of the original's rodata (its decomp declaration
//! is the compiler's literal pool, TU-NOTE) and is a code literal here.
//!
//! Step "rest_camera_dynamic" (unit `rest_camera_dynamic_w2`, the last of the plan's
//! functions) ported the 30 that were left:
//!
//! | Original | Rust |
//! |---|---|
//! | `func_80110728`, `func_80110818`, `func_80110848`, `func_80110888`, `func_80110890`, `func_8011106C`, `func_80111094`, `func_801110C4` | [`DynamicCamera::set_first_person`], [`rotation`](DynamicCamera::rotation), [`pose`](DynamicCamera::pose), [`first_person`](DynamicCamera::first_person), [`frozen`](DynamicCamera::frozen), [`velocity`](DynamicCamera::velocity), [`next_position`](DynamicCamera::next_position), [`set_velocity_towards`](DynamicCamera::set_velocity_towards) |
//! | `func_80110A68`, `func_80110DA0`, `func_80110DC0`, `func_80110DE0` | [`DynamicCamera::rotation_from`], [`distance_height`](DynamicCamera::distance_height), [`distance_near`](DynamicCamera::distance_near), [`distance_far`](DynamicCamera::distance_far) |
//! | `func_8011113C`, `func_80111144`, `func_8011114C` | [`zero_8011113c`], [`zero_80111144`], [`zero_8011114c`] |
//! | `func_80110528`, `func_80110730` | [`look_at_focus`], [`set_frozen`] |
//! | `func_801107D0`, `func_80110A9C`, `func_80111310`, `func_801110EC` | [`player_facing`], [`distance_to_player`], [`notify_player_record`], [`set_target_words`] |
//! | `func_80111A98`, `func_80111ABC`, `func_80111410` | [`Spring::remember_start`], [`remember_target`](Spring::remember_target), [`approach_linearly`](Spring::approach_linearly) |
//! | `func_80111680`, `func_80111A38`, `func_80111C04` | [`spring_step`], [`spring_towards`], [`check_overshoot`] |
//! | `func_80111AE0`, `func_80111CC8`, `func_80111FD4` | [`follow`], [`follow_with_collision`], [`follow_flat_with_collision`] |
//!
//! `func_801101C0` (the component sizes) and `func_80111340` (the spring's size) are
//! dropped by the plan (the layout is the adapter's, D-20), like `func_80110280`
//! and `func_80110FCC`: nothing is ported for them. With this step every function
//! of the plan is ported or dropped.
//!
//! # Original globals and fields
//!
//! `D_801247A0`, the table of the modes' hooks, is ROM content and the hooks are
//! code (R-hook): [`switch_mode`] hands the row and which hook it wants to
//! [`CameraWorld::run_camera_mode`], which runs the row's function or nothing.
//! The header's bytes and the components are typed fields of [`DynamicCamera`];
//! `D_80124950` and `D_80137340`, the size tables, are not read by any ported
//! function (D-20).
//!
//! # Equivalence decisions
//!
//! - **The mode's table row.** The original reads the table at the old mode's
//!   row before the exit hook and at the new mode's row after it; a mode outside
//!   the 27 rows reads beside the table. The port panics at the same two places
//!   ("dynamic camera mode out of range", DEVIATIONS row V6, glitch
//!   candidate); a switch to the current mode returns before any row is read, as
//!   the original does.
//! - **The sway's amount.** `func_80110D28` takes the amount as the whole number
//!   (`s32`) the node or the map setting holds and converts it to a float before
//!   it passes it on (`cvt.s.w`); [`DynamicCamera::set_sway_amount`] takes the
//!   `i32` and converts it (the plan's signature has an `f32`: deviation).
//! - **The dynamic camera's drop.** [`free_dynamic_camera`] drops the camera
//!   (the heap block of the original); the mode store and the cleared probe
//!   handles before it are dead stores.
//! - **The hook sees the old mode.** The mode is stored after both hooks (O7).
//! - **The copy of the components.** The original copies the bytes behind the
//!   header (`rare_memcpy` of `D_80137372` less 0x98 bytes); [`copy_components`]
//!   assigns each of the 25 typed components (all of them `Copy`), which is the
//!   same set of bytes (the header's pointers, owner, player, mode, flags and
//!   pose are not in it). The target camera's probes are released first and the
//!   collision is set up again after (new probe handles replace the copied ones).
//! - **The first-person view's pose.** `func_80110C2C` hands the leaf the addresses
//!   of the camera's position and rotation, which the leaf writes; the port takes
//!   the pose the leaf returns and stores it in those fields.
//! - **The player's position (K&R).** `func_801107B0` passes its caller's second
//!   argument, the out-pointer, on to the player's position query without
//!   declaring it; the port returns the position.
//! - **The follows' target vector.** While the camera's owner updates now, the
//!   original stops the caller's own vector at the walls in place
//!   (`func_80113640`) and stores it as the position; [`follow`],
//!   [`follow_with_collision`] and [`follow_flat_with_collision`] take the vector by
//!   reference and stop a copy, which is stored as the position. Every caller of
//!   the original (the modes' updates in `overlays/nc/ba`) reads its vector again
//!   only to overwrite it or not at all, so the difference is not observable
//!   \[A\]; the oracle's adapter writes the stored position into the case's vector.
//! - **The spring's integration.** [`spring_step`] leaves out the two sums the
//!   original keeps in locals (the velocity's change per step and the steps'
//!   lengths) and never reads. The front plane's stop removes the velocity's
//!   component along the **side** normal, as the original does (category G,
//!   DEVIATIONS: the original's line multiplies by the side plane's normal where the
//!   front plane's is meant); the velocity is then added along the front normal.
//! - **The flat follow's spring.** [`follow_flat_with_collision`] reads the spring
//!   from a copy and writes its flat speed and height velocity after
//!   [`approach_flat_and_height`] (C8); nothing else of the spring is written
//!   between.
//! - **The freeze.** [`set_frozen`] takes the byte; the original tests the caller's
//!   whole word where the byte holds its low byte; both callers pass 0 or 1.
//! - **The bounds of the plan's signatures.** [`look_at_focus`] needs the collision
//!   queries and the player's sphere (`CollisionWorld` and `PlayerWorld`, not
//!   `CameraWorld`); [`set_frozen`] registers probes (`OcclusionWorld`);
//!   [`spring_towards`] and the follows take `PlayerWorld` and `EngineWorld` for the
//!   target sphere and the frame time, the follows with the collision also
//!   `GeometryWorld` ([`resolve_frame`]).
//! - **Subnormal results (B-10).** [`Spring::approach_by_profile`] divides and
//!   multiplies by a distance of at least 0.01 and a step; see DEVIATIONS
//!   section 5.

use crate::actors::framework::world::{EngineWorld, OcclusionWorld, PlayerWorld};
use crate::actors::player::InterruptId;
use crate::actors::player::PlayerSlot;
use crate::actors::player::appearance::AppearanceWorld;
use crate::actors::player::lifecycle::LifecycleWorld;
use crate::actors::player::movement::MovementWorld;
use crate::actors::player::party::PartyWorld;
use crate::actors::player::state_machine::StateMachineWorld;
use crate::subsystems::camera::collision::{
    CameraCollision, escape_behind, path_is_free, place_directly, release_collision, resolve_frame,
    set_up_collision, update_probes,
};
use crate::subsystems::camera::components::{
    self, CButtonTurn, Distance, Pitch, Roll, Sway, Target, Yaw, apply_sway, player_target_sphere,
    reset_target, target_sphere, update_c_button, update_distance, update_pitch, update_roll,
    update_target, update_yaw,
};
use crate::subsystems::camera::controller::{camera_pose, set_camera_pose, view_of};
use crate::subsystems::camera::player_control::set_zoom_from_distance;
use crate::subsystems::camera::{CameraRef, CameraState, CameraWorld, FirstPersonState, ViewWorld};
use crate::subsystems::collision::CollisionWorld;
use crate::world::spatial::GeometryWorld;
use bt_core::math::angle::yaw_of_xz_vector;
use bt_core::math::motion::{damped_spring_step, motion_profile_step};
use bt_core::math::scalar::smaller_magnitude;
use bt_core::math::spatial::{look_rotation, segment_plane_crossing};
use bt_core::math::trig::{normalize_degrees, normalize_degrees_signed};
use bt_core::math::vec3::{self, Vec3};

/// FirstPersonView: a leaf component of the dynamic camera (4d L1). **Provisional
/// declaration of wave 4b's step K0-D** (R-field, P4-06: Q-4dL1-43); the
/// owner is 4d's L1.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FirstPersonView {}

/// ReservedWord: a leaf component of the dynamic camera (4d L1). **Provisional
/// declaration of wave 4b's step K0-D** (R-field, P4-06: Q-4dL1-43); the
/// owner is 4d's L1.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ReservedWord {}

/// DeathCamera: a leaf component of the dynamic camera (4d L1). **Provisional
/// declaration of wave 4b's step K0-D** (R-field, P4-06: Q-4dL1-43); the
/// owner is 4d's L1.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct DeathCamera {}

/// DiveCamera: a leaf component of the dynamic camera (4d L1). **Provisional
/// declaration of wave 4b's step K0-D** (R-field, P4-06: Q-4dL1-43); the
/// owner is 4d's L1.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct DiveCamera {}

/// DollyCamera: a leaf component of the dynamic camera (4d L1). **Provisional
/// declaration of wave 4b's step K0-D** (R-field, P4-06: Q-4dL1-43); the
/// owner is 4d's L1.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct DollyCamera {}

/// FixedPositionCamera: a leaf component of the dynamic camera (4d L1). **Provisional
/// declaration of wave 4b's step K0-D** (R-field, P4-06: Q-4dL1-43); the
/// owner is 4d's L1.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FixedPositionCamera {}

/// JigCamera: a leaf component of the dynamic camera (4d L1). **Provisional
/// declaration of wave 4b's step K0-D** (R-field, P4-06: Q-4dL1-43); the
/// owner is 4d's L1.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct JigCamera {}

/// PanCamera: a leaf component of the dynamic camera (4d L1). **Provisional
/// declaration of wave 4b's step K0-D** (R-field, P4-06: Q-4dL1-43); the
/// owner is 4d's L1.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PanCamera {}

/// SplineCamera: a leaf component of the dynamic camera (4d L1). **Provisional
/// declaration of wave 4b's step K0-D** (R-field, P4-06: Q-4dL1-43); the
/// owner is 4d's L1.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SplineCamera {}

/// SpiralCamera: a leaf component of the dynamic camera (4d L1). **Provisional
/// declaration of wave 4b's step K0-D** (R-field, P4-06: Q-4dL1-43); the
/// owner is 4d's L1.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SpiralCamera {}

/// StringCamera: a leaf component of the dynamic camera (4d L1). **Provisional
/// declaration of wave 4b's step K0-D** (R-field, P4-06: Q-4dL1-43); the
/// owner is 4d's L1.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct StringCamera {}

/// TargetModeCamera: a leaf component of the dynamic camera (4d L1). **Provisional
/// declaration of wave 4b's step K0-D** (R-field, P4-06: Q-4dL1-43); the
/// owner is 4d's L1.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TargetModeCamera {}

/// WaypointList: a leaf component of the dynamic camera (4d L1). **Provisional
/// declaration of wave 4b's step K0-D** (R-field, P4-06: Q-4dL1-43); the
/// owner is 4d's L1.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct WaypointList {
    /// +0x00: how many waypoints the list holds (0 to 4; `update_dynamic_camera`
    /// runs the waypoint leaf when it is not 0). **Added by step K1b-b** (unit
    /// `k1b_camera_b`): K0-D's provisional declaration had no field, and the
    /// frame's test of the count needs it; 4d L1's `WaypointList` (T12) has it.
    pub count: i32,
}

// =================================================================== types

/// T1 \[fixed\]. The dynamic camera's mode (`s32` at +0x6C), the row of the
/// mode table `D_801247A0` [O2: a newtype; the value is stored and handed
/// to the leaves, and code tests it against literals]. Rows without a hook
/// keep their number; the names are the leaves' (4d).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DynamicMode(pub i32);

impl DynamicMode {
    pub const NONE: Self = Self(0);
    pub const SWIM: Self = Self(2);
    pub const FLY: Self = Self(3);
    pub const DIVE: Self = Self(4);
    /// The root's own row: only an update (`look_at_focus`).
    pub const LOOK_AT_FOCUS: Self = Self(5);
    pub const FIXED_POSITION: Self = Self(6);
    pub const PAN: Self = Self(8);
    pub const DIE: Self = Self(10);
    pub const CLIMB: Self = Self(12);
    pub const DOLLY: Self = Self(13);
    pub const SPLINE: Self = Self(14);
    /// No hooks; the string leaf is run for it (`report_distance`).
    pub const STRING: Self = Self(17);
    pub const SPIRAL: Self = Self(18);
    pub const PIVOT: Self = Self(19);
    pub const TARGET: Self = Self(20);
    pub const LEDGE: Self = Self(21);
    pub const BEE: Self = Self(22);
    pub const GLIDE: Self = Self(23);
    pub const SUB: Self = Self(24);
    pub const SUCK: Self = Self(25);
    pub const KAZOOIE_TORPEDO: Self = Self(26);
    /// The table's rows.
    pub const COUNT: usize = 27;

    /// The row index. A mode outside 0 to 26 reads beside the table: panic
    /// "dynamic camera mode out of range" (DEVIATIONS row V6, glitch candidate).
    pub fn row(self) -> usize {
        usize::try_from(self.0)
            .ok()
            .filter(|row| *row < Self::COUNT)
            .expect("dynamic camera mode out of range")
    }
}

/// T2 \[fixed\]. Which of a row's three hooks runs [the table's columns 0, 1,
/// 2; R-hook: the hooks are code, `CameraWorld::run_camera_mode`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ModeHook {
    Enter,
    Update,
    Exit,
}

/// T3 \[fixed\]. ROM content: the two halfwords of each row of `D_801247A0`
/// (+0xC: the C-button turn is allowed; +0xE: how the turn resets),
/// loaded by `bt_game` (R-1.10, Q-4b3-1).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ModeFlags {
    pub rows: Vec<ModeFlagRow>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ModeFlagRow {
    /// +0xC \[O1: only tested; kept as the halfword, ROM content\].
    pub turnable: i16,
    /// +0xE: 1 resets the pitch to the player's, 2 to the pitch component's
    /// default; other values reset nothing \[O2: the raw halfword\].
    pub reset: i16,
}

/// T4 \[fixed\]. The dynamic camera (`heap_alloc` by `func_80110424`, size the
/// header plus the 25 components, padded) [D-20, ARCHITECTURE §4.4: typed
/// components; the component pointers of +0x00 to +0x60 and the size table
/// `D_80124950` are the adapter's layout].
#[derive(Debug)]
pub struct DynamicCamera {
    // -- the header
    /// +0x64: the camera that owns it [the adapter derives the pointer from
    /// the slot; `owner()` returns it].
    pub owner: CameraRef,
    /// +0x68.
    pub player: PlayerSlot,
    /// +0x6C.
    pub mode: DynamicMode,
    /// +0x70 [O1: written with the caller's word truncated to a byte by
    /// `set_active` (the player camera's entry point 3 passes its caller's
    /// value); kept, predicate `is_active`].
    pub active: u8,
    /// +0x71 [O1: returned as the byte by `first_person()`].
    pub first_person: u8,
    /// +0x72 [O1: returned as the byte by `frozen()`].
    pub frozen: u8,
    /// +0x74, +0x80, +0x8C.
    pub position: Vec3,
    pub rotation: Vec3,
    pub velocity: Vec3,
    // -- the 25 components, in the order of the size table; the sixteen
    // leaf components have L1's types (R-field, P4-06: Q-4dL1-43; the
    // size functions are dropped, D-20)
    /// 0 (`nc/ba/1p`, 4d).
    pub first_person_view: FirstPersonView,
    /// 1 (`1EEF790`).
    pub sway: Sway,
    /// 2 (`1EEE680`).
    pub c_button: CButtonTurn,
    /// 3, 4 (4d).
    pub climb: ReservedWord,
    pub die: DeathCamera,
    /// 5 (`1EEEC40`).
    pub distance: Distance,
    /// 6 to 9 (4d).
    pub dive: DiveCamera,
    pub dolly: DollyCamera,
    pub fixed_position: FixedPositionCamera,
    pub fly: ReservedWord,
    /// 10 (`1EEC780`).
    pub collision: CameraCollision,
    /// 11 (4d).
    pub jig: JigCamera,
    /// 12 (`1EEBA50`).
    pub target: Target,
    /// 13 (this unit).
    pub spring: Spring,
    /// 14 (4d).
    pub pan: PanCamera,
    /// 15 (`1EEEF00`).
    pub pitch: Pitch,
    /// 16 to 18 (4d).
    pub pivot: ReservedWord,
    pub spline: SplineCamera,
    pub spiral: SpiralCamera,
    /// 19 (`1EEBEA0`).
    pub roll: Roll,
    /// 20 to 23 (4d).
    pub string: StringCamera,
    pub swim: ReservedWord,
    pub target_mode: TargetModeCamera,
    pub waypoint: WaypointList,
    /// 24 (`1EEC090`).
    pub yaw: Yaw,
}

impl DynamicCamera {
    /// F27 \[fixed\]. The mode.
    #[doc(alias = "func_801106A0")]
    pub fn mode(&self) -> DynamicMode {
        self.mode
    }

    /// Stores the active byte (the caller's word truncated to a byte, O1).
    #[doc(alias = "func_80110720")]
    pub fn set_active(&mut self, active: u8) {
        self.active = active;
    }

    /// Stores the position.
    #[doc(alias = "func_80110770")]
    pub fn set_position(&mut self, position: &Vec3) {
        vec3::copy(&mut self.position, position);
    }

    /// Stores the rotation.
    #[doc(alias = "func_80110790")]
    pub fn set_rotation(&mut self, rotation: &Vec3) {
        vec3::copy(&mut self.rotation, rotation);
    }

    /// The position.
    #[doc(alias = "func_801107F0")]
    pub fn position(&self) -> Vec3 {
        let mut position = Vec3::ZERO;
        vec3::copy(&mut position, &self.position);
        position
    }

    /// The player the camera follows.
    #[doc(alias = "func_80110840")]
    pub fn player(&self) -> PlayerSlot {
        self.player
    }

    /// The camera that owns it.
    #[doc(alias = "func_80110898")]
    pub fn owner(&self) -> CameraRef {
        self.owner
    }

    /// F28 \[fixed\]. The rotation (pitch and yaw, roll 0) of the view from the
    /// target's focus to the point `from`; the original writes it through a
    /// pointer \[O6: returned\].
    ///
    /// # Panics
    ///
    /// As [`look_rotation`].
    #[doc(alias = "func_80110A24")]
    pub fn rotation_from_focus_to(&self, from: &Vec3) -> Vec3 {
        let focus = self.target.focus();
        let mut rotation = Vec3::ZERO;
        look_rotation(&mut rotation, &focus, from);
        rotation.z = 0.0;
        rotation
    }

    /// F30 \[fixed\]. The pitch's suppression of its slope limit, stored as the
    /// caller's word \[D: K&R, the arguments pass through to
    /// [`Pitch::set_slope_suppressed`](super::components::Pitch::set_slope_suppressed)\].
    #[doc(alias = "func_80110D08")]
    pub fn set_slope_suppressed(&mut self, value: i32) {
        self.pitch.set_slope_suppressed(value);
    }

    /// F30 \[fixed\]. The sway's amount from the whole number a node or a table
    /// holds (the original converts it to a float before it passes it on;
    /// [`Sway::set_amount`](super::components::Sway::set_amount)).
    #[doc(alias = "func_80110D28")]
    pub fn set_sway_amount(&mut self, amount: i32) {
        self.sway.set_amount(amount as f32);
    }

    /// F30 \[fixed\]. The roll's factor
    /// ([`Roll::set_factor`](super::components::Roll::set_factor)).
    #[doc(alias = "func_80110D58")]
    pub fn set_roll_factor(&mut self, factor: f32) {
        self.roll.set_factor(factor);
    }

    /// F30 \[fixed\]. The collision's avoidance switch, stored as the caller's word
    /// \[D: K&R, the arguments pass through to
    /// [`CameraCollision::set_disabled`](super::collision::CameraCollision::set_disabled)\].
    #[doc(alias = "func_80110D80")]
    pub fn set_avoidance_disabled(&mut self, value: i32) {
        self.collision.set_disabled(value);
    }
}

/// T5 \[fixed\]. Component 13, the spring (0x8C bytes, `func_80111340` its
/// size) \[L1: every byte this unit touches is named\].
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Spring {
    /// +0x00 to +0x0C: four limits (`set_limits`); +0x08 and +0x0C are the
    /// speeds of `approach_linearly`.
    pub limits: [f32; 4],
    /// +0x10: cleared by `clear_vectors` only (Q-4b3-10: no reader here).
    pub unknown_10: Vec3,
    /// +0x24: the velocity.
    pub velocity: Vec3,
    /// +0x30, +0x34.
    pub stiffness: f32,
    pub damping: f32,
    /// +0x38: the target of the last step.
    pub last_target: Vec3,
    /// +0x44: cleared by `clear_vectors` only (Q-4b3-10).
    pub unknown_44: Vec3,
    /// +0x50: the position after the move (`check_overshoot`).
    pub moved_position: Vec3,
    /// +0x5C: the position at the frame's start.
    pub start_position: Vec3,
    /// +0x68: the frame's target.
    pub target: Vec3,
    /// +0x74: the last direction product; negative or a reversal places the
    /// camera back.
    pub last_dot: f32,
    /// +0x78: the flat speed of the profile.
    pub speed: f32,
    /// +0x7C to +0x84: the profile (`set_profile`, scaled by the character).
    pub profile: [f32; 3],
    /// +0x88: the height's velocity.
    pub height_velocity: f32,
}

impl Spring {
    /// F32 \[fixed\]. The four vectors at +0x10, +0x24, +0x38 and +0x44 cleared.
    #[doc(alias = "func_801113B8")]
    pub fn clear_vectors(&mut self) {
        vec3::clear(&mut self.unknown_10);
        vec3::clear(&mut self.velocity);
        vec3::clear(&mut self.last_target);
        vec3::clear(&mut self.unknown_44);
    }

    /// F33 \[fixed\]. The four limits.
    #[doc(alias = "func_80111590")]
    pub fn set_limits(&mut self, limits: [f32; 4]) {
        self.limits = limits;
    }

    /// F36 \[fixed\]. The flat approach by the profile: with more than 0.01 to
    /// go, a step of the motion profile (maximum speed, acceleration and
    /// deceleration are the profile's three values) along the direction to
    /// `target`, no longer than the distance (the speed is cleared when the step
    /// reaches the target); within 0.01 only the speed is cleared. `delta` is the
    /// frame's time (the original asks the clock).
    #[doc(alias = "func_80111DB0")]
    pub fn approach_by_profile(
        &self,
        target: &Vec3,
        position: &mut Vec3,
        speed: &mut f32,
        delta: f32,
    ) {
        let mut offset = Vec3::ZERO;
        vec3::subtract(&mut offset, target, position);
        let distance = vec3::length(&offset);
        if 0.01 < distance {
            let mut step = motion_profile_step(
                distance,
                speed,
                self.profile[1],
                self.profile[2],
                self.profile[0],
                delta,
            );
            if distance < step {
                step = distance;
                *speed = 0.0;
            }
            vec3::add_assign_scaled(position, &offset, step / distance);
            return;
        }
        *speed = 0.0;
    }
}

// =================================================================== world functions

/// The dynamic camera of a slot's camera. A slot without a camera, or a camera
/// without its dynamic camera, is not a state the callers reach (the original
/// would read through a NULL pointer).
pub(super) fn dynamic_of<W: CameraState>(world: &W, camera: CameraRef) -> &DynamicCamera {
    world
        .cameras()
        .views
        .slots
        .get(usize::from(camera.0))
        .and_then(|slot| slot.camera.as_deref())
        .and_then(|camera| camera.dynamic.as_deref())
        .expect("the camera of a slot has no dynamic camera")
}

/// As [`dynamic_of`], to write.
pub(super) fn dynamic_of_mut<W: CameraState>(
    world: &mut W,
    camera: CameraRef,
) -> &mut DynamicCamera {
    world
        .cameras_mut()
        .views
        .slots
        .get_mut(usize::from(camera.0))
        .and_then(|slot| slot.camera.as_deref_mut())
        .and_then(|camera| camera.dynamic.as_deref_mut())
        .expect("the camera of a slot has no dynamic camera")
}

/// F5 \[fixed\]. Changes the mode: nothing if it is the current one; the old
/// row's exit hook, the new row's enter hook, the store. A hook that asks for the
/// mode sees the old one (O7). \[Callers: the player camera's entry point 2, the
/// spline leaf, `player_control`, the free, the reset; O5: any `i32`, Q-4b3-6.\]
///
/// # Panics
///
/// "dynamic camera mode out of range" for a mode outside the table's 27 rows
/// (row V6, glitch candidate: the original reads beside the table), the old
/// mode's row before the exit hook, the new mode's after it.
#[doc(alias = "func_801106A8")]
pub fn switch_mode<W: CameraState + CameraWorld>(
    world: &mut W,
    camera: CameraRef,
    mode: DynamicMode,
) {
    let old = dynamic_of(world, camera).mode;
    if mode == old {
        return;
    }
    old.row();
    world.run_camera_mode(camera, old, ModeHook::Exit);
    mode.row();
    world.run_camera_mode(camera, mode, ModeHook::Enter);
    dynamic_of_mut(world, camera).mode = mode;
}

/// F2 \[fixed\]. Frees the dynamic camera of a slot's camera: the mode becomes
/// `NONE` (the old mode's exit hook runs), the collision's probes are released,
/// and the dynamic camera is dropped (the heap block of the original).
///
/// # Panics
///
/// As [`switch_mode`].
#[doc(alias = "func_801104F4")]
pub fn free_dynamic_camera<W: CameraState + CameraWorld + OcclusionWorld>(
    world: &mut W,
    camera: CameraRef,
) {
    switch_mode(world, camera, DynamicMode::NONE);
    release_collision(world, camera);
    world
        .cameras_mut()
        .views
        .slots
        .get_mut(usize::from(camera.0))
        .and_then(|slot| slot.camera.as_deref_mut())
        .expect("the camera of a slot has no dynamic camera")
        .dynamic = None;
}

/// The stiffness and damping of a camera of the size of the player's character:
/// the scale of the player's record, 1 for a slot that has none.
fn character_scale<W: PlayerWorld + LifecycleWorld + PartyWorld>(
    world: &mut W,
    player: PlayerSlot,
) -> f32 {
    if world.slot_in_use(player) {
        world.size_factor(player)
    } else {
        1.0
    }
}

/// F24 \[fixed\]. Sets the spring's stiffness and damping, each times the
/// character's camera scale (1 without a character).
#[doc(alias = "func_80111B8C")]
pub fn set_spring<W: CameraState + PlayerWorld + LifecycleWorld + PartyWorld>(
    world: &mut W,
    camera: CameraRef,
    stiffness: f32,
    damping: f32,
) {
    let player = dynamic_of(world, camera).player();
    let scale = character_scale(world, player);
    let spring = &mut dynamic_of_mut(world, camera).spring;
    spring.stiffness = stiffness * scale;
    spring.damping = damping * scale;
}

/// F24 \[fixed\]. Sets the spring's profile (the maximum speed, the acceleration
/// and the deceleration), each times the character's camera scale (1 without a
/// character).
#[doc(alias = "func_801120CC")]
pub fn set_profile<W: CameraState + PlayerWorld + LifecycleWorld + PartyWorld>(
    world: &mut W,
    camera: CameraRef,
    first: f32,
    second: f32,
    third: f32,
) {
    let player = dynamic_of(world, camera).player();
    let scale = character_scale(world, player);
    let profile = &mut dynamic_of_mut(world, camera).spring.profile;
    profile[0] = first * scale;
    profile[1] = second * scale;
    profile[2] = third * scale;
}

/// F37 \[fixed\]. The flat approach to `target` by the spring's profile (the
/// height kept: the position's height is saved around it), then the height by
/// the damped spring with the spring's stiffness and damping. `speed` and
/// `height_velocity` are the target component's (`components::update_target`) or
/// the spring's own; `delta` is the frame's time (the original asks the clock).
#[doc(alias = "func_80111F70")]
pub fn approach_flat_and_height(
    spring: &Spring,
    target: &Vec3,
    position: &mut Vec3,
    speed: &mut f32,
    height_velocity: &mut f32,
    delta: f32,
) {
    let height = position.y;
    spring.approach_by_profile(target, position, speed, delta);
    position.y = height;
    damped_spring_step(
        target.y,
        &mut position.y,
        height_velocity,
        spring.stiffness,
        spring.damping,
        delta,
    );
}

/// The near and far flat distances, the height and the pitch's range the
/// camera starts with ([`set_default_distances`]).
const DEFAULT_DISTANCES: (f32, f32, f32, f32) = (550.0, 620.0, 150.0, 10.0);

/// F14 \[fixed\]. Sets the distance component's near and far flat distance and
/// height ([`Distance::set`]) and the pitch component's band from them and a
/// range in degrees ([`Pitch::set_band_from`]). The original's second
/// parameter, the near distance, is passed to both.
///
/// # Panics
///
/// As [`Pitch::set_band_from`].
#[doc(alias = "func_80110CC0")]
pub fn set_distances<W: CameraState>(
    world: &mut W,
    camera: CameraRef,
    near: f32,
    far: f32,
    height: f32,
    pitch: f32,
) {
    let dynamic = dynamic_of_mut(world, camera);
    dynamic.distance.set(near, far, height);
    dynamic.pitch.set_band_from(far, height, pitch);
}

/// F14 \[fixed\]. The distances the camera starts with: 550, 620, 150 and a
/// range of 10 degrees (code literals).
///
/// # Panics
///
/// As [`set_distances`].
#[doc(alias = "func_80110C88")]
pub fn set_default_distances<W: CameraState>(world: &mut W, camera: CameraRef) {
    let (near, far, height, pitch) = DEFAULT_DISTANCES;
    set_distances(world, camera, near, far, height, pitch);
}

/// The spring's four limits after a reset.
const RESET_LIMITS: [f32; 4] = [10.0, 10.0, 120.0, 120.0];

/// The stiffness and damping the spring has after a reset (before the
/// character's scale).
const RESET_STIFFNESS: f32 = 1.4;
const RESET_DAMPING: f32 = 14.0;

/// The profile the spring has after a reset (before the character's scale).
const RESET_PROFILE: [f32; 3] = [2000.0, 4000.0, -4000.0];

/// F23 \[fixed\]. The spring's reset: its four vectors cleared, its limits, its
/// stiffness and damping (times the character's camera scale) and its profile
/// (likewise).
#[doc(alias = "func_80111348")]
pub fn reset_spring<W: CameraState + PlayerWorld + LifecycleWorld + PartyWorld>(
    world: &mut W,
    camera: CameraRef,
) {
    let spring = &mut dynamic_of_mut(world, camera).spring;
    spring.clear_vectors();
    spring.set_limits(RESET_LIMITS);
    set_spring(world, camera, RESET_STIFFNESS, RESET_DAMPING);
    set_profile(
        world,
        camera,
        RESET_PROFILE[0],
        RESET_PROFILE[1],
        RESET_PROFILE[2],
    );
}

impl DynamicCamera {
    /// Copies the 25 components of `source`: every field after the header (the
    /// bytes from +0x98 on; the header's pointers, owner, player, mode, flags,
    /// pose and velocity stay).
    fn copy_components_from(&mut self, source: &DynamicCamera) {
        self.first_person_view = source.first_person_view;
        self.sway = source.sway;
        self.c_button = source.c_button;
        self.climb = source.climb;
        self.die = source.die;
        self.distance = source.distance;
        self.dive = source.dive;
        self.dolly = source.dolly;
        self.fixed_position = source.fixed_position;
        self.fly = source.fly;
        self.collision = source.collision;
        self.jig = source.jig;
        self.target = source.target;
        self.spring = source.spring;
        self.pan = source.pan;
        self.pitch = source.pitch;
        self.pivot = source.pivot;
        self.spline = source.spline;
        self.spiral = source.spiral;
        self.roll = source.roll;
        self.string = source.string;
        self.swim = source.swim;
        self.target_mode = source.target_mode;
        self.waypoint = source.waypoint;
        self.yaw = source.yaw;
    }
}

/// F18 \[fixed\]. Copies the components of one camera's dynamic camera into
/// another's (the 2-player duo): the target camera's collision probes are
/// released first, the components are copied (the probe handles with them), the
/// collision is set up again (four new probes, which replace the copied
/// handles) and the first-person leaf is set up. \[D: `func_80113410` is called
/// without its argument; the camera passes through in the register.\] Copying a
/// camera onto itself changes nothing (the callers never do).
///
/// # Panics
///
/// "the camera of a slot has no dynamic camera" for a camera without one.
#[doc(alias = "func_80111018")]
pub fn copy_components<W: CameraState + CameraWorld + OcclusionWorld>(
    world: &mut W,
    to: CameraRef,
    from: CameraRef,
) {
    release_collision(world, to);
    if to != from {
        let (to_index, from_index) = (usize::from(to.0), usize::from(from.0));
        let slots = &mut world.cameras_mut().views.slots;
        let (target, source) = if to_index < from_index {
            let (low, high) = slots.split_at_mut(from_index);
            (&mut low[to_index], &high[0])
        } else {
            let (low, high) = slots.split_at_mut(to_index);
            (&mut high[0], &low[from_index])
        };
        let source = source
            .camera
            .as_deref()
            .and_then(|camera| camera.dynamic.as_deref())
            .expect("the camera of a slot has no dynamic camera");
        target
            .camera
            .as_deref_mut()
            .and_then(|camera| camera.dynamic.as_deref_mut())
            .expect("the camera of a slot has no dynamic camera")
            .copy_components_from(source);
    }
    set_up_collision(world, to);
    world.set_up_first_person(to);
}

/// The interrupt that hands the player's control to the camera.
const CAMERA_CONTROL_ON_INTERRUPT: u32 = 0x6C;

/// The interrupt that hands the player's control back.
const CAMERA_CONTROL_OFF_INTERRUPT: u32 = 0x6B;

/// F7 \[fixed\]. The position of the player the camera follows \[D: K&R, the
/// out-pointer passes through; O6: returned\].
#[doc(alias = "func_801107B0")]
pub fn player_position<W: PlayerWorld>(world: &mut W, dynamic: &DynamicCamera) -> Vec3 {
    world.player_position_of(dynamic.player)
}

/// F12 \[fixed\]. Hands the player's control to the camera (`enable`) or back:
/// when the player's slot is in use, the interrupt 0x6C (on) or 0x6B (off) and
/// then the appearance's camera switch, 1 or 0.
#[doc(alias = "func_80110B68")]
pub fn set_player_control<W: PlayerWorld + StateMachineWorld + AppearanceWorld + PartyWorld>(
    world: &mut W,
    dynamic: &DynamicCamera,
    enable: bool,
) {
    set_player_control_of(world, dynamic.player, enable);
}

/// [`set_player_control`] by the player's slot, for the callers that hold the
/// camera in the world (which cannot borrow the dynamic camera beside `&mut
/// world`).
pub(super) fn set_player_control_of<
    W: PlayerWorld + StateMachineWorld + AppearanceWorld + PartyWorld,
>(
    world: &mut W,
    player: PlayerSlot,
    enable: bool,
) {
    if world.slot_in_use(player) {
        let interrupt = if enable {
            CAMERA_CONTROL_ON_INTERRUPT
        } else {
            CAMERA_CONTROL_OFF_INTERRUPT
        };
        world.send_interrupt(player, InterruptId(interrupt as i32));
        world.set_appearance_camera_switch(player, enable);
    }
}

/// F21 \[fixed\]. The yaw behind the player: the heading the player's
/// appearance forces minus 180 when it forces one, else the player's yaw.
#[doc(alias = "func_801112B0")]
pub fn player_back_yaw<W: PlayerWorld + AppearanceWorld>(
    world: &mut W,
    dynamic: &DynamicCamera,
) -> f32 {
    back_yaw_of(world, dynamic.player)
}

/// [`player_back_yaw`] by the player's slot, for the callers that hold the camera
/// in the world (which cannot borrow the dynamic camera beside `&mut world`).
fn back_yaw_of<W: PlayerWorld + AppearanceWorld>(world: &mut W, player: PlayerSlot) -> f32 {
    match world.appearance_heading(player) {
        Some(heading) => heading - 180.0,
        None => world.yaw_of(player),
    }
}

/// F13 \[fixed\]. The first-person view's start: its state 1 and the camera's
/// position and rotation (the first-person leaf's entry points 5, 6 and 7).
#[doc(alias = "func_80110BF0")]
pub fn enter_first_person<W: CameraState + CameraWorld>(world: &mut W, camera: CameraRef) {
    world.set_first_person_state(camera, FirstPersonState(1));
    let position = dynamic_of(world, camera).position;
    world.set_first_person_position(camera, &position);
    let rotation = dynamic_of(world, camera).rotation;
    world.set_first_person_angles(camera, &rotation);
}

/// F13 \[fixed\]. The first-person view's end: unless its state is 0 or 3, a
/// frozen camera takes the view's pose (the leaf's entry point 13), and the state
/// becomes 3 (entry points 10 and 5).
#[doc(alias = "func_80110C2C")]
pub fn leave_first_person<W: CameraState + CameraWorld>(world: &mut W, camera: CameraRef) {
    let state = world.first_person_state(camera);
    if state != FirstPersonState(0) && state != FirstPersonState(3) {
        if dynamic_of(world, camera).frozen != 0 {
            let (position, rotation) = world.first_person_pose(camera);
            let dynamic = dynamic_of_mut(world, camera);
            vec3::copy(&mut dynamic.position, &position);
            vec3::copy(&mut dynamic.rotation, &rotation);
        }
        world.set_first_person_state(camera, FirstPersonState(3));
    }
}

impl DynamicCamera {
    /// A dynamic camera as the original's `bzero` leaves its block: every field
    /// 0 (the components at their defaults), the owning camera and the player
    /// set (`func_80110424`'s first stores).
    pub fn new(owner: CameraRef, player: PlayerSlot) -> Self {
        DynamicCamera {
            owner,
            player,
            mode: DynamicMode::NONE,
            active: 0,
            first_person: 0,
            frozen: 0,
            position: Vec3::ZERO,
            rotation: Vec3::ZERO,
            velocity: Vec3::ZERO,
            first_person_view: FirstPersonView::default(),
            sway: Sway::default(),
            c_button: CButtonTurn::default(),
            climb: ReservedWord::default(),
            die: DeathCamera::default(),
            distance: Distance::default(),
            dive: DiveCamera::default(),
            dolly: DollyCamera::default(),
            fixed_position: FixedPositionCamera::default(),
            fly: ReservedWord::default(),
            collision: CameraCollision::default(),
            jig: JigCamera::default(),
            target: Target::default(),
            spring: Spring::default(),
            pan: PanCamera::default(),
            pitch: Pitch::default(),
            pivot: ReservedWord::default(),
            spline: SplineCamera::default(),
            spiral: SpiralCamera::default(),
            roll: Roll::default(),
            string: StringCamera::default(),
            swim: ReservedWord::default(),
            target_mode: TargetModeCamera::default(),
            waypoint: WaypointList::default(),
            yaw: Yaw::default(),
        }
    }
}

/// F1 \[fixed\]. Creates the dynamic camera of `camera` for `player`: a cleared
/// camera that is active and has the camera's view pose, then the set-ups in the
/// original's order (the first-person leaf, the target's reset, the spline leaf,
/// the collision, the spring's reset, the sway's and the roll's, the default
/// distances), the mode `NONE`, not frozen, not first person, no velocity. The
/// original's `heap_alloc` and `bzero` become the new box; \[C4: the box is
/// stored in the camera first, the original stores its pointer after the call;
/// no set-up reads it.\]
///
/// # Panics
///
/// "camera without a controller" when the slot holds no camera, and as
/// [`set_default_distances`].
#[doc(alias = "func_80110424")]
pub fn create_dynamic_camera<W>(world: &mut W, camera: CameraRef, player: PlayerSlot)
where
    W: CameraState
        + CameraWorld
        + PlayerWorld
        + LifecycleWorld
        + PartyWorld
        + ViewWorld
        + OcclusionWorld,
{
    world.cameras_mut().views.slots[usize::from(camera.0)]
        .camera
        .as_mut()
        .expect("camera without a controller")
        .dynamic = Some(Box::new(DynamicCamera::new(camera, player)));
    dynamic_of_mut(world, camera).set_active(1);
    let (position, rotation) = camera_pose(world, camera);
    let dynamic = dynamic_of_mut(world, camera);
    vec3::copy(&mut dynamic.position, &position);
    vec3::copy(&mut dynamic.rotation, &rotation);
    world.set_up_first_person(camera);
    reset_target(world, camera);
    world.set_up_spline(camera);
    set_up_collision(world, camera);
    reset_spring(world, camera);
    let dynamic = dynamic_of_mut(world, camera);
    dynamic.sway.reset();
    dynamic.roll.reset();
    set_default_distances(world, camera);
    let dynamic = dynamic_of_mut(world, camera);
    dynamic.mode = DynamicMode::NONE;
    dynamic.frozen = 0;
    dynamic.first_person = 0;
    vec3::clear(&mut dynamic.velocity);
}

/// F4 \[fixed\]. A frame of the dynamic camera, only when it is active: the
/// sway is disabled first; unless the camera is frozen the collision remembers
/// the position and the eight component frames run in the original's order (the
/// target, the pitch, the yaw, the distance, the roll, the C-button turn, the
/// collision's probes) and then the mode's update hook; the velocity is cleared;
/// the pose is copied, the first-person leaf may override the copy, the sway is
/// applied to the rotation, the pose goes into the owner's view
/// ([`set_camera_pose`]), and the waypoint leaf runs when the list is not empty.
///
/// # Panics
///
/// "dynamic camera mode out of range" for a mode outside the table's rows when the
/// camera is not frozen (the row is read for the update hook, row V6), and as the
/// component frames.
#[doc(alias = "func_80110588")]
pub fn update_dynamic_camera<W>(world: &mut W, camera: CameraRef)
where
    W: CameraState
        + CameraWorld
        + ViewWorld
        + PlayerWorld
        + MovementWorld
        + PartyWorld
        + OcclusionWorld
        + EngineWorld,
{
    if dynamic_of(world, camera).active == 0 {
        return;
    }
    dynamic_of_mut(world, camera).sway.set_enabled(0);
    if dynamic_of(world, camera).frozen == 0 {
        let dynamic = dynamic_of_mut(world, camera);
        let position = dynamic.position;
        dynamic.collision.remember_position(&position);
        update_target(world, camera);
        update_pitch(world, camera);
        update_yaw(world, camera);
        update_distance(dynamic_of_mut(world, camera));
        update_roll(world, camera);
        update_c_button(dynamic_of_mut(world, camera));
        update_probes(world, camera);
        let mode = dynamic_of(world, camera).mode;
        mode.row();
        world.run_camera_mode(camera, mode, ModeHook::Update);
    }
    let dynamic = dynamic_of_mut(world, camera);
    vec3::clear(&mut dynamic.velocity);
    let mut position = Vec3::ZERO;
    let mut rotation = Vec3::ZERO;
    vec3::copy(&mut position, &dynamic.position);
    vec3::copy(&mut rotation, &dynamic.rotation);
    if dynamic.first_person != 0 {
        world.apply_first_person(camera, &mut position, &mut rotation);
    }
    apply_sway(world, camera, &mut rotation);
    let owner = dynamic_of(world, camera).owner();
    set_camera_pose(world, owner, &position, &rotation);
    if dynamic_of(world, camera).waypoint.count != 0 {
        world.update_waypoint(camera);
    }
}

/// F8 \[fixed\]. Re-seats the dynamic camera from its owner's view: the pose
/// is the view's, the spring is reset, the mode is left (`NONE`) and entered again
/// (so both hooks run), then the first-person leaf's and the target's set-ups.
///
/// # Panics
///
/// As [`switch_mode`].
#[doc(alias = "func_801108A0")]
pub fn reset_from_camera<W>(world: &mut W, camera: CameraRef)
where
    W: CameraState + CameraWorld + PlayerWorld + LifecycleWorld + PartyWorld + ViewWorld,
{
    let owner = dynamic_of(world, camera).owner();
    let (position, rotation) = camera_pose(world, owner);
    let dynamic = dynamic_of_mut(world, camera);
    dynamic.set_position(&position);
    dynamic.set_rotation(&rotation);
    reset_spring(world, camera);
    let mode = dynamic_of(world, camera).mode();
    switch_mode(world, camera, DynamicMode::NONE);
    switch_mode(world, camera, mode);
    world.set_up_first_person(camera);
    reset_target(world, camera);
}

/// How far above the player's position the camera is placed behind it.
const PLACE_BEHIND_HEIGHT: f32 = 100.0;

/// How far the camera is moved back along its view when it is placed behind the
/// player.
const PLACE_BEHIND_DISTANCE: f32 = 300.0;

/// The modes in which a placement behind the player acts: the swim (2), the pan
/// (8), the string (17) and the pivot (19).
const PLACE_BEHIND_MODES: [DynamicMode; 4] = [
    DynamicMode::SWIM,
    DynamicMode::PAN,
    DynamicMode::STRING,
    DynamicMode::PIVOT,
];

/// F10 \[fixed\]. In the modes 2, 8, 17 and 19 only: the owner's view is put at
/// the player's position 100 up, turned to `yaw` (pitch and roll 0), advanced 300
/// along its view, and the dynamic camera is re-seated from it
/// ([`reset_from_camera`]). Other modes do nothing.
///
/// # Panics
///
/// As [`reset_from_camera`] and the view's advance.
#[doc(alias = "func_80110970")]
pub fn place_behind<W>(world: &mut W, camera: CameraRef, yaw: f32)
where
    W: CameraState + CameraWorld + PlayerWorld + LifecycleWorld + PartyWorld + ViewWorld,
{
    let dynamic = dynamic_of(world, camera);
    if !PLACE_BEHIND_MODES.contains(&dynamic.mode) {
        return;
    }
    let (player, owner) = (dynamic.player(), dynamic.owner());
    let mut position = world.player_position_of(player);
    position.y += PLACE_BEHIND_HEIGHT;
    let mut rotation = Vec3::ZERO;
    vec3::set(&mut rotation, 0.0, yaw, 0.0);
    set_camera_pose(world, owner, &position, &rotation);
    let view = view_of(world, owner);
    world.advance_view(view, PLACE_BEHIND_DISTANCE);
    reset_from_camera(world, camera);
}

/// F9 \[fixed\]. Places the camera behind the player ([`place_behind`]) at the
/// yaw of the player's facing (the second word of the facing) plus 180 degrees,
/// normalised. \[The C's `yaw` is not an undefined local: in the oracle build it is
/// the facing's second word.\]
///
/// # Panics
///
/// As [`place_behind`] and [`normalize_degrees`].
#[doc(alias = "func_80110928")]
pub fn reset_from_player<W>(world: &mut W, camera: CameraRef)
where
    W: CameraState + CameraWorld + PlayerWorld + LifecycleWorld + PartyWorld + ViewWorld,
{
    let player = dynamic_of(world, camera).player();
    let facing = world.player_facing_of(player);
    place_behind(world, camera, normalize_degrees(facing.y + 180.0));
}

/// F17 \[fixed\]. Hands the flat distance from the target's focus to the
/// camera to the player's zoom ([`set_zoom_from_distance`], on copies of the
/// player's camera blocks that the world lends and takes back, D-4b-8), and runs
/// the string leaf's distance update in the mode 17.
///
/// # Panics
///
/// As [`set_zoom_from_distance`].
#[doc(alias = "func_80110F44")]
pub fn report_distance<W: CameraState + CameraWorld + PlayerWorld>(
    world: &mut W,
    camera: CameraRef,
) {
    let dynamic = dynamic_of(world, camera);
    let focus = dynamic.target.focus();
    let position = dynamic.position();
    let player = dynamic.player();
    let mut offset = Vec3::ZERO;
    vec3::subtract(&mut offset, &position, &focus);
    let (tracker, mut control) = world.player_camera_blocks(player);
    set_zoom_from_distance(
        world,
        player,
        &tracker,
        &mut control,
        vec3::length_xz(&offset),
    );
    world.store_player_camera_control(player, control);
    if dynamic_of(world, camera).mode == DynamicMode::STRING {
        world.update_string_distance(camera);
    }
}

/// The rate of the yaw and pitch requests of a turn (degrees per second).
const TURN_REQUEST_RATE: f32 = 75.0;

/// F29 \[fixed\]. A yaw request of the C-button turn: the yaw normalised, the rate
/// 75, kind 2 and priority 2 ([`components::request_yaw`]); returns 1. The plan
/// puts it on [`DynamicCamera`]; it needs the world (the request's start asks the
/// player's target sphere), so it is a function of the camera.
///
/// # Panics
///
/// As [`components::request_yaw`] and [`normalize_degrees`].
#[doc(alias = "func_80111154")]
pub fn request_yaw<W: CameraState + PlayerWorld>(
    world: &mut W,
    camera: CameraRef,
    yaw: f32,
) -> i32 {
    components::request_yaw(
        world,
        camera,
        normalize_degrees(yaw),
        TURN_REQUEST_RATE,
        2,
        2,
    );
    1
}

/// F29 \[fixed\]. A pitch request of the C-button turn: the pitch normalised, the
/// rate 75 ([`components::request_pitch`]); returns 1. As [`request_yaw`], a
/// function of the camera and not of [`DynamicCamera`].
///
/// # Panics
///
/// As [`components::request_pitch`] and [`normalize_degrees`].
#[doc(alias = "func_80111198")]
pub fn request_pitch<W: CameraState + PlayerWorld>(
    world: &mut W,
    camera: CameraRef,
    pitch: f32,
) -> i32 {
    components::request_pitch(world, camera, normalize_degrees(pitch), TURN_REQUEST_RATE);
    1
}

/// How much of the turn's angle the probe point is turned (the float `D_80126540`,
/// a literal of the original's rodata).
const TURN_PROBE_SHARE: f32 = 0.2;

/// The rate and the kind and priority of the yaw request of a turn.
const TURN_BY_RATE: f32 = 45.0;

/// The request kind that approaches by the motion profile.
const TURN_BY_KIND: i16 = 1;

/// The kind a request must not have for the turn to probe its way first.
const PROFILE_REQUEST_KIND: i16 = 1;

/// F20 \[fixed\]. Turns the camera by `angle` degrees around the target sphere's
/// centre: unless the yaw's request is already by the profile (kind 1), a probe
/// point (the offset from the centre rotated about the up axis by a fifth of the
/// angle, plus the centre) is tested from the position
/// ([`path_is_free`]) and a blocked path returns `false`; else the yaw request
/// ([`components::request_yaw`]: the yaw of the offset plus `angle`, normalised,
/// rate 45, kind 1, priority 2); `true`.
///
/// # Panics
///
/// As [`components::request_yaw`], [`yaw_of_xz_vector`] and [`normalize_degrees`].
#[doc(alias = "func_801111D0")]
pub fn turn_by<W: CameraState + PlayerWorld + CollisionWorld>(
    world: &mut W,
    camera: CameraRef,
    angle: f32,
) -> bool {
    let dynamic = dynamic_of(world, camera);
    let position = dynamic.position();
    let player = dynamic.player();
    let (_, centre) = player_target_sphere(world, player);
    let mut offset = Vec3::ZERO;
    vec3::subtract(&mut offset, &position, &centre);
    let yaw = yaw_of_xz_vector(&offset).unwrap_or(0.0);
    let new_yaw = normalize_degrees(yaw + angle);
    if dynamic_of(world, camera).yaw.request_kind() != PROFILE_REQUEST_KIND {
        let mut probe = Vec3::ZERO;
        vec3::rotate_y(&mut probe, &offset, angle * TURN_PROBE_SHARE);
        vec3::add_assign(&mut probe, &centre);
        if !path_is_free(world, &position, &probe) {
            return false;
        }
    }
    components::request_yaw(world, camera, new_yaw, TURN_BY_RATE, TURN_BY_KIND, 2);
    true
}

/// The turn of the C-button's left and right buttons, in degrees.
const C_BUTTON_TURN_ANGLE: f32 = 45.0;

/// F15 \[fixed\]. The C-button turns: the C-button component's press first
/// ([`CButtonTurn::press`], the action passes through, D), then by the action: 0
/// turns left and 1 right by 45 degrees ([`turn_by`], its result), 2 puts the
/// camera back behind the player (the row's reset 1 resets the pitch to the
/// player's, 2 to the pitch component's high end; the yaw is the player's back yaw
/// plus 180; returns 1); any other action returns 0.
///
/// # Panics
///
/// "dynamic camera mode out of range" for action 2 when the mode has no table row
/// (V6), and as [`turn_by`].
#[doc(alias = "func_80110E00")]
pub fn c_button_turn<W: CameraState + PlayerWorld + AppearanceWorld + CollisionWorld>(
    world: &mut W,
    camera: CameraRef,
    action: i32,
) -> i32 {
    dynamic_of_mut(world, camera).c_button.press(action);
    match action {
        2 => {
            let dynamic = dynamic_of(world, camera);
            let (player, mode) = (dynamic.player(), dynamic.mode);
            match world.cameras().mode_flags.rows[mode.row()].reset {
                1 => {
                    let pitch = world.pitch_of(player);
                    request_pitch(world, camera, pitch);
                }
                2 => {
                    let high = dynamic_of(world, camera).pitch.high();
                    request_pitch(world, camera, high);
                }
                _ => {}
            }
            let yaw = back_yaw_of(world, player);
            request_yaw(world, camera, yaw + 180.0)
        }
        0 => i32::from(turn_by(world, camera, -C_BUTTON_TURN_ANGLE)),
        1 => i32::from(turn_by(world, camera, C_BUTTON_TURN_ANGLE)),
        _ => 0,
    }
}

/// F16 \[fixed\]. [`c_button_turn`] when the mode's table row allows it (its
/// first halfword is not 0), else 0 \[D: K&R, both arguments pass through\].
///
/// # Panics
///
/// "dynamic camera mode out of range" for a mode without a table row (V6), and as
/// [`c_button_turn`].
#[doc(alias = "func_80110EFC")]
pub fn c_button_turn_if_allowed<W: CameraState + PlayerWorld + AppearanceWorld + CollisionWorld>(
    world: &mut W,
    camera: CameraRef,
    action: i32,
) -> i32 {
    let mode = dynamic_of(world, camera).mode;
    if world.cameras().mode_flags.rows[mode.row()].turnable != 0 {
        c_button_turn(world, camera, action)
    } else {
        0
    }
}

// =================================================================== the rest of the header (step "rest_camera_dynamic")

impl DynamicCamera {
    /// F27 \[fixed\]. Stores the first-person byte (the caller's word truncated to a
    /// byte, O1).
    #[doc(alias = "func_80110728")]
    pub fn set_first_person(&mut self, on: u8) {
        self.first_person = on;
    }

    /// Whether the camera runs its frames: the active byte is not 0 (the
    /// predicate of `func_80110720`'s byte; the original tests the byte where it
    /// needs it).
    pub fn is_active(&self) -> bool {
        self.active != 0
    }

    /// F27 \[fixed\]. The rotation \[O6: returned, the original writes it through a
    /// pointer\].
    #[doc(alias = "func_80110818")]
    pub fn rotation(&self) -> Vec3 {
        let mut rotation = Vec3::ZERO;
        vec3::copy(&mut rotation, &self.rotation);
        rotation
    }

    /// F27 \[fixed\]. The position and the rotation \[O6: returned\].
    #[doc(alias = "func_80110848")]
    pub fn pose(&self) -> (Vec3, Vec3) {
        (self.position(), self.rotation())
    }

    /// F27 \[fixed\]. The first-person byte.
    #[doc(alias = "func_80110888")]
    pub fn first_person(&self) -> u8 {
        self.first_person
    }

    /// F27 \[fixed\]. The frozen byte.
    #[doc(alias = "func_80110890")]
    pub fn frozen(&self) -> u8 {
        self.frozen
    }

    /// F27 \[fixed\]. The velocity \[O6: returned\].
    #[doc(alias = "func_8011106C")]
    pub fn velocity(&self) -> Vec3 {
        let mut velocity = Vec3::ZERO;
        vec3::copy(&mut velocity, &self.velocity);
        velocity
    }

    /// F27 \[fixed\]. The position plus the velocity: where the camera is next
    /// frame \[O6: returned\].
    #[doc(alias = "func_80111094")]
    pub fn next_position(&self) -> Vec3 {
        let mut next = Vec3::ZERO;
        vec3::add(&mut next, &self.position, &self.velocity);
        next
    }

    /// F27 \[fixed\]. The velocity that moves the position to `target` in one
    /// step: the vector from the position to `target`.
    #[doc(alias = "func_801110C4")]
    pub fn set_velocity_towards(&mut self, target: &Vec3) {
        vec3::subtract(&mut self.velocity, target, &self.position);
    }

    /// F28 \[fixed\]. The rotation (pitch and yaw, roll 0) of the view from `focus`
    /// to the camera's position \[O6: returned\].
    ///
    /// # Panics
    ///
    /// As [`look_rotation`].
    #[doc(alias = "func_80110A68")]
    pub fn rotation_from(&self, focus: &Vec3) -> Vec3 {
        let mut rotation = Vec3::ZERO;
        look_rotation(&mut rotation, focus, &self.position);
        rotation
    }

    /// F30 \[fixed\]. The distance component's height \[D: K&R, the camera passes
    /// through to [`Distance::height`]\].
    #[doc(alias = "func_80110DA0")]
    pub fn distance_height(&self) -> f32 {
        self.distance.height()
    }

    /// F30 \[fixed\]. The distance component's near flat distance \[D: K&R, as
    /// [`distance_height`](Self::distance_height)\].
    #[doc(alias = "func_80110DC0")]
    pub fn distance_near(&self) -> f32 {
        self.distance.near()
    }

    /// F30 \[fixed\]. The distance component's far flat distance \[D: K&R, as
    /// [`distance_height`](Self::distance_height)\].
    #[doc(alias = "func_80110DE0")]
    pub fn distance_far(&self) -> f32 {
        self.distance.far()
    }
}

/// F31 \[fixed\]. Returns 0. No caller in the game (decomp `dd255b2`); kept for the
/// mapping.
#[doc(alias = "func_8011113C")]
pub fn zero_8011113c() -> i32 {
    0
}

/// F31 \[fixed\]. Returns 0. No caller in the game (decomp `dd255b2`); kept for the
/// mapping.
#[doc(alias = "func_80111144")]
pub fn zero_80111144() -> i32 {
    0
}

/// F31 \[fixed\]. Returns 0. No caller in the game (decomp `dd255b2`); kept for the
/// mapping.
#[doc(alias = "func_8011114C")]
pub fn zero_8011114c() -> i32 {
    0
}

/// F3 \[fixed\]. The update of mode 5: when the avoidance's blocked count has
/// stayed long ([`CameraCollision::blocked_long`]) the escape behind the target
/// ([`escape_behind`], its result unused), then the rotation from the target's
/// focus to the camera's position. \[D: no return value, `$v0` unused by the
/// table's caller.\]
///
/// # Panics
///
/// As [`escape_behind`] and [`DynamicCamera::rotation_from`].
#[doc(alias = "func_80110528")]
pub fn look_at_focus<W: CameraState + CollisionWorld + PlayerWorld>(
    world: &mut W,
    camera: CameraRef,
) {
    if dynamic_of_mut(world, camera).collision.blocked_long() {
        escape_behind(world, camera);
    }
    let dynamic = dynamic_of_mut(world, camera);
    let focus = dynamic.target.focus();
    let rotation = dynamic.rotation_from(&focus);
    dynamic.set_rotation(&rotation);
}

/// F6 \[fixed\]. Freezes or thaws the camera: the byte is stored, the collision's
/// probes are released, and unless the camera is frozen the collision is set up
/// again (new probes). The original tests the caller's whole word where the byte
/// holds its low byte; both callers pass 0 or 1.
#[doc(alias = "func_80110730")]
pub fn set_frozen<W: CameraState + OcclusionWorld>(world: &mut W, camera: CameraRef, frozen: u8) {
    dynamic_of_mut(world, camera).frozen = frozen;
    release_collision(world, camera);
    if frozen != 0 {
        return;
    }
    set_up_collision(world, camera);
}

/// F7 \[fixed\]. The facing of the player the camera follows \[D: K&R, the
/// out-pointer passes through; O6: returned\].
#[doc(alias = "func_801107D0")]
pub fn player_facing<W: PlayerWorld>(world: &mut W, dynamic: &DynamicCamera) -> Vec3 {
    world.player_facing_of(dynamic.player)
}

/// F11 \[fixed\]. The distance from `point` to the player's target sphere (the
/// length of the offset from the sphere's centre less its radius), `None` when the
/// player is not in use, present, drawn and shown in its own view, asked in this
/// order and stopping at the first that fails \[O6: the original writes the distance
/// through a pointer only on success and returns 1, else 0\].
#[doc(alias = "func_80110A9C")]
pub fn distance_to_player<W: PlayerWorld + PartyWorld>(
    world: &mut W,
    dynamic: &DynamicCamera,
    point: &Vec3,
) -> Option<f32> {
    let player = dynamic.player;
    if !world.slot_in_use(player)
        || !world.is_present(player)
        || !world.is_drawn(player)
        || world.model_shown_in_own_view(player) == 0
    {
        return None;
    }
    let (radius, centre) = target_sphere(world, dynamic);
    let mut offset = Vec3::ZERO;
    vec3::subtract(&mut offset, point, &centre);
    Some(vec3::length(&offset) - radius)
}

/// F22 \[fixed\]. Blocks the zoom and C-button input of the player's camera
/// control for this frame ([`PlayerCameraControl::block_input`], on the copy of
/// the player's control block that the world lends and takes back, D-4b-8)
/// \[D: K&R, the camera passes through to [`DynamicCamera::player`]\].
///
/// [`PlayerCameraControl::block_input`]: super::player_control::PlayerCameraControl::block_input
#[doc(alias = "func_80111310")]
pub fn notify_player_record<W: CameraState + PlayerWorld>(world: &mut W, camera: CameraRef) {
    let player = dynamic_of(world, camera).player();
    let (_, mut control) = world.player_camera_blocks(player);
    control.block_input();
    world.store_player_camera_control(player, control);
}

/// F19 \[fixed\]. The target mode's point and blend words, in mode 20 (the
/// target leaf's entry points 5 and 4); `false` in the other modes.
#[doc(alias = "func_801110EC")]
pub fn set_target_words<W: CameraState + CameraWorld>(
    world: &mut W,
    camera: CameraRef,
    point: &Vec3,
    blend: f32,
) -> bool {
    if dynamic_of(world, camera).mode != DynamicMode::TARGET {
        return false;
    }
    world.set_target_mode_words(camera, point, blend);
    true
}

// =================================================================== the spring's moves and the follows

impl Spring {
    /// F34 \[fixed\]. The frame's start position (the original asks the camera for
    /// its position).
    #[doc(alias = "func_80111A98")]
    pub fn remember_start(&mut self, position: &Vec3) {
        vec3::copy(&mut self.start_position, position);
    }

    /// F34 \[fixed\]. The frame's target.
    #[doc(alias = "func_80111ABC")]
    pub fn remember_target(&mut self, target: &Vec3) {
        vec3::copy(&mut self.target, target);
    }

    /// F35 \[fixed\]. Moves `position` towards `target`: the offset on each axis
    /// is wrapped to a turn's half ([`normalize_degrees_signed`]), the step on
    /// each axis is the axis' speed (the limits at +0x08 and +0x0C for x and y,
    /// `speed_z` for z) times `delta` times the offset's share of its length, and
    /// no longer than the offset ([`smaller_magnitude`]). Nothing moves when the
    /// offset is zero. `delta` is the frame's time (the original asks the clock).
    ///
    /// # Panics
    ///
    /// As [`normalize_degrees_signed`].
    #[doc(alias = "func_80111410")]
    pub fn approach_linearly(&self, target: &Vec3, position: &mut Vec3, speed_z: f32, delta: f32) {
        let offset = Vec3 {
            x: normalize_degrees_signed(target.x - position.x),
            y: normalize_degrees_signed(target.y - position.y),
            z: normalize_degrees_signed(target.z - position.z),
        };
        let distance = vec3::length(&offset);
        if distance != 0.0 {
            let inverse = 1.0 / distance;
            let step = Vec3 {
                x: smaller_magnitude((self.limits[2] * delta) * (offset.x * inverse), offset.x),
                y: smaller_magnitude((self.limits[3] * delta) * (offset.y * inverse), offset.y),
                z: smaller_magnitude((speed_z * delta) * (offset.z * inverse), offset.z),
            };
            vec3::add_assign(position, &step);
        }
    }
}

/// The distance within which the spring's position is the target (the integration
/// restarts from rest there) and within which the target counts as resting.
const SPRING_REST_DISTANCE: f32 = 0.01;

/// The length of one step of the spring's integration, a three-hundredth of a
/// second, and how many steps a frame has per retrace.
const SPRING_STEP_SECONDS: f32 = 0.0033333334;
const SPRING_STEPS_PER_FRAME: i32 = 5;

/// The two planes of the spring's integration while its target rests: the side
/// plane (the normalised cross product of the direction from the target to the
/// anchor and the up axis) and the front plane (that direction); each stops the
/// motion once, when a step crosses it.
struct RestPlanes {
    side: Vec3,
    side_distance: f32,
    side_active: bool,
    front: Vec3,
    front_distance: f32,
    front_active: bool,
}

impl RestPlanes {
    /// The planes through `target`, facing `anchor`: the front direction is the
    /// one from the target to the anchor ((1, 0, 0) when they coincide).
    fn new(target: &Vec3, anchor: &Vec3) -> Self {
        let mut front = Vec3::ZERO;
        vec3::subtract(&mut front, anchor, target);
        if vec3::is_zero(&front) {
            vec3::set(&mut front, 1.0, 0.0, 0.0);
        }
        let mut up = Vec3::ZERO;
        vec3::set(&mut up, 0.0, 1.0, 0.0);
        let mut side = Vec3::ZERO;
        vec3::cross(&mut side, &front, &up);
        vec3::normalize(&mut side);
        let side_distance = vec3::dot(&side, target);
        vec3::normalize(&mut front);
        let front_distance = vec3::dot(&front, target);
        RestPlanes {
            side,
            side_distance,
            side_active: true,
            front,
            front_distance,
            front_active: true,
        }
    }
}

/// One step of the spring's integration (a three-hundredth of a second): the
/// acceleration from the displacement to `target` and the velocity, the velocity
/// advanced, the position moved by the mean of the two velocities. While a plane
/// of `planes` is active and the step crosses it the step is cut at the crossing,
/// the plane becomes inactive and the new velocity loses its component along
/// the plane's normal; the front plane removes the component along the side
/// normal (category G, DEVIATIONS: the original's `func_80111680` multiplies by
/// the side normal there).
fn spring_substep(
    target: &Vec3,
    position: &mut Vec3,
    velocity: &mut Vec3,
    stiffness: f32,
    damping: f32,
    planes: &mut Option<RestPlanes>,
) {
    let mut displacement = Vec3::ZERO;
    vec3::subtract(&mut displacement, target, position);
    vec3::scale_assign(&mut displacement, stiffness);
    let mut acceleration = Vec3::ZERO;
    vec3::subtract(&mut acceleration, &displacement, velocity);
    vec3::scale_assign(&mut acceleration, damping);
    let mut old_velocity = Vec3::ZERO;
    vec3::copy(&mut old_velocity, velocity);
    let mut new_velocity = Vec3::ZERO;
    vec3::copy(&mut new_velocity, &old_velocity);
    vec3::add_assign_scaled(&mut new_velocity, &acceleration, SPRING_STEP_SECONDS);
    let mut old_position = Vec3::ZERO;
    vec3::copy(&mut old_position, position);
    let mut step = Vec3::ZERO;
    vec3::add(&mut step, &old_velocity, &new_velocity);
    vec3::scale_assign(&mut step, 0.5 * SPRING_STEP_SECONDS);
    if let Some(planes) = planes.as_mut().filter(|p| p.side_active || p.front_active) {
        let mut new_position = Vec3::ZERO;
        vec3::add(&mut new_position, &old_position, &step);
        let side_hit = if planes.side_active {
            segment_plane_crossing(&planes.side, planes.side_distance, position, &new_position)
        } else {
            None
        };
        if let Some(fraction) = side_hit {
            vec3::scale_assign(&mut step, fraction);
            planes.side_active = false;
            let along = -vec3::dot(&new_velocity, &planes.side);
            vec3::add_assign_scaled(&mut new_velocity, &planes.side, along);
        } else if planes.front_active
            && let Some(fraction) = segment_plane_crossing(
                &planes.front,
                planes.front_distance,
                position,
                &new_position,
            )
        {
            vec3::scale_assign(&mut step, fraction);
            planes.front_active = false;
            let along = -vec3::dot(&new_velocity, &planes.side);
            vec3::add_assign_scaled(&mut new_velocity, &planes.front, along);
        }
    }
    let mut new_position = Vec3::ZERO;
    vec3::add(&mut new_position, &old_position, &step);
    vec3::copy(position, &new_position);
    vec3::copy(velocity, &new_velocity);
}

/// F39 \[fixed\]. The spring's integration of one frame: the position is `target`
/// and the velocity is cleared when it is within 0.01 of it; when `target` is
/// within 0.01 of where it was last frame (`last_target`) it rests, and the side
/// and front planes are set up through it (facing `anchor`, the player's
/// target sphere's centre); then `5 × frames` steps of a three-hundredth of a
/// second; last the target is remembered. `frames` is the
/// frame time's retraces (the original asks the clock). The original also sums
/// the velocity's change and the steps' lengths into two locals that it never
/// reads; the port leaves them out.
#[doc(alias = "func_80111680")]
#[allow(clippy::too_many_arguments)]
pub fn spring_step(
    target: &Vec3,
    position: &mut Vec3,
    anchor: &Vec3,
    velocity: &mut Vec3,
    stiffness: f32,
    damping: f32,
    last_target: &mut Vec3,
    frames: u32,
) {
    if vec3::distance(target, position) < SPRING_REST_DISTANCE {
        vec3::copy(position, target);
        vec3::clear(velocity);
    }
    let mut planes = None;
    if vec3::distance(target, last_target) < SPRING_REST_DISTANCE {
        planes = Some(RestPlanes::new(target, anchor));
    }
    let steps = (frames as i32).wrapping_mul(SPRING_STEPS_PER_FRAME);
    for _ in 0..steps {
        spring_substep(target, position, velocity, stiffness, damping, &mut planes);
    }
    vec3::copy(last_target, target);
}

/// F25 \[fixed\]. Moves `position` towards `target` by the camera's spring
/// ([`spring_step`]): the anchor of the planes is the player's target sphere's
/// centre, the frame is the clock's retraces.
#[doc(alias = "func_80111A38")]
pub fn spring_towards<W: CameraState + PlayerWorld + EngineWorld>(
    world: &mut W,
    camera: CameraRef,
    target: &Vec3,
    position: &mut Vec3,
) {
    let player = dynamic_of(world, camera).player();
    let (_, centre) = player_target_sphere(world, player);
    let frames = world.frame_time().vi_frames();
    let spring = &mut dynamic_of_mut(world, camera).spring;
    spring_step(
        target,
        position,
        &centre,
        &mut spring.velocity,
        spring.stiffness,
        spring.damping,
        &mut spring.last_target,
        frames,
    );
}

/// Whether the camera `owner` updates now (the byte at its controller's
/// `updating_now`).
fn owner_updates_now<W: CameraState>(world: &W, owner: CameraRef) -> bool {
    world.cameras().views.slots[usize::from(owner.0)]
        .camera
        .as_ref()
        .expect("camera without a controller")
        .is_updating_now()
}

/// F26 \[fixed\]. The follow of a frame without the collision's move: while the
/// camera's owner updates now the spring's velocity is cleared and the camera is
/// placed directly at `target` stopped at the walls ([`place_directly`]; the
/// original stops the caller's own vector, which no caller reads again); else
/// the frame's start and target are remembered and the camera is moved towards
/// `target` by the spring ([`spring_towards`]).
///
/// # Panics
///
/// "camera without a controller" for an owner's slot without a camera, and as
/// [`target_sphere`].
#[doc(alias = "func_80111AE0")]
pub fn follow<W: CameraState + PlayerWorld + EngineWorld + CollisionWorld>(
    world: &mut W,
    camera: CameraRef,
    target: &Vec3,
) {
    let dynamic = dynamic_of(world, camera);
    let (owner, mut position) = (dynamic.owner(), dynamic.position());
    if owner_updates_now(world, owner) {
        vec3::clear(&mut dynamic_of_mut(world, camera).spring.velocity);
        let mut placed = *target;
        place_directly(world, &position, &mut placed);
        dynamic_of_mut(world, camera).set_position(&placed);
        return;
    }
    let dynamic = dynamic_of_mut(world, camera);
    let start = dynamic.position();
    dynamic.spring.remember_start(&start);
    dynamic.spring.remember_target(target);
    spring_towards(world, camera, target, &mut position);
    dynamic_of_mut(world, camera).set_position(&position);
}

/// F38 \[fixed\]. The overshoot check after the move: the position after the move is
/// remembered; when the direction of the move from the frame's start is opposite
/// to the direction to the frame's target (a negative dot product of the two
/// unit directions), or the last frame's product was negative, the position goes
/// back to the frame's start; the product is stored.
#[doc(alias = "func_80111C04")]
pub fn check_overshoot(dynamic: &mut DynamicCamera) {
    dynamic.spring.moved_position = dynamic.position();
    let spring = dynamic.spring;
    let mut wanted = Vec3::ZERO;
    let mut moved = Vec3::ZERO;
    vec3::subtract(&mut wanted, &spring.target, &spring.start_position);
    vec3::subtract(&mut moved, &spring.moved_position, &spring.start_position);
    vec3::normalize(&mut wanted);
    vec3::normalize(&mut moved);
    let dot = vec3::dot(&wanted, &moved);
    if dot < 0.0 || spring.last_dot < 0.0 {
        dynamic.set_position(&spring.start_position);
    }
    dynamic.spring.last_dot = dot;
}

/// F26 \[fixed\]. The follow of a frame with the collision's move: as [`follow`],
/// the spring's move and then the velocity added to the position, the position
/// stored and the move through the walls ([`resolve_frame`]); when the collision
/// moved the camera the overshoot is checked ([`check_overshoot`]) and the result
/// is `true`.
///
/// # Panics
///
/// As [`follow`] and [`resolve_frame`].
#[doc(alias = "func_80111CC8")]
pub fn follow_with_collision<
    W: CameraState + PlayerWorld + EngineWorld + CollisionWorld + GeometryWorld,
>(
    world: &mut W,
    camera: CameraRef,
    target: &Vec3,
) -> bool {
    let dynamic = dynamic_of(world, camera);
    let (owner, mut position) = (dynamic.owner(), dynamic.position());
    if owner_updates_now(world, owner) {
        vec3::clear(&mut dynamic_of_mut(world, camera).spring.velocity);
        let mut placed = *target;
        place_directly(world, &position, &mut placed);
        dynamic_of_mut(world, camera).set_position(&placed);
        return false;
    }
    let dynamic = dynamic_of_mut(world, camera);
    let start = dynamic.position();
    dynamic.spring.remember_start(&start);
    dynamic.spring.remember_target(target);
    spring_towards(world, camera, target, &mut position);
    let dynamic = dynamic_of_mut(world, camera);
    let velocity = dynamic.velocity();
    vec3::add_assign(&mut position, &velocity);
    dynamic.set_position(&position);
    if resolve_frame(world, camera) {
        check_overshoot(dynamic_of_mut(world, camera));
        return true;
    }
    false
}

/// F26 \[fixed\]. The follow of a frame on the flat profile with the collision's
/// move: as [`follow_with_collision`], with the flat approach and the height's
/// spring ([`approach_flat_and_height`]) in place of the spring's integration;
/// while the owner updates now the flat speed is cleared (not the velocity).
/// \[C8: the spring is read from a copy and its flat speed and height velocity
/// are written after the approach; nothing else is written between.\]
///
/// # Panics
///
/// As [`follow_with_collision`].
#[doc(alias = "func_80111FD4")]
pub fn follow_flat_with_collision<W: CameraState + EngineWorld + CollisionWorld + GeometryWorld>(
    world: &mut W,
    camera: CameraRef,
    target: &Vec3,
) -> bool {
    let dynamic = dynamic_of(world, camera);
    let (owner, mut position) = (dynamic.owner(), dynamic.position());
    if owner_updates_now(world, owner) {
        dynamic_of_mut(world, camera).spring.speed = 0.0;
        let mut placed = *target;
        place_directly(world, &position, &mut placed);
        dynamic_of_mut(world, camera).set_position(&placed);
        return false;
    }
    let delta = world.frame_time().delta();
    let dynamic = dynamic_of_mut(world, camera);
    let start = dynamic.position();
    dynamic.spring.remember_start(&start);
    dynamic.spring.remember_target(target);
    let spring = dynamic.spring;
    let (mut speed, mut height_velocity) = (spring.speed, spring.height_velocity);
    approach_flat_and_height(
        &spring,
        target,
        &mut position,
        &mut speed,
        &mut height_velocity,
        delta,
    );
    dynamic.spring.speed = speed;
    dynamic.spring.height_velocity = height_velocity;
    let velocity = dynamic.velocity();
    vec3::add_assign(&mut position, &velocity);
    dynamic.set_position(&position);
    if resolve_frame(world, camera) {
        check_overshoot(dynamic_of_mut(world, camera));
        return true;
    }
    false
}

#[cfg(test)]
impl DynamicCamera {
    /// A dynamic camera of a player with every other field at its default, for
    /// the unit tests of the camera's modules.
    pub(super) fn for_tests(owner: CameraRef, player: PlayerSlot) -> Self {
        DynamicCamera {
            owner,
            player,
            mode: DynamicMode::NONE,
            active: 0,
            first_person: 0,
            frozen: 0,
            position: Vec3::ZERO,
            rotation: Vec3::ZERO,
            velocity: Vec3::ZERO,
            first_person_view: FirstPersonView::default(),
            sway: Sway::default(),
            c_button: CButtonTurn::default(),
            climb: ReservedWord::default(),
            die: DeathCamera::default(),
            distance: Distance::default(),
            dive: DiveCamera::default(),
            dolly: DollyCamera::default(),
            fixed_position: FixedPositionCamera::default(),
            fly: ReservedWord::default(),
            collision: CameraCollision::default(),
            jig: JigCamera::default(),
            target: Target::default(),
            spring: Spring::default(),
            pan: PanCamera::default(),
            pitch: Pitch::default(),
            pivot: ReservedWord::default(),
            spline: SplineCamera::default(),
            spiral: SpiralCamera::default(),
            roll: Roll::default(),
            string: StringCamera::default(),
            swim: ReservedWord::default(),
            target_mode: TargetModeCamera::default(),
            waypoint: WaypointList::default(),
            yaw: Yaw::default(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_dynamic_modes_have_the_rows_of_the_mode_table() {
        assert_eq!(DynamicMode::COUNT, 27);
        let rows = [
            (DynamicMode::NONE, 0),
            (DynamicMode::SWIM, 2),
            (DynamicMode::FLY, 3),
            (DynamicMode::DIVE, 4),
            (DynamicMode::LOOK_AT_FOCUS, 5),
            (DynamicMode::FIXED_POSITION, 6),
            (DynamicMode::PAN, 8),
            (DynamicMode::DIE, 10),
            (DynamicMode::CLIMB, 12),
            (DynamicMode::DOLLY, 13),
            (DynamicMode::SPLINE, 14),
            (DynamicMode::STRING, 17),
            (DynamicMode::SPIRAL, 18),
            (DynamicMode::PIVOT, 19),
            (DynamicMode::TARGET, 20),
            (DynamicMode::LEDGE, 21),
            (DynamicMode::BEE, 22),
            (DynamicMode::GLIDE, 23),
            (DynamicMode::SUB, 24),
            (DynamicMode::SUCK, 25),
            (DynamicMode::KAZOOIE_TORPEDO, 26),
        ];
        for (mode, row) in rows {
            assert_eq!(mode, DynamicMode(row));
        }
    }

    fn camera() -> DynamicCamera {
        DynamicCamera {
            owner: CameraRef(2),
            player: PlayerSlot(3),
            mode: DynamicMode(12),
            active: 0,
            first_person: 0,
            frozen: 0,
            position: Vec3::ZERO,
            rotation: Vec3::ZERO,
            velocity: Vec3::ZERO,
            first_person_view: FirstPersonView::default(),
            sway: Sway::default(),
            c_button: CButtonTurn::default(),
            climb: ReservedWord::default(),
            die: DeathCamera::default(),
            distance: Distance::default(),
            dive: DiveCamera::default(),
            dolly: DollyCamera::default(),
            fixed_position: FixedPositionCamera::default(),
            fly: ReservedWord::default(),
            collision: CameraCollision::default(),
            jig: JigCamera::default(),
            target: Target::default(),
            spring: Spring::default(),
            pan: PanCamera::default(),
            pitch: Pitch::default(),
            pivot: ReservedWord::default(),
            spline: SplineCamera::default(),
            spiral: SpiralCamera::default(),
            roll: Roll::default(),
            string: StringCamera::default(),
            swim: ReservedWord::default(),
            target_mode: TargetModeCamera::default(),
            waypoint: WaypointList::default(),
            yaw: Yaw::default(),
        }
    }

    fn point(x: f32, y: f32, z: f32) -> Vec3 {
        Vec3 { x, y, z }
    }

    #[test]
    fn a_new_dynamic_camera_is_the_zeroed_block_with_its_owner_and_player() {
        let camera = DynamicCamera::new(CameraRef(1), PlayerSlot(2));
        assert_eq!((camera.owner, camera.player), (CameraRef(1), PlayerSlot(2)));
        assert_eq!(camera.mode, DynamicMode::NONE);
        assert_eq!(
            (camera.active, camera.first_person, camera.frozen),
            (0, 0, 0)
        );
        assert_eq!(camera.position, Vec3::ZERO);
        assert_eq!(camera.waypoint.count, 0);
        assert_eq!(camera.yaw, Yaw::default());
    }

    #[test]
    fn every_row_of_the_table_has_its_index() {
        for row in 0..DynamicMode::COUNT {
            assert_eq!(DynamicMode(row as i32).row(), row);
        }
    }

    #[test]
    #[should_panic(expected = "dynamic camera mode out of range")]
    fn a_mode_past_the_table_has_no_row() {
        DynamicMode(27).row();
    }

    #[test]
    #[should_panic(expected = "dynamic camera mode out of range")]
    fn a_negative_mode_has_no_row() {
        DynamicMode(-1).row();
    }

    #[test]
    fn the_header_is_read_and_written_by_its_accessors() {
        let mut camera = camera();
        assert_eq!(camera.mode(), DynamicMode(12));
        assert_eq!(camera.player(), PlayerSlot(3));
        assert_eq!(camera.owner(), CameraRef(2));
        camera.set_active(7);
        assert_eq!(camera.active, 7);
        camera.set_position(&point(1.0, 2.0, 3.0));
        camera.set_rotation(&point(4.0, 5.0, 6.0));
        assert_eq!(camera.position(), point(1.0, 2.0, 3.0));
        assert_eq!(camera.rotation, point(4.0, 5.0, 6.0));
        assert_eq!(camera.velocity, Vec3::ZERO);
    }

    #[test]
    fn the_copy_takes_the_components_of_the_source_and_keeps_the_header() {
        let mut target = camera();
        let mut source = camera();
        source.owner = CameraRef(5);
        source.player = PlayerSlot(6);
        source.mode = DynamicMode(20);
        source.position = point(1.0, 2.0, 3.0);
        source.sway.scale = 9.0;
        source.c_button.held = [3, 4];
        source.distance.near = 11.0;
        source.collision.streak = [1, 2, 3, 4];
        source.collision.probe = [9, 8, 7, 6];
        source.target.held = point(4.0, 5.0, 6.0);
        source.spring.stiffness = 12.0;
        source.pitch.high = 13.0;
        source.roll.factor = 14.0;
        source.yaw.duration = 15.0;
        target.copy_components_from(&source);
        assert_eq!(target.sway.scale, 9.0);
        assert_eq!(target.c_button.held, [3, 4]);
        assert_eq!(target.distance.near, 11.0);
        assert_eq!(target.collision.streak, [1, 2, 3, 4]);
        assert_eq!(target.collision.probe, [9, 8, 7, 6]);
        assert_eq!(target.target.held, point(4.0, 5.0, 6.0));
        assert_eq!(target.spring.stiffness, 12.0);
        assert_eq!(target.pitch.high, 13.0);
        assert_eq!(target.roll.factor, 14.0);
        assert_eq!(target.yaw.duration, 15.0);
        // The header is the target's own.
        assert_eq!(target.owner, CameraRef(2));
        assert_eq!(target.player, PlayerSlot(3));
        assert_eq!(target.mode, DynamicMode(12));
        assert_eq!(target.position, Vec3::ZERO);
    }

    #[test]
    fn the_distances_frame_range_grows_from_the_camera_to_the_focus() {
        use crate::subsystems::camera::components::update_distance;
        let mut camera = camera();
        camera.distance.min = 500.0;
        camera.distance.max = 900.0;
        camera.target.focus = point(0.0, 0.0, 0.0);
        // Below the range's minimum, the camera nearer than it: the distance.
        camera.distance.current_min = 100.0;
        camera.position = point(0.0, 0.0, 300.0);
        update_distance(&mut camera);
        assert_eq!(camera.distance.current_min, 300.0);
        assert_eq!(camera.distance.current_max, 900.0);
        // The camera nearer than the frame's minimum: it stays.
        camera.distance.current_min = 400.0;
        camera.position = point(0.0, 0.0, 300.0);
        update_distance(&mut camera);
        assert_eq!(camera.distance.current_min, 400.0);
        // The camera further than the range's minimum: the range's.
        camera.distance.current_min = 100.0;
        camera.position = point(0.0, 0.0, 700.0);
        update_distance(&mut camera);
        assert_eq!(camera.distance.current_min, 500.0);
        // At or above the range's minimum already: the range's.
        camera.distance.current_min = 600.0;
        camera.position = point(0.0, 0.0, 100.0);
        update_distance(&mut camera);
        assert_eq!(camera.distance.current_min, 500.0);
    }

    #[test]
    fn the_spring_clears_its_four_vectors_only() {
        let mut spring = Spring {
            unknown_10: point(1.0, 1.0, 1.0),
            velocity: point(2.0, 2.0, 2.0),
            last_target: point(3.0, 3.0, 3.0),
            unknown_44: point(4.0, 4.0, 4.0),
            moved_position: point(5.0, 5.0, 5.0),
            target: point(6.0, 6.0, 6.0),
            ..Spring::default()
        };
        spring.clear_vectors();
        assert_eq!(spring.unknown_10, Vec3::ZERO);
        assert_eq!(spring.velocity, Vec3::ZERO);
        assert_eq!(spring.last_target, Vec3::ZERO);
        assert_eq!(spring.unknown_44, Vec3::ZERO);
        assert_eq!(spring.moved_position, point(5.0, 5.0, 5.0));
        assert_eq!(spring.target, point(6.0, 6.0, 6.0));
        spring.set_limits([10.0, 10.0, 120.0, 120.0]);
        assert_eq!(spring.limits, [10.0, 10.0, 120.0, 120.0]);
    }

    fn approach(target: Vec3, mut position: Vec3, mut speed: f32) -> (Vec3, f32) {
        let spring = Spring {
            profile: [75.0, 1000.0, -560.0],
            ..Spring::default()
        };
        spring.approach_by_profile(&target, &mut position, &mut speed, 1.0 / 60.0);
        (position, speed)
    }

    #[test]
    fn the_approach_stops_within_a_hundredth_of_the_target() {
        let (position, speed) = approach(point(0.005, 0.0, 0.0), Vec3::ZERO, 12.0);
        assert_eq!((position, speed), (Vec3::ZERO, 0.0));
        let (position, speed) = approach(point(0.01, 0.0, 0.0), Vec3::ZERO, 12.0);
        assert_eq!(
            (position, speed),
            (Vec3::ZERO, 0.0),
            "exactly 0.01 stops too"
        );
    }

    #[test]
    fn the_approach_moves_along_the_line_to_the_target() {
        let (position, speed) = approach(point(0.0, 0.0, 100.0), Vec3::ZERO, 0.0);
        assert_eq!((position.x, position.y), (0.0, 0.0));
        assert!(position.z > 0.0 && position.z < 100.0);
        assert!(speed > 0.0);
    }

    #[test]
    fn the_approach_ends_on_the_target_and_stops() {
        // A distance of 0.02 is passed in one step at a speed of 75: the step
        // is cut to the distance and the speed cleared.
        let (position, speed) = approach(point(0.0, 0.02, 0.0), Vec3::ZERO, 75.0);
        assert_eq!(position, point(0.0, 0.02, 0.0));
        assert_eq!(speed, 0.0);
    }

    #[test]
    fn the_header_getters_return_the_header_words() {
        let mut dynamic = camera();
        dynamic.first_person = 7;
        dynamic.frozen = 9;
        dynamic.active = 2;
        dynamic.position = point(1.0, 2.0, 3.0);
        dynamic.rotation = point(4.0, 5.0, 6.0);
        dynamic.velocity = point(0.5, 0.25, -1.0);
        assert_eq!(dynamic.first_person(), 7);
        assert_eq!(dynamic.frozen(), 9);
        assert!(dynamic.is_active());
        dynamic.set_active(0);
        assert!(!dynamic.is_active());
        dynamic.set_first_person(0);
        assert_eq!(dynamic.first_person(), 0);
        assert_eq!(dynamic.rotation(), point(4.0, 5.0, 6.0));
        assert_eq!(dynamic.pose(), (point(1.0, 2.0, 3.0), point(4.0, 5.0, 6.0)));
        assert_eq!(dynamic.velocity(), point(0.5, 0.25, -1.0));
        assert_eq!(dynamic.next_position(), point(1.5, 2.25, 2.0));
    }

    #[test]
    fn the_velocity_towards_a_target_is_the_vector_to_it() {
        let mut dynamic = camera();
        dynamic.position = point(1.0, 2.0, 3.0);
        dynamic.set_velocity_towards(&point(4.0, 2.0, 0.0));
        assert_eq!(dynamic.velocity, point(3.0, 0.0, -3.0));
        assert_eq!(dynamic.position, point(1.0, 2.0, 3.0));
    }

    #[test]
    fn the_distance_forwards_read_the_distance_component() {
        let mut dynamic = camera();
        dynamic.distance.set(100.0, 200.0, 30.0);
        assert_eq!(dynamic.distance_near(), dynamic.distance.near());
        assert_eq!(dynamic.distance_far(), dynamic.distance.far());
        assert_eq!(dynamic.distance_height(), dynamic.distance.height());
        assert_ne!(dynamic.distance_near(), dynamic.distance_far());
    }

    #[test]
    fn the_three_zeros_are_zero() {
        assert_eq!(zero_8011113c(), 0);
        assert_eq!(zero_80111144(), 0);
        assert_eq!(zero_8011114c(), 0);
    }

    #[test]
    fn the_rotation_from_a_focus_looks_from_the_focus_to_the_camera() {
        let mut dynamic = camera();
        dynamic.position = point(0.0, 0.0, 100.0);
        let rotation = dynamic.rotation_from(&point(0.0, 0.0, 0.0));
        assert_eq!(rotation.z, 0.0);
        let mut expected = Vec3::ZERO;
        look_rotation(&mut expected, &point(0.0, 0.0, 0.0), &dynamic.position);
        assert_eq!(rotation, expected);
    }

    #[test]
    fn the_spring_remembers_the_start_and_the_target() {
        let mut spring = Spring::default();
        spring.remember_start(&point(1.0, 2.0, 3.0));
        spring.remember_target(&point(4.0, 5.0, 6.0));
        assert_eq!(spring.start_position, point(1.0, 2.0, 3.0));
        assert_eq!(spring.target, point(4.0, 5.0, 6.0));
        assert_eq!(spring.moved_position, Vec3::ZERO);
    }

    #[test]
    fn the_linear_approach_moves_each_axis_at_its_own_speed_and_not_past_the_target() {
        let spring = Spring {
            limits: [0.0, 0.0, 30.0, 60.0],
            ..Spring::default()
        };
        // One second at the speeds 30, 60 and 90 towards (3, 4, 12): the steps
        // would be far beyond each offset, so every axis arrives.
        let mut position = point(0.0, 0.0, 0.0);
        spring.approach_linearly(&point(3.0, 4.0, 12.0), &mut position, 90.0, 1.0);
        assert_eq!(position, point(3.0, 4.0, 12.0));
        // A tenth of a second: each step is its speed times the tenth times the
        // offset's share of the length (13).
        let mut position = point(0.0, 0.0, 0.0);
        spring.approach_linearly(&point(3.0, 4.0, 12.0), &mut position, 90.0, 0.1);
        assert_eq!(position.x, (30.0 * 0.1) * (3.0 * (1.0 / 13.0)));
        assert_eq!(position.y, (60.0 * 0.1) * (4.0 * (1.0 / 13.0)));
        assert_eq!(position.z, (90.0 * 0.1) * (12.0 * (1.0 / 13.0)));
        // Nothing moves for a zero offset.
        let mut position = point(1.0, 2.0, 3.0);
        spring.approach_linearly(&point(1.0, 2.0, 3.0), &mut position, 90.0, 0.1);
        assert_eq!(position, point(1.0, 2.0, 3.0));
    }

    #[test]
    fn the_linear_approach_wraps_the_offset_to_half_a_turn() {
        let spring = Spring {
            limits: [0.0, 0.0, 1.0, 1.0],
            ..Spring::default()
        };
        // 350 degrees away is 10 the other way round.
        let mut position = point(0.0, 0.0, 0.0);
        spring.approach_linearly(&point(350.0, 0.0, 0.0), &mut position, 1.0, 1000.0);
        assert_eq!(position.x, -10.0);
    }

    #[test]
    fn the_spring_step_at_rest_on_the_target_stays_there() {
        let target = point(10.0, 20.0, 30.0);
        let mut position = point(10.0, 20.0, 30.005);
        let mut velocity = point(5.0, 5.0, 5.0);
        let mut last_target = point(10.0, 20.0, 30.0);
        spring_step(
            &target,
            &mut position,
            &point(0.0, 0.0, 0.0),
            &mut velocity,
            1.4,
            14.0,
            &mut last_target,
            2,
        );
        // The position was within 0.01: it is the target and the velocity 0, and
        // every step of the integration from rest stays on the target.
        assert_eq!(position, target);
        assert_eq!(velocity, Vec3::ZERO);
        assert_eq!(last_target, target);
    }

    #[test]
    fn the_spring_step_without_frames_only_snaps_and_remembers() {
        let target = point(1.0, 2.0, 3.0);
        let mut position = point(100.0, 0.0, 0.0);
        let mut velocity = point(1.0, 1.0, 1.0);
        let mut last_target = Vec3::ZERO;
        spring_step(
            &target,
            &mut position,
            &Vec3::ZERO,
            &mut velocity,
            1.4,
            14.0,
            &mut last_target,
            0,
        );
        assert_eq!(position, point(100.0, 0.0, 0.0));
        assert_eq!(velocity, point(1.0, 1.0, 1.0));
        assert_eq!(last_target, target);
    }

    #[test]
    fn the_spring_step_approaches_the_target_and_moves_the_velocity_to_it() {
        let target = point(100.0, 0.0, 0.0);
        let mut position = Vec3::ZERO;
        let mut velocity = Vec3::ZERO;
        let mut last_target = point(0.0, 500.0, 0.0);
        spring_step(
            &target,
            &mut position,
            &Vec3::ZERO,
            &mut velocity,
            1.4,
            14.0,
            &mut last_target,
            1,
        );
        assert!(position.x > 0.0 && position.x < 100.0);
        assert!(velocity.x > 0.0);
        assert_eq!((position.y, position.z), (0.0, 0.0));
        assert_eq!(last_target, target);
    }

    #[test]
    fn a_resting_spring_is_stopped_by_the_side_plane_once() {
        // The target rests; the camera comes from the side of the plane through
        // the target (the plane's normal is the anchor's side) fast enough to cross
        // it: the step is cut at the plane and the velocity loses its component
        // along the normal (here the x axis: the anchor is along z, the up axis y,
        // so the side is z x ... the cross of (0, 0, 1) and (0, 1, 0) is (-1, 0, 0)).
        let target = Vec3::ZERO;
        let anchor = point(0.0, 0.0, 10.0);
        let mut position = point(-1.0, 0.0, 5.0);
        let mut velocity = point(4000.0, 0.0, 0.0);
        let mut last_target = Vec3::ZERO;
        spring_step(
            &target,
            &mut position,
            &anchor,
            &mut velocity,
            1.0,
            0.0,
            &mut last_target,
            1,
        );
        // Without the plane the camera would have run past x = 0 by a lot.
        assert!(position.x.abs() < 1.0e-4, "{position:?}");
        assert!(velocity.x.abs() < 1.0e-3, "{velocity:?}");
    }

    #[test]
    fn a_target_at_exactly_a_hundredth_does_not_snap_the_position() {
        let target = point(0.01, 0.0, 0.0);
        let mut position = Vec3::ZERO;
        assert_eq!(vec3::distance(&target, &position), SPRING_REST_DISTANCE);
        let mut velocity = point(1.0, 1.0, 1.0);
        let mut last_target = point(100.0, 0.0, 0.0);
        spring_step(
            &target,
            &mut position,
            &Vec3::ZERO,
            &mut velocity,
            1.0,
            1.0,
            &mut last_target,
            0,
        );
        assert_eq!(position, Vec3::ZERO);
        assert_eq!(velocity, point(1.0, 1.0, 1.0));
    }

    #[test]
    fn a_target_exactly_a_hundredth_from_the_last_one_does_not_rest() {
        // The same crossing as in the test of the side plane, with the last target
        // exactly 0.01 away: no planes, the velocity keeps its component.
        let target = Vec3::ZERO;
        let mut last_target = point(0.01, 0.0, 0.0);
        assert_eq!(vec3::distance(&target, &last_target), SPRING_REST_DISTANCE);
        let mut position = point(-1.0, 0.0, 5.0);
        let mut velocity = point(4000.0, 0.0, 0.0);
        spring_step(
            &target,
            &mut position,
            &point(0.0, 0.0, 10.0),
            &mut velocity,
            1.0,
            0.0,
            &mut last_target,
            1,
        );
        assert_eq!(velocity.x, 4000.0);
    }

    #[test]
    fn a_resting_spring_with_the_anchor_on_the_target_faces_along_x() {
        // The front direction is (1, 0, 0), so the side plane is z = 0: a camera
        // moving in z through it is stopped; the other default direction would
        // make the plane x = 0, which the camera does not cross.
        let target = Vec3::ZERO;
        let mut last_target = Vec3::ZERO;
        let mut position = point(0.5, 0.0, -1.0);
        let mut velocity = point(0.0, 0.0, 4000.0);
        spring_step(
            &target,
            &mut position,
            &Vec3::ZERO,
            &mut velocity,
            1.0,
            0.0,
            &mut last_target,
            1,
        );
        assert_eq!(velocity.z, 0.0);
    }

    fn overshoot(start: Vec3, target: Vec3, moved: Vec3, last_dot: f32) -> DynamicCamera {
        let mut dynamic = camera();
        dynamic.position = moved;
        dynamic.spring.start_position = start;
        dynamic.spring.target = target;
        dynamic.spring.last_dot = last_dot;
        check_overshoot(&mut dynamic);
        dynamic
    }

    #[test]
    fn the_overshoot_check_puts_the_camera_back_only_for_a_negative_product() {
        let start = Vec3::ZERO;
        let target = point(1.0, 0.0, 0.0);
        // Moving away: the product is -1, the camera goes back to the start.
        let back = overshoot(start, target, point(-1.0, 0.0, 0.0), 1.0);
        assert_eq!(back.position, start);
        assert_eq!(back.spring.last_dot, -1.0);
        assert_eq!(back.spring.moved_position, point(-1.0, 0.0, 0.0));
        // Perpendicular: the product is exactly 0, the camera stays.
        let side = overshoot(start, target, point(0.0, 1.0, 0.0), 1.0);
        assert_eq!(side.position, point(0.0, 1.0, 0.0));
        assert_eq!(side.spring.last_dot, 0.0);
        // Along the target, but the last product was negative: back.
        let late = overshoot(start, target, point(2.0, 0.0, 0.0), -0.5);
        assert_eq!(late.position, start);
        assert_eq!(late.spring.last_dot, 1.0);
        // The last product exactly 0 does not send it back.
        let stays = overshoot(start, target, point(2.0, 0.0, 0.0), 0.0);
        assert_eq!(stays.position, point(2.0, 0.0, 0.0));
    }
}
