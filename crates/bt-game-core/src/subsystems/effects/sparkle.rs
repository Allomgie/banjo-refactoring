//! `subsystems::effects::sparkle` (TUs `fx/sparkle.c`, `fx/spgold.c`, `fx/twinkle.c` and `ch/sparkle.c`, overlays `fxsparkle`,
//! `fxspgold`, `fxtwinkle` and `chsparkle`; wave 4d, unit `l5/sparkle_presets`): the sparkle presets. A gold sparkle runs on a shared
//! emitter slot that the particle cache reserves and releases ([`spawn_sparkle`] adds the kind's own script on top of it), a twinkle
//! is one particle of a sprite ([`spawn_twinkle`]), and the ambient sparkle ([`ambient_sparkle_entry`]) drops a sparkle around its
//! actor on the camera's side each frame.
//!
//! | Original | Rust |
//! |---|---|
//! | `fxsparkle_entrypoint_0` | [`spawn_sparkle_at_short`] |
//! | `fxsparkle_entrypoint_1` | [`spawn_sparkle`] |
//! | `fxsparkle_entrypoint_2`, `fxspgold_entrypoint_0` | [`release_gold_sparkle_slot`] |
//! | `fxspgold_entrypoint_2` | [`gold_sparkle_at`] |
//! | `fxsparkle_entrypoint_3`, `fxspgold_entrypoint_1` | [`reserve_gold_sparkle_slot`] |
//! | `fxtwinkle_entrypoint_0` | [`spawn_gold_twinkle`] |
//! | `fxtwinkle_entrypoint_1` | [`spawn_twinkle`] |
//! | `fxtwinkle_entrypoint_2` | [`spawn_slow_twinkle`] |
//! | `func_80800000_chsparkle` | [`update_ambient_sparkle`] |
//! | `chsparkle_entrypoint_0` | [`ambient_sparkle_entry`] |
//!
//! The presets are free functions over [`SparkleBounds`]: [`ParticleWorld`] for the emitters and the narrow [`SparkleServices`]
//! for what it does not have (the shared slots of the cache, the random draws, the camera and the ROM content named by symbol).
//!
//! # Equivalence decisions
//!
//! - **\[D\] The merged pairs.** The `fxsparkle` entries 2 and 3 are calls through to `fxspgold` entries 0 and 1, so each pair is one
//!   function with both aliases; the cache's `CacheEnvironment::sparkle_init` and `sparkle_free` forward to them.
//! - **\[D\] The gold slot** (`D_80127115 + 0xB`) is [`SparkleState::gold_slot`], a field of the root's `Effects`. Its default is
//!   [`SlotId::NONE`], the zero of the original's `.bss`.
//! - **\[D\] No results.** The original's `fxsparkle_entrypoint_1`, `fxspgold_entrypoint_1` and `fxspgold_entrypoint_2` are
//!   declared with a result they do not return and no caller reads; the port returns nothing (the gold sparkle returns the emitter
//!   to its one caller).
//! - **\[D\] ROM content.** The particle scripts, the table of 21 presets and the five sprites of the ambient sparkle are initialised
//!   data of the overlays, named by symbol ([`SparkleScript`]) and resolved by the world.
//! - **\[G\] The kind outside the table.** A kind outside 0 to 20 makes the original read beside the table of presets; [`spawn_sparkle`]
//!   panics "sparkle kind outside the table" after the gold sparkle has run (the original reads the entry after that call).

use crate::actors::framework::array::ActorIndex;
use crate::actors::framework::kind::ActorInfo;
use crate::actors::framework::world::{ActorWorld, ParticleScriptRef, ParticleWorld, PathWorld};
use crate::subsystems::effects::EffectsState;
use bt_core::math::angle::pitch_and_yaw_between_points;
use bt_core::math::vec3::{ShortVec3, Vec3, add_assign, set_xz_direction, short_to_float};
use bt_render::particles::manager::EmitterId;
use bt_render::particles::shared_emitters::SlotId;

/// The state of the sparkle presets: the shared emitter slot of the gold sparkle (`D_80127115 + 0xB`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SparkleState {
    /// The slot [`reserve_gold_sparkle_slot`] reserved; [`SlotId::NONE`] before and after a full cache.
    pub gold_slot: SlotId,
}

/// A kind of sparkle: the index into the table of 21 presets.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SparkleKind(pub i32);

impl SparkleKind {
    /// The number of presets of the table.
    pub const COUNT: i32 = 21;
}

/// A particle script of the sparkle presets (ROM content of their overlays, named by symbol).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SparkleScript {
    /// `D_80800090_fxspgold`: the gold sparkle every kind starts with.
    GoldSparkle,
    /// `D_808000F0_fxtwinkle`: the twinkle.
    Twinkle,
    /// `D_8080010C_fxtwinkle`: the second twinkle.
    SlowTwinkle,
    /// `D_8080012C_chsparkle`: the ambient sparkle's.
    AmbientSparkle,
}

