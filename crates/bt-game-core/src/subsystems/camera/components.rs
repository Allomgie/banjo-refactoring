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
//! plan's rest, `rest_camera_components`). The plan puts each component in a file of its own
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
//! Step K1a (unit `k1a_camera`) ported eight functions of level 1:
//! `func_80112168` ([`target_sphere`]), `func_801121D8` ([`target_at_position`]),
//! `func_80112648` ([`update_roll`]), `func_80114DD8` ([`update_c_button`]),
//! `func_8011539C` ([`Distance::set`]), `func_80115D08`
//! ([`Pitch::set_band_from`]) and `func_80116218` with its wrapper
//! `func_80116024`, which the plan merges ([`apply_sway`]); the comparison of
//! `func_80115484` with [`Target::focus`] is also this step's. `func_801121B8`,
//! `func_80112550`, `func_801127A8` and `func_801158CC` (the callers' copies of
//! `target_sphere`, listed in its aliases) are the later steps'.
//!
//! Step K1b (unit `k1b_camera_a`) ported seven functions of levels 2 and 3: the
//! target's points of modes 2, 3 and 6 ([`target_shared`], [`target_raised`],
//! [`target_held`]: `func_80112204`, `func_80112250`, `func_80112354`), the
//! target's frame ([`update_target`], `func_801123D4`), the store of its mode
//! ([`set_target_mode`], `func_801124D0`) and the distance's frame
//! ([`update_distance`], `func_801154A4`). `func_801121B8`, `func_80112550`,
//! `func_801127A8` and `func_801158CC` are compared there as the aliases of
//! [`target_sphere`] they are, and `func_80116024` is [`apply_sway`] (K1a).
//!
//! Step K1b-b (unit `k1b_camera_b`) ported seven functions: the target's reset
//! ([`reset_target`], `func_80112398`), the yaw's frame, start and request
//! ([`update_yaw`], [`start_yaw`], [`request_yaw`]: `func_80112A84`,
//! `func_80112D2C`, `func_80112D90`) and the pitch's ([`update_pitch`],
//! [`start_pitch`], [`request_pitch`]: `func_80115A9C`, `func_80115D88`,
//! `func_80115DEC`). The approaches are `bt_core`'s [`approach_yaw_by_profile`] and
//! [`approach_angle`] (`func_801127C8`, `func_801128D4`/`func_801158EC`); a start with
//! a direction that has no horizontal part (yaw) or no horizontal length (pitch)
//! stores 0, as the original's angle helpers do.
//!
//! Step `rest_camera_components` (worker w6) ported the plan's last 17 functions
//! and drops the seven size functions (see below): the target's mode and extra
//! stores ([`Target::mode`], [`Target::set_extra`]: `func_80112518`,
//! `func_80112570`), the roll's getters ([`Roll::roll`], [`Roll::factor`]:
//! `func_801125E8`, `func_80112788`), the yaw's clamp ([`Yaw::clamp`],
//! `func_80112C3C`), the distance's clamp, range, too-far test and far limit
//! ([`Distance::clamp`], [`Distance::current_range`], [`Distance::is_too_far`],
//! [`Distance::far_limit`]: `func_80115358`, `func_80115444`, `func_80115580`,
//! `func_801155E8`), the pitch's slope limit and clamp ([`limit_by_slope`],
//! [`clamp_pitch`]: `func_80115618`, `func_80115750`) with its stores
//! ([`Pitch::set_band_mode`], [`Pitch::set_slope_offset`], [`Pitch::raise_min`],
//! [`Pitch::lower_max`]: `func_80115858`, `func_80115870`, `func_80115C40`,
//! `func_80115CA4`) and the sway's reference yaw and scale
//! ([`set_sway_reference`], [`Sway::set_scale`]: `func_80116088`,
//! `func_801163A0`). The slope limit asks the player two things main did not
//! have, [`PlayerWorld::is_stable`] (`func_800F6C5C`) and
//! [`PlayerWorld::floor_normal_of`] (`func_800F5680`), declared by this step
//! (D-4b-5).
//!
//! # Dropped
//!
//! The seven functions that return a component's size (`func_80112160`,
//! `func_801125B0`, `func_801127A0`, `func_80114D90`, `func_80115350`,
//! `func_80115610`, `func_80115EA0`: 0x34, 0x10, 0x24, 0x8, 0x1C, 0x38 and 0x5C)
//! have no Rust item: the plan drops them, the size of a component is the
//! struct's own, and nothing reads the table the original built from them
//! (`dynamic` T4, plan section 6).
//!
//! # Original globals and fields
//!
//! Every function works on one component of the dynamic camera, reached
//! through the pointers at +0x00 to +0x60 of the camera's header (the
//! pointer is the `+0x04` sway, `+0x08` C-button turn, `+0x14` distance,
//! `+0x30` target, `+0x3C` pitch, `+0x4C` roll and `+0x60` yaw; D-20 makes the
//! components typed fields of [`DynamicCamera`]).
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
//! - **The sway's turn.** The decomp names the result of `func_800137AC`
//!   `sin_yaw`, but that function returns the cosine and `func_800137C4` the
//!   sine: the sway's flat target is (minus the sine, the cosine) times the
//!   offset (DECOMP_NOTES row).
//! - **The target's points take the dynamic camera.** The plan's functions
//!   ([`target_sphere`], [`target_shared`], [`target_raised`], [`target_held`])
//!   take `&DynamicCamera`, which a caller that finds the camera in the world
//!   cannot borrow beside `&mut World`: the bodies work on the player's slot (and
//!   the camera's position or the held point for the two that read them), in
//!   private functions that [`update_target`] and the other callers of the
//!   camera's group use; the plan's functions are one-line wrappers
//!   (deviation, plan g3/components.md section 5, F1 and F2).
//! - **A target mode without a point.** The original's `func_801123D4` has no
//!   case for the modes 0 and 7 and beyond, and goes on with a local it never
//!   wrote; [`update_target`] panics ("target mode without a point",
//!   DEVIATIONS row V7, glitch candidate).
//! - **The sway's wrapper.** `func_80116024` (K&R: the rotation passes through)
//!   calls `func_80116218` and clears the reference-yaw flag; [`apply_sway`] is
//!   both, as the plan merges them.
//! - **The far test and the limit.** `func_80115580` asks the camera's position
//!   (`func_801107F0`) itself; [`Distance::is_too_far`] takes it as a parameter,
//!   which keeps the method on the component. The squared distance of the
//!   original's vector library is [`vec3::distance_squared`], its argument order is
//!   irrelevant (the squares of a difference and its negative are equal).
//! - **The sway's reference.** `func_80116088` stores the yaw helper's output
//!   word at +0x28 whether or not the yaw exists, and sets the flag only when it
//!   does; [`set_sway_reference`] stores 0.0 for a point straight above or below the
//!   player, as the helper does.
//! - **Subnormal results (B-10).** `Sway::set_amount` multiplies by 0.5 and
//!   `Yaw::nudge` adds two floats; where a result is subnormal the console flushes
//!   it to zero and the host keeps it (DEVIATIONS section 5).
use crate::actors::framework::world::{EngineWorld, PlayerWorld};
use crate::actors::player::ControlLock;
use crate::actors::player::PlayerPhysicsMode;
use crate::actors::player::PlayerSlot;
use crate::actors::player::TurnMode;
use crate::actors::player::movement::MovementWorld;
use crate::actors::player::party::PartyWorld;
use crate::subsystems::camera::dynamic::{
    DynamicCamera, approach_flat_and_height, dynamic_of, dynamic_of_mut,
};
use crate::subsystems::camera::{CameraRef, CameraState};
use bt_core::math::angle::{
    pitch_and_yaw_of_vector, pitch_of_vector, signed_angle_difference, yaw_of_xz_vector,
    yaw_towards_point,
};
use bt_core::math::motion::{
    approach_angle, approach_point_by_profile, approach_value_by_profile, approach_yaw_by_profile,
};
use bt_core::math::scalar::{abs_f32, clamp_angle_to_arc, remap_clamped};
use bt_core::math::trig::{
    arccos_degrees, atan2_degrees, normalize_degrees, normalize_degrees_signed, sin_cos_degrees,
};
use bt_core::math::vec2::Vec2;
use bt_core::math::vec3::{self, Vec3};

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

    /// F6 \[fixed\]. How the target is found: the mode, as stored.
    #[doc(alias = "func_80112518")]
    pub fn mode(&self) -> TargetMode {
        self.mode
    }

    /// F6 \[fixed\]. The two stores of the leaves: `point` into the three
    /// words at +0x18, and `value` at +0x24 (no reader in the core, Q-4b3-10).
    #[doc(alias = "func_80112570")]
    pub fn set_extra(&mut self, point: &Vec3, value: f32) {
        vec3::copy(&mut self.unknown_18, point);
        self.unknown_24 = value;
    }
}

