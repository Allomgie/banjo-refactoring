# Reconciliation of wave 4d-1, part A (2026-12-22)

Brief: `claude-workspace/reviews/briefs/wave4d_reconcile.md`. Commit `f0988b4`. 50 units of
`bt_game_core::subsystems::{camera, cheats, combat, cutscene, dialog, effects}`; every finding of their
`R1.md` sheets held against the author's decisions (CRITERIA §9a). Code checked in the snapshot
`reviews/snap/f0988b4` where a finding and a decision meet.

Sources read: `wave4/QUESTIONS_W4_OPUS.md` (the author's answer, Part 1, Part 2 "Every group", "The
lower crates", "4d interface plan", "4d groups"), the rules O1 to O14 of `porter/planner_brief.md`,
`wave4/APPLY_DECISIONS.md`, `wave4/STAGE_F_RECORD.md` (decisions and answers), the lines of
`wave4/QUESTIONS_W4_W5.md` that name the six modules, `wave3/DECISIONS_CATALOG.md`, the decision log of
`docs/ARCHITECTURE.md`, and the general sections of `docs/DEVIATIONS.md`. No finding of these units is an
R-1.10 finding, so `ROM_CONTENT_EXCEPTIONS.md` was not needed; no finding cites an id of
`DECISIONS_OPEN_4A/4B/4C`.

## Withdrawals

| Unit | File:line | Old tag | Decision (source) | File grade before | After |
|---|---|---|---|---:|---:|
| bt_game_core.subsystems.camera.modes | `crates/bt-game-core/src/subsystems/camera/modes.rs:88` | minor | O13 (planner brief §4.3; wave 3 D18): `yaw_override_on` stands for `func_80092BC4`, which returns the byte as it is, so the environment method keeps the integer | 2.0 | 2.0 |
| bt_game_core.subsystems.camera.player_camera | `crates/bt-game-core/src/subsystems/camera/player_camera.rs:98` | minor | O13 (planner brief §4.3; wave 3 D18): `first_person_by_interrupt` stands for `func_800A3404`, which returns the flag byte as it is | 1.5 | 1.5 |

Module grades: no module grade moved (camera.modes 2.0, camera.player_camera 1.5). The finding counts of
the two sheets were lowered by one minor each.

### Findings narrowed (kept, text narrowed; no grade change)

| Unit | File:line | Tag | Decision (source) | What was taken out |
|---|---|---|---|---|
| camera.modes | `camera/modes/first_person.rs:75`, now anchored at `:77` | minor | O1 (planner brief) | `FirstPersonView::smooth`: `set_smooth` stores the caller's low byte as it comes, so O1 keeps the byte; `message_sent` and the root's byte setters stay in the finding |
| camera.modes | `camera/modes/fly.rs:79` | minor | P2-105 (QUESTIONS_W4_OPUS, 4d interface plan) | the functions' names by entry number, which are the interface's accepted `fly_camera_hook_4` / `_5`; the positional parameter names stay |
| camera.modes | `camera/modes/waypoint.rs:51` | minor | O11 (planner brief; wave 3 D12, D18, D19) | the visibility part (private count, 4.11): adapter-built component state keeps `pub` fields with the invariant in the doc; `count: i32` against `usize` stays |
| cutscene.intro.cue_drivers | `cutscene/intro/cue_drivers.rs:253` | minor | O4 (planner brief; wave 3 D17) | the direction to `Option<Bone>`: the original has two "none" tests that differ (`>= 0`, `== -1`), so the typed form keeps the stored word with two named tests; the raw `i32` sentinel stays a finding |

## Units with no change of findings or grades

Only the `Reconciled:` line was added:

- camera: deflect, node_db, pod, start, wibble
- cheats: code_chamber, menu
- combat: freeze, hit_table, homing
- cutscene: anim_seq, anim_sequence, credits, director, intro, intro.anim_cues, intro.camera,
  intro.character, intro.ticker, intro_sync, sequence_tables
- dialog: camera, exec, first_time, state, zoombox, zoombox_data
- effects: ambient_kit, ambient_sounder, appear_fx, egg_effects, electric_sparks, exploder, fire,
  floor_bubbles, floor_smoke, footsteps, generic_presets, lights, mumbo_magic, rain_ripples, smoke_puff,
  sparkle, water, water_drips, waterfall, weather

Units with a narrowed finding but no withdrawal: camera.modes (also one withdrawal), cutscene.intro.cue_drivers.

## Decisions that touch these units but no finding

- camera.node_db: P2-126 keeps the node records as bytes (typed records rejected). The sheet's note
  suggesting a typed record per kind, decoded at load, runs against it (a note, not a finding).
- camera.node_db: P1-22 (Q-4dL1-47) takes the getters' `Option` with `expect`; the sheet praises it.
- camera.pod: P1-25 (Q-4dL1-28, first-advance byte 0 with a DEVIATIONS row), P2-104 (L1's dialog entry
  names), P2-108 (`PodReply`'s marker variant), P2-125 (`PodCameraKind` narrowed to 0 to 3); all as ported.
- camera.modes and camera.player_camera: P2-105 (L1's F3 forms: player camera methods,
  `clear_dive_camera_point` taking a vector, the first person's and the spline's names and types). The
  spline major (`spline.rs:50`) concerns the component's field encodings, which no recorded decision fixes.
- camera.modes: O1 confirms `bool` for the component flags documented "0/1, only tested" (`dolly.rs`,
  `fixed_position.rs`, `string.rs`); those minors stand.
- camera.pod: the docs mark `Pod`'s, `LookAt`'s, `DialogCamera`'s and `NodeCamera`'s flag bytes "O1: 0/1, only
  tested", for which O1 asks `bool`; the `pod.rs:202` minor stands.
- cheats.menu: P1-15 (`OptionMenuAt`), P2-130 (Q-4dL4-25, U1's `is_off`/`set_off` names); both followed.
- combat.hit_table: P1-14 (`HitMatch` is the one type of the hit word), P2-116, P2-142, P2-143; O4 makes
  `HitMatch` a typed id with two sentinels, which the `hit_table.rs:57` minor does not contest (it keeps the
  typed door value and asks for an outcome view).
- combat.homing: P2-117 (`set_searcher(PlayerSlot)`); it fixes the setter's parameter, not the field form of
  the `homing.rs:52` minor.
- combat.freeze: P1-17 (core freeze kinds through the framework); followed.
- cutscene.anim_seq: P1-28 (Q-4dL2-4: no mark field, the byte masked, a DEVIATIONS row). This answers the
  sheet's note on `anseq_entrypoint_1`: the mark has no field by the author's decision, so its setter has
  nothing to store. P1-22 (Q-4dL2-12) and P2-01 (Q-4dL2-9) as ported.
- cutscene.anim_sequence: P2-01 (Q-4dL2-9, the marker passes through).
- cutscene.director: P2-106 (`Option<MapId>`, `Option<i32>` for the -1 words); praised by the sheet.
- cutscene.intro.anim_cues and cutscene.intro.character: P2-128 (static `CueScript` slices with an
  interpreter). The majors at `cue_scripts.rs:14` and `cue_script.rs:20` ask for named constants and short
  constructors inside that form, not against it. P2-129 (`CueAction::Lights` keeps its `i32` with views)
  touches the `anim_cues.rs`-side minor at `cue_scripts.rs:104`, which asks for constructors of the same
  word, not for another storage.
- cutscene.intro.cue_drivers: P1-21 (the main player's camera read without a panic); as ported.
- cutscene.intro_sync: P2-102 (`start_intro_sync(map: MapId)`), P2-21 (Q-4dL2-3), P1-01 (Q-4dL2-7, the
  cycle counter); the sheet already leaves the busy wait ungraded.
- cutscene.sequence_tables: P2-106 (Q-4dL2-6, the `bool` argument), P1-22 (Q-4dL2-12).
- dialog.zoombox: P2-107 (typed `new_zoombox`, `TextRef { block, offset }`), P1-26 (Q-4dL3-12, 33-byte
  local), P1-27 (Q-4dL3-13, the skip after the listener's free). The `frame.rs:146` minor is about the
  constructor's body, not its signature.
- dialog.exec: P2-107 (`TextRef`, O14); praised.
- effects.ambient_kit and effects.water: P2-22 (Q-4dL5-1, the bounce hook in place).
- effects.footsteps: P2-110 (`step_sound_for -> Option<FootstepSound>`); O1 for `foot` and `enabled`, which
  the sheet already respects.
- effects.water: P2-110 (`spawn_flat_splash` without the unread size).
- effects.mumbo_magic: P2-111 (`set_tint(TintStrength, &IntRgb)`, `apply_magic_tint`).
- effects.sparkle: P2-23 (`sparkle_init`/`sparkle_free` take the cache and the manager).
- effects.waterfall: P1-23 (Q-4dL5-18, defined behaviour reproduced); the sheet's note records it.
- effects.egg_effects: P2-131 (Q-4dL5-5, sprites and scripts named by slot and caller, provisional); see
  the open questions for its reach.

## Open questions that touch a finding

- dialog.camera, `dialog/camera.rs:390` (major, GUIDE §6.7 duplicate of the root's `owner_matches`): the
  reviewer supposes that 4d's "no unit edits a root" forced the copy; no source records such a rule as the
  author's decision. If the author accepts the leaf copy, the major is withdrawn: `camera.rs` 2.5 to 2.0,
  module 2.5 to 2.0.
- effects.egg_effects, `egg_effects.rs:202` (nit, trail functions named by slot): whether P2-131's
  provisional "named by slot and caller" covers entry-point names as well as sprites and scripts. If yes,
  the nit is withdrawn; no grade change (1.5).
- camera.modes, `modes/fly.rs:79` (minor, narrowed): whether P2-105's accepted forms of
  `fly_camera_hook_4` / `_5`'s parameters include their names. If yes, the rest is withdrawn: `fly.rs` 2.0
  to 1.5 (one minor and one nit left); module unchanged (2.0).
- cutscene.intro.anim_cues `anim_cues.rs:86` and cutscene.intro.cue_drivers `cue_drivers.rs:90` (minors,
  decomp symbols `D_…` held as run-time string keys; the reviewers ask the author): if the author counts
  such strings under R-5.1, each becomes a §2 break (major): `anim_cues.rs` 2.0 to 2.5 (module stays 2.5),
  `cue_drivers.rs` 2.0 to 2.5 (module 2.0 to 2.5). If not, nothing changes.
- The 4.13 questions on placeholder bytes (`pod/node_cam.rs:142` `unknown_62`, `pod/fixed.rs:57`
  `unknown_40`, `exploder/skeleton.rs:141` `unknown_1c`, `mumbo_magic/effect.rs:124` `unused_5c`): O10
  already decides where such bytes live (fields only if they travel with a moved element). Their names
  break R-5.1 either way (the author's Q-F5 condition asks named fields), so no answer withdraws the
  majors; they are cleared by a rename or removal in the code.
