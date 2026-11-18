# Plan: `bt_game::subsystems::effects` (from `core2/1E78BF0.c`, `core2/1E8DCD0.c`, `core2/1EE27C0.c`; decomp `dd255b2`)

Read `progress.md` §0 first (the group's cut, stand-ins and questions).

## 1. Summary

The root of the effects module: four helpers that put air bubbles, a
ripple, a sparkle or a splash at the player; the debris burst (a shared
emitter configured for one particle); and the hit sparks of a hit (a
flash at the hit point, sparks of one of two variants, the debris
column). Everything is a call into `bt_render::particles` or into the
module's leaves (4d L5); the root has no state.

The shape: an empty state struct (the leaves add their fields); free
functions over `ParticleWorld`, `PlayerWorld` and the leaf methods; the
ROM tables as `EffectTables`.

## 2. Contract (ids C1…)

| Id | Original (callers) | Reads / writes | Calls, in order | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `func_8009FBB0` (several: 4c's swim, paddle and torpedo states), `FC34` (1: 4c) | – | `water_height`; `spawn_air_bubbles(position, half_size, height, 1.0)` / `player_position`, `water_height`, `water_flags`, `spawn_ripple_with_flags` | none | – | none | – | the player as a slot | – |
| C2 | `FC80` (2: 4c) | – | `player_position`; three `next_float_in` (x, y, z); `create_from_script(position, none, 1.0, 1, sparkle)` | none | the scale passed as its bit pattern | none | – | rng as context | `return` absent, not read |
| C3 | `FD24` (4: 4c's swim states) | – | `in_water`; if so: `model_point` (feet or other), `water_height`, `yaw`, `spawn_splash(…, 8.0)`, `VelocityCone`, `spawn(3)`, `VelocityCone`, `spawn(2)` | four float-to-`i16` conversions of `yaw ± 35` | `from_feet` raw (O1) | none | in water and not; yaw near ±32767 | – | – |
| C4 | `B4470` (C7, actors, one caller the table does not place) | r `debris_sprites` | `shared_emitter(kind)`, `set_asset`, `set_fade`, `set_origin`, `scale_into` (direction), `set_velocity_box`, `set_color` (if any), `set_flags`, `set_lifetime_range`, `set_start_size_range`, `set_end_size_range`, `set_frame_rate_range` (kind 0) or `set_initial_frame_range`, `spawn(1)` | six float-to-`i16` conversions of the velocity (three values, each converted twice) | `without_flag_10` raw | none | kind 0 to 2 and 3 (panic "debris kind outside the three slots", DEVIATIONS row; the case check closes the domain: all 12 callers pass literals 0 to 2, P2-53); direction none; lift 0.0 and not; lifetime 0.0 (division) | the shared slots as state | – |
| C5 | `801094E0` (2), `09518`, `09524` (1 each) | r the scripts, sprites | `create_from_script(pos, pos, scale, 3, flash)` | none | – | none | variant 0, 1, 2 and 3 (panic) | – | – |
| C6 | `09538` (3: C7's), `09600` (1: 4a), `0963C` (1: wave 5), `096C8` (1: 4c), `0965C` (1: wave 5) | r `marker_kind` | `custom_hit_point`; else the fallback; with sparks: `add_emitter(10)`, `set_asset(sprite)`, `run_particle_script(pos, pos, 1.0, sparks)`; then C5's flash. `0965C`: only with a hit point, variant 2, no flash | none | attacker kind 0 or other | none | attacker none, kind 0, kind 1 | `custom_hit_point` as a stub with and without a point | `func_800B53A4`'s ignored second argument |
| C7 | `09704` (1: wave 5, with an actor), `09748` (1: `09704`) | r the actor's position | per burst: `next_float_in` (height), three `next_float_in` (velocity y, x, z), `next_int_in` (growth); C4 | C4's | – | none | count 0, 1, 3 | rng as context | – |

Exceptions to O6, O7: none (no out-parameters; C4's setters keep the
original's order). Stopping inputs (O9): C3 a yaw that makes `yaw + 35`
leave `i32` (not reachable from a real yaw; the conversion is still
`truncate_to_i32`); C4 a direction whose scaled components leave `i32`.

[D]: `func_80109538` calls `func_800B53A4` with two arguments; the
callee takes one (`bt_render::particles::manager::add`), so the variant
does not reach it.

## 3. State (ids T…)

| Original | Class | Becomes |
|---|---|---|
| `D_80127F00[3]` | `bt_render::particles`' state (`SharedEmitterCache`, R-4.11) | not here; reached through `ParticleWorld::shared_emitter` |
| `D_8011A5B0`, `D_80119220`, `D_8012461C`, `D_8012464C`, `D_801245A0`, `D_80124688` | initialised data | `EffectTables` (T36; ROM) |

## 4. and 5. Types and functions (ids T…, F…)

The compiled declarations (`workers/p4b/g4/src/effects.rs`):

```rust
//! Unit 5: `bt_game::subsystems::effects` (plan `effects.md`; from
//! `core2/1E78BF0.c` (the player's effects), `core2/1E8DCD0.c`
//! (`func_800B4470`), `core2/1EE27C0.c` (hit sparks)). Declarations only.
#![allow(dead_code, unused_variables)]

use crate::standins::*;
use bt_core::math::color::Rgba8;

/// T35 [fixed 4b S15]. The state of `subsystems::effects`: the root keeps no
/// global (the debris slots are `bt_render::particles`' `SharedEmitterCache`);
/// the leaves (4d L5) add theirs (R-leaf).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Effects {}

/// The state trait [fixed 4b F15].
pub trait EffectsState {
    fn effects(&self) -> &Effects;
    fn effects_mut(&mut self) -> &mut Effects;
}

/// T36 [fixed R-1.10]. The TU parts' initialised data, read from the ROM by
/// `bt_game`'s loader: the debris sprites (`D_8011A5B0`, one per debris
/// kind), the sparkle's script (`D_80119220`), the hit flash's and the
/// sparks' scripts (`D_8012461C`, `D_8012464C`), the sparks' sprites
/// (`D_801245A0`, the first halfword of each 32-byte row), the debris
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

/// T37 [preferred; O2 newtype, O5 Q-4b4-11, P2-53]. A kind of debris: the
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

/// T38 [preferred]. A burst of debris: `func_800B4470`'s arguments.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DebrisBurst<'a> {
    pub position: &'a Vec3,
    /// [O4: tested against NULL] the direction (scaled to 30); none: no velocity.
    pub direction: Option<&'a Vec3>,
    /// [O4: tested against NULL] the particles' colour; none leaves the emitter's.
    pub color: Option<&'a Rgba8>,
    /// [O1: tested against 0, P] flags 0x228 when non-zero, 0x238 when 0.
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

/// T39 [preferred]. A column of debris (`func_80109748`'s arguments after the base).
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

/// F140 [fixed 4b F35 (empty there); 4d F8 (not repeated); NEW by R-up].
/// Up-calls into `subsystems::effects`.
pub trait EffectsWorld: Sized {
    /// `func_8009FBB0`, `func_8009FC34`, `func_8009FC80`, `func_8009FD24` (callers: 4c).
    fn spawn_player_air_bubbles(&mut self, player: PlayerSlot, position: &Vec3, half_size: f32) -> EmitterId;
    fn spawn_player_ripple(&mut self, player: PlayerSlot, size: i32);
    fn spawn_player_sparkle(&mut self, player: PlayerSlot);
    fn spawn_player_splash(&mut self, player: PlayerSlot, from_feet: i32);
    /// `func_800B4470` (5b-1's `spawn_dust_cloud`; callers 4a, 4d, wave 5).
    fn spawn_debris(&mut self, burst: DebrisBurst<'_>);
    /// `func_801094E0`, `func_80109600`, `func_8010963C`, `func_8010965C`,
    /// `func_801096C8`, `func_80109704`, `func_80109748`.
    fn spawn_hit_flash(&mut self, position: &Vec3, scale: f32);
    fn spawn_hit_sparks(&mut self, actor: ActorIndex, attacker: Option<MarkerId>);
    fn spawn_hit_sparks_at(&mut self, actor: ActorIndex, fallback: &Vec3, attacker: Option<MarkerId>);
    fn spawn_custom_hit_sparks(&mut self, actor: ActorIndex);
    fn spawn_hit_flash_only(&mut self, actor: ActorIndex, attacker: Option<MarkerId>);
    fn spawn_debris_column_at(&mut self, actor: ActorIndex, column: DebrisColumn);
    fn spawn_debris_column(&mut self, base: &Vec3, column: DebrisColumn);
    // -- NEW: the root's call into its leaf (R-leaf; 4d §5.5 L5 `fx/ripple.c` 1)
    /// `_fxripple_entrypoint_1`: a ripple of a size at a position with the water's flags.
    fn spawn_ripple_with_flags(&mut self, size: i32, position: &Vec3, flags: u32);
}

/// 4d F8's `spawn_air_bubbles` and `spawn_splash`, with the results this unit
/// reads (Q-4b4-20: 4d declares them without a result).
pub trait LeafEffects {
    fn spawn_air_bubbles(&mut self, position: &Vec3, half_size: f32, count: f32, scale: f32) -> EmitterId;
    fn spawn_splash(&mut self, position: &Vec3, size: f32) -> EmitterId;
}

/// The actor's position (stage F `Actor::position`, +0x04): state, not a call.
pub trait ActorPositionQuery {
    fn actor_position(&self, actor: ActorIndex) -> Vec3;
}

/// The marker's kind (stage F `Marker`, the field `func_80109538` reads): state.
pub trait MarkerKindQuery {
    fn marker_kind(&self, marker: MarkerId) -> u8;
}

// =============================================================== F: the player's effects (1E78BF0)

/// F141 [fixed]. `func_8009FBB0`: air bubbles at `position` at the player's
/// water height (`count`), scale 1.0; the emitter.
#[doc(alias = "func_8009FBB0")]
pub fn spawn_player_air_bubbles<W: PlayerWorld + LeafEffects>(world: &mut W, player: PlayerSlot, position: &Vec3, half_size: f32) -> EmitterId { todo!() }
/// F142 [fixed]. `func_8009FC34`: a ripple at the player's position at its
/// water height, with its water flags.
#[doc(alias = "func_8009FC34")]
pub fn spawn_player_ripple<W: PlayerWorld + EffectsWorld>(world: &mut W, player: PlayerSlot, size: i32) { todo!() }
/// F143 [fixed C3; no `return` read]. `func_8009FC80`: one sparkle at a
/// random offset around the player (three draws: x, y, z), scale 1.0 (passed
/// as its bits), no second point.
#[doc(alias = "func_8009FC80")]
pub fn spawn_player_sparkle<W: PlayerWorld + EngineWorld + ParticleWorld + EffectTablesQuery>(world: &mut W, player: PlayerSlot) { todo!() }
/// F144 [fixed C4]. `func_8009FD24`: in water: a splash at the player's feet
/// or other model point (`from_feet`, O1: tested against 0) at the water
/// height, then two velocity cones around the yaw, each followed by a spawn.
#[doc(alias = "func_8009FD24")]
pub fn spawn_player_splash<W: PlayerWorld + LeafEffects + ParticleWorld>(world: &mut W, player: PlayerSlot, from_feet: i32) { todo!() }

// =============================================================== F: debris (1E8DCD0)

/// F145 [fixed C5, O7]. `func_800B4470`: the debris kind's shared emitter,
/// its setters in the original's order (six float-to-`i16` conversions of
/// the velocity, each can stop), one particle.
#[doc(alias = "func_800B4470")]
pub fn spawn_debris<W: ParticleWorld + EffectTablesQuery>(world: &mut W, burst: DebrisBurst<'_>) { todo!() }

// =============================================================== F: hit sparks (1EE27C0)

/// F146 [fixed]. `func_801094E0`: the flash script at a point (the point twice), three particles.
#[doc(alias = "func_801094E0")]
pub fn spawn_hit_flash<W: ParticleWorld + EffectTablesQuery>(world: &mut W, position: &Vec3, scale: f32) { todo!() }
/// F147 [fixed O14: the row by index]. `func_80109518`, `func_80109524`: the
/// sparks' script; the sprite of a variant (panics past the table, C6).
#[doc(alias = "func_80109518")]
pub fn hit_spark_script(tables: &EffectTables) -> ParticleScriptRef { todo!() }
#[doc(alias = "func_80109524")]
pub fn hit_spark_sprite(tables: &EffectTables, variant: usize) -> u16 { todo!() }
/// F148 [fixed C6; D: `func_800B53A4` takes one argument, the variant passed
/// as a second is not read]. `func_80109538`: the kit's hit point, else
/// `fallback`; the variant (1 for an attacker of a kind other than 0); with
/// `sparks`: a new emitter of 10 with the variant's sprite and the sparks'
/// script; then the flash.
#[doc(alias = "func_80109538")]
pub fn spawn_hit_effect<W: CustomHitsWorld + ParticleWorld + EffectTablesQuery + MarkerKindQuery>(world: &mut W, actor: ActorIndex, fallback: &Vec3, attacker: Option<MarkerId>, sparks: bool) { todo!() }
/// F149 [fixed; no `return` read]. `func_80109600`, `func_8010963C`,
/// `func_801096C8`: F148 at the model's centre with sparks, at a point with
/// sparks, at the centre without.
#[doc(alias = "func_80109600")]
pub fn spawn_hit_sparks<W: FrameworkWorld + CustomHitsWorld + ParticleWorld + EffectTablesQuery + MarkerKindQuery>(world: &mut W, actor: ActorIndex, attacker: Option<MarkerId>) { todo!() }
#[doc(alias = "func_8010963C")]
pub fn spawn_hit_sparks_at<W: CustomHitsWorld + ParticleWorld + EffectTablesQuery + MarkerKindQuery>(world: &mut W, actor: ActorIndex, fallback: &Vec3, attacker: Option<MarkerId>) { todo!() }
#[doc(alias = "func_801096C8")]
pub fn spawn_hit_flash_only<W: FrameworkWorld + CustomHitsWorld + ParticleWorld + EffectTablesQuery + MarkerKindQuery>(world: &mut W, actor: ActorIndex, attacker: Option<MarkerId>) { todo!() }
/// F150 [fixed]. `func_8010965C`: with a kit's hit point only: a new emitter
/// of 10 with variant 2's sprite and the sparks' script (no flash).
#[doc(alias = "func_8010965C")]
pub fn spawn_custom_hit_sparks<W: CustomHitsWorld + ParticleWorld + EffectTablesQuery>(world: &mut W, actor: ActorIndex) { todo!() }
/// F151 [fixed O8: the base `+ 4` is the actor's position]. `func_80109704`:
/// F152 at the actor's position.
#[doc(alias = "func_80109704")]
pub fn spawn_debris_column_at<W: EngineWorld + ParticleWorld + EffectTablesQuery + ActorPositionQuery>(world: &mut W, actor: ActorIndex, column: DebrisColumn) { todo!() }
/// F152 [fixed C7]. `func_80109748`: `count` bursts of debris kind 0 with the
/// column's colour and a lift of 50, five draws each in the original's order
/// (height, the velocity's y, x, z, the growth).
#[doc(alias = "func_80109748")]
pub fn spawn_debris_column<W: EngineWorld + ParticleWorld + EffectTablesQuery>(world: &mut W, base: &Vec3, column: DebrisColumn) { todo!() }
```

| Id | Original(s) | Rust item | Kind | Contract | |
|---|---|---|---|---|---|
| F141 | `func_8009FBB0` | `spawn_player_air_bubbles` | ported | C1 | fixed |
| F142 | `8009FC34` | `spawn_player_ripple` | ported | C1 | fixed |
| F143 | `8009FC80` | `spawn_player_sparkle` | ported | C2 | fixed |
| F144 | `8009FD24` | `spawn_player_splash` | ported | C3 | fixed |
| F145 | `800B4470` | `spawn_debris` | ported | C4 | fixed |
| F146 | `801094E0` | `spawn_hit_flash` | ported | C5 | fixed |
| F147 | `80109518`, `80109524` | `hit_spark_script`, `hit_spark_sprite` | ported | C5 | fixed |
| F148 | `80109538` | `spawn_hit_effect` | ported | C6 | fixed |
| F149 | `80109600`, `8010963C`, `801096C8` | `spawn_hit_sparks`, `spawn_hit_sparks_at`, `spawn_hit_flash_only` | ported | C6 | fixed |
| F150 | `8010965C` | `spawn_custom_hit_sparks` | ported | C6 | fixed |
| F151 | `80109704` | `spawn_debris_column_at` | ported | C7 | fixed |
| F152 | `80109748` | `spawn_debris_column` | ported | C7 | fixed |

15 functions, all ported; none merged, split, deferred or dropped.
`DebrisBurst` (T38) gathers `func_800B4470`'s nine arguments (preferred:
the signature would have ten parameters with the world).

## 6. The cut

One file `subsystems/effects.rs` (about 160 lines of C); the leaves'
files beside it (4d L5).

## 7. Idioms

- **The debris kind is both a slot and a sprite**, and kind 0 is
  recognised by the sprite's address: the port tests `kind ==
  DebrisKind::FIRST`.
- **`func_80109704`'s `base + 4`** is the position of the actor it is
  given (stage F `Actor::position` at +0x04; O8).
- **F143's scale** is written as an integer bit pattern in the C: it is
  1.0.

## 8. Names (ids N…)

| Original | Name |
|---|---|
| `func_8009FBB0`, `FC34`, `FC80`, `FD24` | `spawn_player_air_bubbles`, `_ripple`, `_sparkle`, `_splash` |
| `func_800B4470` | `spawn_debris` (5b-1: `spawn_dust_cloud`; the C says debris; preferred) |
| `func_801094E0`, `09538`, `09600`, `0963C`, `0965C`, `096C8` | `spawn_hit_flash`, `spawn_hit_effect`, `spawn_hit_sparks`, `_at`, `spawn_custom_hit_sparks`, `spawn_hit_flash_only` |
| `func_80109704`, `09748` | `spawn_debris_column_at`, `spawn_debris_column` |
| `func_800B4470`'s arguments | position, direction, colour, `without_flag_10`, lifetime, lift, size, growth, kind |

## 9. For the specification and the adapter

- **Stubs** (all logged with their arguments, in order): the particle
  calls of C4 to C7 (the emitter id a counter), the leaf effects, the
  player queries (fixed values), `custom_hit_point` (with and without a
  point).
- **Specials:** C4 lift 0.0 and 1.0, direction none and a unit vector,
  colour none and present, `without_flag_10` 0 and 1, kinds 0 and 1;
  C6 attacker none, kind 0, kind 3; C3 in water and not, `from_feet` 0
  and 1.
- **Random context:** rng state as a context word for C2 and C7.
- **Unit tests only:** kind 3 and variant 3 (panics).

## 10. Considered and rejected

- **Ten parameters for `spawn_debris`:** the brief's limit; one struct.
- **`bool` for `without_flag_10` and `from_feet`:** O1, raw tests
  against 0 of values callers pass through.
- **`func_800B53A4(10, variant)` as two arguments:** the callee has one.

## 11. Open questions

Q-4b4-3 (`without_flag_10`), Q-4b4-11, Q-4b4-18 (the attacker's kind),
Q-4b4-20 (the leaves' results). None of its own.

## 12. Checks

- [x] The C of all 15 functions read in full; each appears once.
- [x] Contract table complete; stop points and wraps filled.
- [x] Thresholds: the lift's 0.0 test; the kind 0 test.
- [x] Pointers into tables: sprites and rows by index (O14); `base + 4` (O8).
- [x] Flags: O1 (`without_flag_10`, `from_feet`); O4 (direction, colour, attacker).
- [x] No `&mut` output.
- [x] No duplicate type: `VelocityCone`, `Rgba8`, `EmitterId` used from
      the snapshot.
- [x] Initialised data as ROM content; no values.
- [x] The declarations compile.
- [ ] Not checked: the leaves' signatures beyond 4d F8; what flag 0x10
      of an emitter does.
