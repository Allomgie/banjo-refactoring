# Port report: `actors::player` — plan `g3/form_data` (wave 4c step K0-a)

Worker w2. Status: **ported (1 of 1)**. Functions of this step: 1.

## Functions: cases, traps, mismatches, fix

| Original | Rust item | Cases | Traps (expected panics) | Mismatches | Fix |
|---|---|---|---|---|---|
| `badata_entrypoint_16` | `death_track` | 50 | – | 0 | – |

Traps are the stop points of the plan (panics of the port where the original reads beside a block); every trap case is compared with the original's outcome. Undefined results: none. Specifications: `verification/specs/bt_game_core/actors/player/form_data.toml`.

## Deviations from the plan

`badata_entrypoint_16` answers the constant 11 (the death track); the port is a `const fn`.

### Module docs (provenance and equivalence decisions)

From `state_machine/form_data.rs`:

> The per-transformation tables (`FormData`, `ba/data`, `overlays/ba/data.c`) and the form
> profiles.
>
> This step (4c K0-a) ports [`death_track`] (`badata_entrypoint_16`), the music track of a
> player's death: a literal of the code. The look-ups of the tables belong to later steps.

## C lookups

`overlays/ba/data.c` (overlay `badata`).

## Glitch candidates and narrowed domains

None.

## Declarations added or missing

None missing.

## Deferred entries closed

None: the plan names no entry of `mapping/deferred.toml` for these functions.

## Gate and oracle runs

- `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` (1279 crate unit tests), `python3 -B tools/lint_port.py` (0 findings), `python3 -B tools/check_mapping.py tree` and `coverage` (0 problems), `python3 -B tools/spec_skeleton.py --check` (0 markers), `cargo doc --no-deps -p bt_game_core` with `RUSTDOCFLAGS=-D warnings`: all pass.
- Runner: `cargo fmt`, `cargo clippy --release --all-targets -- -D warnings`, `cargo test --release -p port_tests --test actors_player_form_data -- --nocapture`: pass, 0 mismatches in every row above (500 cases per row at least).
- The whole suite (`gate_full.sh 2 --no-stamp`) and the mutation job run once for all 19 plans of this step; their results are in the final answer to the coordinator.

## Wave 4c step K1a

One function: `badata_entrypoint_33` (`overlays/ba/data.c`), `riding_state<W: PlayersState>(world: &W) -> PlayerStateId` in `state_machine/form_data.rs` (level 3: it reads the hand-over of the roster, not a player). Specification: the new `form_data_riding.toml` (the ride word `D_8012707C`; `func_8009EA64` runs for real); adapter `actors_player_form_data.rs` (extended).

| Original | Rust item | Cases | Traps | Mismatches |
|---|---|---|---|---|
| `badata_entrypoint_33` | `riding_state` | 500 | 0 | 0 |

### Deviations from the plan

