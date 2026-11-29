# Port report: `actors::player` — plan `g2/lifecycle` (wave 4c step K0-a)

Worker w2. Status: **ported 6 of 7; `func_800F44DC` deferred**. Functions of this step: 6.

## Functions: cases, traps, mismatches, fix

| Original | Rust item | Cases | Traps (expected panics) | Mismatches | Fix |
|---|---|---|---|---|---|
| `baflag_isTrue` | `PlayerFlags::get` | 505 | – | 0 | – |
| `baflag_isFalse` | `PlayerFlags::is_clear` | 505 | – | 0 | – |
| `baflag_set` | `PlayerFlags::set` | 505 | – | 0 | – |
| `baflag_clear` | `PlayerFlags::clear` | 505 | – | 0 | – |
| `func_8009AD78` | `ComponentSwitches::get` | 504 | – | 0 | – |
| `func_8009ADF0` | `ComponentSwitches::set` | 524 | – | 0 | – |

Traps are the stop points of the plan (panics of the port where the original reads beside a block); every trap case is compared with the original's outcome. Undefined results: none. Specifications: `verification/specs/bt_game_core/actors/player/lifecycle.toml`, `verification/specs/bt_game_core/actors/player/lifecycle_switches.toml`.

## Deviations from the plan

- `func_800F44DC` (`Player::set_active`) is not ported: it needs a whole `Player<W>`, which cannot be built (see the declarations).
- The switches' component index is the closed set `OptionalComponent` (2 to 14): `lifecycle_switches.toml` draws it over [2, 14].

### Module docs (provenance and equivalence decisions)

From `lifecycle/flags.rs`:

> The player flags' block `PlayerFlags` and its functions (`core2/baflag.c`).
>
> The block at +0x80 of a player: one byte per flag, which the setters store as 1 and 0. This
> step (4c K0-a) ports [`PlayerFlags::get`] (`baflag_isTrue`), [`PlayerFlags::is_clear`]
> (`baflag_isFalse`), [`PlayerFlags::set`] (`baflag_set`) and [`PlayerFlags::clear`]
> (`baflag_clear`); the clearing of all flags belongs to a later step.
>
> Equivalence decisions:
>
> * A flag beyond the block's 0x42 bytes panics (Q-4c3-6): the original reads or writes beside
> the block. No caller does it.
> * [`PlayerFlags::get`] hands the byte out as it is (O1), not as a `bool`.

From `lifecycle/switches.rs`:

> The component switches' block `ComponentSwitches` and its functions (`core2/baphysics.c`).
>
> The block at +0xC4 of a player: one byte per optional component, which the player updates
> only while it is on. This step (4c K0-a) ports [`ComponentSwitches::get`] (`func_8009AD78`)
> and [`ComponentSwitches::set`] (`func_8009ADF0`); the clearing belongs to a later step.
>
> Equivalence decisions:
>
> * The component is the [`OptionalComponent`] of the block's slots 2 to 14; the original takes
> any index and the callers pass those.
> * [`ComponentSwitches::set`] stores the low byte of its argument (O1), not a `bool`.

## C lookups

`core2/baflag.c`, `core2/baphysics.c`.

## Glitch candidates and narrowed domains

None.

## Declarations added or missing

**Missing:** a way to construct a `Player<W>` (94 fields, no constructor; 65 of its block types have no `Default`). This blocks `func_800F44DC` here.

## Deferred entries closed

Not closed. `func_800F44DC` waits for a `Player` constructor (a K0-D follow-up); see the final answer.

## Gate and oracle runs

- `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` (1279 crate unit tests), `python3 -B tools/lint_port.py` (0 findings), `python3 -B tools/check_mapping.py tree` and `coverage` (0 problems), `python3 -B tools/spec_skeleton.py --check` (0 markers), `cargo doc --no-deps -p bt_game_core` with `RUSTDOCFLAGS=-D warnings`: all pass.
- Runner: `cargo fmt`, `cargo clippy --release --all-targets -- -D warnings`, `cargo test --release -p port_tests --test actors_player_lifecycle -- --nocapture`: pass, 0 mismatches in every row above (500 cases per row at least).
- The whole suite (`gate_full.sh 2 --no-stamp`) and the mutation job run once for all 19 plans of this step; their results are in the final answer to the coordinator.

