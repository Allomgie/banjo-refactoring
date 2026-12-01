# Port report: `actors::player` — plan `g2/input` (wave 4c step K0-a)

Worker w2. Status: **ported (15 of 15)**. Functions of this step: 15.

## Functions: cases, traps, mismatches, fix

| Original | Rust item | Cases | Traps (expected panics) | Mismatches | Fix |
|---|---|---|---|---|---|
| `bakey_setState` | `Buttons::set_lock` | 506 | – | 0 | – |
| `bakey_func_80091964` | `Buttons::clockwork_hold` | 500 | – | 0 | – |
| `bakey_getControllerIndex` | `Buttons::controller` | 500 | – | 0 | – |
| `bakey_setControllerIndex` | `Buttons::set_controller` | 503 | – | 0 | – |
| `bakey_held` | `Buttons::held` | 504 | – | 0 | – |
| `bakey_pressed` | `Buttons::pressed` | 504 | – | 0 | – |
| `bakey_getBitfield` | `Buttons::all_locked` | 500 | – | 0 | – |
| `bastick_getAngle` | `Stick::angle` | 500 | – | 0 | – |
| `bastick_distance` | `Stick::distance` | 500 | – | 0 | – |
| `bastick_getX` | `Stick::x` | 500 | – | 0 | – |
| `bastick_getY` | `Stick::y` | 500 | – | 0 | – |
| `bastick_func_8009F1A4` | `Stick::is_frozen` | 500 | – | 0 | – |
| `bastick_func_8009EEF8` | `Stick::clockwork_hold` | 500 | – | 0 | – |
| `bastick_func_8009F18C` | `Stick::set_frozen` | 504 | – | 0 | – |
| `bastick_setZoneMax` | `Stick::set_zone_max` | 518 | – | 0 | – |

Traps are the stop points of the plan (panics of the port where the original reads beside a block); every trap case is compared with the original's outcome. Undefined results: none. Specifications: `verification/specs/bt_game_core/actors/player/input.toml`, `verification/specs/bt_game_core/actors/player/input_mask.toml`, `verification/specs/bt_game_core/actors/player/input_stick.toml`.

## Deviations from the plan

- `held` and `pressed` ask the history through `bt_input::mapping`'s `func_800BCE84` / `func_800BD030`. The statics those call have no ELF symbol and lie in another TU than `bakey.c`, which the harness cannot let run, so the callees are **stubbed** (`random_bool`) and the adapter hands the port a history that answers the stub's value. The history's own equivalence is bt_input's specification's. The adapter asks the stub only while the button's last lock is free, as the original does.
- The mask of locked buttons (+0x04) is no field of the port (plan §3). `input.toml` keeps it in step in the adapter (a refused one-frame lock stores nothing, the mask included); `input_mask.toml` answers `bakey_getBitfield` from locks built out of the mask's bits (the mask is drawn over the fourteen bits).
- `setControllerIndex` stores the low byte (the history goes live); `ButtonLock::from_raw` is the door that panics for a lock outside 0 to 2 (no caller passes one).

### Module docs (provenance and equivalence decisions)

From `input/buttons.rs`:

> The button layer (`Buttons`).
>
> Provenance: `core2/bakey.c`, plan `4c/g2/input.md` F3 to F6 (B3 to B8). This step (4c K0-a)
> ports the block's accessors and queries: [`Buttons::set_lock`] (`bakey_setState`),
> [`Buttons::all_locked`], [`Buttons::clockwork_hold`], [`Buttons::controller`],
> [`Buttons::set_controller`], [`Buttons::held`] and [`Buttons::pressed`]. The constructor, the
> update and the other queries are other steps'.
>
> Equivalence decisions:
> - The original keeps a mask of the locked buttons beside the locks (+0x04); it is derived
> here ([`Buttons::all_locked`] asks the locks), input.md §3.
> - The lock is a closed enum; `bakey_setState` takes an `int`, [`ButtonLock::from_raw`] is the
> door and panics for a value outside 0 to 2 (no caller passes one: O5).
> - `held` and `pressed` read `previous_locks`, not `locks`: a lock set this frame takes effect
> after the next update (B8).

From `input/stick.rs`:

