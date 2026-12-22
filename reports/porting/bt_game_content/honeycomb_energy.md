# Findings report: `bt_game_content::collectibles::honeycomb_energy` (wave 5, unit `5a-5/honeycomb_energy`)

Port of the honeycomb energy kinds: `overlays/ch/honey.c` (overlay `chhoney`, 424, 16 functions: the placed honeycomb, the honey drop and the big honey drop
with their roll, count, blink and refill states). 16 of 16 functions ported, none deferred. Plan: `plans/5a/g5/honeycomb_energy.md`. `rest_fns.py` on the plan:
**0 open**. Shared report of the brief (nests and honeycomb energy): see `nests.md`.

Files (content crate, `crates/bt-game-content/src/collectibles/`): `honeycomb_energy.rs`, `honeycomb_energy/{shared,tests}.rs`; `collectibles.rs`/`state.rs` as in `nests.md`.
Specification: `verification/specs/bt_game_content/collectibles/honeycomb_energy.toml` (15 entries for 15 of 16 functions, layouts `Marker`, `Drop`). Adapters:
`content_collectibles_honeycomb_energy.rs`, `content_collectibles_honeycomb_energy_world.rs` (`impl HoneyServices for KindsWorld`),
`tests/content_collectibles_honeycomb_energy.rs`.

## Functions

| Original | Rust item |
|---|---|
| `chhoney_entrypoint_0`, `_1`, `_2` | `placed_honeycomb_entry`, `honey_drop_entry`, `big_honey_drop_entry` |
| `func_80800000` value for the level | `step_for_level` |
| `func_808000C4` enter state, `_80800244` first update, `_80800328` collect, `_8080046C` message, `_80800634` remove | `enter`, `first_update`, `collect`, `on_message`, `on_remove` |
| `func_80800688` cap, `_80800754` twinkle | `cap`, `twinkle` |
| `func_80800870` tick, `_808008F8` roll, `_808009BC` count up, `_80800A5C` update, `_80800EB0` lifetime over | `tick`, `roll`, `count_up`, `update`, `lifetime_over` |

## Shape

Three kinds as `KindEntry`s over one narrow `HoneyServices: PickupKindsServices` (rule 19). The drop's local state is `HoneyDrop` (blinks, lifetime, step, tick; words +0x24..+0x30).
The count of live drops (`D_80127194`) is `HoneycombEnergy::drops` (`collectibles.honey_drops`). ROM content for W2b (`HoneycombEnergyData`, `collectibles.honeycomb_energy`, no load rows written): `found_ids`
(`D_80801020_chhoney`), `tick_sound` (`D_80801028_chhoney`), `loop_sound` (`D_80801038_chhoney`); the descriptor addresses `D_80801048`, `D_80801090`, `D_808010D8` are consts.

## Stage F: `framework::manager::free` and the live-drop count (coordinator, 2026-12-21)

`reset_honey_drops` left `CollectiblesWorld` and became its own one-method trait `bt_game_core::collectibles::HoneyDropsWorld`, so `free` (and `end_map`, `free_population`) take a NARROW bound (`+ HoneyDropsWorld`);
`Framework::honey_drops` was removed (the count lives in `HoneycombEnergy`). Foreign files touched (local hunks):
`bt-game-core`: `collectibles.rs` (the trait, doc), `actors/framework/world.rs` (re-export, field removed), `actors/framework/manager.rs` (bound, call), `actors/framework/population.rs` (two bounds, import, the test world's
separate `impl HoneyDropsWorld` and the `reset_honey_drops` entry in `the_map_ends_with_the_taxi_pack_then_the_actor_system_then_the_zones`), `actors/framework/messages.rs` (`Message::REAPPEAR`);
runner `port_tests`: `actors_framework_manager.rs` (`TestWorld::honey_drops` and its `impl HoneyDropsWorld`), `actors_framework_spawn_respawn.rs`, `actors_framework_spawn_respawn_lifecycle.rs`, `actors_framework_talk_control_item_joy.rs`, `subsystems_cheats.rs`
(a separate `impl HoneyDropsWorld` each), `content_collectibles_kinds_world.rs` (fields), `lib.rs` (four `pub mod`).

## Services methods (rule 19a): one line each

All are methods of `HoneyServices` (`honeycomb_energy/shared.rs`; port item and bound in each doc comment).

