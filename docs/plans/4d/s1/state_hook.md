# Plan: `player::states::state_hook` (the getter column of `D_80117F30`, `core2/1E76360.c`; decomp `dd255b2`)

Group questions and shared types: `drone.md` §0. Declarations: `workers/p4d/s1/src/state_hook.rs`
(S1's 35 arms; the scratch crate holds no other group's getters).

## 1. Summary

The state table `D_80117F30` (401 rows of 12 bytes: 400 states and a terminator) gives each
state a class, traits and a getter; the getter, called with a script number, hands out the
state's exit, enter, update or interrupt hook. 4c-3 ports the table's accessors
(`func_8009CAAC` and its three siblings, `StateTableWorld::state_hook`) and the class and
traits columns (`StateRow`, 4c T8). The getter column holds function pointers into the
overlays and cannot be read from the ROM; 4d §4.1 makes it code: one function,
`player::states::state_hook`, a `match` with one arm per row that has a getter (391), each
calling the family's ported getter. This unit plans that function, its bound, how it grows
while the families are ported, the ten rows without a getter, and the state names S1 proposes
for its 35 rows. It ports no function of the mapping: `core2/1E76360.c` is 4c-3's
(`player::state_machine`).

## 2. Contract (C …)

| Id | Original (callers) | Reads / writes | Calls (in order) | Stop | Raw | Wraps | Domain | Adapter | Not obs. |
|---|---|---|---|---|---|---|---|---|---|
| C1 | the row's getter pointer at +0x08, called by `func_8009CAAC`, `CAF8`, `CB44`, `CB90` (4c-3 C11) with the script 0 to 3 | – | the row's getter with the script, exactly once; its answer unchanged | none | – | none | a state id 0 to 0x18F and the terminator's 0xFFFF; the four scripts | the getter as a callback stub (I19): the specification observes the call and its script | the row's place in the table (the original walks the table; the `match` does not) |
| C2 | the ten rows without a getter (§2 below) | – | none: `None` (the accessor's NULL) | none | – | none | – | – | – |
| C3 | any id the table lacks | – | none: `None` | none | – | none | – | – | how the original's walk ends (4c-3 C11: the terminator's id) |

## 2b. The ten rows without a getter (brief: "say for each whether a 4c group plan found it a home")

| Row | Id | 4c home | Arm |
|---|---|---|---|
| 0 | 0 | `PlayerStateId::NONE` (4c T4): "no state"; `set_state` ignores it (4c-3 `machine.md` C1) | none |
| 11 | 0x0B | none found in any 4c or 4d plan | none |
| 82 | 0x52 | none found | none |
| 90 | 0x5A | `PlayerStateId::REMOVED` (4c-3 `machine.md` T4): 4c-2's `free_player` forces it (`lifecycle.md` C2); S2's talon trot and split-up test the next state against it. A name and a setter, still no getter: the exit of the state before runs, no enter | none |
| 211 to 213 | 0xD3, 0xD4, 0xD5 | none found | none |
| 226, 227 | 0xE2, 0xE3 | none found | none |
| 400 | 0xFFFF | the terminator: 4c-3's walk ends there (`StateRow`'s end, 4c-3's) | none |

No 4c group found a getter for any of them, so `state_hook` gets no arm beyond the 391 (4d §3.5).
A search of the decomp's C files for a `set_state` with any of 0x0B, 0x52, 0xD3 to 0xD5, 0xE2,
0xE3 as a literal found none in the game's sources (the only hits are copies of another game's
sources in the pipeline's reference data): they are unused ids.
The empty rows have class 0 and traits 0; 4c-3 reads those columns from the table as for any
row.

## 3. State

| Original | Kind | Rust |
|---|---|---|
| `D_80117F30`, the getter word (+0x08) of each row | initialised data: function pointers into the overlays | code: the `match` (4d §4.1, 4c §6.1); the class (+0x02) and traits (+0x04) columns stay 4c-3's `StateRow` |
| – | – | no state of its own |