## Wave 4c step K0-E

`set_active` (`func_800F44DC`) is ported as a free function over `PlayersState + CameraWorld` in `lifecycle.rs`; oracle specification `lifecycle_player.toml` (306 cases, 0 mismatches). `Player::new` and the `Default`s of the blocks are the constructor of the step. See `actors_player_k0e_4c.md`.

## Wave 4c step K1a

Five functions in `lifecycle.rs`: `draw_overlays` (`func_80098BE0`, `core2/1E72180.c`), `place` (`func_800F452C`) and the `Player<W>` methods `set_control_lock_at` (`func_800F45B0`), `set_rotation` (`func_800F45E0`) and `move_to` (`func_800F4648`) (`core2/1ECD170.c`). Specifications: the new `lifecycle_world.toml` (the four of `core2/1ECD170.c`) and `lifecycle_overlays.toml`; adapter `actors_player_lifecycle_player.rs` (extended: `world_call`, `overlays_call`, the worlds `PlaceWorld` and `OverlaysWorld`; generated macros `k1a_camera_world_place`, `k1a_lifecycle_world_place`, `k1a_gfx_world_overlays`).

| Original | Rust item | Cases | Traps | Mismatches |
|---|---|---|---|---|
| `func_80098BE0` | `draw_overlays` | 500 | 0 | 0 |
| `func_800F452C` | `place` | 509 | 0 | 0 |
| `func_800F45B0` | `Player::set_control_lock_at` | 554 | 0 | 0 |
| `func_800F45E0` | `Player::set_rotation` | 505 (6 b10) | 0 | 0 |
| `func_800F4648` | `Player::move_to` | 509 | 0 | 0 |

Mismatches found while writing the specifications: the copy and normalising helpers the setters call (`func_800EE7F8`, `func_800EFD24`, `func_800136D0`) had to be allowed (first runs: all cases of `place`, `set_control_lock_at`, `set_rotation` left allowed code); the overlay stubs must not be listed as `overlays` (then the original runs the overlay instead of the stub); `func_800F45E0` has the known subnormal difference of the pitch setter (`b10`, 6 cases).

### Deviations from the plan

- F6: `draw_overlays<W: PlayersState + CameraState + GfxWorld + OverlayWorld>(world, player)`. The egg cursor's draw (`_baeggcursor_entrypoint_1`, group 6) and the first person's overlay (`_bsfirstp_entrypoint_37`, 4d) have no home yet: the new trait `OverlayWorld` (`lifecycle.rs`, two methods) stands for them until their owners are ported. `view_is_shown` runs for the player's own slot word (+0x184), not the argument, as the original does.
- F11: `place<W: PlayersState + LifecycleWorld + CameraWorld>(world, player, position)`: the collision and the water updates are `run_step(CollisionUpdate)`, `run_step(WaterUpdate)` (`func_80095C94`, `func_800A10A0`); the camera's two functions are `CameraWorld::reset_player_camera` (`func_800A4030`; the trait's one method for the three resets of its doc) and `update_player_camera` (`func_800A4B08`) on the player's region tracker and camera control, which the player lends for the call (`mem::take` and put back).
- F12: `func_800F45B0`'s declaration in the decompilation is wrong (`Actor*, Gfx**, Mtx**`); its callers pass a lock and a point: `set_control_lock_at(lock: ControlLock, target: &Vec3)` (the target is never NULL here). `func_800F457C` (`set_control_lock`) is not in this unit (group 3's pop).

### C lookups

`func_800F452C`, `func_800F45B0`, `func_800F4648` (`core2/1ECD170.c`) and `func_80098BE0` (`core2/1E72180.c`), for the order of the calls and the K&R registers; the callers of `func_800F45B0` (`overlays/ba/duo.c`) for its real arguments.

