# Plan: bt_game_core::world::props::floater (from overlays/ch/floater.c, decomp dd255b2)

Group L8, unit U9. Progress note and group-wide questions: `spline_follower.md`.

## 1. Summary

One actor kind (stage F's `ActorInfo<W>`): at its first update the
floater takes over the nearest model prop of kind 2 within 500 units
(the prop is marked replaced and disabled; the actor takes its
position, yaw, pitch, scale and model) and then rocks and bobs it with
three waves (`bt_core::math::wave`), as a thing floating on water.

**The root.** `world::props` has no function in the mapping and no
owner in the 4a, 4b or 4d plans (grep of `world::props` over the plans:
only 4a's `props.md` names it once for a flag). The floater needs no
root state; L8 declares `world/props.rs` as a bare module holding
`pub mod floater;` (Q-4dL8-24, P1-18).

## 2. Contract (ids C)

| Id | Original (callers) | Reads / writes | Calls | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `_chfloater_entrypoint_0` (the registry) | – | – (descriptor: update C2, alternative update 4a's `do_nothing`, draw the standard draw `func_80101870`, first update C3, spawn `construct_actor`) | none | – | none | – | data words: ROM content by symbol (O14) | – |
| C2 | `func_8080000C_chfloater` (update) | r block 0 (the waves), inline block +0x28, +0x2C, +0x30; w rotation z, x, position y | bt_core `Wave` step ×3, sample ×3, `normalize_degrees` | **T-trap** (a zeroed wave, §7) | – | none | – | – | – |
| C3 | `func_808000C0_chfloater` (first update) | w the cube prop's flags (`replaced` on, `enabled` off); the actor's position, yaw, pitch, the inline block, block 0 | bt_core `float_to_int`, `short_to_float`, `normalize_degrees`, `Wave` made ×3 with random phases (`rng_mut`); 4b `SpatialWorld::nearest_prop(position, 2, 500)` (`_gccubesearch_entrypoint_16`; 4a interface §15, Q-g3-10) [D: declared `void`, its result used]; 4a g2 `CubeProp` views `model_yaw`, `model_pitch`, `model_scale_percent`, `CubePropFlags::set_replaced`, `set_enabled` (through `update_prop`); 4a `set_scale`, `gsproplookup` model (`prop_asset_id`), `set_model(model, 0)`, `set_target_class(TargetClass(2))`, `probe_floor` | none | yaw and pitch: the prop's half-degree bytes times 2; scale: the percent byte times 0.01; the model: the lookup's low halfword | none | – | the prop as `(CubeRef, CubePropRef)` | the cube of the search's result (unused) |

**Exceptions.** O6, O8: none. O7: C3's order (flags, position, yaw,
pitch, bases, scale, model, waves, target class, floor) is the original's.

**G rows:** none. **T-trap** (a stop point the original shares, R-4.5b):
C2 on a floater whose first update found no prop: its block 0 holds
three zeroed waves (period 0); the original's step divides by the
period and the console traps; `Wave`'s step panics the same. Reachable
when a map places a floater with no model prop of kind 2 within 500
(ROM data, §12); a DEVIATIONS row is not needed (the stop is the
original's), the trap is named in the doc of `FloaterWaves::ZEROED`.

## 3. State (ids T)

| Original | Class | Becomes |
|---|---|---|
| the actor's extra block 0 (three waves of 0x1C bytes) | the actor's (R-local) | `FloaterWaves` (T1) in stage F's block 0 (K0 `kind.rs` `block_mut`, `set_block`; Q-F7's `[Option<Vec<u8>>; 3]`), `ZEROED` until F3 finds a prop |
| inline block +0x28, +0x2C, +0x30 | the actor's | the base roll, base pitch, base height (stage F's inline block) |
| `D_808002A0_chfloater` | descriptor | C1 |

## 4. Types (ids T)

- **T1 `FloaterWaves { pitch: Wave, roll: Wave, height: Wave }`**
  [preferred]: `bt_core::math::wave::Wave` (the crate's type; no
  `Default`), with `ZEROED` (the framework's zeroed block, R-zero).
- Reused, not declared: 4a g2's `CubeProp`, `CubePropFlags` (the
  catalogue's `FloaterNodeFlags` are its bits 5 `replaced` and 4
  `enabled`: Q-4dL8-26 (e)), `CubePropRef`, `CubeRef`; 4a g3's
  `TargetClass`; bt_core's `Rng`.

## 5. Functions (ids F)

| Id | Original | Rust item | Kind | Contract | fixed/preferred |
|---|---|---|---|---|---|
| F1 | `_chfloater_entrypoint_0` | `floater_kind` | ported | C1 | fixed |
| F2 | `func_8080000C_chfloater` | `floater_update` | ported | C2 | fixed |
| F3 | `func_808000C0_chfloater` | `floater_first_update` | ported | C3 | fixed |

Counts: 3 originals; planned 3, merged 0, split 0, deferred 0, dropped 0.

## 6. The cut

File `world/props/floater.rs` (and the bare `world/props.rs`, Q-4dL8-24).

## 7. Idioms

- **F3.** The integer position; the search (kind 2, within 500). Found:
  the prop's flags; the position from the prop's; the yaw and the pitch
  from its bytes (normalised); the base pitch the pitch, the base roll 0,
  the base height the position's y; the scale; the model; the three
  waves made (100 with 30, 20, 20) with phases in 0..5, 5..10, 3..7; the
  target class 2; the floor probe. Not found: nothing (block 0 stays
  `ZEROED`; F2's first step then stops, the T-trap).
- **The flags and the model (F3).** `replaced` set, then `enabled`
  cleared (`update_prop`); the scale is set before the model (O7).
- **F2.** Each wave steps; roll = base roll + roll wave in ±7.5, pitch =
  base pitch + pitch wave in ±3 (both normalised), height = base height +
  height wave in ±20.

## 8. Names (ids N)

| Id | Original | Name |
|---|---|---|
| N1 | the kind | `floater` |
| N2 | block 0's three waves | `FloaterWaves::{pitch, roll, height}` |

## 9. For the specification and the adapter

- **Cases:** a prop at 499, 500, 501 units (the search's bound is 4b's
  `nearest_prop`); none; props of yaw and pitch bytes 0 and 255, scale
  percent 0 and 255; F2 over many frames (the waves' state as an
  I-input, built by hand: `Wave` is bt_core's type, not a `[[layout]]`);
  F2 on `ZEROED` waves as an `undefined` case (the T-trap, VERIFICATION §4).
- **Stubs and allowed callees:** the search, the model lookup, the
  framework's setters are stubs; bt_core's waves and angles run.

## 10. Considered and rejected

- **Making the waves valid when no prop is found** (so F2 runs): the
  original traps at its first step (R-4.5b); the port keeps the stop.
- **Sharing a spawn-from-prop helper with 4a group 2's prop lighter**
  (C83/F111, the mapping's `rust_notes` "placement from a node prop
  becomes a helper"): the two take over a prop almost alike, but the
  lighter sets the model before the scale and the floater the scale
  before the model (O7: observable order of calls); a shared helper
  would change one. Each keeps its own steps.

## 11. Open questions (ids Q)

- **Q-4dL8-24 (the props root).** `world::props` has no functions and
  no owner. Proposed: L8 declares `world/props.rs` with `pub mod
  floater;` only.
  **Answered (2026-11-18, P1-18):** L8 declares `world/props.rs` with `pub mod floater;` only; an empty root needs no further plan.
- **Q-4dL8-25 withdrawn.** `_gccubesearch_entrypoint_16` is already 4b's
  `SpatialWorld::nearest_prop(position: &IntVec3, kind: i32, radius: u32)
  -> Option<(CubeRef, CubePropRef)>` (4a interface §15, Q-g3-10, settled
  in part C); F3 uses it.
  **Settled (2026-11-18, P3-01):** withdrawn by L8, because 4b's `SpatialWorld::nearest_prop` already exists.
- **The mapping entry (`ch/floater.c`), answered here:** the waves are
  bt_core's `Wave`; the open question (which maps place it) is ROM data
  (§12); the "spawn-from-prop helper" is rejected (§10).

## 12. Checks

- [x] The C of all 3 functions read in full; each appears once in §5.
- [x] Contract complete; no G row.
- [x] Thresholds: the search's distance (L7's), the waves' ranges in §9.
- [x] Pointers into tables: the prop as a reference.
- [x] No `&mut` output.
- [x] No duplicate type (`FloaterWaves` grepped in `types.toml` and the
      crates; the prop types, `TargetClass`, `Wave` reused); no function
      over 80 lines; no placeholder name.
- [x] Initialised data: the descriptor, ROM content, no values.
- [x] No body, formula or quoted C.
- [x] Declarations compile (`src/floater.rs`, `FloaterCalls` in `src/iface4d.rs`).
- [x] R-zero: stage F's blocks are made zeroed (K0's block, Q-F7).
- [ ] Not checked: which maps place a floater, and whether one lacks a
      prop (the T-trap's reachability; ROM data).
