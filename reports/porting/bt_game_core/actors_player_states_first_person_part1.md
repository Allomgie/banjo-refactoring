# Port report: `actors::player::states::first_person` (S5, part 1 of 2)

## Wave 4d unit s5/first_person, part 1 — the session and its states in `overlays/bs/firstp.c`

Worker w4, session W4_P04. Status: **56 of 56 functions of part 1 ported and verified** (4 specifications, 56 entries, all
0 mismatches), in
`crates/bt-game-core/src/actors/player/states/first_person.rs` (the root; part 2's declarations stay provisional there) and, for
the character-indexed tables, in `first_person/combat.rs`. The TU stays `in_progress`: `bs/firstp.c` is **not** ported after
part 1; part 2 (62 functions: the deaths, the drone, the rest and the ride, the held states) follows in a fresh worker.

### Functions: cases, traps, mismatches (oracle run w4-o0058, the last)

| Original | Rust item | Cases | Traps | Mismatches |
|---|---|---|---|---|
| `bsfirstp_entrypoint_8` | `heavy_fire_hook` | 1000 | 0 | 0 |
| `bsfirstp_entrypoint_9` | `fire_hook` | 1000 | 0 | 0 |
| `bsfirstp_entrypoint_11` | `frozen_hook` | 1000 | 0 | 0 |
| `bsfirstp_entrypoint_34` | `dash_hook` | 4000 | 0 | 0 |
| `bsfirstp_entrypoint_15` | `hurt_hook` | 1000 | 0 | 0 |
| `func_80803134_bsfirstp` | `heavy_fire_enter` | 1000 | 0 | 0 |
| `bsfirstp_entrypoint_35` | `idle_hook` | 4000 | 0 | 0 |
| `func_808031D0_bsfirstp` | `heavy_fire_exit` | 1000 | 0 | 0 |
| `func_80803204_bsfirstp` | `heavy_fire_update` | 1000 | 0 | 0 |
| `bsfirstp_entrypoint_36` | `walk_hook` | 4000 | 0 | 0 |
| `func_808032C0_bsfirstp` | `fire_enter` | 1000 | 0 | 0 |
| `func_80803320_bsfirstp` | `plain_exit` | 1000 | 0 | 0 |
| `func_80803340_bsfirstp` | `fire_update` | 1000 | 0 | 0 |
| `func_80808630_bsfirstp` | `dash_requested` | 4000 | 0 | 0 |
| `func_808036F0_bsfirstp` | `frozen_enter` | 1000 | 0 | 0 |
| `func_80803760_bsfirstp` | `refreeze` | 1000 | 0 | 0 |
| `func_80803784_bsfirstp` | `frozen_exit` | 1000 | 0 | 0 |
| `func_808037E4_bsfirstp` | `frozen_update` | 1000 | 0 | 0 |
| `func_80808678_bsfirstp` | `end_dash_blocked` | 4000 | 0 | 0 |
| `func_80803828_bsfirstp` | `frozen_interrupt` | 1000 | 0 | 0 |
| `func_80803E84_bsfirstp` | `hurt_enter` | 1000 | 0 | 0 |
| `func_80803F6C_bsfirstp` | `knockback_exit` | 1000 | 0 | 0 |
| `func_80803F94_bsfirstp` | `hurt_update` | 1000 | 0 | 0 |
| `func_808086B0_bsfirstp` | `set_dash_phase` | 4000 | 0 | 0 |
| `func_80808848_bsfirstp` | `dash_enter` | 4000 | 0 | 0 |
| `func_808088A4_bsfirstp` | `dash_exit` | 4000 | 0 | 0 |
| `bsfirstp_entrypoint_26` | `answer_first_person_interrupt` | 20000 | 0 | 0 |
| `func_808088D0_bsfirstp` | `dash_update` | 4000 | 0 | 0 |
| `func_80800000_bsfirstp` | `allocate_memory` | 1000 | 0 | 0 |
| `func_80800040_bsfirstp` | `free_memory` | 1000 | 0 | 0 |
| `func_808025C8_bsfirstp` | `FirstPersonTables::animation_pair` | 1000 | 0 | 0 |
| `func_80808A24_bsfirstp` | `idle_enter` | 4000 | 0 | 0 |
| `func_8080261C_bsfirstp` | `FirstPersonTables::animation_pair` | 1000 | 0 | 0 |
| `func_80802670_bsfirstp` | `FirstPersonTables::fire_animation` | 1000 | 0 | 0 |
| `bsfirstp_entrypoint_6` | `first_person_profile_values` | 1000 | 0 | 0 |
| `bsfirstp_entrypoint_7` | `first_person_aim_values` | 1000 | 0 | 0 |
| `func_80808A8C_bsfirstp` | `plain_exit` | 4000 | 0 | 0 |
| `func_80802BD8_bsfirstp` | `set_up_nothing` | 1000 | 0 | 0 |
| `func_80802BE0_bsfirstp` | `update_nothing` | 1000 | 0 | 0 |
| `func_80807AF8_bsfirstp` | `init_memory` | 1000 | 0 | 0 |
| `func_80807BB8_bsfirstp` | `enter_first_person_session` | 1000 | 0 | 0 |
| `func_80807C8C_bsfirstp` | `leave_first_person_session` | 1000 | 0 | 0 |
| `func_80807D48_bsfirstp` | `update_first_person_session` | 1000 | 0 | 0 |
| `func_80808AAC_bsfirstp` | `idle_update` | 4000 | 0 | 0 |
| `func_80807F5C_bsfirstp` | `enter_view_and_idle` | 1000 | 0 | 0 |
| `func_80808E78_bsfirstp` | `update_first_person_frame` | 1000 | 0 | 0 |
| `func_80808EF0_bsfirstp` | `call_out` | 1000 | 0 | 0 |
| `func_80808B24_bsfirstp` | `idle_next_state` | 4000 | 0 | 0 |
| `func_80809C90_bsfirstp` | `set_blaster_component` | 1000 | 0 | 0 |
| `func_80809CB4_bsfirstp` | `set_blaster_component` | 1000 | 0 | 0 |
| `bsfirstp_entrypoint_28` | `link_clockwork` | 1000 | 0 | 0 |
| `func_80809334_bsfirstp` | `walk_enter` | 4000 | 0 | 0 |
| `func_80809384_bsfirstp` | `plain_exit` | 4000 | 0 | 0 |
| `func_808093A4_bsfirstp` | `walk_update` | 4000 | 0 | 0 |
| `func_808094A4_bsfirstp` | `walk_forced_state` | 4000 | 0 | 0 |
| `func_808094F4_bsfirstp` | `state_from_walk_zone` | 4000 | 0 | 0 |

### Deviations from the plan

- **A narrow service trait of the states** (`FirstPersonStateServices`, bound `FirstPersonStatesBounds`) instead of the plan's
  `StateMachineWorld`: one method per callee the rest of the game answers (the interrupt's send, the egg's impact and hit mode,
  the sparkle, the clockwork's split, the slot's position, the match's character and status, the modes). New method
  `release_memory` (the original's `bastatemem_entrypoint_1`): the verification adapter frees the served block after the
  memory's last state is read, because the oracle compares freed blocks byte for byte; the session's end is one function.
- **The state ids and the interrupt codes are local constants** (`first_person::states`, `first_person::interrupts`): the
  plan's shared tables of ids are not on main.
- **The hooks are rows of four** (`StateHook`), one function per state with the plan's row names (`heavy_fire_hook`, ...);
  every row has a `fn_addr_eq` unit test (`the_hook_rows_hand_out_their_own_functions`) and pointer-swap mutants.
- **Combat's tables grew two kinds and the fire animations** (`AnimationPairKind::{Dash, HeavyFire}`, `animation_pairs` of five
  tables, `fire_animations`, `FirstPersonTables::fire_animation`): the dash's and the heavy fire's pairs and the character's
  fire animation are the same kind of per-character table as combat's. Edits in `combat.rs` (one line each): the two kinds and
  their table slots (so a pair is read by kind), `fire_animation` (the fire's animation per character, row from 1) and
  the tests of both. Edits in the combat adapter `actors_player_states_first_person_combat_rest.rs`: `pair_row_at` and the
  kinds 3 and 4 (the adapter reads the new pairs), `FIRE_ANIMATIONS` (the new table's words), `PAIRS` and `combat_tables`
  made `pub(crate)` (my adapter reuses them). The combat oracle test passed again on this tree (w4-o0050).
- **Shared adapter helper `vi_frames`** in `port_tests/src/actors_player_states_first_person_world.rs`: the frame counter
  (`func_800D8FEC`) is a stub of the specifications that list it and a state word (`D_8012C764`) of those that run it
  natively; the helper picks by the spec's stub list. Called by `AimServices::vi_frames` (aim adapter
  `actors_player_states_first_person_aim.rs`) and `FrameTime::vi_frames` (view model adapter
  `actors_player_states_first_person_viewmodel_rest.rs`); both neighbours' oracle tests passed after the edit (w4-o0048,
  w4-o0049). The helper has mutants (both branches and the word's index).
- **E6/E7 write their results through out words in the original's order** (third, then second); the port returns the tuple.
- **The memory's block is the state memory** (`StateMemory::FirstPerson`), as the plan's T5 says; the adapter keeps the held
  block of the case and writes a new block when the session makes one.

### C lookups

Decomp symbols and sizes and the call lists of the 56 functions (`scratch/closure.py`), the assembly of
`func_80808A24`, `func_80803134`, `func_80803E84` (the read of `+0x188` before the start), `func_80808E78` (the frame
counter `func_800D8FEC` runs natively) and the hook getters (`_bsfirstp_entrypoint_26` is the resident syscall stub's
address, passed as the interrupt slot of the row). No value of a ROM table is in the code, the tests, the specifications'
comments or this report: the tables are declared by symbol and size.

### Glitch candidates and narrowed domains

For each: which entry states are excluded and why; what the original does on the excluded path; whether a unit test pins the
Rust behaviour there.

- **G-5, the stale memory pointer** (`func_80808A24` idle enter, `func_80803134` heavy fire enter, `func_80803E84` hurt
  enter). The original reads `+0x188` before the session's start (`func_80807BB8`) and writes through that pointer after it.
  - *Idle enter:* nothing is excluded. Entered from the first person's class the start returns early and the pointer is the
    live block; entered from outside the class the original writes the cursor aim's -1 into the old block (NULL, or the freed
    block of an earlier session). The adapter reproduces the write into the held block (`STALE`); the port writes the new
    block's field. No unit test pins it (no unit-test world implements the states' services); the oracle sees the held
    block's final bytes.
  - *Heavy fire enter and hurt enter:* the specifications fix `func_8009E77C` to 1, so the domain is the entry **from a state
    of the first person's class**, where the start returns early and the stale pointer is the live one. Excluded: every
    entry from outside the class (whether the game ever enters these two states from outside it is not known). The original there stores through NULL or into freed memory (undefined);
    the port makes the new block first and stores into it. No unit test pins that path; the unit test
    `the_memory_is_the_sessions` (the memory accessors panic without a block) pins the port's side of the
    read before the start. DEVIATIONS rows in `deviations.md`.
- **Character 0 and characters above 5** (the fire animation, the animation pairs, the reaction rows, the profile): the
  tables have five or six rows indexed by the character byte; the specifications draw characters 1 to 5. The original reads
  outside the table; the port panics with a message naming the table. Pinned by the unit tests
  `character_zero_has_no_fire_animation`, `character_six_has_no_fire_animation` (fire animation), `character_zero_has_no_pair` and `character_six_has_no_pair` (the pair table) and the profile table's test (`outside the profile table`).
- **Arcsine and arccosine arguments outside -1 to 1** (the movement's braking arcs, reached through the walk, the idle and the
  frame): the original indexes its table past its end (an address error or a float trap); the port panics ("the arcsine
  argument is outside the index table, which the original reads past"). The specifications narrow the domains that reach them
  to the values the callers produce: the pitch and yaw rates -20 to 20 (the aim's own domain was -100 to 100), the edge push
  -1 to 1, the cursor blend 0 to 1 (and the idle script's index 0 to 1, the rows of its script). Excluded: values the update's clamps never leave
  (the update clamps the push to -1 to 1 and the blend to 0 to 1 each frame); the original there reads past the table.
  No unit test of this unit pins it (the arcs' panics belong to the movement unit).
- **Slot 0**: the adapter's roster has one player in slot 0.
- **B-10**: every state function carries the `b10` text; one row in `deviations_sec5.md`.

### Mutation rounds

`scripts/mutants.toml`: 560 mutants (555 generated by `scratch/gen_mutants.py`, frozen after the first round; `m0555` to `m0559` appended): operators, literals,
constants of the families, negations, deleted and swapped statements of the 48 functions with bodies, pointer swaps of the
seven hook rows, the combat edits (the fire animation's row, the pair table's row and kind, the table's size), the empty
bodies (a panic), the `vi_frames` helper (both branches, the word and the word's index), and the adapter's hook tables
and stub routing. Every function of part 1 has at least one mutant.

Rounds on trees that differ by the specifications' domains and the test's directed cases: round 1 (w4-0001 to w4-0007) showed
gaps in the domains; round 2 (w4-0008 to w4-0013) and the follow-ups (w4-0014, w4-0021) are the basis of the list below; the
final round is in the message to the coordinator (the report is hashed and cannot hold its own tickets).

Specification and test changes the survivors caused: the freeze marker is drawn 0 to 3 (the exit's and the thaw's marker
paths); the reaction entry (`func_80802A40`) is on or off by chance in every row (the fallback voice of the hurt); the stick
values (`bastick_getX`, `bastick_getY`) are drawn at random (the test's `stick` helper also serves them, a quarter of them 0);
cases 1000 (session, fire), 4000 for the dash and walk, 20000 for the interrupt (its dash-blocked branch needs two special
values at once); `layouts = ["Memory"]` on the heap so the new block is compared; **directed cases** in the test's `populate`
(`directed`): a third of the draws of `set_dash_phase` set the throttle to 0 or to a tiny positive value, and a third of the
draws of `idle_next_state` and `state_from_walk_zone` stand still (both targets exactly 0, the relative speed under, near and
over the thresholds), which reaches the walk zone's 0 result.

Survivors after these changes (88 in round 2; 85 are marked `expect = "equivalent"` with a reason in the job file; the walk zone's
`m0422`, `m0453`, `m0455` are caught by the directed cases in w4-0021):

- **Adjacent statements swapped (75 mutants, and the four compiling copies below):** accepted as a group. They ran and survived,
  and the oracle compares the call log (every logged call's order and arguments) and the bytes of every object; both statements
  write disjoint state, so the swap changes neither. In `heavy_fire_enter` and `hurt_enter` the session's start is a no-op in
  the domain (G-5), which makes the swaps around it equivalent too.
- **`m0042`, `m0052`, `m0055`:** stores of the value the freshly made block already holds (control scheme 0; the fire state
  4 and then 0; the view model's cleared motion): the oracle's block is zero there; the original's allocator is assumed to
  hand out zeroed memory too [A].
- **`m0051`, `m0100`:** deletions of the empty set-up and update bodies (`func_80802BD8`, `func_80802BE0`).
- **`m0393`:** the idle enter's -1 or -2: both differ from the cursor modes, and the apply on the next line stores the real mode.
- **`m0324`, `m0325` (the dash's phase 3 clamp, `< 0.0`):** the walk's target speed is the sign function of the throttle times
  positive factors: exactly 0.0 at throttle 0, where the branch stores 0.0 and changes no bit (`<=` is the same), and at least a
  whole unit in magnitude at any other throttle (no draw came below 1 in 1587 phase-3 cases with throttles down to 0.0001, and
  the directed cases add throttle 0): no speed in (0, 0.125) is reachable, so `< 0.125` acts as `< 0.0`. Equivalent in
  value; negative zero does not arise from the product [A].
- **Compiling copies of the five `build-error` mutants** (`m0007`, `m0031`, `m0060`, `m0298`, `m0346` do not compile, a swap or a
  deletion that holds the world's borrow twice or leaves a block unbalanced; the originals stay in the job file and are not run
  in the final round): `m0555` (the third profile word replaced by 0.0, caught), `m0556` to `m0559` (the same swaps written so
  that they compile; equivalent like the other swaps).
- **`timeout`:** `m0531` (`vi_frames` never reads the stub: the aim and view model tests loop): caught as a loop.

### Declarations added or missing

Added: `FirstPersonStateServices`, `FirstPersonStatesBounds`, `EggImpact`, the `states` and `interrupts` constants, the
animation kinds `Dash` and `HeavyFire` of combat, the table `FirstPersonTables::fire_animation`, the fire animations table.
Missing: nothing for part 1; part 2's declarations remain provisional in the root.

### Deferred entries closed

None; none opened.

### Names across groups

`EggImpact` is unique in the catalogue (grep of `mapping/types.toml`); `FirstPersonStateServices` and
`FirstPersonStatesBounds` are traits (not catalogue entries).

### Helpers (new `port_tests/src` modules without `pub const SPEC`)

None. `actors_player_states_first_person_states` has `SPECS` (four specifications) and `candidate`; it reuses combat's
`combat_tables_of` and the world helper `actors_player_states_first_person_world`.

### Files and fragments

Port: `first_person.rs`, `first_person/combat.rs`, four specifications `first_person_{session,dash_walk,fire,interrupt}.toml`.
Runner: `port_tests/src/actors_player_states_first_person_states.rs` (new adapter), `.../tests/actors_player_states_first_person_states.rs`
(new oracle test and the hook test), `.../src/actors_player_states_first_person_world.rs` (the `vi_frames` helper),
`.../src/actors_player_states_first_person_aim.rs` and `.../viewmodel_rest.rs` (the helper's call),
`.../src/actors_player_states_first_person_combat_rest.rs` (the new pairs and the fire animations), `lib.rs` (`pub mod`). Fragments
in `integration/`: `mapping.toml`, `types.toml`, `lib_rs.txt`, `deviations.md`, `deviations_sec5.md`.

### Gate and oracle runs

Oracle runs for this unit: w4-o0030 to w4-o0058 (some cancelled after a set-up error: the missing allow entries, the
frame counter, the cursor presets' ROM words, the arcsine domains, the stub order); the last passed 56 entries, 0 mismatches,
0 traps (w4-o0058). The neighbours' tests after the shared edits: aim w4-o0048, view model w4-o0049, combat w4-o0050 (all ok).
The gate and the final mutation tickets are in the messages to the coordinator.
