# Port report: `actors::player` — plan `g2/common` (wave 4c step K0-a)

Worker w2. Status: **ported (17 of 17)**. Functions of this step: 17.

## Functions: cases, traps, mismatches, fix

| Original | Rust item | Cases | Traps (expected panics) | Mismatches | Fix |
|---|---|---|---|---|---|
| `func_800A3274` | `CommonState::transformation` | 500 | – | 0 | – |
| `func_800A32C4` | `CommonState::hit_origin` | 500 | – | 0 | – |
| `func_800A32EC` | `CommonState::hit_kind` | 500 | – | 0 | – |
| `func_800A3354` | `CommonState::pushable` | 500 | – | 0 | – |
| `func_800A3360` | `CommonState::pushes_others` | 500 | – | 0 | – |
| `func_800A336C` | `CommonState::casts_shadow` | 500 | – | 0 | – |
| `func_800A3378` | `CommonState::slip` | 500 | – | 0 | – |
| `func_800A3404` | `CommonState::first_person_by_interrupt` | 500 | – | 0 | – |
| `func_800A34AC` | `CommonState::set_hit_origin` | 509 | – | 0 | – |
| `func_800A34CC` | `CommonState::set_hit_kind` | 506 | – | 0 | – |
| `func_800A3514` | `CommonState::set_throw_target` | 509 | – | 0 | – |
| `func_800A3538` | `CommonState::set_wanted_transformation` | 506 | – | 0 | – |
| `func_800A3544` | `CommonState::set_first_person_by_interrupt` | 506 | – | 0 | – |
| `func_800A380C` | `CommonState::reset_slip` | 500 | – | 0 | – |
| `func_800A38F0` | `CommonState::set_push_switches` | 516 | – | 0 | – |
| `func_800A3904` | `CommonState::set_rejoined` | 504 | – | 0 | – |
| `func_800A391C` | `CommonState::set_boots_time` | 509 | – | 0 | – |

Traps are the stop points of the plan (panics of the port where the original reads beside a block); every trap case is compared with the original's outcome. Undefined results: none. Specifications: `verification/specs/bt_game_core/actors/player/common.toml`.

## Deviations from the plan

- `CommonState::pair_together` (`func_800A3304`, plan g2/common F8, not in this step's list) is added here because the conditions (`g2/conditions`) call it: `func_8008D370` is the one condition the plan listed as `learned` that the C shows as `learned(8) && pair_together`. The K1 porter of g2/common F8 should skip it (it is ported and compared through `conditions.toml`).
- The vector setters (`func_800A34AC`, `func_800A3514`) read the point from the register of the second argument (K&R, category D); the port takes it explicitly and the specification's second input is the point.
- `slip` multiplies by `(1.5 as u32) as f32` as the original does (the integer conversion truncates to 1); the cast goes through `truncate_to_u32` (R-4.5b).

### Module docs (provenance and equivalence decisions)

From `lifecycle/common.rs`:

> The common block of a player (`CommonState`), its tables and functions.
>
> This step (4c K0-a) ports the block's accessors: the getters [`CommonState::transformation`]
> (`func_800A3274`), [`CommonState::hit_origin`] (`func_800A32C4`), [`CommonState::hit_kind`]
> (`func_800A32EC`), [`CommonState::pushable`] (`func_800A3354`), [`CommonState::pushes_others`]
> (`func_800A3360`), [`CommonState::casts_shadow`] (`func_800A336C`), [`CommonState::slip`]
> (`func_800A3378`) and [`CommonState::first_person_by_interrupt`] (`func_800A3404`); the
> setters [`CommonState::set_hit_origin`] (`func_800A34AC`), [`CommonState::set_hit_kind`]
> (`func_800A34CC`), [`CommonState::set_throw_target`] (`func_800A3514`),
> [`CommonState::set_wanted_transformation`] (`func_800A3538`),
> [`CommonState::set_first_person_by_interrupt`] (`func_800A3544`),
> [`CommonState::set_push_switches`] (`func_800A38F0`), [`CommonState::set_rejoined`]
> (`func_800A3904`) and [`CommonState::set_boots_time`] (`func_800A391C`); and
> [`CommonState::reset_slip`] (`func_800A380C`). The rest of the block's functions belong to
> later steps. [`pair_together`] (`func_800A3304`) is here too, ahead of its step, because the
> moves' conditions call it (no unit test: a `PartyWorld` mock has about seventy methods and the
> stub macros are private to `actors::framework`; the oracle covers it).
>
> Equivalence decisions:
>
> * A byte setter stores the low byte of its `int` (O1, `as u8`); a getter hands the byte out as
> it is.
> * The vector setters of the original (`func_800A34F0`, `func_800A3514`) and the float setter
> (`func_800A391C`) read their argument from the register of the second argument (\[D\]: the
> callers are K&R); the port takes it explicitly.
> * [`CommonState::slip`] keeps the multiplication by the converted 1.5 (`1.5 as u32` is 1) that
> the original does (R-4.5a).