### Glitch candidates and narrowed domains

`set_control_lock_at` panics at a full stack (count 8: the K0 push reaches beside the block): the count is drawn 0 to 7. `draw_overlays` panics for a slot outside 0 to 7 (`view_is_shown`): drawn 0 to 7. The lock is drawn 0 to 255 (its low byte).

### Declarations added or missing

`lifecycle::OverlayWorld` (trait, two methods).

## Wave 4c step K1b

Plan `g2/lifecycle`: 1 function (`Player::set_control_lock`).

### Functions: cases, traps, mismatches

| Original | Rust item | Cases | Traps | Undefined | Mismatches |
|---|---|---|---|---|---|
| `func_800F457C` | `Player::set_control_lock` | 506 | 0 | 0 | 0 |

### Deviations from the plan

None.

### C lookups

None.

### Glitch candidates and narrowed domains

None.

### Declarations added or missing

None.

## Wave 4c rest (g2/lifecycle, layer L5)

Worker w2, port branch `port/w4c-rest-g2-lifecycle`, runner branch `worker/w4c-rest-g2-lifecycle`. Ports the rest of `g2/lifecycle`: **10 functions, 2656 bytes** (the list sent to the coordinator at the start): `func_80098BA8` (56), `func_80098C48` (540), `func_80098E64` (824), `func_8009919C` (20), `func_800991B0` (916), `baflag_clearAll` (80), `func_8009AD90` (96), `func_800F3880` (40), `func_800F4524` (8), `func_800F468C` (76). Already on main with an alias and left out: `func_80098BE0`, the four flag accessors, `func_8009AD78`, `func_8009ADF0`, `func_800F43A8`, `func_800F44DC`, `func_800F452C`, `func_800F457C`, `func_800F45B0`, `func_800F45E0`, `func_800F4648`. Dropped by the plan (D-20): `func_80098BA0`, `baflag_getStuctSize`, `func_8009AD70`, `func_8009AE00`, `func_800F4354`, `func_80099544`, `func_800F46D8`, `func_8009AD88` (kept only as the step `SwitchesFree`). Not this plan: `func_800F47C0` (the api's registration).

Files: `crates/bt-game-core/src/actors/player/lifecycle.rs` (the drivers, `DriverWorld`, the three lists as const slices, `Player::set_in_transition`, 12 unit tests), `lifecycle/flags.rs` (`PlayerFlags::clear_all`), `lifecycle/switches.rs` (`ComponentSwitches::clear`). Specifications: `lifecycle.toml` and `lifecycle_switches.toml` (one entry each), new `lifecycle_driver.toml`, `lifecycle_driver_player.toml`, `lifecycle_driver_held.toml`, `lifecycle_driver_late.toml` (generated by `scripts/mkdriver.py`). Runner (`port_tests` only): new adapter `actors_player_lifecycle_driver.rs`, generated step table `actors_player_lifecycle_steps.rs`, extended `actors_player_lifecycle.rs` (`SPECS`, the flag and switch entries) and `actors_player_handover.rs` (`read_record`/`write_record` are `pub(crate)`). Fragments: `mapping.toml` (four TU entries: `1E72180.c` and `baflag.c` to `ported`), `decomp_notes.md` (nine rows). No `lib_rs.txt`, `types.toml`, `deviations.md` or `deferred.toml`: no new module, no type of `types.toml`, no new panic, no deferred entry involved.

### Functions: cases, traps, mismatches

| Original | Rust item | Cases | Traps | Mismatches |
|---|---|---|---|---|
| `func_80098BA8` | `draw_player` | 1504 | 0 | 0 |
| `func_80098C48` | `init_player` | 1500 | 0 | 0 |
| `func_80098E64` | `free_player_blocks` (+ `expire_golden_goliath`, `hand_over`) | 1500 | 0 | 0 |
| `func_8009919C` | `defer_call` | 1520 | 0 | 0 |
| `func_800991B0` | `update_player_blocks` | 1500 | 0 | 0 |
| `baflag_clearAll` | `PlayerFlags::clear_all` | 500 | 0 | 0 |
| `func_8009AD90` | `ComponentSwitches::clear` | 500 | 0 | 0 |
| `func_800F3880` | `free_player` | 1500 | 0 | 0 |
| `func_800F4524` | `Player::set_in_transition` | 1505 | 0 | 0 |
| `func_800F468C` | `update_player` | 1500 + 1500 (world held) + 1500 (world loading) | 0 | 0 |

Every step of the three lists is a stub at the step's original, logged with the player's pointer (`original_of`, generated from the lists); the tests the driver makes itself are stubs of the world's services with random answers (`func_8008DAA8`, `func_800A81C4`, `func_800EA068` once per call, `func_800DA298`, `func_8008E454`, `func_800D3E40`) or real functions (the control mask `func_80091E80`, the switches `func_8009AD78`, the lock stack `func_8008E124`, the state and its table, the hand-over's setters, the state timers, the shoes' mode). The hand-over record and the state table are state words. The deferred call is the callback `deferred.call` of the file. The world's state (`func_800EA09C`) is a stub with the fixed value 2 (`lifecycle_driver_player.toml`), 1 (`_held`) and 3 (`_late`).

### Deviations from the plan

- **C3, the deferred call: call, then clear** (the plan says read, clear, call). The machine code at the end of `func_800991B0` is `jalr v1` followed by `sw zero, 0(t2)` after reloading `+0xB8` (disassembly at `0x80099510`): a hook that defers another call loses it. Ported as the original, with a unit test.
- **C5, the draw's guard is the control mask's bit 1** (`func_80091E80(player, 1)`), not the component switch 1 of the plan's text.
- **C2, the state change before the 34 steps is `bs_setState(player, 0x5A)`** (`DriverWorld::set_state`), not `force_state(0x5A)`.
- **C2, the golden goliath's unpark** runs after `set_transformation(MUMBO)` and `func_800F8EBC` reads the transformation of the slot then, so it unparks the member of the *new* transformation (Mumbo), not the golden goliath's. The port does what the original does; the plan's sentence names the wrong member.
- **Bounds.** The plan's T4 `DriverBounds` is the narrow trait `DriverWorld` (ten methods: `is_controlled`, `set_shoes`, `may_move`, `draw_model`, `set_state`, `game_flag`, `cheat_on`, `map_has`, `warp_leaves_level`, `world_state`, `unpark_player` is the eleventh) with a blanket impl over the wide traits (`PartyWorld`, `AbilitiesWorld`, `PlayerInputWorld`, `AppearanceWorld`, `StateMachineWorld`, `ProgressWorld`, `CheatTablesQuery`, `ManagerState`, `ManagerWorld`), as `DeathWorld` and `Noticeability` do: the adapter implements the narrow trait. The drivers' bound is `PlayersState + LifecycleWorld + DriverWorld`.
- **C8, the player's memory.** `free_player` frees the blocks and then empties the roster's slot (the box is the heap block, D-20); the callers' own `slots[..] = None` stays. The adapter logs the original's `heap_free` when the slot is empty.
- **`set_transformation` and `unpark_player` go through `LifecycleWorld::set_transformation` and `DriverWorld::unpark_player`** (the plan: the free's own calls), so that the oracle stubs `func_800A3410` and `func_800F8EBC` and the egg selection's and appearance's blocks are not part of the case.
- No other deviation; the names, the signatures (`init_player`, `free_player_blocks`, `update_player_blocks`, `defer_call`, `draw_player`, `free_player`, `update_player`) and the cut are the plan's. `SwitchesFree` (the empty `func_8009AD88`) stays one of the 34 steps for the stub log.

### C lookups

`func_800991B0` (the end of the update: disassembly at `0x80099510` for the order of the call and the clear); `func_800F468C`, `func_800F3880`, `func_800F4524` (their C bodies: the K&R calls and the `flag++`); `func_80098BA8` (the control mask's bit 1); `func_80098E64` (the order of the setters and of `func_800F8EBC` after `func_800A3410`); `baflag_clearAll` and `func_8009AD90` (the loops). Four differ from the plan (see the deviations): C3's order, C5's guard, C2's state call and C2's member.

### Glitch candidates and narrowed domains

None new. The free panics, as the existing getters do, for a state beyond the state table (Q-4c3-6) and the update for an empty control-mask stack (R-4.11); the oracle's domain keeps the state 0 to 400 (the table has 401 rows) and the stack count 1 to 3.

### Declarations added or missing

New: trait `DriverWorld` (`lifecycle.rs`), `init_player`, `free_player_blocks`, `update_player_blocks`, `defer_call`, `draw_player`, `free_player`, `update_player`, `Player::set_in_transition`, `PlayerFlags::clear_all`, `ComponentSwitches::clear`; private consts `INIT_HEAD`, `INIT_TAIL`, `FREE_STEPS`, `MAP_OPTION_8`, `UPDATE_GAME_FLAG`, `REGENERATION_CHEAT`, `FREED_STATE`. Missing names (provisional here, `MAP_OPTION_8`: the map option bit 8; `REGENERATION_CHEAT`: the cheat 4; `UPDATE_GAME_FLAG`: the game flag 0x6B5): the owners of `MapOptions`, `Cheat` and the game flags name them. No type of `types.toml`. TU entries `core2/1E72180.c` and `core2/baflag.c` to `ported` (every function is on main or dropped); `core2/1ECD170.c` and `core2/baphysics.c` stay `in_progress` (other plans' functions) with one sentence each.

### Deferred entries closed

None (no entry of `mapping/deferred.toml` names these functions).

### Helpers

`actors_player_lifecycle_steps.rs` (the generated table of the steps' originals, no SPEC and no candidate). The adapter `actors_player_lifecycle_driver.rs` has its specifications in `SPECS` of `actors_player_lifecycle.rs`.

### Unit tests

12 new in `lifecycle.rs` (the init's order and its alive/deferred stores, the free's order, the goliath's expiry and its negative, the controlled free's shoes and class hand-over, the update's gate, steps and switches, the deferred call's single call and its clear after the call, a hook that defers again, the roster's three conditions, the draw's mask bit, the free of a player) and one for `PlayerFlags::clear_all` (byte 0 kept), one extension for `ComponentSwitches::clear`.

### Findings

- The plan's C3, C5 and two of C2's statements differ from the machine code (see the deviations); the port follows the machine code.
- The lists have 61, 34 and 46 steps as `LifecycleStep` already declares; the free's 34th step is the empty `func_8009AD88`.
- The oracle cannot see the order of the deferred word's clear against the init's first four steps, nor the alive byte against the free's steps (the steps are stubs): both are checked by unit tests (m003, m069).

### Gate and oracle runs

Oracle runs of `actors_player_lifecycle` for this unit: 3 (the first build took about 20 minutes behind other jobs; the first run showed the bashoes entry points under their overlay names and the missing `allow` entries, the second the alive byte's read-back, the third was green). The final gate `gate_full.sh 2 --no-stamp` runs after the last edit; its result is in the final message.

### Mutation

Round 1 (`w2-0001`, 156 mutants, `scripts/mutants.toml` from `scripts/gen_mutants.py`): 151 caught, 2 caught-unit, 2 survived, 1 build-error. caught-unit: m003 (the deferred word cleared before the init's head: the head's steps are stubs, so only the unit test sees it) and m069 (the alive byte cleared before the free's steps: same). Survivors: m042 (the explicit `set_boots_time(0.0)` of the hand-over removed: equivalent, `func_8009E880` has just zeroed the time and nothing in between changes it; the original's second store is kept; marked `expect = "equivalent"`) and m133 (the deferred word cleared before the call: the oracle's hook is a stub that cannot defer again; closed by the unit test of the hook that defers again, now caught-unit). m144 was a build-error (`>=` on `WorldState`), regenerated as a comparison of the halfwords. Round 2 (`w2-0002`, `--only m003,m042,m069,m133,m144`): result in the second message.