/// The capacity of the gold sparkle's shared slot.
pub const GOLD_SLOT_CAPACITY: i32 = 0x14;
/// The sprite of the gold sparkle (`GOLD_SPARKLE`).
pub const GOLD_SPARKLE_SPRITE: i32 = 0x9E2;
/// The number of sprites the ambient sparkle draws from.
pub const AMBIENT_SPRITE_COUNT: i32 = 5;
/// How far below the actor the ambient sparkle falls to.
const AMBIENT_FALL: f32 = 200.0;
/// The range of the offset of the ambient sparkle's direction from the camera's, in degrees (both ways).
const AMBIENT_YAW_SPREAD: f32 = 90.0;
/// How far from the actor the ambient sparkle appears.
const AMBIENT_DISTANCE: f32 = 40.0;
/// The largest height above that distance's point.
const AMBIENT_HEIGHT: f32 = 120.0;

/// What the sparkle presets ask of the world beyond [`ParticleWorld`], one method per original callee that the oracle replaces by
/// a stub.
pub trait SparkleServices: Sized {
    /// `func_800B5758`: reserves a shared emitter slot of the cache for `capacity` particles; [`SlotId::NONE`] if all are taken.
    fn reserve_shared_slot(&mut self, capacity: i32) -> SlotId;
    /// `func_800B58D4`: releases a shared emitter slot of the cache.
    fn release_shared_slot(&mut self, slot: SlotId);
    /// `func_800B56D0`: the emitter of a shared slot of the cache (created on first use).
    fn shared_slot_emitter(&mut self, slot: SlotId) -> EmitterId;
    /// The script of preset `kind` in the table `D_808003AC_fxsparkle` (21 entries); `None` for an entry without one.
    fn sparkle_preset(&mut self, kind: usize) -> Option<ParticleScriptRef>;
    /// The script of a sparkle preset's overlay data.
    fn sparkle_script(&mut self, script: SparkleScript) -> ParticleScriptRef;
    /// The sprite of row `index` of the ambient sparkle's table `D_80800120_chsparkle` (five rows).
    fn ambient_sparkle_sprite(&mut self, index: usize) -> u16;
    /// `func_800DC128`: a random integer from `low` up to, not including, `high`.
    fn random_int(&mut self, low: i32, high: i32) -> i32;
    /// `func_800DC178`: a random float between the bounds.
    fn random_float(&mut self, low: f32, high: f32) -> f32;
    /// `func_800E3980`: the camera's position.
    fn camera_position(&mut self) -> Vec3;
}

/// What the sparkle presets need of the world.
pub trait SparkleBounds: EffectsState + ParticleWorld + SparkleServices {}

impl<W> SparkleBounds for W where W: EffectsState + ParticleWorld + SparkleServices {}

/// What the ambient sparkle's hooks need of the world.
pub trait AmbientSparkleBounds: ActorWorld + ParticleWorld + SparkleServices + PathWorld {}

impl<W> AmbientSparkleBounds for W where W: ActorWorld + ParticleWorld + SparkleServices + PathWorld {}

/// F1. A sparkle of a kind at a position of shorts: the position as floats (`func_800EE88C`, [`short_to_float`]), then [`spawn_sparkle`].
#[doc(alias = "fxsparkle_entrypoint_0")]
pub fn spawn_sparkle_at_short<W: SparkleBounds>(
    world: &mut W,
    position: &ShortVec3,
    kind: SparkleKind,
) {
    let mut at = Vec3::ZERO;
    short_to_float(&mut at, position);
    spawn_sparkle(world, &at, kind);
}

/// F2. A sparkle of a kind at a position: the gold sparkle, then the kind's own script on the same emitter at the same position
/// (scale 1); a kind without a script keeps the gold sparkle.
///
/// # Panics
///
/// "sparkle kind outside the table" for a kind outside 0 to 20 (the original reads beside the table), after the gold sparkle has
/// run.
#[doc(alias = "fxsparkle_entrypoint_1")]
pub fn spawn_sparkle<W: SparkleBounds>(world: &mut W, position: &Vec3, kind: SparkleKind) {
    let emitter = gold_sparkle_at(world, position);
    assert!(
        (0..SparkleKind::COUNT).contains(&kind.0),
        "sparkle kind outside the table"
    );
    if let Some(script) = world.sparkle_preset(kind.0 as usize) {
        world.run_particle_script(emitter, Some(position), None, 1.0, script);
    }
}

/// F3. Releases the gold sparkle's slot (the cache's `sparkle_init`).
#[doc(alias = "fxsparkle_entrypoint_2")]
#[doc(alias = "fxspgold_entrypoint_0")]
pub fn release_gold_sparkle_slot<W: SparkleBounds>(world: &mut W) {
    let slot = world.effects().sparkle.gold_slot;
    world.release_shared_slot(slot);
}