/// F1 \[fixed\]. The player's target sphere: the radius (returned) and the
/// centre (the player's aim offset plus the player's position) \[O6: the
/// centre is returned with the radius\]. `func_801121B8` and `func_80112550` are
/// the same call, and `func_801127A8` and `func_801158CC` pass on to it and drop
/// the radius \[D: `func_80112550` has no return statement\]; they are ported
/// with the steps that port their callers' group. The player is the dynamic
/// camera's.
#[doc(alias = "func_80112168")]
#[doc(alias = "func_801121B8")]
#[doc(alias = "func_80112550")]
#[doc(alias = "func_801127A8")]
#[doc(alias = "func_801158CC")]
pub fn target_sphere<W: PlayerWorld>(world: &mut W, dynamic: &DynamicCamera) -> (f32, Vec3) {
    player_target_sphere(world, dynamic.player())
}

/// [`target_sphere`] by the player's slot: for the callers that hold a camera in
/// the world (`world` cannot be borrowed for the dynamic camera and mutably at
/// once), which take the slot from [`DynamicCamera::player`] first.
pub(super) fn player_target_sphere<W: PlayerWorld>(
    world: &mut W,
    player: PlayerSlot,
) -> (f32, Vec3) {
    let (mut centre, radius) = world.aim_offset(player);
    let position = world.player_position_of(player);
    vec3::add_assign(&mut centre, &position);
    (radius, centre)
}

/// F2 \[fixed\]. The target point of mode 4: the player's position.
#[doc(alias = "func_801121D8")]
pub fn target_at_position<W: PlayerWorld>(world: &mut W, dynamic: &DynamicCamera) -> Vec3 {
    world.player_position_of(dynamic.player())
}

/// F2 \[fixed\]. The target point of mode 2: the player's target sphere's
/// centre with the horizontal position of the lower end of the player's climb
/// target (the height stays the sphere's).
#[doc(alias = "func_80112204")]
pub fn target_shared<W: PlayerWorld>(world: &mut W, dynamic: &DynamicCamera) -> Vec3 {
    shared_point(world, dynamic.player())
}

fn shared_point<W: PlayerWorld>(world: &mut W, player: PlayerSlot) -> Vec3 {
    let (_, mut point) = player_target_sphere(world, player);
    let bottom = world.climb_bottom_of(player);
    point.x = bottom.x;
    point.z = bottom.z;
    point
}

/// How far above the player's own point the raised target lies, before the
/// player's model turns it.
const RAISED_OFFSET: f32 = 200.0;

/// The distances (camera to sphere) over which the raised offset's length grows
/// from [`RAISED_SCALE_NEAR`] to [`RAISED_SCALE_FAR`].
const RAISED_DISTANCES: (f32, f32) = (700.0, 1500.0);
const RAISED_SCALE_NEAR: f32 = 100.0;
const RAISED_SCALE_FAR: f32 = 200.0;

/// The player's pitches (degrees) over which a downward look takes the raised
/// offset away, from the full length at -30 to nothing at -60.
const RAISED_PITCHES: (f32, f32) = (-30.0, -60.0);

/// F2 \[fixed\]. The target point of mode 3: the player's target sphere's centre
/// plus an offset up (200 in the player's model space, turned into the world by
/// the player) whose length is 100 for a camera nearer than 700 and 200 for one
/// beyond 1500, and, when the player looks down (a signed pitch below 0), is
/// scaled again by a factor that is 1 at -30 degrees and 0 at -60.
///
/// # Panics
///
/// As [`normalize_degrees_signed`], for a pitch the console cannot convert.
#[doc(alias = "func_80112250")]
pub fn target_raised<W: PlayerWorld>(world: &mut W, dynamic: &DynamicCamera) -> Vec3 {
    raised_point(world, dynamic.player(), &dynamic.position())
}

fn raised_point<W: PlayerWorld>(world: &mut W, player: PlayerSlot, camera: &Vec3) -> Vec3 {
    let (_, mut point) = player_target_sphere(world, player);
    let distance = vec3::distance(camera, &point);
    let mut offset = Vec3::default();
    vec3::set(&mut offset, 0.0, RAISED_OFFSET, 0.0);
    let offset_in_model = offset;
    offset = world.model_to_world(player, &offset_in_model);
    let mut scale = remap_clamped(
        distance,
        RAISED_DISTANCES.0,
        RAISED_DISTANCES.1,
        RAISED_SCALE_NEAR,
        RAISED_SCALE_FAR,
    );
    let pitch = normalize_degrees_signed(world.pitch_of(player));
    if pitch < 0.0 {
        scale *= remap_clamped(pitch, RAISED_PITCHES.0, RAISED_PITCHES.1, 1.0, 0.0);
    }
    vec3::set_length(&mut offset, scale);
    vec3::add_assign(&mut point, &offset);
    point
}

