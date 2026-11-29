//! The dust (`Dust`, `overlays/ba/dust.c`): puffs of the smoke emitter at the player's feet: a trail
//! paced by step timer 8, alternating or cycling sides, behind, low, in rings, the skid's, a burst
//! of eight, and the landing's two rings.
//!
//! Wave 4c's step K0-D declared the block; the rest of the plan `4c/g5/breath_and_dust.md` ports the
//! functions: the lifecycle steps ([`init_dust`], [`Player::set_dust_mode`], [`update_dust`]), the
//! trail ([`update_trail`], [`update_idle`]) and the puffs ([`spawn_puff`], [`puff_behind`], and the
//! eight thin ones of the plan's F10). The size function `badust_entrypoint_0` is dropped (D-20).
//! The overlay's resident entry points `_badust_entrypoint_N` are 8-byte stubs and carry the
//! aliases of the overlay's functions beside their own names.
//!
//! Equivalence decisions:
//!
//! * `badust_entrypoint_13` calls `func_80800010_badust` without its argument; the player is still
//!   in `$a0` then, so the port passes the player \[D\].
//! * The velocity of a puff goes to halfwords: the float is converted to an integer
//!   ([`truncate_to_i32`]: a value of 2^31 or more stops the game) and the low half is kept, so a
//!   velocity from 2^15 up wraps (`as i16`).
//! * A puff whose lifetime is 0 gets the frame rate `19 / 0 = ∞`: no trap, as in the original.
//! * `badust_entrypoint_2` and `badust_entrypoint_4` share the emitter's calls
//!   (`emit_smoke`, preferred by the plan's O7): the emitter, the velocity box, the acceleration
//!   range 0, the size, lifetime and frame-rate ranges, one particle.
//! * The phase counter of the cycling puff wraps at 2^31 as the original's `addiu` does (the next
//!   value is negative, not `>= 3`).
//! * The functions are public where the plan makes them private: the oracle calls each original.

use crate::actors::framework::world::{EmitterSetting, EngineWorld, ParticleWorld};
use crate::actors::player::effects::footsteps::{StepEffectWorld, step};
use crate::actors::player::{OptionalComponent, Player, PlayerSlot, PlayersState, StepTimerId};
use bt_core::math::float::truncate_to_i32;
use bt_core::math::trig::normalize_degrees;
use bt_core::math::vec3::{self, Vec3};
use bt_render::particles::manager::EmitterId;
/// T3. The dust (0xC bytes).
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Dust {
    pub mode: DustMode, // +0x00 [O2]
    /// +0x04: the side of the next puff: 0 and 1 for `puff_alternating`, 0 to 2 for `puff_cycle` (one counter).
    pub phase: i32,
    /// +0x08: the skid puff's side, 0 to 2.
    pub skid_side: u8,
    /// +0x09: the trail's side, 0 and 1 (the update's third case is never reached).
    pub trail_side: u8,
}

/// T4. The dust's mode \[O2: the setter stores any value; the switch knows 1 to 3\].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct DustMode(pub i32);
impl DustMode {
    /// 1: no dust; the component off.
    pub const OFF: Self = Self(1);
    /// 2: a trail of puffs (step timer 8 paces it).
    pub const TRAIL: Self = Self(2);
    /// 3: the component on, the update does nothing.
    pub const IDLE: Self = Self(3);
}

/// The step timer that paces the trail.
const TRAIL_TIMER: StepTimerId = StepTimerId(8);
/// The time between two steps of the trail.
const TRAIL_PERIOD: f32 = 0.12;
/// The time to the trail's first step.
const TRAIL_FIRST: f32 = 0.01;
/// The speed above which the alternating puff comes.
const PUFF_SPEED: f32 = 100.0;
/// The factor of the speed the puffs at the feet take.
const FEET_SPEED_FACTOR: f32 = 0.51;

