# Wave 4a: reconciliation of the sheets with the author's decisions

Date: 2026-12-22. Commit reviewed: `0ec69ec`. Criteria §9a.

Every finding of the 38 sheets was checked against these sources: the author's answer in `wave4/QUESTIONS_W4_OPUS.md` (with Part 1 and Part 2's "Every group", "4a", "Stage F" and "The lower crates"); `wave4/APPLY_DECISIONS.md`; the author-decided items of `wave4/DECISIONS_OPEN_4A.md` (D-4a-5, D-4a-8, D-4a-12); the author's decisions in `wave4/STAGE_F_RECORD.md` (D-27 with A1 to A8, Q-F1 to Q-F17); the answered questions of `wave4/QUESTIONS_W4_W5.md` (parts E and E2); `wave3/DECISIONS_CATALOG.md`; the decision log of `docs/ARCHITECTURE.md`; the general sections and the framework rows of `docs/DEVIATIONS.md`; and rules O1 to O14 of `porter/planner_brief.md` §4.3, the wave-3 decisions written as rules (named a source by the coordinator during the pass).

Result: one withdrawal, two findings narrowed, one module grade moved (population, 1.5 to 1.0). No other file grade moved. The bug at `expression/morph.rs:370` stands: no source accepts the read of four weights from a part sized for fewer.

## Withdrawals

| Unit | Finding | Old tag | Decision (source) | File grade before | File grade after |
|---|---|---|---|---:|---:|
| `actors::framework::population` | `crates/bt-game-core/src/actors/framework/population.rs:68` (`spawn_after_load: u8` asked as `bool`) | minor | O1 (planner brief §4.3), from the wave-3 decisions D5, D8, D13 (`DECISIONS_CATALOG.md`): a field whose setter stores its argument as it comes stays the original's integer and is read through a predicate | 1.5 | 1.0 |

The population's module grade moves with it, from 1.5 to 1.0 (its only file).

## Narrowed (finding kept, grade unchanged)

| Unit | Finding | What was taken out | Decision (source) |
|---|---|---|---|
| `actors::framework::world` | `world.rs:1195` (minor, types at the seams) | the sub-item `set_spawn_after_load(value: i32)` (:184) with its `bool` direction | O1, wave-3 D5/D8/D13: the up-call stands for `func_800A5CF0`, which stores the argument's low byte (a `bool` would even turn 256 into "spawn") |
| `actors::framework::kind` | `kind.rs:443` (minor, now cited at `kind.rs:459`) | `actor_info` (`func_80100368`) copying the descriptor on every call | D-27 (4) with A4 as written (`STAGE_F_RECORD.md` §2, accepted 2026-11-14): `actor_info` returns a copy so that no borrow of the world is held while a hook runs. What stays is `kind_has` copying the descriptor to read one flag word |

## Units with no change (apart from the `Reconciled:` line)

`bt_game_core` (lib.rs), `actors::framework` (framework.rs), `session`, `animation`, `array`, `auto_spawn`, `body`, `components`, `deferred`, `draw`, `expression`, `eye_blink`, `flags`, `floor`, `handlers`, `kit`, `local`, `manager`, `markers`, `messages`, `metrics`, `model`, `model_draw`, `player_sense`, `prop_lighter`, `props`, `registry`, `resources`, `respawn`, `rotation`, `shadow`, `snapshot`, `spawn`, `state`, `vertices`.