| Method (original) | Port item | Bound / why a service |
|---|---|---|
| `frame_count` (`func_8001211C`) | `FrameCounter::frames` | EngineWorld |
| `current_level` (`D_8012762C`) | `ManagerWorld::current_level` | state, not a call |
| `next_int_in` (`func_800DC128`) | `Rng::next_int_in` | EngineWorld |
| `reset_activity_radius` (`_subaddieDll_entrypoint_4`) | `kit::util::reset_activity_radius` | D-W5-52: the original reads the kind's descriptor through the actor's kind pointer, which the narrow case cannot hold |
| `refill_health` (`func_8008FC50`) | `main_player_gain_health` | PartyWorld + PlayerWorld |
| `shown_health` (`func_8008FC00`) | `main_player_health` | PartyWorld + VitalsWorld |
| `max_health` (`func_8008FC28`) | `main_player_max_health` | PartyWorld + VitalsWorld |
| `set_shown_health` (`func_8008FC70`) | `set_main_player_health` | PartyWorld + VitalsWorld |
| `show_health_display` (`func_8008FBE0`) | `show_health_display` | UiWorld |
| `set_main_control_lock` (`func_80090708`) | `set_main_player_control_lock` | PartyWorld + PlayerWorld |
| `skip_allowed` (`func_80090080`) | `main_player_take_talk_button` | PlayersState |
| `hold_frames` (`func_80016B30`) | `Controller::hold_frames` | InputWorld |
| `start_timer` (`func_800CE8D8`) | `timers::start_timer` | TimerState |
| `enable_timer` (`func_800CE88C`) | `timers::enable_timer` | TimerState |
| `timer_expired` (`func_800CEAD0`) | `timers::timer_expired` | TimerState |
| `set_hud_extra` (`func_800FA9F4`) | `ui::set_slot_option` | UiState + UiWorld |
| `play_with_pitch_and_volume` (`func_800C3FC0`) | `Sfx::play_with_pitch_and_volume` | SoundWorld |
| `set_default_pitch` (`func_800C4B64`) | `Sfx::set_default_pitch` | SoundWorld |
| `player_within` (`func_8010CAC0`) | `PlayerSense::player_within` | PlayerSenseWorld |
| `map_has` (`func_800EA068`) | `manager::map_has` | ManagerState + ManagerWorld |
| `bone_position` (`_subaddieskeleton_entrypoint_0`) | `kit::skeleton::bone_position` | ResourceWorld |
| `update_loop_sound` (`_subaddieaudioloop_entrypoint_4`) | `kit::audio::update_loop_sound` | ActorWorld + SoundWorld |
| `acquire_shared` (`func_8010DC50`) | `animation::shared::acquire_shared` | AnimationWorld + EngineWorld + ModelRenderWorld + SharedAnimationTable |
| `release_shared` (`func_8010DCB4`) | `animation::shared::release_shared` | AnimationWorld + EngineWorld + ModelRenderWorld |
| `apply_shared` (`func_8010DD20`) | `animation::shared::apply_shared` | DrawWorld + GfxWorld + SharedAnimationTable |
| `set_part_selector` (`func_800DF744`) | `ModelSettings::set_part_selector` | ModelRenderWorld |
| `draw_with_message_setup` (`func_801018A4`) | `model_draw::draw_with_message_setup` | DrawWorld + ManagerWorld |
| `follow_path` (`func_80105834`) | `bt_game_core::subsystems::paths::follower::follow_path` | PathsEnv |

## Direct calls whose originals are stubbed or need state the case lacks (D-W5-52, rule 20)

| Port item | Bound | State the original needs | Coverage gap |
|---|---|---|---|
| `reset_activity_radius` (`_subaddieDll_entrypoint_4`) | service | the kind descriptor through the actor's kind pointer | stub log in the oracle; unit tests pin the argument |
| `cap` (`func_80800688`) | `ActorWorld` + framework | the framework's actor array (`_subaddiefind_entrypoint_6`) | not in the spec (15 of 16 functions); unit-tested over a recording crowd (oldest visible, not the current, the 14-actor limit, the three ids) |
| `on_message` activation (0x95) | `ActorWorld` | counts the live drops and calls the cap | the spec's message range stops below 0x95; unit-tested (`the_activation_counts_the_drop_and_the_eleventh_removes_the_oldest` and the disabled/another-marker cases) |

