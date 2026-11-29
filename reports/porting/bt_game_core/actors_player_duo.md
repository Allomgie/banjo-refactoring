# Port report: `actors::player` — plan `g1/duo` (wave 4c step K0-a)

Worker w2. Status: **ported (6 of 6; the world functions of the plan are other steps')**. Functions of this step: 6.

## Functions: cases, traps, mismatches, fix

| Original | Rust item | Cases | Traps (expected panics) | Mismatches | Fix |
|---|---|---|---|---|---|
| `baduo_entrypoint_3` | `Duo::meeting_requested` | 500 | – | 0 | – |
| `baduo_entrypoint_4` | `Duo::apart` | 500 | – | 0 | – |
| `baduo_entrypoint_10` | `Duo::set_meeting_requested` | 505 | – | 0 | – |
| `baduo_entrypoint_11` | `Duo::set_apart` | 505 | – | 0 | – |
| `baduo_entrypoint_8` | `Duo::set_meeting_point` | 509 | – | 0 | – |
| `baduo_entrypoint_9` | `Duo::set_meeting_yaw` | 509 | – | 0 | – |

Traps are the stop points of the plan (panics of the port where the original reads beside a block); every trap case is compared with the original's outcome. Undefined results: none. Specifications: `verification/specs/bt_game_core/actors/player/duo.toml`.

## Deviations from the plan

See the module doc below. `baduo_entrypoint_8` is declared with one parameter and reads the point from the second argument register (K&R, D): the port takes the point explicitly, the specification's second input.

### Module docs (provenance and equivalence decisions)

From `party/duo.rs`:

> The pair's block and the split-off, rejoin and partner functions.
>
> Provenance: `overlays/ba/duo.c`, plan `4c/g1/duo.md` F3 (C3). This step (4c K0-a) ports the
> block's accessors (level 0): [`Duo::meeting_requested`] (`baduo_entrypoint_3`),
> [`Duo::apart`] (`_4`), [`Duo::set_meeting_requested`] (`_10`), [`Duo::set_apart`] (`_11`),
> [`Duo::set_meeting_point`] (`_8`) and [`Duo::set_meeting_yaw`] (`_9`). The functions that
> spawn, change states or move the camera are world functions of other steps.
>
> Equivalence decisions:
> - The two flag setters store the low byte of the `int` they get (O1); the port's argument is
> the byte (`as u8` at the caller's door), the spec draws the `int` whole.
> - `baduo_entrypoint_8` is declared with one parameter and copies the point its caller left in
> the second argument register (K&R, category D): the port takes the point explicitly.

## C lookups

`overlays/ba/duo.c` (overlay `baduo`).

## Glitch candidates and narrowed domains

None.

## Declarations added or missing

None missing.

## Deferred entries closed

None: the plan names no entry of `mapping/deferred.toml` for these functions.

## Gate and oracle runs

- `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` (1279 crate unit tests), `python3 -B tools/lint_port.py` (0 findings), `python3 -B tools/check_mapping.py tree` and `coverage` (0 problems), `python3 -B tools/spec_skeleton.py --check` (0 markers), `cargo doc --no-deps -p bt_game_core` with `RUSTDOCFLAGS=-D warnings`: all pass.
- Runner: `cargo fmt`, `cargo clippy --release --all-targets -- -D warnings`, `cargo test --release -p port_tests --test actors_player_duo -- --nocapture`: pass, 0 mismatches in every row above (500 cases per row at least).
- The whole suite (`gate_full.sh 2 --no-stamp`) and the mutation job run once for all 19 plans of this step; their results are in the final answer to the coordinator.

## Wave 4c rest (L5)

Plan `g1/duo`, the rest: 18 functions of `overlays/ba/duo.c`: 15 entry points (`Duo::state`, `duo_partner`, `Duo::free`, `init_duo`, `set_duo_state`, `take_off_shoes_and_swap`, `update_duo`, `split_off_in_first_person`, `split_off` for four originals, `split_up`, `rejoin_after_mumbo`, `launch_torpedo_partner`) and the three helpers `func_80800008_baduo`, `func_80800C78_baduo` and `func_80800CA8_baduo` (private; the oracle runs them for real inside their callers). `baduo_entrypoint_0` (the block's size) is dropped. With the six accessors of K0-a the TU is ported whole (6 + 18 + the dropped one = 25 of 25).

### Functions: cases, traps, mismatches

| Original | Rust item | Cases | Traps | Undefined | Mismatches |
|---|---|---|---|---|---|
| `baduo_entrypoint_1` | `Duo::state` | 1500 | – | 0 | 0 |
| `baduo_entrypoint_2` | `duo_partner` | 1500 | – | 0 | 0 |
| `baduo_entrypoint_5` | `Duo::free` | 1500 | – | 0 | 0 |
| `baduo_entrypoint_6` | `init_duo` | 1500 | – | 0 | 0 |
| `baduo_entrypoint_7` | `set_duo_state` | 1500 | – | 0 | 0 |
| `baduo_entrypoint_12` | `take_off_shoes_and_swap` | 1500 | – | 0 | 0 |
| `baduo_entrypoint_13` | `update_duo` | 1500 | – | 0 | 0 |
| `baduo_entrypoint_14` | `split_off_in_first_person` | 1500 | – | 0 | 0 |
| `baduo_entrypoint_15` | `split_off` (`SplitOff::ClockworkKazooie`) | 1500 | – | 0 | 0 |
| `baduo_entrypoint_16` | `split_up` | 1500 | – | 0 | 0 |
| `baduo_entrypoint_17` | `split_off` (`SplitOff::Partner`) | 1500 | – | 0 | 0 |
| `baduo_entrypoint_18` | `split_off` (`SplitOff::Mumbo`) | 1500 | – | 0 | 0 |
| `baduo_entrypoint_19` | `rejoin_after_mumbo` | 1500 | – | 0 | 0 |
| `baduo_entrypoint_20` | `split_off` (`SplitOff::GoldenGoliath`) | 1500 | – | 0 | 0 |
| `baduo_entrypoint_21` | `launch_torpedo_partner` | 1500 | – | 0 | 0 |

Specification: `verification/specs/bt_game_core/actors/player/duo_k1b.toml` (generated by `scripts/gen_duo_spec.py`); the cases are run by the bespoke test `port_tests/tests/actors_player_duo_k1b.rs`, which draws them from the codec (random bytes) and then makes them the game's (the function's player stands in the roster at the slot its word at +0x184 names, as in the game; the transformation, the party's mode, the link's state, the main player and its control lock, the shoes' mode are drawn from the values that reach each branch; Mumbo stands in a slot for `_19`). The original's services are the stubs of the specification, compared in order with the port's calls of the world's traits; the roster, the party's mode and left yaw, the main player, the previous main, the yaw, the control locks, the push bytes, the switches, the fuse's byte, the torpedo's timer and the link's block run for real. The B-10 switch is on `_13`, `_14`, `_16`, `_20` and `_21` (they normalise a yaw or take the angle between two points; DEVIATIONS section 5).

### Deviations from the plan

- **The plan's calls are service calls.** Every callee that is a world function of another module goes through that module's service trait (R-player), so that the oracle stubs the original: `PlayerWorld::{transformation_of, camera_of, player_position_of, control_lock_of, place}`, `PartyWorld::{spawn_partner, remove_player, set_main_player, park_member, unpark_player, start_swap, leave_at, is_controlled}`, `StateMachineWorld::{set_state, drone_state}`, `LifecycleWorld::set_transformation`, `AppearanceWorld::{reload_model, set_backpack_pose}`, `CameraWorld::{show_slot_view, dynamic_camera_of}`, `AbilitiesWorld::set_shoes`, `PlayerInputWorld::can_rejoin`, `VitalsWorld::{refill_health_on_change, set_shared_health, pause_air}` (through `set_party_mode`), `UiWorld::{request_transformation_change, hold_health_display, request_health_hide}`, `TransitWorld::restart_as` and `PlayerEffectsWorld::play_sound`. The player's own blocks, the roster's main and previous words and the party's left yaw are direct calls.
- `baduo_entrypoint_5` (the end of life) is the method `Duo::free`; `baduo_entrypoint_1` is `Duo::state`.
- `baduo_entrypoint_2` returns the other slot of Banjo and Kazooie and 0 for another transformation: the original is declared without a parameter and leaves the register of its last call (K&R, category D; DEVIATIONS row, Q-4c1-9). `baduo_entrypoint_12` calls `func_8008E39C()` without an argument, the register holds the player (D; DECOMP_NOTES row). `func_800F9098(10, point)` of `_16` reads the meeting point from its second register and the map itself (the port's `leave_at` takes the point).
- The camera handover (`func_80800008_baduo`) asks the camera of the target first, as the original does, then of the source.
- `baduo_entrypoint_7` stores the state byte as it comes (O2); the entry actions run for 1 to 4 only.

### C lookups

`overlays/ba/duo.c` read in full (all 422 lines: the 25 functions). For the callees only the names and the signatures (`ovl_symbol_addrs`, `core2/1ECE0B0.c` for the by-slot forms `func_800F8268`, `func_800F82D4`), no assembly.

### Glitch candidates and narrowed domains

- `copy_camera_to_partner: the player of slot N has no camera`: the original hands a null camera on (`func_801100E4(0, ...)`). Not reachable in the oracle (the camera service is a stub that always answers); DEVIATIONS row; recorded as an assumption [A].
- `split_off: the clockwork Kazooie has no dynamic camera`: `_15` steps a null camera 60 times when the point is far. Same: [A] (the stub answers a camera).
- The oracle's domain: the roster holds a Banjo (slot 2) and a Kazooie (slot 3) in every case (`_plsu_entrypoint_1` returns -1 otherwise and the original reads before the roster), the player's slot is one of 0, 1, 4, 6, 7 (the slot 5 is the stub's partner), the control locks' count is below 8 (`func_8009CC68` reads past the stack otherwise; the port panics, as in K1b), and the partner's slot (5) is a roster player.
- The codec draws the cases at random from the ranges and the specials of the layouts; the combinations of the special values the generic runner takes first are not taken (1500 random cases per function; the values that reach each branch are drawn on purpose, see above).

### Declarations added or missing

- `DuoWorld` (`party/duo.rs`), a narrow trait of this step with seven methods: `copy_camera` (`func_801100E4`, 4b-3 `copy_camera`), `step_dynamic_camera` (`func_80110588`, 4b-3 `update_dynamic_camera`), `link_clockwork` (`_bsfirstp_entrypoint_28`, 4d S5), `start_clockwork_fuse` (`_bababykaz_entrypoint_8`, 4d T2), `show_first_time_text` (`_sudialog_entrypoint_0`, 4d), `start_goliath_timer` (`_bsstatue_entrypoint_1`, 4d S3) and `send_to_actor_id` (`func_80101180`, `actors::framework::messages`). The concrete `World` implements it by calling the owners when they are on main.
- Helpers (port_tests, no `SPEC` and `candidate`): `actors_player_duo_k1b.rs` (the adapter; its specification is run by the bespoke test only, so it is not in the fuzz registry), `actors_player_duo_worlds.rs` (generated by `scripts/gen_duo_worlds.py`: the unreachable stubs of the service traits' other methods).

### Gate and oracle runs

- Port repo: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`, `cargo doc --no-deps` with `-D warnings`, `tools/check_mapping.py tree` and `coverage` (0 problems), `tools/lint_port.py` (0 findings), `tools/spec_skeleton.py --check` for `duo.toml` and `duo_k1b.toml` (0 TODO markers).
- Runner repo: `cargo fmt`, `cargo clippy --release --all-targets -- -D warnings`, `cargo test --release -p port_tests --test actors_player_duo_k1b -- --nocapture`: 15 entries, 1500 cases each, 0 mismatches; `--test actors_player_duo`: 0 mismatches.
- Mutation check (`mut.sh`, job file `scripts/mutants.toml`, generated by `scripts/gen_mutants.py`): 212 mutants of `party/duo.rs` (constants, comparisons and boundaries, argument and slot choices, removed writes, call orders). Round 1 (`w5-0001`): 203 caught, 9 survived. Closed in the bespoke test: its drawn stub values (`random`, `random_bool`) were all 0 (the decoder leaves them so), so the state 3 to 4 step of `update_duo` was never taken (m053); they are drawn now. Added cases for the two float boundaries: the squared distance of exactly 1 000 000 and just below it for the far partner's camera (m005, m181), and the yaw offset of a multiple of 90 degrees for the rejoin's turn (m081). Round 2 (`w5-0002`, the 9 survivors): 4 caught (m005, m053, m081, m181), 5 equivalent (`expect = "equivalent"` with the reason in the job file: m028 a state byte overwritten at once, m071 a block rewritten by the next statement, m102/m103/m117 the order of writes to different blocks with no call between). Result: `workers/w5/mut/w5-0002/result.md`, source hash of the result = source hash of the final tree.
- The whole suite (`gate_full.sh 5 --no-stamp`) is in the final answer to the coordinator.
