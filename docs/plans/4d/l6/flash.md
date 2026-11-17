# Plan: bt_game::world::mesh_fx::flash (from overlays/id/flash.c, flasha.c, flashbaddie.c, decomp dd255b2)

Group decisions G1 to G8 and the group's questions: `registry.md` §0, §11.

## 1. Summary

The flash alpha is a lightning timer: it idles, then fires a burst of one
to four short flashes whose alpha fades in, holds and fades out, and
writes that alpha into its mesh's vertices. The flash brightens another
mesh's colours by the level of the flash alpha whose mesh id is 100
lower. `id/flashbaddie.c` is the flash with the lookup in the running
actor's mesh effects instead of the map's; nothing in the game makes one.

Shape: `FlashAlphaEffect` with a two-valued `FlashPhase` and the phase
change in one private function (F7); `FlashEffect` shared by both flash
TUs, whose update takes `FlashSource` (G6); the flash alpha is reached in
either holder through `FlashAlphaRef` (O14).

## 2. Contract

| C | Original | Reads / writes | Calls | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `idflash_entrypoint_0`, `idflashbaddie_entrypoint_0` (kernels) | src/dst RGB | none | the conversion of the boost (before any store of the run) | – | each channel's sum stored as a byte (`as u8`: a negative boost wraps) | level 0 to 1 in the game; spec any float, negative included | vertex slices | – |
| C2 | `idflash_entrypoint_3` (registry H4) | writes `level` | `idworld_entrypoint_1` (mesh − 100), `idflasha_entrypoint_1` when found, then the kernel run | none | the level as `int` → float | the mesh id minus 100 (`int`, no wrap for s16 ids) | mesh 1000 to 1099 (flash range) | entry pointer ↔ `MapEffectIndex` | – |
| C2b | `idflashbaddie_entrypoint_3` | as C2 | the root's `func_80106520` (mesh − 100), `idflasha_entrypoint_1`, kernel | none | as C2 | as C2 | **no caller in the game** (the TU's hooks are referenced by no table, decomp dd255b2) | slot ↔ pointer | the whole TU is reachable only by the oracle |
| C3 | `idflash_entrypoint_2`, `idflashbaddie_entrypoint_2` | writes `level` 0 | none | none | – | none | – | – | [D] no result read |
| C4 | `idflasha_entrypoint_0` (kernel) | dst alpha only | none | none | the level's low byte | `as u8` | any s16 | – | src not read |
| C5 | `idflasha_entrypoint_1` (C2, C2b; wave 5 none) | reads `level` | none | none | sign-extended s16 → `int` | none | – | – | – |
| C6 | `func_80800038_idflasha` (K&R; 3 callers in the TU) | phase 1: level, peak, count (++), timer, duration; phase 0: level, timer, count/burst on a new burst; then `phase` | the secondary rng's draws in the C's order (`next_secondary_int_in` for the peak and the burst size, `next_secondary_float_in` for the length and the waits) | none | – | `flash_count` +1 (`wrapping_add`; never near the limit) | phase 0 or 1 (literals) | – | – |
| C6b | `idflasha_entrypoint_3` | writes level, count, burst, phase 0, then C6(0) | C6 | none | – | none | – | – | [D] |
| C7 | `idflasha_entrypoint_4` (registry H4; root T61) | all fields | frame time; `func_800F1574` countdown (phase 0); C6(1); the fade conversions; countdown (phase 1); C6(0); kernel | the fade's float→s32 conversion; before it: C6(1)'s stores (on the frame a flash starts) | – | the s32 stored as s16 (`as i16`) | timer, duration from C6 (0.08 to 0.12 s); spec any float | – | – |
| C8 | `idflash_entrypoint_1`, `idflasha_entrypoint_2`, `idflashbaddie_entrypoint_1` | – | – | – | – | – | – | – | release hooks, merged into `light::release_nothing` (G7) |

