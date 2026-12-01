# Port report: `actors::player` — plan `g3/drone` (wave 4c step K0-a)

Worker w2. Status: **ported (6 of 6, plus the NULL variant)**. Functions of this step: 7.

## Functions: cases, traps, mismatches, fix

| Original | Rust item | Cases | Traps (expected panics) | Mismatches | Fix |
|---|---|---|---|---|---|
| `badrone_entrypoint_1` | `Drone::mode_property` | 500 | – | 0 | – |
| `badrone_entrypoint_3` | `Drone::mode` | 500 | – | 0 | – |
| `badrone_entrypoint_5` | `Drone::reset_walk` | 500 | – | 0 | – |
| `badrone_entrypoint_10` | `Drone::set_pass_through` | 504 | – | 0 | – |
| `badrone_entrypoint_11` | `Drone::set_on_arrival` | 506 | – | 0 | – |
| `badrone_entrypoint_33` | `Drone::set_look_point` | 509 | – | 0 | – |
| `badrone_entrypoint_11` | `Drone::set_on_arrival` | 500 | – | 0 | – |

Traps are the stop points of the plan (panics of the port where the original reads beside a block); every trap case is compared with the original's outcome. Undefined results: none. Specifications: `verification/specs/bt_game_core/actors/player/drone.toml`, `verification/specs/bt_game_core/actors/player/drone_null.toml`.

## Deviations from the plan

See the module docs below. The hook words of the block are function pointers: the adapter maps two distinct hooks with `fn_ref` and compares them with `fn_addr_eq`; the form data of the unit tests is built by hand (`FormData` has no `Default`).

### Module docs (provenance and equivalence decisions)

From `state_machine/drone.rs`:

> The drone state's request (`Drone`, `ba/drone`, `overlays/ba/drone.c`) and its functions.
>
> The block at +0x54 of a player holds what the game asks of a player it drives: the mode that
> runs, the mode that waits, and what a walk needs. This step (4c K0-a) ports the accessors and
> setters of the block: [`Drone::mode_property`] (`badrone_entrypoint_1`), [`Drone::mode`]
> (`_3`), [`Drone::reset_walk`] (`_5`), [`Drone::set_pass_through`] (`_10`),
> [`Drone::set_on_arrival`] (`_11`) and [`Drone::set_look_point`] (`_33`). The requests and the
> other accessors belong to later steps.
>
> Equivalence decisions:
>
> * A mode beyond the sixteen rows of the mode table panics (Q-4c3-6): the original reads beside
> the table.
> * The pass-through flag keeps the byte as it comes (O1): the original stores the low byte of
> its argument.
> * A `None` hook keeps the argument's bytes (Q-4c3-9 (a)).
> * The look point is taken by reference where the original takes it in a register (\[D\]).

## C lookups

`overlays/ba/drone.c` (overlay `badrone`).

## Glitch candidates and narrowed domains

The NULL look point has its own specification (`drone_null.toml`).

## Declarations added or missing

`FormData` has no `Default` (a 36-element array in it): `blank_form_data` in `port_tests/src/actors_player_support.rs` and a hand-built value in the unit tests.

## Deferred entries closed

None: the plan names no entry of `mapping/deferred.toml` for these functions.

## Gate and oracle runs

- `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` (1279 crate unit tests), `python3 -B tools/lint_port.py` (0 findings), `python3 -B tools/check_mapping.py tree` and `coverage` (0 problems), `python3 -B tools/spec_skeleton.py --check` (0 markers), `cargo doc --no-deps -p bt_game_core` with `RUSTDOCFLAGS=-D warnings`: all pass.
- Runner: `cargo fmt`, `cargo clippy --release --all-targets -- -D warnings`, `cargo test --release -p port_tests --test actors_player_drone -- --nocapture`: pass, 0 mismatches in every row above (500 cases per row at least).
- The whole suite (`gate_full.sh 2 --no-stamp`) and the mutation job run once for all 19 plans of this step; their results are in the final answer to the coordinator.

## Wave 4c step K1b

Plan `g3/drone`: `request_drone` with `DroneRequest` (the 13 entry points and `func_80800348_badrone` are one Rust function).

### Functions: cases, traps, mismatches

