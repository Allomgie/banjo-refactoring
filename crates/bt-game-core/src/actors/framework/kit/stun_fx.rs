//! `su/baddie/fx.c` (the stun effect): wave 4a, group 1 (`presentation.md`,
//! part `sound_shadow` of the rest). Ports `subaddiefx_entrypoint_0`
//! ([`update_stun_fx`]); `_1` (the stop) is [`stop_stun_fx`](super::audio::stop_stun_fx) in
//! [`audio`](super::audio), where the mapping puts it. The effect's shared
//! sound is [`StunSound`](crate::actors::framework::state::StunSound), in
//! [`state`](crate::actors::framework::state).
//!
//! A stunned actor gets two rings of four particles that turn in opposite
//! directions around a bone (or above the actor), bobbing on sines, and one
//! loop sound shared by all stunned actors, kept at the one nearest the
//! camera and counted by its users.
//!
//! - **\[E\]** The effect's state of one actor is a word of the kind's own
//!   block (the angles of the two rings in 15 bits each and a two-bit count
//!   of whether the actor is counted among the sound's users) and two
//!   halfwords (the rings' phases). [`StunFx`] has a field for each; the
//!   kind's adapter packs them.
//! - **\[G, reachable\]** `subaddiefx_entrypoint_0` computes both new phases
//!   and writes both into the **first** phase field, so the second phase
//!   field keeps its value and the second ring's bob restarts from the
//!   value it had. The port does the same ([`update_stun_fx`] stores
//!   `first_phase` twice).
//! - **\[E\]** The original takes the bone's point from
//!   `_subaddieskeleton_entrypoint_2` (the point of the actor's drawn model).
//!   That function is the other part of the plan's (`kit::skeleton`, F64)
//!   and was not on main when this unit was ported: [`DrawnPoints`] stands
//!   for it, and the coordinator replaces the bound by the function at
//!   integration.
//! - **\[E\]** The bound of the plan (`ResourceWorld`) is narrowed to what
//!   the function reaches ([`ModelWorld`] through the measuring of the
//!   model); a `ResourceWorld` satisfies it.

use super::audio::{KitScripts, update_source};
use crate::actors::framework::array::ActorIndex;
use crate::actors::framework::markers::MarkerId;
use crate::actors::framework::metrics::{scaled_model_height, scaled_model_radius};
use crate::actors::framework::world::{
    ActorWorld, CameraWorld, EngineWorld, ModelWorld, ParticleWorld, SoundWorld,
};
use bt_core::math::float::truncate_to_i32;
use bt_core::math::trig::{normalize_degrees, sin_degrees};
use bt_core::math::vec3::{Vec3, add, distance_squared, set_xz_direction};

/// One actor's stun effect (the 8 bytes `subaddiefx_entrypoint_0` keeps in
/// the kind's block).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct StunFx {
    /// The first ring's angle in degrees (a signed field of 15 bits).
    pub first_angle: i16,
    /// The second ring's angle in degrees (a signed field of 15 bits).
    pub second_angle: i16,
    /// Whether the actor is counted among the shared sound's users (a field
    /// of two bits, O1: only 0 and 1 are stored, either bit counts).
    pub counted: u8,
    /// The first ring's bob phase, in 8.8 fixed point.
    pub first_phase: i16,
    /// The second ring's bob phase, in 8.8 fixed point.
    pub second_phase: i16,
}

/// The point of a bone of the actor's drawn model (`kit::skeleton`'s
/// `drawn_point`, F64; see the module's \[E\]). The original's
/// `_subaddieskeleton_entrypoint_2`; its answer is `None` for a marker that
/// is not drawn in this frame or has no such point.
pub trait DrawnPoints {
    /// The point `point` of the model of a marker, if it is drawn.
    fn drawn_point(&mut self, marker: MarkerId, point: i32) -> Option<Vec3>;
}