None (F21 as planned; the match gives the third ride for 0x305, Chuffy's for 0x171, the fourth for 0x2A2 and the ride for 0x38A and every other actor).

### C lookups

The body (a `switch` over four actors, `func_8009EA64`).

### Glitch candidates and narrowed domains

None; the ride word is drawn whole (a halfword) with the four ids among the specials.

### Declarations added or missing

None.

## Wave 4c step K1b

Plan `g3/form_data`: the profile-dependent accessors of the form data.

### Functions: cases, traps, mismatches

| Original | Rust item | Cases | Traps | Undefined | Mismatches |
|---|---|---|---|---|---|
| `func_80800000_badata` | `form_profile` | 200 | 0 | 0 | 0 |
| `func_80800000_badata` | `form_profile` | 200 | 0 | 0 | 0 |
| `func_80800000_badata` | `form_profile` | 200 | 0 | 0 | 0 |
| `func_80800000_badata` | `form_profile` | 200 | 0 | 0 | 0 |
| `func_80800388_badata` | `arrival_form_profile` | 200 | 0 | 0 | 0 |
| `badata_entrypoint_20` | `death_state` | 200 | 0 | 0 | 0 |
| `badata_entrypoint_20` | `death_state` | 200 | 0 | 0 | 0 |
| `badata_entrypoint_20` | `death_state` | 200 | 0 | 0 | 0 |
| `badata_entrypoint_20` | `death_state` | 200 | 0 | 0 | 0 |
| `badata_entrypoint_21` | `state_animation` | 200 | 0 | 0 | 0 |
| `badata_entrypoint_21` | `state_animation` | 200 | 0 | 0 | 0 |
| `badata_entrypoint_21` | `state_animation` | 200 | 0 | 0 | 0 |
| `badata_entrypoint_21` | `state_animation` | 200 | 0 | 0 | 0 |
| `badata_entrypoint_22` | `fall_die_state` | 200 | 0 | 0 | 0 |
| `badata_entrypoint_22` | `fall_die_state` | 200 | 0 | 0 | 0 |
| `badata_entrypoint_22` | `fall_die_state` | 200 | 0 | 0 | 0 |
| `badata_entrypoint_22` | `fall_die_state` | 200 | 0 | 0 | 0 |
| `badata_entrypoint_23` | `state_animation` | 200 | 0 | 0 | 0 |
| `badata_entrypoint_23` | `state_animation` | 200 | 0 | 0 | 0 |
| `badata_entrypoint_23` | `state_animation` | 200 | 0 | 0 | 0 |
| `badata_entrypoint_23` | `state_animation` | 200 | 0 | 0 | 0 |
| `badata_entrypoint_24` | `falling_state` | 200 | 0 | 0 | 0 |
| `badata_entrypoint_24` | `falling_state` | 200 | 0 | 0 | 0 |
| `badata_entrypoint_24` | `falling_state` | 200 | 0 | 0 | 0 |
| `badata_entrypoint_24` | `falling_state` | 200 | 0 | 0 | 0 |
| `badata_entrypoint_26` | `hurt_state` | 200 | 0 | 0 | 0 |
| `badata_entrypoint_26` | `hurt_state` | 200 | 0 | 0 | 0 |
| `badata_entrypoint_26` | `hurt_state` | 200 | 0 | 0 | 0 |
| `badata_entrypoint_26` | `hurt_state` | 200 | 0 | 0 | 0 |
| `badata_entrypoint_27` | `knocked_state` | 200 | 0 | 0 | 0 |
| `badata_entrypoint_27` | `knocked_state` | 200 | 0 | 0 | 0 |
| `badata_entrypoint_27` | `knocked_state` | 200 | 0 | 0 | 0 |
| `badata_entrypoint_27` | `knocked_state` | 200 | 0 | 0 | 0 |
| `badata_entrypoint_28` | `speed_animation` | 200 | 0 | 0 | 0 |
| `badata_entrypoint_28` | `speed_animation` | 200 | 0 | 0 | 0 |
| `badata_entrypoint_28` | `speed_animation` | 200 | 0 | 0 | 0 |
| `badata_entrypoint_28` | `speed_animation` | 200 | 0 | 0 | 0 |
| `badata_entrypoint_29` | `state_animation` | 200 | 0 | 0 | 0 |
| `badata_entrypoint_29` | `state_animation` | 200 | 0 | 0 | 0 |
| `badata_entrypoint_29` | `state_animation` | 200 | 0 | 0 | 0 |
| `badata_entrypoint_29` | `state_animation` | 200 | 0 | 0 | 0 |
| `badata_entrypoint_31` | `state_animation` | 200 | 0 | 0 | 0 |
| `badata_entrypoint_31` | `state_animation` | 200 | 0 | 0 | 0 |
| `badata_entrypoint_31` | `state_animation` | 200 | 0 | 0 | 0 |
| `badata_entrypoint_31` | `state_animation` | 200 | 0 | 0 | 0 |
| `badata_entrypoint_32` | `state_animation` | 200 | 0 | 0 | 0 |
| `badata_entrypoint_32` | `state_animation` | 200 | 0 | 0 | 0 |
| `badata_entrypoint_32` | `state_animation` | 200 | 0 | 0 | 0 |
| `badata_entrypoint_32` | `state_animation` | 200 | 0 | 0 | 0 |
| `badata_entrypoint_34` | `resting_state` | 200 | 0 | 0 | 0 |
| `badata_entrypoint_34` | `resting_state` | 200 | 0 | 0 | 0 |
| `badata_entrypoint_34` | `resting_state` | 200 | 0 | 0 | 0 |
| `badata_entrypoint_34` | `resting_state` | 200 | 0 | 0 | 0 |
| `badata_entrypoint_35` | `arrival_resting_state` | 200 | 0 | 0 | 0 |
| `badata_entrypoint_3` | `state_animation` | 200 | 0 | 0 | 0 |
| `badata_entrypoint_3` | `state_animation` | 200 | 0 | 0 | 0 |
| `badata_entrypoint_3` | `state_animation` | 200 | 0 | 0 | 0 |
| `badata_entrypoint_3` | `state_animation` | 200 | 0 | 0 | 0 |
| `func_808006AC_badata` | (runs as the allowed callee of the rows above, no direct case) | - | - | - | - |

### Deviations from the plan

`func_808006AC_badata` has no direct case: its table is a pointer parameter; it runs as the allowed callee of `_3`, `_21` and the others. `badata_entrypoint_20` advances the seed `D_8012C7F0` (written back through the call state); `_28` returns a function pointer as `I32`; `D_80801688` is ROM data, not a state word.

### C lookups

None.

### Glitch candidates and narrowed domains

None.

### Declarations added or missing

`FormBounds` (`form_data.rs`).

## Wave 4c rest

Plan `g3/form_data`: 21 functions of the rest list, 1404 bytes, all of `overlays/ba/data.c` (the TU's other functions are on main from K0-a, K1a and K1b; the 8-byte `_badata_entrypoint_N` jump stubs count with their functions), so the TU is "ported".

Files: `state_machine/form_data.rs` (the items below, `FormData::step_sound`, aliases of the rows of `state_animation`), a sentence in the doc of `StepSoundWorld` (`effects/sounds.rs`); specification `form_data_rest.toml` (generated by `scripts/gen_spec_form_rest.py`: the player, state table, party mode, arrival and the first tables are those of `form_data_k1b.toml`, the new tables are the case's state by symbol and size); adapter `actors_player_form_data.rs` extended (`SPEC_REST`, `rest_call`, `step_lists`); fragment `integration/mapping.toml`.

### Functions: cases, traps, mismatches, fix

Each entry that classifies is repeated for the services' answers (medium class 1 and 2, movement class 0 and 3): 4 entries of 200 cases each; `badata_entrypoint_30` has one entry of 207 cases.

| Original | Rust item | Entries x cases | Traps | Undefined | Mismatches |
|---|---|---|---|---|---|
| `badata_entrypoint_0`, `_1`, `_2`, `_4`, `_5`, `_7`, `_9`, `_10`, `_11` | `state_animation` (aliases added; one table each) | 9 x 4 x 200 | 0 | 0 | 0 |
| `badata_entrypoint_6` | `fall_die_profile` | 4 x 200 | 0 | 0 | 0 |
| `badata_entrypoint_8` | `jump_profile` | 4 x 200 | 0 | 0 | 0 |
| `badata_entrypoint_12`, `_13` | `slide_animations` (`_13` the first pair, `_12` the second) | 2 x 4 x 200 | 0 | 0 | 0 |
| `badata_entrypoint_14`, `_15` | `walks_on_ground`, `turns_in_rest` | 2 x 4 x 200 | 0 | 0 | 0 |
| `badata_entrypoint_18` | `step_pitch_offset` | 4 x 200 | 0 | 0 | 0 |
| `badata_entrypoint_25` | `jumping_state` | 4 x 200 | 0 | 0 | 0 |
| `badata_entrypoint_30` | `locked_rest_state` | 207 | 0 | 0 | 0 |
| `badata_entrypoint_17`, `_19` | `step_sound` (`StepSoundTable::Primary`, `Alternate`) | 2 x 4 x 200 | 0 | 0 | 0 |
| `func_80800AA4_badata` | `step_sound` (with the case's own table: the answer is whether the index is in range) | 4 x 200 | 0 | 0 | 0 |

Runs: oracle run 1 (`w5-o0001`) did not compile (the adapter read an input with `bits()`); run 2 (`w5-o0002`) failed on the specification only (the allowed callees `func_80800000_badata` and `func_808006AC_badata` were missing: the original left the allowed code); run 3 (`w5-o0003`) failed for `_17` and `_19` the same way (`func_80800AA4_badata`); run 4 (`w5-o0004`) 0 mismatches in all 141 entry lines (the 33 of K0-a to K1b and the 108 new). Gate runs: see the final message.

### Deviations from the plan

- F10 (`step_sound`) answers the narrow trait `StepSoundWorld` of g5/sounds as the coordinator accepted: a free function `form_data::step_sound` (the plan's F10) and `form_data::step_sound_played(world, player, second_list, index)` in the trait's own form (the `second_list` flag, the index, the result `effects::sounds::StepSound`, whose `more` is "in range"), so the later implementation for the concrete world is one call. No blanket `impl StepSoundWorld for W` was made: the oracle adapter of the rest of the sounds implements the trait for its own world (which also implements `PlayersState` and `LifecycleWorld`), so a blanket impl over `FormBounds` would overlap it (E0119). No concrete world exists on main yet; the method that waits for that impl is `StepSoundWorld::step_sound` (used by `play_step_sound`). The doc of the trait names the call.
- `step_sound_played` has no entry of its own (a thin wrapper: the list by the flag, the conversion): its parts are verified through `step_sound` and the unit test of `into_step_sound`; the flag's mapping to the lists is an assumption \[A\] until the concrete world's implementation of `StepSoundWorld` exists.
- `FormData::step_sound(table, profile, index)` is the pure method under the free function (like `FormData::state_animation`), so that the made-up-rows unit tests need no world. `StepSoundChoice::into_step_sound` converts to the trait's type.
- `locked_rest_state` takes the `ControlLock` and matches its constants: the lock that faces (4) shares the listening state with the lock that listens (2), as the plan says.
- The state ids of `locked_rest_state` are the named constants `PlayerStateId::REST_LOCKED`, `REST_LISTENING`, `REST_WAITING` of main.
- The plan's other items (F4 to F8, F11, F14 to F16 of the rest) are as planned: the profile is classified, the row is read.

### C lookups

`func_80800AA4_badata`, `badata_entrypoint_17`, `_18`, `_19` read once (kind: plan unclear, the negative index): the original writes the three values and returns "out of range" for an index not below the count (signed comparison, count as stored), and for a negative index reads before the list. The C showed nothing the plan did not say. `badata_entrypoint_6`, `_8`, `_12`, `_13`, `_25`, `_30` read once for the field order (the arguments and which halfword is which): as planned.

### Glitch candidates and narrowed domains

- A negative index of `step_sound` reads before the list in the original (no defined answer): the port panics "step_sound: a negative index N" (unit test); the specification's index domain starts at 0. Plan Q-4c3-6.
- A count beyond the list's length reads beside the list in the original: the port panics "step_sound: the list has no entry N" (unit test); the specification's lists have eight entries and the counts are 0 to 8, so a count of 8 with index 7 is the largest valid read.
- The table ids a look-up reads are the 36 profiles (the enum cannot leave the table); unchanged from K1b.
- DEVIATIONS rows: none new (the glitch candidates above are the plan's own, Q-4c3-6).

### Declarations added or missing

`fall_die_profile`, `jump_profile`, `slide_animations`, `walks_on_ground`, `turns_in_rest`, `jumping_state`, `locked_rest_state`, `step_sound`, `step_sound_played`, `step_pitch_offset`, `FormData::step_sound`, `StepSoundTable`, `StepSoundChoice` (with `into_step_sound`). Nothing missing.

### Helpers

No new port_tests module: the adapter `actors_player_form_data.rs` is extended (it has `SPEC`); no `lib_rs.txt` is needed.

### Deferred entries

None added, none closed. The tables of `FormData` are ROM content: no value of them is in the code, a test, a specification comment or this report (lesson vii); the unit tests use made-up rows.
