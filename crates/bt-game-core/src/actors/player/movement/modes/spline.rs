//! The spline mode.
//!
//! Declared by wave 4c's step K0-D; the plan `4c/g4/movement_physics.md` fills it in step by step.
//! Step K0-b (core, level 0) ported `bamovespline_entrypoint_4` (on the path), `_5` (leave: nothing),
//! `_6` (enter), `_7` (set the path), `_8` and `_9` (the phase changes) and `func_808000F4_bamovespline`
//! (the phase); the rest of the plan (wave 4c, `g4/movement_physics`) ports the drive and the two
//! phases that move (`func_80800000_bamovespline`, `func_80800374_bamovespline`,
//! `func_8080057C_bamovespline`), the step (`_10`) and the queries (`_0` to `_3`).
//!
//! The decomp's `unk_91`, `unk_92` and `start_pos` are `at_end`, `side_flag` and `approach_from`
//! (plan N4). The path is the 4b path of the player's `path` id; its point at a parameter, its
//! tangent, the parameter moved on along it and the parameter nearest to a point come from
//! [`PathWorld`] (the original reaches them through `func_800D7520` and `func_800C7A68` and its
//! siblings). With a path of fewer than two points those panic in 4b's module.

use crate::actors::framework::world::EngineWorld;
use crate::actors::player::input::PlayerInputWorld;
use crate::actors::player::movement::physics::{SplineMove, SplinePhase};
use crate::actors::player::movement::traction::PropertyDefaultsAccess;
use crate::actors::player::{Player, PlayerSlot, PlayersState};
use crate::subsystems::paths::{PathId, PathWorld};
use bt_core::math::angle::{signed_angle_difference, yaw_between_points};
use bt_core::math::scalar::{abs_f32, zero_small_components};
use bt_core::math::trig::normalize_degrees;
use bt_core::math::vec3::{self, Vec3};
use bt_render::animation::AnimationEvaluator;

impl<W: AnimationEvaluator> Player<W> {
    /// Sets the spline mode's phase: resetting clears the end and side flags and the step;
    /// approaching remembers where the approach starts (`func_808000F4_bamovespline`).
    #[doc(alias = "func_808000F4_bamovespline")]
    pub fn set_spline_phase(&mut self, phase: SplinePhase) {
        let position = self.position.get();
        let spline = &mut self.physics.spline;
        match phase {
            SplinePhase::Reset => {
                spline.at_end = false;
                spline.side_flag = false;
                spline.step = 0.0;
            }
            SplinePhase::Approach => spline.approach_from = position,
            _ => {}
        }
        spline.phase = phase;
    }
}

impl<W: AnimationEvaluator> Player<W> {
    /// Enters the mode: the phase is cleared, then reset (`bamovespline_entrypoint_6`).
    #[doc(alias = "bamovespline_entrypoint_6")]
    pub fn enter_spline(&mut self) {
        self.physics.spline.phase = SplinePhase::Off;
        self.set_spline_phase(SplinePhase::Reset);
    }

    /// Leaves the path: the movement looks for the nearest parameter again
    /// (`bamovespline_entrypoint_8`).
    #[doc(alias = "bamovespline_entrypoint_8")]
    pub fn leave_path(&mut self) {
        self.set_spline_phase(SplinePhase::Find);
    }

    /// Follows the path from a progress (`bamovespline_entrypoint_9`).
    #[doc(alias = "bamovespline_entrypoint_9")]
    pub fn enter_path_at(&mut self, progress: f32) {
        self.physics.spline.progress = progress;
        self.set_spline_phase(SplinePhase::Follow);
    }
}

/// Leaves the mode: the original does nothing (`bamovespline_entrypoint_5`; kept as the entry point,
/// the mode change calls it).
#[doc(alias = "bamovespline_entrypoint_5")]
pub fn leave_spline() {}

impl SplineMove {
    /// Whether the movement follows the path (phase 4).
    #[doc(alias = "bamovespline_entrypoint_4")]
    pub fn on_path(&self) -> bool {
        self.phase == SplinePhase::Follow
    }

