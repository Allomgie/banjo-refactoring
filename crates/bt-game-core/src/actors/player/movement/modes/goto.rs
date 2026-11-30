//! The goto mode.
//!
//! Declared by wave 4c's step K0-D; the plan `4c/g4/movement_physics.md` fills it in step by step.
//! Step K0-b (core, level 0) ported `bamovegoto_entrypoint_6` (enter) and `bamovegoto_entrypoint_12`
//! (the destination); the rest of the plan (wave 4c, `g4/movement_physics`) ports the other entry
//! points of `bamovegoto` (`_0` to `_4`, `_7` to `_11`, `_13`, `_14`).
//!
//! The decomp calls the point the walk starts from `target` (+0x58) and the point it goes to `start`
//! (+0x64); the step interpolates from the first to the second and arrives at the second, so the
//! port names them `origin` and `destination` (plan N2).
//!
//! The step's hook `on_step` takes the position as `&mut Vec3` (R-hook): the position is stored before
//! the call, passed as a copy and stored again afterwards, so a hook that moves the point is seen as
//! the original's, but one that reads the player's position through the world while it runs sees the
//! stored one (assumption \[A\]: the game's hooks only look at the point they are given).

use crate::actors::framework::world::EngineWorld;
use crate::actors::player::movement::physics::{
    GotoEasing, GotoMove, GotoPhase, GotoStepHook, set_physics_mode,
};
use crate::actors::player::{Player, PlayerPhysicsMode, PlayerSlot, PlayersState};
use bt_core::math::scalar::{lerp, remap_clamped};
use bt_core::math::vec3::{self, Vec3};
use bt_render::animation::AnimationEvaluator;

impl<W> GotoMove<W> {
    /// Enters the mode: the walk is idle (phase 0; `bamovegoto_entrypoint_6`).
    #[doc(alias = "bamovegoto_entrypoint_6")]
    pub fn enter(&mut self) {
        self.phase = GotoPhase::Idle;
    }

    /// Sets the point the walk goes to (`bamovegoto_entrypoint_12`; the original's definition omits the
    /// vector it copies: the caller's second argument).
    #[doc(alias = "bamovegoto_entrypoint_12")]
    pub fn set_destination(&mut self, point: &Vec3) {
        self.destination = *point;
    }
}

impl<W> GotoMove<W> {
    /// Resets the mode's block: no hooks, no speed, timed, no gravity, idle, a duration of 1 and the
    /// time 0, both points cleared (`bamovegoto_entrypoint_0`).
    #[doc(alias = "bamovegoto_entrypoint_0")]
    pub fn reset(&mut self) {
        self.easing = None;
        self.on_step = None;
        self.speed = 0.0;
        self.timed = 1;
        self.gravity = 0;
        self.phase = GotoPhase::Idle;
        self.duration = 1.0;
        self.time = 0.0;
        vec3::clear(&mut self.origin);
        vec3::clear(&mut self.destination);
    }

    /// How long the timed walk has been going (`bamovegoto_entrypoint_2`; no caller in the game).
    #[doc(alias = "bamovegoto_entrypoint_2")]
    pub fn time(&self) -> f32 {
        self.time
    }

    /// The distance from the origin to the destination (`bamovegoto_entrypoint_3`; the original
    /// declares no result, its callers read the distance's register).
    #[doc(alias = "bamovegoto_entrypoint_3")]
    pub fn distance_left(&self) -> f32 {
        vec3::distance(&self.origin, &self.destination)
    }

    /// Whether the walk has arrived (`bamovegoto_entrypoint_4`).
    #[doc(alias = "bamovegoto_entrypoint_4")]
    pub fn arrived(&self) -> bool {
        self.phase == GotoPhase::Arrived
    }

    /// Sets the duration of the timed walk (`bamovegoto_entrypoint_7`; declared `int`, it returns
    /// nothing).
    #[doc(alias = "bamovegoto_entrypoint_7")]
    pub fn set_duration(&mut self, duration: f32) {
        self.duration = duration;
    }