/// The number of particles in each ring.
const RING_PARTICLES: u32 = 4;
/// The angle between two particles of a ring, in degrees.
const RING_STEP: f32 = 90.0;
/// How far the second ring lies outside the first, in units.
const SECOND_RING_EXTRA: f32 = 40.0;
/// The first ring's turn per second, in degrees.
const FIRST_RING_SPEED: f32 = 390.0;
/// The second ring's turn per second, in degrees (against the first).
const SECOND_RING_SPEED: f32 = 430.0;
/// The bob's speed in phase per second, for each ring.
const BOB_SPEEDS: [f32; 2] = [100.0, 150.0];
/// The height of the bob, in units.
const BOB_HEIGHT: f32 = 30.0;

/// The value of a signed field of 15 bits from a number: its low 15 bits,
/// sign-extended.
fn field_15(value: i32) -> i16 {
    (((value as u32) << 17) as i32 >> 17) as i16
}

/// Runs the stun effect of an actor for a frame: finds the centre of the
/// rings (the point of the bone, else a spot above the actor), puts two rings
/// of four particles around it if the actor was drawn in this frame and
/// turns them, and keeps the shared loop sound at the user nearest the camera
/// and counts the actor among its users (`subaddiefx_entrypoint_0`).
///
/// # Panics
///
/// As [`scaled_model_radius`], and if an angle or a phase does not fit an
/// `i32` (the console's float conversion stops there; nothing of the frame's
/// state is stored then).
#[doc(alias = "subaddiefx_entrypoint_0")]
pub fn update_stun_fx<W>(world: &mut W, actor: ActorIndex, bone: Option<i32>, state: &mut StunFx)
where
    W: ActorWorld
        + ModelWorld
        + EngineWorld
        + ParticleWorld
        + SoundWorld
        + CameraWorld
        + DrawnPoints,
{
    let model_radius = scaled_model_radius(world, actor);
    let radius = world.actors().get(actor).collision_scale() * model_radius;
    let marker = world
        .actors()
        .get(actor)
        .marker
        .expect("the actor has a marker");
    let point = real_bone(bone).and_then(|bone| world.drawn_point(marker, bone));
    let centre = match point {
        Some(point) => point,
        None => {
            let height = scaled_model_height(world, actor);
            let mut centre = world.actors().get(actor).position;
            centre.y += 0.8 * height;
            centre
        }
    };
    if world.actors().get(actor).activity.drawn_this_frame() {
        emit_stun_rings(world, &centre, radius, state);
    }
    let positional = world.actors().get(actor).territory.sounds_are_positional();
    let shared = world.framework().kit.stun_sound;
    let position = if shared.users == 0 || !shared.placed {
        centre
    } else {
        let camera = world.camera_position();
        nearer_to(&camera, centre, shared.position)
    };
    {
        let shared = &mut world.framework_mut().kit.stun_sound;
        shared.position = position;
        if shared.users == 0 || !shared.placed {
            shared.placed = true;
        }
    }
    let source = update_source(
        world,
        shared.source,
        &position,
        true,
        KitScripts::FOURTH,
        positional,
    );
    let shared = &mut world.framework_mut().kit.stun_sound;
    shared.source = source;
    if state.counted == 0 {
        state.counted = 1;
        shared.users = shared.users.wrapping_add(1);
    }
}

