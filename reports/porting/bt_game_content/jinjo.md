# Findings report: `bt_game_content::collectibles::jinjo` (wave 5, unit `5a-5/jinjo`)

Port of the Jinjo kind and the Jinjo Village camera controller: `overlays/ch/jinjo.c` (overlay `chjinjo`, 425, 18 functions) and
`overlays/ch/jinjovillagecamera1.c` (overlay `chjinjovillagecamera1`, 515, 6 functions). 24 of 24 functions ported, none deferred. Plan:
`plans/5a/g5/jinjo.md`. `rest_fns.py` on the plan: **0 open** (24 open before the port).

Files (content crate, `crates/bt-game-content/src/collectibles/`): `jinjo.rs`, `jinjo/{shared,family_cutscene,tests}.rs`; `collectibles.rs`
(module, bound, three `kinds.push`), `state.rs` (`Collectibles.jinjo`, `.family_cutscene`). Specifications
(`verification/specs/bt_game_content/collectibles/`): `jinjo.toml` (29 entries for the 18 functions), `jinjo/family_cutscene.toml` (14 entries for the 6).
Adapters and tests (`mips-runner/port_tests`): `content_collectibles_jinjo.rs`, `content_collectibles_jinjo_family_cutscene.rs`,
`content_collectibles_jinjo_world.rs` (`impl JinjoServices for KindsWorld`) and the two tests; `content_collectibles_kinds_world.rs` extended
(`JinjoAdapter`, `KindsWorld::bare`, `position_ref`/`script_address` public); `content_collectibles_jiggy_world.rs` (`vec_arg`/`vec_arg0` public).

## Functions

| Original | Rust item |
|---|---|
| `func_80800000_chjinjo` first update, `func_80800120_chjinjo` remove, `func_808002E0_chjinjo` update, `func_80800C10_chjinjo` message | `jinjo::{first_update, on_remove, update, on_message}` |
| `func_808000DC_chjinjo`, `chjinjo_entrypoint_0` | `jinjo::{character, family_character}` |
| `chjinjo_entrypoint_1`, `_2`, `_3`, `_4` | `jinjo::{award_family_jiggy, family_of_map, map_of_family, start_family_cutscene}` |
| `func_80800EE4/F14/F80/FC4_chjinjo`, `func_8080102C`, `func_80801098` | `jinjo::{turn_sound, idle_sound, wave_sound, family_dialog, award_if_pending, after_collect}` |
| `chjinjo_entrypoint_5`, `_6` | `jinjo::{jinjo_entry, village_jinjo_entry}` |
| `func_80800000/78/2BC/310/3C0_chjinjovillagecamera1`, `chjinjovillagecamera1_entrypoint_0` | `family_cutscene::{on_dialog_reply, on_message, show_family_house, first_update, update, family_cutscene_entry}` |

## Shape

Three kinds (`JINJO`, `VILLAGE_JINJO`, `FAMILY_CUTSCENE`), registered in `collectible_kinds` (27 kinds now; `content_kind_registration` green). They are
`KindEntry`s over one narrow `JinjoServices: JiggyServices` (rule 19). The Jinjo's state: `JinjoLocal` (the toucher, the loop flag; local words 4/5), the animation
index is the territory's `kind_state`. ROM content (`<Module>Data` for W2b, symbols of the decomp, no load rows written): `JinjoData`
(`collectibles.jinjo`): `maps` (`D_80801300_chjinjo`, `D_80801304_chjinjo`), `characters` (`D_80801368_chjinjo`), `lines` (`D_80801390_chjinjo`),
`collect_sound` (`D_80801324_chjinjo`), `wave_sound` (`D_80801330_chjinjo`), `idle_sounds` (`D_8080133C_chjinjo`, `D_80801348_chjinjo`), `turn_sound`
(`D_80801358_chjinjo`), `dance_loop` (`D_8080137C_chjinjo`); `FamilyCutsceneData` (`collectibles.family_cutscene`): `village_shots`
(`D_80800470_chjinjovillagecamera1`), `house_shots` (`D_8080047C_chjinjovillagecamera1`, all 0), `map_parts` (`D_80800488_chjinjovillagecamera1`).