/// F2 \[fixed\]. The target point of mode 6: the player's target sphere's centre
/// with the horizontal position stored when the mode was set (`held`, +0x28 and
/// +0x30 of the target).
#[doc(alias = "func_80112354")]
pub fn target_held<W: PlayerWorld>(world: &mut W, dynamic: &DynamicCamera) -> Vec3 {
    held_point(world, dynamic.player(), &dynamic.target.held)
}

fn held_point<W: PlayerWorld>(world: &mut W, player: PlayerSlot, held: &Vec3) -> Vec3 {
    let (_, mut point) = player_target_sphere(world, player);
    point.x = held.x;
    point.z = held.z;
    point
}

/// F3 \[fixed\]. A frame of the target: the mode's point (the sphere's centre for
/// modes 1 and 5, the player's position for 4, and [`target_raised`],
/// [`target_shared`] and [`target_held`] for 3, 2 and 6), then, while the camera
/// updates now, the focus is the point, else the focus approaches it: the flat
/// approach by the spring's profile and the height's damped spring
/// ([`approach_flat_and_height`], with the target's two speeds and the frame's
/// time). A mode with no point (0 and anything beyond 6) leaves the original's
/// local unwritten: panic "target mode without a point" (row V7, glitch
/// candidate). The point functions take the dynamic camera; this function holds
/// the world's borrow, so it calls their bodies with the player's slot and the
/// two fields they read.
///
/// # Panics
///
/// "target mode without a point" as above; "camera without a controller" for an
/// owner's slot without a camera; as [`normalize_degrees_signed`].
#[doc(alias = "func_801123D4")]
pub fn update_target<W: CameraState + PlayerWorld + EngineWorld>(world: &mut W, camera: CameraRef) {
    let dynamic = dynamic_of(world, camera);
    let (mode, player, position, held) = (
        dynamic.target.mode,
        dynamic.player(),
        dynamic.position(),
        dynamic.target.held,
    );
    let point = match mode {
        TargetMode::PLAYER | TargetMode::PLAYER_ALSO => player_target_sphere(world, player).1,
        TargetMode::POSITION => world.player_position_of(player),
        TargetMode::RAISED => raised_point(world, player, &position),
        TargetMode::SHARED => shared_point(world, player),
        TargetMode::HELD => held_point(world, player, &held),
        _ => panic!("target mode without a point"),
    };
    let owner = dynamic_of(world, camera).owner();
    let updating_now = world.cameras().views.slots[usize::from(owner.0)]
        .camera
        .as_ref()
        .expect("camera without a controller")
        .updating_now();
    if updating_now != 0 {
        vec3::copy(&mut dynamic_of_mut(world, camera).target.focus, &point);
        return;
    }
    let delta = world.frame_time().delta();
    let dynamic = dynamic_of_mut(world, camera);
    approach_flat_and_height(
        &dynamic.spring,
        &point,
        &mut dynamic.target.focus,
        &mut dynamic.target.speed,
        &mut dynamic.target.height_velocity,
        delta,
    );
}

/// F5 \[fixed\]. Sets the target's mode; mode 6 first stores the player's target
/// sphere's centre as the held point. \[O5: any `i32`; callers the leaves and
/// the reset, Q-4b3-6.\]
#[doc(alias = "func_801124D0")]
pub fn set_target_mode<W: CameraState + PlayerWorld>(
    world: &mut W,
    camera: CameraRef,
    mode: TargetMode,
) {
    if mode == TargetMode::HELD {
        let player = dynamic_of(world, camera).player();
        let (_, centre) = player_target_sphere(world, player);
        dynamic_of_mut(world, camera).target.held = centre;
    }
    dynamic_of_mut(world, camera).target.mode = mode;
}

/// F4 \[fixed\]. The target's reset: the mode 0, then the mode of the player's
/// target sphere ([`set_target_mode`] with [`TargetMode::PLAYER`]), then the
/// focus cleared. \[D: no return value.\]
#[doc(alias = "func_80112398")]
pub fn reset_target<W: CameraState + PlayerWorld>(world: &mut W, camera: CameraRef) {
    dynamic_of_mut(world, camera).target.mode = TargetMode::RESET;
    set_target_mode(world, camera, TargetMode::PLAYER);
    vec3::clear(&mut dynamic_of_mut(world, camera).target.focus);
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

    /// F7 \[fixed\]. The roll the last frame computed.
    #[doc(alias = "func_801125E8")]
    pub fn roll(&self) -> f32 {
        self.roll
    }

    /// F7 \[fixed\]. The factor ([`set_factor`](Self::set_factor)). No caller
    /// in the game (decomp `dd255b2`).
    #[doc(alias = "func_80112788")]
    pub fn factor(&self) -> f32 {
        self.factor
    }
}

/// F8 \[fixed\]. Whether the player is in the one state of two kinds the roll
/// needs: the turn mode is 1 and the physics mode is 2. Both are asked, in
/// that order, whatever the first answers. \[D: declared without parameters;
/// the caller's player passes through to the record's lookup.\]
#[doc(alias = "func_801125F4")]
pub fn player_rolls<W: PlayerWorld + MovementWorld>(world: &mut W, player: PlayerSlot) -> bool {
    let turn_mode = world.turn_mode(player);
    let physics_mode = world.physics_mode(player);
    turn_mode == TurnMode(1) && physics_mode == PlayerPhysicsMode(2)
}

/// The folding limit of the roll's lean, in degrees.
const LEAN_LIMIT: f32 = 90.0;

/// The speed below which the player stands still (the roll's speed is 0).
const STANDING_SPEED: f32 = 0.01;

