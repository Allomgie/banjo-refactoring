# Port report: `actors::player::states` — plan `s2/crouch_cluster` (wave 4d)

Worker w3. Status: **ported (49 of 49)**. Eight TUs: `bs/crouch.c`, `bs/kaz/crouch.c`, `bs/beggass.c`, `bs/begghead.c`, `bs/kaz/eggass.c`, `bs/kaz/egghead.c`, `bs/bkflamethrower.c`, `bs/kaz/flamethrower.c` into `states::{crouch, egg_fire, flamethrower}` and `states::kazooie::{crouch, egg_fire, flamethrower}`.

## Functions: cases, traps, mismatches, fix

Final oracle run w3-o0005 (the tree it ran on equals the final tree except for cfg(test) code and the fragments):

| Original | Rust item | Cases | Traps (expected panics) | Mismatches | Fix |
|---|---|---|---|---|---|
| `func_80800000_bscrouch` | `start_crouch_turn` | 3000 | 0 | 0 | – |
| `func_80800000_bskazcrouch` | `start_crouch_turn` | 3000 | 0 | 0 | – |
| `func_80800034_bscrouch` | `start_crouch_fidget` | 3000 | 0 | 0 | – |
| `func_80800034_bskazcrouch` | `start_crouch_fidget` | 3000 | 0 | 0 | – |
| `func_80800068_bscrouch` | `resume_crouch_idle` | 3000 | 0 | 0 | – |
| `func_80800068_bskazcrouch` | `resume_crouch_idle` | 3000 | 0 | 0 | – |
| `func_808000B4_bscrouch` | `set_turn_animation_speed` | 3000 | 0 | 0 | – |
| `func_808000B4_bskazcrouch` | `set_turn_animation_speed` | 3000 | 0 | 0 | – |
| `func_808000FC_bscrouch` | `crouch_steps` | 3000 | 0 | 0 | – |
| `func_808000FC_bskazcrouch` | `crouch_steps` | 3000 | 0 | 0 | – |
| `bscrouch_entrypoint_0` | `crouch_enter` | 3000 | 0 | 0 | – |
| `bskazcrouch_entrypoint_0` | `kazooie_crouch_next_state` | 3000 | 0 | 0 | – |
| `bskazcrouch_entrypoint_1` | `kazooie_crouch_enter` | 3000 | 0 | 0 | – |
| `bscrouch_entrypoint_1` | `crouch_update` | 3000 | 0 | 0 | – |
| `bscrouch_entrypoint_2` | `crouch_exit` | 3000 | 0 | 0 | – |
| `bskazcrouch_entrypoint_2` | `kazooie_crouch_update` | 3000 | 0 | 0 | – |
| `bscrouch_entrypoint_3` | `crouch_hook` | 3000 | 0 | 0 | – |
| `bskazcrouch_entrypoint_3` | `kazooie_crouch_exit` | 3000 | 0 | 0 | – |
| `bskazcrouch_entrypoint_4` | `kazooie_crouch_hook` | 3000 | 0 | 0 | – |
| `func_808006A4_bscrouch` | `pick_pack_passenger` | 3000 | 0 | 0 | – |
| `bskazeggass_entrypoint_0` | `kazooie_egg_ass_enter` | 3000 | 0 | 0 | – |
| `bscrouch_entrypoint_4` | `crouch_next_state` | 3000 | 0 | 0 | – |
| `bskazeggass_entrypoint_1` | `kazooie_egg_ass_update` | 3000 | 0 | 0 | – |
| `bsbeggass_entrypoint_0` | `egg_ass_enter` | 3000 | 0 | 0 | – |
| `bskazeggass_entrypoint_2` | `kazooie_egg_ass_exit` | 3000 | 0 | 0 | – |
| `bskazeggass_entrypoint_3` | `kazooie_egg_ass_hook` | 3000 | 0 | 0 | – |
| `bsbeggass_entrypoint_1` | `egg_ass_update` | 3000 | 0 | 0 | – |
| `bskazegghead_entrypoint_0` | `kazooie_egg_head_enter` | 3000 | 0 | 0 | – |
| `bsbeggass_entrypoint_2` | `egg_ass_exit` | 3000 | 0 | 0 | – |
| `bsbeggass_entrypoint_3` | `egg_ass_hook` | 3000 | 0 | 0 | – |
| `bskazegghead_entrypoint_1` | `kazooie_egg_head_update` | 3000 | 0 | 0 | – |
| `bsbegghead_entrypoint_0` | `egg_head_enter` | 3000 | 0 | 0 | – |
| `bskazegghead_entrypoint_2` | `kazooie_egg_head_exit` | 3000 | 0 | 0 | – |
| `bskazegghead_entrypoint_3` | `kazooie_egg_head_hook` | 3000 | 0 | 0 | – |
| `bsbegghead_entrypoint_1` | `egg_head_update` | 3000 | 0 | 0 | – |
| `bsbkflamethrower_entrypoint_0` | `flame_ray_of` | 3000 | 0 | 0 | – |
| `bsbegghead_entrypoint_2` | `egg_head_exit` | 3000 | 0 | 0 | – |
| `bsbegghead_entrypoint_3` | `egg_head_hook` | 3000 | 0 | 0 | – |
| `func_80800094_bsbkflamethrower` | `set_flame_phase` | 3000 | 0 | 0 | – |
| `bsbkflamethrower_entrypoint_1` | `flamethrower_exit` | 3000 | 0 | 0 | – |
| `bsbkflamethrower_entrypoint_2` | `flamethrower_enter` | 3000 | 0 | 0 | – |
| `bsbkflamethrower_entrypoint_3` | `flamethrower_update` | 3000 | 0 | 0 | – |
| `bsbkflamethrower_entrypoint_4` | `flamethrower_hook` | 3000 | 0 | 0 | – |
| `bskazflamethrower_entrypoint_0` | `flame_ray_of` | 3000 | 0 | 0 | – |
| `func_80800094_bskazflamethrower` | `set_flame_phase` | 3000 | 0 | 0 | – |
| `bskazflamethrower_entrypoint_1` | `kazooie_flamethrower_exit` | 3000 | 0 | 0 | – |
| `bskazflamethrower_entrypoint_2` | `kazooie_flamethrower_enter` | 3000 | 0 | 0 | – |
| `bskazflamethrower_entrypoint_3` | `kazooie_flamethrower_update` | 3000 | 0 | 0 | – |
| `bskazflamethrower_entrypoint_4` | `kazooie_flamethrower_hook` | 3000 | 0 | 0 | – |