| Original | Rust item | Cases | Traps | Undefined | Mismatches |
|---|---|---|---|---|---|
| `badrone_entrypoint_17` | `request_drone` | 100 | 0 | 0 | 0 |
| `badrone_entrypoint_17` | `request_drone` | 100 | 0 | 0 | 0 |
| `badrone_entrypoint_17` | `request_drone` | 100 | 0 | 0 | 0 |
| `badrone_entrypoint_17` | `request_drone` | 100 | 0 | 0 | 0 |
| `badrone_entrypoint_18` | `request_drone` | 103 | 0 | 0 | 0 |
| `badrone_entrypoint_18` | `request_drone` | 103 | 0 | 0 | 0 |
| `badrone_entrypoint_18` | `request_drone` | 103 | 0 | 0 | 0 |
| `badrone_entrypoint_18` | `request_drone` | 103 | 0 | 0 | 0 |
| `badrone_entrypoint_19` | `request_drone` | 100 | 0 | 0 | 0 |
| `badrone_entrypoint_19` | `request_drone` | 100 | 0 | 0 | 0 |
| `badrone_entrypoint_19` | `request_drone` | 100 | 0 | 0 | 0 |
| `badrone_entrypoint_19` | `request_drone` | 100 | 0 | 0 | 0 |
| `badrone_entrypoint_20` | `request_drone` | 132 | 0 | 0 | 0 |
| `badrone_entrypoint_20` | `request_drone` | 132 | 0 | 0 | 0 |
| `badrone_entrypoint_20` | `request_drone` | 132 | 0 | 0 | 0 |
| `badrone_entrypoint_20` | `request_drone` | 132 | 0 | 0 | 0 |
| `badrone_entrypoint_21` | `request_drone` | 100 | 0 | 0 | 0 |
| `badrone_entrypoint_21` | `request_drone` | 100 | 0 | 0 | 0 |
| `badrone_entrypoint_21` | `request_drone` | 100 | 0 | 0 | 0 |
| `badrone_entrypoint_21` | `request_drone` | 100 | 0 | 0 | 0 |
| `badrone_entrypoint_22` | `request_drone` | 108 | 0 | 0 | 0 |
| `badrone_entrypoint_22` | `request_drone` | 108 | 0 | 0 | 0 |
| `badrone_entrypoint_22` | `request_drone` | 108 | 0 | 0 | 0 |
| `badrone_entrypoint_22` | `request_drone` | 108 | 0 | 0 | 0 |
| `badrone_entrypoint_24` | `request_drone` | 100 | 0 | 0 | 0 |
| `badrone_entrypoint_24` | `request_drone` | 100 | 0 | 0 | 0 |
| `badrone_entrypoint_24` | `request_drone` | 100 | 0 | 0 | 0 |
| `badrone_entrypoint_24` | `request_drone` | 100 | 0 | 0 | 0 |
| `badrone_entrypoint_25` | `request_drone` | 100 | 0 | 0 | 0 |
| `badrone_entrypoint_25` | `request_drone` | 100 | 0 | 0 | 0 |
| `badrone_entrypoint_25` | `request_drone` | 100 | 0 | 0 | 0 |
| `badrone_entrypoint_25` | `request_drone` | 100 | 0 | 0 | 0 |
| `badrone_entrypoint_26` | `request_drone` | 100 | 0 | 0 | 0 |
| `badrone_entrypoint_26` | `request_drone` | 100 | 0 | 0 | 0 |
| `badrone_entrypoint_26` | `request_drone` | 100 | 0 | 0 | 0 |
| `badrone_entrypoint_26` | `request_drone` | 100 | 0 | 0 | 0 |
| `badrone_entrypoint_27` | `request_drone` | 100 | 0 | 0 | 0 |
| `badrone_entrypoint_27` | `request_drone` | 100 | 0 | 0 | 0 |
| `badrone_entrypoint_27` | `request_drone` | 100 | 0 | 0 | 0 |
| `badrone_entrypoint_27` | `request_drone` | 100 | 0 | 0 | 0 |
| `badrone_entrypoint_28` | `request_drone` | 100 | 0 | 0 | 0 |
| `badrone_entrypoint_28` | `request_drone` | 100 | 0 | 0 | 0 |
| `badrone_entrypoint_28` | `request_drone` | 100 | 0 | 0 | 0 |
| `badrone_entrypoint_28` | `request_drone` | 100 | 0 | 0 | 0 |
| `func_80800348_badrone` | `request_drone` | 101 | 0 | 0 | 0 |
| `func_80800348_badrone` | `request_drone` | 101 | 0 | 0 | 0 |
| `func_80800348_badrone` | `request_drone` | 101 | 0 | 0 | 0 |
| `func_80800348_badrone` | `request_drone` | 101 | 0 | 0 | 0 |
| `func_80800348_badrone` | `request_drone` | 101 | 0 | 0 | 0 |
| `func_80800348_badrone` | `request_drone` | 101 | 0 | 0 | 0 |
| `func_80800348_badrone` | `request_drone` | 101 | 0 | 0 | 0 |
| `func_80800348_badrone` | `request_drone` | 101 | 0 | 0 | 0 |
| `func_80800348_badrone` | `request_drone` | 101 | 0 | 0 | 0 |
| `func_80800348_badrone` | `request_drone` | 101 | 0 | 0 | 0 |
| `func_80800348_badrone` | `request_drone` | 101 | 0 | 0 | 0 |
| `func_80800348_badrone` | `request_drone` | 101 | 0 | 0 | 0 |
| `func_80800348_badrone` | `request_drone` | 101 | 0 | 0 | 0 |
| `func_80800348_badrone` | `request_drone` | 101 | 0 | 0 | 0 |
| `func_80800348_badrone` | `request_drone` | 101 | 0 | 0 | 0 |
| `func_80800348_badrone` | `request_drone` | 101 | 0 | 0 | 0 |
| `func_80800348_badrone` | `request_drone` | 101 | 0 | 0 | 0 |
| `func_80800348_badrone` | `request_drone` | 101 | 0 | 0 | 0 |
| `func_80800348_badrone` | `request_drone` | 101 | 0 | 0 | 0 |
| `func_80800348_badrone` | `request_drone` | 101 | 0 | 0 | 0 |