/// F9 \[fixed\]. A frame of the roll: the lean is the angle of the player's stick
/// turned 90 degrees, folded into -90 to 90 (a lean past 90 becomes 180 less,
/// one before -90 becomes -180 less); the speed is the stick's distance, 0 when
/// the player's horizontal velocity is under 0.01, when the control lock is on or
/// when the player does not roll ([`player_rolls`], asked last); the roll is the
/// factor times the speed times the negated lean.
///
/// # Panics
///
/// As [`normalize_degrees_signed`], for a stick angle the console cannot convert.
#[doc(alias = "func_80112648")]
pub fn update_roll<W: CameraState + PlayerWorld + MovementWorld + PartyWorld>(
    world: &mut W,
    camera: CameraRef,
) {
    let player = dynamic_of(world, camera).player();
    let stick_angle = world.stick_angle_of(player);
    let lean = normalize_degrees_signed(stick_angle + 90.0);
    dynamic_of_mut(world, camera).roll.lean = lean;
    if lean > LEAN_LIMIT {
        dynamic_of_mut(world, camera).roll.lean = 180.0 - lean;
    } else if lean < -LEAN_LIMIT {
        dynamic_of_mut(world, camera).roll.lean = -180.0 - lean;
    }
    let speed = world.stick_distance_of(player);
    dynamic_of_mut(world, camera).roll.speed = speed;
    let velocity = world.velocity_of(player);
    if vec3::length_xz(&velocity) < STANDING_SPEED
        || world.control_lock_of(player) != ControlLock::NONE
        || !player_rolls(world, player)
    {
        dynamic_of_mut(world, camera).roll.speed = 0.0;
    }
    let roll = &mut dynamic_of_mut(world, camera).roll;
    roll.roll = roll.factor * (roll.speed * -roll.lean);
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
    /// F13 \[fixed\]. The yaw clamped by the limit: the kinds 1, 2 and 5 hold it
    /// to the arc from `limit_from` to `limit_to` ([`clamp_angle_to_arc`]), the
    /// kind 3 raises it to `limit_from` when it lies before it (the signed
    /// difference from `limit_from` is negative), the kind 4 lowers it to
    /// `limit_from` when it lies beyond it; any other kind leaves it.
    ///
    /// # Panics
    ///
    /// As [`signed_angle_difference`].
    #[doc(alias = "func_80112C3C")]
    pub fn clamp(&self, yaw: f32) -> f32 {
        match self.limit.0 {
            1 | 2 | 5 => clamp_angle_to_arc(yaw, self.limit_from, self.limit_to),
            3 if signed_angle_difference(yaw, self.limit_from) < 0.0 => self.limit_from,
            4 if signed_angle_difference(yaw, self.limit_from) > 0.0 => self.limit_from,
            _ => yaw,
        }
    }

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

/// The yaw's limit kind while a request runs.
const YAW_LIMIT_WHILE_TURNING: YawLimit = YawLimit(5);

/// The request kind that approaches by the motion profile; any other kind
/// approaches by acceleration ([`approach_angle`]).
const YAW_REQUEST_BY_PROFILE: i16 = 1;

/// The acceleration, the speed limit and the slow range of the angle approach of
/// a yaw or pitch request, in degrees.
const REQUEST_APPROACH: (f32, f32, f32) = (800.0, 160.0, 100.0);

/// How near (degrees) the direction to the target sphere must be to the
/// request's target for the request to end.
const REQUEST_ARRIVED_WITHIN: f32 = 1.0;

/// A request's duration is this many times the angle over the rate.
const REQUEST_DURATION_FACTOR: f32 = 1.2;

/// F10 \[fixed\]. A frame of the yaw: with a request running (its kind is not 0)
/// the elapsed time grows by the frame's time, and the direction from the target
/// sphere's centre to the camera gives the yaw the camera has (the request's
/// target once its time is out); the yaw approaches the request's target (kind 1
/// by the motion profile, any other kind by acceleration at 800, 160 and 100),
/// the sway's override is cleared to 0, and the request ends when the direction's
/// yaw is within 1 degree of the target (kind and priority 0). The limit is stored
/// for the frame: the kind 5 with the yaw before the approach and the target
/// while a request ran, else kind 0 with both angles 0.
///
/// # Panics
///
/// As [`normalize_degrees_signed`], [`atan2_degrees`] and
/// [`normalize_degrees`].
#[doc(alias = "func_80112A84")]
pub fn update_yaw<W: CameraState + PlayerWorld + EngineWorld>(world: &mut W, camera: CameraRef) {
    let (limit, limit_from, limit_to);
    if dynamic_of(world, camera).yaw.request != 0 {
        let delta = world.frame_time().delta();
        dynamic_of_mut(world, camera).yaw.elapsed += delta;
        let player = dynamic_of(world, camera).player();
        let (_, centre) = player_target_sphere(world, player);
        let position = dynamic_of(world, camera).position();
        let mut direction = Vec3::default();
        vec3::subtract(&mut direction, &position, &centre);
        let mut angles = Vec3::default();
        pitch_and_yaw_of_vector(&direction, &mut angles);
        let yaw = &mut dynamic_of_mut(world, camera).yaw;
        if yaw.elapsed > yaw.duration {
            angles.y = yaw.target_yaw;
        }
        let arrived = abs_f32(yaw.target_yaw - angles.y) < REQUEST_ARRIVED_WITHIN;
        limit = YAW_LIMIT_WHILE_TURNING;
        limit_from = yaw.yaw;
        limit_to = yaw.target_yaw;
        if yaw.request == YAW_REQUEST_BY_PROFILE {
            approach_yaw_by_profile(yaw.target_yaw, &mut yaw.yaw, &mut yaw.speed, delta);
        } else {
            approach_angle(
                yaw.target_yaw,
                &mut yaw.yaw,
                &mut yaw.speed,
                REQUEST_APPROACH.0,
                REQUEST_APPROACH.1,
                REQUEST_APPROACH.2,
                delta,
            );
        }
        let dynamic = dynamic_of_mut(world, camera);
        dynamic.sway.set_override(0.0);
        if arrived {
            dynamic.yaw.request = 0;
            dynamic.yaw.priority = 0;
        }
    } else {
        limit = YawLimit(0);
        limit_from = 0.0;
        limit_to = 0.0;
    }
    dynamic_of_mut(world, camera)
        .yaw
        .set_limit(limit, limit_from, limit_to);
}

/// F11 \[fixed\]. Starts a yaw request: the yaw becomes the yaw of the direction
/// from the target sphere's centre to the camera (0 when that direction has no
/// horizontal part) and the speed 0.
///
/// # Panics
///
/// As [`yaw_of_xz_vector`].
#[doc(alias = "func_80112D2C")]
pub fn start_yaw<W: CameraState + PlayerWorld>(world: &mut W, camera: CameraRef) {
    let player = dynamic_of(world, camera).player();
    let position = dynamic_of(world, camera).position();
    let (_, centre) = player_target_sphere(world, player);
    let mut direction = Vec3::default();
    vec3::subtract(&mut direction, &position, &centre);
    let yaw = &mut dynamic_of_mut(world, camera).yaw;
    yaw.yaw = yaw_of_xz_vector(&direction).unwrap_or(0.0);
    yaw.speed = 0.0;
}

/// F12 \[fixed\]. A yaw request of `kind` and `priority`: ignored when the running
/// request has a higher priority; else the start ([`start_yaw`]) when the kind
/// changes, the target, the time 0, the duration (the angle from the yaw to the
/// target, times 1.2, over the `rate`), the kind and the priority. \[O5: kinds and
/// priorities are literals of the callers.\]
///
/// # Panics
///
/// As [`signed_angle_difference`] and [`start_yaw`].
#[doc(alias = "func_80112D90")]
pub fn request_yaw<W: CameraState + PlayerWorld>(
    world: &mut W,
    camera: CameraRef,
    target_yaw: f32,
    rate: f32,
    kind: i16,
    priority: i16,
) {
    if priority >= dynamic_of(world, camera).yaw.priority {
        if kind != dynamic_of(world, camera).yaw.request {
            start_yaw(world, camera);
        }
        let yaw = &mut dynamic_of_mut(world, camera).yaw;
        yaw.target_yaw = target_yaw;
        yaw.elapsed = 0.0;
        yaw.duration = abs_f32(signed_angle_difference(yaw.target_yaw, yaw.yaw))
            * REQUEST_DURATION_FACTOR
            / rate;
        yaw.request = kind;
        yaw.priority = priority;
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

/// The frames a C button is held before its release nudges the yaw.
const HELD_FRAMES_FOR_A_NUDGE: i16 = 5;

/// The angle a released C button turns the camera by, in degrees.
const C_BUTTON_NUDGE: f32 = 5.0;

/// The priority of the C-button turn's nudge.
const C_BUTTON_PRIORITY: i16 = 2;

/// F15 \[fixed\]. A frame of the C-button turn: for each direction (left, then
/// right) that was not pressed this frame, a hold of 5 frames or more nudges the
/// yaw by 5 degrees (left negative) at priority 2, and the count is cleared; the
/// pressed flags are cleared, both. \[D: the angles are passed as the words of the
/// floats; the same register.\]
#[doc(alias = "func_80114DD8")]
pub fn update_c_button(dynamic: &mut DynamicCamera) {
    if dynamic.c_button.pressed[0] == 0 {
        if dynamic.c_button.held[0] >= HELD_FRAMES_FOR_A_NUDGE {
            dynamic.yaw.nudge(-C_BUTTON_NUDGE, C_BUTTON_PRIORITY);
        }
        dynamic.c_button.held[0] = 0;
    }
    if dynamic.c_button.pressed[1] == 0 {
        if dynamic.c_button.held[1] >= HELD_FRAMES_FOR_A_NUDGE {
            dynamic.yaw.nudge(C_BUTTON_NUDGE, C_BUTTON_PRIORITY);
        }
        dynamic.c_button.held[1] = 0;
    }
    dynamic.c_button.pressed[1] = 0;
    dynamic.c_button.pressed[0] = dynamic.c_button.pressed[1];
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

/// The factor of the frame's maximum beyond which a point is too far, and the
/// far limit the swim mode asks.
const FAR_LIMIT_FACTOR: f32 = 1.5;

impl Distance {
    /// F16 \[fixed\]. `distance` held to the frame's range: raised to the
    /// frame's minimum, else lowered to the frame's maximum.
    #[doc(alias = "func_80115358")]
    pub fn clamp(&self, distance: f32) -> f32 {
        if distance < self.current_min {
            self.current_min
        } else if self.current_max < distance {
            self.current_max
        } else {
            distance
        }
    }

    /// F17 \[fixed\]. Stores the three values and the range from them: the
    /// minimum is the root of the near distance squared plus the height squared,
    /// the maximum that of the far distance's.
    #[doc(alias = "func_8011539C")]
    pub fn set(&mut self, near: f32, far: f32, height: f32) {
        self.near = near;
        self.far = far;
        self.height = height;
        let height_squared = height * height;
        let min = (near * near + height_squared).sqrt();
        self.set_range(min, (far * far + height_squared).sqrt());
    }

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

    /// F17 \[fixed\]. The frame's range: the minimum and the maximum \[O6: the
    /// original writes both through its two pointers\].
    #[doc(alias = "func_80115444")]
    pub fn current_range(&self) -> (f32, f32) {
        (self.current_min, self.current_max)
    }

    /// F17 \[fixed\]. Whether `point` lies beyond 1.5 times the frame's maximum
    /// from `position` (the camera's position, which the original asks of the
    /// camera): the squared distance against the square of that limit.
    #[doc(alias = "func_80115580")]
    pub fn is_too_far(&self, position: &Vec3, point: &Vec3) -> bool {
        let distance_squared = vec3::distance_squared(position, point);
        let limit = self.current_max * FAR_LIMIT_FACTOR;
        limit * limit < distance_squared
    }

    /// F17 \[fixed\]. 1.5 times the frame's maximum.
    #[doc(alias = "func_801155E8")]
    pub fn far_limit(&self) -> f32 {
        self.current_max * FAR_LIMIT_FACTOR
    }
}

/// F18 \[fixed\]. A frame of the distance: the frame's minimum, when it is
/// below the range's, grows towards it from the distance between the camera and
/// the target's focus (to the range's minimum when the camera is further, to the
/// distance itself when that is more than the frame's minimum, else it stays);
/// when it has reached the range's it is the range's again; the frame's maximum
/// is the range's. The focus is the target's ([`Target::focus`],
/// `func_80115484`).
#[doc(alias = "func_801154A4")]
pub fn update_distance(dynamic: &mut DynamicCamera) {
    if dynamic.distance.current_min < dynamic.distance.min {
        let focus = dynamic.target.focus();
        let position = dynamic.position();
        let mut offset = Vec3::default();
        vec3::subtract(&mut offset, &position, &focus);
        let distance = vec3::length(&offset);
        if dynamic.distance.min < distance {
            dynamic.distance.current_min = dynamic.distance.min;
        } else if dynamic.distance.current_min < distance {
            dynamic.distance.current_min = distance;
        }
    } else {
        dynamic.distance.current_min = dynamic.distance.min;
    }
    dynamic.distance.current_max = dynamic.distance.max;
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

    /// F24 \[fixed\]. Stores the band's mode (the leaves' word as it is).
    #[doc(alias = "func_80115858")]
    pub fn set_band_mode(&mut self, band: PitchBand) {
        self.band = band;
    }

    /// F24 \[fixed\]. Stores the slope's offset; the slope limit is on for
    /// any offset but 0 (the stored flag is 0 or 1).
    #[doc(alias = "func_80115870")]
    pub fn set_slope_offset(&mut self, offset: f32) {
        self.slope_on = offset != 0.0;
        self.slope_offset = offset;
    }

    /// F24 \[fixed\]. Raises the frame's minimum to `min`: unless a minimum is
    /// set that `min` is below, `min` (held to the maximum when one is set)
    /// becomes the minimum, and a minimum is set. No caller in the game (decomp
    /// `dd255b2`).
    #[doc(alias = "func_80115C40")]
    pub fn raise_min(&mut self, min: f32) {
        // The original's `!(min < minimum)`; the console traps on a NaN
        // compare, so it is `>=`.
        if !self.has_min || min >= self.min {
            let mut min = min;
            if self.has_max && self.max < min {
                min = self.max;
            }
            self.min = min;
            self.has_min = true;
        }
    }

    /// F24 \[fixed\]. Lowers the frame's maximum to `max`: unless a maximum is
    /// set that is below `max`, `max` (held to the minimum when one is set)
    /// becomes the maximum, and a maximum is set. No caller in the game (decomp
    /// `dd255b2`).
    #[doc(alias = "func_80115CA4")]
    pub fn lower_max(&mut self, max: f32) {
        // The original's `!(maximum < max)` (see `raise_min`).
        if !self.has_max || self.max >= max {
            let mut max = max;
            if self.has_min && max < self.min {
                max = self.min;
            }
            self.max = max;
            self.has_max = true;
        }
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

    /// F24 \[fixed\]. The band from the angle of the distance's slope (the
    /// height over the far distance, in degrees) and a range: a range of 0 or more
    /// is above the angle (from it to it plus the range), a negative one around it
    /// (from the angle plus the range to the angle less the range); both ends
    /// wrapped into 0 to 360. \[D: the original's second parameter, the near
    /// distance its caller passes, is not read; the port has no such parameter.\]
    ///
    /// # Panics
    ///
    /// As [`atan2_degrees`] and [`normalize_degrees`].
    #[doc(alias = "func_80115D08")]
    pub fn set_band_from(&mut self, far: f32, height: f32, range: f32) {
        let angle = atan2_degrees(height, far);
        let (low, high) = if 0.0 <= range {
            (angle, angle + range)
        } else {
            (angle + range, angle - range)
        };
        self.set_band(normalize_degrees(low), normalize_degrees(high));
    }
}

/// The least height of the floor's normal for the slope to limit the pitch.
const SLOPE_FLOOR_NORMAL_MIN: f32 = 0.6;

/// The angle (degrees) the slope's angle is taken from.
const SLOPE_REFERENCE_ANGLE: f32 = 90.0;

/// F19 \[fixed\]. The slope's limit of the pitch: for a stable player on a
/// floor whose normal is higher than 0.6, the direction from the camera to the
/// player (normalised) gives, with the floor's normal, the slope's angle; the
/// limit is `pitch` plus the difference from 90 degrees to that angle plus
/// `offset`, wrapped into -180 to 180. It becomes the frame's minimum, or
/// raises it when one is set, and, when a maximum is set, raises that to the
/// minimum.
///
/// # Panics
///
/// As [`signed_angle_difference`] and [`arccos_degrees`].
#[doc(alias = "func_80115618")]
pub fn limit_by_slope<W: CameraState + PlayerWorld>(
    world: &mut W,
    camera: CameraRef,
    pitch: f32,
    offset: f32,
) {
    let player = dynamic_of(world, camera).player();
    if !world.is_stable(player) {
        return;
    }
    let normal = world.floor_normal_of(player);
    if SLOPE_FLOOR_NORMAL_MIN < normal.y {
        let mut towards_player = world.player_position_of(player);
        let position = dynamic_of(world, camera).position();
        vec3::subtract_assign(&mut towards_player, &position);
        vec3::normalize(&mut towards_player);
        let slope_angle = arccos_degrees(vec3::dot(&towards_player, &normal));
        let slope_difference = signed_angle_difference(SLOPE_REFERENCE_ANGLE, slope_angle);
        let limit = normalize_degrees_signed(pitch + slope_difference + offset);
        let pitch = &mut dynamic_of_mut(world, camera).pitch;
        if pitch.has_min {
            if pitch.min < limit {
                pitch.min = limit;
            }
        } else {
            pitch.min = limit;
            pitch.has_min = true;
        }
        if pitch.has_max {
            let limit = pitch.min;
            if pitch.max < limit {
                pitch.max = limit;
            }
        }
    }
}

/// F20 \[fixed\]. `pitch` held to the frame's limits: with the slope limit on
/// and not suppressed, the slope's limit ([`limit_by_slope`], with the slope's
/// offset) is set first; then a pitch before the minimum (when one is set) is
/// the minimum, and one beyond the maximum (when one is set) is the maximum.
///
/// # Panics
///
/// As [`limit_by_slope`] and [`signed_angle_difference`].
#[doc(alias = "func_80115750")]
pub fn clamp_pitch<W: CameraState + PlayerWorld>(
    world: &mut W,
    camera: CameraRef,
    pitch: f32,
) -> f32 {
    let component = &dynamic_of(world, camera).pitch;
    if component.slope_on && component.slope_suppressed == 0 {
        let offset = component.slope_offset;
        limit_by_slope(world, camera, pitch, offset);
    }
    let component = &dynamic_of(world, camera).pitch;
    let (min, max) = (component.min, component.max);
    let (has_min, has_max) = (component.has_min, component.has_max);
    let mut pitch = pitch;
    if has_min && signed_angle_difference(pitch, min) < 0.0 {
        pitch = min;
    }
    if has_max && signed_angle_difference(max, pitch) < 0.0 {
        pitch = max;
    }
    pitch
}

/// The band of the pitch that reads its own stored limits.
const PITCH_BAND_STORED: PitchBand = PitchBand(1);

/// The band of the pitch that allows -80 to 80 degrees.
const PITCH_BAND_WIDE: PitchBand = PitchBand(2);

/// The limits of the wide band, in degrees.
const PITCH_WIDE_LIMITS: (f32, f32) = (-80.0, 80.0);

/// F21 \[fixed\]. A frame of the pitch: the limits are unset, then set by the
/// band (1 the stored band's ends, 2 the wide band of -80 to 80); with a request
/// running the elapsed time grows by the frame's time, the direction from the
/// target sphere's centre to the camera gives the pitch the camera has (the
/// request's target once its time is out), the limits are the current pitch and
/// the target, the pitch approaches the target ([`approach_angle`] at 800, 160 and
/// 100), the sway's override is cleared to 0, and the request ends when the
/// direction's pitch is within 1 degree of the target.
///
/// # Panics
///
/// As [`approach_angle`] and [`atan2_degrees`].
#[doc(alias = "func_80115A9C")]
pub fn update_pitch<W: CameraState + PlayerWorld + EngineWorld>(world: &mut W, camera: CameraRef) {
    let pitch = &mut dynamic_of_mut(world, camera).pitch;
    pitch.has_min = false;
    pitch.has_max = false;
    match pitch.band {
        PITCH_BAND_STORED => pitch.set_limits(pitch.low, pitch.high),
        PITCH_BAND_WIDE => pitch.set_limits(PITCH_WIDE_LIMITS.0, PITCH_WIDE_LIMITS.1),
        _ => {}
    }
    if !pitch.turning {
        return;
    }
    let delta = world.frame_time().delta();
    dynamic_of_mut(world, camera).pitch.elapsed += delta;
    let player = dynamic_of(world, camera).player();
    let (_, centre) = player_target_sphere(world, player);
    let position = dynamic_of(world, camera).position();
    let mut direction = Vec3::default();
    vec3::subtract(&mut direction, &position, &centre);
    let mut angles = Vec3::default();
    pitch_and_yaw_of_vector(&direction, &mut angles);
    let dynamic = dynamic_of_mut(world, camera);
    let pitch = &mut dynamic.pitch;
    if pitch.duration < pitch.elapsed {
        angles.x = pitch.target;
    }
    let reached = abs_f32(pitch.target - angles.x) < REQUEST_ARRIVED_WITHIN;
    pitch.set_limits(pitch.current, pitch.target);
    approach_angle(
        pitch.target,
        &mut pitch.current,
        &mut pitch.velocity,
        REQUEST_APPROACH.0,
        REQUEST_APPROACH.1,
        REQUEST_APPROACH.2,
        delta,
    );
    dynamic.sway.set_override(0.0);
    if reached {
        dynamic.pitch.turning = false;
    }
}

/// F22 \[fixed\]. Starts a pitch request: the current pitch becomes the pitch of
/// the direction from the target sphere's centre to the camera (0 when that
/// direction has no horizontal length) and the velocity 0. \[D: no return
/// value.\]
///
/// # Panics
///
/// As [`pitch_of_vector`].
#[doc(alias = "func_80115D88")]
pub fn start_pitch<W: CameraState + PlayerWorld>(world: &mut W, camera: CameraRef) {
    let position = dynamic_of(world, camera).position();
    let player = dynamic_of(world, camera).player();
    let (_, centre) = player_target_sphere(world, player);
    let mut direction = Vec3::default();
    vec3::subtract(&mut direction, &position, &centre);
    let pitch = &mut dynamic_of_mut(world, camera).pitch;
    pitch.current = pitch_of_vector(&direction).unwrap_or(0.0);
    pitch.velocity = 0.0;
}

/// F23 \[fixed\]. A pitch request towards `target` at `speed`: the start
/// ([`start_pitch`]) unless one runs, the target, the time 0, the duration (the
/// angle from the current pitch to the target, times 1.2, over the speed), the
/// request on.
///
/// # Panics
///
/// As [`signed_angle_difference`] and [`start_pitch`].
#[doc(alias = "func_80115DEC")]
pub fn request_pitch<W: CameraState + PlayerWorld>(
    world: &mut W,
    camera: CameraRef,
    target: f32,
    speed: f32,
) {
    if !dynamic_of(world, camera).pitch.turning {
        start_pitch(world, camera);
    }
    let pitch = &mut dynamic_of_mut(world, camera).pitch;
    pitch.target = target;
    pitch.elapsed = 0.0;
    pitch.duration = abs_f32(signed_angle_difference(pitch.target, pitch.current))
        * REQUEST_DURATION_FACTOR
        / speed;
    pitch.turning = true;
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

    /// F25 \[fixed\]. Stores the scale the sway's turn is multiplied by.
    #[doc(alias = "func_801163A0")]
    pub fn set_scale(&mut self, scale: f32) {
        self.scale = scale;
    }
}

/// F26 \[fixed\]. The sway's reference yaw: the yaw from the player's position
/// to `point` ([`yaw_towards_point`]) is stored at +0x28 and, when the two
/// differ in x or z, the flag at +0x2C is set (the reference holds for this
/// frame); when they do not, the original's helper stores 0.0 and the flag is
/// left as it was.
///
/// # Panics
///
/// As [`yaw_towards_point`].
#[doc(alias = "func_80116088")]
pub fn set_sway_reference<W: CameraState + PlayerWorld>(
    world: &mut W,
    camera: CameraRef,
    point: &Vec3,
) {
    let player = dynamic_of(world, camera).player();
    let position = world.player_position_of(player);
    let yaw = yaw_towards_point(&position, point);
    let sway = &mut dynamic_of_mut(world, camera).sway;
    sway.reference_yaw = yaw.unwrap_or(0.0);
    if yaw.is_some() {
        sway.has_reference_yaw = true;
    }
}

/// The speed limit, acceleration and deceleration of the sway's two approaches.
const SWAY_MAX_SPEED: f32 = 20.0;
const SWAY_ACCELERATION: f32 = 40.0;
const SWAY_DECELERATION: f32 = -10.0;

/// The yaw the sway's direction is measured from is the reference yaw turned
/// by this many degrees.
const SWAY_HALF_TURN: f32 = 180.0;

/// The part of the flat sway's second coordinate that turns the pitch.
const SWAY_PITCH_SHARE: f32 = 0.5;

/// F27 \[fixed\]. The sway applied to the camera's `rotation`, and then the
/// reference yaw cleared (`func_80116024`, which the plan merges with the
/// function it calls: K&R, the rotation passes through). The reference yaw (the
/// sway's own while it is set this frame, else the player's ideal yaw) is taken
/// from the rotation's yaw, plus a half turn; the offset
/// approaches the sway's target (the override's while it is set, 0 while the sway
/// is not enabled) by the motion profile (20, 40, -10); the flat point approaches
/// the point (minus the yaw's sine, its cosine) times the offset by the same
/// profile; the rotation's pitch gains
/// the scale times half the point's second coordinate, its yaw the scale times
/// its first; the override is cleared.
///
/// # Panics
///
/// As [`normalize_degrees`] and [`sin_cos_degrees`].
#[doc(alias = "func_80116024")]
#[doc(alias = "func_80116218")]
pub fn apply_sway<W: CameraState + PlayerWorld + EngineWorld>(
    world: &mut W,
    camera: CameraRef,
    rotation: &mut Vec3,
) {
    let (has_reference, reference_yaw, player) = {
        let dynamic = dynamic_of(world, camera);
        (
            dynamic.sway.has_reference_yaw,
            dynamic.sway.reference_yaw,
            dynamic.player(),
        )
    };
    let yaw = if has_reference {
        reference_yaw
    } else {
        world.ideal_yaw_of(player)
    };
    let yaw = normalize_degrees(rotation.y - yaw + SWAY_HALF_TURN);
    let delta = world.frame_time().delta();
    let sway = &mut dynamic_of_mut(world, camera).sway;
    let target = if sway.enabled != 0 {
        if sway.override_set {
            sway.override_target
        } else {
            sway.target
        }
    } else {
        0.0
    };
    approach_value_by_profile(
        target,
        &mut sway.offset,
        &mut sway.offset_velocity,
        SWAY_MAX_SPEED,
        SWAY_ACCELERATION,
        SWAY_DECELERATION,
        delta,
    );
    let turn = sin_cos_degrees(yaw);
    let direction = Vec2 {
        x: -turn.sin * sway.offset,
        y: turn.cos * sway.offset,
    };
    let mut position = Vec2 {
        x: sway.position[0],
        y: sway.position[1],
    };
    approach_point_by_profile(
        &direction,
        &mut position,
        &mut sway.speed,
        SWAY_MAX_SPEED,
        SWAY_ACCELERATION,
        SWAY_DECELERATION,
        delta,
    );
    sway.position = [position.x, position.y];
    rotation.x += sway.scale * (sway.position[1] * SWAY_PITCH_SHARE);
    rotation.y += sway.scale * sway.position[0];
    sway.override_set = false;
    sway.has_reference_yaw = false;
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

    #[test]
    fn the_target_stores_the_extra_point_and_value() {
        let mut target = Target {
            mode: TargetMode::HELD,
            focus: Vec3::new(1.0, 2.0, 3.0),
            ..Target::default()
        };
        target.set_extra(&Vec3::new(4.0, 5.0, 6.0), 7.0);
        assert_eq!(target.unknown_18, Vec3::new(4.0, 5.0, 6.0));
        assert_eq!(target.unknown_24, 7.0);
        assert_eq!(target.mode(), TargetMode::HELD);
        assert_eq!(target.focus, Vec3::new(1.0, 2.0, 3.0));
        assert_eq!(target.held, Vec3::default());
    }

    #[test]
    fn the_roll_gives_its_roll_and_its_factor() {
        let roll = Roll {
            lean: 1.0,
            speed: 2.0,
            factor: 3.0,
            roll: 4.0,
        };
        assert_eq!((roll.roll(), roll.factor()), (4.0, 3.0));
    }

    #[test]
    fn the_yaw_clamp_follows_the_limit_kind() {
        let limited = |limit: i32| Yaw {
            limit: YawLimit(limit),
            limit_from: 90.0,
            limit_to: 100.0,
            ..Yaw::default()
        };
        // The arc kinds hold the yaw to 90 to 100.
        for kind in [1, 2, 5] {
            assert_eq!(limited(kind).clamp(80.0), 90.0, "kind {kind}");
            assert_eq!(limited(kind).clamp(95.0), 95.0, "kind {kind}");
            assert_eq!(limited(kind).clamp(110.0), 100.0, "kind {kind}");
        }
        // Kind 3 raises a yaw before the angle to it, kind 4 lowers one beyond it.
        assert_eq!(limited(3).clamp(80.0), 90.0);
        assert_eq!(limited(3).clamp(90.0), 90.0);
        assert_eq!(limited(3).clamp(120.0), 120.0);
        assert_eq!(limited(4).clamp(80.0), 80.0);
        assert_eq!(limited(4).clamp(90.0), 90.0);
        assert_eq!(limited(4).clamp(120.0), 90.0);
        // Any other kind leaves it.
        for kind in [0, 6, -1, i32::MAX] {
            assert_eq!(limited(kind).clamp(200.0), 200.0, "kind {kind}");
        }
    }

    #[test]
    fn the_distance_clamps_to_the_frames_range() {
        let distance = Distance {
            current_min: 10.0,
            current_max: 20.0,
            min: 1.0,
            max: 2.0,
            ..Distance::default()
        };
        assert_eq!(distance.clamp(5.0), 10.0);
        assert_eq!(distance.clamp(10.0), 10.0);
        assert_eq!(distance.clamp(15.0), 15.0);
        assert_eq!(distance.clamp(20.0), 20.0);
        assert_eq!(distance.clamp(25.0), 20.0);
        assert_eq!(distance.current_range(), (10.0, 20.0));
        // A minimum above the maximum: the minimum is tested first.
        let crossed = Distance {
            current_min: 20.0,
            current_max: 10.0,
            ..Distance::default()
        };
        assert_eq!(crossed.clamp(15.0), 20.0);
        assert_eq!(crossed.clamp(25.0), 10.0);
    }

    #[test]
    fn a_point_is_too_far_beyond_one_and_a_half_times_the_maximum() {
        let distance = Distance {
            current_max: 2.0,
            ..Distance::default()
        };
        assert_eq!(distance.far_limit(), 3.0);
        let camera = Vec3::default();
        let at = |x: f32| Vec3::new(x, 0.0, 0.0);
        assert!(!distance.is_too_far(&camera, &at(2.9999998)));
        assert!(
            !distance.is_too_far(&camera, &at(3.0)),
            "the test is strict"
        );
        assert!(distance.is_too_far(&camera, &at(3.0000002)));
        assert!(!distance.is_too_far(&camera, &at(-3.0)));
        assert!(distance.is_too_far(&camera, &at(-3.0000002)));
        // The camera's position, not the point's, is the first argument's.
        assert!(distance.is_too_far(&at(10.0), &camera));
    }

    #[test]
    fn the_pitch_stores_its_band_mode_and_slope_offset() {
        let mut pitch = Pitch::default();
        pitch.set_band_mode(PitchBand(2));
        assert_eq!(pitch.band, PitchBand(2));
        pitch.set_slope_offset(5.0);
        assert!(pitch.slope_on);
        assert_eq!(pitch.slope_offset, 5.0);
        pitch.set_slope_offset(-0.0);
        assert!(!pitch.slope_on);
        assert_eq!(pitch.slope_offset.to_bits(), (-0.0f32).to_bits());
        pitch.set_slope_offset(0.0);
        assert!(!pitch.slope_on);
    }

    #[test]
    fn the_pitch_minimum_is_raised_unless_a_higher_one_is_set() {
        let mut pitch = Pitch::default();
        pitch.raise_min(5.0);
        assert!(pitch.has_min);
        assert_eq!(pitch.min, 5.0);
        // A minimum above the new one stays.
        pitch.raise_min(3.0);
        assert_eq!(pitch.min, 5.0);
        // An equal or lower one is replaced, which is the same for equal.
        pitch.raise_min(8.0);
        assert_eq!(pitch.min, 8.0);
        // A maximum that is set holds the minimum down.
        let mut held = Pitch {
            has_max: true,
            max: 4.0,
            ..Pitch::default()
        };
        held.raise_min(9.0);
        assert_eq!((held.min, held.has_min), (4.0, true));
        // An unset minimum is replaced whatever it holds.
        let mut stale = Pitch {
            min: 100.0,
            ..Pitch::default()
        };
        stale.raise_min(1.0);
        assert_eq!((stale.min, stale.has_min), (1.0, true));
        // Equal to the set minimum: stored again, the same value.
        let mut equal = Pitch {
            has_min: true,
            min: 2.0,
            has_max: true,
            max: 1.0,
            ..Pitch::default()
        };
        equal.raise_min(2.0);
        assert_eq!(
            equal.min, 1.0,
            "the maximum holds a minimum that is not above"
        );
    }

    #[test]
    fn the_pitch_maximum_is_lowered_unless_a_lower_one_is_set() {
        let mut pitch = Pitch::default();
        pitch.lower_max(5.0);
        assert!(pitch.has_max);
        assert_eq!(pitch.max, 5.0);
        pitch.lower_max(8.0);
        assert_eq!(pitch.max, 5.0);
        pitch.lower_max(3.0);
        assert_eq!(pitch.max, 3.0);
        let mut held = Pitch {
            has_min: true,
            min: 4.0,
            ..Pitch::default()
        };
        held.lower_max(1.0);
        assert_eq!((held.max, held.has_max), (4.0, true));
        let mut stale = Pitch {
            max: -100.0,
            ..Pitch::default()
        };
        stale.lower_max(1.0);
        assert_eq!((stale.max, stale.has_max), (1.0, true));
    }

    #[test]
    fn the_sway_scale_is_stored() {
        let mut sway = Sway::default();
        sway.set_scale(2.5);
        assert_eq!(sway.scale, 2.5);
        assert_eq!(sway.offset, 0.0);
    }
}
