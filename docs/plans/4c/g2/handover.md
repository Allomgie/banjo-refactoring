# Plan: `actors::player::lifecycle::handover`, what a player hands to the next map (from `core2/1E78170.c`, 35 functions `func_8009E880` to `func_8009EB18`; decomp `dd255b2`)

Read `lifecycle.md` §0 first (the group's cut, the questions Q-4c2-…).

## 1. Summary

When a player is freed (the map changes, a transformation ends), it leaves
behind what the player of the next map starts with: the transformation,
how it arrives, the time left on shoes, eggs and the torpedo, the egg
kind, values of the statue, the clockwork Kazooie and Mumbo's spell, the
actor it rides, the backpack. The game's and the session's starts reset
it; the dragon Kazooie is a game flag read through here.

Shape: one record in the roster (T34, `Players::handover`, interface §3.3)
with getters and setters; three free functions for the resets that call
other subsystems; two for the game flag.

## 2. Contract (ids C…)

No stop point, no wrap (the byte setters truncate: `as u8`, named; the
ride's setter stores the low half of an unsigned word: `as i16`, named),
no random draw.

| Id | Original, callers | Reads / writes | Calls | Raw values, order | Domain, specials |
|---|---|---|---|---|---|
| C1 | the 26 getters and setters (§5 F1) | one field each | – | byte setters store the low byte of an `int`; the getters of bytes hand the byte out as `int` (unsigned); `9EA64` sign-extends the `s16`; `9EADC` **D** (`int` without `return`; no reader) | each byte setter with 0x100, -1; the ride with 0x8000, 0xFFFF |
| C2 | `func_8009E880` (the free) | `arrival` 1, `first_person_mark` 0, `transformation` 1, the boots', trainers' and egg times 0.0 | – | in this order (O7) | – |
| C3 | `func_8009E8B4` (`gc/game`, a new session) | – | `reset_abilities_for_session` (`func_800C6E58`, 4b-4) | – | – |
| C4 | `func_8009E8D4` (`gc/game`, a new game) | every field | `reset_abilities_for_game` (`func_800C6E60`); the starting transformation (`func_800D3B60`, 4a session); then the stores in the original's order; `clear_progress_flag(0x3EC)`; then the ride through its setter (`func_8009EAE8(0)`) | O7: the flag's call sits between the stores and the ride's setter | – |
| C5 | `func_8009E9A0` (`gc/level`) | – | – | empty; kept, `gc/level` calls it | – |
| C6 | `func_8009E9A8` (`gc/level`) | both shoe times 0.0 (through `9E9FC`, `9EB0C`) | – | – | – |
| C7 | `func_8009EA2C` (4 callers: 4c-5, 4c-6), `func_8009EAAC` (`ch/humba`) | – | `progress_flag(0x3EC)`; `store_progress_flag(0x3EC, value)` | `EAAC` **D**: `int` without `return` (no reader) | – |

Exceptions: none to O6 or O7.

## 3. State (ids T…)

| Original | Class | Becomes |
|---|---|---|
| `D_80127040` … `D_8012704C`, `D_80127068` … `D_80127080` | game state | `PlayerHandover` (T34, interface; `Players::handover`) |
| `D_80127050`, `D_80127060` (the return points) | game state | `world::transit`'s (4b §3.2); not here |
| `D_80127079` … `D_8012707B` | padding (no reader, no writer) | no field [O10] |

## 4. Types (ids T…)

Declarations: `workers/p4c/g2/src/g2/handover.rs`.

- **T34 [fixed]** `PlayerHandover`: fields named (L1) with their globals.
  `transformation: TransformationId` [O14: stored as a byte, a closed set;
  the getter and setter take `TransformationId` (P2-65)]; `first_person_mark`, `shoes_mode`, `mumbo_casting`,
  `egg` [O1]; `ride_actor: i16`; `backpack_occupied: i32` [O1].
- **T1 [preferred]** `Arrival(u8)` with `NONE` 0, `PLAIN` 1, `TURNED` 2,
  `CLASS_18` 3, `BEE_CLASS_9` 4, `DATA_5` 5, `CLASS_19` 6, `CLASS_20` 7
  [O2: a newtype; the free stores literals 2, 3, 4, 6, 7; the spawn 1;
  `ba/data` compares 5]. The field, `arrival() -> Arrival` and
  `set_arrival(arrival: Arrival)` (P2-65; the interface changes with them).
- **T2 [preferred]** `HandoverBounds`.

## 5. Functions (ids F…)

| Id | Original(s) | Rust item | Kind | Contract row | |
|---|---|---|---|---|---|
| F1 | `func_8009E958`/`9E9D8`, `9E964`/`9E9E4`, `9E970`/`9E9F0`, `9E97C`/`9E9FC`, `9E988`/`9EB0C`, `9E994`/`9EB18`, `9EA88`/`9EA08`, `9EA14`/`9EA94`, `9EA7C`/`9EB00`, `9EA20`/`9EAA0`, `9EA4C`/`9EAD0`, `9EA58`/`9EADC`, `9EA64`/`9EAE8`, `9EA70`/`9EAF4` | `PlayerHandover::{transformation, set_transformation, egg, set_egg, egg_time, set_egg_time, boots_time, set_boots_time, trainers_time, set_trainers_time, first_person_mark, set_first_person_mark, torpedo_time, set_torpedo_time, clockwork_value, set_clockwork_value, statue_value, set_statue_value, mumbo_casting, set_mumbo_casting, arrival, set_arrival, backpack_occupied, set_backpack_occupied, ride_actor, set_ride_actor, shoes_mode, set_shoes_mode}` | ported (28) | C1 | fixed |
| F2 | `func_8009E880` | `PlayerHandover::reset_for_free` | ported | C2 | fixed |
| F3 | `func_8009E8B4` | `reset_for_session(world)` | ported | C3 | fixed |
| F4 | `func_8009E8D4` | `reset_for_game(world)` | ported | C4 | fixed |
| F5 | `func_8009E9A0` | `level_entered(world)` | ported (empty) | C5 | fixed |
| F6 | `func_8009E9A8` | `PlayerHandover::clear_shoe_times` | ported | C6 | fixed |
| F7 | `func_8009EA2C`, `func_8009EAAC` | `is_dragon_kazooie(world)`, `set_dragon_kazooie(world, on)` | ported | C7 | fixed |

28 + 7 = 35. `LifecycleWorld::{is_dragon_kazooie, reset_handover_for_game,
reset_handover_for_session, clear_shoe_times}` are F7, F4, F3, F6.

## 6. The cut

One file, `lifecycle/handover.rs`.

## 7. Idioms

- C4 resets the ride through its setter after the flag's call; keep the
  call order (the setter is a plain store, but the flag call is a stub).

## 8. Names (ids N…)

- **N1** `torpedo_time` (the interface's `float_70`, 4c-6's Q-4c6-14).
- **N2** `backpack_occupied` (`word_80`; `ba/packctrl`'s value).
- **N3** `ride_actor` (`word_7c`; `bs/ride` looks the actor up with it).
- **N4** `shoes_mode` (`byte_76`; the free stores the shoes' mode).
- **N5** `statue_value`, `clockwork_value` (P: the floats of `bs/statue`
  and `ba/bykaz`, whose planners name what they hold), `mumbo_casting`,
  `first_person_mark`, `boots_time`, `trainers_time`.
- **N6** `Arrival` constants (P except `TURNED`).

## 9. For the specification and the adapter

- C1: each byte setter with 0x100 and -1; the ride's setter with 0x8000
  and 0x18000.
- Adapter: the record maps to its globals one to one; the three padding
  bytes are not compared (O10).

## 10. Considered and rejected

- Folding the getter/setter pairs into public fields only: the interface
  fixes the methods (other groups call them), and the setters truncate.
- `Arrival` as an enum: 5 is read but never stored by any function of the
  game; a newtype keeps every byte.
- The interface's `transformation() -> i32`, `arrival() -> u8` and
  `set_arrival(i32)` at a door beside the typed fields: P2-65 types the
  signatures.

## 11. Open questions (ids Q…)

- Q-4c2-11 (§0.4, against the interface): the getter types of
  `transformation` and `arrival`.
  **Answered (2026-11-18, P2-65):** `TransformationId` and `Arrival` in the signatures and the fields (T34, T1).
- Q-4c2-12: provisional names N5, N6.
  **Answered (2026-11-18, P2-82):** accepted as (P).

## 12. Checks

- [x] C read in full; the 35 functions appear once.
- [x] Stop points, wraps filled.
- [x] O1, O2, O10 cited.
- [x] No duplicate type.
- [x] Declarations compile.
- [ ] Not checked: `ba/data`'s use of arrival 5 (4c-3's plan).