Exceptions (O7 by stop point): C7 converts the fade before the phase-1
countdown stores the timer, and after C6(1) stored the new flash; the
port keeps that order. Stopping input: phase 1, timer −1.0e10, peak 255
(the fraction's product leaves the s32 range). C1's conversion lies
before any store: no exception, stopping input a level of 1.0e9 for the
specification's trap entry.

## 3. State

| Original | Class | Becomes |
|---|---|---|
| the effects' data | game state | T1, T4 |
| none global | – | – |

## 4. Types

Declared in `workers/p4d/l6/src/flash.rs`:

- **T1** `FlashEffect { level: f32 }` [fixed; both flash TUs].
- **T2** `FlashSource { Map, RunningActor }` [fixed G6, interface §6.1].
- **T3** `FlashPhase { Waiting = 0, Flashing = 1 }` [fixed O2: the word is
  written only by C6 with the literals 0 and 1; the update tests both].
- **T4** `FlashAlphaEffect { level: i16, peak: i16, flash_count: i32,
  burst_size: i32, phase: FlashPhase, timer: f32, duration: f32 }`
  [fixed; offsets +0, +2, +4, +8, +0xC, +0x10, +0x14].
- **T5** `FlashAlphaRef { Map(MapEffectIndex), Actor(MeshEffectSlot) }`
  [fixed O14: the pointer the lookups return, in either holder].

## 5. Functions

| Id | Original(s) | Rust item | Kind | C | fixed/preferred |
|---|---|---|---|---|---|
| F1 | `idflash_entrypoint_0`, `idflashbaddie_entrypoint_0` (duplicates) | `brighten_colors(level, src, dst)` | fn | C1 | fixed |
| F2 | `idflash_entrypoint_2`, `idflashbaddie_entrypoint_2` (duplicates) | `init_flash(flash)` | fn | C3 | fixed |
| F3 | `idflash_entrypoint_3`, `idflashbaddie_entrypoint_3` (copies that differ: the lookup) | `update_flash(world, flash, source: FlashSource, groups, mesh)` | fn | C2, C2b | fixed G6 |
| F4 | `idflasha_entrypoint_0` | `set_alpha(level: i16, dst)` | fn | C4 | fixed |
| F5 | `idflasha_entrypoint_1` | `FlashAlphaEffect::level(&self) -> i32` | method | C5 | fixed |
| F6 | `idflasha_entrypoint_3` | `init_flash_alpha(world, flash)` | fn | C6b | fixed |
| F7 | `func_80800038_idflasha` | `enter_phase(world, flash, phase)` | private fn | C6 | fixed O7 |
| F8 | `idflasha_entrypoint_4` | `update_flash_alpha(world, flash, groups, mesh)` | fn | C7 | fixed |
| – | `idflash_entrypoint_1`, `idflasha_entrypoint_2`, `idflashbaddie_entrypoint_1` | `light::release_nothing` | – | C8 | fixed G7 |

14 originals: 14 planned; merged: F1 (2), F2 (2), F3 (2: copies that
differ, one item with the parameter, as §6.1 fixes), three releases into
G7; split 0; deferred 0; dropped 0. F3 with `RunningActor` and the
flashbaddie aliases end their doc with "No caller in the game (decomp
dd255b2)".

Environment: `FlashWorld: RootMeshFxWorld` with
`find_map_flash_alpha(mesh: i32) -> Option<MapEffectIndex>`
(`idworld_entrypoint_1`) and `flash_alpha_level(FlashAlphaRef) -> i32`
(`idflasha_entrypoint_1` on either holder); `running_flash_effect` is the
root's (`func_80106520`, 4b-4). Each original call is its own method, so
the stub log keeps lookup and read apart.

## 6. The cut

One file `flash.rs` (the mapping puts all three TUs into
`world::mesh_fx::flash`). No long function.

## 7. Idioms

- F8: the phase-0 countdown and the phase-1 block are two `if`s in
  sequence, not an `else`: on the frame the wait ends, the flash's first
  fade step runs in the same update.
- F7: the burst test reads `flash_count` and `burst_size` as the C does
  (above zero and below the size); the new burst's size is drawn before
  the wait.

## 8. Names

| N | Original | Name |
|---|---|---|
| N1 | flasha +0, +2, +4, +8, +0xC, +0x10, +0x14 | `level`, `peak`, `flash_count`, `burst_size`, `phase`, `timer`, `duration` |
| N2 | `func_80800038_idflasha` | `enter_phase` |
| N3 | flash +0 | `level` |
| N4 | kernels | `brighten_colors`, `set_alpha` |
| N5 | the source of a flash | `FlashSource::{Map, RunningActor}` |

## 9. For the specification and the adapter

- Layouts: flash 4 bytes; flasha 0x18.
- Stubs: `_idworld_entrypoint_1` (returns an object `FlashA*`, nullable),
  `_idflasha_entrypoint_1` (`value = "random"` within s16) for F3;
  `func_80106520` for the flashbaddie case; frame time; `func_800F1574`
  runs for real; `_glid_entrypoint_0` logs the kernel (I19).
- Specials: timer around 0.04 and around `duration − 0.04`; phase 0 and
  1; `flash_count` 0, 1, `burst_size − 1`, `burst_size`; the stop input
  (§2). Flash kernel: level 0, 1, 5.1 (boost above 255), −1.
- Unit test: F3 with both sources calls exactly one lookup.

## 10. Considered and rejected

- Two `update_flash` functions: §6.1 fixes one with the difference as a
  parameter.
- A generic over the holder (`T: FlashAlphaHolder`): one enum parameter
  suffices and keeps the stub order visible.
- `FlashPhase` as `bool`: the word is an `int` read as a number by the
  adapter; an enum keeps the raw values (O2).

## 11. Open questions

None of its own.

## 12. Checks

- [x] C read in full; all 14 once in §5.
- [x] Contract complete; stop points and wraps filled.
- [x] Thresholds with bands (§9).
- [x] T5 for the lookups' pointers (O14).
- [x] T3 O2.
- [x] O7/O9 for C7 with its stopping input.
- [x] Types grepped (no flash or lightning type in the crates or scratch
  crates).
- [x] One representation.
- [x] No long functions; ≤ 7 parameters.
- [x] Repeated blocks: none beyond the merges.
- [x] Names §8.
- [x] No initialised data.
- [x] No bodies, formulas or quoted C.
- [x] Ids everywhere; rejected forms §10.
- [x] No open question.
- [x] Declarations compile.
