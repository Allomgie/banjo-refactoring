# Findings report: `bt_game_core::world::mesh_fx::{light, scroll, glow}` (wave 4d, unit `l6/light`)

Port of the four small mesh effects that change a mesh group's vertex colours or texture coordinates each frame (`overlays/id/light.c`, `scroll.c`, `glow.c`, `glowa.c`; overlays `idlight`, `idscroll`, `idglow`, `idglowa`): 18 originals (2456 bytes), 14 Rust items, none deferred. The unit also owns `light::release_nothing`, the one item of the twelve empty release hooks of the leaves (G7): it carries all twelve aliases.
Plan: `plans/4d/l6/light.md` (F1 to F13; group decisions G1 to G8, `registry.md` §0 and §11). Files: `crates/bt-game-core/src/world/mesh_fx/light.rs`, `scroll.rs` and `glow.rs` (the stubs 4d-0 declared) with `light/tests.rs`, `scroll/tests.rs` and `glow/tests.rs` (44 unit tests; the test world of `light/tests.rs` is shared by the other two). Specifications (hand-written, four overlays): `verification/specs/bt_game_core/world/mesh_fx_light.toml`, `mesh_fx_scroll.toml`, `mesh_fx_glow.toml`, `mesh_fx_glowa.toml` (17 entries).
Adapter and test (`mips-runner/port_tests`): `src/world_mesh_fx_light.rs`, `tests/world_mesh_fx_light.rs` (four oracle tests, one per specification; the generic loop with `OracleStore`).

