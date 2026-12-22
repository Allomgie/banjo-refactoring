# Findings report: `bt_game_content::collectibles::nests` (wave 5, unit `5a-5/nests`)

Port of the nests: `overlays/ch/nests.c` (overlay `chnests`, 191, 47 functions: the table-driven egg and feather nests, the special nests, the note and
treble clef nests, the two cycling nests and the 13 descriptor getters). 47 of 47 functions ported, none deferred. Plan:
`plans/5a/g5/nests.md`. `rest_fns.py` on the plan: **0 open**. The honeycomb energy of the same brief is in `honeycomb_energy.md`.

Files (content crate, `crates/bt-game-content/src/collectibles/`): `nests.rs`, `nests/{shared,tests}.rs`; `collectibles.rs` (module, bound, 13 `kinds.push`,
registry now 43 kinds), `state.rs` (`Collectibles.nests`, `.honeycomb_energy`, `.honey_drops`). Specification
(`verification/specs/bt_game_content/collectibles/`): `nests.toml` (47 entries; layouts `Marker`, `Nest`, `CyclingNest`). Adapters and tests
(`mips-runner/port_tests`): `content_collectibles_nests.rs`, `content_collectibles_nests_world.rs` (`impl NestsServices for KindsWorld`) and
`tests/content_collectibles_nests.rs`; `content_collectibles_kinds_world.rs` extended (`NestsAdapter`, `HoneyAdapter` fields, the EEPROM replay in
`mark_collected`).

## Functions

| Original | Rust item |
|---|---|
| `chnests_entrypoint_0` .. `_4` (the five egg nests), `_5` special, `_6` item 45, `_7` red feather, `_8` gold feather, `_9` note, `_10` treble clef, `_11`/`_12` cycling egg/feather | `nests::{blue_egg,fire_egg,grenade_egg,ice_egg,clockwork_egg}_nest_entry`, `special_nest_entry`, `item_45_nest_entry`, `{red,gold}_feather_nest_entry`, `note_nest_entry`, `treble_clef_nest_entry`, `cycling_{egg,feather}_nest_entry` |
| `chnests_entrypoint_13` | `nests::nest_value` |
| `func_80800000` set up, `_80800098` special first update, `_808000E8` first-time text | `set_up`, `special_first_update`, `show_first_time_text` |
| `func_80800144` give reward, `_808001F0` take, `_808002E0` hide, `_80800324` take and hide, `_8080034C` reappear | `give_reward`, `take`, `hide`, `take_and_hide`, `reappear` |
| `func_808003AC` update, `_808003F4` message | `update`, `on_message` |
| `func_80800670` take note, `_808006C4` note first update, `_808007C8` note update, `_8080082C` draw note | `take_note`, `note_first_update`, `note_update`, `draw_note` |
| `func_80800898` draw nest, `_8080093C`/`_808009D4` egg/feather animation, `_80800960`/`_808009F8` nothing on removal, `_80800968`/`_80800A00` draw with row part | `draw_nest`, `apply_{egg,feather}_animation`, `nothing_on_removal`, `draw_nest_with_row_part` |
| `func_80800A74` next learned row, `_80800B4C` restart cycle, `_80800B80` cycle if flagged, `_80800BA0` set row, `_80800BD8` cycle first update | `next_learned_row`, `restart_cycle`, `cycle_if_flagged`, `set_row`, `cycle_first_update` |
| `func_80800C3C` cycle update, `_80800D8C` draw cycling, `_80800ED8`/`_80800F08` cycling first updates | `cycle_update`, `draw_cycling`, `cycling_{egg,feather}_first_update` |
| `func_80801014`/`_808010A0` kind tests | `is_egg_kind`, `is_feather_kind` |

## Shape