## Services methods (rule 19a): one line each

All are new methods of `JinjoServices` (`jinjo/shared.rs`, port item and bound in each doc comment); "service" because the item's bound lies outside
`ActorWorld` (or, where marked D-W5-52, because the state the original needs is not in the narrow case).

| Method (original) | Port item | Bound | Why a service |
|---|---|---|---|
| `jinjo_family` (`func_800D0CC8`) | `Collectibles::jinjo_family` | `CollectiblesState` | not on `ActorWorld`; the oracle runs the original over the family table `D_8011AB3E` |
| `jinjos_total` (`func_800D129C`) | `Collectibles::jinjos_total` | `CollectiblesState` | same |
| `jinjos_found` (`func_800D1338`) | `registry::jinjos_found` | `CollectibleServices` | registry state |
| `collect_jiggy` (`func_800D0C78`) | `registry::collect_jiggy` | `CollectibleServices` | registry state |
| `current_map` (`func_800EA05C`) | `ManagerWorld::current_map` | manager state | map manager |
| `progress_counter` (`func_800DA564`), `set_progress_counter` (`func_800DA7A8`) | `Progress::{counter, set_counter}` | `ProgressWorld` | progress flags |
| `start_dialog_without_choice` (`func_800C05B8`) | `dialog::start_dialog_without_choice` | `DialogState + DialogWorld` | dialog |
| `set_hud_counter` (`func_800D24E8`) | `ui::set_counter` | `UiState + UiWorld` | HUD |
| `defer_spawn` (`func_80108A30`) | `spawn::defer_spawn` | `DeferredWorld` | deferred queue |
| `set_model` (`func_80103140`) | `model::set_model` | `ResourceWorld` | resource world |
| `acquire_expression` (`_suexpression_entrypoint_7/_20/_12`), `set_expression_limits` (`func_80100094` + `_12`), `release_expression` (`_8`) | `Actor::acquire_expression`, `ExpressionBlock::set_look_limits`, `Actor::release_expression` | `ExpressionWorld` + handle table | D-W5-52 below |
| `update_expression` (`_suexpression_entrypoint_10`) | `expression::update_expression` | `ActorWorld + ExpressionWorld + ModelWorld + EngineWorld + DialogWorld + PlayerWorld` | six worlds |
| `reset_activity_radius` (`_subaddieDll_entrypoint_4`) | `kit::util::reset_activity_radius` | `ActorWorld` | D-W5-52 below |
| `push_players_out_of_actor_scaled` (`func_8010C908`) | `physics::push_out::push_players_out_of_actor_scaled` | `PhysicsEnv` | physics |
| `main_player_faces_away_from` (`func_800901CC`), `main_player_velocity` (`func_8008FFBC`) | `main_player_*` | `PartyWorld + PlayerInputWorld`, `PlayersState` | party/player |
| `play_animation` (`func_80102424`), `animation_passed` (`func_80101E14`), `play_one_shot_at` (`_subaddieaudioquick_entrypoint_3`) | `animation::playback::*`, `kit::audio::play_one_shot_at` | `AnimationWorld (+ EngineWorld, SoundWorld)` | animation |
| `bone_position` (`_subaddieskeleton_entrypoint_0`) | `kit::skeleton::bone_position` | `ResourceWorld` | the skeleton |
| `update_loop_sound`, `stop_loop_sound` (`_subaddieaudioloop_entrypoint_4/_2`) | `kit::audio::*` | `ActorWorld + SoundWorld` | sound |
| `play_positional_sound` (`func_800C4244`), `play_default_unaffected` (`func_800C3EB8`) | `Sfx::*` | `SoundWorld` | sound |
| `stop_track` (`func_800FC74C`), `set_theme_phase` (`func_800FDC28`) | `Music::stop_track`, `Theme::set_theme_phase` | `MusicWorld` | music |
| `end_cutscene` (`_glcutDll_entrypoint_17`), `cutscene_runs` (`_19`), `start_cutscene_keeping_music` (`_24`), `cutscene_return_map` (`_9`) | `cutscene::director::*`, `Director::return_map` | `DirectorBounds` | director |
| `main_enter_pod_with_node_camera` (`_capod_entrypoint_13`) | `camera::pod::main_enter_pod_with_node_camera` | `PodWorld` | camera pod |
| `set_map_part` (`func_800BF744`) | `MapLayers::set` | scene state | map layers |