### Deviations from the plan

`_23` and `_29` are not in the plan but are variants of `request_drone`: covered too. The captor is a `MarkerId(u8)` where the original keeps a word: drawn 0..255, written back only for `_18`.

### C lookups

None.

### Glitch candidates and narrowed domains

None.

### Declarations added or missing

`DroneBounds`, `DroneRequest`.

### After the review (coordinator's addendum)

`drone_k1b.toml` loads its overlays by `overlays = ["badrone", "badata"]` instead of a primary `overlay`: its 15 entries do not return when the runner's i20 sweep relocates the overlay without the player's state, which pulled the sweep under its threshold (87.6 %). The drone oracle stays at 0 mismatches.

## Wave 4c rest (g3/drone, layer L9; worker w2, session W4_P02)

The rest of `overlays/ba/drone.c`, `overlays/ba/dronemem.c` and `overlays/ba/statemem.c`: 20 originals (976 bytes), all on main now with their `#[doc(alias)]`; the three TUs are `ported` (every other function is on main from K0-a/K1b or dropped by the plan: `badrone_entrypoint_0`, `bastatemem_entrypoint_2`, `badronemem_entrypoint_2`).

The other running units (g1/party_members, g3/form_data) do not port these TUs. `HelperServices::request_drone` (g3/helpers, `state_machine/helpers.rs`, not changed) is answered by `request_drone` in `state_machine/drone.rs`, which is on main from K1b (`badrone_entrypoint_24`, `_25` and `_28` are merged into it as `DroneRequest::Look`, `Slide` and `Transform`); none of my items is needed for it. No function needed a running unit's or a later layer's function: no deferred entry, no new service trait on a wide trait.

### Functions: cases, traps, mismatches

| Original | Port | Cases | Traps | Mismatches |
|---|---|---|---|---|
| `badrone_entrypoint_2` | `Drone::look_point` | 200 | 0 | 0 |
| `badrone_entrypoint_4` | `Drone::take_request` | 200 | 0 | 0 |
| `badrone_entrypoint_6` | `call_on_arrival` | 200 | 0 | 0 |
| `badrone_entrypoint_7` | `Drone::pass_through` | 200 | 0 | 0 |
| `badrone_entrypoint_8` | `Drone::walk_request` | 200 | 0 | 0 |
| `badrone_entrypoint_9` | `Drone::rest_on_arrival` | 200 | 0 | 0 |
| `badrone_entrypoint_12` | `Drone::set_rest_on_arrival` | 204 | 0 | 0 |
| `badrone_entrypoint_13` | `Player::retarget_walk` | 209 | 0 | 0 |
| `badrone_entrypoint_14` | `walk_to` (`WalkPace::Speed`) | 281 (x4 service pairs) | 0 | 0 |
| `badrone_entrypoint_15` | `walk_to` (`WalkPace::Duration`) | 281 (x4) | 0 | 0 |
| `badrone_entrypoint_16` | `walk_to` (`WalkPace::SpeedAsDuration`) | 236 (x4) | 0 | 0 |
| `badrone_entrypoint_30` | `Player::looks_on_land` | 200 | 0 | 0 |
| `badrone_entrypoint_31` | `Drone::is_walking` | 200 | 0 | 0 |
| `badrone_entrypoint_32` | `Drone::reset` | 200 | 0 | 0 |
| `bastatemem_entrypoint_0` | `Player::hold_state_memory` | 104 | 0 | 0 |
| `bastatemem_entrypoint_1`, `_3` | `Player::release_state_memory` | 100 + 100 | 0 | 0 |
| `badronemem_entrypoint_0` | `Player::hold_drone_memory` | 101 | 0 | 0 |
| `badronemem_entrypoint_1`, `_3` | `Player::release_drone_memory` | 100 + 100 | 0 | 0 |

