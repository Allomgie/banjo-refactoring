//! Gameplay effects that game code spawns.
//!
//! Wave 4b's step K0-D declared this module's shared items: the state
//! [`Effects`] (S15, empty: the tables are ROM content held by `bt_game`) with
//! the state trait [`EffectsState`] (F15), the records [`DebrisKind`],
//! [`DebrisBurst`] and [`DebrisColumn`] and the service trait [`EffectsWorld`]
//! (F35). The module is one file (`g4/effects.md` section 6); the step
//! `rest_effects` ports the functions of `core2/1E78BF0.c` (the player's
//! effects), `core2/1E8DCD0.c` and `core2/1EE27C0.c` below those declarations.
//!
//! # What the functions of this step port (`rest_effects`, step of wave 4b)
//!
//! The 15 functions of `g4/effects.md` (`core2/1E78BF0.c`, `core2/1E8DCD0.c`,
//! `core2/1EE27C0.c`), as free functions over the service traits:
//!
//! | Original | Rust |
//! |---|---|
//! | `func_8009FBB0`, `func_8009FC34`, `func_8009FC80`, `func_8009FD24` | [`spawn_player_air_bubbles`], [`spawn_player_ripple`], [`spawn_player_sparkle`], [`spawn_player_splash`] |
//! | `func_800B4470` | [`spawn_debris`] |
//! | `func_801094E0`, `func_80109518`, `func_80109524` | [`spawn_hit_flash`], [`hit_spark_script`], [`hit_spark_sprite`] |
//! | `func_80109538`, `func_80109600`, `func_8010963C`, `func_801096C8` | [`spawn_hit_effect`], [`spawn_hit_sparks`], [`spawn_hit_sparks_at`], [`spawn_hit_flash_only`] |
//! | `func_8010965C` | [`spawn_custom_hit_sparks`] |
//! | `func_80109704`, `func_80109748` | [`spawn_debris_column_at`], [`spawn_debris_column`] |
//!
//! Nothing is deferred. The original's globals: `D_80127F00` (the debris
//! slots) belongs to `bt_render`'s `SharedEmitterCache` and is reached through
//! [`ParticleWorld::debris_emitter`]; `D_8011A5B0`, `D_80119220`,
//! `D_8012461C`, `D_8012464C`, `D_801245A0` and `D_80124688` are the ROM data
//! of [`EffectTables`].
//!
//! # Equivalence decisions
//!
//! - **The marker's kind** is a ten-bit field (`+0x24`, bits 31 to 22), so
//!   [`MarkerKindQuery::marker_kind`] answers a `u32`, not the plan's `u8`: a
//!   byte would make the kinds 256, 512 and 768 look like kind 0.
//! - **`func_80109748`'s growth** is drawn with `func_800DC128`, which the
//!   original's TU declares as returning `u8`; the compiled code nevertheless
//!   keeps the whole word (the oracle covers draws above 255), so the port
//!   does too.
//! - **`func_80109524`'s sprite** is the first halfword of a 16-byte row of
//!   `D_801245A0` (the plan says 32 bytes; the rows are indexed in bytes).
//! - **Model points**: `func_80092C00` is point 1 and `func_80092C24` point 2
//!   of the player's model (`PlayerWorld::model_point`).
//! - **Debris kind outside 0 to 2** panics with "debris kind outside the three
//!   slots" (glitch candidate, DEVIATIONS row): the original reads beside the
//!   slot cache and the sprite table.

pub mod ambient_kit;
#[cfg(test)]
mod ambient_kit_test_world;
#[cfg(test)]
mod ambient_kit_tests;
pub mod ambient_sounder;
#[cfg(test)]
mod ambient_weather_appear_tests;
pub mod appear_fx;
pub mod egg_effects;
pub mod electric_sparks;
pub mod exploder;
pub mod fire;
pub mod floor_bubbles;
pub mod floor_smoke;
pub mod footsteps;
pub mod generic_presets;
pub mod lights;
pub mod mumbo_magic;
pub mod rain_ripples;
pub mod smoke_puff;
pub mod sparkle;
pub mod water;
pub mod water_drips;
pub mod waterfall;
pub mod weather;

use crate::actors::framework::array::ActorIndex;
use crate::actors::framework::markers::MarkerId;
use crate::actors::framework::world::{
    EmitterSetting, EngineWorld, FrameworkWorld, ParticleScriptRef, ParticleWorld, PlayerWorld,
};
use crate::actors::player::PlayerSlot;
use crate::actors::player::appearance::AppearanceWorld;
use crate::actors::player::collision::PlayerCollisionWorld;
use crate::actors::player::movement::MovementWorld;
use bt_core::math::color::Rgba8;
use bt_core::math::float::truncate_to_i32;
use bt_core::math::vec3;
use bt_core::math::vec3::Vec3;
use bt_render::particles::emitter::VelocityCone;
use bt_render::particles::manager::EmitterId;

/// T35 \[fixed 4b S15\]. The state of `subsystems::effects`: the root keeps no
/// global (the debris slots are `bt_render::particles`' `SharedEmitterCache`);
/// the leaves (4d L5) add theirs (R-leaf).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Effects {
    /// The gold sparkle's slot (4d L5, `l5/sparkle_presets`).
    pub sparkle: sparkle::SparkleState,
}

/// The state trait \[fixed 4b F15\].
pub trait EffectsState {
    fn effects(&self) -> &Effects;
    fn effects_mut(&mut self) -> &mut Effects;
}

