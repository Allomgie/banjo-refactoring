# Port report: `actors::player::states::first_person::aim` (S5)

## Wave 4d unit s5/aim — the egg cursor, the stick trends, the pitch and yaw and the automatic pitch in `overlays/bs/firstp.c`

Worker w2, session W4_P03. Status: **38 of 38 functions ported and verified**, all in
`crates/bt-game-core/src/actors/player/states/first_person/aim.rs`, below the declarations of step K-S5. Ten more functions
of the plan's 48 were already on main with their alias (`1B64`, `1BDC`, `1C18`, `1C74`, `1D30`, `1D70`, `2438`, `67B0`, `9D94`,
`9DA0`) and are not ported again. The rest of the TU belongs to the other S5 units.

### Functions: cases, traps, mismatches (oracle run w2-o0017, the last one)

Every entry runs 400 cases, 0 traps, 0 mismatches (38 entry lines).

| Spec | Original (`func_8080XXXX_bsfirstp`) | Rust item |
|---|---|---|
| cursor | `1AC4`, `1AEC` | `enter_cursor`, `leave_cursor` |
| cursor | `1B0C` | `aim_buttons` |
| cursor | `1DC0`, `1E18` | `update_cursor`, `step_cursor_toggle` |
| cursor | `1FD0` | `move_cursor` |
| cursor | `222C`, `2304`, `23A0`, `2444` | `approach_cursor`, `edge_push`, `project_cursor`, `cursor_aim` |
| trends | `45FC`, `4488` | `StickTrend::push`, `step_key_axis` |
| trends | `4848`, `47EC`, `483C` | `update_trends`, `reset_trends`, `set_stick_swap` |
| pitch | `67E8`, `682C`, `68E8` | `init_pitch`, `update_pitch`, `pitch_step` |
| pitch | `6928`, `69BC`, `69FC`, `6AD0` | `pitch_step_fixed`, `pitch_step_auto`, `pitch_step_input`, `integrate_pitch` |
| yaw | `8DB0`, `99A8`, `99B4` | `apply_cursor_aim_mode`, `set_yaw_mode`, `update_yaw` |
| yaw | `9A10`, `9A7C`, `9AF8` | `yaw_from_stick`, `yaw_from_cursor`, `integrate_yaw` |
| auto | `9CD8`, `9CF8` | `reset_look_ahead` (one function, two entries) |
| auto | `9D24`, `9D6C`, `9DD0` | `update_auto_pitch`, `auto_pitch_engaged`, `step_auto_pitch_state` |
| auto | `9EF8`, `9F74`, `A03C` | `probe_vertical`, `floor_slope`, `look_ahead` |
| auto | `A194`, `A250` | `AutoPitch::choose_target`, `AutoPitch::update_distance` |

Specifications (400 cases each): `first_person_aim_cursor.toml` (10 entries), `_trends.toml` (5), `_pitch.toml` (7), `_yaw.toml`
(6), `_auto.toml` (10). None has a primary `overlay` key that depends on the load address: the tables are declared as
`[[rom]]` words, so the relocation sweep is not affected. The trig functions, the vector helpers, the slope and arc helpers of
`core2`, the integrators of s5/movement and the in-TU callees run for real (allow); the time step (`func_800D9004`), the
stick (`bastick_getX/Y`), the keys (`bakey_held`, several draws per call), the pane's aspect, the noticeable test and the aim
button, the floor's flags and normal and the map's segment query (`func_800BEF00`, with a drawn triangle) are stubs.
The test's `populate` draws all of these: the harness's decoded cases keep stub values, handed-out objects and out-parameters
at zero, which the first mutation round showed (the look-ahead never saw a hit, the keys never a press).

### Deviations from the plan

- **The bound.** What the aim asks of the rest of the game is a narrow trait `AimServices` (noticeable test, aim button,
  cursor sound, retrace count, pane aspect, keys, stick, floor flags and normal, segment query); `AimBounds:
  FirstPersonStateBounds + MovementServices + AimServices` is the bound of the functions that need it. Chosen: narrow trait,
  no deferred entry.
- **A new spec set, adapter and test** were created instead of extending K-S5's files (the plan says to extend where they
  exist): the five specifications are generated and large, K-S5's adapter is the declarations'.
- **The tables.** `FirstPersonTables.aim` (`AimTables`: the two cursor presets, the opening and closing sounds) is a new field
  of K-S5's `FirstPersonTables`; no table value is in the code or the tests.
