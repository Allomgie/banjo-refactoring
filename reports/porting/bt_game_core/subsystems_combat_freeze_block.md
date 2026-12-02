# Findings report: `bt_game_core::subsystems::combat::freeze` (wave 4d, step K-freeze of `l9/freeze_block`)

Port of the nine functions of the freeze that the cycle's units call forward: the eight service functions of
`overlays/su/freezy.c` (segment `sufreezy`, `sufreezy_entrypoint_0` to `_7`) and the chunk ice's restore of the
frozen actor's target classes (`func_80800068_chnewfreezy`, `overlays/ch/newfreezy.c`): 808 bytes. Plan:
`plans/4d/l9/freeze_block.md`. File: `crates/bt-game-core/src/subsystems/combat/freeze.rs` (4d-0's modules
`block`, `chunks` and `chunks_build` stay empty). Specification:
`verification/specs/bt_game_core/subsystems/combat_freeze_block.toml`. Adapter and test:
`port_tests/src/subsystems_combat_freeze_block.rs`, `port_tests/tests/subsystems_combat_freeze_block.rs`.

## Functions (9 of 9)

| Original | Rust item | Cases | Traps | Mismatches |
|---|---|---|---|---|
| `sufreezy_entrypoint_0` | `start_thaw_timer` | 400 | 0 | 0 |
| `sufreezy_entrypoint_1` | `start_thaw_timer` (hands the ice on to `_0`) | 400 | 0 | 0 |
| `sufreezy_entrypoint_2` | `release_frozen` | 400 | 0 | 0 |
| `sufreezy_entrypoint_3` | `play_freeze_sound` | 400 | 0 | 0 |
| `sufreezy_entrypoint_4` | `shatter` | 400 | 0 | 0 |
| `sufreezy_entrypoint_5` | `finish_toucher` | 400 | 0 | 0 |
| `sufreezy_entrypoint_6` | `restart_thaw_timer` | 400 | 0 | 0 |
| `sufreezy_entrypoint_7` | `pass_hit_to_frozen` | 400 | 0 | 0 |
| `func_80800068_chnewfreezy` | `restore_target_classes` | 400 | 0 | 0 |

Every item carries its `#[doc(alias)]` (`_0` and `_1` share `start_thaw_timer`: two aliases). The oracle test
runs the nine entries (final run w6-o0007: 9 entry lines, 0 mismatches). The actor link
(`subaddielink_entrypoint_0`, `_2`, `_4`), the actor of a marker (`func_80106790`), the markers' and the actors'
bit functions (`func_8010A570`, `func_8010A590`, `func_80102190`, `func_8010A828` and what they call) and the hit
table's cell test (`glhittableDll_entrypoint_2`) run for real on both sides over the actor array the test builds
(a vector of four actors, the ice its element 0 and the frozen actor its element 1, both with markers). The
rest of the game is a stub: the random thaw time, the sounds, the particles, the flash, the egg test, the
messages, the hit table's match and the handlers' dispatch. The link's block (the ice's data block 1) is an object
the test places and the stub of `func_80100094` hands out; in three quarters of the cases it holds the frozen
actor's marker with its running number (`release_frozen` takes every link state: a frozen actor, a stale number, an
actor marked for deletion, no marker), the hit table's match is -1, -2 or a cell. The block is asked for exactly
as often as in the original (twice in `release_frozen` and `pass_hit_to_frozen`, once in `restore_target_classes`):
the stub's call log is part of the comparison.

## Deviations from the plan

