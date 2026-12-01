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

## Wave 4c rest of g2/conditions (worker w2, session W4_P02)

Plan `g2/conditions`, the rest of `core2/1E66990.c` (layer L8): 34 of the TU's 60 functions, 2,768 bytes of original code (the exact size of `func_8008E454` is 88 bytes, 0x58, the symbol size of `mips-linux-gnu-nm -S` on the original ELF). With them all 60 functions of the TU are on main. Module `actors::player::input::conditions`.

### Functions: cases, traps, mismatches

Final oracle run w2-o0011 (`actors_player_conditions`: 131 entry lines in all specifications of the module, 0 mismatches). Entries of the rest only:

| Original | Rust item | Cases | Traps | Undefined | Mismatches |
|---|---|---|---|---|---|
| `func_8008D1B0` | `learned_and_together` | 500 | 0 | 0 | 0 |
| `func_8008D694` | `learned_and_together` | 500 | 0 | 0 | 0 |
| `func_8008D6D4` | `learned_and_together` | 500 | 0 | 0 | 0 |
| `func_8008D750` | `learned_and_together` | 500 | 0 | 0 | 0 |
| `func_8008D924` | `learned_and_together` | 500 | 0 | 0 | 0 |
| `func_8008DF18` | `Player::sliding_on_steep` | 500 | 0 | 0 | 0 |
| `func_8008DF18` | `Player::sliding_on_steep` | 500 | 0 | 0 | 0 |
| `func_8008E2AC` | `Player::in_hold_state` | 500 | 0 | 0 | 0 |
| `func_8008E300` | `Player::turning_round` | 500 | 0 | 0 | 0 |
| `func_8008E300` | `Player::turning_round` | 500 | 0 | 0 | 0 |
| `func_8008E300` | `Player::turning_round` | 500 | 0 | 0 | 0 |
| `func_8008E300` | `Player::turning_round` | 500 | 0 | 0 | 0 |
| `func_8008E300` | `Player::turning_round` | 500 | 0 | 0 | 0 |
| `func_8008E300` | `Player::turning_round` | 500 | 0 | 0 | 0 |
| `func_8008E300` | `Player::turning_round` | 500 | 0 | 0 | 0 |
| `func_8008E37C` | `Player::water_byte_1` | 500 | 0 | 0 | 0 |
| `func_8008DE44` | `never` | 500 | 0 | 0 | 0 |
| `func_8008DE24` | `on_material_e00` | 500 | 0 | 0 | 0 |
| `func_8008E3E8` | `shoes_mode_is` | 500 | 0 | 0 | 0 |
| `func_8008E40C` | `shoes_mode_is` | 500 | 0 | 0 | 0 |
| `func_8008E430` | `shoes_mode_is` | 500 | 0 | 0 | 0 |
| `func_8008D0E0` | `can_beak_bomb` | 500 | 0 | 0 | 0 |
| `func_8008D0E0` | `can_beak_bomb` | 500 | 0 | 0 | 0 |
| `func_8008D18C` | `ask_ability_unused` | 500 | 0 | 0 | 0 |
| `func_8008D1F0` | `ask_ability_unused` | 500 | 0 | 0 | 0 |
| `func_8008D544` | `learned` | 500 | 0 | 0 | 0 |
| `func_8008D714` | `duo_meeting_and_together` | 500 | 0 | 0 | 0 |
| `func_8008E0C8` | `backpack_busy` | 500 | 0 | 0 | 0 |
| `func_8008E23C` | `pair_apart` | 500 | 0 | 0 | 0 |
| `func_8008E23C` | `pair_apart` | 500 | 0 | 0 | 0 |
| `func_8008E0E8` | `apart_and_backpack_free` | 500 | 0 | 0 | 0 |
| `func_8008E0E8` | `apart_and_backpack_free` | 500 | 0 | 0 | 0 |
| `func_8008DAC8` | `in_cutscene` | 500 | 0 | 0 | 0 |
| `func_8008D790` | `ready_for_duo` | 500 | 0 | 0 | 0 |
| `func_8008D790` | `ready_for_duo` | 500 | 0 | 0 | 0 |
| `func_8008D790` | `ready_for_duo` | 500 | 0 | 0 | 0 |
| `func_8008D790` | `ready_for_duo` | 500 | 0 | 0 | 0 |
| `func_8008D790` | `ready_for_duo` | 500 | 0 | 0 | 0 |
| `func_8008D790` | `ready_for_duo` | 500 | 0 | 0 | 0 |
| `func_8008D790` | `ready_for_duo` | 500 | 0 | 0 | 0 |
| `func_8008DA24` | `can_grip_grab` | 500 | 0 | 0 | 0 |
| `func_8008DA24` | `can_grip_grab` | 500 | 0 | 0 | 0 |
| `func_8008DA24` | `can_grip_grab` | 500 | 0 | 0 | 0 |
| `func_8008E260` | `will_take_fall_damage` | 500 | 0 | 0 | 0 |
| `func_8008E260` | `will_take_fall_damage` | 500 | 0 | 0 | 0 |
| `func_8008E454` | `may_move` | 500 | 0 | 0 | 0 |
| `func_8008E454` | `may_move` | 500 | 0 | 0 | 0 |
| `func_8008E454` | `may_move` | 500 | 0 | 0 | 0 |
| `func_8008E454` | `may_move` | 500 | 0 | 0 | 0 |
| `func_8008E454` | `may_move` | 500 | 0 | 0 | 0 |
| `func_8008E454` | `may_move` | 500 | 0 | 0 | 0 |
| `func_8008DE50` | `on_surface_kind` | 500 | 0 | 0 | 0 |
| `func_8008DE50` | `on_surface_kind` | 500 | 0 | 0 | 0 |
| `func_8008E1A0` | `on_surface_kind` | 500 | 0 | 0 | 0 |
| `func_8008E1A0` | `on_surface_kind` | 500 | 0 | 0 | 0 |
| `func_8008D3B0` | `can_take_off` | 500 | 0 | 0 | 0 |
| `func_8008D3B0` | `can_take_off` | 500 | 0 | 0 | 0 |
| `func_8008DAA8` | `is_controlled` | 500 | 0 | 0 | 0 |
| `func_8008DAE8` | `faces_away_from` | 556 | 1 | 0 | 0 |
| `func_8008DC90` | `aims_at` | 556 | 1 | 0 | 0 |
| `func_8008DAE8` | `faces_away_from` | 500 | 0 | 0 | 0 |
| `func_8008DAE8` | `faces_away_from` | 500 | 0 | 0 | 0 |
| `func_8008D40C` | `can_rejoin` | 500 | 0 | 0 | 0 |
| `func_8008D40C` | `can_rejoin` | 500 | 0 | 0 | 0 |
| `func_8008D40C` | `can_rejoin` | 500 | 0 | 0 | 0 |
| `func_8008D40C` | `can_rejoin` | 500 | 0 | 0 | 0 |
| `func_8008D40C` | `can_rejoin` | 500 | 0 | 0 | 0 |
| `func_8008D40C` | `can_rejoin` | 500 | 0 | 0 | 0 |
| `func_8008D40C` | `can_rejoin` | 500 | 0 | 0 | 0 |
| `func_8008D40C` | `can_rejoin` | 500 | 0 | 0 | 0 |
| `func_8008D40C` | `can_rejoin` | 500 | 0 | 0 | 0 |
| `func_8008D40C` | `can_rejoin` | 500 | 0 | 0 | 0 |
| `func_8008D40C` | `can_rejoin` | 500 | 0 | 0 | 0 |
| `func_8008D40C` | `can_rejoin` | 500 | 0 | 0 | 0 |
| `func_8008D40C` | `can_rejoin` | 500 | 0 | 0 | 0 |
| `func_8008D40C` | `can_rejoin` | 500 | 0 | 0 | 0 |
| `func_8008D40C` | `can_rejoin` | 500 | 0 | 0 | 0 |
| `func_8008D40C` | `can_rejoin` | 500 | 0 | 0 | 0 |
| `func_8008D40C` | `can_rejoin` | 500 | 0 | 0 | 0 |
| `func_8008D40C` | `can_rejoin` | 500 | 0 | 0 | 0 |
| `func_8008D40C` | `can_rejoin` | 500 | 0 | 0 | 0 |
| `func_8008D40C` | `can_rejoin` | 500 | 0 | 0 | 0 |
| `func_8008D40C` | `can_rejoin` | 500 | 0 | 0 | 0 |
| `func_8008D40C` | `can_rejoin` | 500 | 0 | 0 | 0 |
| `func_8008D40C` | `can_rejoin` | 500 | 0 | 0 | 0 |
| `func_8008D40C` | `can_rejoin` | 500 | 0 | 0 | 0 |
| `func_8008D40C` | `can_rejoin` | 500 | 0 | 0 | 0 |
| `func_8008D40C` | `can_rejoin` | 500 | 0 | 0 | 0 |
| `func_8008D40C` | `can_rejoin` | 500 | 0 | 0 | 0 |
| `func_8008D40C` | `can_rejoin` | 500 | 0 | 0 | 0 |
| `func_8008D40C` | `can_rejoin` | 500 | 0 | 0 | 0 |
| `func_8008D40C` | `can_rejoin` | 500 | 0 | 0 | 0 |
| `func_8008D40C` | `can_rejoin` | 500 | 0 | 0 | 0 |
| `func_8008D40C` | `can_rejoin` | 500 | 0 | 0 | 0 |
| `func_8008D40C` | `can_rejoin` | 500 | 0 | 0 | 0 |
| `func_8008D40C` | `can_rejoin` | 500 | 0 | 0 | 0 |
| `func_8008D40C` | `can_rejoin` | 500 | 0 | 0 | 0 |
| `func_8008D40C` | `can_rejoin` | 500 | 0 | 0 | 0 |