/// T37 \[preferred; O2 newtype, O5 Q-4b4-11, P2-53\]. A kind of debris: the
/// slot of `SharedEmitterCache` and the sprite (`func_800B4470`'s last
/// argument). A kind of 3 or more panics with "debris kind outside the three
/// slots" (the original reads beside the cache and the sprite table;
/// DEVIATIONS row). The case check (`CASE_CHECKS_W4.md`, bundle P2-53)
/// closes the domain: all 12 callers (core2/1EE27C0.c:447 and eleven in
/// wave 5) pass literals 0 to 2; not data-driven, no pointer use.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct DebrisKind(pub u8);

impl DebrisKind {
    /// The three debris slots (`D_80127F00[3]`, R-4.11).
    pub const COUNT: usize = 3;
    /// Kind 0: the only kind whose particles get a frame rate (the original
    /// compares the sprite's address with the table's first element).
    pub const FIRST: Self = Self(0);
}

/// T38 \[preferred\]. A burst of debris: `func_800B4470`'s arguments.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DebrisBurst<'a> {
    pub position: &'a Vec3,
    /// \[O4: tested against NULL\] the direction (scaled to 30); none: no velocity.
    pub direction: Option<&'a Vec3>,
    /// \[O4: tested against NULL\] the particles' colour; none leaves the emitter's.
    pub color: Option<&'a Rgba8>,
    /// \[O1: tested against 0, P\] flags 0x228 when non-zero, 0x238 when 0.
    pub without_flag_10: i32,
    /// The particles' lifetime (both ends of the range).
    pub lifetime: f32,
    /// Added to the upward speed after a division by `lifetime` (not when 0.0).
    pub lift: f32,
    /// The start size and the growth to the end size, in 175ths (code: the divisor).
    pub size: i32,
    pub growth: i32,
    pub kind: DebrisKind,
}

/// T39 \[preferred\]. A column of debris (`func_80109748`'s arguments after the base).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DebrisColumn {
    pub count: i32,
    /// The height above the base, drawn per burst.
    pub height_min: i32,
    pub height_max: i32,
    pub lifetime: f32,
    pub size: i32,
    /// The growth, drawn per burst.
    pub growth_min: i32,
    pub growth_max: i32,
}