Methods the Jiggy services already give (`JiggyServices` supertrait: pickup kinds, collect, light, content, actor worlds) are reused, not repeated.

## Direct calls whose originals are stubbed or need state the case lacks (D-W5-52)

| Port item | Bound | State the original needs | Coverage gap |
|---|---|---|---|
| `acquire_expression`, `set_expression_limits`, `release_expression` (`_suexpression_entrypoint_7/_20/_12/_8`, `func_80100094`) | service (`ExpressionWorld` + handle table) | the expression block made by `_7` and read by `_20`/`_12` through the handle table | the limits of states 7/8 (look limits 0, 0) and of the acquire (65, 30) are covered only by the stubs' logged arguments; unit tests pin the calls |
| `reset_activity_radius` (`_subaddieDll_entrypoint_4`) | service | the kind descriptor through the actor's kind pointer | stub log in the oracle; unit tests pin the argument |
| `Actor::send_to_actor_id` (`func_80101180`) in `show_family_house` (village Jinjo's appearance send) | `ActorWorld` | the registry of actors | runs for real in the oracle over the port's framework; the delivery to the Jinjos is unit-tested with a recording hook |
| `actor_of_marker` / `of_marker` (`func_80106790`) | `ActorWorld` (vector of the actor array) | the registry vector | not needed by the Jinjo (none used) |
| `local`/`block` access (`func_80100094` as the data block of an actor) | `ActorWorld` | the block's object | oracle writes the two local words (toucher at 0x28, loop flag at 0x2C) and reads them back; unit tests pin the typed block |
| `bone_position` result | service | the model's skeleton | always `Some` in the oracle; the `None` branch is unit-tested |

## Deviations from the plan and decisions

- **`JinjoServices` replaces the plan's `JinjoWorld`** (narrow trait, erratum 2026-12-20).
- **`JINJO_APPEAR`** (0x7E) is a local const of `jinjo.rs` (offered to be moved to `messages.rs` by whoever owns it).
- **"`set_draw_layer(0)`"** of the plan is `func_80102FE8` = `Actor::set_marker_fixed(false)`.
- **`JinjoData`/`FamilyCutsceneData`** are added to `Content::collectibles`; the kind state of the Jinjo is the animation index (`kind_state`).
- **The dance (states 7 and 8)**: the end-of-animation hide and the send to state 9 belong to state 8 only; state 7 goes on to state 8 at 0.96 or at the
  end (a find of the oracle in this unit: the first version hid the Jinjo in state 7 as well).
- **The close hook of the dialog** is the game's trampoline address of `_chjinjo_entrypoint_4`, not the overlay function (the adapter passes the symbol).
- **`D_8011AB3E`** is a u8 table (family at `number * 3`), not s16.
- **Regeneration (`gen_world_forwarding.py`)**: one file changed, `crates/bt-game/src/world/forward/content_collectibles.rs`: the new `mod jinjo_services`
  with `not_ported!` stand-ins for the `JinjoServices` methods (the only stand-ins changed); `--check`: 46 files, 0 changed.
- **`pickups/tests.rs`**: the registry test expects 27 kinds and uses `unreachable_jinjo_services!`.
- **Integration fragments** (`workers/w5/integration/`): `lib_rs.txt` (the three `pub mod` lines of the jinjo adapters and the world), `mapping.toml` (the two TUs,
  `status = "ported"`, `rust_notes`). No `types.toml`, no `deferred.toml`, no override rows, no config edits.

## Glitch candidates and narrowed domains (coverage gaps)

- **Look limits and acquire limits** (above): stub logging only.
- **The family table** is driven by `D_8011AB3E` for families 0..8; the loop flag word is 0 or 1; the toucher is a slot 0..3.
- **The update's B-10** is declared in the spec: the dance drifts the Jinjo by products of the time step; a subnormal product differs in a bit (console flush).
- **Float equality boundaries** of the update (the animation marks) are hit by random floats with probability 0: pinned by unit tests with exact values.
- **`func_800F1E6C` and the angle helpers** run for real (spec `allow`, `bt_core::math::angle`).

## rest_fns

`python3 workers/rest_fns.py --repo .../w5/banjo-refactoring plans/5a/g5/jinjo.md`: **0 open** (jinjo.c 18, jinjovillagecamera1.c 6 ported, 0 deferred).

## Tests and checks

- MODULES entries to add (`port_tests/src/lib.rs`, already in my tree): `content_collectibles_jinjo::SPEC` and `content_collectibles_jinjo_family_cutscene::SPEC`.
- Unit tests: 58 in `jinjo/tests.rs` (a recording world over the full service stack) plus the registry test of `pickups/tests.rs`.
- Oracle: 13 runs (w5-o0001 to w5-o0013). On the final tree both passed: jinjo w5-o0012 (29 entries, 0 mismatches), family_cutscene w5-o0013 (14, 0).
  Earlier failures: the family cutscene's map return (`_glcutDll_entrypoint_9` stub 0x150, a u16), `func_80101180` run for real, the camera's `func_800D9078`/`func_800F1574`
  and `func_801067C4` helpers allowed; the jinjo's family table (u8 at number * 3), the close-hook trampoline symbol, the update's allowed helpers
  (angle, trig, vector library), the message range of the generic entries (0..60), the loop word's range (0, 1), the B-10 switch on the update, and
  a real find: state 7 hid the Jinjo at the end of the animation too (the original does it in state 8 only).
- Mutants: 273 ids (`scratch/gen_mutants.py`: operators, booleans, constants, table lengths and indexes on every ported body of `jinjo.rs` and
  `family_cutscene.rs`; 8 build-errors got appended compiling copies, jin-215..219 and cut-50..52; jin-219 duplicates jin-89). First rounds: w5-0001
  (100: 78 caught, 13 caught-unit, 4 survived, 5 build-error), w5-0002 (100: 87, 8, 5 survived), w5-0003 (69: 58, 8, 3 build-error). The survivors
  were thresholds and exact boundaries of the dance (`0.1`, `0.2`, `0.75` of the animation, the target on the Jinjo) and were closed by two unit tests
  and three added table cases. **Final round on the final tree** (hash `c3b4be106d42`): w5-0004 (jin-0..99): 78 caught, 17 caught-unit, 5 build-error
  (the copies run in w5-0006); w5-0005 (jin-100..199): 87 caught, 12 caught-unit, 1 survived; w5-0006 (jin-200..218, cut-0..52): 60 caught, 8
  caught-unit, 3 build-error (`cut-23..25`, copied by cut-50..52), 1 survived. Each result: "source hash of the result = source hash of the final tree: yes".
  The two survivors are equivalent: **`jin-168`** (`fade >= FAST_FADE_STEP` to `>`: at exactly 21 the first branch gives 21 - 21 = 0, as the second does)
  and **`cut-51`** (the house shot of the next family: every row of `house_shots` is 0 in the ROM, so the mutated index reads the same 0).
- `cargo fmt --check` (both repos), clippy `-D warnings` (`bt_game_content --lib --tests`, `bt_game --lib`, `port_tests --lib`), `cargo doc` with `-D warnings`
  (both repos), `check_mapping.py tree` (84 modules, 0 problems), `types_classify --check`, `lint_port.py` (0 findings), `gen_world_forwarding.py` and
  `--check`: clean on the final tree. Gate: `gate_full.sh 5 --no-stamp` (see the final message).
