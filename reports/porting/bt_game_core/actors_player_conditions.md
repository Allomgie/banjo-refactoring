# Port report: `actors::player` — plan `g2/conditions` (wave 4c step K0-a)

Worker w2. Status: **ported (5 of 5)**. Functions of this step: 5.

## Functions: cases, traps, mismatches, fix

| Original | Rust item | Cases | Traps (expected panics) | Mismatches | Fix |
|---|---|---|---|---|---|
| `func_8008D0A0` | `learned_and_together` | 500 | – | 0 | – |
| `func_8008D14C` | `learned_and_together` | 500 | – | 0 | – |
| `func_8008D370` | `learned_and_together` | 500 | – | 0 | – |
| `func_8008D8E4` | `learned_and_together` | 500 | – | 0 | – |
| `func_8008D964` | `learned_and_together` | 500 | – | 0 | – |
| `func_8008D0A0` | `learned_and_together` | 500 | – | 0 | – |
| `func_8008D14C` | `learned_and_together` | 500 | – | 0 | – |
| `func_8008D370` | `learned_and_together` | 500 | – | 0 | – |
| `func_8008D8E4` | `learned_and_together` | 500 | – | 0 | – |
| `func_8008D964` | `learned_and_together` | 500 | – | 0 | – |

Traps are the stop points of the plan (panics of the port where the original reads beside a block); every trap case is compared with the original's outcome. Undefined results: none. Specifications: `verification/specs/bt_game_core/actors/player/conditions.toml`, `verification/specs/bt_game_core/actors/player/conditions_together.toml`.

## Deviations from the plan

- **Plan error, found by the oracle:** the plan put `func_8008D370` under `learned`; the C calls `func_800A3304` too (`learned(8) && pair_together`). All five (`D0A0`, `D14C`, `D370`, `D8E4`, `D964`, abilities 0x00, 0x02, 0x08, 0x10, 0x12) are one function `learned_and_together(world, ability)`; the unused `player` parameter of the originals is dropped.
- `pair_together` is `CommonState`'s function in `lifecycle/common.rs` (see `actors_player_common.md`).
- No crate unit tests: a world for `ProgressWorld + PartyWorld` needs about 60 methods, and the stub macros are private to `actors::framework` (module doc).

### Module docs (provenance and equivalence decisions)

From `input/conditions.rs`:

> The conditions that read the input (`PlayerInputWorld` queries; `core2/1E66990.c`).
>
> About half of the player's predicates say whether a move may start: an ability learned, and
> for most of the moves the pair together. This step (4c K0-a) ports [`learned_and_together`]
> (`func_8008D0A0`, `func_8008D14C`, `func_8008D370` and `func_8008D8E4`, `func_8008D964`),
> each original with its own ability. The ability alone (`func_8008D544`) and the other
> conditions belong to later steps.
>
> Equivalence decisions:
>
> * The plan merges `func_8008D370` into `learned`, the ability alone. The decompilation asks
> whether the pair is together there too (`func_800C6E38(8) && func_800A3304(..)`; found by
> the oracle): it is one of the moves of [`learned_and_together`].
> * The original takes the player and passes it through; neither the ability test nor the
> party's mode reads it, so the port takes the world only.
> * The ability is a parameter of the item: each original passes its own literal.
> * No unit test: a world for it implements `ProgressWorld` and `PartyWorld`, about eighty
> methods whose stub macros are private to `actors::framework`; the oracle covers it.

## C lookups

`core2/1E66990.c` for the five bodies.

## Glitch candidates and narrowed domains

None. The party-mode stub returns the byte whole (`value = "random"`) in `conditions.toml` and `random_bool` in `conditions_together.toml` so that the mode 2 occurs.

## Declarations added or missing

None missing.

## Deferred entries closed

None: the plan names no entry of `mapping/deferred.toml` for these functions.

## Gate and oracle runs

- `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` (1279 crate unit tests), `python3 -B tools/lint_port.py` (0 findings), `python3 -B tools/check_mapping.py tree` and `coverage` (0 problems), `python3 -B tools/spec_skeleton.py --check` (0 markers), `cargo doc --no-deps -p bt_game_core` with `RUSTDOCFLAGS=-D warnings`: all pass.
- Runner: `cargo fmt`, `cargo clippy --release --all-targets -- -D warnings`, `cargo test --release -p port_tests --test actors_player_conditions -- --nocapture`: pass, 0 mismatches in every row above (500 cases per row at least).
- The whole suite (`gate_full.sh 2 --no-stamp`) and the mutation job run once for all 19 plans of this step; their results are in the final answer to the coordinator.

## Wave 4c step K1a

