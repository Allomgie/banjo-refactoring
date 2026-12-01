# Port report: `actors::player` — plan `g3/helpers` (wave 4c step K0-a)

Worker w2. Status: **ported (1 of 1)**. Functions of this step: 1.

## Functions: cases, traps, mismatches, fix

| Original | Rust item | Cases | Traps (expected panics) | Mismatches | Fix |
|---|---|---|---|---|---|
| `func_8009F3BC` | `fall_time` | 500 | – | 0 | – |

Traps are the stop points of the plan (panics of the port where the original reads beside a block); every trap case is compared with the original's outcome. Undefined results: none. Specifications: `verification/specs/bt_game_core/actors/player/helpers.toml`.

## Deviations from the plan

See the module doc below.

### Module docs (provenance and equivalence decisions)

From `state_machine/helpers.rs`:

> The helpers of the states (`StateHelpers`): decisions, modes, turning, music.
>
> This step (4c K0-a) ports [`fall_time`] (`func_8009F3BC`), the knockback's flight time; the
> other helpers belong to later steps.
>
> Equivalence decisions:
>
> * [`fall_time`] steps with the original's sixtieth of a second and the three updates in its
> order (R-4.5a): no closed formula, so every rounding of the `f32` steps is the original's.
> * It does not end for an acceleration that never brings the height down (not negative); the
> original does not either.

## C lookups

`core2/1E78BF0.c`.

## Glitch candidates and narrowed domains

The player pointer of `func_8009F3BC` is NULL in every case (it is not read); the acceleration is drawn over [-100, -1].

## Declarations added or missing

None missing.

## Deferred entries closed

None: the plan names no entry of `mapping/deferred.toml` for these functions.

## Gate and oracle runs

- `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` (1279 crate unit tests), `python3 -B tools/lint_port.py` (0 findings), `python3 -B tools/check_mapping.py tree` and `coverage` (0 problems), `python3 -B tools/spec_skeleton.py --check` (0 markers), `cargo doc --no-deps -p bt_game_core` with `RUSTDOCFLAGS=-D warnings`: all pass.
- Runner: `cargo fmt`, `cargo clippy --release --all-targets -- -D warnings`, `cargo test --release -p port_tests --test actors_player_helpers -- --nocapture`: pass, 0 mismatches in every row above (500 cases per row at least).
- The whole suite (`gate_full.sh 2 --no-stamp`) and the mutation job run once for all 19 plans of this step; their results are in the final answer to the coordinator.

## Wave 4c step K1b

Plan `g3/helpers`: 1 function (`fall_state`).

### Functions: cases, traps, mismatches

| Original | Rust item | Cases | Traps | Undefined | Mismatches |
|---|---|---|---|---|---|
| `func_8009F354` | `fall_state` | 300 | 0 | 0 | 0 |
| `func_8009F354` | `fall_state` | 300 | 0 | 0 | 0 |
| `func_8009F354` | `fall_state` | 300 | 0 | 0 | 0 |
| `func_8009F354` | `fall_state` | 300 | 0 | 0 | 0 |

### Deviations from the plan

None.

### C lookups

None.

### Glitch candidates and narrowed domains

None.

### Declarations added or missing

`PlayerFlagId::FALL_HANDLED` (0x0F).

## Wave 4c rest of g3/helpers (worker w3, TU `core2/1E78BF0.c`)

Main 7220064. 19 functions of the TU, 18 Rust items in `state_machine::helpers` (`func_800A04F4` and
`func_800A055C` are one `attack_state(.., in_air)`); the rest of the TU's 32 functions are other modules'
and on main, `func_8009F300` is dropped (D-20), `func_8009FE58` is part of `refresh_footsteps`. With this
unit every function of the TU is on main or dropped (alias grep), so the mapping fragment sets it
"ported". Progress: 19 of 19 functions, 18 of 18 Rust items.

### Functions: cases, traps, mismatches

