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

## Wave 4c rest

The rest of `g2/common` (layer L7, plan `g2/common.md`; `core2/1E7BFA0.c`): 25 functions in `lifecycle/common.rs` (worker w2, branch `port/w4c-rest-g2-common`).

### Files and fragments

- Port: `crates/bt-game-core/src/actors/player/lifecycle/common.rs` (extended; the module doc lists the new items). Specifications: `common.toml` (extended by 13 accessors), the new `common_size.toml`, `common_frame.toml` and `common_hurt.toml`. Adapter: `port_tests/src/actors_player_common.rs` (extended: the world `CommonOracle`, `Words`, `load` and `save`; `SPECS` has the three new files); the oracle test `port_tests/tests/actors_player_common.rs` is unchanged.
- Fragments (`workers/w2/integration/`): `mapping.toml` (the rust_notes of `core2/1E7BFA0.c`, status stays `in_progress`: the footsteps' rest and the size functions of the blocks are not part of this plan) and `deviations.md` (one row, the table index). No `lib_rs.txt` (no new module), no `deferred.toml`, no `types.toml`, no `deviations_sec5.md`.
- Gate commands: `cargo clippy -p bt_game_core --all-targets -- -D warnings`, `cargo test -p bt_game_core --lib lifecycle::common`, `RUSTDOCFLAGS="-D warnings" cargo doc --no-deps -p bt_game_core`, `tools/lint_port.py`, `tools/check_mapping.py tree|coverage`, the runner's `cargo fmt` and clippy for `port_tests`, `oracle.sh run actors_player_common`, `mut.sh`, and at the end `gate_full.sh 2 --no-stamp`.

### The 25 functions: cases, traps, mismatches

| Original | Rust item | Cases | Traps | Mismatches |
|---|---|---|---|---|
| `func_800A3280` | `CommonState::first_person_character` | 500 | 0 | 0 |
| `func_800A328C` | `CommonState::fall_start_height` | 500 | 0 | 0 |
| `func_800A32F8` | `CommonState::dance_jiggy` | 500 | 0 | 0 |
| `func_800A3328` | `CommonState::last_stable_position` | 500 | 0 | 0 |
| `func_800A3394` | `CommonState::boots_time` | 500 | 0 | 0 |
| `func_800A33A0` | `CommonState::talk_target` | 500 | 0 | 0 |
| `func_800A33CC` | `CommonState::throw_target` | 500 | 0 | 0 |
| `func_800A33F8` | `CommonState::wanted_transformation` | 500 | 0 | 0 |
| `func_800A34A0` | `CommonState::set_first_person_character` | 506 | 0 | 0 |
| `func_800A34D8` | `CommonState::set_dance_jiggy` | 504 | 0 | 0 |
| `func_800A34E4` | `CommonState::set_casts_shadow` | 506 | 0 | 0 |
| `func_800A34F0` | `CommonState::set_talk_target` | 509 | 0 | 0 |
| `func_800A3910` | `CommonState::set_slip_hold` | 506 | 0 | 0 |
| `func_800A3048` | `size_factor` | 600 | 0 | 0 |
| `func_800A3148` | `extent` | 600 | 0 | 0 |
| `func_800A30B4` | `extent_box` | 600 | 0 | 0 |
| `func_800A3200` | `sphere_extent` | 600 | 0 | 0 |
| `func_800A3298` | `height_above_water` | 600 | 0 | 0 |
| `func_800A3970` (with `func_800A392C`) | `hurt_sound` | 606 | 0 | 0 |
| `func_800A3820` | `init_common` | 500 | 0 | 0 |
| `func_800A3A80` | `update_common` | 4 x 500 | 0 | 0 |
| `func_800A3644` | `update_slip` (private; through `func_800A3A80`) | (in `func_800A3A80`) | 0 | 0 |
| `func_800A355C` | `update_fall_height` (private; through `func_800A3A80`) | (in `func_800A3A80`) | 0 | 0 |
| `func_800A392C` | `play_hurt_sound` (private; through `func_800A3970`) | (in `func_800A3970`) | 0 | 0 |
| `func_800A3550` | `CommonState::set_footing` (private; through `func_800A3A80`) | (in `func_800A3A80`) | 0 | 0 |

`func_800A3A80` has four entries with pinned stub answers (the movement class 0xA with the attack 3, 0xA with the attack 0, 5 and 0): a stub's `values` is the answer of its one call. Mismatches found while writing: the first run had the transformation's table row and the frame's blocks right but wrote the footing and the last height back into specifications that do not model them (a byte of the block that the original leaves alone; the adapter now reads and writes those fields only for the functions whose specification declares them), `func_800A30B4` had not allowed `func_800A3148`, and the allow bundle copied from the shoes' specification contained overlay symbols (`bashoes_entrypoint_1`), which the original cannot find outside its overlay.

### Mutation

The job file is `scripts/mutants.toml` (generated by `scripts/gen_mutants.py`, 131 mutants in the bodies of the new functions: comparisons, bounds, booleans, literals, hex words, footing and class swaps, removed statements); four oracle targets (the accessors, the size functions, the frame and initialisation, the hurt sound) and the unit tests of `lifecycle::common` for survivors. Tickets: w2-0001 (the full job), w2-0002 (the survivors' round), w2-0003 (the last submit, planned in this report before it was submitted: the six mutants whose equivalence marks changed in the job file, so that its result carries the hash of the final tree).

- w2-0001 (131 mutants): 95 caught by the oracle, 1 caught by the unit tests (`row_index`'s bound), 35 survived. The causes: (a) the slip's update (25): the specification drew the bytes of the water, the contact, the stable byte and the hold over the whole byte domain, so that nearly every case was in water or held; the bytes are now drawn 0 or 1 (with 2 and 0xFF as special values), and the arithmetic of the slip moved into the two pure private functions `held_slip` and `grown_slip` with unit tests of their boundaries (35.0 exactly, the factor at 20 and 60 degrees, the cap at 1); (b) the hurt sound's table (4): needs a cooldown of exactly 0, no sound argument and a table transformation together, which the drawing hardly produces; the new focus entry of `common_hurt.toml` pins them (`PlayerStateTable`); (c) `update_common`'s cooldown test (1): the cooldown 0.5 is a special value now; (d) `init_common` (5): equivalent, marked with `expect = "equivalent"`: `state.common.slip = 0.0;` is overwritten by the next statement (`reset_slip`, 0.98) and `TransformationId(0)` is overwritten by `set_transformation(starting)`, which only asks whether the byte before is 0xA, which neither 0 nor 1 is.
- w2-0002 (48 mutants: the survivors of w2-0001, matched by their text, and every mutant in `held_slip`, `grown_slip` and `update_slip`): 41 caught by the oracle, 1 caught by the unit tests (the bound of `held_slip`, exactly 35.0), 1 survived, and 5 carried an equivalence mark. The survivor, `second & SLIPPERY != 0` with the literal 1 (`common-342-literal4`), is equivalent: `second & SLIPPERY` is a multiple of 0x10, so `!= 1` is always true, and the floor then takes the contact's flags without a slippery bit, which leaves the slip at 0 and the ice and sand tests unreached, as when the condition is false. Two of the marks (`common-351-float0` and `common-351-removed1`, the store `slip = 0.0` of `update_slip`) were wrong (the first generator keyed them by the line's text, which `init_common` shares): the oracle caught them (135 and 122 mismatches); they carry no mark now.
- w2-0003 (the last): the job file's marks are final: `common-342-literal4`, `common-376-float0`, `common-376-removed1` (the store overwritten by `reset_slip`) and `common-384-literal0` (the transformation byte overwritten by `set_transformation`) are expected-equivalent; `common-351-float0` and `common-351-removed1` are to be caught again. Its result is not in this report (the report is part of the hashed tree); it is in the final message.

### Findings, decisions to check, open questions

- Decision to check: `CommonWorld` is a narrow trait of eight services (`step_time`, `size_cheat_on`, `snowball_scale`, `first_person_extent`, `movement_class`, `attack_on`, `send_interrupt`, `start_hurt_sound`; the plan named the callees, not the trait) with no blanket implementation; the concrete world forwards each to its owner. `step_time` is the frame's time (`func_800D8FF8`, `func_800D9078`) rather than a bound on `EngineWorld`, which a player world does not implement.
- Decision to check (the plan's "not checked" T3): the three ROM tables (`D_80119340`, `D_80119430`, `D_801194D0`) are passed in as `CommonTables`, not held by the player's world; the caller owns where they come from.
- Decision to check: `first_person_extent(player, &mut PlayerExtent)` overwrites the row's three values, as the original's K&R call lets the callee write the three results through the caller's pointers.
- `height_above_water` takes `&W` (it only reads), `init_common` needs only `PlayersState`.
- The negated comparison of `update_fall_height` (`!(height <= last_height)`) is kept as `!matches!(partial_cmp, Some(Less | Equal))`, so a NaN height moves the heights as in the original.
- Open question: what the footing byte (+0x50) means to the other groups; the port has `Footing::{Unknown, Supported, Airborne}` as the original's three stores 0, 1, 2.

### Helpers

None: no new `port_tests/src` module (the adapter `actors_player_common.rs` extends the existing one, which exposes `SPEC`).

### Deviations from the plan

- T4 (preferred, not fixed): the box of `extent_box` is returned as the tuple `(Vec3, Vec3)` (the two corners), not as a `CommonBounds` type; a type for two values the caller reads at once adds nothing.
- T3 is as planned (`CommonTables` read at run time); where it lives is the open question of the plan's "not checked" list: the port takes it as an argument of the size functions (`&CommonTables`) and the player's slot, so the caller (the owner of the ROM) places it. `size_factor`, `extent`, `extent_box` and `sphere_extent` therefore take `world, player, tables`; `height_above_water` and `init_common` need only `PlayersState`.
- The plan's F16 (`func_800A3040`, the block's size 0x58) is dropped as planned (D-20).

### C lookups

`core2/1E7BFA0.c` lines 320 to 420 and 700 to 860 (the size functions, the initialisation, the hurt sound, the frame); `core2/1E66990.c` `func_8008E40C` (the shoes' mode test: `_bashoes_entrypoint_1() == 4`); the decomp's `_bashoes_entrypoint_1` lookup, `func_800A3410` callers (none new).

### Glitch candidates and DEVIATIONS rows

- Panic "common: the transformation has no table row": `row_index` (used by `size_factor`, `extent`, `extent_box`, `sphere_extent`) for a transformation byte of 20 or more, where the original reads whatever follows the three tables. DEVIATIONS §1 row in `integration/deviations.md`. The size factors of the transformations 0x10 to 0x13 read the four words behind the original's 16-word table (P1-24); the port holds 20 values and the oracle reads them as 20 words of case data.
- No B-10 row: every function runs with the default subnormal special values and has 0 mismatches.

### Deferred entries closed

None.

### Gate and oracle runs

Oracle runs: 4 (the first two found the adapter and specification errors listed above; the third had 0 mismatches over 42 entry lines; the fourth, after the mutation round's changes to the drawing and the slip's two helper functions, 0 mismatches over 43 entry lines); further runs are the gate's. Gate: the final `gate_full.sh 2 --no-stamp` after the last edit (result in the final report).

### Declarations added

None.