/// F4. The gold sparkle: its script at the position on the slot's emitter, scale 1; the emitter.
#[doc(alias = "fxspgold_entrypoint_2")]
pub fn gold_sparkle_at<W: SparkleBounds>(world: &mut W, position: &Vec3) -> EmitterId {
    let slot = world.effects().sparkle.gold_slot;
    let emitter = world.shared_slot_emitter(slot);
    let script = world.sparkle_script(SparkleScript::GoldSparkle);
    world.run_particle_script(emitter, Some(position), None, 1.0, script)
}

/// F5. Reserves the gold sparkle's slot (the cache's `sparkle_free`); the cache's answer ([`SlotId::NONE`] for a full cache) is kept.
#[doc(alias = "fxsparkle_entrypoint_3")]
#[doc(alias = "fxspgold_entrypoint_1")]
pub fn reserve_gold_sparkle_slot<W: SparkleBounds>(world: &mut W) {
    let slot = world.reserve_shared_slot(GOLD_SLOT_CAPACITY);
    world.effects_mut().sparkle.gold_slot = slot;
}

/// F6. A twinkle of the gold sparkle's sprite.
#[doc(alias = "fxtwinkle_entrypoint_0")]
pub fn spawn_gold_twinkle<W: SparkleBounds>(world: &mut W, position: &Vec3) {
    spawn_twinkle(world, position, GOLD_SPARKLE_SPRITE);
}

/// F7. One twinkle: a new emitter of capacity 1 runs the twinkle script at the position (scale 1), draws the sprite (its low 16
/// bits) and spawns one particle.
#[doc(alias = "fxtwinkle_entrypoint_1")]
pub fn spawn_twinkle<W: SparkleBounds>(world: &mut W, position: &Vec3, sprite: i32) {
    twinkle(world, position, sprite, SparkleScript::Twinkle);
}

/// F8. As [`spawn_twinkle`] with the second twinkle script.
#[doc(alias = "fxtwinkle_entrypoint_2")]
pub fn spawn_slow_twinkle<W: SparkleBounds>(world: &mut W, position: &Vec3, sprite: i32) {
    twinkle(world, position, sprite, SparkleScript::SlowTwinkle);
}

/// The twinkles' common part.
fn twinkle<W: SparkleBounds>(world: &mut W, position: &Vec3, sprite: i32, script: SparkleScript) {
    let emitter = world.add_emitter(1);
    let script = world.sparkle_script(script);
    world.run_particle_script(emitter, Some(position), None, 1.0, script);
    world.set_emitter_asset(emitter, sprite as u16);
    world.spawn_particles(emitter, 1);
}

/// F9. The ambient sparkle's update: a new emitter of capacity 1 draws a random sprite of five; one sparkle appears 40 units from
/// the actor, in the direction of the camera turned by a random angle of up to 90 degrees either way, at a random height of up
/// to 120 above the actor, and falls to the point 200 below the actor. The draws are, in order: the sprite, the angle, the height.
///
/// # Panics
///
/// As the angle functions of `bt_core` (a trap of the original's float conversion).
#[doc(alias = "func_80800000_chsparkle")]
pub fn update_ambient_sparkle<W: ActorWorld + ParticleWorld + SparkleServices>(
    world: &mut W,
    actor: ActorIndex,
) {
    let row = world.random_int(0, AMBIENT_SPRITE_COUNT);
    let emitter = world.add_emitter(1);
    let sprite = world.ambient_sparkle_sprite(row as usize);
    world.set_emitter_asset(emitter, sprite);
    let camera = world.camera_position();
    let position = world.actors().get(actor).position;
    let mut end = position;
    end.y -= AMBIENT_FALL;
    let mut angles = Vec3::ZERO;
    pitch_and_yaw_between_points(&position, &camera, &mut angles);
    let spread = world.random_float(-AMBIENT_YAW_SPREAD, AMBIENT_YAW_SPREAD);
    let mut spawn = Vec3::ZERO;
    set_xz_direction(&mut spawn, angles.y + spread, AMBIENT_DISTANCE);
    add_assign(&mut spawn, &position);
    spawn.y += world.random_float(0.0, AMBIENT_HEIGHT);
    let script = world.sparkle_script(SparkleScript::AmbientSparkle);
    world.run_particle_script(emitter, Some(&spawn), Some(&end), 1.0, script);
}

/// The ambient sparkle's alternative update: it follows its path like any actor (`func_80105834` of the descriptor,
/// [`PathWorld::follow_path`]).
fn follow_path<W: PathWorld>(world: &mut W, actor: ActorIndex) {
    world.follow_path(actor);
}

/// F10. The ambient sparkle's descriptor: its update and its alternative update (the rest of the original's descriptor is ROM
/// content the framework fills).
#[doc(alias = "chsparkle_entrypoint_0")]
pub fn ambient_sparkle_entry<W: AmbientSparkleBounds>() -> ActorInfo<W> {
    ActorInfo {
        update: Some(update_ambient_sparkle::<W>),
        alternative_update: Some(follow_path::<W>),
        ..ActorInfo::default()
    }
}

#[cfg(test)]
#[path = "sparkle_tests.rs"]
mod tests;