## C lookups

The decomp `core2/1E7BFA0.c` (the plan's `dd255b2` differs in the K&R forms: the vector setters read the second argument's register).

## Glitch candidates and narrowed domains

None found. Byte fields are drawn over the whole byte (a getter hands the byte out, a setter stores the low byte of its `int`), the transformation byte too.

## Declarations added or missing

None missing. `pair_together` added (see deviations).

## Deferred entries closed

None: the plan names no entry of `mapping/deferred.toml` for these functions.

## Gate and oracle runs

- `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` (1279 crate unit tests), `python3 -B tools/lint_port.py` (0 findings), `python3 -B tools/check_mapping.py tree` and `coverage` (0 problems), `python3 -B tools/spec_skeleton.py --check` (0 markers), `cargo doc --no-deps -p bt_game_core` with `RUSTDOCFLAGS=-D warnings`: all pass.
- Runner: `cargo fmt`, `cargo clippy --release --all-targets -- -D warnings`, `cargo test --release -p port_tests --test actors_player_common -- --nocapture`: pass, 0 mismatches in every row above (500 cases per row at least).
- The whole suite (`gate_full.sh 2 --no-stamp`) and the mutation job run once for all 19 plans of this step; their results are in the final answer to the coordinator.

## Wave 4c step K1a

One function: `func_800A3410` (`core2/1E7BFA0.c`), `Player::set_transformation(&mut self, id: i32)` in `lifecycle/common.rs` (level 2). Specification: the new `common_set.toml` (the player's egg selection, common and appearance blocks; `func_800947EC` and `func_800A0D68` run for real); adapter `actors_player_common.rs` (extended: `set_transformation`).

| Original | Rust item | Cases | Traps | Mismatches |
|---|---|---|---|---|
| `func_800A3410` | `Player::set_transformation` | 509 | 0 | 0 |

Mismatch found while writing the specification: the two callees were not allowed (first run: 70 mismatches, the original left the allowed code).

### Deviations from the plan

- F9: the item is a method of `Player<W>` (the original takes the player and nothing else), not a world function; `LifecycleWorld::set_transformation(slot, id)` is implemented by the world as `players.player_mut(slot).set_transformation(id)`. The id is an `i32` (the original's `int`; the stored byte is its low byte, \[O1\]).
- The plan's "backpack" call `func_800947EC(player, 1, x)` is `EggSelection::set_option(EggOptions::NO_CYCLE, x)`, the "model's switch" `func_800A0D68(player, x)` is `Appearance::set_banjo_alone`.

### C lookups

None.

### Glitch candidates and narrowed domains

None; the id is drawn over the whole `int`, the stored byte over the special values 0, 1, 0xA, 0x13, 0xFF (0xA to 0xA, 0xA to another, another to 0xA all occur).

### Declarations added or missing

None.