Undefined results: none. Traps: none expected.

## Design

- One body per family, the rider as an argument: `Rider {Pair, Kazooie}` selects animations, marks, states and services; the Kazooie modules are thin entries. `EggFire {rider, end}` (consts `PAIR_REAR`, `PAIR_BEAK`, `KAZOOIE_REAR`, `KAZOOIE_BEAK`) carries what differs among the four egg states; `FlamePhase` and `CrouchPhase` name the words of scratch word 0.
- The two planned modules `egg_ass` and `egg_head` are one module `egg_fire` (the plan's `rust_notes` asked for it). Root edits of `states.rs`: removed `pub mod egg_ass;` and `pub mod egg_head;`, added `pub mod egg_fire;`; deleted `states/egg_ass.rs` and `states/egg_head.rs` (stubs). The mapping fragment points the TUs `bs/beggass.c` and `bs/begghead.c` at `states::egg_fire`; **`integrate.py` cannot change the `[[tu.target]]` module lines of `mapping/overlays.toml` (egg_ass, egg_head): the coordinator must change them to `bt_game::actors::player::states::egg_fire` by hand.**
- Bounds: `CrouchBounds: KazooieBounds + CrouchServices + KazooieSessionServices`, `EggFireBounds: CrouchBounds + EggFireServices`, `FlamethrowerBounds: KazooieBounds + FlamethrowerServices`: one narrow trait method per original callee.
- The state tables of the originals point at the resident loader stubs (`_bsXXX_entrypoint_N`) and the family's interrupt entries (`func_8009AB78` for the pair, `func_80099B94` for Kazooie); the hooks and `*_interrupt` functions are the Rust counterparts, the tables' pointers are compared by the oracle's getters.
- The flame ray `flame_ray_of` returns `(origin, direction)`; the original writes two out vectors.

## Deviations from the plan

- Modules `egg_ass`/`egg_head` merged into `egg_fire` (above).
- `CrouchServices::wants_move(player, Intent)`: `KzWorld::wants` knows only four intents, the crouch's moves ask more.
- Shared-file edit: `port_tests/src/actors_player_states_kazooie_world.rs`, `KzWorld::button_number` extended with CLeft 0xA, CDown 0xB, CUp 0xC, CRight 0xD (the crouch moves of Kazooie read the C buttons).

## C lookups

None needed beyond the decomp's own sources (the plan's list).

## Glitch candidates and narrowed domains

- `func_80800094_{bsbkflamethrower,bskazflamethrower}` (`set_flame_phase`): the specification narrows the `phase` input to 0..=4. The original accepts any word (phase 5 stores word 0 = 5 and returns); the port takes a `FlamePhase`. The callers pass the five constants only.
- No other narrowing.

## Helpers

`port_tests/src/actors_player_states_crouch_cluster.rs` holds the adapter (SPEC, SPEC_EGG, SPEC_FLAME, candidate, dispatch). Unit-test helper modules without a SPEC: `states/crouch/world.rs` (`ClusterWorld`, a world with a call log and scripted answers; cfg(test)).

## Declarations added or missing

Added: `Rider`, `CrouchPhase`, `EggEnd`, `EggFire`, `FlamePhase` (types.toml fragment) and the service traits `CrouchServices`, `KazooieSessionServices`, `EggFireServices`, `FlamethrowerServices`. Missing: none.

## Deferred entries closed

None.

## Unit tests