    /// Sets the speed of the walk (`bamovegoto_entrypoint_8`; declared `int`, it returns nothing).
    #[doc(alias = "bamovegoto_entrypoint_8")]
    pub fn set_speed(&mut self, speed: f32) {
        self.speed = speed;
    }

    /// Sets whether the walk is timed (1) or at a speed, as the byte comes (`bamovegoto_entrypoint_9`).
    #[doc(alias = "bamovegoto_entrypoint_9")]
    pub fn set_timed(&mut self, value: u8) {
        self.timed = value;
    }

    /// Sets whether gravity acts on the walk at a speed, as the byte comes
    /// (`bamovegoto_entrypoint_10`).
    #[doc(alias = "bamovegoto_entrypoint_10")]
    pub fn set_gravity(&mut self, value: u8) {
        self.gravity = value;
    }

    /// Sets the easing and the step's hook (`bamovegoto_entrypoint_11`).
    #[doc(alias = "bamovegoto_entrypoint_11")]
    pub fn set_hooks(&mut self, easing: Option<GotoEasing<W>>, on_step: Option<GotoStepHook<W>>) {
        self.easing = easing;
        self.on_step = on_step;
    }
}

impl<W: AnimationEvaluator> Player<W> {
    /// The walk has arrived: the player is put at the destination, which is also the work position
    /// (`bamovegoto_entrypoint_1`).
    #[doc(alias = "bamovegoto_entrypoint_1")]
    pub fn arrive(&mut self) {
        let destination = self.physics.goto.destination;
        vec3::copy(&mut self.physics.position, &destination);
        self.position.set(&destination);
        self.physics.set_goto_phase(GotoPhase::Arrived);
    }
}

/// Starts the walk: the physics mode is the goto's, the phase is the timed walk's start when the walk
/// is timed (the byte is exactly 1) and the speed walk's start otherwise (`bamovegoto_entrypoint_13`).
#[doc(alias = "bamovegoto_entrypoint_13")]
pub fn start_goto<W: PlayersState>(world: &mut W, player: PlayerSlot) {
    set_physics_mode(world, player, PlayerPhysicsMode::GOTO);
    let physics = &mut world.player_mut(player).physics;
    let phase = if physics.goto.timed == 1 {
        GotoPhase::StartTimed
    } else {
        GotoPhase::StartAtSpeed
    };
    physics.set_goto_phase(phase);
}

/// The frame's step of the walk (`bamovegoto_entrypoint_14`): by phase, the timed walk's start and
/// its interpolation, the speed walk's start and its steps; idle and arrived do nothing.
#[doc(alias = "bamovegoto_entrypoint_14")]
pub fn goto_step<W: PlayersState + EngineWorld>(world: &mut W, player: PlayerSlot) {
    match world.player(player).physics.goto.phase {
        GotoPhase::StartTimed => {
            let player = world.player_mut(player);
            let here = player.position.get();
            let physics = &mut player.physics;
            physics.goto.origin = here;
            if physics.goto.speed != 0.0 {
                let mut delta = Vec3::default();
                vec3::subtract(&mut delta, &physics.goto.destination, &physics.goto.origin);
                physics.goto.duration = vec3::length_xz(&delta) / physics.goto.speed;
            }
            physics.goto.time = 0.0;
            physics.set_velocity(None);
            physics.set_target_speed(0.0);
            physics.set_goto_phase(GotoPhase::Timed);
        }
        GotoPhase::Timed => timed_step(world, player),
        GotoPhase::StartAtSpeed => {
            let player = world.player_mut(player);
            let here = player.position.get();
            player.physics.goto.origin = here;
            player.physics.set_goto_phase(GotoPhase::AtSpeed);
        }
        GotoPhase::AtSpeed => speed_step(world, player),
        GotoPhase::Idle | GotoPhase::Arrived => {}
    }
}

