# Findings report: `bt_game_core::world::mesh_fx::flash` (wave 4d, unit `l6/flash`)

Port of the lightning (`overlays/id/flash.c`, `flasha.c`, `flashbaddie.c`; overlays `idflash`, `idflasha`, `idflashbaddie`): 14 originals (1304 bytes), 11 Rust items, none deferred. The three release hooks (`idflash_entrypoint_1`, `idflasha_entrypoint_2`, `idflashbaddie_entrypoint_1`) are empty functions that the plan merges into `light::release_nothing` (G7, unit `l6/light`, not on main yet): each is listed in the module doc's table as "(release hook, an empty function)" and carries no alias here, as in the L6 leaves on main (water, twinkle, flame, wave, wibble; coordinator, 2026-12-14); the aliases go onto `release_nothing` when `l6/light` is ported, and the three TUs keep their status ("planned", as the water and twinkle entries on main).
Plan: `plans/4d/l6/flash.md` (F1 to F8; group decisions G1 to G8, `registry.md` §0 and §11). Files: `crates/bt-game-core/src/world/mesh_fx/flash.rs` (the stub 4d-0 declared) and `flash/tests.rs` (29 unit tests). Specifications (hand-written, three overlays): `verification/specs/bt_game_core/world/mesh_fx_flasha.toml`, `mesh_fx_flash.toml`, `mesh_fx_flashbaddie.toml` (10 entries).
Adapter and test (`mips-runner/port_tests`): `src/world_mesh_fx_flash.rs`, `tests/world_mesh_fx_flash.rs` (three oracle tests, one per specification; the generic loop with `OracleStore`).

**Root edits: three** (each tells the coordinator in the final message):
1. `crates/bt-game-core/src/world/mesh_fx.rs`: the provisional `pub struct FlashAlphaEffect {}` is replaced by `pub use flash::FlashAlphaEffect;`. This file needs no mutants (coordinator, 2026-12-14).
2. `crates/bt-game-core/src/world/mesh_fx/registry.rs`: the provisional `pub struct FlashEffect {}` is replaced by `pub use super::flash::FlashEffect;`, and `LeafKernel` gets two variants, `FlashBrighten(&FlashEffect, FlashSource)` and `FlashAlpha(&FlashAlphaEffect)` (the registry's seam for a kernel over a mesh group, like the twinkle's). No logic, so no mutants.
3. `crates/bt-game-core/src/world/mesh_fx/water.rs`, in `#[cfg(test)] mod test_support` only: the exhaustive `match` over `LeafKernel` of the water tests' world gets an arm for the two new variants.

## Functions (14 originals, 11 items)

Every entry: 1500 cases, 0 mismatches (oracle runs w2-o0001 and w2-o0002, the second after the specials added for two mutants).

| Original | Rust item | Entries |
|---|---|---|
| `idflash_entrypoint_0`, `idflashbaddie_entrypoint_0` (kernel, duplicates) | `brighten_colors` | 2 |
| `idflash_entrypoint_2`, `idflashbaddie_entrypoint_2` (init, duplicates) | `init_flash` | 2 |
| `idflash_entrypoint_3`, `idflashbaddie_entrypoint_3` (update, differ in the lookup) | `update_flash` with a `FlashSource` | 2 |
| `idflasha_entrypoint_0` (kernel) | `set_alpha` | 1 |
| `idflasha_entrypoint_1` | `FlashAlphaEffect::level` | 1 |
| `idflasha_entrypoint_3` (init) | `init_flash_alpha` | 1 |
| `func_80800038_idflasha` (K&R) | `enter_phase` (private) | via `idflasha_entrypoint_3` and `_4` (runs for real) |
| `idflasha_entrypoint_4` (update) | `update_flash_alpha` | 1 |
| the three release hooks | `light::release_nothing` (unit `l6/light`, G7) | not here |

Traps: the console's float-to-integer stops are compared: the brighten kernel's boost (a level of 1.0e9 or -1.0e9 before any store), the flash alpha's fades (a timer of -1.0e10 with a peak of 255). The adapter never needs `undefined` except for a phase word other than 0 or 1, which the layout keeps out.
The port has no descriptor and no hook table in this unit: the root's dispatch builds the hooks from `init_flash`, `update_flash`, `init_flash_alpha` and `update_flash_alpha`, and the registry is not edited (beyond the root edits above).

## Helpers

None: the adapter has `SPEC` and `candidate`. It uses `world_mesh_fx_vp_bytes` (`read_vertices`, `write_vertices`), an existing module.

## Deviations from the plan

