# Findings report: `bt_game_content::collectibles::jiggy` (wave 5, unit `5a-5/jiggy`)

Port of the jiggy and its four companions: the jiggy kind and its unlock notice (`overlays/ch/jigsaw.c`, overlay `chjigsaw`, 11 functions), the collect
sequence (`jigsaw/collect.c`, 7), the dance double (`jigsaw/dance.c`, 6), the container and pieces of a jiggy in parts (`jigsaw/bitcont.c`, 12) and the dummy
jiggy (`dummyjigsaw.c`, 3). 39 of 39 functions ported, none deferred. Plan: `plans/5a/g5/jiggy.md`. `rest_fns.py` on `5a-5/jiggy`, `5a-5/pickups` and
`5a-5/map_setup`: **0 open** each (see "rest_fns" below).

Files (content crate, `crates/bt-game-content/src/collectibles/`): `jiggy.rs`, `jiggy/{shared,unlock_notice,collect,dance,bits,tests}.rs`,
`dummy_jiggy.rs`; `collectibles.rs` (registration), `state.rs` (`JiggyData`). Specifications (`verification/specs/bt_game_content/collectibles/`):
`jiggy.toml` (12 entries), `jiggy/collect.toml` (7), `jiggy/dance.toml` (7), `jiggy/bits.toml` (12), `dummy_jiggy.toml` (3). Adapters and tests
(`mips-runner/port_tests`): `content_collectibles_{jiggy,jiggy_collect,jiggy_dance,jiggy_bits,dummy_jiggy}.rs` with their tests, and the shared world
`content_collectibles_jiggy_world.rs` (with `content_collectibles_kinds_world.rs` extended: spawn rebinding, spawner block load).

## Functions

| Original | Rust item |
|---|---|
| `chjigsaw_entrypoint_0`, `func_80800000..._chjigsaw` (touch, first update, spin, remove, second update, update, draw, message) | `jiggy::{jiggy_entry, on_touch, first_update, spin, on_remove, second_update, update, draw, on_message}` |
| `chjigsaw_entrypoint_1`, `func_808006CC_chjigsaw` | `unlock_notice::{notice_entry, update}` |
| `chjigsawcollect_entrypoint_0/1`, `func_8080000C..func_808005B8` | `collect::{collect_entry, start, first_update, update, on_remove, on_message, sparkle_at}` |
| `chjigsawdance_entrypoint_0/1`, `func_80800000..func_808000F0` | `dance::{set_jiggy, signal (DanceSignal), first_update, on_remove, update}` |
| `chjigsawbitcont_entrypoint_0/1`, `func_80800000..func_80800890` | `bits::{container_entry, piece_entry, set_container_state, container_on_message, container_update, container_first_update, piece_collected, set_piece_state, try_pick_up, piece_update, piece_first_update, spawn_piece}` |
| `chdummyjigsaw_entrypoint_0`, `func_80800000`, `func_80800128` | `dummy_jiggy::{dummy_entry, update, on_message}` |

## Shape

Kinds are `KindEntry`s over one narrow `JiggyServices: PickupKindsServices + LightServices` (rule 19). The kinds' state: `JiggyLocal`, `JiggyCollect`
(arc, orbit, spin, jiggy number, light), `JiggyBits` / `JiggyBitsCue` / `JiggyPiece` (the kit's `Hop`). ROM content is `JiggyData` (field `jiggy` of
`Collectibles`, state.rs): `collect_sounds` (`D_808006B8_chjigsawcollect`, `D_808006C4_chjigsawcollect`), `collect_sparkle`
(`D_808006D0_chjigsawcollect`), `bits_rows` (`D_808009A8_chjigsawbitcont`), `piece_sound` (`D_808009A0_chjigsawbitcont`), `piece_sparkle`
(`D_80800A00_chjigsawbitcont`): the `<Module>Data` type with its decomp symbols for W2b.

## Services methods (rule 19a): one line each

Port item and bound as named in each method's doc comment in `jiggy/shared.rs`; "service" because the item's bound lies outside `ActorWorld`
(or, for the first two lines, because the oracle stubs what the item reads).