/// Puts the two rings of the effect around a centre and turns them: per
/// quarter turn one particle of the first ring and one of the second, in that
/// order (the second ring's extra radius is 0 for the first pair only, as the
/// original's loop sets it after the first pair), then the new angles and
/// phases. The second phase is never stored (see the module's \[G\]).
fn emit_stun_rings<W>(world: &mut W, centre: &Vec3, radius: f32, state: &mut StunFx)
where
    W: EngineWorld + ParticleWorld,
{
    let mut extra_radius = 0.0;
    let delta = world.frame_time().delta();
    let mut first_bob = f32::from(state.first_phase) * 0.003_906_25;
    let mut second_bob = f32::from(state.second_phase) * 0.003_906_25;
    let first = world.slot_emitter(0x15);
    let second = world.slot_emitter(0x16);
    world.set_emitter_asset(first, 0x9E0);
    world.set_emitter_asset(second, 0x9E9);
    let mut angle = 0.0;
    for _ in 0..RING_PARTICLES {
        for (ring, (emitter, ring_angle, bob)) in [
            (first, state.first_angle, first_bob),
            (second, state.second_angle, second_bob),
        ]
        .into_iter()
        .enumerate()
        {
            let mut offset = Vec3::ZERO;
            set_xz_direction(
                &mut offset,
                f32::from(ring_angle) + angle,
                radius + extra_radius,
            );
            if ring == 1 {
                extra_radius = SECOND_RING_EXTRA;
            }
            let mut position = Vec3::ZERO;
            add(&mut position, centre, &offset);
            let value = sin_degrees(bob + angle);
            position.y += BOB_HEIGHT * value;
            world.run_particle_script(
                emitter,
                Some(&position),
                None,
                1.0,
                KitScripts::STUN_PARTICLES,
            );
        }
        angle += RING_STEP;
    }
    let first_angle = truncate_to_i32(normalize_degrees(
        f32::from(state.first_angle) + FIRST_RING_SPEED * delta,
    ));
    state.first_angle = field_15(first_angle);
    let second_angle = truncate_to_i32(normalize_degrees(
        f32::from(state.second_angle) - SECOND_RING_SPEED * delta,
    ));
    state.second_angle = field_15(second_angle);
    first_bob += delta * BOB_SPEEDS[0];
    second_bob += delta * BOB_SPEEDS[1];
    state.first_phase = truncate_to_i32(256.0 * first_bob) as i16; // lint: allow(float-as-int) truncate_to_i32, then the halfword store keeps the low 16 bits
    // The original stores the second ring's phase in the first field as well.
    state.first_phase = truncate_to_i32(256.0 * second_bob) as i16; // lint: allow(float-as-int) as above
}

/// The bone of the call: the original's -1 is no bone (the port's `None`;
/// a `Some(-1)` is read as the original reads it).
fn real_bone(bone: Option<i32>) -> Option<i32> {
    bone.filter(|&bone| bone != -1)
}

/// Of two positions the one nearer to the camera; the shared one when the
/// distances are equal.
fn nearer_to(camera: &Vec3, user: Vec3, shared: Vec3) -> Vec3 {
    if distance_squared(camera, &user) < distance_squared(camera, &shared) {
        user
    } else {
        shared
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(x: f32, y: f32) -> Vec3 {
        Vec3 { x, y, z: 0.0 }
    }

    #[test]
    fn the_original_s_minus_one_is_no_bone() {
        assert_eq!(real_bone(None), None);
        assert_eq!(real_bone(Some(-1)), None);
        assert_eq!(real_bone(Some(0)), Some(0));
        assert_eq!(real_bone(Some(5)), Some(5));
    }

    #[test]
    fn the_shared_sound_stays_when_the_distances_are_equal() {
        let camera = at(0.0, 0.0);
        assert_eq!(nearer_to(&camera, at(0.0, 5.0), at(3.0, 4.0)), at(3.0, 4.0));
        assert_eq!(nearer_to(&camera, at(0.0, 4.0), at(3.0, 4.0)), at(0.0, 4.0));
        assert_eq!(nearer_to(&camera, at(0.0, 6.0), at(3.0, 4.0)), at(3.0, 4.0));
    }

    #[test]
    fn a_field_of_fifteen_bits_is_signed() {
        assert_eq!(field_15(0), 0);
        assert_eq!(field_15(360), 360);
        assert_eq!(field_15(0x3FFF), 0x3FFF);
        assert_eq!(field_15(0x4000), -0x4000);
        assert_eq!(field_15(-1), -1);
        assert_eq!(field_15(0x8000), 0);
    }
}