/// What the dust asks of the world beyond the player's blocks and the particles: the smoke emitter
/// of 4d's `fx/dlsmoke` and the one setter [`EmitterSetting`] lacks. Owner: `bt_render` and 4d.
pub trait PuffEmitterWorld {
    /// `_fxdlsmoke_entrypoint_0` (4d). A new smoke emitter at a position.
    fn smoke_emitter(&mut self, position: &Vec3) -> EmitterId;
    /// `func_800BA450`. Sets the range of the acceleration of a new particle
    /// (`bt_render::particles::emitter::Emitter::set_acceleration_range`).
    fn set_acceleration_range(&mut self, emitter: EmitterId, min: [i16; 3], max: [i16; 3]);
}

/// What the dust's functions need of the world.
pub trait DustBounds:
    PlayersState + EngineWorld + ParticleWorld + PuffEmitterWorld + StepEffectWorld
{
}

impl<W> DustBounds for W where
    W: PlayersState + EngineWorld + ParticleWorld + PuffEmitterWorld + StepEffectWorld
{
}

impl<W: bt_render::animation::AnimationEvaluator> Player<W> {
    /// Sets the dust's mode (`badust_entrypoint_12`; `_badust_entrypoint_12`): the mode is stored as
    /// given; the component's switch is on for the trail and the idle and off for
    /// [`DustMode::OFF`], and the trail starts its side and its timer.
    #[doc(alias = "badust_entrypoint_12")]
    #[doc(alias = "_badust_entrypoint_12")]
    pub fn set_dust_mode(&mut self, mode: i32) {
        self.dust.mode = DustMode(mode);
        match mode {
            2 => {
                self.switches.set(OptionalComponent::Dust, 1);
                self.dust.trail_side = 0;
                self.step_timers.set(TRAIL_TIMER, TRAIL_FIRST);
            }
            3 => self.switches.set(OptionalComponent::Dust, 1),
            1 => self.switches.set(OptionalComponent::Dust, 0),
            _ => {}
        }
    }
}

/// The dust's init (`badust_entrypoint_11`): no phase, no side, no mode, then the mode OFF.
#[doc(alias = "badust_entrypoint_11")]
#[doc(alias = "_badust_entrypoint_11")]
pub fn init_dust<W: PlayersState>(world: &mut W, player: PlayerSlot) {
    let block = world.player_mut(player);
    block.dust.phase = 0;
    block.dust.skid_side = 0;
    block.dust.mode = DustMode(0);
    block.set_dust_mode(DustMode::OFF.0);
}

/// The dust's update (`badust_entrypoint_13`): the trail's update for [`DustMode::TRAIL`], the
/// idle's for [`DustMode::IDLE`], nothing else.
#[doc(alias = "badust_entrypoint_13")]
#[doc(alias = "_badust_entrypoint_13")]
pub fn update_dust<W: DustBounds>(world: &mut W, player: PlayerSlot) {
    match world.player(player).dust.mode {
        DustMode::TRAIL => update_trail(world, player),
        DustMode::IDLE => update_idle(world, player),
        _ => {}
    }
}

/// The idle's update (`func_80800008_badust`): nothing.
#[doc(alias = "func_80800008_badust")]
pub fn update_idle<W: DustBounds>(_world: &mut W, _player: PlayerSlot) {}

/// The trail's update (`func_80800010_badust`): every 0.12 seconds a step, and a puff behind the
/// feet at the next of the trail's two sides (the third case of the original's switch is not
/// reached).
#[doc(alias = "func_80800010_badust")]
pub fn update_trail<W: DustBounds>(world: &mut W, player: PlayerSlot) {
    let delta = world.frame_time().delta();
    if world
        .player_mut(player)
        .step_timers
        .count_down(TRAIL_TIMER, delta)
    {
        step(world, player, 0);
        world
            .player_mut(player)
            .step_timers
            .set(TRAIL_TIMER, TRAIL_PERIOD);
    }
    let block = world.player_mut(player);
    block.dust.trail_side = ((u32::from(block.dust.trail_side) + 1) % 2) as u8;
    let side = block.dust.trail_side;
    let yaw = block.physics.target_yaw();
    match side {
        0 => puff_behind(world, player, yaw + 180.0 - 70.0, 20.0),
        1 => puff_behind(world, player, yaw + 180.0 - 10.0, 20.0),
        2 => puff_behind(world, player, yaw + 180.0 + 50.0, 20.0),
        _ => {}
    }
}