- **K&R calls without arguments.** `func_808099B4` and `func_80809CD8` call without the player written (it is still in `a0`);
  the port passes it.
- **`func_80801AC4`** is declared `int` without `return`; the port returns nothing.
- **`func_808069FC`** has no `return`; its result is the integrator's (Q-4dS5-12). **Control scheme 1 branches** are kept
  (Q-4dS5-9).
- **Private helpers made `pub`** where the oracle calls them one by one (`probe_vertical`, the pitch and yaw steps, the trend
  push).

### C lookups

Sites marked [D] in the plan, each read in `overlays/bs/firstp.c`: `1AC4` (no return), `99B4` and `9CD8` (calls without the
player), `69FC` (no return), `222C` (loop on the retrace count, last step read after the loop), `1FD0` (preset row beyond the
table), `682C` (the unwritten step local). Every function's body was ported from the C text (all 38 have C at dd255b2; the
mapping's asm review of `1FD0`, `9F74`, `A03C`, `A194` is stale). Lookups for oracle mismatches: the callee closure of
`func_800F1B78` (arcsine `func_800F1800`, `func_800F1DCC`, `func_800F1884` added to the allow list). No value of a ROM table
is in the code, the tests, the specifications' comments or this report.

### Glitch candidates and narrowed domains

- **Preset beyond the table** (`func_80801FD0`): the port panics "first_person: the cursor preset N is outside the table"
  (DEVIATIONS row).
- **Control scheme beyond 1** (`func_8080682C`): the port panics "first_person: the pitch step of a control scheme beyond 1"
  (DEVIATIONS row).
- **No retrace** (`func_8080222C`): the port panics "first_person: cursor step without a frame" (DEVIATIONS row).
- **Spring and arc domains** (the integrators, `project_cursor`): the specifications narrow the rates to 0.01 to 0.1, the
  distances to 30 to 50 and the targets to the arc tables' domain.
- **Subnormal flush** (`edge_push`, `project_cursor`, `look_ahead`, the pitch and yaw integrators, `floor_slope`,
  `update_auto_pitch`): the console flushes a subnormal intermediate, the PC keeps it; `b10` text in the specifications and
  the rows of `deviations_sec5.md`.

### Declarations added or missing

Added: `AimTables`, `CursorSound`, `AimServices`, `AimBounds`, `StickTrend`/`AutoPitch` methods, the field
`FirstPersonTables::aim`. Missing: nothing.

### Deferred entries closed

None; none opened.

### Names across groups

`AimTables`, `CursorSound` are unique in the catalogue (grep of `mapping/types.toml`).

### Helpers (new `port_tests/src` modules without `pub const SPEC`)

None: `actors_player_states_first_person_aim` has `SPECS` and `candidate` (and per-spec constants).

### Files and fragments

Port: `aim.rs`, `first_person.rs` (the `aim` field), the five specifications. Runner: the adapter
`port_tests/src/actors_player_states_first_person_aim.rs`, the test `port_tests/tests/actors_player_states_first_person_aim.rs`
and `lib.rs` (`pub mod`). Scripts: `scripts/gen_specs.py`, `scripts/gen_mutants.py`, `scripts/mutants.toml`. Fragments in
`integration/`: `mapping.toml` (the TU stays `in_progress`), `types.toml`, `deviations.md`, `deviations_sec5.md`, `lib_rs.txt`.

### Unit tests

`aim.rs` has 20 level-1 tests: the cursor requests, the toggle, the pitch reset and the automatic pitch's state, the snap of the
cursor's approach (and its exact step), the edge push, the trend's swings and equal readings, the key axis (every key
combination and the snap), the probe distance, the target choice and the three panics. Tests that need the sine table (the
integrators, the slope, the look-ahead) are covered by the oracle.

### Gate and oracle runs

Oracle runs: 17 (w2-o0001 to w2-o0017; the early ones found the allow lists, the spring and arc domains and the object-typed
array inputs; w2-o0012 and w2-o0013 followed the first mutation round, which showed that the decoded cases leave the stubs at
zero, and added the drawn stubs and the arcsine helpers; w2-o0015 to w2-o0017 widened the rate specials and drew the cursor push and the two rates apart after the second round). The gate result and the mutation result are in the messages to the
coordinator.
