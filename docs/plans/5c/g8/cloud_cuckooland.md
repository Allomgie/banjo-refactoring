# Plan: `bt_game_content::subsystems::minigame::canary_mary_race::cloud_cuckooland` (from `ch/clockworkmouse.c`; decomp `dd255b2`)

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

> **Plan check 5c-8 (2026-12-22):** the tool counts 55 for
> `ch/clockworkmouse.c`, as the mapping targets all of it here; the 36
> it marks "not named" are U1's 26 and U2's 10 merged rows (plan's own
> 19 + 36 = 55, checked one by one). U1's and U2's commits move the merged
> rows' mapping (Q-PC8-1, D-W5-97); until then the count stays 55, after
> them it is 19. 0x0D is the catalogue's `RELEASE_HELD` (D-W5-97; for
> the author: Q-PC8-2). This unit lands after U1 + U2 (Q-PC8-3). §2.1 gives main's items of the
> calls (where a row's word differs, §2.1 wins); record
> `claude-workspace/wave5/coord/plancheck/PC_5c-8.md`.

Group 5c-8, unit U3. Progress note, group report and all open questions:
`canary_mary_race.md`. Types T1 to T24 are U1's.

## 1. Summary

Cloud Cuckooland's Canary Mary race: the player rides a clockwork mouse
(actor 0x171) by alternating the A button; Canary Mary (actor 0x383)
races along her own path. The overlay is a copy of Glitter Gulch Mine's
race: **36 of its 55 functions are U1's and U2's generic functions**
(rows with two originals there; R-param over `Race`, Q-5c8-1). This unit
holds the 19 that differ: `CloudCuckoolandRace` (the `Race` impl and its
five trait functions), the mouse's own code (rider release, engine
sound, path following with roll, the trail of ten sparkles, coasting,
update, first update, draw) and Canary Mary's Cloud Cuckooland kind
(first update, update, message, descriptor).

`CloudCuckoolandRace`'s consts: progress counter 0xA37 (3 bits), result
0x9DA (2 bits), vehicle 0x171, Canary Mary 0x383, pod owner 0x1C, speed
cap 200, push sphere (0, 70), first reward (0x4A, 1), look-point steps
0x47 and 0x4B, shot dialogs 23 → `REMATCH_OFFER`, 25 → `FAREWELL`,
finish shot (0.94, node 5), camera distance 150 on every track, the
rubber band's two rows (T9; values from the code, see §9).

## 2. Contract (ids C…)

The partner is looked up without a test everywhere in this TU (panic
without one, G11).

