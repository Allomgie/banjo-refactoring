# Plan: bt_game::actors::player::party::duo (from overlays/ba/duo.c, decomp dd255b2)

Progress note and the group's open questions: `party_roster.md`.

## 1. Summary

Banjo's and Kazooie's link (block +0x58 of each player): together, split, may rejoin,
rejoining; the per-frame check that starts the rejoin when Banjo comes near; and the ways a
second player leaves the first (the clockwork Kazooie, a plain partner, Mumbo, the golden
goliath, the talon torpedo) and comes back. The block is `Duo` (T20, block methods, level 1);
everything that spawns, changes state or moves the camera is a world function (level 4)
behind `PartyWorld`.

## 2. Contract (C1…)

| Id | Original (callers) | Reads / writes | Calls (in order) | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `_baduo_entrypoint_0` | – | – | – | – | – | – | – | dropped (block size) |
| C2 | `func_80800008` (8 in TU) | camera of two players | `camera_of` ×2, `copy_camera` (4b-3, `func_801100E4`) | none | – | none | slots in use | – | – |
| C3 | `_1`, `_3`, `_4`, `_8`, `_9`, `_10`, `_11` (state machine, input) | `Duo` | – | none | 10, 11: low byte of the argument; 8: the point from the second argument (K&R, D) | none | any | – | – |
| C4 | `_2` (party, api) | r transformation | `transformation_of`, `slot_of` | none | – | none | slots in use | – | 0 for other transformations, from the K&R pass-through (D, Q-4c1-9) |
| C5 | `_5` | – | – | – | – | – | – | – | empty (the lifecycle's step) |
| C6 | `_6` (lifecycle init) | w `Duo` | `party_mode`; `set_duo_state(3 or 1)` | none | – | none | – | – | – |
| C7 | `_7` (party, api 8358, state machine) | w state, bytes | entry actions: 1: `apart` 0, switch off; 2: `meeting_requested` 0, `apart` 1; 3: `set_bytes_54` via `is_controlled`, switch on; 4: shoes off, main's lock 2 | none | state as it comes | none | 1..4 (literals; 4c-3's answers) | – | – |
| C8 | `_12` (states walk, still, move, stand) | shoes | `shoes` off if worn, `start_swap` | none | – | none | – | – | – |
| C9 | `_13` (lifecycle update) | state | §6 F9 | none | – | none | – | – | – |
| C10 | `_14` (first person) | – | partner spawn, state 0x139 | none | – | none | – | – | – |
| C11 | `_15`, `_17`, `_18`, `_20` (state machine answers) | – | spawn, place, camera steps (60 steps when farther than 1e6 distance squared), state, dialog, sounds | none | – | none | `SplitOff` (literals) | – | – |
| C12 | `_16` (`bs/splitup`) | party mode, health | spawn partner, state 0xBA, `set_party_mode(2)`, health shares | none | – | none | – | – | – |
| C13 | `_19`, `_21` | – | rejoin after Mumbo (sound); torpedo partner (mode 3, state 0x153) | none | – | none | – | – | – |
| C14 | `func_80800C78`, `func_80800CA8` (in TU) | – | restart + health display; refill on change | none | – | none | – | – | – |

The distance band of C11: 1e6 (distance squared, `<=` as the original): specials on and beside it.
No O6/O7/O9 exception. C4 is category D (the K&R return), with a DEVIATIONS row.

## 3. State (T…)

The block +0x58 (0x14 bytes) is game state of each player: `Player::duo: Duo`. No global.

## 4. Types (T…)

- **T20 [fixed]** `Duo { state: DuoState, meeting_requested: u8, apart: u8, padding_03: u8,
  meeting_yaw: f32, meeting_point: Vec3 }` (offsets in `blocks.rs`). `meeting_requested`,
  `apart`: `u8` [O1: the setters store the low byte of an `int`]; (P) names, Q-4c1-4.
