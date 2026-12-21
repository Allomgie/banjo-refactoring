## Findings: bt_game_content::interactables::mumbo_pad (from overlays/ch/mumbo/pad.c, padstatue.c, swampplatform.c, lifeforcespell.c, sunlightspell.c; wave 5, unit 5a-2 U5)

5a-2 U5 of layer 5a: the Mumbo pad family, 34 functions in five TUs. `rest_fns.py` on `docs/plans/5a/g2/mumbo_pad.md`: 0 open.

| TU | Rust | Functions | Compared | Cases | Traps | Mismatches |
|---|---|---|---|---|---|---|
| `overlays/ch/mumbo/pad.c` | `mumbo_pad` | 11 | 10 + `chmumbopad_entrypoint_1` (descriptor getter, the kind's entry) | 6000 each | 0 | 0 |
| `overlays/ch/mumbo/padstatue.c` | `mumbo_pad::statue` | 3 | 2 + the getter | see `mumbo_pad_statue.toml` | 0 | 0 |
| `overlays/ch/swampplatform.c` | `mumbo_pad::spells::enlarge_platform` | 6 | 5 + the getter | see spec | float-to-int where the original traps | 0 |
| `overlays/ch/lifeforcespell.c` | `mumbo_pad::spells::life_force` | 6 | 4 (`spawn` see gaps) + the getter | see spec | 0 | 0 |
| `overlays/ch/sunlightspell.c` | `mumbo_pad::spells::oxygenate` | 8 | 7 + the getter | see spec | `aim_from_sun` float-to-int | 0 |

Oracle runs of this unit: 23 (see Verification).

### The port

- `interactables/mumbo_pad.rs`: the pad kind (`MUMBO_PAD` 0x2B0, overlay 437): `MumboPad` (the number from the map), `MumboPadData` (the four ROM tables), `MumboPadSpot` (the cast point in the local block), the narrow `MumboPadServices` (19 methods), `MumboPadKindWorld`, `MumboPadFamilyWorld`, `mumbo_pad_kinds`, and the functions `place_at_prop`, `own_flag_set`, `job_done`, `pad_of_map`, `first_update`, `update`, `on_message`, `walk_player_on`, `cast`, `on_player`. `MumboPadWorld::spell_target` is `chmumbopad_entrypoint_0` (wave 4's `HealServices::spell_target` is answered by it).
- `mumbo_pad/statue.rs` (`PAD_STATUE` 0x202, `StatueServices`, 3 methods), `mumbo_pad/spells.rs` (`SpellServices`, 27 methods; `with_effect` = one `func_80100094` fetch, then detach, call, attach), and the three spell kinds: `spells/enlarge_platform.rs` (`SWAMP_PLATFORM` 0x28E), `spells/life_force.rs` (`LIFE_FORCE_SPELL` 0x45C), `spells/oxygenate.rs` (`SUNLIGHT_SPELL` 0x297).
- Core hunks (small): `Message::MUMBO_SPELL` (0x4B) and `Message::SPELL_DONE` (0x4C) in `messages.rs`; `GameFlag::MUMBO_SPELL_ASKED` (0x9DE) / `MUMBO_SPELL_DONE` (0x9DF) defined in `transformations/mumbo/states/cast_spell.rs` and used by `mumbo/spells/heal.rs` and `golden_goliath/statue.rs` instead of their local numbers.
- `interactables.rs` (`pub mod mumbo_pad;`, `MumboPadFamilyWorld` in the `InteractablesWorld` bounds and blanket impl, the kinds), `state.rs` (the five `Interactables` fields).
- Adapters (`mips-runner/port_tests/src/`): `content_interactables_mumbo_pad.rs` (`SPEC`), `content_interactables_mumbo_pad_statue.rs` (`SPEC`), `content_interactables_mumbo_pad_spells.rs` (`SPEC` = `mumbo_pad_enlarge_platform.toml`, `SPEC_LIFE_FORCE`, `SPEC_OXYGENATE`, `SPECS`). `port_tests/src/lib.rs` carries the three `pub mod` lines in the worker's tree; `integration/lib_rs.txt` has them.
- **Specifications (extra specs to name for MODULES)**: `mumbo_pad.toml` (primary of the pad adapter), `mumbo_pad_statue.toml`, `mumbo_pad_enlarge_platform.toml`, `mumbo_pad_life_force.toml`, `mumbo_pad_oxygenate.toml`; the three spell specs are the adapter module `..._spells`' `SPEC`, `SPEC_LIFE_FORCE`, `SPEC_OXYGENATE`.

### The services methods (one line each: port item, its bound, why it is a service)

`MumboPadServices` (19, adapter `PadCase`):
1. `current_map() -> MapId`: `WorldManager::current_map` (`func_800EA05C`), no actor bound: a service.
2. `progress_flag(GameFlag)`: `ProgressWorld::progress_flag` (`func_800DA298`), wide bound.
3. `set_progress_flag(GameFlag)`: `ProgressWorld::set_progress_flag` (`func_800DA544`), wide bound.
4. `progress_counter(GameFlag, i32)`: `ProgressWorld::progress_counter` (`func_800DA564`), wide bound.
5. `set_model(ActorIndex, u16, u16)`: `model::set_model` (`func_80103140`), `ResourceWorld`.
6. `scaled_model_radius(ActorIndex)`: `metrics::scaled_model_radius` (`func_80103EAC`), `ModelWorld`.
7. `start_animation(ActorIndex, AnimationIndex)`: `playback::start_animation` (`func_80101FDC`), `AnimationWorld + EngineWorld`.
8. `main_player()`: `PartyWorld::main_player` (`func_800F54E4`), wide bound.
9. `transformation_of(PlayerSlot)`: `PlayerWorld::transformation_of` (`func_800F5410`), wide bound.
10. `face_and_c_hold_frames(usize)`: `InputState::face_and_c_hold_frames` through `ViewWorld` (`func_80015E80`).
11. `first_prop_with_id_near(i32, &Vec3)`: `prop_search::first_prop_with_id_near` (`_gccubesearch_entrypoint_1`), `SpatialState + ActorWorld`.
12. `prop_position(NodePropRef)`: `PropsWorld::prop_position` (`_gspropctrl_entrypoint_11`), not an `ActorWorld` item.
13. `send_interrupt_at(..)`: `requests::send_interrupt_at` (`func_800F7CF4`), `SendBounds`.
14. `call_to_actor(..)`: `requests::call_to_actor` (`func_800F7874`), `SendBounds`.
15. `take_talk_button(PlayerSlot)`: `actions::take_talk_button` (`func_800F5FA8`), `PlayersState`.
16. `end_dialog_if(i32)`: `dialog::end_dialog_if` (`func_800C067C`), `DialogState + DialogWorld`.
17. `dialog_active()`: `DialogWorld::dialog_active` (`func_800C0638`).
18. `say(..)`: dialog start spoken by a marker (`_subaddiedialog_entrypoint_11`), `DialogWorld`.
19. `show_intro_text(..)`: `UiWorld::show_intro_text` (`_chintrotext_entrypoint_1`).

`SpellServices` (27, adapter `SpellCase`; bound of each in the trait's doc comment): `set_magic_duration`, `magic_intensity`, `magic_progress`, `magic_is_finished` (the `MagicEffect` methods behind `_sumumbofx_entrypoint_20/22/26/27`: the effect lives in the world's block, the service takes `&mut MagicEffect`); `queue_glowbo_reward` (`_chglowbo_entrypoint_6`, another unit's kind); `progress_flag`, `set_progress_flag`, `clear_progress_flag` (`func_800DA298`, `_544`, `_524`: `ProgressWorld`); `step_timer` (`func_800D9078`, `FrameTime`); `play_animation` (`func_80102424`) and `start_animation` (`func_80101FDC`): `AnimationWorld + EngineWorld`; `standard_draw` (`func_80101870`: `DrawWorld + ManagerWorld`); `scaled_model_radius`, `scaled_model_height`, `model_centre` (`func_80103EAC`, `_EF4`, `_DFC`: `ModelWorld`); `set_extra_scale` (`func_800DF500`: `ModelRenderWorld`); `main_enter_pod_with_node_camera` (`_capod_entrypoint_13`: `PodWorld`); `play_one_shot`, `set_loop_volume`, `stop_loop_sound`, `update_loop_sound` (`_subaddieaudioquick_entrypoint_2`, `_subaddieaudioloop_entrypoint_1/2/4`: `ActorWorld + SoundWorld`); `bone_position` (`_subaddieskeleton_entrypoint_0`: `ResourceWorld`); `sky_point` (`func_800BFFB4`: `SceneState + EngineWorld`); `camera_position` (`func_800E3980`: `CameraWorld`); `leave_cube_grid` (`subaddieDll_entrypoint_0`: wide physics bound); `say` (`_subaddiedialog_entrypoint_11`); `count_props_with_id_below` (`_gccubesearch_entrypoint_10`: `SpatialState + ActorWorld`). All are services because the port item's bound is wider than `ActorWorld` (or it has none).

`StatueServices` (3): `explode` (`_chexploder_entrypoint_3`, `ExploderBounds`), `run_emitter_script` (`func_800BABB8`, `ExplosionWorld`), `play_sound_script` (`func_800C4AF0`, `SoundWorld`).

Called directly (bound `ActorWorld`; the specs allow their originals): `send_to_actor_id`, `replace_prop_flag` (`func_8010A654`), `spawn_at_point`, `set_draw_layer`, `Framework::mark_for_deletion`, `mark_marker_for_deletion`, `Actor::set_active`, `start_fade_out_and_delete`, `player_sense.player_within_circle` (`func_8010CB84`), `send_to_marker`, `MessageReplies`.

Two traits (`MumboPadServices` and `SpellServices`) share five method names (`progress_flag`, `set_progress_flag`, `start_animation`, `scaled_model_radius`, `say`); they are never bounds of the same item, so the names do not collide.

### `<Module>Data` types with decomp symbols (for W2b)

`MumboPadData` (`D_80801060`, `D_80801084`, `D_808010C8`, `D_808010EC`: the pad rows, the flag tables), `PadStatueData` (`D_808000A0`, `D_8080010C`), `SwampPlatformData` (`D_808009D0`, `D_808009E4`), `LifeForceData` (`D_808004A8`, `D_808004B4`, `D_808004C0`), `SunlightData` (`D_80800890`, `D_808008A4`, `D_808008B0`). No `types.toml` entry (no C struct for them).

### Foreign files touched (local hunks, approved by the coordinator)

- `bt-game-core/src/actors/framework/messages.rs`: `Message::MUMBO_SPELL` (0x4B), `Message::SPELL_DONE` (0x4C) and their test-table entries.
- `bt-game-core/src/actors/transformations/mumbo/states/cast_spell.rs`: defines `GameFlag::MUMBO_SPELL_ASKED` (0x9DE) / `MUMBO_SPELL_DONE` (0x9DF) (renamed from the local numbers).
- `bt-game-core/src/actors/transformations/mumbo/spells/heal.rs` and `.../golden_goliath/statue.rs`: use the shared flags and `Message::MUMBO_SPELL`.
- `bt-game-content/src/interactables.rs`, `state.rs` (own crate: module, bound, kinds, five `Interactables` fields) and `port_tests/src/lib.rs` (three `pub mod` lines, local).
- Pure helpers (`pitch_and_yaw_between_points`, `set_direction_from_angles`, `lerp_int_rgb`, `remap_cosine_eased`) and the `ActorWorld` items (`spawn_at_point`, `mark_marker_for_deletion`, `send_to_marker`) are called directly, not services.

### Differences to the plan

- Two narrow traits, `MumboPadServices` and `SpellServices` (bundles `MumboPadKindWorld`, `SpellWorld`, blanket impls), instead of one wide trait (announced to the coordinator at the first step).
- `Message::MUMBO_SPELL`/`SPELL_DONE` and `GameFlag::MUMBO_SPELL_ASKED`/`DONE` live in core now (the three wave 4 users were switched to them).

### Findings and coverage gaps (pinned, not hidden)

- **[Q] `chlifeforcespell_entrypoint_1` (`life_force::spawn`)** is not compared by the oracle: it calls `spawn_at_point` (`func_80108528`) whose original runs the kind's spawn hook, which the harness cannot run for a registered kind. The port body is five lines; the first update that the spell runs after the spawn is compared (the state words it sets are the inputs of `first_update`/`update`).
- **[Q] The message delivery of the cast** (`send_to_actor_id`, `func_80101180`): the specification steers the vector so that no actor has the target id; the target table (id, message, argument per pad) is pinned by the unit test `the_cast_targets_are_the_originals`, the message numbers by `the_pad_messages_have_the_originals_numbers`.
- **[Q] `bone_position` answering `None`** is tolerated by the port (the spell keeps its previous position); the adapter's stub answers 1.
- **[E] Swamp `feed_effect` divide by zero** (no spawned platform in the world): the case clears the own actor's deletion bit; the original would trap on a divide by zero without it.
- **World forwarding**: `gen_world_forwarding.py` was run after the last trait change; `--check` is clean (46 files). `content_interactables.rs` got three new impls (`MumboPadServices` 19, `SpellServices` 27, `StatueServices` 3 `not_ported!` stand-ins); `actors_transformations.rs` also changed (the golden goliath's `StatueServices`, after the hunk using the shared flag constants).
- **Integration fragments** (`integration/`): `lib_rs.txt` (the three adapter `pub mod` lines, for `port_tests/src/lib.rs`), `mapping.toml` (five `[[tu]]`, all `ported`). `pub mod mumbo_pad;` is in the port's own `interactables.rs` (in my diff).

### Verification

- `rest_fns.py` on `docs/plans/5a/g2/mumbo_pad.md`: 0 open.
- Oracle: `content_interactables_mumbo_pad_statue`, `..._spells` (4 tests, 16 entries) and `..._mumbo_pad` (2 tests, 10 entries, 6000 cases each): 0 mismatches.
- Oracle runs of this unit: 23 in all (`w2-o0001` to `w2-o0023`); the last runs of all three adapters (`content_interactables_mumbo_pad`, `..._pad_spells`, `..._pad_statue`) are green: 0 mismatches.
- Mutation (`scripts/gen_mutants.py` → `scripts/mutants.toml`, 548 mutants: pad 241, statue 9, swamp platform 143, life force 60, sunlight 95; generated by script, operators, literals, negations, flipped booleans, removed calls). Round 1 `w2-0001` (100 of them) and the full rounds `w2-0002`/`w2-0003`/`w2-0004` found survivors that led to the following changes: unit tests for the cast table and the message numbers (`interactables::mumbo_pad::tests`, unit target `pad-unit`), the pad test's steering (pad choice, flag odds of `on_player`, activity word, the pad's B-button frames), and adapter checks (the spells' effect block is 1, and an effect is handed back unless freed). Small checks `w2-0005` to `w2-0007` re-ran the survivors that were steered.
  Final round `w2-0008` (the source hash of the result = the source hash of the final tree: yes): **483 caught (43 of them by unit tests, 9 by assertions), 8 build errors, 5 survived**.
  - Build errors, none a behaviour mutant (no appended copy: the mutation is not valid Rust): `pad-024`, `pad-025` (a `+` in a trait bound), `pad-154`, `pad-186`, `swamp-046` (`|` in a pattern), `pad-232` (a removed multi-line call), `swamp-031` (a typed literal), `swamp-112` (a constant that overflows).
  - Survivors: `swamp-141` (`<` to `<=` in `largest_so_far < size`: for equal sizes both branches store the same value: equivalent); `life-003` (pad 0xD to 0xE: the pads 13 and 14 have the same sprite 0x9E9 in the ROM table: equivalent); `life-015` (the spell's yaw 0 to 1 in `spawn`, and `life-043` (the argument of the done message sent to the partner): both are the documented coverage gaps, `spawn`'s original is not run and the target has no hook that could show the argument); `pad-238` (the second text 0x150D of the last pad's no-child-sick branch, said only when its flag is set already and the pad's other conditions hold: reached rarely by the drawn cases, no equivalent mutant; the first text of the same branch and the same branch for the sick child are caught).
- `cargo fmt --check` (both repos), `clippy -D warnings`, `RUSTDOCFLAGS="-D warnings" cargo doc` (both), `lint_port.py`, `check_mapping.py tree`, `gen_world_forwarding.py --check`: see the final gate below.