| Plan id | What was done instead | Why | Evidence |
|---|---|---|---|
| §5 `FreezeEnv` (supertraits of eleven services) | `FreezeEnv: ActorWorld + CombatState` with twelve methods of its own: `ice_link`, `set_ice_link`, `random_in`, `play_one_shot`, `create_particles`, `spawn_hit_flash`, `is_egg`, `send_message`, `send_to_marker`, `match_hit`, `dispatch_hit`, `dispatch_contact`. | Brief rule 12: a narrow trait; the wide bound would make every adapter implement hundreds of methods it never calls. | `freeze.rs`, the adapter |
| §4 `FreezeData` with `chunk_ice` | The type is called `FreezeScripts` (the name `FreezeData` is the player's freeze data on main) and holds the four ROM references of the units on main (`freeze_sound`, `shatter_sound`, `shatter_particles`, `resisted_sound`); `chunk_ice` joins with `l9/freeze_chunks`. It lives in `Combat::freeze` (a field added to `subsystems/combat.rs`, `Combat` re-catalogued in `integration/types.toml`). | Names are unique; the chunk ice's references belong to the unit that uses them. | `combat.rs`, `integration/types.toml` |
| §6 the `Message` constants and the frozen/saved-classes accessors of `PresentationFlags` | Placed in `freeze.rs` (`impl Message { STAND_DOWN = 3, STAND_TO = 4, FINISH = 5 }`, `impl PresentationFlags { frozen, set_frozen, saved_target_classes, set_saved_target_classes }`). | They are the freeze's own names for the values; no other unit uses them yet. | `freeze.rs` |
| §3 `restore_target_classes` also for `func_8080003C_chfreezy` | Carries only the alias `func_80800068_chnewfreezy`. | `func_8080003C_chfreezy` is the later block unit's function. | brief |
| §5 the link held in a `FreezeScripts`-like field | The link is fetched per use through `ice_link` and written back with `set_ice_link`, as often as the original reads the block (the original asks `func_80100094` again after the helper calls). | The stub log of the oracle compares the number of calls. | oracle run w6-o0007 |
| `create_particles` and `spawn_hit_flash` take a position | They take the actor (the adapter reads its position and scale and passes them as the original does). | The position is the actor's; one argument fewer. | `freeze.rs` |

## C lookups

| Function | Kind | What the C showed |
|---|---|---|
| `su/freezy.c` (all eight) | the registers the call leaves unset \[D\] | `sufreezy_entrypoint_1` calls `_0` without an argument, `_2` and `_7` call helpers without one: the assembly passes the caller's first register through (the ice). The port passes the ice. |
| `ch/newfreezy.c` `func_80800068_chnewfreezy` | plan unclear | The C showed that the function reads the saved classes from the ice's own presentation word (bits 23 to 20) and keeps four bits. |

## Glitch candidates and narrowed domains

- **G6** (`pass_hit_to_frozen`): a shot ice whose link no longer has the frozen actor. The original sets a bit
  through a NULL actor. The port panics with "freeze: a shot ice without its frozen actor"; DEVIATIONS row in
  `integration/deviations.md`.
- **G7** (`restore_target_classes`): the link no longer has the actor. The port panics with "freeze: restoring the
  classes of a frozen actor that is gone"; DEVIATIONS row.
- **G8** (`finish_toucher`): a touch that carries no marker. The port panics with "freeze: touched by no marker";
  DEVIATIONS row.
- Narrowed domains: the oracle's cases always have the frozen actor in the two entries of G6 and G7 and a toucher in
  G8 (the original's reads through NULL would end the run on the console's side, and the panics are unit tests:
  `a_shot_without_a_frozen_actor_panics`, `restoring_without_a_frozen_actor_panics`, `a_touch_without_a_marker_panics`).
  The actor of a marker lies inside the test's vector (the original reads beyond it; the port panics in the
  kit's link: the glitch candidate of `kit::link::validate`, not of this unit). `release_frozen` has no
  narrowing.

## Mutation check

First job `w6-0001` (29 mutants, `scripts/mutants.toml`: the operators, the literals and the constants of
`freeze.rs` outside the unit tests, plus five hand-made mutants of the hit/contact choice, the egg test, the
message and the two dispatches' striker): 23 caught by the oracle, 6 caught by the unit tests only, 0 survived.
One of the six showed a gap of the test: `FINISH` (message 6 instead of 5) was caught by the unit test only,
because the spec's `random_bool` answers 0 in every case, so the egg test of `finish_toucher` was never true.
The test now draws the egg test's answer (0 or 1); the oracle was run again (w6-o0007, green). The other five
unit-only verdicts are the unused constant `STAND_DOWN` and the accessors' bit positions (`frozen` and the saved
classes' mask), which the oracle's cases reach only through the same stubs. The job was submitted again
unchanged on the final tree (`w6-0003`); its counts are in the final message.

## Declarations

None added beyond the plan's, except the narrow trait (above) and the `Combat::freeze` field. Nothing found
missing: the link (`TrackedActor`), `set_collidable`, `set_target_classes` and `Actor::freeze_animation` are on main.

## Deferred entries closed

None (the TUs have no deferred entry for these functions).

## Names across groups

`FreezeScripts` (the name `FreezeData` is the player's freeze data, `actors::player::effects::freeze`), `IceLink`
(an alias of `TrackedActor`), `FreezeEnv`.

## Helpers

None: `subsystems_combat_freeze_block` exposes `SPEC` and `candidate`.

## Files and fragments

- Port: `subsystems/combat/freeze.rs` (code and 17 unit tests), `subsystems/combat.rs` (`Combat::freeze`);
  `verification/specs/bt_game_core/subsystems/combat_freeze_block.toml`.
- Runner: `port_tests/src/subsystems_combat_freeze_block.rs`, `port_tests/tests/subsystems_combat_freeze_block.rs`,
  `pub mod subsystems_combat_freeze_block;` in `lib.rs` (and `integration/lib_rs.txt`).
- Fragments (`workers/w6/integration/`): `mapping.toml` (`su/freezy.c`: rust_notes plus one sentence,
  `status = "ported"`; `ch/newfreezy.c`: one sentence, `in_progress`), `types.toml` (`FreezeScripts`, `Combat`
  complete), `deviations.md` (G6, G7, G8), `lib_rs.txt`.

## Runs

Oracle runs of `subsystems_combat_freeze_block`: 7 (w6-o0001: the adapter did not compile, `MarkerId` is a byte;
w6-o0002: the original left the allowed code at `func_8010A5B0`, which the bit functions call, and the sound's
position is an integer zero where the adapter passed a pointee; w6-o0003: the vector's layout did not
declare the markers' pointers, so the test's markers stayed unrelocated; w6-o0004: the hit table's match is a
stub of the loaded overlay's own name; w6-o0005 green; w6-o0006 green after the last edit of the adapter (an unused constant removed for clippy), w6-o0007 green after the egg test's answer is drawn, the final run). Gate runs: see the final message.