| Method (original) | Port item | Bound | Why a service |
|---|---|---|---|
| `collected_state` (`func_800D0B68`) | `collectibles::registry::collected_state` | `CollectibleServices` | registry state |
| `set_jiggy_marker` (`func_800D05E4`), `set_jiggy_position` (`func_800D0778`), `light_row` (`func_800CFA70`) | `Collectibles::set_marker`, `set_position`, `CollectiblesData::light_row` | `CollectiblesState` | not on `ActorWorld` |
| `set_up_light` (`func_800CF9E4`) | `registry::set_up_light` | `CollectibleServices` | registry + light list |
| `actor_of_marker` (`func_80106790`) | `Actors::of_marker` | `ActorWorld` data (vector of the actor array) | a service because the oracle stubs the registry vector, as `PickupsServices::actor_of_marker` (D-W5-52, below) |
| `run_first_update` (`func_80100120`) | `manager::run_first_update` | `ResourceWorld` | resource world |
| `defer_message` (`func_80108B04`) | `spawn::defer_message` | `DeferredWorld` | deferred queue |
| `announce_jiggies` (`_suautobaddies_entrypoint_3`) | `auto_spawn::spawn_all_jiggies_actor` | `SessionWorld + CutsceneWorld + CollectiblesWorld + DeferredWorld` | four worlds |
| `follow_path` (`func_80105834`) | `paths::follower::follow_path` | `PathsEnv` | paths |
| `map_segment_hit` (`func_800BEF00`) | `map_query::map_segment_hit` | `MapQueryWorld` | map |
| `slot_emitter` (`func_800B5BE4`), `run_particle_script` (`func_800BABB8`), `spawn_particles` (`func_800BA22C`), `create_from_script` (`func_800BBCB8`) | `ParticleWorld::*` | `ParticleWorld` | particles |
| `jiggy_script` (`_fxgenlist_entrypoint_1`) | `generic_presets::jiggy_script` | `GenericPresets` | presets |
| `fade_track` (`func_800FCAE0`), `stop_track_when_silent` (`func_800FCA90`), `track_playing` (`func_800FCCD4`) | `MusicWorld::*`, `Music::is_track_playing` | `MusicWorld` | music |
| `set_default_pitch` (`func_800C4B64`) | `SoundWorld::set_default_pitch` | `SoundWorld` | sound |
| `fade_out_light` (`_chlightfader_entrypoint_1`) | `EffectsWorld::fade_out_light` | `EffectsWorld` | effects |
| `player_position` (`func_800F5A00`) | `PlayerWorld::player_position` | `PlayerWorld` | player |
| `frame_time` | `EngineWorld::frame_time` | `EngineWorld` | the kit's bounce functions read it |
| `frame_masked` (`func_8001210C`), `frame_count` (`func_8001211C`) | `FrameCounter::masked`, `frames` | `EngineWorld` | engine |
| `set_draw_distance_of` (`func_80101970`) | `model_draw::set_draw_distance_of` | `DrawWorld + ManagerWorld` | draw |
| `draw_actor_model` (`func_800DF47C` + 3) | `ModelSettings`, `ModelDraw::draw` | `ModelRenderWorld + DrawWorld` | model render |
| `animation_timer` (`func_80101F24`) | `animation::playback::timer` | `AnimationWorld` | animation |
| `main_player_anchor` (`func_8008FE94`), `main_player_yaw` (`func_80090010`) | `main_player_anchor`, `main_player_yaw` | `PartyWorld + PlayerWorld`, `PlayersState` | party/player |
| `follow_player_animation` (`func_8008FD20`, `func_80104248`, `anctrl_*`), `play_animation_once` | `AnimationController` methods | `AnimationWorld` + `PartyWorld + PlayerWorld` | controllers (`FollowAnimation` names the three orders of calls) |
| `dialog_may_start` (`_subaddiedialog_entrypoint_16`), `start_dialog` (`_11`) | `kit::talk::{dialog_may_start, start_dialog}` | `PlayerWorld + PartyWorld + CutsceneWorld + DialogWorld`, `DialogWorld` | dialog |
| `unlock_frontend_entry` (`_gcfrontend_entrypoint_9`), `in_replay_mode` (`func_800D395C`) | `SessionWorld::*` | `SessionWorld` | session |
| `sphere_is_visible` (`func_800E3E8C`) | `camera::current::sphere_is_visible` | view + mirror state | camera |
| `spawn_slow_twinkle` (`_fxtwinkle_entrypoint_2`) | `sparkle::spawn_slow_twinkle` | `SparkleBounds` | effects |
| `props_with_id` (`_gccubesearch_entrypoint_9`) | `SpatialState::props_with_id` | `SpatialState` | cube search |

`mark_for_deletion` and `mark_marker_for_deletion` are `CollectServices` methods (existing); the kinds call them through the service, not `framework_mut()`,
because the oracle stubs `func_800FFAB0`/`func_800FFA88` and logs them.

## Direct calls whose originals are stubbed (D-W5-52)

The port calls these items directly (bound `ActorWorld`); the specifications stub the originals and the adapters log them at the matching point.