## 4. Types

```rust
/// The bundle of every family's bundle (4d §4.1); named nowhere else. Blanket over W.
pub trait AllStateBounds: StandBounds + WalkBounds + JumpBounds + DieBounds + ChokeDieBounds
    + CrashOutBounds + RestBounds + LedgeBounds + ClimbBounds   // S1 (scratch: `S1StateBounds`)
    + /* S2 to S5, T1 to T3: their bundles */ {}
pub fn state_hook<W: AllStateBounds>(state: PlayerStateId, script: StateScript) -> Option<StateHook<W>>;
```

The drone's `DroneModesBounds` is not in the bundle: the drone's modes are no rows (4d §4.1);
the pair's drone state 0x98 reaches them through `PlayerStatesWorld::drone_*` (`stand.md`).
4c's own states (any getter a 4c module holds) would add 4c's bundles; there are none (§2b).

## 5. Functions (F …)

| Id | Original(s) | Rust item | Kind | C | f/p |
|---|---|---|---|---|---|
| F1 | the getter column of `D_80117F30` (data, no function) | `state_hook` | new (4d §4.1 case 4) | C1 to C3 | fixed (signature, 4d §4.1), preferred (arm form) |

No function of the mapping is planned here; none merged, split, deferred or dropped.

### 5.1 The arms and how the function grows