/// One step of the timed walk: the time advances, the eased parameter interpolates from the origin to
/// the destination, the hook sees the point, the velocity is the move over the frame's time.
fn timed_step<W: PlayersState + EngineWorld>(world: &mut W, player: PlayerSlot) {
    let delta = world.frame_time().delta();
    let physics = &mut world.player_mut(player).physics;
    physics.goto.time += delta;
    let t = remap_clamped(physics.goto.time, 0.0, physics.goto.duration, 0.0, 1.0);
    let (easing, on_step) = (physics.goto.easing, physics.goto.on_step);
    let eased = match easing {
        Some(easing) => easing(world, player, t),
        None => t,
    };
    let delta = world.frame_time().delta();
    let physics = &mut world.player_mut(player).physics;
    let before = physics.position;
    let goto = &physics.goto;
    let mut point = Vec3::new(
        lerp(eased, goto.origin.x, goto.destination.x),
        lerp(eased, goto.origin.y, goto.destination.y),
        lerp(eased, goto.origin.z, goto.destination.z),
    );
    physics.position = point;
    if let Some(hook) = on_step {
        hook(world, player, &mut point, t);
        world.player_mut(player).physics.position = point;
    }
    let physics = &mut world.player_mut(player).physics;
    vec3::subtract(&mut physics.velocity, &point, &before);
    vec3::scale_assign(&mut physics.velocity, 1.0 / delta);
    let speed = vec3::length(&physics.velocity);
    physics.set_target_speed(speed);
    if t == 1.0 {
        physics.set_goto_phase(GotoPhase::Arrived);
    }
}

/// One step of the walk at a speed: straight on to the destination, with gravity when it is on.
fn speed_step<W: PlayersState + EngineWorld>(world: &mut W, player: PlayerSlot) {
    let delta = world.frame_time().delta();
    let physics = &mut world.player_mut(player).physics;
    let mut to_destination = Vec3::default();
    vec3::subtract(
        &mut to_destination,
        &physics.goto.destination,
        &physics.position,
    );
    to_destination.y = 0.0;
    if vec3::length_xz(&to_destination) <= physics.goto.speed * delta {
        physics.set_goto_phase(GotoPhase::Arrived);
    } else {
        vec3::set_length(&mut to_destination, physics.goto.speed);
    }
    physics.velocity.x = to_destination.x;
    physics.velocity.z = to_destination.z;
    if physics.goto.gravity != 0 {
        physics.velocity.y += physics.gravity * delta;
        if physics.velocity.y < physics.terminal_velocity {
            physics.velocity.y = physics.terminal_velocity;
        }
    }
    vec3::scale_into(&mut physics.step, &physics.velocity, delta);
    let speed = vec3::length(&physics.velocity);
    physics.set_target_speed(speed);
    vec3::add_assign(&mut physics.position, &physics.step);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reset_leaves_an_idle_timed_walk_of_one_second() {
        let mut goto = GotoMove::<()> {
            speed: 5.0,
            gravity: 1,
            phase: GotoPhase::AtSpeed,
            destination: Vec3::new(1.0, 2.0, 3.0),
            ..GotoMove::default()
        };
        goto.reset();
        assert_eq!((goto.timed, goto.gravity), (1, 0));
        assert_eq!(goto.phase, GotoPhase::Idle);
        assert_eq!((goto.duration, goto.time, goto.speed), (1.0, 0.0, 0.0));
        assert_eq!(goto.destination, Vec3::default());
        assert!(goto.easing.is_none() && goto.on_step.is_none());
    }

    #[test]
    fn the_distance_left_is_the_distance_between_the_points() {
        let goto = GotoMove::<()> {
            origin: Vec3::new(1.0, 1.0, 1.0),
            destination: Vec3::new(4.0, 5.0, 1.0),
            ..GotoMove::default()
        };
        assert_eq!(goto.distance_left(), 5.0);
    }

    #[test]
    fn the_flags_are_stored_as_the_byte_comes() {
        let mut goto = GotoMove::<()>::default();
        goto.set_timed(7);
        goto.set_gravity(255);
        assert_eq!((goto.timed, goto.gravity), (7, 255));
    }
}