Checked against a decision and kept as written:
- `kit/joy.rs:268` (out-parameters `yaw`, `magnitude`): the sheet asks the pass to withdraw it "if the author's O6 rule fixes this". O6 has two exceptions, a stop point between the stores (D9) and a pointer passed on to a stub that the oracle compares (D7); neither applies (the stick query is `bt_input`'s ported function, called directly), so the finding stays.
- `metrics.rs:204` and `messages.rs:306` (out-parameters): no O6 exception applies.
- `expression/morph.rs:370` (bug): Q-g1-12 (E) and the expression rows of DEVIATIONS cover the morph rows and presets, not the weights of the part; nothing accepts the panic.
- `kit/stun_fx.rs:54` (`counted: u8` asked as `bool`): O1 allows a `bool` when every writer stores 0 or 1, as the field's doc says; not ruled out.
- `manager.rs:154`, `kit/store.rs:91` (the reverse cursor walk repeated): D-27 (2) and A2 fix the cursor and the re-lookup, not their repetition; a helper that keeps them is not ruled out.
- `markers.rs:150`, `kind.rs:230` (R-5.1 placeholders): Q-F5 accepts placeholders on `Actor` only, with the condition that units name what they touch; it does not cover `Marker` or `ActorInfo`.
- `markers.rs:294` (nit, `slot_flag`): Q-g2-41 accepted `slot_flag` as a provisional name, to be renamed by the owner once the meaning is known; the nit asks for that renaming, so it is not ruled out.
- `respawn.rs:607` (major, raw bits) and `spawn.rs:293` (major, raw bits): Q-F8 and Q-g2-8 give provisional names to bits of unknown meaning; both findings concern bits that have names, which the decisions support.
- `snapshot.rs:146` and `model_draw.rs:183`, `resources.rs:163` (closed sets): the directions are O2's forms.

## Decisions that touch wave 4a but no finding

- D-27 with A1, A2, A4 to A7 (actor storage, reverse cursor, descriptor with `Option` hooks, component ids, `Message(i32)` with the replies as state, the marker pool): the forms the array, components, messages, kind and markers sheets praise.
- Q-F1, Q-F3 and the D1 bundle of `QUESTIONS_W4_W5.md` (typed `ReplyRef` variants): `messages.rs`'s `ReplyRef`.
- Q-F7 and Q-5-1 (`KindBlock` per block, `RawLocal` fallback): `local.rs`.
- Q-F13, Q-F15, Q-F16, Q-F17 (provisional cube handles, the full pool panics, `HandlersRef` as a registry index, the truncated radius returned): `markers.rs`, `handlers.rs`.
- Q-F8 (provisional names `clear_deletion_bit`, `frame_flag`, ...): `flags.rs`; it also supports the respawn major.
- Q-5c6-7 with the D1 bundle (accepted 2026-11-16): one storage-named accessor per kind-owned field. The flags and markers sheets cite D-W5-8 and D-W5-9 from the code's docs, which are not among this pass's sources; the bits the D1 bundle lists are covered by Q-5c6-7, the others only if D-W5-8/9 have an author's record elsewhere.
- D-4a-12 (the author's answer 2026-11-21: `prop_range_change` stays, as a required method): the props sheet's note on the seam.
- P2-02 (literals the compiler keeps in read-only data are code): answers the respawn sheet's note on `respawn_delay`'s float values: code constants, not ROM data.
- D2 as O10 (bytes carried by a moved element stay as documented fields; other unread bytes are derived by the adapter): the rule behind the 4.13 questions of the markers (`unknown_2c`), kind (`unknown_48`, `unknown_4c`), respawn (`padding`, `tail_padding`) and props (`NodeProp::reserved`) sheets. Markers and descriptors do not move, so O10 does not keep their bytes as fields; that supports the majors and does not withdraw them.
- Q-g1-6 (E2: the camera is the loop sound's listener, no DEVIATIONS row): `kit/audio.rs`, `player_sense.rs` (`player_or_camera_position_in_play`).
- Q-g1-10 (`DeferredHook<W>`), Q-g1-13 (the expression's tables loaded by `bt_game`), Q-g3-14 (`i32` radii), Q-g3-27 (`kit::marker`), Q-g3-33 (joy's names by button), Q-g3-35 (`talk` in the kit): followed by the code, no finding against them.
- P2-14 and APPLY_DECISIONS #9 (`bt_game::session`'s owner, `set_status_map`, `game_timer`): `session.rs`.
- D1 of the wave-3 catalogue (`bt_core::math` keeps its out-parameters): the floor sheet's note on `interpolate`.
- The author's standing rule on B-10 (DEVIATIONS §5 rows of `send_within`, `place`, `sync_marker_rotation`, `player_crossed_by`, `Hop::plan`, the expression): no finding touches them.

## Open questions that touch a finding

- **DECISIONS_OPEN_4A D-4a-3** (`respawn_delay(level: u8)` or `LevelId`; the coordinator's recommendation, not answered by the author) touches the nit at `respawn.rs:391` (bare level numbers). An answer either way changes no grade (a nit).
- **The 4.13 questions of the sheets**, not yet put to the author: are `Marker::unknown_2c` (`markers.rs:150`) and `ActorInfo::unknown_48`/`unknown_4c` (`kind.rs:230`) kept only for the oracle's byte image? If the author accepted them as oracle bytes (beyond Q-F5, which covers `Actor` only), the kind major would be withdrawn and `kind.rs` would go from 2.5 to 2.0 (two minors). `markers.rs` would keep one major (`model_asset`, GUIDE §6.7) and stay at 2.5.
- **Q-g2-30** (the registry's narrowed actor ids), cited by `registry.rs`'s module doc: it is listed for acceptance in part B of `QUESTIONS_W4_W5.md`, but part E records no answer to it (nor to Q-g2-6). It touches no finding (the registry sheet has none); recorded here so that the record can be completed.
- **The basis of O1 to O14**: the coordinator named them the author's rules during this pass. The withdrawal at `population.rs:68` and the narrowing at `world.rs:1195` rest on O1 (D5, D8, D13). If O1 did not hold, the population would go back to 1.5 and the world finding would get its sub-item back (no grade change).
