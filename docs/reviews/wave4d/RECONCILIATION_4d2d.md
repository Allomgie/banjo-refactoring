# Reconciliation of wave 4d, stage 2, part D

Date: 2026-12-22   Reviewed commit: `f0988b4`   Units: 48 (the player states from `ledge_hang` to `wonderwing`, Kazooie's `talon_torpedo`, `wading_boots`, `walk` and `wing_whack`, the transformations, and `hazards`)

Sources held against the findings:
- `porter/planner_brief.md` §4.3, rules O1 to O14.
- The wave-3 `DECISIONS_CATALOG` (D1, D7, D13, D17, D23).
- `QUESTIONS_W4_OPUS.md`, Parts 1 and 2, accepted 2026-11-18.
- `QUESTIONS_W4_W5.md`.
- `STAGE_F_RECORD.md` (Q-F5, Q-F7).
- `APPLY_DECISIONS.md`.
- The ARCHITECTURE decision log.
- The DEVIATIONS rows of these units (§1 G, §5 B-10).

`DECISIONS_OPEN_4A/B/C` and `ROM_CONTENT_EXCEPTIONS` are not cited by any of these sheets and have no R-1.10 finding to check, so they did not apply.

## 1. Withdrawals

| Unit | file:line | Old tag | Decision (source) | File grade before | File grade after |
|---|---|---|---|---:|---:|
| `bt_game_core.actors.player.states.kazooie.walk` | `crates/bt-game-core/src/actors/player/states/kazooie/walk.rs:417` | nit | O1 (planner brief §4.3). The callee stores its byte as it comes, so the service keeps the integer parameter. | 2.0 | 2.0 |
| `bt_game_core.actors.transformations.clockwork_kazooie.states` | `crates/bt-game-core/src/actors/transformations/clockwork_kazooie/states.rs:1137` | minor | O4, O1 (planner brief §4.3). The two differing sentinel tests are not merged into one `None`, and the fuse block keeps the slot's low byte as a number. | 2.5 | 2.5 |
| `bt_game_core.actors.transformations.detonator.states` | `crates/bt-game-core/src/actors/transformations/detonator/states.rs:366` | nit | P2-152 (Q-4dT2-12, QUESTIONS_W4_OPUS.md). A byte with no reader is kept where the block's comparison needs it. | 2.5 | 2.5 |

No module grade moved: kazooie.walk stays 2.0, clockwork_kazooie.states 2.5, detonator.states 2.5.

### Narrowings (part of a finding ruled out; tag, counts and grade unchanged)

| Unit | file:line | Tag | Decision (source) | Part removed |
|---|---|---|---|---|
| `bt_game_core.actors.player.states.swim_underwater` | `crates/bt-game-core/src/actors/player/states/swim_underwater.rs:235` | major | O13 (planner brief) | `frame_masked` (the masked frame counter, returned as it is) and its `== 0` uses at :285, drown.rs:73 and fast.rs:41. The two Good lines that pointed at them were adjusted. |
| `bt_game_core.actors.player.states.taxi_pack` | `crates/bt-game-core/src/actors/player/states/taxi_pack.rs:169` | minor | O13 (planner brief) | `backpack_busy` and `frame_masked` as integers (1108, 638). |
| `bt_game_core.actors.transformations.mumbo.states` | `crates/bt-game-core/src/actors/transformations/mumbo/states/cast_spell.rs:25` | minor | O2 (planner brief, cited in the three module docs) | The setters' silent arm and the enum-parameter direction. What remains is the three forms of the phase words. |
| `bt_game_core.actors.hazards` | `crates/bt-game-core/src/actors/hazards/gas_fog.rs:122` | major | P2-152 (Q-4dT2-12) | The 4.13 part, that the field is kept only for the round trip, and the direction to drop the slot. The R-5.1 name remains. |

Lines added outside findings:
- In "Across the module": clockwork_kazooie.states (the launcher's `Option<PlayerSlot>` recommendation is withdrawn) and mumbo.states (O2 rules out the enum form; converging on one form stands).
- In "Notes for the author": talon_trot (O1 keeps the `set_wading_floor` byte, which rules out the note's typing suggestion).

## 2. Units with no change to a finding

These 41 units got only their `Reconciled:` line.

The line cites "no decision applies" for 37 of them. Four cite a decision that touches no finding:
- `ride`, `van.states` and `washing_machine.laundry` cite P2-152.
- `talon_trot` cites O1, for its note line.

Player states:
- kazooie.talon_torpedo, kazooie.wading_boots, kazooie.wing_whack
- ledge_hang, ow, rat_a_tat_rap, rebound, rest, ride
- shock_jump, silo_wait, splat, split_up, stand, state_hook
- swim, talk, talon_trot, throw, timeout, turn, twirl
- wading_boots, walk, wonderwing

Transformations:
- bee.states, bee.stinger, golden_goliath, mumbo.spells
- snowball.component, snowball.states, stony
- submarine.sonar_ping, submarine.states, submarine.torpedo
- trex, van.coin, van.states, vehicle_swim
- washing_machine.laundry, washing_machine.states

## 3. Decisions that touch these units but no finding

- P2-152 (Q-4dT2-12) answers the uncounted 4.13 questions in the Notes of three sheets: `ride` (`RideAnimation::pad`), `van.states` (`UNREAD_FLOAT_SLOT`) and `washing_machine.laundry` (`unread_float`). These slots stay because the block's comparison needs them.
- O1 answers talon_trot's Notes remark on `set_wading_floor(value: u8)`. The byte stays.
- P2-169 makes `SkivvyWorld` and `CoinBoxWorld` the wave-5 seams. Typing `SkivvyWorld::set_wash_phase` (washing_machine.states, wash_worker.rs:80) is left open, so the finding stands.
- The DEVIATIONS rows of these units (§1 G rows for van, trex and the washer; §5 B-10 rows for detonator, bee, stinger, submarine, wonderwing, talon_trot, turn, twirl, stand, ledge_hang, walk, golden_goliath, statue, mumbo, Kazooie's wing_whack and rat_a_tat_rap) document glitch candidates. No finding contests them.
- Decisions that support findings as written, so nothing changes:
  - P1-04 (state and interrupt names, provisional) supports state_hook's major and the duplicated state-id minors.
  - P1-05 (owners declare their ids and modes) supports the mode and flag bypass findings.
  - P1-02 and P2-146 (scratch views) support the raw-scratch findings.
  - Q-5-1 (KindBlock, a typed local block) supports bee.stinger's major and the local-block minors of submarine.torpedo, washing_machine.laundry and hazards.
  - P2-01 (float bits become f32) supports clockwork_kazooie.states minor 182.
  - P2-153 (the frame time read once) supports stony nit 1159.
  - P2-154 (merged hooks) supports timeout nit 189.
  - P2-156 (stony setters take enums) supports the phase part of stony's major.
  - P1-16 (one callee, one name, on the callee's trait) supports the findings on duplicated services: snowball.states 179, sonar_ping 126, bee.states 200, ride 134 and the silo_wait nit.
  - Q-4d-6 (shared helpers by default) supports the copy findings.
  - The D1 bundle as accepted through Q-5c6-7 supports hazards minor 256 and golden_goliath statue minor 580.
  - Q-F5 (named fields for `unknown_<offset>` bytes) supports the hazards major.
- The bee's phase words stay raw `u32` by O2. The sheet already records that and does not count it.

## 4. Open questions of the author that touch a finding

- Q-5b1-2 (QUESTIONS_W4_W5.md, waiting for the plan check) asks whether `Motion` becomes a physics type and `move_actor` takes `&mut Motion`. It touches bee.stinger major 289, submarine.torpedo minor 371 and washing_machine.laundry minor 190. No grade change either way: Q-5-1 already accepts the typed local block, so the hand-parsed bytes stay a finding whichever way Q-5b1-2 goes.
- The remainder of the D1 bundle (Q-5a1-3, Q-5a1-5, Q-5b1-5, Q-5b1-6, waiting): a neutral accessor per storage field, with each kind wrapping it in a private view. It touches hazards minor 256 and golden_goliath statue minor 580. No grade change: both findings ask for a named view, which either answer provides.

Not decided here, so these findings are kept as written:
- **O6/D7 for pointers handed to stubs.** No plan or item doc says the harness logs these pointers as object references. If the author confirms that it does, each of these minors would be withdrawn. No file grade would move (wonderwing.rs 2.0 with three minors left; stinger.rs 2.5 keeps its major; torpedo.rs 2.0 with four minors left).
  - wonderwing minor 352: `spend_item` takes `&mut i32` for `_suinv_entrypoint_0`.
  - bee.stinger minor 178: `segment_hit` returns its result through out-parameters.
  - submarine.torpedo minor 330: the same for `segment_hit`.
- **O1 for service flag parameters.** No evidence was found that the callees store these values as they come. If they do, O1 would withdraw the flag part of each finding. No grade would move.
  - kazooie.talon_torpedo minor 163
  - wading_boots minor 155
- **ride minor 90.** O1 would keep the flag bytes as integers only if the row's bytes travel as stored. The row is ROM data read into a typed view, so the finding stands.
- **stony minor 126 (`skip_in_map_b8`).** Whether `b8` is an offset is an open R-5.1 question in the sheet itself, not one the author has answered. If it is an offset, the finding becomes a major. stony.rs already has one major, so a second would move it from 2.5 to 3.0 (CRITERIA §7).
