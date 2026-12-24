## Findings: bt_game_content::actors::bosses::mingy_jongo::{spell, arena_prop, flash} (wave 5, unit 5b-5 U3)

The three kinds Mingy Jongo spawns: his homing spell (actor 0x37D), the platform of his arena (0x37E) and the flash at his hand (0x380), 20 functions of `overlays/ch/evilmumbo.c` (3,316 B). With the boss's 25 (unit `mingy_jongo`) the TU is complete: 45 of 45, status `ported`.

| TU | Rust | Functions | Compared | Cases | Mismatches |
|---|---|---|---|---|---|
| `overlays/ch/evilmumbo.c` | `actors::bosses::mingy_jongo::{spell, arena_prop, flash}` | 20 of 45 (7, 6 and 7; the three getters as `entry`, compared by their hooks) | 20 entries | 30000 | 0 |

### The port

- **Files.**
  - New: `crates/bt-game-content/src/actors/bosses/mingy_jongo/{shared, spell, arena_prop, flash}.rs` and `{spell, arena_prop, flash}/tests.rs`.
  - `mingy_jongo.rs`: the four `pub mod` lines, the module's text, `MingyData` gets `spell: SpellData` and `arena_prop: ArenaPropData`.
  - `mingy_jongo/tests.rs`: the boss's test world also serves the parts (`part_world`, the services of the parts and of the lights), with two tests of `boss_of`.
  - `bosses.rs`: `BossesWorld` is over `MingyPartsWorld`; three more rows in `boss_kinds`.
  - `messages.rs` (bt_game_core): `Message::VISIBILITY_QUERY` (0x1C, D-W5-35).
- **Kind pattern.** `ActorInfo` with update, follow-path, draw, on_remove, first_update and on_message; only the spell has the standard handlers (`HandlersRef::DAMAGEABLE`). Descriptors: overlay 426, offsets 0x44F0, 0x4544, 0x458C.
- **Typed local state.** The spell keeps the core's `Motion`; the four words its moves do not use have names through the trait `SpellMotion` (roll, turned, homing time, turn share). `ArenaPropLocal` (the raised place) and `FlashLocal` (timer, brightness; local words 4 and 5) are new.
- **The boss of a part** is found by its partner's marker (`shared::boss_of`); without one the port panics "a part of mingy jongo has its boss".
- **The spell's bone pose.** `func_801040D0` hands out the one shared pose buffer; the port passes its handle as the newtype `SharedPose(i32)` to the two services that use it. The core's `ModelRenderWorld` has an associated `Buffer`, `freeze/chunks.rs` an `i32`; whoever wires the services maps the newtype to one of them.
- **Services** (rule 19a): the narrow trait `MingyPartsServices: MingyServices`, bundle `MingyPartsWorld: MingyPartsServices + LightServices`. One line per method (original, meaning, port item, bound):

- `fade_out_light`: `_chlightfader_entrypoint_1`: fades a light out over a time (`EffectsWorld::fade_out_light`; bound `EffectsWorld`).
- `move_actor`: `func_8010B990`: moves the actor by a move word (`physics::steps::move_actor`; bound `StepsEnv`).
- `step_timer`: `func_800D9078`: counts a timer down by the frame's time; whether it ran out (`FrameTime::step_timer`; bound `EngineWorld`).
- `set_draw_distance_of`: `func_80101970`: hands the renderer the actor's draw distance (`model_draw::set_draw_distance_of`; bound `DrawWorld + ManagerWorld`).
- `set_standard_draw`: `func_80101870`: the standard draw of an actor (`model_draw::set_standard_draw`; bound `DrawWorld + ManagerWorld`).
- `set_pre_draw_by_message`: `func_800DF47C` with `func_801017D0`: the next draw asks the actor's kind to prepare it (`ModelRenderWorld::set_pre_draw_hook` with `model_draw::pre_draw_by_message`; bound `ResourceWorld`).
- `model_of`: `func_801039E4`: the model of a marker's actor (`model::model_of`; bound `ResourceWorld`).
- `cached_asset`: `func_800D674C`: the asset of an id, loaded on a miss (`ModelWorld::cached_asset`; bound `ModelWorld`).
- `set_render_mode`: `func_800DF830`: the render mode of the next draw (`ModelRenderWorld::set_render_mode`; bound `ModelRenderWorld`).
- `set_env_alpha`: `func_800DF410`: the alpha of the next draw's environment colour (`ModelRenderWorld::set_env_alpha`; bound `ModelRenderWorld`).
- `draw_model`: `func_800DE448`: draws a model; whether it was drawn (`ModelRenderWorld::draw_model`; bound `ModelRenderWorld`).
- `identity_pose`: `func_801040D0`: the shared model pose, every bone back to the identity (`BonePose::identity`; the buffer is the renderer's).
- `set_bone_matrix_variant`: `func_800DF41C`: the next draw takes its bones from the pose (`ModelRenderWorld::set_bone_matrix_variant`; bound `ModelRenderWorld`).
- `set_pose_rotation`: `func_800DFF2C`: sets a bone's rotation in the pose (`BonePose::set_rotation`; the buffer is the renderer's).

### Rule 18: world forwarding

- `python3 tools/gen_world_forwarding.py` was run after the last change of the trait; `--check` is clean. No override row, no config edit, no load row.
- Changed: `crates/bt-game/src/world/forward/content_actors_bosses.rs` (the stand-ins of `MingyPartsServices`, 14 methods) and `forward/mod.rs` (the bundles).

### For W2b (`<Module>Data` types with decomp symbols, all `_chevilmumbo`)

