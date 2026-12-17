# Port report: `actors::player::states::first_person` (S5, part 2 of 2)

## Wave 4d unit s5/first_person, part 2 — the deaths, the drone, the rest and the ride, the held states in `overlays/bs/firstp.c`

Worker w3, session W4_P03. Status: **62 of 62 functions of part 2 ported and verified** (4 specifications, 62 entries, all
0 mismatches, 0 traps), in `crates/bt-game-core/src/actors/player/states/first_person.rs` (section "part 2: the other
states"). With this unit **every original of `overlays/bs/firstp.c` has an alias: the TU is `ported`** (fragment
`integration/mapping.toml`).

### Functions: cases, traps, mismatches (oracle run w3-o0006, the last)

| Original | Rust item | Cases | Traps | Mismatches |
|---|---|---|---|---|
| `bsfirstp_entrypoint_16` | `die_hook` | 1000 | 0 | 0 |
| `bsfirstp_entrypoint_23` | `drone_hook` | 1000 | 0 | 0 |
| `bsfirstp_entrypoint_17` | `die_heavy_hook` | 1000 | 0 | 0 |
| `bsfirstp_entrypoint_24` | `drone_lowered_hook` | 1000 | 0 | 0 |
| `func_808041D0_bsfirstp` | `die_enter` | 1000 | 0 | 0 |
| `func_80804210_bsfirstp` | `knockback_exit` | 1000 | 0 | 0 |
| `func_80804238_bsfirstp` | `die_update` | 1000 | 0 | 0 |
| `func_8080432C_bsfirstp` | `die_heavy_enter` | 1000 | 0 | 0 |
| `func_8080436C_bsfirstp` | `knockback_exit` | 1000 | 0 | 0 |
| `func_80804394_bsfirstp` | `die_heavy_update` | 1000 | 0 | 0 |
| `func_808058F0_bsfirstp` | `dying_interrupt` | 1000 | 0 | 0 |
| `bsfirstp_entrypoint_18` | `raise_from_actor` | 1000 | 0 | 0 |
| `func_80804A34_bsfirstp` | `hold_nothing` | 1000 | 0 | 0 |
| `func_80804A3C_bsfirstp` | `announce_raised` | 1000 | 0 | 0 |
| `func_80804A64_bsfirstp` | `raise_interrupt` | 1000 | 0 | 0 |
| `bsfirstp_entrypoint_19` | `raise_hook` | 1000 | 0 | 0 |
| `func_80804B10_bsfirstp` | `raise_enter` | 1000 | 0 | 0 |
| `func_80804B84_bsfirstp` | `plain_exit` | 1000 | 0 | 0 |
| `func_80804BA4_bsfirstp` | `raise_update` | 1000 | 0 | 0 |
| `bsfirstp_entrypoint_20` | `raised_hook` | 1000 | 0 | 0 |
| `func_80804D18_bsfirstp` | `raised_enter` | 1000 | 0 | 0 |
| `func_80804D80_bsfirstp` | `plain_exit` | 1000 | 0 | 0 |
| `func_80804DA0_bsfirstp` | `raised_update` | 1000 | 0 | 0 |
| `bsfirstp_entrypoint_21` | `begin_hook` | 1000 | 0 | 0 |
| `func_80804E1C_bsfirstp` | `begin_enter` | 1000 | 0 | 0 |
| `func_80804EB4_bsfirstp` | `plain_exit` | 1000 | 0 | 0 |
| `func_80804ED4_bsfirstp` | `begin_update` | 1000 | 0 | 0 |
| `bsfirstp_entrypoint_22` | `lower_hook` | 1000 | 0 | 0 |
| `func_80805058_bsfirstp` | `drone_enter` | 1000 | 0 | 0 |
| `func_80804F28_bsfirstp` | `lower_enter` | 1000 | 0 | 0 |
| `func_80804FB4_bsfirstp` | `plain_exit` | 1000 | 0 | 0 |
| `func_80804FD4_bsfirstp` | `lower_update` | 1000 | 0 | 0 |
| `bsfirstp_entrypoint_32` | `rest_hook` | 1000 | 0 | 0 |
| `bsfirstp_entrypoint_33` | `locked_hook` | 1000 | 0 | 0 |
| `func_808072C8_bsfirstp` | `show_view_model_unless_cutscene` | 1000 | 0 | 0 |
| `func_808050B0_bsfirstp` | `drone_exit` | 1000 | 0 | 0 |
| `func_808050D8_bsfirstp` | `drone_update` | 1000 | 0 | 0 |
| `func_80807328_bsfirstp` | `update_rest_view` | 1000 | 0 | 0 |
| `func_80807394_bsfirstp` | `rest_interrupt` | 1000 | 0 | 0 |
| `func_808074D0_bsfirstp` | `rest_exit` | 1000 | 0 | 0 |
| `func_8080511C_bsfirstp` | `drone_lowered_enter` | 1000 | 0 | 0 |
| `func_80807504_bsfirstp` | `rest_enter` | 1000 | 0 | 0 |
| `func_8080519C_bsfirstp` | `drone_exit` | 1000 | 0 | 0 |
| `func_808051C4_bsfirstp` | `drone_update` | 1000 | 0 | 0 |
| `bsfirstp_entrypoint_29` | `clockwork_wait_hook` | 1000 | 0 | 0 |
| `func_80806C58_bsfirstp` | `clockwork_wait_enter` | 1000 | 0 | 0 |
| `func_80806CC0_bsfirstp` | `clockwork_wait_exit` | 1000 | 0 | 0 |
| `func_80806D64_bsfirstp` | `clockwork_wait_update` | 1000 | 0 | 0 |
| `func_80806D90_bsfirstp` | `clockwork_wait_interrupt` | 1000 | 0 | 0 |
| `bsfirstp_entrypoint_30` | `clockwork_hook` | 1000 | 0 | 0 |
| `bsfirstp_entrypoint_31` | `detonate_hook` | 1000 | 0 | 0 |
| `func_8080762C_bsfirstp` | `rest_update` | 1000 | 0 | 0 |
| `func_808077AC_bsfirstp` | `locked_exit` | 1000 | 0 | 0 |
| `func_80806E0C_bsfirstp` | `clockwork_enter` | 1000 | 0 | 0 |
| `func_808077E0_bsfirstp` | `locked_enter` | 1000 | 0 | 0 |
| `func_80806E9C_bsfirstp` | `clockwork_exit` | 1000 | 0 | 0 |
| `func_80806EC4_bsfirstp` | `clockwork_update` | 1000 | 0 | 0 |
| `func_80807024_bsfirstp` | `clockwork_interrupt` | 1000 | 0 | 0 |
| `func_80807864_bsfirstp` | `locked_update` | 1000 | 0 | 0 |
| `func_808071D8_bsfirstp` | `detonate_exit` | 1000 | 0 | 0 |
| `func_80807208_bsfirstp` | `detonate_enter` | 1000 | 0 | 0 |
| `func_80807264_bsfirstp` | `detonate_update` | 1000 | 0 | 0 |