Fourteen functions of `core2/1E66990.c` in `input/conditions.rs`: five free functions over the world (`can_use_eggs` `func_8008D280`, `can_air_flap` `func_8008D304`, `can_pack_whack` `func_8008D568`, `can_rat_a_tat_rap` `func_8008D5C4`, `can_talon_torpedo` `func_8008D850`) and nine `Player<W>` methods. Specifications: the new `conditions_world.toml` (the five world functions; the service answers are stubs: ability `func_800C6E38`, game flag `func_800DA298`, party mode `func_800F8B88`, map `func_800EA05C`; `func_8008D850` has two entries, the map 0x117 and a drawn one) and `conditions_blocks.toml` (the methods; the player's blocks and the state table are drawn). Adapter `actors_player_conditions.rs` (extended: `world_call`, `blocks`; `ConditionsWorld` now holds a one-player roster and implements `ManagerWorld`; `actors_player_machine::read_table` made pub).

| Original | Rust item | Cases | Traps | Mismatches |
|---|---|---|---|---|
| `func_8008D280` | `can_use_eggs` | 500 | 0 | 0 |
| `func_8008D304` | `can_air_flap` | 500 | 0 | 0 |
| `func_8008D568` | `can_pack_whack` | 500 | 0 | 0 |
| `func_8008D5C4` | `can_rat_a_tat_rap` | 500 | 0 | 0 |
| `func_8008D850` (two entries) | `can_talon_torpedo` | 500 + 500 | 0 | 0 |
| `func_8008D630` | `Player::may_be_squashed` | 500 | 0 | 0 |
| `func_8008DDEC` | `Player::within` | 610 | 0 | 0 |
| `func_8008DE74` | `Player::in_trait_4000_state` | 500 | 0 | 0 |
| `func_8008DEA4` | `Player::at_height_of` | 610 | 0 | 0 |
| `player_isStable` | `Player::is_stable` | 500 | 0 | 0 |
| `func_8008E124` | `Player::is_locked` | 500 | 0 | 0 |
| `func_8008E148` | `Player::slip_requested` | 500 | 0 | 0 |
| `player_inWater` | `Player::in_water` | 500 | 0 | 0 |
| `func_8008E39C` | `Player::wears_shoes` | 500 | 0 | 0 |

Mismatches found while writing the specifications: `func_8008DDEC` left allowed code at `func_800EFC7C` (the circle test's helper), which the specification had to allow (610 mismatches on the first run).

### Deviations from the plan

- The free functions take the player's slot and `W: PlayersState + ...` (a `&Player` would borrow the world they ask): `can_use_eggs`, `can_air_flap`, `can_rat_a_tat_rap` need `ProgressWorld + PartyWorld`, `can_pack_whack` `ProgressWorld`, `can_talon_torpedo` `ProgressWorld + PartyWorld + ManagerWorld`. The plan's `ConditionBounds` bundle (T1, preferred) is not added: the bounds are short.
- C7: the flag 0x6B6 is `GameFlag::HEALTH_DISPLAY_SUPPRESSED` (the constant the progress module names).
- C25, C23 (`DE74`), C42: the originals return the callee's word without a `return` (D); the ports return the bool or byte, the adapter maps them to the word (O1).
- `Player::is_stable` reads `water.contact` (the contact byte the plan calls 4c-4's `contact`), `Player::in_water` reads `water.below`.
- The torpedo's refusal line (map 0x117, z below -6130) is two private constants.

### C lookups

The 14 bodies in `core2/1E66990.c` (the plan names the calls; read for the order of the tests and the arguments: `func_8008D280` tests the ability, the flag, then the transformation 1 or 0xA with the pair apart; `func_8008DDEC` passes the point and radius to `func_800F0064` in that order).

### Glitch candidates and narrowed domains

`Player::in_trait_4000_state` panics beyond the state table (the original reads beside it): the specification draws the state 0 to 400. `Player::is_locked` panics for a lock count beyond the room (the original reads past the block): the count is drawn 0 to 8 (8 is the room; the block's 8th request is read). The first-person view byte is drawn 0 to 2 (the port's enum has no further value).

### Declarations added or missing

None.

## Wave 4c step K1b

Plan `g2/conditions`: 7 functions (`can_dive`, `can_enter_first_person`, `is_falling_far`, `in_first_person_class`, `ignores_hits`, `about_to_land`, `on_hazard_floor`).

### Functions: cases, traps, mismatches

| Original | Rust item | Cases | Traps | Undefined | Mismatches |
|---|---|---|---|---|---|
| `func_8008D214` | `can_dive` | 500 | 0 | 0 | 0 |
| `func_8008D9A4` | `can_enter_first_person` | 500 | 0 | 0 | 0 |
| `func_8008D9A4` | `can_enter_first_person` | 500 | 0 | 0 | 0 |
| `func_8008DD04` | `Player::is_falling_far` | 500 | 0 | 0 | 0 |
| `func_8008DD70` | `Player::in_first_person_class` | 500 | 0 | 0 | 0 |
| `func_8008DD90` | `Player::ignores_hits` | 500 | 0 | 0 | 0 |
| `func_8008DF8C` | `Player::about_to_land` | 507 | 0 | 0 | 0 |
| `func_8008E1C4` | `Player::on_hazard_floor` | 500 | 0 | 0 | 0 |

### Deviations from the plan

The plan's `first_person_camera_mode`/`first_person_allowed` are `CameraWorld::first_person_state` plus the new `FirstPersonEntryWorld::camera_is_dynamic`. `func_800A4CA8()` is called without an argument in the original; the port hands the slot and the stub takes `args = []`. `func_8008DD04` has no return on its false path (0) and `func_8008DD70` is `void` (the callee's `v0`): both are category D, replicated.

### C lookups

`func_8008D214`, `D9A4`, `DD04`, `DD90`, `DF8C`, `E1C4` read in full (the first-person entry passes the player pointer to `func_800A4D40`, `isStable`).

### Glitch candidates and narrowed domains

`can_enter_first_person` panics `can_enter_first_person: the player has no dynamic camera` when `dynamic_camera_of` is `None` (the original hands a null on). `func_8008DD90`: the drone mode is drawn 0..15 (the port panics beyond its table).

### Declarations added or missing

New narrow trait `FirstPersonEntryWorld::camera_is_dynamic` (`func_800A4D40`, owner `subsystems::camera::player_control`).