13 kinds as `KindEntry`s over one narrow `NestsServices: PickupKindsServices` (rule 19). The nest's local state is `Nest` (the words at actor +0x18..+0x30: saved
state, row, note, section, two floats, phase) under `impl KindState`; the marker kind (the top ten bits of the marker's word at +0x24) is the port's marker
kind. ROM content for W2b (`NestsData`, `collectibles.nests`, no load rows written): `rows` (the 14-row nest table `D_80801118_chnests`) and `respawn`
(`D_808011DC_chnests`, three ranges (10,15), (20,30), (45,60)). The ROM descriptor addresses `D_808011E8_chnests` .. `D_80801548_chnests` are consts of
`nests.rs` (`DESCRIPTORS`).

## Services methods (rule 19a): one line each

All are methods of `NestsServices` (`nests/shared.rs`; port item and bound in each doc comment). The service is each original callee the oracle replaces by
a stub (R-reach).

| Method (original) | Port item | Bound / why a service |
|---|---|---|
| `section_of` (`_subaddiesect_entrypoint_1`) | `kit::section::section_of` | ActorWorld + SpatialWorld |
| `probe_section_floor` (`_subaddiesect_entrypoint_2`) | `kit::section::probe_section_floor` | ActorWorld + SpatialWorld |
| `give_item` (`func_800F7664`) | `state_machine::requests::give_item` | SendBounds |
| `has_egg_kind_7` (`func_800F7150`) | `player::api::state::has_egg_kind_7` | PlayersState |
| `in_multiplayer` (`func_800D3948`) | `SessionWorld::is_multiplayer` | SessionWorld |
| `collected_state` (`func_800D0B68`) | `registry::collected_state` | CollectibleServices |
| `notes_before_world` (`func_800D13E8`) | `Collectibles::notes_before_world` | reached through the collectibles' state |
| `current_level` (`D_8012762C`) | `ManagerWorld::current_level` | state, not a call |
| `ability_learned` (`func_800C6E38`) | `Progress::ability_learned` | ProgressWorld |
| `acquire_shared` (`func_8010DC50`) | `animation::shared::acquire_shared` | AnimationWorld + EngineWorld + ModelRenderWorld + SharedAnimationTable |
| `release_shared` (`func_8010DCB4`) | `animation::shared::release_shared` | AnimationWorld + EngineWorld + ModelRenderWorld |
| `apply_shared` (`func_8010DD20`) | `animation::shared::apply_shared` | DrawWorld + GfxWorld + SharedAnimationTable |
| `reset_activity_radius` (`_subaddieDll_entrypoint_4`) | `kit::util::reset_activity_radius` | D-W5-52: the original reads the kind's descriptor through the actor's kind pointer, which the narrow case cannot hold |
| `draw_nest_model` (`func_800D674C`, `func_80101970`, `func_80106A98`, `func_800DF830`, `func_800DF410`, `func_800DE448`) | the model asset cache, `set_draw_distance_of`, `choose_lighting_mode`, `ModelSettings::set_render_mode(1)`, `set_env_alpha`, `ModelDraw::draw` | `ModelRenderWorld + DrawWorld + ManagerWorld`; one composite service, the original is six stubbed calls whose order the stub log pins |
| `draw_with_message_setup` (`func_801018A4`) | `model_draw::draw_with_message_setup` | DrawWorld + ManagerWorld |
| `clear_part_selectors` (`func_800DF3E0`) | `ModelSettings::clear_part_selectors` | ModelRenderWorld |
| `set_part_selector` (`func_800DF744`) | `ModelSettings::set_part_selector` | ModelRenderWorld |

Methods the pickups already give (`PickupKindsServices`: collect, light, content, actor worlds) are reused, not repeated.

## Direct calls whose originals are stubbed or need state the case lacks (D-W5-52, rule 20)

| Port item | Bound | State the original needs | Coverage gap |
|---|---|---|---|
| `reset_activity_radius` (`_subaddieDll_entrypoint_4`) | service | the kind descriptor through the actor's kind pointer | stub log in the oracle; unit tests pin the argument |
| `draw_nest_model` (six stubbed calls) | service | the model asset cache and the draw state | the composite is one service; its order of stub calls is compared, the drawing itself is not |
| EEPROM test `(_gleeprom_entrypoint_0() >> 24) == 16` | dropped (DEVIATIONS section 3) | the EEPROM word | the spec stubs the word as 0x10000000; the adapter replays the stub call in `NestsServices::give_item` and `mark_collected` so the logs stay comparable |

## Deviations from the plan and decisions

- **`NestsServices` replaces the plan's world traits** (narrow trait, erratum 2026-12-20). `nest_value` is an item of the module, and `World` forwards the existing up-call (coordinator, 2026-12-21).
- **`next_learned_row` is bounded** (`func_80800A74_chnests`, DEVIATIONS section 1; author's direction 2026-12-21): the original never ends when the walk starts at a group's first row (row 0) and
  no ability of the group is learned (the separator sends it back to the row without the start test) and reads past the table from row 13. The port gives up after one
  step per table row and answers the row itself. The oracle domain is rows 1..12 (`Nest.row`), the unit test `a_walk_that_never_ends_in_the_original_ends_after_one_step_per_row_and_answers_the_row`
  pins the bound (one ability ask per row). I wrote the DEVIATIONS row in my tree (section 1) and the dropped EEPROM test (section 3).
- **Presentation bits 15..14** are the actor's render mode (`PresentationFlags::set_render_mode`), not the light mode (6..7): the original writes byte 0x7A `& ~0xC0 | 0x80/0x40` in the cross-fade (found by the oracle).
- **`Message::REAPPEAR` (0x76)** added to `bt-game-core/.../messages.rs` (local hunk, accepted by the coordinator).
- **Regeneration (`gen_world_forwarding.py`)**: `crates/bt-game/src/world/forward/content_collectibles.rs` (new `NestsServices` and `HoneyServices` stand-in modules, `not_ported!`) and `.../collectibles.rs` (the `HoneyDropsWorld` stand-in: it panics at `framework::manager::free` until W2b wires it). `--check`: 46 files, 0 changed.
- **`pickups/tests.rs`**: the registry test expects 43 kinds and uses `unreachable_nests_services!` and `unreachable_honey_services!`.
- **Integration fragments** (`workers/w5/integration/`): `lib_rs.txt` (four `pub mod` lines, already in my tree), `mapping.toml` (the two TUs `overlays/ch/nests.c` and `overlays/ch/honey.c`, `status = "ported"`, `rust_notes`). No `types.toml`, no `deferred.toml`, no override rows, no config edits.

## Glitch candidates and narrowed domains (coverage gaps)

- **`next_learned_row`** (above): rows 1..12 only; the bounded case is unit-tested.
- **`draw_nest_model`**: the drawing itself is a stub; the oracle compares the call order and the arguments.
- **Cycling nests**: the layout `CyclingNest` restricts the kind value (ids bits 8..0) to table rows 0..13 (the original reads past the table otherwise).
- **Message hook**: the touch (0x3E) takes the toucher's marker object, every other message the raw word.

## rest_fns

`python3 workers/rest_fns.py --repo .../w5/banjo-refactoring plans/5a/g5/nests.md`: **0 open** (nests.c 47 ported, 0 deferred).

## Tests and checks

- MODULES entries to add (`port_tests/src/lib.rs`, already in my tree): `content_collectibles_nests::SPEC` (the world module `content_collectibles_nests_world` has none).
- Unit tests: 42 in `nests/tests.rs` (a recording world over the full stack) plus the registry test of `pickups/tests.rs`.
- Oracle: 9 runs in all for the unit (w5-o0001 to w5-o0009; nests: w5-o0001 .. o0005, honey o0006 .. o0009). nests on the final tree: w5-o0005 (47 entries, 0 mismatches). Failures on the way: the spec's marker layout (a
  value that is not a u32), `func_800F1574` (the timer step) allowed, the table index range of `set_row` and the cycling layout, the model argument of `func_8010DD20` (a pointer for the message hook),
  the render-mode bits of the cross-fade, the marker's low word written back.
- Mutants: see the section below.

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
