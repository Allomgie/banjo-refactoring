# Findings report: `bt_game_core::subsystems::effects::{lights::{demon, fader, halo}, electric_sparks}` (wave 4d, unit `l5/lights`)

Port of the light actors and the electric fence's shared effects: the light demons (a path follower with a point light, and a player interrupter), the light fader (the shared fade-out of a point light and its helper actor), the light halo (a probed glow billboard) and the fence's zap and arc (`overlays/ch/light/{demon,fader,halo}.c` and the two shared entries `chelectricfence_entrypoint_1` and `_2` of `overlays/ch/electricfence.c`): 19 originals (3504 bytes), 19 items, none deferred, none dropped.
Plan: `plans/4d/l5/lights.md`. Files: `crates/bt-game-core/src/subsystems/effects/lights.rs` (the shared `LightServices` and the local-word helpers; root edit), `lights/demon.rs`, `lights/fader.rs`, `lights/halo.rs`, `electric_sparks.rs`, and the unit tests `lights_tests.rs` (28), declared with `#[path]`.
Adapter and test (`mips-runner/port_tests`): `src/subsystems_effects_lights.rs` (one adapter, four specifications), `tests/subsystems_effects_lights.rs` (four oracle tests).

**Root edits (two):** `subsystems/effects.rs` gets `pub mod lights;` and `pub mod electric_sparks;` (the module declarations), and `lights.rs` is the new shared module (`LightServices`, `local_word`, `set_local_word`). `port_tests/src/lib.rs`: `pub mod subsystems_effects_lights;` (`integration/lib_rs.txt`).

## Functions (19 originals, 19 items)

| Original | Rust item |
|---|---|
| `chlightdemon_entrypoint_0` | `demon::light_demon_entry` |
| `func_8080000C_chlightdemon` | `demon::follow_path_with_light` |
| `func_8080003C_chlightdemon` | `demon::light_demon_first_update` |
| `func_80800060_chlightdemon` | `demon::light_demon_on_message` |
| `func_808000D8_chlightdemon` | `demon::interrupt_player_on_state` |
| `chlightdemon_entrypoint_1` | `demon::player_interrupt_entry` |
| `chlightfader_entrypoint_0` | `fader::light_fader_entry` |
| `func_8080000C_chlightfader` | `fader::light_fader_first_update` |
| `func_80800014_chlightfader` | `fader::fade_light` |
| `chlightfader_entrypoint_1` | `fader::fade_out_light` |
| `chlightfader_entrypoint_2` | `fader::fade_out_light_later` |
| `func_80800000_chlighthalo` | `halo::move_halo_probe` |
| `func_80800030_chlighthalo` | `halo::release_halo_probe` |
| `func_80800068_chlighthalo` | `halo::draw_halo` (with `edge_fade`) |
| `func_80800448_chlighthalo` | `halo::light_halo_on_message` (with `halo_colour`) |
| `func_80800630_chlighthalo` | `halo::light_halo_first_update` |
| `chlighthalo_entrypoint_0` | `halo::light_halo_entry` |
| `chelectricfence_entrypoint_1` | `electric_sparks::electric_zap` |
| `chelectricfence_entrypoint_2` | `electric_sparks::electric_arc` |