`states::crouch` 11, `states::egg_fire` 9, `states::flamethrower` 10 (the state tables' pointers, the move table's order, the interrupt hooks' answers, the marks and queue of the eggs, the restart's start and duration, the flame phases and ray, the state ids) in addition to the family's tests: `cargo test -p bt_game_core --lib states::` (1164 green in `states::`; crouch 11, egg_fire 9, flamethrower 10 are this unit's).

## Oracle and gate runs

- Oracle: five runs (w3-o0001 to w3-o0005; the first four found adapter and specification problems only: missing allows for `batimer`, `func_800A0D14` and `func_800EF214`, hook getters named by the resident stubs, scratch floats and the ray's array outputs not loaded or stored, the C buttons' numbers). Run 5: 0 mismatches on 49 entries, 147000 cases.
- Gate (`gate_full.sh 3 --no-stamp`, final tree): `cargo fmt --check`, `cargo clippy --all-targets -D warnings` (debug and release), `cargo test`, `cargo doc`, `check_mapping.py coverage` and `deferred`, `lint_port.py`, `spec_skeleton.py --check` (the three specifications, 0 TODO), `types_classify.py --check`, `gen_tu_map.py --check` and the runner suite (993 of 993 passed, 496 s) all pass. **One step is red: `check_mapping.py tree`** ("`egg_fire` is not in the mapping", 2 problems): the mapping's `[[tu.target]]` lines of `bs/beggass.c` and `bs/begghead.c` still name `states::egg_ass` and `states::egg_head`, and `integrate.py` cannot change them. It is green as soon as both lines name `bt_game::actors::player::states::egg_fire`. Gate runs: 2 (the first red for rustfmt and a clippy `type_complexity` in my test, both fixed).

## Mutation check

Frozen `scripts/mutants.toml` (252 mutants), generated once by `scripts/gen_mutants.py` (operators, constants, float constants, enum swaps, hook-pointer swaps; every function with a body has at least one). History: the first freeze (222 mutants, source hash 4cac0432a02f) ran as w3-0001 on m000 to m059 (before the final tree). I then regenerated a second file (207: `crouch.rs` targets widened, pattern-swap mutants dropped) and, on the coordinator's rule (never edit or regenerate), discarded it (`scratch/mutants.second-freeze.toml`), restored the original 222 (the generator reproduced them byte for byte) and **appended** 30: `fix-m028-animation-start`, `fix-m037-enter-animation`, `fix-m049-decision-tail` (compiling copies of build errors), `wide-m000-crouch-id` (m000 with wider targets), then `full-m088/m125/m127` (oracle targets at 100 % of the cases instead of 30 %), `unit-m156/m167/m210` (all unit filters: the interrupt test lives in `crouch_unit`) and 20 `fix-egg_fire-*`/`fix-flamethrower-*` scrutinee swaps (compiling copies of the other build errors).

Final round on the final tree (every ticket: "source hash of the result = source hash of the final tree: yes", the hash line of each result):

| Ticket | Mutants | caught | caught-unit | build-error | survived |
|---|---|---|---|---|---|
| w3-0011 (m000 to m059) | 60 | 53 | 2 | 4 | 1 (m000) |
| w3-0012 (m060 to m139) | 80 | 52 | 7 | 21 | 0 |
| w3-0013 (m140 to the 4 first appended) | 86 | 63 | 9 | 9 | 5 (m156, m167, m208, m210, m216) |
| w3-0014 (29 appended) | 29 | 18 | 11 | 0 | 0 |

- Build errors (34): pattern swaps in `match` arms (`Rider::Pair => ...` to `Rider::Kazooie => ...` makes the match non-exhaustive); every one has a compiling scrutinee-swap copy in the appended mutants, all caught (oracle or unit).
- m000 (the crouch state id +1, seen only from crouch targets): its appended copy `wide-m000-crouch-id` is caught by the egg oracle (82 mismatches).
- m156, m167, m210 (interrupt hook calls the other answer): survived only because their unit filter (`states::egg_fire`, `states::flamethrower`) does not run the interrupt test in `crouch_unit`; the `unit-*` copies with all three filters are caught by `the_interrupt_hooks_ask_their_own_answer`.
- **Equivalent: m208 and m216** (`set_scratch_word(world, player, 0, 0)` changed to 1 in `flamethrower_enter` and `kazooie_flamethrower_enter`): the next statement `set_flame_phase(WindUp)` overwrites scratch word 0. The clear is ported because the original does it.
- Caught by unit tests only (gaps the oracle's uniform stubs cannot close, each pinned by a unit test): the passenger answers of the C-left move (m064, m066, m057), the interrupt answers (m055, m084), the egg constants and marks (m088 the ability id, m125/m127 the restart marks, m139, m140 to m150), the state id `KAZOOIE_FLAMETHROWER` (m179).
- Mutants ran at 30 % of the cases per entry (`..._SCALE_VERBOSE=30`), the `full-*` copies at 100 %. No ORACLE STORE ALARM, no rustc ICE; the port_tests lib was trimmed (30 of 514 modules).