/// One smoke puff: the emitter at `position`, its velocity box (the velocity as halfwords), no
/// acceleration, the ranges of the sizes, the lifetime and the frame rate, one particle
/// (the shared calls of `badust_entrypoint_2` and `badust_entrypoint_4`).
fn emit_smoke<W: DustBounds>(
    world: &mut W,
    position: &Vec3,
    velocity: &Vec3,
    sizes: [(f32, f32); 3],
    frame_rate: (f32, f32),
) {
    let emitter = world.smoke_emitter(position);
    let v = [
        truncate_to_i32(velocity.x) as i16,
        truncate_to_i32(velocity.y) as i16,
        truncate_to_i32(velocity.z) as i16,
    ];
    world.configure_emitter(emitter, EmitterSetting::VelocityBox(v, v));
    world.set_acceleration_range(emitter, [0; 3], [0; 3]);
    world.configure_emitter(
        emitter,
        EmitterSetting::StartSizeRange(sizes[0].0, sizes[0].1),
    );
    world.configure_emitter(
        emitter,
        EmitterSetting::EndSizeRange(sizes[1].0, sizes[1].1),
    );
    world.configure_emitter(
        emitter,
        EmitterSetting::LifetimeRange(sizes[2].0, sizes[2].1),
    );
    world.configure_emitter(
        emitter,
        EmitterSetting::FrameRateRange(frame_rate.0, frame_rate.1),
    );
    world.spawn_particles(emitter, 1);
}

/// One smoke puff with a velocity (`badust_entrypoint_2`).
#[doc(alias = "badust_entrypoint_2")]
#[doc(alias = "_badust_entrypoint_2")]
#[allow(clippy::too_many_arguments)]
pub fn spawn_puff<W: DustBounds>(
    world: &mut W,
    _player: PlayerSlot,
    position: &Vec3,
    velocity: &Vec3,
    start_size: f32,
    end_size: f32,
    lifetime: f32,
) {
    let rate = 19.0 / lifetime;
    emit_smoke(
        world,
        position,
        velocity,
        [
            (start_size, start_size),
            (end_size, end_size),
            (lifetime, lifetime),
        ],
        (rate, rate),
    );
}

/// A puff behind the feet: `distance` from the player in the direction `yaw`, 15 above, rising at
/// 40 (`badust_entrypoint_4`).
#[doc(alias = "badust_entrypoint_4")]
#[doc(alias = "_badust_entrypoint_4")]
pub fn puff_behind<W: DustBounds>(world: &mut W, player: PlayerSlot, yaw: f32, distance: f32) {
    let mut velocity = Vec3::ZERO;
    vec3::set(&mut velocity, 0.0, 40.0, 0.0);
    let mut position = world.player(player).position.get();
    let mut offset = Vec3::ZERO;
    vec3::set_xz_direction_keep_y(&mut offset, yaw, distance);
    offset.y = 15.0;
    vec3::add_assign(&mut position, &offset);
    emit_smoke(
        world,
        &position,
        &velocity,
        [(0.2, 0.2), (0.7, 0.75), (0.6, 0.7)],
        (19.0, 19.0),
    );
}

/// The puff of the running feet (`badust_entrypoint_1`): on dry ground, or above the water, the
/// side flips, and above the speed 100 a puff comes behind the feet at the side.
#[doc(alias = "badust_entrypoint_1")]
#[doc(alias = "_badust_entrypoint_1")]
// The original tests `!(y < water)`: a NaN counts as not below.
#[allow(clippy::neg_cmp_op_on_partial_ord)]
pub fn puff_alternating<W: DustBounds>(world: &mut W, player: PlayerSlot) {
    let block = world.player(player);
    let water = block.collision.water_height();
    if !block.collision.water_found() || !(block.position.y() < water) {
        let block = world.player_mut(player);
        block.dust.phase = if block.dust.phase != 0 { 0 } else { 1 };
        if block.physics.horizontal_speed() > PUFF_SPEED {
            let yaw = block.physics.target_yaw();
            if block.dust.phase != 0 {
                puff_behind(world, player, yaw - 20.0, 20.0);
                return;
            }
            puff_behind(world, player, yaw + 20.0, 20.0);
        }
    }
}