Specifications `helpers_rest.toml` (plain world), `helpers_rest_form.toml` (the two functions that read the
form tables, on the `FormWorld` of the form data's adapter, four service combinations each) and
`helpers_rest_focus.toml` (pinned answers) and `helpers_rest_flags.toml` (the flags of `func_800A02DC`'s chain
each 0 or 1 on a stable player: the first round's mutants of that chain survived the random flag bytes, which
are nearly always non-zero and overwrite the earlier branches). No trap and no undefined case anywhere.

| Original | Rust item | Cases | Traps | Undefined | Mismatches |
|---|---|---|---|---|---|
| `func_8009FE78` | `StateHelpers::reset` | 500 | 0 | 0 | 0 |
| `func_8009F308` | `yaw_to_view` | 500 + 60 focus | 0 | 0 | 0 (b10 on) |
| `func_8009FBE8` | `offset_from_view` | 500 | 0 | 0 | 0 |
| `bs_getTypeOfJump` | `jump_state` | 500 | 0 | 0 | 0 |
| `func_8009FF00` | `update_speed_animation` | 4 x 200 | 0 | 0 | 0 |
| `func_8009FF44` | `Player::start_walk_animation` | 6900 | 0 | 0 | 0 |
| `func_8009FFD8` | `set_modes` | 1100 | 0 | 0 | 0 |
| `func_800A0024` | `Player::face_control_lock_target` | 500 | 0 | 0 | 0 |
| `func_800A0064` | `Player::face_point` | 503 | 0 | 0 | 0 (b10 on) |
| `func_800A00CC` | `Player::turn_to_point` | 503 | 0 | 0 | 0 (b10 on) |
| `func_800A0110` | `apply_look_animation` | 4 x 200 | 0 | 0 | 0 |
| `func_800A0150` | `start_music_alone` (private; through `func_800A0180`) | in `func_800A0180` | 0 | 0 | 0 |
| `func_800A0180` | `play_death_music` | 500 | 0 | 0 | 0 |
| `func_800A01F8` | `state_from_buttons` | 509 | 0 | 0 | 0 |
| `func_800A02DC` | `state_from_flags` | 509 + 800 flags | 0 | 0 | 0 |
| `func_800A042C` | `Player::level_out` | 500 | 0 | 0 | 0 |
| `func_800A046C` | `cancel_held_jiggy_dance` | 500 | 0 | 0 | 0 |
| `func_800A04F4` | `attack_state` (in the air) | 509 | 0 | 0 | 0 |
| `func_800A055C` | `attack_state` (on the ground) | 509 | 0 | 0 | 0 |

Oracle runs: 10 (the first six fixed the specification: the allow lists of the block functions and the
trig helpers, the stub names, `range` is no stub key, the second controller of the animation block; run 7
and 8 were diagnostic with the switches `ACTORS_PLAYER_HELPERS_ONLY` / `_VERBOSE` and a temporary print in
the adapter, removed; run 9 was green with 30 entry lines; run 10 adds the flags specification: 31 entry lines, 0 mismatches).

### Deviations from the plan

* **D-w3-1 (plan §5, the traits of the module).** The plan lets the functions ask the input, party, camera,
  music, session, movement and drone modules through their real traits (`ButtonBounds` and others) and
  adds `yaw_to_view`, `update_speed_animation`, `apply_look_animation`, `play_death_music`,
  `cancel_held_jiggy_dance` to `StateMachineWorld`. Instead there is one narrow trait `HelperServices` (17
  methods, each documents its original and the real trait method it equals), and the functions are free
  functions on `W: PlayersState + HelperServices` (and `FormBounds` where they read the form tables), the
  player's own blocks are methods of `Player`. Why: the oracle's world would otherwise need macro stubs for
  seven large world traits for 19 small functions (coordinator's note 12: prefer a narrow trait). Evidence:
  the oracle with every service a stub, 0 mismatches. `StateMachineWorld` is not changed.
* **D-w3-2 (the specification's names).** The adapter is `actors_player_helpers_rest` (the existing
  `actors_player_helpers` stays the first units' and dispatches to it), the specifications are
  `helpers_rest*.toml` with the module name `...::helpers::rest`.
* Previous unit's code: `#[doc(alias = "func_8009FE58")]` added to `refresh_footsteps` in `effects/footsteps.rs`
  (the function is the settling's first half, merged there).
* My own mistake, corrected: the first draft of the adapter and the specification were written under the
  names of the existing `actors_player_helpers.rs`, `tests/actors_player_helpers.rs` and `helpers.toml`;
  I restored the three from the copies in w2/w5/w99 (identical in the three, no other copy changed) before
  anything ran. The final tree has the original three unchanged but for the dispatcher's `SPECS` and one
  `match` arm in `actors_player_helpers.rs`.

### C lookups

`core2/1E78BF0.c` around `func_8009F308`, `bs_getTypeOfJump` to `func_800A0180`, `func_800A01F8`,
`func_800A02DC`, `func_800A042C` to `func_800A055C` (calls and argument lists of the stubs: `func_8008D1B0`
and `func_8008D694` take no argument, the other move checks the player; `func_800A04F4` and `func_800A055C`
differ only in the ground test); the symbol names of the form entries (`bsfirstp_entrypoint_25`,
`bswalk_entrypoint_22` without the underscore); `func_8009F308`'s helper chain for the allow lists.

### Glitch candidates and narrowed domains

* B-10 (subnormal results): `func_8009F308`, `func_800A0064`, `func_800A00CC` through the yaw helpers
  `func_800F1E6C`/`func_800F18FC` (a coordinate just above 1.2e-38: the console flushes, the port adds 360 or
  keeps the tiny vector); 2 of 500, 3 of 509 and 4 of 509 cases differ with the values on, none with them
  off (`b10` key on the three entries). Unreachable: world coordinates. Row in `integration/deviations_sec5.md`.
* No panic message and no narrowed domain of the helpers themselves: `yaw_to_view` returns 0 where the view
  is straight above (the original's flushed `-0.0`/0 of the helper; the focus specification pins it).

### Declarations added or missing

* New: the trait `HelperServices` (17 methods); the private flag constants of the module (`TIME_UP_PENDING` 6,
  `HELD_JIGGY_DANCE_PENDING` 7, `JIGGY_DANCE_PENDING` 0x1A, `SHOES_B_PENDING` 0x37, `SHOES_C_PENDING` 0x38,
  `DEATH_MUSIC_STARTED` 0x41; the others are `PlayerFlagId` constants of main).
* Missing: no `impl HelperServices` for the game's real world exists (no real world on main yet); the services
  stand for: `button_held`/`button_pressed` = `bakey_held`/`bakey_pressed` (input), `wants` =
  `bainput_should_beak_barge`/`bainput_should_enter_first_person`, `move_ready` = the move checks
  `func_8008D370`, `func_8008D3B0`, `func_8008D568`, `func_8008D694`, `func_8008D1B0` (`MoveCheck`),
  `is_split_up` = `func_8008E23C`, `is_dragon_kazooie` = `func_8009EA2C`, `in_replay_mode` = `func_800D395C`,
  `view_position` = `func_800A4C48` + `func_800CA7E4` (camera), `set_physics_mode` = `baphysics_set_type`,
  `walk_by_speed`/`first_person_by_speed` = `bswalk_entrypoint_22`/`bsfirstp_entrypoint_25`,
  `jiggy_dance_cancel` = `_bsjig_entrypoint_4`, the four music calls = `func_800FC240`, `func_800FC660`,
  `func_800FE4E4`, `func_800FCCD4`, `request_drone` = `_badrone_entrypoint_24`/`_25`/`_28`.

### Helpers

`port_tests/src/actors_player_helpers_rest.rs` has `pub const SPEC` (and `SPEC_FORM`, `SPEC_FOCUS`, `SPEC_FLAGS`): no helper
module without `SPEC`. None.

### Deferred entries closed

None.

### Gate and oracle runs

Oracle runs: 10 (see above). Gate runs: see the final report (the final gate runs after the last edit).

### Mutation check

61 mutants of `helpers.rs` (`scripts/mutants.toml`), round 1 (w3-0001): 53 caught, 8 survived. Seven survivors
were in `state_from_flags` (the flag bytes of the random cases are nearly always non-zero, so the later
overrides hid the earlier ones): closed by `helpers_rest_flags.toml`. One survivor, `face_point: the roll`
(`roll.set_ideal(angles.z)` for `0.0`), is equivalent: `pitch_and_yaw_between_points` leaves the third
component alone and it starts as 0.0; it carries `expect = "equivalent"`.