### Deviations from the plan

- **A second narrow trait `FirstPersonRestServices`** (bound `FirstPersonRestBounds`, a blanket bundle over part 1's
  `FirstPersonStatesBounds`) with one method per callee the rest of the game answers (voices and sounds, the death trigger,
  the broadcast, the cutscene tests, the held display, the drone's and the rest's sessions, the clockwork's session and
  fuse accessors, the owner's ammo).
- **Q2 fallback used.** The plan called T2's clockwork functions directly. The oracle harness gives the loaded overlay's
  trampolines priority over stubs, so `_bababykaz_*`/`_bsbabykaz_*` cannot be stubbed while their overlay is loaded; the
  specifications therefore do not load that overlay and the fuse accessors (`clockwork_seconds_left`, `clockwork_detonation`,
  `clockwork_launcher`, `request_clockwork_detonation`, `stop_clockwork_fuse_music`) and the session calls are service
  methods. T2's own specification covers the fuse itself.
- **The clockwork interrupt's owner operations** (item ammo, unlimited ammo) are the services `give_owner_item_ammo` and
  `give_owner_unlimited_ammo` (the original reaches the owner's block through the player table).
- **The dying interrupt resets the view through `ViewModelServices::reset_view`** (`func_80807D70` is a stub in the
  specifications), not the native reset.
- **Q3:** the clockwork's functions run at character 0 (the clockwork Kazooie); all others draw characters 1 to 5. Row in
  `deviations.md`.
- **Q4:** detonate's interrupt slot is `None` (the original's row has no interrupt handler).
- **Q6:** the message numbers are local constants.
- **Q7:** not needed; the whole test file runs in about 60 s.

### Coordinator's follow-ups (agreed)

- **Follow-up name:** "ClockworkBounds seam: first_person's five clockwork methods -> direct calls once a narrower clockwork
  bound exists". The five methods of `FirstPersonRestServices` are `clockwork_seconds_left`, `clockwork_detonation`,
  `clockwork_launcher`, `request_clockwork_detonation` and `stop_clockwork_fuse_music`; each doc names its original.
- **Character 0 in the clockwork specs** is a domain value (`first_person_drone_clockwork.toml`: 0 to 5 for the seven
  clockwork functions). At character 0 the clockwork's path reads the **six-row** tables (profile, view data and the walk's
  per-character tables) and never reaches the **five-row** tables (animation pairs, fire animation, model tables). The
  oracle shows no trap and no read outside an object for the walk tables at 0.
