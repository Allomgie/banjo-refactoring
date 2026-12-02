# Port report: `actors::player::states::first_person` (S5)

## Wave 4d step K-S5 — the forward calls into `overlays/bs/firstp.c`

Worker w3, session W4_P03. Status: **27 of 27 functions ported and verified** (plus three more originals of the
merged play helper, verified too), in the leaves `aim.rs` (10), `combat.rs` (2), `first_person.rs` (4) and
`viewmodel.rs` (11) of `crates/bt-game-core/src/actors/player/states/`. The other 279 functions of the TU are the six S5
units' plans, ported later; none of them is rewritten here.

### Functions: cases, traps, mismatches (oracle run w3-o0006)

| Original | Rust item | Cases | Traps (expected panics) | Mismatches |
|---|---|---|---|---|
| `func_80801B64` | `aim::request_cursor` | 404 | – | 0 |
| `func_80801BDC` | `aim::reset_cursor` | 400 | – | 0 |
| `func_80801C18` | `aim::suspend_cursor` | 400 | – | 0 |
| `func_80801C74` | `aim::resume_cursor` | 400 | – | 0 |
| `func_80801D30` | `aim::start_cursor` | 400 | – | 0 |
| `func_80801D70` | `aim::recentre_cursor` | 400 | – | 0 |
| `func_80802438` | `aim::set_cursor_aim` | 402 | – | 0 |
| `func_808067B0` | `aim::reset_pitch` | 400 | – | 0 |
| `func_80809D94` | `aim::auto_pitch_target` | 400 | – | 0 |
| `func_80809DA0` | `aim::set_auto_pitch` | 404 | – | 0 |
| `func_80802ED4` (and `func_80802F00`) | `combat::reset_fire` | 100 | – | 0 |
| `func_80803124` | `combat::clear_fire_state` | 100 | – | 0 |
| `func_80802458` | `FirstPersonTables::profile` | 400 | – | 0 |
| `func_80802484` | `FirstPersonTables::view_data` | 400 | – | 0 |
| `func_80802A40` | `play_reaction` | 403 | – | 0 |
| `func_80807D70` | `reset_view_state` | 400 | – | 0 |
| `func_808024DC` | `FirstPersonTables::script` | 300 | – | 0 |
| `func_80802508` | `FirstPersonTables::idle_loop` | 300 | – | 0 |
| `func_808001D0` | `viewmodel::stop_view_model_script` | 300 | – | 0 |
| `func_808001FC` | `viewmodel::hold_view_model_animation` | 300 | – | 0 |
| `func_80800290` | `viewmodel::play_loop_at_current_time` | 309 | – | 0 |
| `func_808003B4` | `viewmodel::play_view_model_animation` | 309 | – | 0 |
| `func_80800424` | `viewmodel::play_view_model_animation` | 309 | – | 0 |
| `func_80800858` | `viewmodel::set_posing` | 302 | – | 0 |
| `func_80808C48` | `viewmodel::start_view_model_script` | 300 | – | 0 |
| `func_80808CAC` | `viewmodel::step_view_model_script` | 3 x 302 (rows of 10, 10 and 3 steps) | – | 0 |
| `func_80808D80` | `viewmodel::play_idle_loop` | 300 | – | 0 |
| `func_808002CC`, `func_80800340`, `func_80800488` (not in the 27: other steps' callees, aliases of the merged play helper) | `viewmodel::play_view_model_animation` | 354, 354, 309 | – | 0 |

No trap (the port panics only outside the narrowed domains below) and no undefined result.

`func_80808C48`, `func_80808CAC` and `func_80808D80` are the three `bs/firstp.c` functions that `s5/first_person` covers
only by ranges (INTERFACE §13, viewmodel F42): they are already in `viewmodel.rs`, the owner's file, as the plan
and the brief say; nothing was moved.

### Deviations from the plan

- **The character domain of the tables is 0 to 5, not 1 to 6** (assembly: `func_80802458` and `func_80802484` index the
  two six-entry pointer tables with the character byte directly). The plan's "0 is G-2" holds for the script, the
  reaction and the reset, whose table entry 0 is no row (see the glitch candidates); the two getters accept 0.
  `FirstPersonCharacter::row` panics with one message ("first_person: character N is outside the T table of R rows")
  for a character beyond the table.
- `FirstPersonTables::script` returns `Option<&[ScriptStep]>`: the script table's entry for character 0 is the null
  word, which the original reads through; the step and start functions panic ("first_person: character N has no script").
- **The five play helpers are one function**, `viewmodel::play_view_model_animation(world, player, animation,
  duration, start: Option<f32>, smooth_off: bool, playback: PlaybackType)`, with the five aliases (`func_808002CC`,
  `_0340`, `_03B4`, `_0424`, `_0488`). Only `_03B4` and `_0424` are among the 27; the other three belong to later steps
  and are verified in the same specification (cases above), so their steps can use the item as it is.
- `combat::reset_fire` carries the alias `func_80802F00` as well (its wrapper, merged: same body); only `func_80802ED4`
  is verified by the oracle.
- **The tables come through a new narrow trait**, `FirstPersonTablesWorld::first_person_tables`, and not through a
  wide world trait (coordinator note 12). The bundle of the group's bounds is `FirstPersonStateBounds`
  (= `AnimationBounds + FirstPersonTablesWorld`, a blanket impl); `play_reaction` needs `SoundsBounds +
  FirstPersonTablesWorld`. The functions on the memory alone (`aim`, `combat`, `set_posing`) take `PlayersState`.
- `abilities/eggs/cursor.rs` (4c's file): the bound of `set_egg_cursor_mode` is narrowed from `FirstPersonBounds` to
  `PlayersState` (it only uses the roster); every existing caller still compiles.
- `states/memory.rs` (root, approved): the placeholder `FirstPersonMemory` is `pub use super::first_person::
  FirstPersonMemory;`; the unused `PlayerSlot` import is gone. The drone adapter's `0x2A8` arm builds the new type
  (`Box::default()`); its oracle run is green (w3-o0007).
- The step's flags are `ScriptStep` accessors (`holds_at_end`, `runs_timer`) and `ScriptStep::phase`: the original
  sets the phase playing, then hold, then timed, and only the last stays; the port sets it once. A unit test covers the
  four flag combinations, because the build's scripts leave no other combination for the oracle (see the mutation).
- `viewmodel.rs` has its own `evaluate_secondary_controller` (the second controller's evaluation without the bones'
  variant), a copy of the pattern of the private `with_player_controller` of `appearance/animation.rs`; one shared
  helper would be better and is the animation unit's to export.
- The function size list sent to the coordinator at the start said 2280 bytes and listed `func_80803124` as 392
  bytes: the symbol boundaries were misread; `func_80803124` is 16 bytes, the 27 functions are 1904 bytes.

### C lookups

`overlays/bs/firstp.c`: the cursor requests and changes, the plays and the hold of the second controller, the script's
start and step, the reaction, the fire's reset, the session's reset and the six table getters (read to see the
originals' order of calls, their arguments and the tables they index; no table value was copied). Spec-side: the
sound player's stubs of `core2/1E76CC0.c` (`func_8009DCCC`), the animation specification's pool and controller
layouts, and the common block's and the invulnerability's layouts. Symbol sizes and addresses: `ovl_symbol_addrs.us.txt`.

### Glitch candidates and narrowed domains

- G-1 (deviation, in `deviations.md`): a character above 5 reads behind the six-row tables; the port panics.
- G-2 (deviation): character 0 has no script and no reaction row (the first entry of the script table is the null word and the first entry of the reaction table is no row
  pointer); the script's start, step and stop, the reaction and the reset read through it. The
  specifications' characters for those functions are 1 to 5.
- G-3 (deviation): `func_80808CAC` reads the step after the current without a check of the row's end; the script
  wraps before the index can rest on the last step. The specification's indices are 0 to 8 (the two rows of ten steps)
  and 0 to 1 (the rows of three).
- Narrowed: the reaction's index is 0 to 10 (the rows hold twelve entries; the last row 11); the cursor request is
  0 to 3 (the callers' literals; the original ignores any other value, the port's enum has the four); the aim flag is
  0 or 1; the play helpers' animations are 0 to 33, and the animations of the tables are the build's own ids (the
  asset stub hands out its objects by first use, `keyed`).

### Declarations added or missing

New in `states/first_person.rs`: `FirstPersonStateBounds`, `FirstPersonTablesWorld`, `FirstPersonCharacter`,
`StickTrend`, `MovementMode`, `FirstPersonMemory` (T5, the plan's offsets, 0x2A8 bytes), `AutoPitch`, `FirstPersonTables`,
`FirstPersonProfile`, `ViewModelData`, `ReactionSound`, and the accessors `memory`, `memory_mut`, `tables`, `character`;
in `viewmodel.rs`: `ViewModelTables`, `ScriptStep`, `IdleLoop`; in `aim.rs`: `CursorRequest`. All are in the types
fragment. Nothing is missing. The three-line unit-test world (`first_person::testing::Probe`) is test-only.

The four table getters (`func_80802458`, `_2484`, `_24DC`, `_2508`) return the address of a ROM row, which moves with the
overlay's load address: the first gate failed in the relocation sweep (`i20_further_overlays`). They are in their own
specification `first_person_tables.toml` (`overlays = ["bsfirstp"]`, no `overlay` key), which the sweep does not run.

The second gate failed in the same sweep: it loads only a specification's own `overlay`, and the aim and core
specifications call `baeggcursor` for real (`baeggcursor_entrypoint_7`, `_10`, `func_8009ADF0`). They now name
`overlays = ["bsfirstp", "baeggcursor"]` and have no `overlay` key, so they run in the link run only.

### Deferred entries closed

None: the plan names no entry of `mapping/deferred.toml` for these functions, and nothing waits on a service that is
not on main (the animation, the sounds, the egg cursor and the player's lifecycle are all there).

### Names across groups

- `FirstPersonStateBounds` (S5's bundle) next to 4c's `FirstPersonBounds` (`abilities/first_person.rs`, the egg
  cursor's world): different traits, deliberately; the cursor functions here need only `PlayersState`.
- `FirstPersonTablesWorld` (new): later S5 units that read more tables extend `FirstPersonTables` with fields (no
  new trait).
- `viewmodel::play_view_model_animation` is the single item behind five originals (three of them other steps').
- `FirstPersonCharacter` is the one type for the character byte (the lifecycle's `first_person_character()` stays `u8`).

### Helpers (new `port_tests/src` modules without `pub const SPEC`)

- `actors_player_states_first_person_world.rs`: `FpWorld` (the roster of one player, the pose pool and the animation and
  controller services of the specification's stubs) and `ReactionWorld` (the sound player's stubs, copied from the
  player sounds' adapter, plus the tables). It has a `pub mod` line in `lib_rs.txt` and no registry entry.

The adapter `actors_player_states_first_person.rs` has `SPEC`, `SPECS` and `candidate` (four specifications).

### Files and fragments

- Port: `states/first_person.rs` (below the `pub mod` lines), `first_person/{aim,combat,viewmodel}.rs`, `states/memory.rs`
  (the `pub use`), `abilities/eggs/cursor.rs` (the narrowed bound). Every ported function carries
  `#[doc(alias = "func_..._bsfirstp")]`; 20 unit tests in `first_person` and its leaves (the cursor's changes, the
  pitch, the fire's reset, the tables' rows, the memory's access, the posing).
- Specifications (`verification/specs/bt_game_core/actors/player/states/`): `first_person_{aim,combat,core,viewmodel,tables}.toml`,
  generated by `scripts/gen_specs.py` and `scripts/gen_specs_more.py` (data of the worker, not of the repository); the
  tables are `[[rom]]` words by symbol (the adapter builds the port's tables from them; no value is written anywhere).
- Adapter, helper and test (`mips-runner/port_tests`): `src/actors_player_states_first_person{,_world}.rs`,
  `tests/actors_player_states_first_person.rs`; `src/lib.rs` has the two `pub mod` lines locally; the drone adapter's
  literal is fixed (`src/actors_player_drone_rest.rs`).
- Fragments (`integration/`): `mapping.toml` (the TU's `rust_notes`, status stays `planned`: 27 of 306 functions),
  `types.toml` (12 types), `lib_rs.txt` (two lines), `deviations.md` (3 rows). No `deferred.toml`.

### Gate and oracle runs

- Oracle runs of this step: `actors_player_states_first_person` w3-o0001 (aim and combat), w3-o0002 and w3-o0003 (red:
  the reaction's stub list was the shorter one of the first entry of the sounds specification; the table's animation ids
  exceeded the per-argument object limit), w3-o0004, w3-o0006, w3-o0008, w3-o0009, w3-o0010 and w3-o0012 (green, 32 entry lines, 0 mismatches; o0012 after the last
  edit of the sources); `actors_player_drone_rest` w3-o0005 and w3-o0007 (green, 0 mismatches). Twelve runs of the
  new adapter, two of the drone adapter.
- Port: `cargo fmt`, `cargo clippy -p bt_game_core --all-targets -- -D warnings`, `RUSTDOCFLAGS="-D warnings" cargo doc
  --no-deps -p bt_game_core`, `cargo test -p bt_game_core --lib first_person` (20 of them mine, 20 matched), `tools/lint_port.py` (0
  findings), `tools/check_mapping.py tree` and `coverage` (0 problems), `tools/spec_skeleton.py --check` (4 files, no
  TODO marker). Runner: `cargo fmt`, `cargo clippy --release --all-targets -- -D warnings`.
- Mutation: round 1 (ticket w3-0001, 73 mutants of the port's 27 functions): 67 caught by the oracle, 1 by a unit test
  (the table's bound, which the specifications' domains never leave: G-2), 5 survived: the fire's intermediate state (4,
  then 0 inside the one call: equivalent), the script's start timer (every first step of the build's scripts runs the
  timer and overwrites it before any reader: equivalent in the oracle's domain; the literal is the original's) and
  three on the step's flags (the build's scripts set both bits in every step: closed by the
  accessors and the unit tests with a probe world and synthetic scripts). Round 2 (survivors and the changed code only) is in the final answer to the
  coordinator, with the whole suite (the report is part of the hashed tree and is written before the last submit).
- No rustc ICE occurred.