- `SpellData`: `D_80804208` (flight's loop), `D_80804220` (burst), `D_808044A8` (particles), `D_808044E4` (light colour).
- `ArenaPropData`: `D_80804234` (loop of a move), `D_80804538` (place of the sounds).
- Descriptors: `D_808044F0`, `D_80804544`, `D_8080458C`.

### Integration notes

- `integration/lib_rs.txt`: `pub mod content_actors_bosses_mingy_jongo_parts;`, MODULES entry of the same name, one `SPEC` constant.
- `integration/mapping.toml`: one block, `ported`, 45 of 45, text for the boss and the parts. `integration/types.toml`: six types, all `origin = []`.
- Merge point: `bosses.rs` (dragon_brothers).
- **Shared test code changed:** `port_tests/src/content_actors_bosses_mingy_jongo.rs` (the boss's adapter). `MingyCase` can now hold a part and its boss (`PartPlaces`), so `MingyServices` is implemented once. The boss's spec was run again (see Verification).
- **ROM content of the tests (R-1.10, R-1.6).** The boss's `mingy_data()` held the numbers of the overlay's tables as literals since unit 5b-5 U2. Now both specs name them as 90 `[[rom]]` words (the points, the dialog's framing, the times, the bones, the spell's light, the platform's place of its sounds) and `mingy_data(rom)` reads them from the build; the lists end at their terminator. The sounds and particle scripts were places already. The unit tests use invented values.
- Test code: adapter `port_tests/src/content_actors_bosses_mingy_jongo_parts.rs`, test of the same name, spec `verification/specs/bt_game_content/actors/bosses/mingy_jongo_parts.toml`.

### Deviations and equivalence decisions

- **\[D\]** `chevilmumbo_entrypoint_1` to `_3` are the registry's entries (as the boss's).
- **\[D\]** The platform's two moves share the helper `slide` with a table row each (`LOWER_SLIDE`, `RAISE_SLIDE`); the flash's three timed steps share `count_down`.
- **\[O\]** `func_80803920` is declared to return an `int` but returns nothing; the port returns nothing.
- **B-10** (subnormal results, which the console flushes to zero; the port keeps them, or stops at their conversion to an integer). The spec does **not** use the `b10` switch, which would keep every input below 2^-30 out. The test sets only the operands below to zero, only below the limit (`flush_operands`); all other tiny inputs stay. Measured without any filter (w7-o0009, 17 functions, 25500 cases): 85 unequal cases, all equal once these operands are 0; the other 13 functions have none.

| Function | Cases | Operand and the subnormal result | Limit |
|---|---|---|---|
| `func_808034C8` (`spell::on_message`) | 3 | the roll; half of it as a share of a turn (roll / 720) | 720 * 2^-126: bisected on both sides, unequal up to 8.4635586e-36, equal from 8.463559e-36 |
| `func_80803700` (`arena_prop::update`) | 11 | the raised place; its product with the share of the way (the platform's x, y or z) | product 2^-126: bisected at four cases with shares 0.5, 0.417 and 0.004, each time 1.1754944e-38 |
| `func_80803388` (`spell::first_update`) | 7 | both level distances to the target; their squares. The original then divides by zero (float trap) | sqrt(2^-126) = 1.084e-19, derived |
| `func_808030AC` (`spell::update`) | 64 | a rotation angle (angle / 360), 43 cases, the largest 3.32e-36 | 360 * 2^-126 = 4.23e-36, derived |
| | | the speed (times sine and cosine), 18 cases, the largest 9.74e-35 | 1e-34, which covers every such speed in the cases; no derived bound, because the product depends on the angles |
| | | both level distances, 3 cases, as in `first_update` | 1.084e-19 |

  Unreachable in the game: the roll starts at 0 and grows by 500 degrees a second, the raised place is the constant (-130, 0, -430), the speed starts at 1000 and falls by 200 a second for at most 2.5 seconds, and positions and angles are far from these sizes.

### Verification

- Unit tests: 41 pass (`actors::bosses::mingy_jongo`, the boss's and the parts'), 21 of them in the three new files.
- Oracle (13 tickets, w7-o0001 to o0013; o0001, o0002, o0004, o0008, o0010 and o0012 were cancelled before a result):
  - o0003 to o0007 found faults of the spec and the test set-up only: names in the allow list that the build does not have or that are entries into another function; the data block's stub asked for where the function has none; an end pointer past the object. With them out of the way, 14 subnormal cases were left (B-10).
  - o0009 was the measurement of the subnormal cases without any filter (see B-10).
  - o0011: 20 of 20 entries, 30000 cases, 0 traps, 0 mismatches, with `flush_operands` in place.
  - o0013, final, after the tables became `[[rom]]` words: the parts 20 of 20 entries (30000 cases) and **the boss's spec again** (unit U2, whose adapter changed) 28 of 28 entries (42000 cases), 0 mismatches; `content_kind_registration` passes.
- Mutation: one round, w7-0003, the whole job without `--only`: 196 of 196 caught (190 by the oracle, 6 by unit tests), 0 survivors, 0 build errors, 0 equivalent; 0 verdicts carried over. Source hash of the result = source hash of the final tree: yes. The list was frozen after its generation and needed no addition. Two earlier tickets were cancelled in the queue.
  - Caught by unit tests: the removed follow-path hooks of the three kinds, the platform's draw hook, and the platform's thud once per move (two mutants).
- `rest_fns.py`: 20 ported, 0 open for this unit; the TU has 45 of 45.
- Lints: fmt (both repositories), clippy `-D warnings` (bt_game_content and bt_game all targets; the port_tests tests), rustdoc `-D warnings` (both repositories), `lint_port.py` 0 findings, `check_mapping.py tree` 0 problems, `gen_tu_map.py --check`, `gen_world_forwarding.py --check` and `types_classify.py --check` clean.
- Process: no git.
