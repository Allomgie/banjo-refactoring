# Plan: `player::states::{stand, turn, twirl}` (from `bs/stand.c`, `bs/turn.c`, `bs/twirl.c`, decomp `dd255b2`)

Group questions and shared types: `drone.md` §0. Callees: `CALLEES.md`. State names: `state_hook.md` §4.

## 1. Summary

The pair at rest and turning. `stand` (0x01): the idle with its fidget sequences (two ROM byte
sequences, one while the pair is split up), each step choosing an animation and its sound,
rumble, eye and face cues; its decision function `stand_next_state` is called by the landing
(0x20, also here), the turn's neighbours and `bs/bkflamethrower`. `stand` also wraps the drone
for the pair (0x98). `turn` (0x0C): the skid turn with dust, ending with the yaw turned by 180
degrees. `twirl` (0x31): the 1.3 s spinning dash. Three families, three modules.

## 2. Contract (C …)

| Id | Original (callers) | Reads / writes | Calls (in order) | Stop | Raw | Wraps | Domain | Adapter | Not obs. |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `func_80800000` (update, twice) | `StandTables` (ROM), scratch words 0, 1 | – | none | – | none | word 1 0 or 1, word 0 below word 2 (each written only by C2, C4) | the tables' bytes | – |
| C2 | `func_80800018` (update) | scratch word 2 | – | none | position + 1 compared signed with the length | none | – | – | – |
| C3 | `func_80800038` (`_1`, `_5`, `_8`) = `_8` (`bs/bkflamethrower`, PSW) | – | zone 1 to 4 → creep, walk, fast walk, run (other zones: `next` kept); Z held → crouch (7); B pressed → `attack_state`; A pressed → `jump_state`, then the duo's meeting → 0xB8 (skipping the next test), else ready for the duo → `take_off_shoes_and_swap`, **return `NONE`** (no further test); first-person intent → `drone_state(LOOK)`; slide request → `drone_state(SLIDE)`; in water → 0x2D; `state_from_flags(next)` | none | `_8` takes its caller's registers and leaves the callee's result in v0 [D: a K&R call without arguments in a `void` function; Rust passes and returns explicitly] | none | `next`: any id | – | – |
| C4 | `_0` enter (0x01) | scratch words 0 to 3; physics | class of the previous state 0xA → `release`; previous 0x5B: `play_once(0x6F, 5.5 s)` [D: the duration passed as integer bits] else `play_once_smooth`; `set_modes(1,1,1,2)`; target speed 0; `start_sequence(IDLE)`; split up → sequence `Alone`, length 6, else `Together`, length 21; position 0, turning 0 | none | – | none | – | – | – |
| C5 | `_1` update (0x01) | scratch, yaw | (a) zone 0 with the stick off centre: turning ← 1, yaw mode 3, bounded speed; else: was turning → ideal yaw ← yaw; turning ← 0, yaw mode 1; (b) `next` ← C3(`NONE`); (c) the step's cues (C6); (d) at 0.9999: position ← C2, the new step starts its animation (C7); (e) falling far → 0x2F; one `set_state` | none | – | none | – | – | – |
| C6 | (the step's cues, inside C5) | animation | `IDLE`: with `IDLE_SQUAWK` squawk and expression 1 at one mark, 0 at a later one; with `IDLE_LATE_EXPRESSION` expression 1 and 0 at two late marks; else `LONG_FIDGET_CHAINED`: animation 0x95 → C8, then at 0.37 the controller switches to 0xF6 (reset, transition, index, duration, once, start); other animation → nine sound marks; else `LONG_FIDGET` → C8 | none | – | none | – | – | – |
| C7 | (the step's start, inside C5) | animation | tests in this order: `LONG_FIDGET` (0x95, start, expression 1, `stop_sequence`), `SHORT_FIDGET` (0xAE), `LONG_FIDGET_CHAINED` (0x95 without the start call), `IDLE` (the loop picking up the timer when 0x6F runs, else `start_sequence(IDLE)` and 0; expression 0) | none | – | none | a step without these bits: nothing | – | – |
| C8 | `func_80800274` (C6) | – | 19 marks in the original's order, each one `has_passed` test and one or two calls: effects with volume and rumble, eyes closed and open, effects, `start_sequence(ONCE)` | none | – | none | – | – | – |
| C9 | `_2` exit | – | expression 0, `stop_sequence`, `open_eyes` | none | `int` without `return` [D: `void`] | none | – | – | – |
| C10 | `_4`, `_5`, `_6` (landing 0x20) | – | `_4`: `set_modes(1,1,1,2)`, target speed 0; `_5`: animation 0xD2 → two voice marks; stopped → `next` 1; `set_state(C3(next))`; `_6` empty | none | – | none | – | – | – |
| C11 | `_9`, `_10`, `_11` (0x98) | first person | `_9` [D: called without arguments] → `drone_enter`; `_10` → `drone_update`; `_11`: the first person's `eggs_blocked` ← 0, `drone_exit` | none | – | none | – | – | – |
| C12 | getters `_3`, `_7`, `_12`; turn `_3`; twirl `_0` | – | – | none | index any `int`; `_12`'s table has two NULL rows beyond the four scripts | none | scripts 0 to 3 | – | the NULL rows |
| C13 | turn `_0`, `_1`, `_2` (0x0C) | scratch word 0 (signed counter), float 0 (entry speed) | `_0`: controller [D: `getAnimCtrlPtr` without arguments] reset, 0xE, 0.3 s, transition 0.1, once, start; update mode 1, yaw mode 1, group 2, physics mode 3, velocity → float 0 ← `sqrt(x² + z²)`, `play_voice_random` [D: the pitch range as integer bits], word 0 ← 0; `_1`: target speed ← `remap_clamped(timer, 0.18, 1, entry speed, 0)`; counter + 1, at 6 → −1; −1, 0, 1: a dust puff (offset, scaled); stopped → run (4); Z held → 7; B → `attack_state`; A → `jump_state`; `set_state`; `_2`: yaw ← `normalize_degrees(yaw − 180)`, pitch ideal 0, roll ideal 0 | `_2`: a NaN or huge yaw stops in `normalize_degrees` before any store [O9, `bt_core`'s stop] | counter signed | none | entry speed ≥ 0 | – | – |
| C14 | twirl `bstwirl_init`, `bstwirl_update`, `func_80800000` (0x31) | flag `TWIRLING` | init: `play_once(twirl, 1.3)`, `set_modes(1,3,1,0xE)`, bounded yaw speed, target yaw ← ideal, velocity along the ideal yaw at the target speed, target speed 600, expression 1, set `TWIRLING`, `Rng::next_unit` < 0.5 → one voice else the other; update: target yaw ← ideal, three cues, at 0.8011 target speed 0 → landing (0x20), A → `jump_state`, timer > 0.6 and not stable → fall, in water → 0x4C, `state_from_flags`, `set_state`; exit: expression 0, `use_ability(0x48)`, clear `TWIRLING`, dust mode 1 | none | – | none | – | – | – |

## 3. State

| Original | Kind | Rust |
|---|---|---|
| `D_80800D70`, `D_80800D78` through `D_80800D90` | initialised data | `StandTables { alone, together }` (T2) in `StateTables` (`drone.md` T11), read from the ROM (D-11); read lengths 6 and 21 (the code's) |
| `D_80800D98`, `DA8`, `DB8`; turn `D_80800360`; twirl `D_808002C0` | function pointers | getters as `match` (R-4.3) |
| scratch words 0 to 3 (stand) | state | views `fidget_position`, `fidget_sequence`, `fidget_length`, `turning_in_place` [O1: word 3 written 0/1, tested] |
| turn word 0, float 0 | state | `dust_count` (signed: −1 to 5), `entry_speed` |

## 4. Types

```rust
/// T1. A step of a fidget sequence [O3: bits tested singly in a fixed order; bit 1 never tested, kept].
pub struct FidgetStep(pub u8); // IDLE_LATE_EXPRESSION 2, IDLE_SQUAWK 4, IDLE 8, LONG_FIDGET 0x10, LONG_FIDGET_CHAINED 0x20, SHORT_FIDGET 0x40
/// T2. The two sequences (ROM, D-11).
pub struct StandTables { pub alone: Vec<FidgetStep>, pub together: Vec<FidgetStep> }
/// T3. Scratch word 1 [O2: written 0 or 1 only].
#[repr(u32)] pub enum FidgetSequence { Alone = 0, Together = 1 }
```

Catalogue: `FidgetStep` ← the bytes of `D_80800D70`/`D78`; `StandTables` ← `D_80800D90`.

## 5. Functions (F …)

| Id | Original(s) | Rust item | Kind | C | f/p |
|---|---|---|---|---|---|
| F1 | `func_80800000_bsstand` | `current_fidget_step(tables, scratch) -> FidgetStep` | ported (row pointer → sequence, O14) | C1 | preferred |
| F2 | `func_80800018_bsstand` | `next_fidget_position(scratch, position) -> u32` | ported | C2 | preferred |
| F3 | `func_80800038_bsstand`, `bsstand_entrypoint_8` | `stand_next_state(world, player, next) -> PlayerStateId` | merged (`_8` is the K&R call passing its caller's registers [D]); PSW `stand_next_state` forwards | C3 | fixed |
| F4 | `func_80800274_bsstand` | `play_long_fidget_cues` | ported (a `const` cue list, §7) | C8 | preferred |
| F5 | `_0`, `_1`, `_2`, `_3` | `stand_enter`, `stand_update`, `stand_exit`, `stand_hook` | ported; the update cut into `turn_in_place`, `play_fidget_cues`, `advance_fidget` (new helpers, one call site each, §6) | C4 to C7, C9 | fixed |
| F6 | `_4`, `_5`, `_6`, `_7` | `landing_enter`, `landing_update`, `landing_exit`, `landing_hook` | ported | C10 | fixed |
| F7 | `_9`, `_10`, `_11`, `_12` | `stand_drone_enter`, `_update`, `_exit`, `stand_drone_hook`; `stand_drone_interrupt` (the table's drone entry) | ported; thin hooks to PSW's drone methods (another family) | C11 | fixed |
| F8 | turn `_0`, `_1`, `_2`, `_3` | `turn_enter`, `turn_update`, `turn_exit`, `turn_hook` | ported | C13 | fixed |
| F9 | twirl `bstwirl_init`, `bstwirl_update`, `func_80800000`, `_0` | `twirl_enter`, `twirl_update`, `twirl_exit`, `twirl_hook` | ported | C14 | fixed |

25 functions: 24 items (one merge), none deferred or dropped. Interrupt entries: thin hooks for
`func_8009AB78` per family. `StandBounds = PlayersState + StateMachineWorld + PlayerStatesWorld +
PlayerInputWorld + PlayerWorld + AppearanceWorld + PlayerEffectsWorld + AbilitiesWorld +
StateTablesWorld`.

## 6. The cut

`states/stand.rs` (the 122-line update becomes four calls: `turn_in_place` (C5 a),
`stand_next_state` (C5 b), `play_fidget_cues` (C6), `advance_fidget` (C7), then the fall test
and `set_state`; the order is the original's, O7), `states/turn.rs`, `states/twirl.rs`.

## 7. Idioms

- F4 and the 0xF6 branch of C6: a `const` list of `(mark, cue)` pairs walked in order, one
  `has_passed` per pair, so a mark that appears twice is tested twice, as the original (the test
  has no effect; the cues' order is kept).
- C7's chain: `if … else if` in the original's bit order, not a `match` on the byte.
- C3: the `goto` past the swap test becomes an `if duo_meeting { … } else if ready_for_duo { swap;
  return NONE }`.
- C13: the counter as `i32` view of the word (the original compares it signed).

## 8. Names (N …)

N1 **stand**, **landing**, **drone (pair)** (0x98), **turn**, **twirl**; N2 **fidget sequence**,
**step**, `Alone` (the pair split up) and `Together`; N3 the step bits (T1, P: the animations'
looks are inferred from their cues); N4 `stand_next_state` (4d §5.2).

## 9. For the specification and the adapter

- Getters by `Call::address_of`, overlays `bsstand`, `bsturn`, `bstwirl`.
- Specials: zones 0 to 5 with Z, B, A each alone and together; the duo's meeting and swap;
  every step of both sequences (the ROM's), positions at the length − 1; split up both ways;
  previous states 0x5B, a class-0xA state, another; marks: every cue mark and next to it;
  animations 0x95, 0xF6, 0xD2, 0x6F and another; turn counter −1 to 6; turn `_2` with yaw NaN,
  ±infinity (O9: the original does not return; the spec records the stop, no comparison);
  twirl's random below and at 0.5; timer 0.6 and next to it.
- Stubs: `set_state`, `jump_state`, `attack_state`, `state_from_flags`, `drone_state`, the duo's
  swap, `use_ability`, `Rng::next_unit`; PSW's drone methods for 0x98 (one stub each); levels
  1 to 3 run (Q-4dS1-1, P1-01: the callee overlays named in the
  specification's `overlays`, runner I20, allowed by `"<overlay>:*"`).
- Adapter: `StandTables` from the overlay's data as the ROM has it.

## 10. Considered and rejected

- Sharing walk's tail (`walk_tail`) for C3: the tests and their order differ (walk tests the fall
  first, stand has no fall test inside C3); different families.
- `FidgetStep` as an enum: the bytes combine bits (O3).
- Calling the drone's hooks directly from `stand_drone_hook`: another family (R-states); the
  getter must hand out stand's own addresses.

## 11. Open questions

- **Q-4dS1-10 (CALLEES row, 4c-6):** `_bafpctrl_entrypoint_10` is the store of
  `FirstPerson::eggs_blocked` (4c-6 `first_person.md` T1, a pub field at level 1); CALLEES listed
  it as "not planned yet". No demand; recorded so the row is read as the field.
  **Settled (2026-11-18, P3-26):** a note for the author's list; the CALLEES row is read as the
  store of `FirstPerson::eggs_blocked`.

## 12. Checks

Brief §10 ticked; 25 functions once; stop point: turn's exit (O9, before any store); wraps: none
(the counter wraps at 6 by code); O1, O2, O3, O7, O9, O14 cited; declarations compile
(`src/stand.rs`, `StateTables` in `src/common.rs`).
