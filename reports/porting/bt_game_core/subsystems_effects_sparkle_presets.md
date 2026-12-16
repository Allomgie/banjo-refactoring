# Findings report: `bt_game_core::subsystems::effects::{sparkle, generic_presets, egg_effects}` (wave 4d, unit `l5/sparkle_presets`)

Port of the sparkle presets: the collectible sparkle kinds on the shared gold-sparkle emitter, its slot reservation, the twinkles, the ambient sparkle actor, the generic preset getters and the egg effects (`overlays/fx/{sparkle,spgold,twinkle,genlist,egg}.c`, `overlays/ch/sparkle.c`): 30 originals (2264 bytes), 22 items, none deferred, none dropped. The six TUs are this unit's alone: one mapping fragment (all six "ported").
Plan: `plans/4d/l5/sparkle_presets.md`. Files: `crates/bt-game-core/src/subsystems/effects/sparkle.rs` (twinkle, gold sparkle, kinds, ambient sparkle), `generic_presets.rs`, `egg_effects.rs`, and the unit tests `sparkle_tests.rs` (17) and `egg_effects_tests.rs` (14), declared with `#[path]` as in the water unit.
Adapter and test (`mips-runner/port_tests`): `src/subsystems_effects_sparkle.rs` (one adapter, six specifications), `tests/subsystems_effects_sparkle.rs` (six oracle tests).

**Root edit (one):** `subsystems/effects.rs`: `pub struct Effects { pub sparkle: sparkle::SparkleState }` (was `Effects {}`), the gold slot's state. Grep of both repositories for `Effects {` found no struct literal of it elsewhere (every other hit is a different type: `WeatherEffects`, `VertexEffects`, `MapMeshEffects`), and clippy `--all-targets` on both repositories compiles, so no other file is a root edit.

## Functions (30 originals, 22 items)

| Original | Rust item |
|---|---|
| `fxsparkle_entrypoint_0` | `sparkle::spawn_sparkle_at_short` |
| `fxsparkle_entrypoint_1` | `sparkle::spawn_sparkle` |
| `fxsparkle_entrypoint_2`, `fxspgold_entrypoint_0` | `sparkle::release_gold_sparkle_slot` |
| `fxsparkle_entrypoint_3`, `fxspgold_entrypoint_1` | `sparkle::reserve_gold_sparkle_slot` |
| `fxspgold_entrypoint_2` | `sparkle::gold_sparkle_at` |
| `fxtwinkle_entrypoint_0`, `_1`, `_2` | `spawn_gold_twinkle`, `spawn_twinkle`, `spawn_slow_twinkle` |
| `func_80800000_chsparkle`, `chsparkle_entrypoint_0` | `update_ambient_sparkle`, `ambient_sparkle_entry` |
| `fxgenlist_entrypoint_0..3` | `generic_presets::{pillar_debris_script, jiggy_script, explosion_script, unused_preset_script}` |
| `func_80800000_fxegg` | `egg_effects::burst_row` |
| `fxegg_entrypoint_0` | `spawn_egg_burst` |
| `func_8080009C_fxegg`, `func_808000F8_fxegg`, `func_808001CC_fxegg`, `func_80800410_fxegg` | `burst_emitter`, `trail_on`, `flame_on`, `moving_trail_on` |
| `fxegg_entrypoint_1`, `_2`, `_4` | `spawn_egg_trail_slot12`, `spawn_egg_trail_slot11`, `spawn_clockwork_egg_trail` |
| `fxegg_entrypoint_3` | `spawn_fire_egg_flame` |
| `fxegg_entrypoint_5` | `spawn_egg_smoke` |
| `fxegg_entrypoint_6`, `_7`, `_8` | `spawn_golden_egg_trail`, `spawn_moving_egg_trail_slot11`, `spawn_moving_egg_trail_slot12` |

31 specification entries (`fxegg_entrypoint_5` has two: one with a velocity, one with NULL), 0 mismatches in the last oracle run.

## Design