| Port item | Bound | State the original needs | Coverage gap |
|---|---|---|---|
| `local`/`block` access (`func_80100094`, the data block of an actor) | `ActorWorld` | the block's object, which the original reads through the actor | the block holds only what the layout gives (container: places, `collected`; collect: arc, orbit, spin, light); unit tests pin the typed blocks |
| `Actors::of_marker` (`func_80106790`) in `piece_collected` | `ActorWorld` | the actor array's vector | via the service `actor_of_marker` (above); the adapter logs it and builds the container's object |
| `spawn_at_point` / `spawn_at_actor` (`func_801084B0`, collect `start`, `spawn_piece`) | `ActorWorld` | the real kind table and constructor | oracle: the spawn runs for real (D-W5-39); the spawned piece's block is initialised from the constructor-stub bytes; the collect-sequence spawn loop and its territory bit are pinned by unit tests |
| `reset_activity_radius` (`func_80108C90`) | `ActorWorld` | the kind of the actor | rule 20: unit tests (`a_piece_without_a_count…`, `the_last_hop…`) pin the call; the oracle runs the original |

## Deviations from the plan and decisions

- **Overlay numbers** of the plan were wrong for the jiggy (178 is `chjigsaw`; `chjigsawdance` 179, `chjigsawcollect` 376, `chjigsawbitcont` 418,
  `chdummyjigsaw` 567); the specifications use these.