- **`FlashWorld: LeafEffectsWorld`** instead of the plan's `FlashWorld: RootMeshFxWorld` with `ModelRenderWorld` for the kernel: the narrow trait of the water leaves (the frame time, the secondary stream's floats and `run_leaf_kernel`) is the seam, and `FlashWorld` adds only the four services the flash needs (`secondary_int_in`, `find_map_flash_alpha`, `running_flash_alpha`, `flash_alpha_level`). The root's `running_flash_effect` (`func_80106520`) is reached as `running_flash_alpha`, a method of its own, so that a world that also implements the root's trait has no two methods of one name.
- **Two new `LeafKernel` variants** (the root edit above) for the two kernels: the world logs the symbol of the callback, and `FlashBrighten` carries the `FlashSource` because the two TUs have two kernels (`idflash_entrypoint_0`, `idflashbaddie_entrypoint_0`) that this port merges into one.
- **`set_alpha(level, dst)`** as planned (the source run is not an argument: the original never reads it).
- **Dead stores of `idflasha_entrypoint_3` not ported**: the original stores the level 0, a burst size of 2 and the phase waiting, and then calls the phase change, which stores the level and the phase again and (the counter being 0) the burst size; nothing reads them in between. `init_flash_alpha` stores the counter 0 only (it sends the phase change to the new-burst branch). Observable behaviour is the same (oracle: 1500 cases).
- **`FlashEffect` and `FlashAlphaEffect`** moved from the provisional declarations of the root and the registry to the leaf module (types.toml replaces the provisional entries).

## C lookups

- `flash.c`, `flasha.c` and `flashbaddie.c` were read once (the plan names the behaviour in prose but gives no formulas: "plan unclear"): the boost is the level times 50 truncated once, a channel's sum of 256 or more is 255 and the byte is stored with `as u8`; the fades; the order of the draws in the phase change; the init's dead stores. The two literals of the scale (`0.003921569f` in `flash.c`, `0.003921568859f` in `flashbaddie.c`) are one `f32` (checked), so the port has one constant.
- No assembly was read.

## Glitch candidates and narrowed domains

None. The effects read no block beside their own; the only narrowing is the phase word (0 or 1), which the original writes only with those literals.

## Declarations added

`integration/types.toml`: `FlashEffect` (0x4, replaces the registry's provisional entry), `FlashAlphaEffect` (0x18, with its seven fields; replaces the root's provisional entry), `FlashPhase`, `FlashSource`, `FlashAlphaRef`. `integration/mapping.toml`: the `rust_notes` of the three TUs (status unchanged: the release hooks are the unit `l6/light`'s). `integration/lib_rs.txt`: `pub mod world_mesh_fx_flash;`.

## Deferred

Nothing (no entry added or removed).

## Not needed (decision 2026-12-12)

No mutants for `flash/tests.rs`, the oracle test's populate step or the adapter's plumbing (decoding, encoding, the dispatch, the write-back); of the adapter only the world stubs' argument routing and the kernels' symbols were mutated. The root edits carry no logic (re-exports, two enum variants, one match arm of a test world), so `mesh_fx.rs`, `registry.rs` and `water.rs` have no mutants.
No descriptor or hook table is declared by this unit (see above), so there are no pointer-swap mutants and no `fn_addr_eq` test.

## Tests and checks

- Oracle: 2 runs, both green (w2-o0001 first run; w2-o0002 after the mutation round added the specials of the next bullet). No mismatch was ever found: the port agreed with the original from the first run.
- Specials added after round one: a level of 42949672.0 for the kernel specs (the boost's product is exactly 2^31: the conversion stops) and the timer 0.14000001549720764 with the duration 0.18000000715255737 for the flash alpha (the timer exactly `duration - 0.04` in f32: the fade out's quotient is just below one, so a peak of 255 gives 254 where a hold would give 255).
- Unit tests: 29 (the two kernels, the boost's truncation, wrap and clamp, the stop before any store, the boost's largest convertible value; the init; both sources with exactly one lookup; the level's scale; the phase change's draws in order, both waits, the burst test; the fades, the hold and its boundary; the end of a flash; the wait that ends and fades in the same update; the two stops).
- Checks: `check_mapping.py tree` and `coverage`, `lint_port.py`, `spec_skeleton.py --check` (three specs), `fn_coverage.py` (`flash.rs`: no aliased item without mutants; `mesh_fx.rs`, `registry.rs`, `water.rs`: root edits, no logic), `cargo doc` with warnings as errors, clippy `-D warnings` on both repos (runner with `--release --all-targets`), `cargo fmt` on both.
- Gate: `gate_full.sh 2 --no-stamp`, see the final message (run after the last edit).
- Mutation: `scripts/mutants.toml`, 149 mutants generated once (125 of `flash.rs`, 24 of the adapter's stub routing and kernel symbols) and nothing appended. Round one (two chunks): 144 caught, 2 caught by unit tests (`f047`, `f048`: the level store of a flash's start, which the same update's fade overwrites before anything reads it), 3 survivors, all judged below.
- **Equivalents (2)**, flagged `expect = "equivalent"`: `f009` (the sum of a colour and the boost never overflows: the largest boost that converts is 2147483392, the f32 product just below 2^31, and a colour is at most 255, so wrapping and saturating addition agree), `f011` (a sum of exactly 255 is 255 on either branch of the clamp).
- The third survivor, `f107` (the hold's boundary), was a gap: closed by the special above and a unit test.
- The last tickets, all mutants on the final tree, are quoted in the final message.
