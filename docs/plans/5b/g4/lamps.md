# Plan: `actors::bosses::hag1` — the lamps (from `ch/digger/boss.c`, decomp `dd255b2`; `hag1/lamps.rs`)

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

> **Plan check 5b-4 (2026-12-22):** the callees, messages, flag accessors, module paths and the group's services bounds are aligned with main (`main` at `3c78a01`) and with the checked 5b-1 plans; `hag1.md` §0.6 maps every callee of the six TUs to main's item. The record of every change, the items main lacks and the open questions is `claude-workspace/wave5/coord/plancheck/PC_5b-4.md`.

Read `hag1.md` §0 first.

## 1. Summary

The machine's four lamps, part of its block. Each lamp is off, lit or
flickering, with a point light (4a's light list), an occlusion probe on
its bone (4b's `bt_render::occlusion`, ARCHITECTURE §4.8) and a halo
drawn in the third scene pass with an alpha that follows the probe. The
dark lamps are marked in the machine's marker (a part mask, Q-5b4-5),
so the eggs that hit a dark lamp count; while a lamp is lit the hull is
electrified: it becomes collidable after a delay, and a strike
(`STRUCK`) zaps the striker.

## 2. Contract (ids C…)

No stop, no wrap, no draw unless said.

| Id | Original; callers | Reads / writes | Calls, in order | Stops, draws | Domain; adapter |
|---|---|---|---|---|---|
| C1 | `func_80804C28`; `machine` C8 | `Lamps` | `hum` 0; each lamp: C6(OFF), a light (allocate, kind 9, range `light_range`), position := the machine's, a probe (new, placed at the machine's position, size 20); then C10, C7 | – | – |
| C2 | `func_80804D44`; `machine` C9 | `Lamps`; the probes | `spark_cooldown` stepped (`step_timer`, result unread); each lamp: LIT → `active`, C12(`next_int_in(1, 5)`); FLICKERING → `chance(0.5)` ? 0 : `next_int_in(1, 5)`, `active`, C12, its `timer` out → C6(OFF); a probe → `position` := its bone's (`kit::skeleton`, `LampsData::bones`), the probe moved there; then C8, C10, the hum loop with `active` | **Draws:** one per lit lamp, one or two per flickering lamp | each state; the probe 0 |
| C3 | `func_80804EFC`; `machine` C4 (pass 2) | – | each lamp's mesh group by its `flicker` (`LampsData::meshes`); the draw mode 1; the lamps' model (0x955) at the machine's position, rotation and scale; each lamp not OFF → C4 | – | – |
| C4 | `func_80804FE4`; C3 | `halo_alpha`, `halo_drawn` | §6.1 | **Wrap:** the alpha's new value narrowed to `u8` (`as u8` of the `i32`; negative sums take the low byte, Q-5b4-12) | the probe's results −1, 0, 1 and one other; the screen bands |
| C5 | `func_808053BC`; `machine` C10 | the lights, probes, hum | `hum` released; each light set → freed, none; each probe set → freed, 0 | – | – |
| C6 | `func_80805448`; C1, C2, `moves`, Grunty | the lamp; the machine's marker | `state`; OFF → C12(0), the marker's part mask (`Marker::hit_test_parts` / `set_hit_test_parts`, bits 4..1 of `Marker::actor_slot`, the C's +0x18 bitfield; this unit adds them, D-W5-72; `hag1.md` §0.3 G4): the lamp's bit set (Q-5b4-5), `halo_drawn` and `halo_alpha` 0; LIT → C12(`next_int_in(1, 5)`), the bit cleared; FLICKERING → C12(random), the bit set, `timer` := `next_float_in(0.8, 1.2)`; then `any_lit` := some lamp LIT; C8; the marker's draw layers (`MarkerPacked::set_target_classes`, +0x28 bits 8..1; §0.2, Q-5b4-5): the second pass's layer while `any_lit` | **Draws:** LIT one, FLICKERING two | each state and one other (no change but the counts) |
| C7 | `func_808056B8`; C1, Grunty's round | `collidable_delay` | `set_collidable(false)` (`func_8010A570`); delay 1.0 | – | – |
| C8 | `func_808056F8`; C2, C6 | `collidable_delay` | `active` false; `any_lit` → the target player of Grunty (`machine::grunty_of`) noticeable (`is_noticeable`, `func_800F6478`) and not `input_frozen` (`func_800F8004`) → the delay counted down (`FrameTime::step_timer_or_expire`, `func_800D90A4`) and out → `active`; otherwise delay 1.0; `set_collidable(active)` (`func_8010A5B0`) | – | each condition |
| C9 | `func_80805798`; `moves`, Grunty | – | the lamp's `state` | – | – |
| C10 | `func_808057D0`; C1, C2 | the lights | each lamp with a light: on := LIT; the light on or off; on → its position := the lamp's, its colour := `colours[frame parity]` (`FrameCounter::masked(1)`, `func_8001210C`) | – | – |
| C11 | `func_808058B0`; `machine` C11 (`STRUCK`) | `spark_cooldown` | the striker's slot (`Marker::player()`, +0x1A bits 15..5; Q-5b4-5); `hit_from_marker(slot, 6, the machine's marker)` (`func_800F79DC`, the hurt with a source); `spark_cooldown` exactly 0 → the custom hit point (`CustomHitsWorld::custom_hit_point`, `_subaddiecustomhits_entrypoint_4`) or else the striker's position (`add_aim_offset`, `func_800F5BF0`); `electric_zap(machine, &point)` (the fence's free function, services method as 5a's fence); cooldown 0.6 | – | the cooldown 0 and not; a custom hit point and not |
| C12 | `func_80805960`; C2, C6 | `flicker` | – | – | – |

Exceptions: none of O6, O7, O9.

## 3. State

| Original | Class | Becomes |
|---|---|---|
| machine +0x24 .. +0x9F | game state | `Lamps` (T1) with four `Lamp` (T2, 0x1C bytes) |
| the machine's marker +0x18 bits 4..1, +0x28 flag | game state | stage F's marker: `Marker::hit_test_parts` (bits 4..1 of `actor_slot`; added by this unit, cube_props switches to it; D-W5-72) and `MarkerPacked::draw_layers`, wrapped by the lamps' private views |
| `D_8080A038`, `D_8080A040`, `D_8080A058`, `D_8080A060`, `D_8080A068`, `D_8080A06C` | initialised data | `LampsData` (T4) |

## 4. Types

Declarations: `workers/p5/g5b4/src/hag1/lamps.rs` (compiled).

- **T1 `Lamps`**: `hum` +0x24, `any_lit` +0x25, `spark_cooldown` +0x28,
  `collidable_delay` +0x2C, `lamps: [Lamp; 4]` +0x30.
- **T2 `Lamp`**: `light: Option<LightId>` +0, `state` +4, `flicker: i16`
  +6 (0 dark, 1 to 4), `timer` +8, `position` +0xC, `probe: ProbeId`
  +0x18, `halo_alpha: u8` +0x19, `halo_drawn` +0x1A.
- **T3 `LampState(i16)`**: `OFF` 0, `LIT` 1, `FLICKERING` 2 (O2).
- **T4 `LampsData`**. Constants (p): the models 0x955 and 0x954, the
  light's kind 9, the probe's size 20, the screen bands (§6.1), the
  spark cooldown 0.6.

## 5. Functions (ids F…)

| Id | Original | Rust item | Kind | Row |
|---|---|---|---|---|
| F1 | `func_80804C28` | `lamps::init` | ported | C1 |
| F2 | `func_80804D44` | `lamps::update` | ported | C2 |
| F3 | `func_80804EFC` | `lamps::draw_halos(world, machine, &mut DisplayList)` | ported | C3 |
| F4 | `func_80804FE4` | `lamps::draw_halo(world, machine, lamp, &mut DisplayList)` | ported | C4 |
| F5 | `func_808053BC` | `lamps::release` | ported | C5 |
| F6 | `func_80805448` | `lamps::set_state(world, machine, lamp, LampState)` | ported | C6 |
| F7 | `func_808056B8` | `lamps::hold_uncollidable` | ported | C7 |
| F8 | `func_808056F8` | `lamps::update_collidable` | ported | C8 |
| F9 | `func_80805798` | `lamps::state(world, machine, lamp) -> LampState` | ported | C9 |
| F10 | `func_808057D0` | `lamps::update_lights` | ported | C10 |
| F11 | `func_808058B0` | `lamps::struck(world, machine, by: MarkerId)` | ported | C11 |
| F12 | `func_80805960` | `lamps::set_flicker(world, machine, lamp, i16)` | ported | C12 |

12 originals, all ported.

## 6. The cut

### 6.1 The halo (C4)

`add` := 0; the probe's screen test (4b occlusion, with the current
viewport) gives a result and a screen point. Result −1 and `halo_drawn`:
`fade_x` := −1 outside −30..334, a remap from 1 to 0 over 0..−30 and
over 304..334, else 1; `fade_y` the same over −30..258 with 228..258;
`fade_y` ≠ −1 (the C tests it twice; Q-5b4-12) → `add` := (fade_x +
fade_y) × 0.5 × 255 as an integer, result 1, done. Otherwise (result −1
without the test passing, or result 0): `add` := `halo_alpha` × 0.25 as
an integer; non-zero → result 1. Result 1 from the probe: `add` 255.
Then `halo_alpha` := (`halo_alpha` + `add`) >> 1 (as `i32`, stored as
`u8`). Result 1 → the identity rotation, draw mode 0, mesh group 1 by
`flicker`, the alpha, the halo model (0x954) at the lamp's position with
the machine's scale; `halo_drawn` true; else false.

## 7. Idioms

- C2 and C6 use 4a's `next_int_in(1, 5)` for the flicker step (the
  porter checks whether 4a's upper bound is inclusive; the C's call is
  `func_800DC128(1, 5)`).
- The fall-through from result −1 into result 0 is the C's `switch`
  (kept by a shared helper or an `if` chain, p).

## 8. Names

| Original | Name |
|---|---|
| +0x25 | **any lit** (the hull may be electrified) |
| +0x2C | the **collidable delay** |
| a lamp's +0x06 | its **flicker** step (the brightness variant) |
| a lamp's +0x19, +0x1A | the **halo alpha**, **halo drawn** |

## 9. For the specification and the adapter

- **State:** `Lamps` by offset; the lights' on, position, colour (4a's
  adapter); the probes' positions; the marker's mask and flag; the
  collidable state.
- **Cases:** each state change from each state; the halo at each probe
  result with `halo_drawn` both ways; the screen point in each band
  (and with `fade_x` −1 and `fade_y` not: the negative sum, Q-5b4-12);
  the cooldown at exactly 0; the target player present, absent, and
  `func_800F8004` true.
- **Random:** C2, C6 (fix the draws).

## 10. Considered and rejected

- **Fixing the duplicated test** (testing `fade_x` too): changes the
  alpha; kept as the C (Q-5b4-12).

## 11. Open questions

- **Q-5b4-12 (porter check, no owner). The halo's duplicated test.**
  The C tests `fade_y` twice where the second test should be `fade_x`.
  With `fade_x` −1 and `fade_y` in range, `add` is negative and the
  halo's alpha byte takes the low byte of a negative sum. Recommendation:
  keep (O1); the specification covers the case; the porter confirms the
  stored value against the assembly (`sb` of the shifted word).
  **Answered (2026-12-12, P2-11):** keep (O1): the duplicated test and
  the low byte of a negative sum as the C; the porter confirms the
  stored value in the assembly.
- **PC-5b4-6 (plan check; against stage F's markers). The name of the
  part mask.** Bits 4..1 of `Marker::actor_slot` are the part a custom
  hit test is asked for (cube_props' private `hit_test_part`); main has
  no public accessor. Recommendation: `Marker::hit_test_parts` /
  `set_hit_test_parts` in the core, used by cube_props too.
  **Answered (provisional, D-W5-72, 2026-12-22):** as recommended; this
  unit adds the pair (a four-bit mask, public in the core) and switches
  cube_props to it (C6, §3).

## 12. Checks

- [x] All 12 functions read in full; each once in §5.
- [x] Draws C2, C6; wrap C4; no stop.
- [x] Declarations compile.
- [ ] Not checked: 4b occlusion's names of the probe entries
      (`func_800E8714`, `func_800E87E0`, `func_800E8830`,
      `func_800E8870`, `func_800E8918`); 4a light list names
      (`func_800C8A98` …); 4c's `func_800F79DC`, `func_800F8004`,
      `func_800F5BF0`.