| Id | Original (callers) | Reads / writes | Calls, in order | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `func_808000B4` (U1 F7, C17) [`Race::warp`] | r Mary's progress | 1: `gcgoto_1(0x161, 1)`; 0, 2: `gcgoto_1(0x136, 0x1F)` | none | 3 to 7: nothing | none | – | – | – |
| C2 | `func_80800C14` (C3) | – | `func_800904C8(0x28)`, `func_800EEB9C(yaw, 120)`, `func_800EF04C`, `func_800903D0` | none | – | none | – | – | – |
| C3 | `func_80800C64` (C4, C15) | r/w aboard; w speed | `func_8009EA64`; 0x171 and aboard: aboard := false, C2, speed 0 | none | – | none | – | – | – |
| C4 | `func_80800D14` (U1 F25, C16) [`Race::set_vehicle_state`] | r/w state; w aboard, sparkles, next scale | leaving 4: `func_800F4CC0(func_800F54E4())`; leaving 23: `func_80103140(0x8A0, …)`; `func_80102424`; entering 3: `func_800903D0(position)`; 4: `func_800904F4(0x27, marker)`, aboard, `func_800F4CEC(…, 0x3B)`; 5: `func_800904F4`, aboard; 6: next scale 0.15, all sparkles `Start`; 7: C3; then U1 F23 | none | – | none | the shared states | – | – |
| C5 | `func_80801044` (C6) | r speed; r/w loop source | speed > 10: `func_800F10B4`; no source: `func_800C4350(data)` and stop; else `func_800F10B4`, `func_800C31DC`, `func_800C4350(none)` | none | – | none | – | – | – |
| C6 | `func_8080111C` (C9, C10) | r speed, targets; r/w previous yaw, roll, turned in; w roll angle | `func_80105A9C(speed × 10)`, `func_80105834`, `func_800F1DCC`, `func_800F10B4(speed, 0, 500, 0, roll)`, `func_800F1DCC` ×2, C5 | none | – | none | – | – | – |
| C7 | `func_80801240` (C9) | r path; r/w sparkles, cursor, next scale | `func_80105AE8`, `func_800D7520(path)`, `func_800D8FF8`; per `Start` sparkle: `func_800C7B7C(cursor, 250, 1)`, `func_800C7A68`; then per `Live` sparkle no calls | none | – | none | – | – | – |
| C8 | `func_80801508` (C9) | r/w speed, pitch, roll | `func_800F1DCC` twice | none | – | none | – | – | – |
| C9 | `func_80801588` (kind: update and alternative update) | r state, partner; r/w wind angle | no partner: U1 F12 only. Wind angle += 5 · speed · dt. By state: 2, 17: F12, Banjo and `func_8010C9B0(150)`: U1 F25(3); 3: `func_8010CB0C`: flag 0x42B, U1 F25(4); 4: as U1 C36's state 4 (U1 F7 on Mary); 5: U1 F26; 6: U1 F27, C6, U1 F26, C7, path end: U1 F25(7); 9 to 11: U1 F27, C6, U1 F26, C7; 7, 8, 12, 13: C8; 14, 15: U1 F12, C8. Tracks 1/3: U1 F18, F9 | none | – | none | – | – | – |
| C10 | `func_808018BC` (kind: first update) | w lifecycle 19 (`kind_latch_2`, P1-17), phase, pump timer, path, reward point, model | rematch := `is_spawned((0x4A, 1))` (`func_800D0A9C`, P1-24); phase idle; timer 0; without (4, 4) or with (0x16, 4): model 0x8A1 and stop; by U1 F1: 0: without flag 0x504 model 0x8A1; 1: the path at 0x314 (rematch) or 0x313, `start_path(speed)`, C6; 2: the reward point from prop 0x201 (rematch) or 0x1F6 near the actor, model 0x8A1 when rematch and won; then `defer_message(0)` | none | a missing prop panics | none | – | – | – |
| C11 | `func_80801A94` (U1 F44's `PRE_DRAW`) [`Race::vehicle_pre_draw`] | r wind angle | `func_801040D0`, `func_801015D0`, `func_800DF41C`, `func_800EFA4C`, `func_800D93A0`, `func_800DFF2C(0x5C)`, `func_800EFA4C`, `func_800D93A0`, `func_800DFF2C(0x5D)` | none | – | none | – | – | – |
| C12 | `func_80801CFC` (kind: draw) [D: K&R call of `func_801018A4`, the hook's own arguments] | r sparkles, frame flag | `func_801018A4`; flag: `func_800D674C(0x9E2)`, `func_800E2588(2)`, `func_800E2594`, per `Live` sparkle `func_800EFA4C`, `func_800E2720(alpha 0xFF)`, `func_800E2A14` | none | – | none | – | – | – |
| C13 | `chclockworkmouse_entrypoint_0` | – | – | none | – | – | – | the descriptor (5-0 K2) | – |
| C14 | `func_80801FC8` (kind: first update) | w lifecycle 19, path, position | rematch; by U1 F5: 1: the path at 0x385/0x384 (position dropped), U1 F2(none), C16(`COUNTDOWN`); 2: C16(`REPORT`), rematch: path at 0x389, U1 F7. Then with (4, 4) and without flag 0x504: the path at 0x388 (writes Mary's position), `start_path`, cutscene 0x55 running (`glcut_19`): C16(`WALK_TO_START`), else C16(`HIDDEN`). Last: the expression (1, 0x36), look limits (45, 15) | none | – | none | – | – | – |
| C15 | `func_808022E4` (U1, C16) [`Race::set_mary_state`] | r/w state; w visible, flags, speed, timer | leaving 19 visible; 23 U1 F17(partner); 15 `func_80090708(0)`. `func_80102424`. Entering: see §5 F15. Then U1 F23 | none | – | none | the shared states | – | – |
| C16 | `func_808026E0` (C14, C17, C18; U2 F8 via `Race`) [`Race::set_mary_and_vehicle_state`] | – | `func_80106790(partner)`, C15, C4 | none | – | none | – | – | – |
| C17 | `func_80802CC8` (kind: update and alternative update) | see §5 F17 | `suexpression_10`; by state; U2 F1; the partner on track 2/4: U1 F18, F9 | none | – | none | – | – | – |
| C18 | `func_808032F8` (kind: message) | see §5 F18 | see §5 F18 | none | – | none | as U2 C15 | – | – |
| C19 | `chclockworkmouse_entrypoint_1` | – | – | none | – | – | – | the descriptor | – |

### 2.1 Main items of the calls (plan check 5c-8, 2026-12-22)

Reach as U1 §2.1 (rule 19a; the services trait is U1's `RaceServices`).
The calls U1 §2.1 and U2 §2.1 list take the same items here (interrupts
and throw, the ridden actor, control mask, models, animation, loop
sound, path following, flags, `of_marker`, the player near and held,
`is_spawned`, `find_path_at_node_prop`, `defer_message`, the sprites,
the pre-draw and draw, the expression, the player's locks, cutscenes,
talk, `spawn_collectible`, `MessageReplies::pointer`, the dialog framing,
the part selector); the others:

| Plan word (rows) | Original | Main item | Reach |
|---|---|---|---|
| the rider's point (C2) | `func_800EEB9C`, `func_800EF04C` | `bt_core::math::vec3::{set_xz_direction, add_assign}` | direct |
| the sparkles' trail (C7) | `func_800D7520`, `func_800C7B7C`, `func_800C7A68` | `subsystems::paths::registry::path(registry, PathId) -> Option<&SplinePath>`; `bt_core::math::spline_path::{parameter_after_distance, position}` | `registry::path` over `PathState::paths().registry` (`PathState` as a supertrait of `RaceServices`); the spline functions direct |
| the spring's pose (C11) | `func_801040D0`, `func_800DF41C`, `func_800D93A0`, `func_800DFF2C` | `bt_render::model::bone_pose::BonePose::{identity, set_rotation}`; `bt_core::math::quaternion::from_euler_degrees_yxz`; `ModelRenderWorld::set_bone_matrix_variant(pose)` | the pose and quaternion direct; services `set_bone_matrix_variant` (the landed name) |
| cutscene 0x55 runs (F17) | `_glcutDll_entrypoint_19` | `cutscene::director::cutscene_runs(world, cutscene) -> bool` (`DirectorBounds`) | services |
| `capod_14` (F18, K5) | `_capod_entrypoint_14` | `subsystems::camera::pod::main_release_pod(world, keep_view: bool) -> i32` | services (that signature); the argument per K5 |
| messages (F18) | – | `Message::{POD_NODE_REACHED, DIALOG_STEP, DIALOG_ENDED, DIALOG_AIM_YOURSELF (0x52; the plan's DIALOG_CAMERA), SHOT_END, PRE_DRAW, RELEASE_HELD (0x0D; P1-03's DIALOG_CUE, Q-PC8-2)}` | direct |
| dialog numbers (N2) | – | `subsystems::dialog::DialogId` constants (D-W5-84) | direct |

## 3. State (ids T…)

- **The mouse's block 0** `MouseState` (T-C3): path +0 (`i16`), pump
  timer +4, wind angle +8, the sparkles (positions `Vec3[10]` +0xC,
  progress `f32[10]` +0x84, scale `f32[10]` +0xAC, shrinking `u8[10]`
  +0xE0, phase `u8[10]` +0xF0), previous yaw +0xD4, roll +0xD8, next
  scale +0xDC, trail cursor +0xEC, the race part `RaceVehicleState`
  +0xFA (three pad bytes after +0x100, where the hand cart has one),
  reward point +0x114. Block 1: the camera track (U1).
- **Canary Mary's blocks:** as U2 (U1 T8; block 1 the expression).
- Progress: 0x42B (intro), 0x504 (Canary Mary in Cloud Cuckooland); the
  counters 0xA37 and 0x9DA.

## 4. Types (ids T-C…)

| Id | Type | Notes |
|---|---|---|
| T-C1 | `enum SparklePhase { Off, Start, Live }` | only C4, C7 write it |
| T-C2 | `Sparkle { position, at, scale, shrinking, phase }` | the five parallel arrays as one array |
| T-C3 | `MouseState` | `Embeds<RaceVehicleState>` |
| T-C4 | `MouseData` | the mouse's rows in `RaceContent` (none beyond `RaceData` today; kept for the descriptor's rows) |
| T-C5 | `CloudCuckoolandRace` | the `Race` impl |
| T-C6 | `dialogs` | N2 |

## 5. Functions (ids F…)

Own rows only; the 36 merged originals are in U1 (26) and U2 (10).

| Id | Original | Rust item | Kind | Contract | fixed/preferred |
|---|---|---|---|---|---|
| F1 | `func_808000B4_chclockworkmouse` | `<CloudCuckoolandRace as Race>::warp` | trait fn | C1 | fixed |
| F2 | `func_80800C14_chclockworkmouse` | `release_rider(world, mouse)` | fn | C2 | preferred |
| F3 | `func_80800C64_chclockworkmouse` | `let_rider_off(world, mouse)` | fn | C3 | preferred |
| F4 | `func_80800D14_chclockworkmouse` | `<CloudCuckoolandRace as Race>::set_vehicle_state` | trait fn | C4 | fixed |
| F5 | `func_80801044_chclockworkmouse` | `run_engine_sound(world, mouse)` | fn | C5 | preferred |
| F6 | `func_8080111C_chclockworkmouse` | `follow_track(world, mouse)` | fn | C6 | preferred |
| F7 | `func_80801240_chclockworkmouse` | `update_sparkles(world, mouse)` | fn | C7 | preferred |
| F8 | `func_80801508_chclockworkmouse` | `coast(world, mouse)` | fn | C8 | preferred |
| F9 | `func_80801588_chclockworkmouse` | `mouse_update` (hook); helper `mouse_update_by_state` | hook | C9 | fixed signature |
| F10 | `func_808018BC_chclockworkmouse` | `mouse_first_update` (hook) | hook | C10 | fixed signature |
| F11 | `func_80801A94_chclockworkmouse` | `<CloudCuckoolandRace as Race>::vehicle_pre_draw` | trait fn | C11 | fixed |
| F12 | `func_80801CFC_chclockworkmouse` | `mouse_draw` (draw hook) | hook | C12 | fixed signature |
| F13 | `chclockworkmouse_entrypoint_0` | `mouse_entry()`, `mouse_info()` | kind | C13 | fixed |
| F14 | `func_80801FC8_chclockworkmouse` | `cloud_mary_first_update` (hook) | hook | C14 | fixed signature |
| F15 | `func_808022E4_chclockworkmouse` | `<CloudCuckoolandRace as Race>::set_mary_state`; helpers `enter_mary_state`, `enter_report` | trait fn | C15 | fixed |
| F16 | `func_808026E0_chclockworkmouse` | `<CloudCuckoolandRace as Race>::set_mary_and_vehicle_state` | trait fn | C16 | fixed |
| F17 | `func_80802CC8_chclockworkmouse` | `cloud_mary_update` (hook); helpers `update_arrival`, `update_talk`, `update_race_states` | hook | C17 | fixed signature |
| F18 | `func_808032F8_chclockworkmouse` | `cloud_mary_message` (hook); helper `on_dialog_ended` | hook | C18 | fixed signature |
| F19 | `chclockworkmouse_entrypoint_1` | `cloud_mary_entry()`, `cloud_mary_info()` | kind | C19 | fixed |

**F15 entering** (differences to U2 F6 in bold): `HIDDEN` invisible;
`WALK_TO_START` **flag 0x504**, speed 40, node shot **0x47**; `SETTLE`
timer 1; `COUNTDOWN` fixed shot **4**, says `COUNTDOWN` (3), start the
path; `RACING` theme phase **0x13**, speed **55/35** by rematch;
`PLAYER_WON` won, input frozen; `PLAYER_WON_SETTLED`, `MARY_WON_LANDING`
track below 0.93, else fixed shot **5**; `MARY_WON` **only the result
lost**; `LEAVING_RACE` timer 0.5; `LEFT_BEHIND`, `REPORT` as U2 with this
TU's dialogs; `DEPARTING` node shot **0x4B**. No cage states.

**F17 by state:** `WALK_TO_START`, `LANDING`, `LANDED` as U2;
`SETTLE`: timer, then **while cutscene 0x55 runs end it (the state
stays), else C16(`CUTSCENE`)**; `CUTSCENE` (17, the intro): U2 F11, F10;
flag 0x42B set → C16(`IDLE`); else not talking, as Banjo, face to face
(200, 70, 6): flag 0x42B, frame the dialog (2, 0), says `INTRO`; `IDLE`:
F11, F10, not talking, Banjo, talk button → `CHALLENGE`/`_REMATCH`; the
race states as U2 F14 with F3 in place of U1 F21/F22 (no finish
sounds); `DEPARTING`: on the path end release the follower, end the
partner's camera, unlink, **delete without the level check**.

**F18:** `POD_NODE_REACHED` (0x0E, P1-03) → 3; `DIALOG_STEP`: `WON` → collectible (0x4A, 1),
`WON_REMATCH` → (0x16, 4), at the partner's reward point → 1;
`Message::RELEASE_HELD` (0x0D, main's catalogue, as U2 F15; was U2's module constant `DIALOG_CUE`, P1-03; plan check 5c-8, Q-PC8-2): cue 1 node shot **0x17**, cue 4 **0x19** → 1;
`DIALOG_ENDED` as U2 (`INTRO` ends like U2's intro) → 1; `DIALOG_AIM_YOURSELF`
(0x52, main's catalogue; was `DIALOG_CAMERA`) → 1; **`SHOT_END`: argument 0x1F in `HIDDEN`: `capod_14` (`pod::main_release_pod(keep_view)`) [D: called
without its argument], C16(`WALK_TO_START`) → 4; else → 3**; `PRE_DRAW`:
standard pre-draw, part selector 3 := 0 → 1; else 0.

## 6. The cut

- The 19 rows above; the mouse's update (75 lines of C) keeps one helper;
  F15 (110 lines) two; F17 (160 lines) three; F18 (90 lines) one.
- `CloudCuckoolandRace` implements `Race`: five trait functions here
  (warp, the two set-states, the pair setter, the pre-draw).

## 7. Idioms

- As U1 §7 and U2 §7. The sparkles' five arrays become `[Sparkle; 10]`.
- `release_rider`'s point: `set_xz_direction(yaw, 120)` plus the
  position (bt_core vec3).

## 8. Names (ids N…)

| Id | Item | Name |
|---|---|---|
| N1 | module | `canary_mary_race::cloud_cuckooland` (mapping) |
| N2 | `dialogs` (`DialogId` constants, D-W5-84) | `INTRO` 0x1426, `CHALLENGE` 0x1427, `CHALLENGE_REMATCH` 0x1436, `LOST` 0x1428, `LOST_REMATCH` 0x142C, `LEFT_BEHIND` 0x1429, `LEFT_BEHIND_REMATCH` 0x142D, `WON` 0x142A, `WON_REMATCH` 0x142E, `REMATCH_OFFER` 0x142B, `FAREWELL` 0x142F; `COUNTDOWN` is U2's |
| N3 | kinds | `mouse`, `cloud_mary` |

## 9. For the specification and the adapter

- The mouse's block: the adapter maps `[Sparkle; 10]` to the five arrays
  and `RaceVehicleState` to +0xFA..+0x113 with three pad bytes (+0x101 to
  +0x103), unlike the hand cart's one (U1 §9).
- The rubber band's rows (U1 T9) hold each overlay's code literals; the
  give-up lead is the same float in both overlays (one written as a
  fraction, one as a decimal), the other fields differ by race and
  rematch.
- F18's `capod_14` [D]: the register the C leaves as the argument; the
  porter passes it explicitly after checking the assembly (K5).

## 10. Considered and rejected

- **Merging the mouse's own functions with the hand cart's:** they
  differ in content (no wheels, sparks or rails; a trail and a wound
  spring), not in literals. Separate.
- **`Option` partner in F17:** the C has no test; panic as the console
  would read through null.

## 11. Open questions

All in `canary_mary_race.md` §11 (Q-5c8-1, Q-5c8-3, Q-5c8-5 and the plan
check's Q-PC8-1 to -3, answered provisionally by D-W5-97, concern this
unit).

## 12. Checks

- K1 (U1). K5: `capod_14`'s argument in F18 from the assembly.
- `cargo check` (`workers/p5/g5c8`).