- **Narrow `JiggyServices`** instead of the plan's world bundles (erratum 2026-12-20).
- **Message 0x12** (`kind_latch_2`) stores the **low bit** of the word (the original's one-bit field), not "non-zero".
- **The bits message 0xA** (`SHOW_PIECES`) is a local const; `Message::ACTIVATED` (0x95) is not it. The container's first update of a seen puzzle
  calls `defer_message(actor, 1)` (pieces placed at rest); `-1` is the jiggy after the last piece, `0` the hops.
- **`piece_collected`** returns early after the last piece (without setting the cue latch); the counter wraps (`wrapping_add`) as the 16-bit original.
- **The bits table has one row** (puzzle 0): the placement value (`unk74_7-50`) must be 0 for the functions that read the row.
- **`chjigsawdance_entrypoint_0`** takes `i32` and stores `jiggy as f32` (signed).
- **`chpickups_entrypoint_0..5,7..10`** (rest_fns of `5a-5/pickups` showed them open): the `kinds!` macro in `pickups.rs` now takes each entry with
  `#[doc(alias = "chpickups_entrypoint_N")]`; no behaviour changed.
- **`gccollectDll_entrypoint_3`** (rest_fns of `5a-5/map_setup`): `bt_game_core::collectibles::map_setup::collect_nothing()`, an empty function with the
  aliases `gccollectDll_entrypoint_3` / `_gccollectDll_entrypoint_3` (no deferred entry); it is in this diff.
- **`pickups/tests.rs`**: the registry test now expects 24 kinds (the 17 and the jiggy family's 7) and uses the new test macro
  `jiggy::shared::unreachable_jiggy_services!` for its recording world.
- **Regeneration (`gen_world_forwarding.py`)**: one file changed, `crates/bt-game/src/world/forward/content_collectibles.rs` (the forwarding of the new `JiggyServices`
  methods; this is the only stand-in the regeneration changed); `--check`: 46 files, 0 changed.
- **Integration fragments** (`workers/w5/integration/`): `lib_rs.txt` (six `pub mod content_collectibles_*` lines of the jiggy adapters and the
  shared world), `mapping.toml` (the five TUs of `ch/jigsaw*.c` and `dummyjigsaw.c`: `status = "ported"` with `rust_notes`, as K0b's). No `types.toml`
  (no new shared type: the kinds' states are `KindState`s, `types_classify --check` is clean) and no `deferred.toml`.

## Glitch candidates and narrowed domains (coverage gaps)

- **The launch speed** of a piece's hop is fixed in the oracle (stub 187.5) so that every hop plan ends; the random launch branch and the plan's
  loop with other speeds are not drawn. Unit tests pin the landing, the hop count, the rest and the pick-up (`piece_update`, `try_pick_up`).
- **Landing and hop-end branches** (`bounce_on_floor`, `hop_height` landing true) were never entered by the oracle's cases (mutants on them survived the oracle); unit tests with a piece resting on its floor cover them (count 3, 2, 1, 0).
- **Places found**: the oracle places at most one (the adapter writes one node); three places are pinned by `the_first_update_finds_up_to_three_places`.
  The container's `collected` count is 0 or 1 in the oracle; counts of 1 and more are unit-tested.
- **Float equality boundaries** (`END_ARC`, orbit crossing, sound arc limit, `LIGHT_FREE_AT`, the chances) are hit by the oracle's random floats with
  probability 0: pinned by unit tests with exact values.
- **A spawn that makes no actor** stops the original (`start` writes through the result): the port panics (`# Panics`), unit-tested.
- **`bits-323`** (`left >= BOUNCES` in `piece_update`) is equivalent: `left == BOUNCES` needs a count of `BOUNCES + 1`, which takes the landing branch.

## Gate finding: the relocation sweep

The first gate was red in the runner's `i20_further_overlays::overlay_functions_behave_the_same_relocated`: that sweep takes only the specifications with a
single `overlay = ...` and runs every function once at the link address and once relocated. My `jiggy.toml`, `jiggy/collect.toml` and `jiggy/dance.toml`
used the single form: the dance getter returns a pointer into the overlay (differs by the relocation) and the collect spec's stub of the spawn
trampoline handed out the getter's link address `0x80800000` as a literal. The three specifications now use the list form `overlays = ["..."]` (as
`cheato_page.toml`, `pickups.toml` and `bits.toml`), which loads the overlay at `0x80A00000`: the collect stub value became `2157969408`
(`0x80A00000`, the getter is the overlay's first function). Oracle after the change: collect w5-o0027 (o0026 failed with the old literal), dance
w5-o0028, jiggy w5-o0029; gate green (395 s, 1099 of 1099 tests); the final mutation round was run after this change.

## rest_fns

`python3 workers/rest_fns.py --repo .../w5/banjo-refactoring 5a-5/pickups 5a-5/map_setup 5a-5/jiggy`: `5a-5/pickups: 0 open` (21 of 21 ported, the
`chpickups_entrypoint_*` found through the macro's aliases), `5a-5/map_setup: 0 open` (16 of 16, `gccollectDll_entrypoint_3` found), `5a-5/jiggy: 0 open`
(jigsaw.c 11, collect.c 7, dance.c 6, bitcont.c 12, dummyjigsaw.c 3).

## Tests and checks

- MODULES entries (`port_tests/src/lib.rs`): `content_collectibles_jiggy::SPEC`, `content_collectibles_jiggy_collect::SPEC`,
  `content_collectibles_jiggy_dance::SPEC`, `content_collectibles_jiggy_bits::SPEC`, `content_collectibles_dummy_jiggy::SPEC`.
- Unit tests: 30 in `jiggy/tests.rs` (a recording world; the spawn of the collect sequence, the container's messages and first update, the pieces'
  hops, landing and pick-up, the exact boundaries, the twinkles' and puffs' chances, the hooks) plus the registry test of `pickups/tests.rs`.
- Oracle: 29 runs (w5-o0001 to w5-o0029). On the final tree, all five passed: dummy w5-o0021, collect w5-o0027 (7), dance w5-o0028 (7), jiggy
  w5-o0029 (12), bits w5-o0025 (12). Earlier failures: the bits spec (placement value, message 0xA, the seen-puzzle defer, the cue's rounding, the
  hop plan's endless loop), the jiggy's message 0x12 low bit, collect's missing allows and spawner write-back, dance's `Sense` layout state.
- Mutants: 348 (`scratch/gen_mut.py`, on every ported body, the constants and the shared helpers; 4 build-errors got appended compiling copies, ids
  344 to 347). Rounds: w5-0001 (109): 96 caught, 2 caught-unit, 7 survived, 4 build-error; w5-0002 (110, collect and dance): 103 caught, 7 survived;
  w5-0003 (125, bits): 101 caught, 8 caught-unit, 16 survived; w5-0004 (34, the survivors and the copies): 27 caught-unit, 2 survived (the puffs' chance,
  closed by the puff test), 1 expected-equivalent, 4 caught. The survivors were closed by the added unit tests (above); `bits-323` is the one equivalent mutant.
  **Final round on the final tree** (hash `53f5ea031ee0`; the first final round, w5-0005 to w5-0007 on hash `354426f5ba1e`, went stale when the
  gate's relocation sweep made me change three specifications, see below, and was run again): w5-0008 (109: jiggy, notice, dummy, shared and the three
  compiling copies; the four build-error originals are left out): 100 caught, 9 caught-unit; w5-0009 (110: collect, dance): 103 caught, 7 caught-unit;
  w5-0010 (125: bits and its copy ids): 101 caught, 23 caught-unit, 1 expected-equivalent (`bits-323`). Survivors in the final round: 0, build-errors 0.
  Each result: "source hash of the result = source hash of the final tree: yes".
- `cargo fmt --check` (both repos), clippy `-D warnings` (`bt_game_content --lib --tests`, `bt_game --lib`, `port_tests --lib`), `cargo doc` with
  `-D warnings` (both repos), `check_mapping.py tree` (84 modules, 0 problems), `types_classify --check`, `lint_port.py` (0 findings),
  `gen_world_forwarding.py` and `--check`: clean. Gate: `gate_full.sh 5 --no-stamp` (see the final message).