/// Up-calls into `subsystems::effects` and its leaves (4b's F35, which the
/// interface plan left empty, with the methods `g4/effects.md` adds): the
/// player's effects, debris and hit sparks.
pub trait EffectsWorld: Sized {
    /// `func_8009FBB0`, `func_8009FC34`, `func_8009FC80`, `func_8009FD24` (callers: 4c).
    fn spawn_player_air_bubbles(
        &mut self,
        player: PlayerSlot,
        position: &Vec3,
        half_size: f32,
    ) -> EmitterId;
    fn spawn_player_ripple(&mut self, player: PlayerSlot, size: i32);
    fn spawn_player_sparkle(&mut self, player: PlayerSlot);
    fn spawn_player_splash(&mut self, player: PlayerSlot, from_feet: i32);
    /// `func_800B4470` (5b-1's `spawn_dust_cloud`; callers 4a, 4d, wave 5).
    fn spawn_debris(&mut self, burst: DebrisBurst<'_>);
    /// `func_801094E0`, `func_80109600`, `func_8010963C`, `func_8010965C`,
    /// `func_801096C8`, `func_80109704`, `func_80109748`.
    fn spawn_hit_flash(&mut self, position: &Vec3, scale: f32);
    fn spawn_hit_sparks(&mut self, actor: ActorIndex, attacker: Option<MarkerId>);
    fn spawn_hit_sparks_at(
        &mut self,
        actor: ActorIndex,
        fallback: &Vec3,
        attacker: Option<MarkerId>,
    );
    fn spawn_custom_hit_sparks(&mut self, actor: ActorIndex);
    fn spawn_hit_flash_only(&mut self, actor: ActorIndex, attacker: Option<MarkerId>);
    fn spawn_debris_column_at(&mut self, actor: ActorIndex, column: DebrisColumn);
    fn spawn_debris_column(&mut self, base: &Vec3, column: DebrisColumn);
    // -- NEW: the root's call into its leaf (R-leaf; 4d §5.5 L5 `fx/ripple.c` 1)
    /// `_fxripple_entrypoint_1`: a ripple of a size at a position with the water's flags.
    fn spawn_ripple_with_flags(&mut self, size: i32, position: &Vec3, flags: u32);
    // -- NEW (D-4b-5, `g2/physics_steps.md` F34/F35 `spread_fire`): 4d L5's method, under its name
    /// `_chflamer_entrypoint_1` (owner: 4d L5 `fire`, `EffectsWorld::set_on_fire`): sets an actor on fire, unless it burns or cannot; `source` is the marker of the burning actor it caught the fire from. The separation steps call it for a burning actor they push or are pushed by.
    fn set_on_fire(&mut self, victim: ActorIndex, source: Option<MarkerId>);

    // -- Wave 4d's step 4d-0 (INTERFACE 5.2.1): the methods 4d adds, each required; the owner's plan names the rest (R-up).
    /// `_chlightfader_entrypoint_1`. Fades a light out through a helper actor, or frees it at once during a screen transition; always 0.
    fn fade_out_light(
        &mut self,
        light: bt_render::lighting::light_list::LightId,
        duration: f32,
        flags: i32,
    ) -> i32;
    /// `_chjujubagfx_entrypoint_2`. Queues the spawn of the spell bag's effect.
    fn spawn_spell_bag_effect(&mut self);
    /// `_fxdlsmoke_entrypoint_0`. One puff of smoke at a position; the emitter.
    fn spawn_smoke_puff(
        &mut self,
        position: &bt_core::math::vec3::Vec3,
    ) -> bt_render::particles::manager::EmitterId;
    /// `_fxsparkle_entrypoint_1`. Sparkles of a kind at a position.
    fn spawn_sparkle(&mut self, position: &bt_core::math::vec3::Vec3, kind: i32);
    /// `_fxtwinkle_entrypoint_1`. One twinkle with a sprite at a position.
    fn spawn_twinkle(&mut self, position: &bt_core::math::vec3::Vec3, sprite: i32);
    /// `_fxairbub_entrypoint_1`. Air bubbles in a box around a position; a bubble that pops leaves a ripple; the emitter (P3-12) (P: `count`).
    fn spawn_air_bubbles(
        &mut self,
        position: &bt_core::math::vec3::Vec3,
        half_size: f32,
        count: f32,
        scale: f32,
    ) -> bt_render::particles::manager::EmitterId;
    /// `_fxripple_entrypoint_0`. One ripple of a size at a position.
    fn spawn_ripple(&mut self, size: i32, position: &bt_core::math::vec3::Vec3);
    /// `_fxsplash_entrypoint_2`. A splash in a box around a position; it leaves a ripple; the emitter (P3-12).
    fn spawn_splash(
        &mut self,
        position: &bt_core::math::vec3::Vec3,
        size: f32,
    ) -> bt_render::particles::manager::EmitterId;
    /// `_fxsplash25d_entrypoint_0`. A flat splash at a position (the second argument is never read and is dropped: P2-110) \[D\] (P).
    fn spawn_flat_splash(&mut self, position: &bt_core::math::vec3::Vec3);
    /// `_fxegg_entrypoint_0`. The burst of an egg of a kind (P: `value`).
    fn spawn_egg_burst(&mut self, kind: i32, position: &bt_core::math::vec3::Vec3, value: f32);
    /// `_fxegg_entrypoint_1`. The egg effect of emitter 0xC; the emitter (P: the name of each of the eight).
    fn spawn_egg_effect_1(
        &mut self,
        position: &bt_core::math::vec3::Vec3,
        value: f32,
    ) -> bt_render::particles::manager::EmitterId;
    /// `_fxegg_entrypoint_2`. The egg effect of emitter 0xB.
    fn spawn_egg_effect_2(
        &mut self,
        position: &bt_core::math::vec3::Vec3,
        value: f32,
    ) -> bt_render::particles::manager::EmitterId;
    /// `_fxegg_entrypoint_3`. The egg effect of emitter 0x13 (the fire egg's).
    fn spawn_egg_effect_3(
        &mut self,
        position: &bt_core::math::vec3::Vec3,
        value: f32,
    ) -> bt_render::particles::manager::EmitterId;
    /// `_fxegg_entrypoint_4`. The egg effect of emitter 0x21 (the clockwork egg's).
    fn spawn_egg_effect_4(
        &mut self,
        position: &bt_core::math::vec3::Vec3,
        value: f32,
    ) -> bt_render::particles::manager::EmitterId;
    /// `_fxegg_entrypoint_5`. A smoke puff that takes on part of a velocity (the grenade and proximity eggs').
    fn spawn_egg_effect_5(
        &mut self,
        position: &bt_core::math::vec3::Vec3,
        velocity: Option<&bt_core::math::vec3::Vec3>,
        value: f32,
    ) -> bt_render::particles::manager::EmitterId;
    /// `_fxegg_entrypoint_6`. The egg effect of emitter 0x17 with a velocity (the golden egg's).
    fn spawn_egg_effect_6(
        &mut self,
        position: &bt_core::math::vec3::Vec3,
        value: f32,
        velocity: &bt_core::math::vec3::Vec3,
    ) -> bt_render::particles::manager::EmitterId;
    /// `_fxegg_entrypoint_7`. The effect of emitter 0xB with a velocity.
    fn spawn_egg_effect_7(
        &mut self,
        position: &bt_core::math::vec3::Vec3,
        velocity: &bt_core::math::vec3::Vec3,
        value: f32,
    );
    /// `_fxegg_entrypoint_8`. The effect of emitter 0xC with a velocity.
    fn spawn_egg_effect_8(
        &mut self,
        position: &bt_core::math::vec3::Vec3,
        velocity: &bt_core::math::vec3::Vec3,
        value: f32,
    );
    /// `_fxstep_entrypoint_1`. New footstep sounds: two sound sources, the switch on.
    fn new_step_sounds(&mut self) -> Box<crate::subsystems::effects::footsteps::StepSounds<Self>>;
    /// `_fxstep_entrypoint_0`. Releases the two sources and the record.
    fn free_step_sounds(
        &mut self,
        sounds: Box<crate::subsystems::effects::footsteps::StepSounds<Self>>,
    );
    /// `_fxstep_entrypoint_8`. Plays a step with a pitch offset and a volume scale, if the switch is on (P: against `play_step_variant`).
    fn play_step(
        &mut self,
        sounds: &mut crate::subsystems::effects::footsteps::StepSounds<Self>,
        pitch_offset: f32,
        volume_scale: f32,
    );
    /// `_fxstep_entrypoint_9`. Plays no sound: runs the step hook only (P2-110).
    fn play_plain_step(
        &mut self,
        sounds: &mut crate::subsystems::effects::footsteps::StepSounds<Self>,
    );
    /// `_fxstep_entrypoint_11`. Plays a step from table A (a sound per foot) and runs the first hook (P2-110) (P).
    fn play_step_variant(
        &mut self,
        sounds: &mut crate::subsystems::effects::footsteps::StepSounds<Self>,
        pitch_offset: f32,
        volume_scale: f32,
    );
    /// `_fxstep_entrypoint_12`. The counterpart of `play_plain_step` for the other hook (added: P2-110).
    fn play_plain_step_variant(
        &mut self,
        sounds: &mut crate::subsystems::effects::footsteps::StepSounds<Self>,
    );
    /// `_fxstep_entrypoint_10`. Plays a step on a given surface (P: against `play_step_on_if_enabled`).
    fn play_step_on(
        &mut self,
        sounds: &mut crate::subsystems::effects::footsteps::StepSounds<Self>,
        surface: i32,
    );
    /// `_fxstep_entrypoint_13`. Plays a step on a given surface from table A if the switch is on (P2-110).
    fn play_step_on_if_enabled(
        &mut self,
        sounds: &mut crate::subsystems::effects::footsteps::StepSounds<Self>,
        surface: i32,
    );
    /// `_fxstep_entrypoint_15`. The sound, volume and pitch of a step on a surface (`bt_audio`'s `FootstepSound`); `None` for a surface the table lacks \[O6: returned\] (P2-110).
    fn step_sound_for(
        &mut self,
        surface: i32,
        variant: bool,
    ) -> Option<bt_audio::sfx::footsteps::FootstepSound>;
    /// `_sumumbofx_entrypoint_0`. Makes a magic effect of `count` sparkles in an extra data block of an actor.
    fn create_magic_effect(
        &mut self,
        actor: crate::actors::framework::array::ActorIndex,
        block: u32,
        count: i32,
        sprite: i16,
    );
    /// `_sumumbofx_entrypoint_1`. Stops the effect's music and light and frees the block.
    fn free_magic_effect(&mut self, actor: crate::actors::framework::array::ActorIndex, block: u32);
    /// `_sumumbofx_entrypoint_2`. Resets the effect and draws every sparkle at random.
    fn reset_magic_effect(
        &mut self,
        effect: &mut crate::subsystems::effects::mumbo_magic::effect::MagicEffect,
    );
    /// `_sumumbofx_entrypoint_5`. Fades the sparkles in one after the other; `true` when all are in.
    fn fade_in_magic_effect(
        &mut self,
        effect: &mut crate::subsystems::effects::mumbo_magic::effect::MagicEffect,
        spawn_time: f32,
    ) -> bool;
    /// `_sumumbofx_entrypoint_6`. Moves the sparkles `first..last` as a column rising around a centre; an optional offset and an optional rotation (Euler angles) of each point (the C tests both for NULL; P2-110).
    #[allow(clippy::too_many_arguments)] // the interface plan's signature (§5.2.1); the owner packs the arguments in its unit
    fn update_magic_column(
        &mut self,
        effect: &mut crate::subsystems::effects::mumbo_magic::effect::MagicEffect,
        max_height: f32,
        radius: f32,
        first: i32,
        last: i32,
        centre: &bt_core::math::vec3::Vec3,
        offset: Option<&bt_core::math::vec3::Vec3>,
        rotation: Option<&bt_core::math::vec3::Vec3>,
    );
    /// `_sumumbofx_entrypoint_7`. Moves the sparkles `first..last` on a sphere around a centre; the same optional offset and rotation (P2-110).
    #[allow(clippy::too_many_arguments)] // the interface plan's signature (§5.2.1); the owner packs the arguments in its unit
    fn update_magic_sphere(
        &mut self,
        effect: &mut crate::subsystems::effects::mumbo_magic::effect::MagicEffect,
        radius: f32,
        first: i32,
        last: i32,
        centre: &bt_core::math::vec3::Vec3,
        offset: Option<&bt_core::math::vec3::Vec3>,
        rotation: Option<&bt_core::math::vec3::Vec3>,
    );
    /// `_sumumbofx_entrypoint_8`. Draws the sparkles.
    fn draw_magic_effect(
        &mut self,
        effect: &mut crate::subsystems::effects::mumbo_magic::effect::MagicEffect,
        gfx: &mut bt_render::gfx::display_list::DisplayList,
    );
    /// `_sumumbofx_entrypoint_9`. Applies the screen tint, by the effect's mode and the camera's distance, into the caller's display list (`bt_render`'s `tint_active_scissor` writes it; P2-111).
    fn apply_magic_tint(
        &mut self,
        effect: &mut crate::subsystems::effects::mumbo_magic::effect::MagicEffect,
        gfx: &mut bt_render::gfx::display_list::DisplayList,
    );
    /// `_sumumbofx_entrypoint_14`. A frame of the effect: intensity, music volume, time, light.
    fn update_magic_effect(
        &mut self,
        effect: &mut crate::subsystems::effects::mumbo_magic::effect::MagicEffect,
    );
    /// `_sumumbofx_entrypoint_17`. Starts the effect's mode 0 for a duration (P: the four modes' names).
    fn begin_magic_mode_0(
        &mut self,
        effect: &mut crate::subsystems::effects::mumbo_magic::effect::MagicEffect,
        duration: f32,
    );
    /// `_sumumbofx_entrypoint_15`. Starts mode 1.
    fn begin_magic_mode_1(
        &mut self,
        effect: &mut crate::subsystems::effects::mumbo_magic::effect::MagicEffect,
        duration: f32,
    );
    /// `_sumumbofx_entrypoint_16`. Starts mode 2.
    fn begin_magic_mode_2(
        &mut self,
        effect: &mut crate::subsystems::effects::mumbo_magic::effect::MagicEffect,
        duration: f32,
    );
    /// `_sumumbofx_entrypoint_18`. Starts mode 3.
    fn begin_magic_mode_3(
        &mut self,
        effect: &mut crate::subsystems::effects::mumbo_magic::effect::MagicEffect,
        duration: f32,
    );
}

/// T36 \[fixed R-1.10\]. The TU parts' initialised data, read from the ROM by
/// `bt_game`'s loader: the debris sprites (`D_8011A5B0`, one per debris
/// kind), the sparkle's script (`D_80119220`), the hit flash's and the
/// sparks' scripts (`D_8012461C`, `D_8012464C`), the sparks' sprites
/// (`D_801245A0`, the first halfword of each 16-byte row), the debris
/// column's colour (`D_80124688`).
#[derive(Clone, Debug, PartialEq)]
pub struct EffectTables {
    pub debris_sprites: [u16; DebrisKind::COUNT],
    pub sparkle_script: ParticleScriptRef,
    pub hit_flash_script: ParticleScriptRef,
    pub hit_spark_script: ParticleScriptRef,
    pub hit_spark_sprites: Vec<u16>,
    pub debris_column_color: Rgba8,
}

/// The ROM tables (state, not a call).
pub trait EffectTablesQuery {
    fn effect_tables(&self) -> &EffectTables;
}

/// 4d F8's `spawn_air_bubbles` and `spawn_splash`, with the results this unit
/// reads (Q-4b4-20: 4d declares them without a result).
pub trait LeafEffects {
    /// `_fxairbub_entrypoint_1`: air bubbles at a point; the third argument is
    /// the water's height.
    fn spawn_air_bubbles(
        &mut self,
        position: &Vec3,
        half_size: f32,
        water_height: f32,
        scale: f32,
    ) -> EmitterId;
    /// `_fxsplash_entrypoint_2`: a splash at a point; its emitter.
    fn spawn_splash(&mut self, position: &Vec3, size: f32) -> EmitterId;
}

/// The actor's position (stage F `Actor::position`, +0x04): state, not a call.
pub trait ActorPositionQuery {
    fn actor_position(&self, actor: ActorIndex) -> Vec3;
}

/// The marker's kind (stage F `Marker`, the ten-bit field `func_80109538`
/// reads at +0x24): state, not a call.
pub trait MarkerKindQuery {
    fn marker_kind(&self, marker: MarkerId) -> u32;
}

/// `actors::framework::kit::custom_hits` (4a), the call of the effects
/// (D-4b-5; the owner has no home for it yet).
pub trait CustomHitsWorld {
    /// `_subaddiecustomhits_entrypoint_4`: the actor's own hit point, if it has one.
    fn custom_hit_point(&mut self, actor: ActorIndex) -> Option<Vec3>;
}

/// The player model's point `func_80092C24` reads.
const FEET_POINT: i32 = 2;
/// The player model's point `func_80092C00` reads.
const OTHER_POINT: i32 = 1;

// =============================================================== F: the player's effects (1E78BF0)

/// F141 \[fixed\]. `func_8009FBB0`: air bubbles at `position` at the player's
/// water height, scale 1.0; the emitter.
#[doc(alias = "func_8009FBB0")]
pub fn spawn_player_air_bubbles<W: PlayerWorld + PlayerCollisionWorld + LeafEffects>(
    world: &mut W,
    player: PlayerSlot,
    position: &Vec3,
    half_size: f32,
) -> EmitterId {
    let height = world.water_height(player);
    world.spawn_air_bubbles(position, half_size, height, 1.0)
}

/// F142 \[fixed\]. `func_8009FC34`: a ripple at the player's position at its
/// water height, with its water flags.
#[doc(alias = "func_8009FC34")]
pub fn spawn_player_ripple<W: PlayerWorld + MovementWorld + PlayerCollisionWorld + EffectsWorld>(
    world: &mut W,
    player: PlayerSlot,
    size: i32,
) {
    let mut position = world.player_own_position(player);
    position.y = world.water_height(player);
    let flags = world.water_flags(player);
    world.spawn_ripple_with_flags(size, &position, flags);
}

/// F143 \[fixed C3; no `return` read\]. `func_8009FC80`: one sparkle at a
/// random offset around the player (three draws: x, y, z), scale 1.0 (the
/// original passes it as its bits), no second point.
#[doc(alias = "func_8009FC80")]
pub fn spawn_player_sparkle<
    W: PlayerWorld + MovementWorld + EngineWorld + ParticleWorld + EffectTablesQuery,
>(
    world: &mut W,
    player: PlayerSlot,
) {
    let mut position = world.player_own_position(player);
    position.x += world.rng_mut().next_float_in(-30.0, 30.0);
    position.y += world.rng_mut().next_float_in(95.0, 105.0);
    position.z += world.rng_mut().next_float_in(-30.0, 30.0);
    let script = world.effect_tables().sparkle_script;
    world.create_from_script(&position, None, 1.0, 1, script);
}

/// F144 \[fixed C4\]. `func_8009FD24`: in water: a splash at the player's feet
/// or other model point (`from_feet`, O1: tested against 0) at the water
/// height, then two velocity cones around the yaw, each followed by a spawn.
#[doc(alias = "func_8009FD24")]
pub fn spawn_player_splash<
    W: PlayerWorld
        + AppearanceWorld
        + MovementWorld
        + PlayerCollisionWorld
        + LeafEffects
        + ParticleWorld,
>(
    world: &mut W,
    player: PlayerSlot,
    from_feet: i32,
) {
    if !world.water_found(player) {
        return;
    }
    let point = if from_feet != 0 {
        FEET_POINT
    } else {
        OTHER_POINT
    };
    let mut position = world.model_point(player, point);
    position.y = world.water_height(player);
    let yaw = world.player_own_yaw(player);
    let splash = world.spawn_splash(&position, 8.0);
    let narrow = VelocityCone {
        pitch: [-140, -120],
        yaw: [float_to_halfword(yaw - 35.0), float_to_halfword(yaw + 35.0)],
        speed: [200, 250],
    };
    world.configure_emitter(splash, EmitterSetting::VelocityCone(narrow));
    world.spawn_particles(splash, 3);
    let wide = VelocityCone {
        pitch: [-100, -90],
        yaw: [float_to_halfword(yaw - 35.0), float_to_halfword(yaw + 35.0)],
        speed: [300, 400],
    };
    world.configure_emitter(splash, EmitterSetting::VelocityCone(wide));
    world.spawn_particles(splash, 2);
}

/// A float handed to an `s16` parameter or cast to `s16`: truncated like the
/// console does, then the low halfword.
fn float_to_halfword(value: f32) -> i16 {
    truncate_to_i32(value) as i16
}

// =============================================================== F: debris (1E8DCD0)

/// F145 \[fixed C5, O7\]. `func_800B4470`: the debris kind's shared emitter,
/// its setters in the original's order (six float-to-`i16` conversions of
/// the velocity, each can stop), one particle.
///
/// # Panics
///
/// With "debris kind outside the three slots" for a kind of 3 or more (the
/// original reads beside the slot cache and the sprite table); on the
/// floating-point exceptions of the original's conversions.
#[doc(alias = "func_800B4470")]
pub fn spawn_debris<W: ParticleWorld + EffectTablesQuery>(world: &mut W, burst: DebrisBurst<'_>) {
    let kind = usize::from(burst.kind.0);
    assert!(
        kind < DebrisKind::COUNT,
        "debris kind outside the three slots"
    );
    let sprite = world.effect_tables().debris_sprites[kind];
    let emitter = world.debris_emitter(burst.kind.0);
    world.set_emitter_asset(emitter, sprite);
    world.configure_emitter(emitter, EmitterSetting::Fade(0.075, 0.4));
    world.configure_emitter(emitter, EmitterSetting::Origin(*burst.position));
    let mut velocity = Vec3::ZERO;
    if let Some(direction) = burst.direction {
        vec3::scale_into(&mut velocity, direction, 30.0);
    }
    if burst.lift != 0.0 {
        velocity.y += burst.lift / burst.lifetime;
    }
    let speed = [
        float_to_halfword(velocity.x),
        float_to_halfword(velocity.y),
        float_to_halfword(velocity.z),
    ];
    world.configure_emitter(emitter, EmitterSetting::VelocityBox(speed, speed));
    if let Some(color) = burst.color {
        world.configure_emitter(emitter, EmitterSetting::Color(*color));
    }
    let flags = if burst.without_flag_10 != 0 {
        0x228
    } else {
        0x238
    };
    world.configure_emitter(emitter, EmitterSetting::Flags(flags));
    world.configure_emitter(
        emitter,
        EmitterSetting::LifetimeRange(burst.lifetime, burst.lifetime),
    );
    let start = burst.size as f32 / 175.0;
    world.configure_emitter(emitter, EmitterSetting::StartSizeRange(start, start));
    let end = burst.size.wrapping_add(burst.growth) as f32 / 175.0;
    world.configure_emitter(emitter, EmitterSetting::EndSizeRange(end, end));
    if burst.kind == DebrisKind::FIRST {
        let rate = 15.0 / burst.lifetime;
        world.configure_emitter(emitter, EmitterSetting::FrameRateRange(rate, rate));
    } else {
        world.configure_emitter(emitter, EmitterSetting::InitialFrameRange(0, 12));
    }
    world.spawn_particles(emitter, 1);
}

// =============================================================== F: hit sparks (1EE27C0)

/// F146 \[fixed\]. `func_801094E0`: the flash script at a point (the point twice), three particles.
#[doc(alias = "func_801094E0")]
pub fn spawn_hit_flash<W: ParticleWorld + EffectTablesQuery>(
    world: &mut W,
    position: &Vec3,
    scale: f32,
) {
    let script = world.effect_tables().hit_flash_script;
    world.create_from_script(position, Some(position), scale, 3, script);
}

/// F147 \[fixed O14\]. `func_80109518`: the sparks' script.
#[doc(alias = "func_80109518")]
pub fn hit_spark_script(tables: &EffectTables) -> ParticleScriptRef {
    tables.hit_spark_script
}

/// F147 \[fixed O14: the row by index\]. `func_80109524`: the sprite of a variant.
///
/// # Panics
///
/// For a variant past the table (the original reads the data behind it).
#[doc(alias = "func_80109524")]
pub fn hit_spark_sprite(tables: &EffectTables, variant: usize) -> u16 {
    *tables
        .hit_spark_sprites
        .get(variant)
        .expect("hit spark variant outside the sprite table")
}

/// F148 \[fixed C6; D: `func_800B53A4` takes one argument, the variant passed
/// as a second is not read\]. `func_80109538`: the kit's hit point, else
/// `fallback`; the variant (1 for an attacker of a kind other than 0); with
/// `sparks`: a new emitter of 10 with the variant's sprite and the sparks'
/// script; then the flash.
#[doc(alias = "func_80109538")]
pub fn spawn_hit_effect<
    W: CustomHitsWorld + ParticleWorld + EffectTablesQuery + MarkerKindQuery,
>(
    world: &mut W,
    actor: ActorIndex,
    fallback: &Vec3,
    attacker: Option<MarkerId>,
    sparks: bool,
) {
    let hit = world.custom_hit_point(actor).unwrap_or(*fallback);
    let variant = match attacker {
        Some(marker) if world.marker_kind(marker) != 0 => 1,
        _ => 0,
    };
    if sparks {
        let emitter = world.add_emitter(10);
        let sprite = hit_spark_sprite(world.effect_tables(), variant);
        world.set_emitter_asset(emitter, sprite);
        let script = hit_spark_script(world.effect_tables());
        world.run_particle_script(emitter, Some(&hit), Some(&hit), 1.0, script);
    }
    spawn_hit_flash(world, &hit, 1.0);
}

/// F149 \[fixed; no `return` read\]. `func_80109600`: F148 at the model's centre with sparks.
#[doc(alias = "func_80109600")]
pub fn spawn_hit_sparks<
    W: FrameworkWorld + CustomHitsWorld + ParticleWorld + EffectTablesQuery + MarkerKindQuery,
>(
    world: &mut W,
    actor: ActorIndex,
    attacker: Option<MarkerId>,
) {
    let centre = world.model_centre(actor);
    spawn_hit_effect(world, actor, &centre, attacker, true);
}

/// F149. `func_8010963C`: F148 with sparks at a point.
#[doc(alias = "func_8010963C")]
pub fn spawn_hit_sparks_at<
    W: CustomHitsWorld + ParticleWorld + EffectTablesQuery + MarkerKindQuery,
>(
    world: &mut W,
    actor: ActorIndex,
    fallback: &Vec3,
    attacker: Option<MarkerId>,
) {
    spawn_hit_effect(world, actor, fallback, attacker, true);
}

/// F149. `func_801096C8`: F148 at the model's centre without sparks.
#[doc(alias = "func_801096C8")]
pub fn spawn_hit_flash_only<
    W: FrameworkWorld + CustomHitsWorld + ParticleWorld + EffectTablesQuery + MarkerKindQuery,
>(
    world: &mut W,
    actor: ActorIndex,
    attacker: Option<MarkerId>,
) {
    let centre = world.model_centre(actor);
    spawn_hit_effect(world, actor, &centre, attacker, false);
}

/// F150 \[fixed\]. `func_8010965C`: with a kit's hit point only: a new emitter
/// of 10 with variant 2's sprite and the sparks' script (no flash).
#[doc(alias = "func_8010965C")]
pub fn spawn_custom_hit_sparks<W: CustomHitsWorld + ParticleWorld + EffectTablesQuery>(
    world: &mut W,
    actor: ActorIndex,
) {
    if let Some(hit) = world.custom_hit_point(actor) {
        let emitter = world.add_emitter(10);
        let sprite = hit_spark_sprite(world.effect_tables(), 2);
        world.set_emitter_asset(emitter, sprite);
        let script = hit_spark_script(world.effect_tables());
        world.run_particle_script(emitter, Some(&hit), Some(&hit), 1.0, script);
    }
}

/// F151 \[fixed O8: the base `+ 4` is the actor's position\]. `func_80109704`:
/// F152 at the actor's position.
#[doc(alias = "func_80109704")]
pub fn spawn_debris_column_at<
    W: EngineWorld + ParticleWorld + EffectTablesQuery + ActorPositionQuery,
>(
    world: &mut W,
    actor: ActorIndex,
    column: DebrisColumn,
) {
    let base = world.actor_position(actor);
    spawn_debris_column(world, &base, column);
}

/// F152 \[fixed C7\]. `func_80109748`: `count` bursts of debris kind 0 with the
/// column's colour and a lift of 50, five draws each in the original's order
/// (height, the velocity's y, x, z, the growth).
///
/// The original's TU declares `func_800DC128` as returning `u8`, but the
/// compiled caller keeps the whole word, as the oracle shows (growth ranges
/// above 255 are in the specification).
#[doc(alias = "func_80109748")]
pub fn spawn_debris_column<W: EngineWorld + ParticleWorld + EffectTablesQuery>(
    world: &mut W,
    base: &Vec3,
    column: DebrisColumn,
) {
    let mut position = *base;
    let mut i = 0;
    while i < column.count {
        let rng = world.rng_mut();
        position.y = base.y + rng.next_float_in(column.height_min as f32, column.height_max as f32);
        let vy = rng.next_float_in(4.0, 10.0);
        let vx = rng.next_float_in(-8.0, 8.0);
        let vz = rng.next_float_in(-8.0, 8.0);
        let growth = rng.next_int_in(column.growth_min, column.growth_max);
        let velocity = Vec3 {
            x: vx,
            y: vy,
            z: vz,
        };
        let color = world.effect_tables().debris_column_color;
        spawn_debris(
            world,
            DebrisBurst {
                position: &position,
                direction: Some(&velocity),
                color: Some(&color),
                without_flag_10: 1,
                lifetime: column.lifetime,
                lift: 50.0,
                size: column.size,
                growth,
                kind: DebrisKind::FIRST,
            },
        );
        i += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Records the particle calls the debris makes.
    struct Recorder {
        tables: EffectTables,
        log: Vec<String>,
    }

    impl Recorder {
        fn new() -> Self {
            Recorder {
                tables: EffectTables {
                    debris_sprites: [11, 12, 13],
                    sparkle_script: ParticleScriptRef(1),
                    hit_flash_script: ParticleScriptRef(2),
                    hit_spark_script: ParticleScriptRef(3),
                    hit_spark_sprites: vec![21, 22, 23],
                    debris_column_color: Rgba8::default(),
                },
                log: Vec::new(),
            }
        }
    }

    impl EffectTablesQuery for Recorder {
        fn effect_tables(&self) -> &EffectTables {
            &self.tables
        }
    }

    impl ParticleWorld for Recorder {
        fn draw_emitters_second_pass(&mut self, _: &mut bt_render::gfx::display_list::DisplayList) {
            unreachable!()
        }
        fn draw_emitters_first_pass(&mut self, _: &mut bt_render::gfx::display_list::DisplayList) {
            unreachable!()
        }
        fn draw_weather(&mut self) {
            unreachable!()
        }
        fn slot_emitter(&mut self, _: u32) -> EmitterId {
            unreachable!()
        }
        fn set_emitter_asset(&mut self, _: EmitterId, asset: u16) {
            self.log.push(format!("asset {asset}"));
        }
        fn run_particle_script(
            &mut self,
            _: EmitterId,
            _: Option<&Vec3>,
            _: Option<&Vec3>,
            _: f32,
            _: ParticleScriptRef,
        ) -> EmitterId {
            unreachable!()
        }
        fn add_emitter(&mut self, _: i32) -> EmitterId {
            unreachable!()
        }
        fn debris_emitter(&mut self, kind: u8) -> EmitterId {
            self.log.push(format!("emitter {kind}"));
            EmitterId(7)
        }
        fn create_from_script(
            &mut self,
            _: &Vec3,
            _: Option<&Vec3>,
            _: f32,
            _: i32,
            _: ParticleScriptRef,
        ) -> EmitterId {
            unreachable!()
        }
        fn spawn_particles(&mut self, _: EmitterId, count: i32) {
            self.log.push(format!("spawn {count}"));
        }
        fn configure_emitter(&mut self, _: EmitterId, setting: EmitterSetting) {
            self.log.push(format!("{setting:?}"));
        }
        fn update_shared_emitters(&mut self) {
            unreachable!("update_shared_emitters is not called by effects")
        }
        fn update_emitters(&mut self) {
            unreachable!("update_emitters is not called by effects")
        }
        fn update_weather(&mut self) {
            unreachable!("update_weather is not called by effects")
        }
    }

    fn burst(position: &Vec3, kind: u8) -> DebrisBurst<'_> {
        DebrisBurst {
            position,
            direction: None,
            color: None,
            without_flag_10: 0,
            lifetime: 2.0,
            lift: 0.0,
            size: 175,
            growth: 175,
            kind: DebrisKind(kind),
        }
    }

    #[test]
    fn the_first_kind_gets_a_frame_rate_and_the_others_an_initial_frame() {
        let position = Vec3::ZERO;
        let mut world = Recorder::new();
        spawn_debris(&mut world, burst(&position, 0));
        assert!(
            world
                .log
                .iter()
                .any(|l| l.starts_with("FrameRateRange(7.5"))
        );
        assert_eq!(world.log.last().unwrap(), "spawn 1");
        let mut world = Recorder::new();
        spawn_debris(&mut world, burst(&position, 2));
        assert!(
            world
                .log
                .iter()
                .any(|l| l.starts_with("InitialFrameRange(0, 12"))
        );
        assert_eq!(world.log[1], "asset 13");
    }

    #[test]
    #[should_panic(expected = "debris kind outside the three slots")]
    fn a_fourth_debris_kind_panics() {
        let position = Vec3::ZERO;
        spawn_debris(&mut Recorder::new(), burst(&position, 3));
    }

    #[test]
    #[should_panic(expected = "hit spark variant outside the sprite table")]
    fn a_fourth_spark_variant_panics() {
        let _ = hit_spark_sprite(&Recorder::new().tables, 3);
    }

    #[test]
    fn the_spark_sprites_are_by_row() {
        let tables = Recorder::new().tables;
        assert_eq!(hit_spark_sprite(&tables, 0), 21);
        assert_eq!(hit_spark_sprite(&tables, 2), 23);
        assert_eq!(hit_spark_script(&tables), ParticleScriptRef(3));
    }
}