- **T21 [fixed]** `DuoState` constants `NONE` 0, `TOGETHER` 1, `SPLIT` 2, `CAN_REJOIN` 3,
  `REJOINING` 4 (4c T25's newtype [O2: `_7` stores any value]).
- **T22 [fixed]** `SplitOff` (4c's enum, kept).

## 5. Functions (F…)

| Id | Original(s) | Rust item | Kind | Row | |
|---|---|---|---|---|---|
| F1 | `_baduo_entrypoint_0` | – | dropped (the block's size: R-lifecycle, the block is a Rust type) | C1 | fixed |
| F2 | `func_80800008_baduo` | private `copy_camera_to_partner(world, player)` | ported | C2 | preferred |
| F3 | `_1`, `_3`, `_4`, `_10`, `_11`, `_8`, `_9` | `Duo::state` (no caller in the game), `meeting_requested`, `apart`, `set_meeting_requested`, `set_apart`, `set_meeting_point`, `set_meeting_yaw` | ported | C3 | fixed |
| F4 | `_2` | `duo_partner(world, player) -> PlayerSlot` | ported | C4 | fixed |
| F5 | `_5` | `Duo::free(&mut self)` (empty; the lifecycle's step calls it) | ported | C5 | fixed |
| F6 | `_6` | `init_duo(world, player)` | ported | C6 | fixed |
| F7 | `_7` | `set_duo_state(world, player, state)`; private `enter_duo_state` | ported | C7 | fixed |
| F8 | `_12` | `take_off_shoes_and_swap(world, player)` | ported | C8 | preferred |
| F9 | `_13` | `update_duo(world, player)` with private `rejoin(world, player)` | ported | C9 | fixed |
| F10 | `_14`, `_16`, `_19`, `_21` | `split_off_in_first_person(world, player, &at)`, `split_up`, `rejoin_after_mumbo`, `launch_torpedo_partner` | ported | C10, C12, C13 | fixed |
| F11 | `_15`, `_17`, `_18`, `_20` | `split_off(world, player, how, &at, yaw)` (the yaw used by `GoldenGoliath` only) | ported, merged into one entry with a `match` | C11 | fixed |
| F12 | `func_80800C78_baduo`, `func_80800CA8_baduo` | private `restart_with_display`, `refill_health_on_change` | ported | C14 | preferred |

`split_off` stands for four originals: each keeps a callable form for its spec (§6.8):
`split_off(…, SplitOff::Partner, …)` is `_17`; the adapter passes the variant per original.

## 6. The cut

- **File:** `party/duo.rs`.
- **F9 `_13` (about 80 lines):** `CAN_REJOIN` → `REJOINING` when Banjo may rejoin; in
  `REJOINING`, when the main player's top lock is 2, `rejoin(player)`: the partner removed,
  the pair's state `TOGETHER`, control and camera handed back, the state 0x69 or 0x6A by the
  yaw's offset to the partner (more than 90 degrees), the framework's message.
- **F11:** the four bodies share "spawn the partner beside, copy the camera, set the state";
  the shared part is the helper `spawn_split_partner`, O7 checked per arm (the clockwork arm
  adds the camera steps before the state; the golden goliath sets the yaw first).

## 7. Idioms

- C4: the partner of 0xA is the slot of 0xB and back; another transformation returns what the
  K&R call leaves (D): the port returns 0 as the original's register does; Q-4c1-9.

## 8. Names (N…)

N1 pair (Banjo and Kazooie), partner, split up / split off / rejoin, meeting point.

## 9. For the specification and the adapter

- The block as a 0x14-byte layout; `state` specials 0..5 and 0xFF.
- C11: the 1e6 band; C9: the 90-degree band of the yaw offset (89.9, 90, 90.1).
- Stubs in the order of the "Calls" column; the framework's message as an `ActorWorld` stub.

## 10. Considered and rejected

- An enum for `DuoState`: `_7` stores its argument as it comes (O2).
- Four trait methods for the split-offs: 4c fixed one method with `SplitOff`.

## 11. Open questions

Q-4c1-4 (names), Q-4c1-9 (C4). Group's list in `party_roster.md`.

## 12. Checks

- [x] All 25 functions read and listed once. [x] Stop points, wraps. [x] Bands named.
- [x] Declarations compile, with aliases on all 24 ported originals (`impl Duo`, `mod duo`). The
  entry points carry both `baduo_entrypoint_N` (the definition) and `_baduo_entrypoint_N` (the
  callers' form). `split_off` carries the four of F11. [ ] Not checked: 4b-3's names of the
  camera steps.