/// A puff at the player's feet flying off along `yaw` (`badust_entrypoint_3`): 12 above the
/// position, the speed scaled, rising at 50.
#[doc(alias = "badust_entrypoint_3")]
#[doc(alias = "_badust_entrypoint_3")]
pub fn puff_at<W: DustBounds>(world: &mut W, player: PlayerSlot, yaw: f32, speed: f32) {
    let speed = speed * FEET_SPEED_FACTOR;
    let mut position = world.player(player).position.get();
    position.y += 12.0;
    let mut velocity = Vec3::ZERO;
    vec3::set_xz_direction_keep_y(&mut velocity, yaw, speed);
    velocity.y = 50.0;
    spawn_puff(world, player, &position, &velocity, 0.1, 0.8, 1.0);
}

/// As [`puff_at`], 2 above the position (`badust_entrypoint_5`).
#[doc(alias = "badust_entrypoint_5")]
#[doc(alias = "_badust_entrypoint_5")]
pub fn puff_low<W: DustBounds>(world: &mut W, player: PlayerSlot, yaw: f32, speed: f32) {
    let speed = speed * FEET_SPEED_FACTOR;
    let mut position = world.player(player).position.get();
    position.y += 2.0;
    let mut velocity = Vec3::ZERO;
    vec3::set_xz_direction_keep_y(&mut velocity, yaw, speed);
    velocity.y = 50.0;
    spawn_puff(world, player, &position, &velocity, 0.1, 0.8, 1.0);
}

/// One puff of a ring (`badust_entrypoint_6`): `height` above the usual 12, flying along `yaw` at
/// the scaled speed and rising at `rise`, a lifetime of 0.7.
#[doc(alias = "badust_entrypoint_6")]
#[doc(alias = "_badust_entrypoint_6")]
pub fn ring_puff<W: DustBounds>(
    world: &mut W,
    player: PlayerSlot,
    height: f32,
    yaw: f32,
    speed: f32,
    rise: f32,
) {
    let speed = speed * FEET_SPEED_FACTOR;
    let mut position = world.player(player).position.get();
    position.y += 12.0 + height;
    let mut velocity = Vec3::ZERO;
    vec3::set_xz_direction_keep_y(&mut velocity, yaw, speed);
    velocity.y = rise;
    spawn_puff(world, player, &position, &velocity, 0.1, 0.8, 0.7);
}

/// The skid's puff (`badust_entrypoint_7`): 20 above the player's position, at the next of three
/// sides (the middle one is the position itself, the others a random offset to the side), flying
/// along the player's yaw at 40 with a random rise, sizes and lifetime. The draws are in the
/// original's order: the side's yaw, its length, the rise, the two sizes, the lifetime.
#[doc(alias = "badust_entrypoint_7")]
#[doc(alias = "_badust_entrypoint_7")]
pub fn skid_puff<W: DustBounds>(world: &mut W, player: PlayerSlot) {
    let mut position = world.player(player).position.get();
    position.y += 20.0;
    let block = world.player_mut(player);
    block.dust.skid_side = block.dust.skid_side.wrapping_add(1);
    if block.dust.skid_side > 2 {
        block.dust.skid_side = 0;
    }
    let side = block.dust.skid_side;
    let yaw = block.yaw.get();
    let mut offset = Vec3::ZERO;
    if side != 0 {
        let turn = world.rng_mut().next_float_in(70.0, 90.0);
        let side_yaw = normalize_degrees(yaw + turn);
        let length = world.rng_mut().next_unit() * 15.0 + 20.0;
        vec3::set_xz_direction_keep_y(&mut offset, side_yaw, length);
        offset.y = 0.0;
    }
    match side {
        1 => {
            vec3::scale_assign(&mut offset, -1.0);
            vec3::add_assign(&mut position, &offset);
        }
        2 => vec3::add_assign(&mut position, &offset),
        _ => {}
    }
    let mut velocity = Vec3::ZERO;
    vec3::set_xz_direction_keep_y(&mut velocity, yaw, 40.0);
    velocity.y = world.rng_mut().next_float_in(50.0, 90.0);
    let start_size = world.rng_mut().next_float_in(0.4, 0.5);
    let end_size = world.rng_mut().next_float_in(0.7, 0.9);
    let lifetime = world.rng_mut().next_float_in(0.8, 1.3);
    spawn_puff(
        world, player, &position, &velocity, start_size, end_size, lifetime,
    );
}

