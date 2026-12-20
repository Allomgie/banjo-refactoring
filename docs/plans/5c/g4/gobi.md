# Plan: `actors::npc::gobi::{common, hailfire, witchy}` (from `ch/gobi/common.c`, `hailfire.c`, `witchy.c`, decomp `dd255b2`)

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

Group conventions: `chuffy.md` §0 (5c-4). 17 functions, 510 lines.

## 1. Summary

Gobi the camel after his rescue. **Witchyworld** (kind 0x137,
`chgobiwitchy_entrypoint_0`): idles with an approach dialog until flag
0x97 (freed), then talks (0x107B), walks off along his path and starts
the cutscene to Hailfire Peaks. **Hailfire Peaks** (kind 0x3E3,
`chgobihailfire_entrypoint_0`): arrives by cutscene, walks to the fire
train station; the player jumps on his back and he spits water into
Chuffy's boiler (flag 0x171). The **spit** (kind 0x500,
`chgobihailfire_entrypoint_1`) is the water model he shows while
spitting. **common**: the sounds of his animations 0x221 to 0x223, used
by both Gobis. The mapping's one module `gobi` holds the three TUs as
inline modules.

## 2. Contract (ids C)

Neither Gobi uses its local block; Witchyworld's data block 1 is the
expression (4a g1). "Shadow" is `place_shadow(1, scale × 2.4, 0)`
(`_chbadshad_entrypoint_2`, 4a g1's shadow kind; DEMAND name).

| Id | Original | Reads / writes | Calls, in order | Raw values | Domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|
| C1 | `chgobicommon_entrypoint_0` (the sounds) | – | by `animation_id`: 0x221 → C2, 0x222 → C3, 0x223 → C4 | [D] declared `s32`, no `return` | the three and other | – | – |
| C2 | `80800070_chgobicommon` | – | `play_timed_sounds(position, row A, times A)`, row B with times B (`_subaddieaudioquick_entrypoint_4`); no dialog open (`func_800C0638`) → `play_timed_sound(position, row C, 0.03)` (`_3`) | – | dialog open and not | – | – |
| C3 | `808000EC_chgobicommon` | – | no dialog open → row D with times D; row E at 0.26, F at 0.41, E at 0.55, E at 0.62 | K&R: the actor as an integer | – | – | – |
| C4 | `808001AC_chgobicommon` | – | row E at 0.65, F at 0.0 | – | – | – | – |
| C5 | `chgobihailfire_entrypoint_0`, `_1`; `chgobiwitchy_entrypoint_0` | – | – | the descriptors (`hailfire_info`, `spit_info`, `witchy_info`); the spit's update is the empty update, its draw the standard draw | – | the registry's rows | – |
| C6 | `80800018_chgobihailfire` (first update) | scale, components bit 16 | ending cutscene: map ≠ 0x129 → `delete_actor` (and goes on); `play_animation(4)`; `set_path_progress(1)` [`func_8010573C`, K&R float bits]; then as the end. Else 0x97 clear → `delete_actor`, return. End: `set_path_speed(500)` [K&R]; `set_scale(0.25)`; `set_shadow_at_spawn(true)` (byte +0x95 bit 0) | the deletion does not return [kept] | cutscene and map each way | – | – |
| C7 | `808000C8_chgobihailfire` (update) | state, timer, latch, bit 19, bit 30, partner | C1. 1: `step_timer(timer)` → `say(0x126E, 4, None, 0x38)`; timer = 0 → `follow_path`; `at_path_end` → `delete_actor`; latch → `start_cutscene_at(0x129, 0xEA, 0x47)`, else `start_cutscene(0x129, 0x47)`. 2: `follow_path`; end → set 0x1C6, `play_animation(3)`. 5: `player_holding(marker)` (5a-5) ≠ −1 and bit 19 → bit 30 clear → set, `say(0x12C3, 4, position, 0x38)`; `play_animation(6)`, timer 0.6. 6: not held or bit 19 clear → `step_timer` → `play_animation(5)`; else timer 0.6. 7: stopped → `mark_for_deletion(partner)`, partner none, `play_animation(5)`. 8: stopped → 5. Shadow; bit 19 := 0 | timer compared to 0 exactly after the step | states 1, 2, 5..8, other | – | – |
| C8 | `8080032C_chgobihailfire` (message hook) | bit 19, state, partner, collidable | `MAP_LOADED` → C9's result. `TOUCHED`: bit 19 := 1; `main_player_attack_on(marker)` (4c, `func_8008FCC8`) = 1 → 0x171 clear and 0x4F2 set: state ≠ 7 → `set_input_frozen(true)` [`func_80090658`], `start_node_camera(marker, None, 0x11, 0)`, the open dialog (`func_800C064C`) is 0x12C3 → `close_dialog(0x12C3)` [`func_800C067C`], `say(0x12C4, 4, position, 0x38)`, one-shot (row G), `play_animation(7)`, `defer_message(0)`, not collidable, set 0x171; else state ≠ 8 → `play_animation(8)`, one-shot G; reply 0. `SHOT_END`: shot 0x11 → `say(0x12C6, 0x44, position, 0x42)`, `set_input_frozen(false)`, collidable; reply 3. `AFTER_LOOP`: `spawn_at_actor(SPIT)` [G1], its scale := Gobi's, partner := its marker, `set_timer(0)`; reply 0. Others 0 | `TOUCHED` and `AFTER_LOOP` reply 0 (a `break`) [kept] | each message | – | – |
| C9 | `80800538_chgobihailfire` (cutscene step) → `i32` | state, latch, timer | has := 0x1C6; cut := `cutscene_runs(0x47)`; by `current_map`: 0x127: appear := 0x97 and not has and not `talk_busy` (`func_800DB9B0`) [short-circuit]; ending cutscene → `delete_actor`, 0; `play_animation(1)`; latch := cut; cut or appear → timer 5, `start_node_camera(marker, None, 0, cut ? 0x2830 : 0x830)`, 1; else delete, 0. 0x129: ending cutscene → 0; cut → `play_animation(2)`, `set_path_progress(0)` [`func_801056EC`], `start_node_camera(marker, None, 1, 0x2900)`, 1; has → `play_animation(5)`, progress 1, `probe_floor`; else delete. 0 | the argument is not read | maps 0x127, 0x129, other | – | – |
| C10 | `8080000C_chgobiwitchy` (update) | state | `update_expression(None)` (block 1); C1; `keep_out_of_cylinder(position, 240, 0, 150)` [`func_8008FB10`]; 1 → C14; 4: `follow_path`; end → `delete_actor`, `release_pod_camera`, `level_ready(0x17)` [`_gclevel_entrypoint_3`] → `start_cutscene(0x127, 0x47)`; (falls into 2: nothing). Shadow | – | states 1, 2, 4, other | – | – |
| C11 | `80800104_chgobiwitchy` (message hook) | – | `DIALOG_ENDED` → C13(dialog, answer) (`i16` halves); `DIALOG_CAMERA` → `set_shot_scaled(framing, scale)`; `ACTIVATED` → `acquire_expression(1, 0x38)`, `set_look_limits(40, 60)`, `set_look_speed(1, 1)` [`_suexpression_entrypoint_14`]; reply 1; others 0 | – | – | – | – |
| C12 | `808001C8_chgobiwitchy` (on remove), `808001E8` (first update) | scale | on remove: `release_expression(1)`. First: 0x97 set → `delete_actor`, return; `set_path_speed(500)`, `set_scale(0.25)` [K&R], `set_shadow_at_spawn(true)` | – | – | – | – |
| C13 | `8080024C_chgobiwitchy` (dialog ended) | state | `main_release_pod` [`_capod_entrypoint_22` without argument: D]; 0x107B → the expression's `set_look_limits(0, 0)`, `start_animation(4)`, `start_node_camera(marker, None, 1, 0x2031)`; else `start_animation(1)` | the answer is not read | – | – | – |
| C14 | `808002DC_chgobiwitchy` (idle) | – | 0x97: not `talk_busy` → `set_control_lock(main, 0)`, clear 0x87, `say(0x107B, 0xE, None, 0x38)`, `start_animation(3)`, started. Else started := `approach_by_form(position, rules, texts, 5)`. Started → `enter_pod_shot(marker, 0, 0xA, 0)` [`_capod_entrypoint_21`] | – | each branch | – | – |

G row: **G1** C8 spit not spawned: "gobi: no spit spawned".
Exceptions: none to O6/O7. O9: no stop points.

## 3. State (ids T)

- **T1 `GobiData`** (ROM): common's sound rows A to F with times;
  Hailfire's one-shot row G; Witchyworld's approach rules and texts
  (`ApproachRules`, `[FormDialog]`) and framing. The approach rules are
  read only here (no written byte).

## 4. Types (ids T)

```rust
pub mod hailfire::states { /* ARRIVING 1, WALKING 2, AT_STATION 3, CUTSCENE 4,
    WAITING 5, CARRYING 6, SPITTING 7, SHRUGGING 8 */ }
pub mod witchy::states { /* IDLE 1, IN_DIALOG 3, LEAVING 4 */ }
```

No block types (the expression is 4a g1's).

## 5. Functions (ids F)

| Id | Original(s) | Rust item | Kind | Row | |
|---|---|---|---|---|---|
| F1 | `chgobicommon_entrypoint_0` | `common::play_sounds(world, actor)` | ported | C1 | fixed |
| F2 | `80800070`, `808000EC`, `808001AC` (`_chgobicommon`) | `common::{spit_sounds, grunt_sounds, breath_sounds}` | ported | C2–C4 | preferred |
| F3 | `chgobihailfire_entrypoint_0`, `_1` | `hailfire::{hailfire_info, spit_info}` | ported | C5 | fixed |
| F4 | `80800018_chgobihailfire` | `hailfire::first_update` | ported | C6 | fixed |
| F5 | `808000C8_chgobihailfire` | `hailfire::update` | ported | C7 | fixed |
| F6 | `8080032C_chgobihailfire` | `hailfire::on_message` | ported | C8 | fixed |
| F7 | `80800538_chgobihailfire` | `hailfire::cutscene_step(world, actor) -> i32` | ported | C9 | fixed |
| F8 | `chgobiwitchy_entrypoint_0` | `witchy::witchy_info` | ported | C5 | fixed |
| F9 | `8080000C_chgobiwitchy` | `witchy::update` | ported | C10 | fixed |
| F10 | `80800104_chgobiwitchy` | `witchy::on_message` | ported | C11 | fixed |
| F11 | `808001C8`, `808001E8` | `witchy::{on_remove, first_update}` | ported | C12 | fixed |
| F12 | `8080024C_chgobiwitchy` | `witchy::dialog_ended(world, actor, dialog: i32, answer: i32)` | ported | C13 | fixed |
| F13 | `808002DC_chgobiwitchy` | `witchy::idle` | ported | C14 | fixed |

17 originals, all ported; none merged, split or dropped. Bundle
`GobiWorld`: ActorWorld, ContentWorld, ProgressWorld, CutsceneWorld,
CameraWorld, PlayerWorld, ManagerWorld, TalkWorld, ApproachWorld,
ExpressionWorld, DialogCameraWorld, SoundWorld, FrameworkWorld,
PathFollowWorld, EngineWorld.

## 6. The cut

`gobi.rs` with inline `common`, `hailfire`, `witchy` modules (the
mapping's module `gobi` for the three TUs).

## 7. Idioms

- C6: the deletion followed by more calls (the actor is only marked; the
  calls act on it this frame).
- C10: case 4 falls into 2's empty arm (no code).

## 8. Names (ids N)

N1 actors `SPIT` (0x500). N2 flags `GOBI_FREED` (0x97), `GOBI_AT_STATION`
(0x1C6), `BOILER_FILLED` (0x171), `CHUFFY_AT_HFP` (0x4F2), 0x87. N3 texts
0x126E, 0x12C3, 0x12C4, 0x12C6, 0x107B. N4 maps 0x127 (lava side), 0x129
(the station), cutscene 0x47, level 0x17.

## 9. For the specification and the adapter

- C8: replies 0 for `TOUCHED` and `AFTER_LOOP`, 3 for `SHOT_END`.
- C9: the short-circuit order of `appear`.

## 10. Considered and rejected

- Separate modules per TU (`gobi_common`, …): the mapping names one module
  `gobi`; inline modules keep the TUs apart.

## 11. Open questions

None of its own.