- **Part-1 spec headers:** not touched; their "character 1 to 5" remarks stay as they are (they describe part 1's functions,
  which do not run at 0).

### C lookups

Decomp symbols, sizes and call lists of the 62 functions (`scratch/closure_p2.json`), the assembly of the enters that read
`+0x188` before the session's start (`func_80807504`, `func_808077E0`) and of the clockwork's frame. No ROM value is in the
code, the tests, the specifications' comments or this report.

### Glitch candidates and narrowed domains

- **Character 0** (G-2): the clockwork's seven functions (`func_80806E0C`, `E9C`, `EC4`, `80807024`, `808071D8`, `80807208`,
  `80807264`) are the only ones at character 0; the others draw 1 to 5 because the tables they read have no row for 0 and the
  port panics there ("first_person: character N is outside ..."). The oracle's `keep_character` remaps the draw. Row in
  `deviations.md`.
- **The stale block** (`func_80807504` rest enter, `func_808077E0` locked enter): the original writes the movement mode and
  the cursor park into the player's block from before the session's start; the port writes the new block. The adapter
  patches the old block (`STALE`). No unit test pins it (no test world implements the services). Row in `deviations.md`.
- **Death animation pairs** (`func_808041D0`, `func_8080432C`): five rows indexed from one; characters 1 to 5 drawn. Row in
  `deviations.md`.
- **The view model's switch at character 0** (drone lowered, clockwork wait): unreachable (those states belong to players
  of characters 1 to 5). Row in `deviations.md`.
- **The clockwork fuse accessors are stubs here:** the float-trap path of T2 is not reproduced in this unit's oracle.
- **B-10:** one row in `deviations_sec5.md`.

### Deferred entries closed

None; none opened.

### Declarations added or missing

Added: the trait `FirstPersonRestServices`, `FirstPersonRestBounds`, the local constants of part 2. No type of the
catalogue is new (no `types.toml` fragment). Missing: nothing.

### Part-1 edits (Q5)

State constants `RAISED` 0xCB, `DRONE` 0xCD, `DRONE_LOWERED` 0xCE, `REST` 0xCF, `LOCKED` 0xD0, `CLOCKWORK` 0x139, `DETONATE`
0xA1; interrupt constants `HIT_1F` 0x1F, `VIEW_DIALOG` 0x64, `AMMO_PICKUP` 0x7D, `REVIVE` 0x83, `CLOCKWORK_LAUNCH` 0x8E;
`#[doc(alias)]` added on `plain_exit` (`func_80804B84`, `D80`, `EB4`, `FB4`) and on `knockback_exit` (`func_80804210`,
`func_8080436C`); the adapter helpers of `actors_player_states_first_person_states.rs` (`Loaded`, `load_player`,
`store_player`, `RELEASE`, `STALE`, `locals`, `states_call`) made `pub(crate)`.

### Helpers (new `port_tests/src` modules without `pub const SPEC`)

None. `actors_player_states_first_person_part2` has `SPEC`, `SPEC_RAISE`, `SPEC_DRONE_CLOCKWORK`, `SPEC_REST`, `SPECS` and
`candidate`.

### Files and fragments

Port: `first_person.rs`; specifications `first_person_{die,raise,drone_clockwork,rest}.toml`. Runner:
`port_tests/src/actors_player_states_first_person_part2.rs`, `.../tests/actors_player_states_first_person_part2.rs` (four
oracle tests and `the_hook_rows_hand_out_their_own_functions`), `lib.rs` (`pub mod`). Fragments in `integration/`:
`mapping.toml`, `lib_rs.txt`, `deviations.md`, `deviations_sec5.md`.

### Mutation

`scripts/mutants.toml`: 575 mutants (`p2-0000` to `p2-0574`; 496 in `first_person.rs` plus 16 compiling copies, 63 in the
adapter): operators, literals, conditions, deleted calls, constants, the hook rows' pointer swaps (with the `fn_addr_eq`
unit test), hand mutants for `plain_exit`, `knockback_exit`, `hold_nothing`, and the adapter's routing and hook tables. Every
function of part 2 has at least one mutant.

