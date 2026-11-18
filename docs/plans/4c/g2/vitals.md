# Plan: `actors::player::vitals` with `health`, `extra_health`, `fall_damage`, `invulnerability` (from `core2/1EAE6C0.c` (12), `core2/1E7AB30.c` (8 of its functions), `core2/1ED37B0.c` (5), `overlays/gc/extra.c` (3), `core2/1E6EC70.c` (11), `core2/1E75620.c` (7); decomp `dd255b2`)

Read `lifecycle.md` §0 first (the group's cut, the questions Q-4c2-…).
The air is `air.md`.

## 1. Summary

**Health**: every transformation has a current and a highest health in
one table (20 entries used); Banjo and Kazooie apart may share one health
(a switch); a change of transformation refills by rules; the extra
honeycombs (a 3-bit game value, at most 5) raise the highest health. In a
deathmatch each slot has its own pair instead. A switch refuses damage
(cutscenes, `gc/goto`); a cheat regenerates one health every 3 s.
**Fall damage** (+0x7C): where a fall started, and the damage (kind,
amount) a ROM table gives for its height. **Invulnerability** (+0xD4): a
state byte, 3 while a state timer runs.

Shape: `HealthTable` (T32, in the roster) with methods for the table
alone; free functions for everything that asks the player, the cheats or
the HUD. `FallDamage` and `Invulnerability` are player blocks with
methods; their steps are free functions.

## 2. Contract (ids C…)

Stop points: H3 and H9 index the table by a transformation id (ids past
the 21 entries panic: no caller passes one; a read beside the block in
the original), D1 (the table walk ends at a negative height; a ROM table
without one would run off: not the case, ROM content). Wraps: H5's byte
store (`as u8` after the clamp: none possible), D3/D5's float → `i32`
conversions (`as i32`, named), S4's `as i16`. No random draw.

**Health (`core2/1EAE6C0.c`)**

| Id | Original, callers | Reads / writes | Calls | Raw values, order | Domain, specials |
|---|---|---|---|---|---|
| H1 | `func_800D4DD0` (H2–H5) | `shared` | – | while shared: 0xA → 1; 4 and 0xB → 0; else the id | shared 0 and not 0; each mapped id |
| H2 | `func_800D4E7C`, `func_800D4EB8` (vitals, api, 4b-4 ui) | the entry's current, highest | – | 9 counts as 1, then H1 | ids 0 to 0x13 |
| H3 | `func_800D5210` (ui) | the entry's icon (byte 0, ROM content) | – | 9 counts as 1; no H1 | – |
| H4 | `func_800D4E18` (H8) | – | the hurt jingle 0x74 (`func_800FC660`) when `delta < 0`; H2; H5 | 9 counts as 1 | delta -1, 0, 1 |
| H5 | `func_800D4FB8` (H4, H6, V5) | the entry's current | – | 9 → 1, H1; clamped to 0 and the highest; the byte | value -1, 0, the highest, above |
| H6 | `func_800D5034` (`refill_on_change`; the drone's transform state) | – | H5 (the other of Banjo and Kazooie first, when from 0) | the rules by the target (code): Banjo-Kazooie full from the listed ids or the sum of Banjo's and Kazooie's; the snowball 1; the listed ids full; Banjo or Kazooie from 0 both full, else half of the source rounded down (Banjo gets the odd one), at least 1 | each target; from 0, 9, 0xA, 0xB; odd and even sources |
| H7 | `func_800D4EF4`, `func_800D4F9C` (H8) | – | – | the bases are code literals; the snowball takes no extra | ids 0 to 0x13, 0x14 |
| H8 | `func_800D517C` (`init_health`; `gc/game`, `gc/extra`) | `shared` 0; entries 0 to 0x13 | E1 first | current := highest := base, plus the extra when the base is not 0 and H7 allows; in ascending order | extra 0 to 5 (7, the field's top) |
| H9 | `func_800D5234`, `func_800D5240` (api; the torpedo) | `shared` | – | the word as it comes [O1] | – |

**Health of a player (`core2/1E7AB30.c`)**

| Id | Original, callers | Reads / writes | Calls | Raw values, order | Domain, specials |
|---|---|---|---|---|---|
| V1 | `func_800A1618` (session ×2, `gc/goto` ×2) | `damage_blocked` (`D_80127092`) | – | the low byte; **D** `s32` without `return` (no reader) | – |
| V2 | `func_800A16F4` (the init step) | – | step timer 0xE := 3.0 (group 3) | **D** `int` without `return` | – |
| V3 | `func_800A1718`, `func_800A1760` (`health`, `max_health`; api, 4c-3 hit reaction (one K&R), snooze, snowball, fpsgame) | – | in a deathmatch (the player's ammunition `Some`): S2 / S3 of the slot; else H2 of the transformation | **D**: no `return`; the assembly hands the callee's v0 through; `1760` passes the player as an extra argument (dropped) | deathmatch and not |
| V4 | `func_800A17A8` (`change_health`; api, hit reaction ×3, V7) | – | deathmatch: S1; else: `delta < 0` and blocked → nothing; a highest health of 0 → nothing; the cheat 9 → delta := the highest; H4; `health_changed(false)` (`func_800A1294(0)`, ui); the cheat 4 → V2's timer | the deathmatch path ignores the switch | delta -999, -1, 0, 1; blocked; cheat 9, 4 |
| V5 | `func_800A1870` (`set_health`; api K&R, firstp, fpsgame ×2) | – | deathmatch: S4 with the value (the C passes only the slot; the value stays in a1: **D**, planned explicit); else H5, `health_changed(true)` | – | – |
| V6 | `func_800A18C8` (`init_deathmatch_health`; firstp, fpsgame) | – | S5 with the value (**D**: in a1 from the caller) | – | – |
| V7 | `func_800A18E8` (the regeneration step) | – | step timer 0xE decremented (group 3, `true` at its end); then the current health not 0 and below the highest: the jingle 8, V4 with 1 | – | health 0, below, at the highest |

**Deathmatch healths (`core2/1ED37B0.c`)**

| Id | Original | Reads / writes | Calls | Raw values | Domain |
|---|---|---|---|---|---|
| S1 | `func_800F9EC0` | – | jingle 0x74 when `delta < 0`; S4 with S2 + delta | **D** `int` without `return` | – |
| S2, S3 | `func_800F9F04`, `func_800F9F18` | `D_80135530[slot]` current, highest (`s16`) | – | sign-extended | slots 0 to 7; **stop**: another slot panics (read beside the array) |
| S4 | `func_800F9F2C` | current | – | clamped to 0 and the highest, then `as i16` | – |
| S5 | `func_800F9F74` | highest | – | `as i16`; **D** `int` without `return` | – |

**Extra health (`overlays/gc/extra.c`)**

| Id | Original | Calls | Raw values | Domain |
|---|---|---|---|---|
| E1 | `gcextra_entrypoint_0` (H8; ui; Honey B) | `progress_value(0x4EA, 3)` | **D** `void` in effect; the assembly hands the callee's v0 through | – |
| E2 | `gcextra_entrypoint_1` | – | 5 | – |
| E3 | `gcextra_entrypoint_2` (Honey B) | E1 + amount, clamped to E2; `set_progress_value(0x4EA, total, 3)`; H8 | – | total 5, 6 |

**Fall damage (`core2/1E6EC70.c`, block +0x7C)**

| Id | Original, callers | Reads / writes | Calls | Raw values, order | Domain, specials |
|---|---|---|---|---|---|
| D1 | `func_80095388` (D2) | the ROM table `D_80117E60` from its fourth word | – | the first row whose height + 1000 + bonus is below the fall's height gives (kind, amount); a negative height ends; else 0 | the height at each row's bound ±1 |
| D2 | `func_800953E0` (D3) | – | the transformation; Banjo (0xA) in a state of class 0x13 (`StateMachine::current_is`) gets the bonus 1000; every other case none | kind 0 for a negative height; the switch's fall-through as the original | heights -1, 0; Banjo in and out of class 0x13 |
| D3 | `func_80095490` (D7) | `kind`, `damage` | the position; D2 with `(start.y - y) as i32` | – | – |
| D4 | `func_800954E8` (4c-6 ×3, conditions) | – | the cheat 3 → kind 0 | returns (damage, kind) | – |
| D5 | `func_80095534` (no caller) | – | the position | `((start.y - y) as i32) as f32` | – |
| D6 | `func_8009557C`, `func_80095588` (jump, peck, flap) | `mode` | 2 and 3 → D8 | the mode's low byte | modes 1, 2, 3 |
| D7 | `func_800955CC` (init step), `func_8009561C` (update step) | all | init: the position as the start, mode 0, D6 with 1, kind 0, damage := kind; update: the movement class (K&R in the C), stable, the state; stable, in a medium, the states 0xBE or 0x15C, or class 0xA → D8 and D6 with 1; then D3 | O7 | each condition |
| D8 | `func_800956B8` (`reset_fall_height`; 4c-3, `bs/kaz/shoessuckspline`; D6, D7) | `start` | the position | K&R definition | – |

**Invulnerability (`core2/1E75620.c`, block +0xD4)**

| Id | Original, callers | Reads / writes | Calls | Raw values | Domain |
|---|---|---|---|---|---|
| N1 | `func_8009BD38`, `func_8009BD44` (api ×2, hit reaction ×3) | `state` | – | the low byte; handed out as it is | 0, 1, 3 |
| N2 | `func_8009BD50` (init step; firstp) | `state` 0 then 1 | state timer 4 cleared | O7 | – |
| N3 | `func_8009BDAC`, `func_8009BD88` (`make_invulnerable`; 6 callers) | `state` 3 | state timer 4 := time (first) | `BD88` 0.6; `1E76500` passes the float's bits as an `int` and `bs/crashout` calls `BD88` without the player (the callers' D, their planners') | – |
| N4 | `func_8009BDE4` (update step) | `state` 1 | state timer 4 done | – | done and not |

Exceptions: O6 for D4 (the kind returned with the damage). O7: none.

## 3. State (ids T…)

| Original | Class | Becomes |
|---|---|---|
| `D_8011B640` (21 × 3 bytes): byte 0 | ROM content (the icon) | `HealthTable::entries[i].hud_icon`, loaded from the ROM |
| `D_8011B640`: bytes 1, 2 | game state | `entries[i].current`, `.max` |
| `D_8012B420` | game state | `HealthTable::shared` |
| `D_80127092` (byte 2 of the ui's `D_80127090`) | game state | `HealthTable::damage_blocked` (Q-4c2-5) |
| `D_80135530` (8 × (s16, s16)) | game state | `Players::slot_health: [SlotHealth; 8]` (Q-4c2-4) |
| block +0x7C (0x18 bytes) | game state | `FallDamage` (T3) |
| `D_80117E60` | ROM content | `FallTable` (T4), read at run time |
| block +0xD4 (1 byte) | game state | `Invulnerability` (T5) |

## 4. Types (ids T…)

Declarations: `workers/p4c/g2/src/g2/vitals.rs`.

- **T32 [fixed]** `HealthEntry { hud_icon, current, max }` (interface)
  and `HealthTable { entries: [HealthEntry; 21], shared: i32,
  damage_blocked: u8 }` [`shared`: O1, stored as it comes;
  `damage_blocked`: O1, the low byte].
- **T1 [fixed]** `SlotHealth { current: i16, max: i16 }`.
- **T3 [fixed]** `FallDamage { start: Vec3, mode: FallMode, kind: i32,
  damage: i32 }`; `FallMode(u8)` [O2: newtype, the callers store 1, 2, 3;
  the init 0] with `NONE`, `TRACKING`, `RESTART`, `RESTART_JUMP` (P).
  Padding +0x0D to +0x0F: no field [O10].
- **T4 [fixed]** `FallRow { height: i16, kind: u8, amount: u8 }`,
  `FallTable = Vec<FallRow>` (ROM content, R-1.10).
- **T5 [fixed]** `Invulnerability { state: u8 }` with `VULNERABLE` 1,
  `INVULNERABLE` 3 [O1: the setter stores the argument's low byte].
- **T6 [preferred]** `VitalsBounds`; `EXTRA_HEALTH_MAX` = 5.

## 5. Functions (ids F…)

| Id | Original(s) | Rust item | Kind | Row | |
|---|---|---|---|---|---|
| F1 | `func_800D4DD0` | `HealthTable::entry_of` (private) | ported | H1 | fixed |
| F2 | `func_800D4E7C`, `D4EB8` | `HealthTable::{current, max}` | ported | H2 | fixed |
| F3 | `func_800D5210` | `HealthTable::hud_icon` (the interface's `first_byte`) | ported | H3 | fixed |
| F4 | `func_800D4E18` | `add_health(world, transformation, delta)` | ported | H4 | fixed |
| F5 | `func_800D4FB8` | `HealthTable::set_current` | ported | H5 | fixed |
| F6 | `func_800D5034` | `HealthTable::refill_on_change` | ported | H6 | fixed |
| F7 | `func_800D4EF4`, `func_800D4F9C` | `base_health`, `takes_extra_health` | ported | H7 | fixed |
| F8 | `func_800D517C` | `init_health(world)` | ported | H8 | fixed |
| F9 | `func_800D5234`, `D5240` | `HealthTable::{set_shared, shared}` (the interface's `set_word`, `word`) | ported | H9 | fixed |
| F10 | `func_800A1618` | `set_damage_blocked(world, blocked)` | ported | V1 | fixed |
| F11 | `func_800A16F4` | `init_regeneration(world, player)` | ported | V2 | fixed |
| F12 | `func_800A1718`, `A1760` | `health`, `max_health` | ported | V3 | fixed |
| F13 | `func_800A17A8` | `change_health` | ported | V4 | fixed |
| F14 | `func_800A1870` | `set_health` | ported | V5 | fixed |
| F15 | `func_800A18C8` | `init_deathmatch_health` | ported | V6 | fixed |
| F16 | `func_800A18E8` | `regenerate` | ported | V7 | fixed |
| F17 | `func_800F9EC0`, `9F04`, `9F18`, `9F2C`, `9F74` | `change_slot_health`, `slot_health`, `slot_max_health`, `set_slot_health`, `set_slot_max_health` | ported | S1–S5 | fixed |
| F18 | `gcextra_entrypoint_0`, `_1`, `_2` | `extra_health`, `EXTRA_HEALTH_MAX`, `add_extra_health` | ported | E1–E3 | fixed |
| F19 | `func_80095388`, `953E0` | `damage_of(table, height, bonus)`, `fall_damage_for` | ported | D1, D2 | fixed |
| F20 | `func_80095490`, `954E8`, `95534` | `store_fall_damage` (private), `fall_damage`, `fall_height` | ported | D3–D5 | fixed |
| F21 | `func_8009557C`, `95588` | `FallDamage::mode`, `set_fall_mode` | ported | D6 | fixed |
| F22 | `func_800955CC`, `9561C`, `956B8` | `init_fall_damage`, `update_fall_damage`, `reset_fall_height` | ported | D7, D8 | fixed |
| F23 | `func_8009BD38`, `BD44` | `Invulnerability::{set_state, state}` | ported | N1 | fixed |
| F24 | `func_8009BD50`, `BDE4` | `init_invulnerability`, `update_invulnerability` | ported | N2, N4 | fixed |
| F25 | `func_8009BDAC`, `BD88` | `Player::{make_invulnerable, make_invulnerable_briefly}` | ported | N3 | fixed |
| F26 | `func_80095380`, `func_8009BD30` | – | dropped: block sizes (D-20) | – | fixed |

Counts: `1EAE6C0` 12, `1E7AB30` 8, `1ED37B0` 5, `gc/extra` 3,
`1E6EC70` 11 (10 + size), `1E75620` 7 (6 + size) = 46.
`VitalsWorld::{health, max_health, change_health, set_health,
init_health, reset_fall_height, set_damage_blocked,
init_deathmatch_health, health_of, max_health_of,
refill_health_on_change, health_hud_icon, set_shared_health,
shared_health}` are these items.

## 6. The cut

Files `vitals.rs` (the player's health, F10–F16), `vitals/health.rs`
(F1–F9, F17), `vitals/extra_health.rs` (F18), `vitals/fall_damage.rs`
(F19–F22), `vitals/invulnerability.rs` (F23–F25). Nothing long; H6 is one
match on the target.

## 7. Idioms

- H6 reads the entries by the raw ids (no H1 mapping), and H5 maps: keep
  both as the original.
- D2's switch falls from Banjo's case into the default: the bonus only
  when the class test holds.
- V4: the switch is tested only outside a deathmatch.

## 8. Names (ids N…)

- **N1** `damage_blocked`, `shared` (the interface's `word`), `hud_icon`
  (`first_byte`), `SlotHealth`, `regenerate`, `init_regeneration`.
- **N2** `FallMode` constants (P), `start`, `kind`, `damage`.
- **N3** `Invulnerability::{VULNERABLE, INVULNERABLE}`.

## 9. For the specification and the adapter

- H2/H5/H6: every id 0 to 0x13, the shared switch on and off; H6 every
  (from, to) pair of the listed ids with odd and even sources.
- H8: the extra 0 to 7 (the 3-bit field can hold 6 and 7 although E3
  clamps to 5).
- V4: delta -999 (the kill), -1, 1; blocked; cheats 9 and 4.
- D1: each row's bound ±1 with bonus 0 and 1000.
- Adapter: `hud_icon` is read from the ROM table; `damage_blocked` maps
  to byte 2 of `D_80127090` (the ui's other bytes are 4b's).

## 10. Considered and rejected

- `current`/`max` as an `Option` for transformations without health:
  the table holds 0, and the callers test 0.
- `FallMode` as an enum: values outside 0 to 3 are stored by nothing but
  the setter takes any `int`.
- One "health source" enum for the deathmatch and the table: the original
  tests the ammunition pointer at each call; kept as the test.

## 11. Open questions (ids Q…)

Q-4c2-4, Q-4c2-5 (§0.4); Q-4c2-12 (N2). Answered (2026-11-18): Q-4c2-4
by P2-64 (`Players::slot_health: [SlotHealth; 8]`, now in the interface's
`Players`), Q-4c2-5 by P2-59 (`HealthTable::damage_blocked`; the
coordinator confirms that 4b-4's UI record does not plan the byte),
Q-4c2-12 by P2-82 (the names stay (P)).

## 12. Checks

- [x] C read in full; the 46 functions appear once.
- [x] Stop points, wraps filled.
- [x] Specials in §9.
- [x] O1, O2, O6, O10 cited.
- [x] No duplicate type.
- [x] Declarations compile.
- [ ] Not checked: the ui's plan for `D_80127090` (4b-4, Q-4c2-5; P2-59
  leaves the confirmation to the coordinator).