/// Eight puffs round the player, 45 degrees apart (`badust_entrypoint_8`).
#[doc(alias = "badust_entrypoint_8")]
#[doc(alias = "_badust_entrypoint_8")]
pub fn puff_burst<W: DustBounds>(world: &mut W, player: PlayerSlot) {
    let mut angle = 0.0_f32;
    while angle < 360.0 {
        puff_low(world, player, angle, 230.0);
        angle += 45.0;
    }
}

/// A puff behind the feet at the next of three places, cycling (`badust_entrypoint_9`).
#[doc(alias = "badust_entrypoint_9")]
#[doc(alias = "_badust_entrypoint_9")]
pub fn puff_cycle<W: DustBounds>(world: &mut W, player: PlayerSlot) {
    let block = world.player(player);
    let (phase, yaw) = (block.dust.phase, block.physics.target_yaw());
    match phase {
        0 => puff_behind(world, player, yaw - 20.0, 40.0),
        1 => puff_behind(world, player, yaw + 20.0, 40.0),
        2 => puff_behind(world, player, yaw, 30.0),
        _ => {}
    }
    let dust = &mut world.player_mut(player).dust;
    dust.phase = dust.phase.wrapping_add(1);
    if dust.phase >= 3 {
        dust.phase = 0;
    }
}

/// The landing's two rings of six puffs; the second is turned by 30 degrees
/// (`badust_entrypoint_10`).
#[doc(alias = "badust_entrypoint_10")]
#[doc(alias = "_badust_entrypoint_10")]
pub fn landing_rings<W: DustBounds>(world: &mut W, player: PlayerSlot, height: f32) {
    let mut angle = 0.0_f32;
    while angle < 359.0 {
        ring_puff(world, player, height, angle, 730.0, 100.0);
        angle += 60.0;
    }
    let mut angle = 0.0_f32;
    while angle < 359.0 {
        ring_puff(
            world,
            player,
            height,
            normalize_degrees(angle + 30.0),
            430.0,
            40.0,
        );
        angle += 60.0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::actors::player::test_world::TestWorld;

    #[test]
    fn the_trail_mode_switches_on_and_starts_the_timer() {
        let mut player = Player::<TestWorld>::new(PlayerSlot(0));
        player.dust.trail_side = 1;
        player.set_dust_mode(2);
        assert_eq!(player.dust.mode, DustMode::TRAIL);
        assert_eq!(player.switches.get(OptionalComponent::Dust), 1);
        assert_eq!(player.dust.trail_side, 0);
        assert_eq!(player.step_timers.get(TRAIL_TIMER), TRAIL_FIRST);
    }

    #[test]
    fn the_idle_mode_switches_on_and_off_switches_off() {
        let mut player = Player::<TestWorld>::new(PlayerSlot(0));
        player.set_dust_mode(3);
        assert_eq!(player.switches.get(OptionalComponent::Dust), 1);
        player.set_dust_mode(1);
        assert_eq!(player.switches.get(OptionalComponent::Dust), 0);
        player.switches.set(OptionalComponent::Dust, 1);
        player.set_dust_mode(7);
        assert_eq!(
            (
                player.dust.mode,
                player.switches.get(OptionalComponent::Dust)
            ),
            (DustMode(7), 1)
        );
    }
}