- **Free functions over narrow service traits**: `SparkleServices` (the cache's three calls, the presets, the random draws, the camera), `EggServices` (burst table row, `func_800BA670`, scripts), `GenericPresets`. Scripts and ROM tables are named by symbol (`SparkleScript`, `EggScript`, `GenericScript`) and resolved by the world.
- **The gold slot** (`D_80127115 + 0xB`) is `SparkleState::gold_slot`, a field of the root's `Effects`; the cache's `sparkle_init`/`sparkle_free` forward to `release_gold_sparkle_slot`/`reserve_gold_sparkle_slot` (the fxsparkle/fxspgold pairs are merged, both aliases).
- **The ambient sparkle** draws in the original's order: sprite (int 0..5), emitter, camera, angle spread (-90..90), height (0..120); its descriptor sets `update` and `alternative_update` (the path follow).
- **The smoke** takes 0.15 of the velocity through `truncate_to_i32` then `as i16`; without a velocity the box is left.

## Helpers

None (the adapter has `SPEC`, `SPECS` and `candidate`; the test worlds are in the `*_tests.rs` files).

## Deviations from the plan

- **Narrow service traits** (`SparkleServices`, `EggServices`, `GenericPresets`) instead of the plan's wider world bounds, one method per original callee (accepted by the coordinator).
- **`spawn_sparkle_at_short` takes a `ShortVec3`**, not the plan's `IntVec3`: the original converts with `func_800EE88C` (`short_to_float`).
- **`gold_sparkle_at`, `update_ambient_sparkle`, `burst_row`, `burst_emitter`, `trail_on`, `flame_on`, `moving_trail_on` are `pub`**: the specifications have entries of their own for these originals, which the adapter calls directly.
- `update_ambient_sparkle` is bounded by `ActorWorld + ParticleWorld + SparkleServices` (not the full `AmbientSparkleBounds`), so the adapter need not implement what it never calls.

## C lookups

- `func_800EE88C` is the short-to-float vector copy (`bt_core::math::vec3::short_to_float`); all 21 preset words and 5 ambient sprite words are read from the build by symbol (`[[rom]]`), none is written into the repository.
- `fxsparkle_entrypoint_2`/`_3` call through to `fxspgold_entrypoint_0`/`_1` (loader stubs run for real in the specification).
- `func_800BA75C` is `EmitterSetting::Origin`, `func_800BA930` is `VelocityBox`; `func_800BA670` (asset type from) is the only setter `ParticleWorld` lacks, hence `EggServices::set_emitter_asset_type_from`.

## Glitch candidates and narrowed domains

- **G row: a sparkle kind outside 0 to 20.** The original reads beside the table of presets; the port panics "sparkle kind outside the table" after the gold sparkle ran. In the specification the cases are undefined in the port (47 of 1200 cases, counted, not compared). All callers pass literals in the table.
- **G row: no row of kind 1 in the burst table**: the original searches for ever; the port panics "egg burst table lacks kind 1". The real table has the row.
- A preset table entry of 0 (no script) keeps only the gold sparkle; the real table has 21 non-zero entries, so this path is tested by a unit test only.

## B-10 (subnormal results)

`fxegg_entrypoint_5` (`spawn_egg_smoke`): the velocity is scaled by 0.15; with a component just above 1.2·10⁻³⁸ the product is subnormal, the console flushes it to zero, the host keeps it and the conversion differs (6 of 300 cases with the values on). The first entry carries `b10` with the reason; row in `deviations_sec5.md` (unreachable: callers pass a thrown egg's velocity).

## Declarations added

`integration/types.toml`: `SparkleState`, `SparkleKind`, `SparkleScript`, `GenericScript`, `EggBurstRow` (origin `src/overlays/fx/egg.c:EggEffectRecord`), `EggScript`. `integration/mapping.toml`: the six TUs "ported". `integration/lib_rs.txt`: `pub mod subsystems_effects_sparkle;`. `integration/deviations_sec5.md`: one B-10 row.

## Deferred

Nothing.

## Not needed

No mutants for the `*_tests.rs` files, the oracle test, or the adapter's plumbing (decoding, dispatch, reading inputs, write-back, the unreachable trait stubs); of the adapter only the script indices and symbols, the ROM word indices and the stubs' argument routing.

## Tests and checks

- Oracle: 3 runs. w2-o0001: build error (a type annotation); w2-o0002: red (`fxsparkle_entrypoint_0` took a `ShortVec3`; the egg smoke's B-10 cases; a signed radix literal in a spec); w2-o0003: green (31 entries, 0 mismatches). A later run is part of every mutation baseline and the gate.
- Unit tests: 31 (17 + 14): the order of every preset's calls, the table's ends and the panics, the gold slot kept and released, the twinkle's sprite as 16 bits, the ambient sparkle's geometry and draws, the descriptor's hooks, the smoke's shorts, the burst table fallback.
- Checks: `check_mapping.py tree` and `coverage`, `lint_port.py`, `spec_skeleton.py --check` (6 specs, 0 TODO), `fn_coverage.py`, `cargo doc -D warnings`, clippy `-D warnings` on both repos, `cargo fmt --check`.
- Gate: see the final message.
- Mutation: `scripts/mutants.toml`, 152 mutants (48 `sparkle.rs`, 4 `generic_presets.rs`, 57 `egg_effects.rs`, 32 adapter, and 11 appended re-targets that repeat the text of an earlier mutant so that its entry runs against the egg specification). The final round runs all 152 on the final tree in two chunks of about 76; the tickets, their counts and their hash lines are quoted in the mutation message to the coordinator, not here. Expected, from the earlier rounds: every mutant caught by the oracle except the following.
  - Caught by a unit test only (`caught-unit`): `m001` and `m012` (the table's bounds 20 and 21: a kind outside the table is undefined in the oracle), `m048` (`PathWorld::follow_path` is unreachable in the adapter; `the_alternative_update_follows_the_path`), `m081` (a negative slot widened as unsigned 16: the real table's slots are small and positive; `a_negative_slot_is_sign_extended_to_the_service`).
  - Equivalent (`expect = "equivalent"`): `m141`, the adapter's capacity routed as 1: every caller of the service asks for capacity 1.