## Deviations from the plan and decisions

- **`HoneyServices` replaces the plan's world traits**; the live-drop count is the module's own state, reset through the narrow `HoneyDropsWorld` (above).
- **Regeneration**: see `nests.md` (the `HoneyDropsWorld` stand-in panics at `free` until W2b wires it).
- **Honey twinkles** run the original's trig helpers (`func_800136D0` .. `func_80013B70`) for real in the oracle (spec `allow`), as the Jinjo's.

## Glitch candidates and narrowed domains (coverage gaps)

- `cap` and the activation message: unit-tested only (above).
- Float boundaries (blink and refill thresholds) are hit by random floats with probability 0: pinned by unit tests with exact values.

## Tests and checks

- MODULES entries to add (`port_tests/src/lib.rs`, already in my tree): `content_collectibles_honeycomb_energy::SPEC` (the world module has none).
- Unit tests: 43 in `honeycomb_energy/tests.rs`.
- Oracle: runs w5-o0006 .. o0009 (see `nests.md` for the count). On the final tree: w5-o0009 (15 entries, 0 mismatches). Failures on the way: the original's `func_800F1574` (timer step), `func_800137AC`..`func_80013B70` (trig), `func_80800000_chhoney`
  allowed; the dialog's position argument is a pointer; the message hook's data input is a marker object; `func_8010DD20`'s model is a pointer.
- Mutants: see the section below (shared with `nests.md`).

## Mutants (final section, for both reports)

319 ids (`scratch/gen_mutants.py` -> `scripts/mutants.toml`: operators, comparisons, booleans, constants and indexes on every line of the ported bodies of `nests.rs` (n001..n147) and `honeycomb_energy.rs`
(h001..h163), plus nine compiling copies of build-error mutants appended: n148..n152, h164..h167). First rounds (w5-0001..0003, 310 ids): 262 caught, 28 caught-unit, 11 survived, 9 build-error; the
survivors that were gaps were closed by unit tests: the bound count of `next_learned_row` (n093, n096: one ability ask per row), the refill at a timer of exactly zero (h155), the cap's 14-actor limit (h022) and
the cap's ids (h165). **Final round on the final tree**, each result reading "source hash of the result = source hash of the final tree: yes":
w5-0006 (n001..n152): 129 caught, 12 caught-unit, 5 build-error (n002, n003, n020, n028, n147, copied by n148..n152), 6 survived;
w5-0007 (h001..h167): 140 caught, 21 caught-unit, 4 build-error (h002, h047, h049, h163, copied by h164..h167), 2 survived.

The 8 survivors are equivalent:
- **n079** `* sign` to `/ sign` (the roll speed of the egg nests): the sign is +1.0 or -1.0, so the division gives the same float.
- **n099** `index > 0` to `>= 0` and **n102/n104/n105/n106** (`index - 1` to `index + 1`, `index - 2` ...) in the walk-back of `next_learned_row`: the walk-back starts at a separator row (marker -1);
  in the ROM table the separators (rows 5 and 8) are never row 0 and are preceded and followed by ordinary rows, so the neighbours tested give the same answer (a hand-made table with two separators in a row would tell them apart, the ROM's does not).
- **h048/h166** (`found_ids` default `ActorId(0)` to another value): the default of `HoneycombEnergyData` is a placeholder that W2b's load rows overwrite; the unit tests and the oracle set the ids.

The 33 caught-unit mutants are thresholds and exact boundaries that random inputs do not hit or states outside the spec's ranges: the note variant limit (NOTE_VARIANTS, `variant <= 0 || variant >= 18`), the
cross-fade alpha (the stub log of `draw_nest_model` compares the call order, not the float of the fade), the egg nest's variant switch, the honey cap and the activation message (outside the spec: 15 of 16 functions,
message range below 0x95), and the float boundaries of the refill, blink and count states (`0.2`, `<=` on the timer). Each is pinned by a named unit test.
Checks on the final tree: `cargo fmt --check` (both repos), clippy `-D warnings` (`bt_game_content --lib --tests`, `bt_game`/`bt_game_core --lib --tests`, `port_tests --lib`), `cargo doc` with `-D warnings` (both repos),
`check_mapping.py tree` (84 modules, 0 problems), `types_classify --check`, `lint_port.py` (0 findings), `gen_world_forwarding.py` and `--check`: clean. Gate: see the final message.