**Root edits: three** (each told to the coordinator in the final message):
1. `crates/bt-game-core/src/world/mesh_fx.rs`: the four provisional declarations `LightEffect`, `ScrollEffect`, `GlowEffect` and `GlowAlphaEffect` (`pub struct X {}`) are replaced by `pub use light::LightEffect;`, `pub use scroll::ScrollEffect;` and `pub use glow::{GlowEffect, GlowAlphaEffect};` (one line each, as for bounce and flash). No logic, so no mutants.
2. `crates/bt-game-core/src/world/mesh_fx/registry.rs`: `LeafKernel` gets four variants, `LightScale(&LightEffect)`, `ScrollTexture(&ScrollEffect)`, `GlowScale(&GlowEffect)` and `GlowAlpha(&GlowAlphaEffect)` (the registry's seam for a kernel over a mesh group, as for the flash). The registry's `use super::{...}` already named the four types.
3. `crates/bt-game-core/src/world/mesh_fx/water.rs`, in `#[cfg(test)] mod test_support` only: the exhaustive `match` over `LeafKernel` of the water tests' world gets an arm for the four new variants.

## Functions (18 originals, 14 items)

Every entry: 1500 cases, 0 mismatches in the last oracle run (3 runs in all, see below).

| Original | Rust item | Entries |
|---|---|---|
| `idlight_entrypoint_0`, `idglow_entrypoint_0` (kernel, duplicates) | `light::scale_colors` | 2 |
| `idlight_entrypoint_1`, `idscroll_entrypoint_1`, `idglow_entrypoint_1`, `idglowa_entrypoint_2` and the eight release hooks of the units already on main (`idwater_entrypoint_2`, `idwave_entrypoint_1`, `idwibble_entrypoint_1`, `idflame_entrypoint_2`, `idtwinklea_entrypoint_1`, `idflash_entrypoint_1`, `idflasha_entrypoint_2`, `idflashbaddie_entrypoint_1`) | `light::release_nothing` (twelve aliases, G7) | 4 (the unit's own; the other eight are TUs of other specs) |
| `idlight_entrypoint_2` (init) | `light::init_light` | 1 |
| `idlight_entrypoint_3` (update) | `light::update_light` | 1 |
| `idscroll_entrypoint_0` (kernel) | `scroll::scroll_texture` | 1 |
| `idscroll_entrypoint_2` (init) | `scroll::init_scroll` | 1 |
| `idscroll_entrypoint_3` (update) | `scroll::update_scroll` | 1 |
| `idglow_entrypoint_2` (init) | `glow::init_glow` | 1 |
| `idglow_entrypoint_3` (update) | `glow::update_glow` | 1 |
| `idglowa_entrypoint_0` (kernel) | `glow::scale_alpha` | 1 |
| `idglowa_entrypoint_1` | `GlowAlphaEffect::level` | 1 |
| `func_808000E8_idglowa` (K&R) | `GlowAlphaEffect::enter` (private) | via `idglowa_entrypoint_3` and `_4` (runs for real) |
| `idglowa_entrypoint_3` (init) | `glow::init_glow_alpha` | 1 |
| `idglowa_entrypoint_4` (update) | `glow::update_glow_alpha` | 1 |

Traps: the console's float-to-integer stops are compared: the colour kernel's product (a level of 1.0e30 or -1.0e30 with a channel above zero: the earlier channels and vertices are stored first), the alpha kernel's product, the scroll's offset (3.0e9, -3.0e9, 2147483648.0, -2147483904.0; the offset is stored before the conversion stops, O7). The adapter needs `undefined` only for a phase word other than 0, 1 or 2, which the layout keeps out.
The port has no descriptor and no hook table in this unit: the root's dispatch builds the hooks from the init, update and release functions, and the registry is not edited beyond the root edits above.

## Helpers

None: the adapter has `SPEC` and `candidate`. It uses `world_mesh_fx_vp_bytes` (`read_vertices`, `write_vertices`), an existing module. The unit's own test world (`TestWorld` in `light/tests.rs`) is `cfg(test)` code inside the port, not a module of `port_tests`.

## Deviations from the plan

- **`light::scale_colors` converts to an unsigned integer** (the plan's C1 says "truncated"): the original casts the product to `u8`, which the compiler does through the unsigned conversion, so a negative product becomes all ones (low byte 255). The oracle's first run found it (the kernels of the light and the glow, a negative level); `truncate_to_u32` as in the alpha kernel.
- **The update hooks' world bound is `LeafEffectsWorld`** (the narrow trait of the water leaves: the frame time, the secondary stream's floats and `run_leaf_kernel`) instead of the plan's `EngineWorld + ModelRenderWorld`; no new trait is needed, since the four leaves read nothing else.
- **Four new `LeafKernel` variants** (the root edit above): the world logs the symbol of the callback, and the light's and the glow's kernels are one Rust function but two callbacks (`_idlight_entrypoint_0`, `_idglow_entrypoint_0`).
- **`init_scroll`, `init_glow` and `init_glow_alpha` take the local id as an `i32`** (the plan's `local_id`); the glow alpha's speed adds one in integers (the original's `(mesh_param + 1) * 0.01f`), the glow's in floats (`mesh_param + 1.0f`), each as the original does.
- **The init's dead store of `idglowa_entrypoint_3` is not ported** (the phase 0, which the phase change overwrites at once), as in the flash.
- **`LightEffect`, `ScrollEffect`, `GlowEffect` and `GlowAlphaEffect`** moved from the root's provisional declarations to the leaf modules (types.toml replaces the provisional entries); `GlowAlphaPhase` is the plan's T4 (O2).
- **The clamp of `update_light` is `f32::clamp`**: the original tests the upper limit and then the lower; for a level that is not NaN the two are the same, and a NaN level stays NaN in both.

## C lookups

- `light.c`, `scroll.c`, `glow.c` and `glowa.c` were read once each (the plan names the behaviour in prose but gives no formulas: "plan unclear"): the kernels' conversions and the channel order, the scroll's wrap and the order of its store and conversion, the glow's limits and the glow alpha's pulse and pause. No assembly was read.

## Glitch candidates and narrowed domains

None. The effects read no block beside their own; the only narrowing is the glow alpha's phase word (0, 1 or 2), which the original writes only with those literals.

## B-10 (subnormal results)

The oracle's first run found one case: `update_scroll` with a speed of about -1e-28 and a frame time of 5e-15 (the draws reach such values): the product is subnormal, the console flushes it to zero and returns, the port keeps it, adds it to the offset and stops at the conversion. Judged unreachable (speeds 1 to 99 and 0.01 or more, frame time at least a sixtieth, levels 0.3 to 1), accepted as the rows of DEVIATIONS §5: the `b10` switch is set (with the reason) on the six entries whose arithmetic can meet a subnormal product (both colour kernels, the alpha kernel, the three updates with a frame time), and `integration/deviations_sec5.md` has the row.

## Declarations added

`integration/types.toml`: `LightEffect` (0x4), `ScrollEffect` (0xC, origin `src/overlays/id/scroll.c:ScrollState`, three fields), `GlowEffect` (0x8), `GlowAlphaPhase`, `GlowAlphaEffect` (0x10, four fields): each replaces the provisional entry (module `bt_game::world::mesh_fx` -> the leaf). `integration/mapping.toml`: twelve TUs set to "ported" (see below). `integration/lib_rs.txt`: `pub mod world_mesh_fx_light;`. `integration/deviations_sec5.md`: the B-10 row.

**TUs set to "ported"** (every function of each has an alias on main after this unit, checked by `objdump` of the decomp's object files against the aliases of `crates/`): `overlays/id/light.c`, `scroll.c`, `glow.c`, `glowa.c` (this unit's) and the eight whose status waited for the release hook: `water.c`, `wave.c`, `wibble.c`, `flame.c`, `flash.c`, `flasha.c`, `flashbaddie.c`, `twinklea.c` (their `rust_notes` get one sentence). `twinkle.c` and `twinklecolour.c` are "ported" already.

## Deferred

Nothing (no entry added or removed).

## Not needed (decision 2026-12-12)

No mutants for the three `tests.rs`, the oracle test's populate step or the adapter's plumbing (decoding, encoding, the dispatch, the write-back); of the adapter only the world stubs' argument routing and the kernels' symbols were mutated. The root edits carry no logic (re-exports, four enum variants, one match arm of a test world), so `mesh_fx.rs`, `registry.rs` and `water.rs` have no mutants.
No descriptor or hook table is declared by this unit, so there are no pointer-swap mutants and no `fn_addr_eq` test.

## Tests and checks

- Oracle: 3 runs. The first (w2-o0001) was red: the colour kernels (a negative product, see Deviations) and one `update_scroll` case (B-10). The second (w2-o0002) was the scroll entry alone, verbose, to read the case. The third (w2-o0003), after the fixes (`truncate_to_u32`, the `b10` switch), was green: 17 entries, 1500 cases each, 0 mismatches.
- Unit tests: 44 (light 14, scroll 11, glow 19): the kernels' arithmetic, the unsigned conversion, the byte kept, the stop with the earlier channels stored, two lengths refused; the inits; the updates' draws and limits (inclusive and exclusive edges), the scroll's wrap by truncation and one subtraction and its store before the stop, the glow alpha's pulse, the end of a pulse that skips the kernel, the pause and its end, an unset phase.
- Checks: `check_mapping.py tree` and `coverage`, `lint_port.py`, `spec_skeleton.py --check` (four specs), `fn_coverage.py` (`light.rs`, `scroll.rs`, `glow.rs`: no aliased item without mutants; `mesh_fx.rs`, `registry.rs`, `water.rs`: root edits, no logic), `cargo doc` with warnings as errors, clippy `-D warnings` on both repos (runner with `--release --all-targets`), `cargo fmt` on both.
- Gate: `gate_full.sh 2 --no-stamp`, see the final message (run after the last edit).
- Mutation: `scripts/mutants.toml`, 139 mutants (137 generated, 27 of `light.rs`, 25 of `scroll.rs`, 64 of `glow.rs` and 21 of the adapter's stub routing and kernel symbols, plus 2 appended). The file was generated once more than the rule allows: the oracle's first run changed the kernel's conversion and the update's clamp before any ticket had used the file, so the first generation was replaced (it had no ticket); since the first submit the first 137 mutants are unchanged and only `l137` and `l138` were appended.
- Round one (two chunks, all 139): 134 caught, 3 caught by unit tests only (`l003`, `l029`, `l060`: the length check of the kernels, `assert_eq!(src.len(), dst.len())`; the oracle's adapter always cuts both slices to the case's count, so only a unit test with two lengths can see it) and 2 `build-error` (`l011`, `l064`: the signed-conversion mutants named `truncate_to_i32`, which the files do not import). The two originals stay in the file (never removed); their fixed copies `l137` and `l138` (full path) were appended and caught. No survivor, no equivalent.
- **The final tickets will show those two `build-error` lines** (the originals `l011` and `l064` stay in the job file by the rule that no mutant is ever removed); everything else must be caught.
- The tickets and their results (all mutants on the final tree) are quoted in the final message.