Specifications (generated by `scripts/gen_specs_drone.py`): `drone_rest_block.toml` (the readers, setters, `_6`, `_30`; the arrival hook is the file's callback `drone.arrival`), `drone_rest_goto.toml` (`_13`; the overlay bamovegoto runs for real, the goto block's destination is compared), `drone_rest_walk.toml` (`_14` to `_16`; the look-up and `bs_setState` run for real, the lifecycle's two services and the state scripts' getters are stubs; four service pairs), `state_memory.toml`, `drone_memory.toml`. All five list their overlays under `overlays` (plural). Adapter `actors_player_drone_rest.rs`, test `actors_player_drone_rest.rs`.

Design points:

* `walk_to<W: DroneBounds + PlayerPositionWorld>` merges `_14`, `_15` and `_16` over the existing `WalkPace`. `_16` needs the player's position (`func_8009C128`): the existing narrow trait `PlayerPositionWorld` (abilities.rs) is the extra bound, `DroneBounds` is unchanged.
* `retarget_walk` calls `physics.goto.set_destination` (`bamovegoto_entrypoint_12`, on main).
* Release of a memory (`_1` frees and clears, `_3` clears) is one assignment of `None`: the memory is owned. The adapter maps the original's size to the variant (0x20 flight, 0x1C vanish, 0x2A8 first person, 0x14 van; 0x34 the drone memory) and compares the pointer as set/NULL; the contents are not compared.
* `_16` with a speed of 0 and the player on the target is 0 / 0: outside the domain (the spec draws speeds of 0.5 to 100); the port answers NaN.

### Helpers

* `port_tests/src/actors_player_drone_rest.rs`: exposes only `SPECS` and `candidate` (no `pub const SPEC`).

### C lookups

* `func_800EEFFC` (`core2/1EC8070.c`), used by `_16`: it is the XZ length (bt-core's `length_xz`), not the 3D length the plan's C16 row implied. Found after the first oracle run of `_16` showed the 3D port off by a constant factor; fixed in `walk_to`.
* `badrone_entrypoint_14` to `_16` store the request (`+0x01`) as the plan says, not the running mode (`+0x00`): the first oracle run of the walks showed it; the C text names the field `mode` in a view struct, the plan's C8 row had it right.

### Deviations from the plan

None beyond the two lookups above. The block methods `destination`, `drag_kind`, `captor` and `clear_captor` the plan mentions have no original in this TU's rest list (K1b stores the fields in `request_drone`, its callers read the public fields); none was added.

### Glitch candidates and narrowed domains

None (no panic added, no DEVIATIONS row). Narrowed: `_16`'s speed is never 0 (see above); `_13`'s physics mode and the memory sizes are drawn from the values the port knows.

### Declarations added or missing

None added: the ports use `PlayerPositionWorld` (existing), `StateMemory`/`DroneMemory` (K0-D declarations) and `WalkPace` (existing). `StateMachineWorld::walk_to` and `retarget_walk` (outside-facing services) stay as they are; the later impl wires them to the functions above.

### Gate and oracle runs

Oracle (`actors_player_drone_rest`): 4 runs: run 1 failed (the adapter asked for the objects of scalar inputs, a stub that is no stub, the walks stored the mode instead of the request, a hex literal of the generator), run 2 failed (`_16`: the 3D length), run 3 passed with 0 mismatches in all 29 entry lines; run 4 passed again after the mutation round's fix of the adapter (the releases wrote 0 back whatever the port held, so two mutants that keep the memory survived; the adapter now writes back the old word where the port still holds a memory). Unit tests: `cargo test -p bt_game_core --lib state_machine::drone` 6 passed. clippy `-D warnings` clean in both workspaces, `cargo doc` with `-D warnings` clean, `lint_port.py` 0 findings, `check_mapping.py coverage` 0 problems, `spec_skeleton.py --check` 0 TODO markers in the five specs. rustfmt run in both workspaces before the mutation round. The full gate (`gate_full.sh 2 --no-stamp`) runs once after the last edit; its result is in the message to the coordinator (an edit of this report afterwards would change the tree).

### Deferred entries closed

None.

### Mutation check

Job file `scripts/mutants.toml` (generated by `scripts/gen_mutants_drone.py`, 39 mutants over the new code of `drone.rs` and `state_memory.rs`, one oracle target `actors_player_drone_rest` and the unit tests of `state_machine::drone`); first full job w2-0001: 37 caught, 2 survived (the two release functions keeping the memory: an adapter gap, closed as above); survivors rerun with `--only`. The final result is the tool's `result.md` of the last ticket, reported in the second message (not copied here, to keep the tree the result hashes).