`func_8008E2AC`, `func_8008E300`, `func_8008DF18`, `func_8008E37C` are methods of `Player` (`in_hold_state`, `turning_round`, `sliding_on_steep`, `water_byte_1`); `func_8008DE44` is `never`. `move_ready` (the dispatch of the interface's `MoveCheck`) has no original and no specification: it only calls ports that have theirs.

### Helpers

Modules without `pub const SPEC:` (adapter helpers of `port_tests`, no original function behind them): `actors_player_conditions_rest.rs` (the rest's world: `RestWorld` with a stub per service method, the block reader `blocks`, `world_call`) and `actors_player_conditions_world.rs` (generated by `scripts/gen_world_macros.py`: the unreached methods of the wide service traits). The specifications of the rest route through the existing adapter `actors_player_conditions.rs` (`SPEC_REST_*`).

### Deviations from the plan

- The plan's C2 (the five abilities as a lone check) is corrected by the C code: `func_8008D1B0`, `D694`, `D6D4`, `D750`, `D924` ask the ability and the pair together, so they are aliases of `learned_and_together` (five entries in `conditions_together.toml`); `func_8008D544` asks the ability only (`learned`); `D18C`/`D1F0` ask and drop the answer (`ask_ability_unused`).
- Narrow traits instead of facade methods: `MapSectionWorld` and `FallDamageWorld` (below).
- The by-slot wrappers collapse to `Player` methods (R-facade); the service checks go through the existing traits `PlayerWorld`, `PlayerCollisionWorld`, `ScreenEffectWorld`, `PartyWorld`, `ProgressWorld`, `ManagerWorld`.
- `faces_away_from`: both angle casts are unsigned casts of the original (`truncate_to_u32`): a negative angle gives the all-ones word, so a negative main yaw reads as 0xFFFF (found by the oracle). Float-to-int stop: row in `DEVIATIONS`.
- `faces_away_from` without a yaw to the target (the delta is zero): the original stores 0.0 (no uninitialised read); the port takes `None` as 0.0.

### C lookups

`func_8008DAE8`, `D1B0`, `D694`, `D6D4`, `D750`, `D924`, `D544`, `DC90`, `800F1E6C`, `800F1EA4`, `800F18FC`/`800F20BC`/`800F2094` (the aim helpers), `800F5F24`/`800F54E4`/`80090010` (the main player's yaw), `8009C128`; the disassembly of `func_8008DAE8` for the unsigned casts.

### Glitch candidates and narrowed domains

- `faces_away_from`: a yaw of about 1.18·10⁷ degrees or more stops the console at the conversion (the port panics); yaws are normalised by their setters, so latent. A negative main yaw yields the 16-bit angle 0xFFFF, not its wrapped value (a quirk of the unsigned cast).
- `can_rejoin` asks the partner's slot twice, as the original (pure here, so the second query is not observable).
- `will_take_fall_damage` hands its result address as the damage kind output; the kind is not read.

### Declarations added or missing

New narrow traits (one method per original service, each stubbed in the oracle): `MapSectionWorld` (`map_sections_enabled` = `func_800BFAA4`, `section_at` = `_gcmapsects_entrypoint_4`) and `FallDamageWorld::fall_damage` (`func_800954E8`, owner `g2/vitals`, not on main yet).

### Gate and oracle runs

Oracle runs: 11 (w2-o0001 to w2-o0011; the first ten fixed allow lists, the adapter and the unsigned cast). Gate runs: see the end of this section.

### Mutation check

Round 1 (w2-0001): 82 mutants, 71 caught, 11 survived. Closed in the specification (new pinned entries): the states 0xB9 and 0xBA and the own stability in `can_rejoin`, the flag read of `ready_for_duo`, the velocity boundary of `can_grip_grab`, and the boundary and the missing yaw of `faces_away_from` (`conditions_rest_aim.toml`). Equivalent by construction: "rejoin: partner asked once" (the partner query is a pure function of the roster) and "faces away: target yaw cast wraps" (the target yaw is never negative, so the signed and the unsigned cast agree). Round 2 (survivors only): see the end of this section.

Round 2 (w2-0003, the 11 survivors): 9 caught, 2 expected-equivalent (the two named above); result's source hash = the final tree's. Totals: 82 mutants, 80 caught, 2 equivalent, 0 build errors, 0 not applied. Mutation jobs: 3 submitted (w2-0001, w2-0003 and w2-0004, the last one re-checking the two equivalents after a doc-link fix; ticket w2-0002 was cancelled while waiting, nothing ran). Gate: 1 final run (`gate_full.sh 2 --no-stamp`), result in the message to the coordinator.