21 specification entries (the halo's draw has three, one per answer of the probe), 0 mismatches in the last oracle run.

## Design

- **Free functions over narrow service traits**, one method per original callee that the oracle stubs: `LightServices` (shared: allocate, place, radii, colour, flags, lit, free and the getters), `LightDemonServices`, `LightFadeServices`, `LightHaloServices`, `ElectricSparkServices`; the bounds (`LightDemonBounds` …) add `ActorWorld`, `ParticleWorld` and `OcclusionWorld`. Pure maths of `bt_core` run for real. ROM tables and particle scripts are named by symbol and resolved by the world.
- **The demon keeps its light's id** in the actor's local block (+0x10, `local_word`) and, as in the original, never frees it. The halo keeps the light's id at +0x0C and the probe's handle at +0x1C.
- **The fader's state is the helper's data block 0** (`LightFade`, 0x3C bytes, typed by the world through `LightFadeServices::fade_state`). `fade_out_light` queues a deferred call (hook `fade_out_light_later`, words light, the duration's bits, flags) unless a screen transition runs (then the light is freed at once); the hook spawns the helper actor 0x33C at the light and copies the light's colour and radii twice (start and current).
- **The zap and arc are plain functions** (as the mapping's note says), taking the calling actor and a position or a box; the zap's fade goes through `ElectricSparkServices::fade_light_out`, which the world forwards to `fader::fade_out_light`.
- **The halo's draw** follows the probe's answer: seen = alpha target 255, hidden = 0.3 of the alpha (drawn while not 0), unknown and drawn before = the edges of the screen fade it; the alpha moves half way; the billboard is drawn through the halo's sprite services (`set_halo_combine_mode`, `set_halo_colour`, `set_halo_alpha`, `draw_halo_billboard`).

## Helpers

`halo::edge_fade` (the margin fade of one screen axis), `halo::halo_colour` (the variant's colour), `fader::light_in_view` (private), `electric_sparks::random_point` and `place` (private). No test helpers outside `lights_tests.rs`.

## Deviations from the plan

- **Narrow service traits for the zap and arc** instead of `EffectsWorld` methods: they are free functions over `ElectricSparkBounds`, with `fade_light_out` as the one service that reaches the fader.
- **The halo has its own narrow sprite and asset services** (`LightHaloServices`) instead of `SpriteWorld` and `ModelWorld`: the original calls four sprite setters and one billboard draw with the marker's model as asset, and the specification stubs exactly these.
- **`LightServices` is a new shared trait** in `lights.rs` (the light calls of three of the four files), not a method on a widely implemented trait; no blanket impl.

## C lookups

- `func_800C954C` (random bit), `func_800DC178` (`random_float`) and `func_800DC298` (`random_chance`) are the draws; the arc draws x then y of the start, then x and y of the end, after the chance for the z side.
- The fade block's layout is read from `chlightfader_entrypoint_2`: light 0, duration 4, flags 8, light flags 0xC, cull radius 0x10, start sample 0x14, current sample 0x28 (each sample two radii and three colour words).
- The vector helpers of the arc (`rotate_y` = `func_800EF934`, `add_assign` = `func_800EF04C`, `subtract` = `func_800EFB24`, `set_length` = `func_800EF368` with `func_800EF334` and `func_800EEF94`, `distance` = `func_800EEAD4`) and the sine pair `func_800137AC` run for real in the specification (`allow`).

## Glitch candidates

- **G: the halo's edge fade tests `fade_y` twice and `fade_x` never.** A halo past the horizontal margin is drawn with a negative target alpha, which wraps in the byte. Reproduced (unit test and oracle); row in `deviations.md`.
- **G: a full actor array.** The deferred spawn writes into the NULL actor; the port panics "the light fader's helper actor could not be spawned"; row in `deviations.md`.
- The demon's and halo's lights are never freed (the original leaks them as well); noted in the module documentation, not a deviation.

## B-10 (subnormal results)

`fade_light` (a radius times (1 - fade) from a small start radius; 1 of 400 cases with the values on) and `electric_arc` (a subnormal component of the scaled direction; 10 of 400 cases): the console flushes the value to zero, the host keeps it. Both entries carry `b10` with the reason; rows in `deviations_sec5.md` (unreachable: the radii are 100 or more, the fence's box is large).

## Declarations added

`integration/types.toml`: `LightFade` (0x3C), `FadeSample` (0x14), `FadeFlags` (4), all with origin `[]` (the fader's block is no declared struct). `integration/mapping.toml`: the TUs `ch/light/{demon,fader,halo}.c` "ported"; `ch/electricfence.c` keeps its status (4 of 6 functions are the fence actor's) with `rust_notes` extended by one sentence. `integration/lib_rs.txt`: `pub mod subsystems_effects_lights;`. `integration/deviations.md`: two rows. `integration/deviations_sec5.md`: two B-10 rows.

## Deferred

Nothing.

## Not needed

No mutants for `lights_tests.rs`, the oracle test, or the adapter's plumbing (decoding, dispatch, reading inputs, write-back, the unreachable trait stubs); of the adapter only the stubs' argument routing, the symbols of the descriptors and the ROM tables.

## Tests and checks

- Oracle: 10 runs before the final mutation round: two build errors (hook comparisons, lifetimes), then red runs for the marker pointers the layouts leave unset, the sine table, the `allow` lists (`func_800F1574`, the vector helpers, `sqrtf`), a duration literal outside `i32` in the spec and the two B-10 cases; two more runs after the first mutation rounds (the fader's `fade_light` got two entries with one and two views, the halo's specials for the variants 59 and 60 were weighted, and the oracle test's case population sets the activation message, a variant of 48 to 69 and the scale 1 more often, which the random draws reached too rarely); the last is green (23 entries, 0 mismatches). A later run is part of every mutation baseline and the gate.
- Unit tests: 28 in `lights_tests.rs`: the hooks of every descriptor (`fn_addr_eq`), the demon's activation and interrupt bit, the fader's deferred call, spawn and panic, the fade's resize, dim, flicker, view search and end, the halo's colours, activation, probe, edge fade, the three draw cases and the alpha wrap, the zap's order and the arc's draws and direction.
- Mutation: 261 mutants in the job file (the generated 259 and two appended for a mutant that did not compile): the module's constants, thresholds, tests, orders of calls, stores and descriptor rows, and the adapter's argument routing and descriptor symbols. The first rounds caught all of them except the ones the spec and the case population let through (the view counts one and two of the fader, the halo's variants and the margin boundaries); those were closed by the spec and population changes above, and two mutants of the margin's inclusive ends are equivalent (at the edge the fade is 1 either way; `expect = "equivalent"` with the reason). The final round runs all 261 on the final tree.