    /// Sets the path to move along (the identifier of 4b's paths).
    #[doc(alias = "bamovespline_entrypoint_7")]
    pub fn set_path(&mut self, path: i16) {
        self.path = path;
    }

    /// Whether the movement ran off the path's end (`bamovespline_entrypoint_2`; the decomp's `unk_91`).
    #[doc(alias = "bamovespline_entrypoint_2")]
    pub fn at_end(&self) -> bool {
        self.at_end
    }

    /// Whether the approach is turned away from the path by more than 40 degrees, and the
    /// following is at the path's start going back (`bamovespline_entrypoint_3`; the decomp's
    /// `unk_92`).
    #[doc(alias = "bamovespline_entrypoint_3")]
    pub fn side_flag(&self) -> bool {
        self.side_flag
    }
}

/// The 4b path of the player's spline movement.
fn path_of<W: AnimationEvaluator>(player: &Player<W>) -> PathId {
    PathId(i32::from(player.physics.spline.path))
}

/// The direction of the path the player moves along (`bamovespline_entrypoint_0`): the path's
/// tangent at the progress while the movement follows the path, straight up otherwise.
#[doc(alias = "bamovespline_entrypoint_0")]
pub fn path_tangent<W: PlayersState + PathWorld>(world: &mut W, player: PlayerSlot) -> Vec3 {
    let spline = world.player(player).physics.spline;
    if spline.phase == SplinePhase::Follow {
        return world.path_tangent(PathId(i32::from(spline.path)), spline.progress);
    }
    Vec3::new(0.0, 1.0, 0.0)
}

/// Whether the player moves backwards along the path within a radius of its start
/// (`bamovespline_entrypoint_1`).
#[doc(alias = "bamovespline_entrypoint_1")]
pub fn near_path_start<W: PlayersState + PathWorld>(
    world: &mut W,
    player: PlayerSlot,
    radius: f32,
) -> bool {
    let spline = world.player(player).physics.spline;
    if spline.phase != SplinePhase::Follow || spline.step >= 0.0 {
        return false;
    }
    let path = PathId(i32::from(spline.path));
    let current = world.path_position(path, spline.progress);
    let start = world.path_position(path, 0.0);
    vec3::distance_squared(&current, &start) < radius * radius
}

/// The velocity along the aimed yaw, as the walk's, but without the scale and with the property
/// table's entry 2 for the traction (`func_80800000_bamovespline`).
#[doc(alias = "func_80800000_bamovespline")]
pub fn spline_drive<W: PlayersState + EngineWorld + PropertyDefaultsAccess>(
    world: &mut W,
    player: PlayerSlot,
) {
    let traction = world.property_defaults().value(2);
    let delta = world.frame_time().delta();
    let physics = &mut world.player_mut(player).physics;
    vec3::set_xz_direction(
        &mut physics.target_velocity,
        physics.target_yaw,
        physics.target_speed,
    );
    let horizontal_velocity = Vec3::new(physics.velocity.x, 0.0, physics.velocity.z);
    let mut target = physics.target_velocity;
    target.y = 0.0;
    let mut scaled_target = Vec3::default();
    vec3::scale_into(&mut scaled_target, &target, traction);
    let mut scaled_velocity = Vec3::default();
    vec3::scale_into(&mut scaled_velocity, &horizontal_velocity, traction);
    vec3::subtract_assign(&mut scaled_target, &scaled_velocity);
    vec3::scale_assign(&mut scaled_target, delta * 30.0);
    vec3::add_assign(&mut physics.velocity, &scaled_target);
    let mut velocity = [physics.velocity.x, physics.velocity.y, physics.velocity.z];
    zero_small_components(&mut velocity, 0.0001);
    physics.velocity = Vec3::new(velocity[0], velocity[1], velocity[2]);
}