- **Form.** `match state { STAND => stand::stand_hook::<W>(script), …, _ => None }`: one
  arm per row with a getter, the id a named constant of 4c-3's `PlayerStateId` block, the
  call the family's getter as its module declares it. The arms stand in the table's order (by
  id); a family's rows are scattered over the table (S1: 35 rows from 0x01 to 0x18F), so
  the order is the table's, not the families'. No arm groups ids (`A | B =>`): every row names
  its own getter, even where two rows share one (none of S1's do).
- **The ids are constants.** A `match` needs a pattern per row: every one of the 391 states
  gets a name in 4c-3's block (R-bit; O2). Each state group proposes its rows' names (S1's in
  §8 below, S2's in its `talon_trot.md` N2 and units, S3's Q-4dS3-3, S4's `kazooie.md` §8,
  S5's and T1 to T3's in their plans); 4c-3's existing names are kept. A row nobody names
  is a finding against that group, not a literal arm (Q-4dS1-13).
- **Growing (4d §3.4).** The file `player/states/state_hook.rs` exists from the first family
  ported. Each family's porter adds its arms (and its bundle to `AllStateBounds`) in the
  same unit that ports the getters, at the rows' places in the table's order; the rest of
  the match answers `None` through `_`. The concrete `World`'s `StateTableWorld::state_hook`
  forwards to `player::states::state_hook` from the start, so the game runs the ported
  families and a state not yet ported has no hooks (the oracle of the machine's own tests
  stubs the getter anyway, I19). Parallel porters touch different lines; the coordinator
  merges.
- **Written (S1's last unit, after every getter exists).** The porter of this unit checks
  the finished `match` against the table: 391 arms, one per row with a getter, each arm's
  getter the one `core2/1E76360.c` names for the row (by `#[doc(alias)]` of the getter), the
  ten rows of §2b absent, and `AllStateBounds` the bundle of all bundles. A script lists the
  rows from the table (`states.py rows`) and the arms from the source and compares them; the
  result is the unit's check, not a file of the port.

## 6. The cut

One file `player/states/state_hook.rs`: `AllStateBounds` and `state_hook` (about 400 lines,
one `match`; the length is the table's, 4d §4.1, and not split: a split by id range would
hide the order). The state names live in 4c-3's `PlayerStateId` block, not here.

## 7. Idioms

- `TURN => turn::turn_hook::<W>(script)`: the getter is generic, the turbofish names `W`.
- `_ => None` last, with a comment that names the ten rows of §2b.
- No `HashMap`, no table of function pointers: the arms are the table (4d §10).

## 8. Names (N …): the names S1 proposes for its 35 rows (to 4c-3's block)

| Id | Name | Getter | Plan |
|---|---|---|---|
| 0x01 | `STAND` | `stand::stand_hook` | `stand.md` |
| 0x02 | `WALK` | `walk::walk_hook` | `walk.md` |
| 0x03 | `WALK_FAST` | `walk::walk_fast_hook` | `walk.md` |
| 0x04 | `RUN` | `walk::run_hook` | `walk.md` |
| 0x05 | `JUMP` (4c-3's) | `jump::jump_hook` | `jump.md` |
| 0x0C | `TURN` | `turn::turn_hook` | `stand.md` |
| 0x0E | `OW` | `ow::ow_hook` | `jump.md` |
| 0x1F | `CREEP` | `walk::creep_hook` | `walk.md` |
| 0x20 | `LANDING` (S2 uses it) | `stand::landing_hook` | `stand.md` |
| 0x2F | `FALL` (S2 uses it) | `jump::fall_hook` | `jump.md` |
| 0x31 | `TWIRL` (4c-3's) | `twirl::twirl_hook` | `stand.md` |
| 0x3D | `TUMBLE` | `jump::tumble_hook` | `jump.md` |
| 0x3F | `DROP` | `jump::drop_hook` | `jump.md` |
| 0x41 | `DIE_KNOCKED` | `die::die_knocked_hook` | `die.md` (Q-4dS1-5) |
| 0x4F | `CLIMB` (4c-3's; the climb's idle) | `climb::climb_idle_hook` | `climb.md` |
| 0x50 | `CLIMB_MOVE` | `climb::climb_move_hook` | `climb.md` |
| 0x51 | `FORCED_JUMP` | `jump::forced_jump_hook` | `jump.md` |
| 0x56 | `REBOUND` (4c-3's) | `rebound::rebound_hook` | `jump.md` |
| 0x72 | `SPLAT` | `splat::splat_hook` | `jump.md` |
| 0x73 | `REST_LOCKED` (4c-3's) | `rest::rest_locked_hook` | `rest.md` |
| 0x74 | `REST_LISTENING` (4c-3's) | `rest::rest_listening_hook` | `rest.md` |
| 0x75 | `REST_WAITING` (4c-3's) | `rest::rest_waiting_hook` | `rest.md` |
| 0x7A | `WALK_STICKY` | `walk::walk_sticky_hook` | `walk.md` |
| 0x98 | `DRONE` (the pair's drone state; the trait `DRONE` 0x8 is 4c-3's `StateTraits`, another type) | `stand::stand_drone_hook` | `stand.md` |
| 0x9E | `CLIMB_LOCKED` | `climb::climb_locked_hook` | `climb.md` |
| 0xA6 | `LEDGE_HANG` | `ledge_hang::ledge_hang_hook` | `ledge_hang.md` |
| 0xA7 | `LEDGE_SHIMMY` | `ledge_hang::shimmy_hook` | `ledge_hang.md` |
| 0xA8 | `LEDGE_GRAB` | `ledge_hang::ledge_grab_hook` | `ledge_hang.md` |
| 0xA9 | `LEDGE_ATTACK` | `ledge_hang::ledge_attack_hook` | `ledge_hang.md` |
| 0xAA | `LEDGE_PULL_UP` | `ledge_hang::pull_up_hook` | `ledge_hang.md` |
| 0x102 | `DIE_LANDING` | `die::die_landing_hook` | `die.md` (Q-4dS1-5) |
| 0x103 | `DIE_FALLING` | `die::die_falling_hook` | `die.md` (Q-4dS1-5) |
| 0x11F | `CRASH_OUT` (4c-3's) | `crash_out::crash_out_hook` | `die.md` |
| 0x120 | `CHOKE_DIE` (4c-3's) | `choke_die::choke_die_hook` | `die.md` |
| 0x18F | `LEDGE_REST` | `ledge_hang::ledge_rest_hook` | `ledge_hang.md` |

The units' prose names map to these: climb idle = `CLIMB`; grab, hang, shimmy, pull up,
ledge attack, ledge rest = `LEDGE_*`; creep, walk, fast walk, run, sticky walk; the jump's
five. Getter names are `<state>_hook` throughout (Q-4d-3 (a)).

## 9. For the specification and the adapter

- Per row (4d §9): the state's id and each of the four scripts in; the family's getter as a
  callback stub (I19), the answer passed through. The 391 rows and the ten without a getter
  (`None`, no call); one id the table lacks (0x190) and a negative one.
- The rows' ids and getters come from the table in the ROM image (R-1.10), not from the
  specification's text: the specification reads the getter word of each row and maps it to
  the Rust getter by symbol (Q-4d-3: the runner hands out a symbol's address). With the
  runner's step I21 (P1-01) a getter's result is a `fn` word: the hooks it hands out are the
  file's `fn` symbols (`one_of`, overlay-qualified where the further overlays of I20 are
  loaded), both sides compare them by name (`harness::fn_ref` / `fn_name`), never by address.
- Until the unit is written, the families' getters are tested by their own getter cases.

## 10. Considered and rejected

- A table `[Option<fn(StateScript) -> Option<StateHook<W>>>; 401]`: a generic `static`
  over `W` is not possible, a `const fn` table is the `match` again in a worse form (4d §10).
- Arms with literal ids (`PlayerStateId(0x41) =>`): against O2; the names are wanted anyway
  for the `set_state` calls.
- A `match` per group (`s1_state_hook`, … chained by `or_else`): it hides the table's order
  and adds a fall-through the original lacks.
- Splitting by id range to keep the function short: the table is one; the length is data.
- The getters merged into `state_hook` (each arm naming the state's hooks, the 391 aliases on
  `state_hook`), the fallback for Q-4d-3 (b): void, Q-4d-3 is (a) and runner I21 exists (P1-01).

## 11. Open questions

- **Q-4dS1-13 (to 4c-3 and every state group; against 4d §4.1): every row needs a name.**
  The `match` needs one constant per row with a getter; today 4c-3's block names about 35
  states and the groups propose their own in their plans. Options: (a) each group's names go
  into 4c-3's block with its first unit (as R-bit already says for a state "another group
  names by a literal"), and this unit's check finds the rows still unnamed; (b) `state_hook`
  uses literal ids for the rows nobody names, with a comment. Recommended (a); assumed (a).
  **Settled (2026-11-18, P3-03):** (a); each group's names go into 4c-3's block with its first
  unit (T2's 37 with its U1, U3 and U5), P1-04 applies the rule to every group, and this unit's
  check finds the rows still unnamed.
- **Q-4dS1-5** (the three deaths' names) and the names of §8 are proposals to 4c-3.
  **Answered (2026-11-18, P1-04):** accepted as provisional (P), into 4c-3's block with S1's
  first ported unit.
- **Depends on Q-4d-3 (interface §11), not a new question; settled.** The getters are ported
  functions, `state_hook` calls them, the adapter compares them by symbol: §E accepted Q-4d-3
  (a), and the runner's step I21 (P1-01) hands a function out as a `fn` word (§9).

## 12. Checks

Brief §10 ticked as far as the unit has content: the getter column read from
`core2/1E76360.c` through `states.py rows` (401 rows, 391 with a getter, ten without); the
ten rows checked against 4c-3 `machine.md`, 4c-2 `lifecycle.md` and every 4c and 4d plan by
search; the form checked against the interface's §1, §10 (a registry of getters, a
`StateHooks<W>` value and a typed scratch are rejected there, and are not used here) and §11
(Q-4d-3 (a), settled by §E and runner I21); S1's 35 arms compile (`src/state_hook.rs`, `cargo check`); O2 cited. Not checked:
the other groups' 356 arms (their getters are not in the scratch crate) and whether every
other group names all its rows (Q-4dS1-13).