**Compiling copies** `p2-0559` to `p2-0574` of the 16 mutants that did not compile (`p2-0016`, `0017`, `0175`, `0200`, `0206`,
`0213`, `0239`, `0242`, `0277`, `0323`, `0327`, `0355`, `0357`, `0361`, `0373`, `0419`; the originals stay in the job file):
the whole statement removed (`0200`, `0239`, `0242`, `0277`, `0323`, `0327`, `0355`, `0357`, `0361`, `0373`, `0419`), the
death's animation pair replaced by the default value (`0206`, `0213`), the pattern `0 | 2` changed to `0 | 5` (`0175`), and
for the two trait-bound lines (`0016`, `0017`) the bound repeated, marked `expect = "equivalent"` ("no compiling form at this
site"). Ticket w3-0012 ran the 16 on this tree: 14 caught, 2 expected-equivalent, 0 survived.

Final round: all 575 ids in five chunks on the unchanged tree, tickets **w3-0013 to w3-0017**
(p2-0000..0114, 0115..0229, 0230..0344, 0345..0459, 0460..0574); the earlier tickets w3-0001..0011 were the rounds that
found the gaps below and the first final round, and are stale. The counts expected from those rounds (the message to the
coordinator gives the tickets' hash lines and any difference): 546 caught, 5 caught-unit, 16 build-error (the originals
of the copies), 8 expected-equivalent (the six below and the two bound copies), 0 survived, 0 other. The report is hashed
and cannot hold its own tickets' results.

Survivors and why (found in rounds w3-0001 to w3-0006):

- **Gaps closed (3 mutants, 3 changes):**
  - `p2-0168` (the rest enter's phase 3 after the raise): no case had the raise as previous state. The test's `populate`
    sets the state machine's previous state to the raise in half the cases of `func_80807504`.
  - `p2-0364` (the clockwork interrupt's ammunition pick-up without a deathmatch): the interrupt code was not drawn
    often enough. `populate` sets the code to the two pick-up codes in half the cases of `func_80807024`.
  - `p2-0439` (`yaw.update` in the locked state's update): the specification's yaw block had only the angle and the
    ideal, so the update mode was always "none". The rest specification's `Yaw` layout has the full 28 bytes and the
    adapter loads and stores the mode and rates for `func_80807864` (flag `YAW_UPDATE`).
  - Each was confirmed caught by the oracle with the mutation applied by hand (runs w3-o0009, w3-o0011), then by a ticket.
- **No unit test for the stale-block G-row:** the unit tests' world does not implement the rest services; the oracle's adapter carries the stale write.
- **Equivalent (`expect = "equivalent"` with a reason in the job file):** `p2-0041`, `p2-0082`, `p2-0244`, `p2-0280`
  (the flag or the call of `hold_nothing`, an empty function: `func_80804A34` has no body), `p2-0106` (the cursor aim -1 or
  -2 in `clockwork_wait_exit`; `apply_cursor_aim_mode` on the next line stores the real mode), `p2-0304` (the horizontal
  stop of `clockwork_wait_enter`, done again by the plain movement mode two statements later).
- **`build-error`** (do not compile: a removed call that leaves a block unbalanced or a type unmatched, trait-bound line
  swaps): `p2-0016`, `p2-0017`, `p2-0175`, `p2-0200`, `p2-0206`, `p2-0213`, `p2-0239`, `p2-0242`, `p2-0277`, `p2-0323`,
  `p2-0327`, `p2-0355`, `p2-0357`, `p2-0361`, `p2-0373`, `p2-0419`; the originals stay in the job file.
- **`caught-unit`:** the five state-id constants (`p2-0442` to `p2-0446`), by the unit test
  `the_part_two_states_and_interrupts_are_the_tables_numbers`.

### Gate and oracle runs

Oracle runs: 13 (w3-o0001 to w3-o0013). The first five showed set-up errors (overlay-trampoline names, character range,
the target-player lookup, the clockwork overlays, stub-versus-real callees); w3-o0006 passed all 62 entries with 0
mismatches and 0 traps; w3-o0007 to w3-o0011 were filtered runs for the survivors above (o0007: the mutation applied by hand
passed, showing the gap; o0008, o0010: the corrected tests pass on the real code; o0009, o0011: the mutations applied by
hand now fail). w3-o0013 re-ran part 1's states oracle test (`actors_player_states_first_person_states`,
`--test` only) after the helpers of its adapter became `pub(crate)`: PASSED, 56 entries, 0 mismatches.
Gate runs (`gate_full.sh 3 --no-stamp`): 1, after the very last edit: GREEN in 721 s. The last full oracle run of the
test file (w3-o0012) passed 62 entries, 0 mismatches, 0 traps. The last edit after the final tickets is a comment move
in the adapter (the doc comment above `thread_local!`); the final tickets ran on the tree before it.