/// The approach phase: the aimed yaw follows the stick's side of the path, the player moves from
/// where it started towards the path's point at the progress, and the phase ends when the player
/// has gone past that point's distance (`func_80800374_bamovespline`).
#[doc(alias = "func_80800374_bamovespline")]
pub fn spline_approach<W>(world: &mut W, player: PlayerSlot)
where
    W: PlayersState + EngineWorld + PathWorld + PlayerInputWorld + PropertyDefaultsAccess,
{
    let spline = world.player(player).physics.spline;
    let path = PathId(i32::from(spline.path));
    let start = spline.approach_from;
    let path_position = world.path_position(path, spline.progress);
    let path_yaw = yaw_between_points(&start, &path_position);
    if world.player(player).stick.distance() != 0.0 {
        let stick = world.stick_angle_in_view(player);
        let difference = signed_angle_difference(path_yaw, stick);
        let yaw = if abs_f32(difference) < 90.0 {
            path_yaw
        } else {
            normalize_degrees(path_yaw + 180.0)
        };
        world.player_mut(player).physics.set_target_yaw(yaw);
    }
    spline_drive(world, player);
    let delta = world.frame_time().delta();
    let physics = &mut world.player_mut(player).physics;
    let yaw_difference = signed_angle_difference(path_yaw, physics.target_yaw);
    physics.spline.side_flag = abs_f32(yaw_difference) > 40.0;
    let step = vec3::length_xz(&physics.velocity) * delta;
    physics.spline.step = step;
    vec3::subtract(&mut physics.step, &path_position, &start);
    vec3::set_length(&mut physics.step, step);
    if abs_f32(yaw_difference) > 90.0 {
        vec3::scale_assign(&mut physics.step, -1.0);
    }
    vec3::add_assign(&mut physics.position, &physics.step);
    if vec3::distance(&path_position, &start) < vec3::distance(&physics.position, &start) {
        world
            .player_mut(player)
            .set_spline_phase(SplinePhase::Follow);
    }
}

/// The follow phase: the aimed yaw follows the stick, the progress moves on by the horizontal speed
/// (backwards when the aimed yaw is past 180 degrees), the end flags are set, and the position is the
/// path's point at the new progress (`func_8080057C_bamovespline`).
#[doc(alias = "func_8080057C_bamovespline")]
pub fn spline_follow<W>(world: &mut W, player: PlayerSlot)
where
    W: PlayersState + EngineWorld + PathWorld + PropertyDefaultsAccess,
{
    let stick = &world.player(player).stick;
    let (distance, angle) = (stick.distance(), stick.angle());
    if distance != 0.0 {
        world.player_mut(player).physics.set_target_yaw(angle);
    }
    spline_drive(world, player);
    let spline = world.player(player).physics.spline;
    let path = PathId(i32::from(spline.path));
    let previous = world.path_position(path, spline.progress);
    let physics = &world.player(player).physics;
    let mut step = vec3::length_xz(&physics.velocity);
    if physics.target_yaw() > 180.0 {
        step = -step;
    }
    let progress = world.advance_path_parameter(path, spline.progress, step);
    let position = world.path_position(path, progress);
    let physics = &mut world.player_mut(player).physics;
    physics.spline.progress = progress;
    physics.spline.step = step;
    physics.spline.at_end = step > 0.0 && progress == 1.0;
    physics.spline.side_flag = step < 0.0 && progress == 0.0;
    physics.position = position;
    vec3::subtract(&mut physics.step, &position, &previous);
}

/// The frame's step of the spline movement (`bamovespline_entrypoint_10`): the phase 2 finds the
/// progress nearest to the player and goes on to the approach, the phase 3 approaches, the phase 4
/// follows.
#[doc(alias = "bamovespline_entrypoint_10")]
pub fn spline_step<W>(world: &mut W, player: PlayerSlot)
where
    W: PlayersState + EngineWorld + PathWorld + PlayerInputWorld + PropertyDefaultsAccess,
{
    match world.player(player).physics.spline.phase {
        SplinePhase::Find => {
            let here = world.player(player).position.get();
            let path = path_of(world.player(player));
            let progress = world.path_parameter(path, &here);
            let player = world.player_mut(player);
            player.physics.spline.progress = progress;
            player.set_spline_phase(SplinePhase::Approach);
        }
        SplinePhase::Approach => spline_approach(world, player),
        SplinePhase::Follow => spline_follow(world, player),
        SplinePhase::Off | SplinePhase::Reset => {}
    }
}