> The stick (`Stick`).
>
> Provenance: `core2/bastick.c`, plan `4c/g2/input.md` F11 and F13 (K3, K5, K7). This step
> (4c K0-a) ports the plain accessors: [`Stick::angle`], [`Stick::distance`], [`Stick::x`],
> [`Stick::y`], [`Stick::is_frozen`], [`Stick::clockwork_hold`], [`Stick::set_frozen`] and
> [`Stick::set_zone_max`]. The zone machinery and the update are other steps'.
>
> Equivalence decisions:
> - The two flag setters store the low byte of their `int` (O1).
> - `bastick_setZoneMax` indexes the five bounds with any `int`; the original writes beside the
> array into the block for an index past 4 (no caller passes one), the port panics with a
> message of its own (K5, a stop).

## C lookups

`core2/bakey.c`, `core2/bastick.c`; the callee `func_800BCE84`'s helper at 0x800BCCC0 has no symbol (seen in the ELF's disassembly).

## Glitch candidates and narrowed domains

A zone index past 4 in `setZoneMax` panics in the port (the original writes beside the array into the block; no caller passes one). The locks are drawn over the closed set 0 to 2.

## Declarations added or missing

None missing.

## Deferred entries closed

None: the plan names no entry of `mapping/deferred.toml` for these functions.

## Gate and oracle runs

- `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` (1279 crate unit tests), `python3 -B tools/lint_port.py` (0 findings), `python3 -B tools/check_mapping.py tree` and `coverage` (0 problems), `python3 -B tools/spec_skeleton.py --check` (0 markers), `cargo doc --no-deps -p bt_game_core` with `RUSTDOCFLAGS=-D warnings`: all pass.
- Runner: `cargo fmt`, `cargo clippy --release --all-targets -- -D warnings`, `cargo test --release -p port_tests --test actors_player_input -- --nocapture`: pass, 0 mismatches in every row above (500 cases per row at least).
- The whole suite (`gate_full.sh 2 --no-stamp`) and the mutation job run once for all 19 plans of this step; their results are in the final answer to the coordinator.

## Wave 4c step K1a

Two functions: `bakey_func_80091C14` (`core2/bakey.c`, `Buttons::lock_all` in `input/buttons.rs`) and `bastick_resetZones` (`core2/bastick.c`, `Stick::reset_zones` in `input/stick.rs`). Specifications: entries added to `input.toml` and `input_stick.toml` (the K0 callees `bakey_setState` and `bastick_setZoneMax` run for real); adapter `actors_player_input.rs` (extended; for `lock_all` the adapter keeps the original's mask of locked buttons in step, store by store).

| Original | Rust item | Cases | Traps | Mismatches |
|---|---|---|---|---|
| `bakey_func_80091C14` | `Buttons::lock_all` | 503 | 0 | 0 |
| `bastick_resetZones` | `Stick::reset_zones` | 500 | 0 | 0 |

### Deviations from the plan

- K5: `reset_zones` stores the five bounds as an array (the plan's `set_zone_max` calls, merged: the indices are literals 0 to 4, the panic of an index past 4 cannot occur).
- B5: `lock_all(lock: i32)` calls `set_lock` for the 14 buttons in ascending order (the lock outside 0 to 2 panics at the first call, as in `set_lock`).

### C lookups

None beyond the two bodies.

### Glitch candidates and narrowed domains

None new: the lock is drawn 0 to 2 (the domain of the closed `ButtonLock`, as `set_lock`'s).

### Declarations added or missing

None.


## Wave 4c rest

Worker w2 (W4_P02). Status: **ported (56 of 56)**: the rest of `g2/input` (layer L6): `core2/bakey.c` (11), `core2/bastick.c` (13), `core2/bainput.c` (28), `overlays/ba/motor.c` (4); 4288 bytes. Branches `port/w4c-rest-g2-input` and `worker/w4c-rest-g2-input`.

### Files and fragments

- Port: `input/buttons.rs`, `input/stick.rs`, `input/intents.rs`, `input/rumble.rs` (the rest added to the files of K0-a/K1a; `input.rs` unchanged). Unit tests: 27 in `actors::player::input`.
- Specifications (`verification/specs/bt_game_core/actors/player/`): `input_rest_bakey.toml`, `input_rest_bakey_stick.toml`, `input_rest_update.toml`, `input_rest_stick.toml`, `input_rest_stick_pop.toml`, `input_rest_stick_zone.toml`, `input_rest_stick_world.toml`, `input_rest_intents.toml` (with focus entries: the held and tap counts 6 to 10 pinned, the button pressed), `input_rest_update_intents.toml`, `input_rest_motor.toml` (overlay `bamotor`). Generated by `scripts/mkspecs.py` of the worker.
- Adapters: `port_tests/src/actors_player_input.rs` (the new specs in `SPECS`; the functions of the rest go to the helper), `actors_player_input_rest.rs`, `actors_player_input_world.rs`. `port_tests/src/lib.rs` was edited locally (two `pub mod` lines) to compile.
- Fragments (`integration/`): `lib_rs.txt`, `mapping.toml` (the four TUs `ported`), `types.toml` (ButtonLock, StickZones), `deviations.md`, `decomp_notes.md`. No `deferred.toml`, no `cargo_deps.txt`.
- Gate commands: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`, `check_mapping.py tree|coverage`, `lint_port.py`, `spec_skeleton.py --check` on every new spec, `RUSTDOCFLAGS="-D warnings" cargo doc --no-deps -p bt_game_core`; runner repo: `cargo fmt`, `cargo clippy --release --all-targets -- -D warnings`, the oracle test; `gate_full.sh 2 --no-stamp`.

### Functions: cases, traps, mismatches, fix

Entries of one original (focus entries) are summed.

| Original | Rust item | Cases | Traps (expected panics) | Mismatches | Fix |
|---|---|---|---|---|---|
| `bakey_heldCount` | `Buttons::held_frames` | 506 | – | 0 | – |
| `bakey_released` | `Buttons::released` | 506 | – | 0 | – |
| `bakey_newlyReleased` | `Buttons::just_released` | 506 | – | 0 | – |
| `bakey_releaseCount` | `Buttons::released_frames` | 506 | – | 0 | – |
| `bakey_func_80091940` | `Buttons::state_frames` | 518 | – | 0 | – |
| `bakey_func_8009191C` | `Buttons::was_pressed` | 518 | – | 0 | – |
| `bakey_func_80091C74` | `Buttons::set_clockwork_hold` | 505 | – | 0 | – |
| `bakey_init` | `Buttons::new` | 500 | – | 0 | – |
| `bakey_free` | `Buttons::free` | 500 | – | 0 | – |
| `bakey_getStick` | `Buttons::stick` | 500 | – | 0 | – |
| `bakey_update` | `update_buttons` | 800 | – | 0 | – |
| `bastick_updateZone` | `Stick::update_zone` | 2300 | – | 0 | – |
| `bastick_calculateZonePosition` | `position_in_zone` | 836 | – | 0 | – |
| `bastick_getZone` | `Stick::zone` | 800 | – | 0 | – |
| `bastick_getZonePosition` | `Stick::zone_position` | 800 | – | 0 | – |
| `bastick_reset` | `Stick::reset` | 800 | – | 0 | – |
| `bastick_func_8009F198` | `Stick::set_clockwork_hold` | 805 | – | 0 | – |
| `bastick_func_8009F258` | `Stick::set_three_zones` | 800 | – | 0 | – |
| `bastick_func_8009F2A4` | `Stick::set_three_zones_wide` | 800 | – | 0 | – |
| `bastick_pushZone` | `Stick::push_zones` | 800 | – | 0 | – |
| `__bastick_zoneCopy` | `Stick::push_zones` | 800 | – | 0 | – |
| `bastick_popZone` | `Stick::pop_zones` | 500 | – | 0 | – |
| `bastick_update` | `update_stick` | 800 | – | 0 | – |
| `bastick_getAngleRelativeToBanjo` | `stick_angle_in_view` | 800 | – | 0 | – |
| `bainput_should_beak_barge` | `wants(BeakBarge)` | 3000 | – | 0 | – |
| `bainput_should_beak_bust` | `wants(BeakBuster)` | 3000 | – | 0 | – |
| `bainput_should_enter_first_person` | `wants(EnterFirstPerson)` | 3000 | – | 0 | – |
| `bainput_should_exit_first_person` | `wants(ExitFirstPerson)` | 3000 | – | 0 | – |
| `bainput_should_rotate_camera_left` | `wants(RotateCameraLeft)` | 3000 | – | 0 | – |
| `bainput_should_rotate_camera_right` | `wants(RotateCameraRight)` | 3000 | – | 0 | – |
| `bainput_should_poop_egg` | `wants(PoopEgg)` | 3000 | – | 0 | – |
| `bainput_should_shoot_egg` | `wants(ShootEgg)` | 3000 | – | 0 | – |
| `bainput_should_feathery_flap` | `wants(FeatheryFlap)` | 3000 | – | 0 | – |
| `bainput_func_80097DF4` | `wants(AirFlap)` | 3000 | – | 0 | – |
| `bainput_should_flap_flip` | `wants(FlapFlip)` | 3000 | – | 0 | – |
| `bainput_func_80097E74` | `wants(Glide)` | 3000 | – | 0 | – |
| `bainput_func_80097EC8` | `wants(PackWhack)` | 3000 | – | 0 | – |
| `bainput_func_80097F08` | `wants(RatATatRap)` | 3000 | – | 0 | – |
| `bainput_should_dive` | `wants(Dive)` | 3000 | – | 0 | – |
| `bainput_func_80097FB8` | `wants(WingWhack)` | 3000 | – | 0 | – |
| `bainput_func_8009803C` | `wants(TalonTorpedo)` | 3000 | – | 0 | – |
| `bainput_should_trot` | `wants(TalonTrot)` | 3000 | – | 0 | – |
| `bainput_should_wonderwing` | `wants(Wonderwing)` | 3000 | – | 0 | – |
| `bainput_func_80097B28` | `holds_r(7)` | 9000 | – | 0 | – |
| `bainput_func_80097B4C` | `holds_r(9)` | 9000 | – | 0 | – |
| `bainput_func_80097C7C` | `tapped_r(Nine)` | 9000 | – | 0 | – |
| `bainput_func_80097D28` | `tapped_r(Seven)` | 9000 | – | 0 | – |
| `bainput_isEnabled` | `ActionInput::is_enabled` | 1503 | – | 0 | – |
| `bainput_enable` | `ActionInput::enable` | 1506 | – | 0 | – |
| `bainput_init` | `ActionInput::new` | 1500 | – | 0 | – |
| `bainput_setDiveCooldown` | `ActionInput::set_dive_cooldown` | 1512 | – | 0 | – |
| `bainput_update` | `update_intents` | 500 | – | 0 | – |
| `bamotor_entrypoint_0` | `rumble(Constant)` | 642 | – | 0 | – |
| `bamotor_entrypoint_1` | `rumble(Fading)` | 852 | – | 0 | – |
| `bamotor_entrypoint_2` | `rumble(Forced)` | 852 | – | 0 | – |
| `bamotor_entrypoint_3` | `rumble(Envelope)` | 87036 | – | 0 | – |

### Mutation

- Full job **w2-0001** (`workers/w2/mut/w2-0001/result.md`): 180 mutants, 169 caught, 11 survived. Survivors, and what closed them:
  - s045 (zone: the lower bound belongs to the zone): equivalent. A zone after the first is reached only when every earlier bound lies below the distance, so the distance never equals the lower bound of a zone it reaches; the dead-zone test cuts the first zone off at its lower bound. Carries `expect = "equivalent"`.
  - s065 (clamp at 1.0 inclusive): equivalent, a distance of exactly 1.0 is set to 1.0. `expect = "equivalent"`.
  - s066 (clamped to 0.5): a gap, closed: the update's spec now draws the frozen, hold and fresh bytes mostly 0 and the control mask mostly with the R-tap bit.
  - i125 (glide: the press edge): a gap in the adapter, closed: the history that answers the hold query is down but not newly pressed (and the press query's false answer is down but not new), so a press test and a hold test differ.
  - i135 (dive: a negative cooldown also allows): a gap, closed: negative cooldowns in the layout.
  - i146 (torpedo: the state starts at 1): equivalent, the inventory's take writes the state on every call. `expect = "equivalent"`.
  - i147, i148 (torpedo: item 71, four of it): the oracle's world had the literals 70 and 5; the trait method now takes item and amount, the adapter passes what the port passes.
  - i168 to i170 (the R button and the state asked by the tap's history reads, in the blanket impl): no oracle path (the oracle's world implements `TapChecks` itself); the two reads are now the functions `r_released_now` and `r_held_before`, which a unit test covers.
- Survivor rounds **w2-0002** and **w2-0003** (the eleven survivors on the final tree): w2-0003 is the last submit, after this report: 5 caught by the oracle, 3 caught by the unit test, 3 expected-equivalent, 0 survived. The last line of its result reads "source hash of the result = source hash of the final tree: yes".
- Not mutated: the blanket impls that forward to the production worlds (`RumbleChannels for W: EngineWorld + HasRumble`, `TorpedoInventory for W: AbilitiesWorld`, `TapChecks for W: PlayerWorld`): the oracle's world implements the narrow traits itself, so no oracle path leads through them (open question below).

### Findings

- The history queries cannot run for real in the oracle: `func_800BCE84` and its neighbours call `static` helpers of their TU (`core2/1E965B0.c`) that no `allow` can name (the whole TU is allowed only for the function's own TU). The history's functions are stubbed, as K0-a did for `bakey_held` and `bakey_pressed`. For the wrappers and for the intents' first query the adapter asks the stub at the point the original does and gives the port a history that answers alike. For the R taps, whose history reads come last, `TapChecks` got two methods (`tap_released_now`, `tap_held_before`) so the adapter can answer at the right place in the log.
- `bakey_init` and `bakey_free` run with the served heap; the history is the heap block of 156 bytes.
- The mask of locked buttons (+0x04) is derived in the port; the adapter models it for `bakey_update` (0 mismatches with the original's `bakey_setState`).
- `bainput_should_rotate_camera_right` returns the latch bit (2), `…_left` 0 or 1; the port returns `bool`, the adapter turns it back.

### Decisions to check

1. The history queries are stubbed (above), the history behind them is the TU of `bt_input::mapping`, covered by its own specification.
2. `TapChecks` carries two history reads for the oracle's sake; the blanket impl answers them from the player's `Buttons`.
3. `Buttons::state_frames` returns the callee's count (`u32`, compared signed by the callers), `bakey_func_8009191C` returns the answer (`bool`), though the decompilation says void.
4. `Stick::push_zones`/`pop_zones`: the third place is the zones themselves; beyond it, and a pop at count 0, panic (K6).
5. `position_in_zone` and `Stick::update_zone` are public (`update_zone` is also a function of the original, `bastick_updateZone`).

### Open questions

- The forwarding blanket impls (rumble, torpedo, taps) have no oracle or unit test of their own; a world of the game will be the first caller. A mutation of them would survive.

### Helpers

New `port_tests/src` modules without `pub const SPEC: `: `actors_player_input_rest` (the adapters of the rest, called from `actors_player_input`), `actors_player_input_world` (the world of the input adapters).

### Deviations from the plan

- **K6 / Q-4c2-9:** the plan's push and pop; done as there (panics with unique messages), plus the third place being the zones themselves, as the original's copy does. Evidence: `bastick_pushZone` 800 cases and `bastick_popZone` 500, 0 mismatches.
- **F14 to F18:** `TorpedoInventory::torpedo_take` takes the item and the amount (the plan's trait had the literals), so the oracle sees what the port asks (mutants i147, i148).
- **Spec guidance §9:** the plan allowed the history's functions for real; they are stubbed (finding above).
- No other deviation.

### C lookups

None. The functions were read from the assembly of the build (`objdump`).

### Glitch candidates and narrowed domains

| Function | Panic message | DEVIATIONS row |
|---|---|---|
| `bastick_pushZone` | "bastick_pushZone: the saved place {n} lies beyond the block" (count 3 or more) | yes |
| `bastick_popZone` | "bastick_popZone: nothing is saved" (count 0), "bastick_popZone: the saved place {n} lies beyond the block" (count above 3) | yes |
| `bainput_isEnabled`, `bainput_enable`, `__bainput_isEnabled`, `__bainput_enable` | "bainput: the intent {id} is none of 0 to 31" | yes |
| `bastick_getAngleRelativeToBanjo` | "stick_angle_in_view: the player has no view" | yes |

Narrowed domains: the saved count 0 to 2 for a push, 1 to 3 for a pop; the control mask's count 1 to 3; zone ids 0 to 4; intent ids 0 to 31; a button 0 to 13; the history ring of two entries where the stick pair is read (`bakey_getStick`, `bastick_update`).

### Deferred entries closed

None; nothing in this unit needed `g2/spawn` or `g4/collision`.

### Gate and oracle runs

Oracle runs: 6 (the first five brought the entries to 0 mismatches, the sixth is on the final specifications: 113 entry lines, 0 mismatches). Mutation: w2-0001, w2-0002, w2-0003. Gate: `gate_full.sh 2 --no-stamp` after the last edit (result in the final message).

### Declarations added

Types: `ButtonLock`, `StickZones` (`integration/types.toml`). Specifications: ten files above. No functions declared missing.
