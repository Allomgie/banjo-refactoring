# Plan: `actors::npc::gobi` (from `ch/gobi/common.c`, `ch/gobi/hailfire.c`, `ch/gobi/witchy.c`, decomp `dd255b2`; inline modules gobi::common, gobi::hailfire, gobi::witchy of the mapped `gobi`)

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

> **Plan check 5c-4 (2026-12-22):** §2 names in full and the heading
> gives the TUs; §2.1 gives main's items of the calls (where a row's
> word differs, §2.1 wins); the rows' message names, flag views and
> callee words of the record's §4 now say main's.
> Record `claude-workspace/wave5/coord/plancheck/PC_5c-4.md`.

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
expression (4a g1). "Shadow" is `place_shadow_at_bone(1, scale × 2.4, 0)`
(`_chbadshad_entrypoint_2`, 4a g1's shadow kind; DEMAND name).

| Id | Original | Reads / writes | Calls, in order | Raw values | Domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|
| C1 | `chgobicommon_entrypoint_0` (the sounds) | – | by `animation_id`: 0x221 → C2, 0x222 → C3, 0x223 → C4 | [D] declared `s32`, no `return` | the three and other | – | – |
| C2 | `func_80800070_chgobicommon` | – | `play_timed_sounds(position, row A, times A)`, row B with times B (`_subaddieaudioquick_entrypoint_4`); no dialog open (`func_800C0638`) → `play_timed_sound(position, row C, 0.03)` (`_3`) | – | dialog open and not | – | – |
| C3 | `func_808000EC_chgobicommon` | – | no dialog open → row D with times D; row E at 0.26, F at 0.41, E at 0.55, E at 0.62 | K&R: the actor as an integer | – | – | – |
| C4 | `func_808001AC_chgobicommon` | – | row E at 0.65, F at 0.0 | – | – | – | – |
| C5 | `chgobihailfire_entrypoint_0`, `chgobihailfire_entrypoint_1`; `chgobiwitchy_entrypoint_0` | – | – | the descriptors (`hailfire_info`, `spit_info`, `witchy_info`); the spit's update is the empty update, its draw the standard draw | – | the registry's rows | – |
| C6 | `func_80800018_chgobihailfire` (first update) | scale, components bit 16 | ending cutscene: map ≠ 0x129 → `delete_actor` (and goes on); `play_animation(4)`; `set_path_progress(1)` [`func_8010573C`, K&R float bits]; then as the end. Else 0x97 clear → `delete_actor`, return. End: `set_path_speed(500)` [K&R]; `set_scale(0.25)`; `set_shadow_at_spawn(true)` (byte +0x95 bit 0) | the deletion does not return [kept] | cutscene and map each way | – | – |
| C7 | `func_808000C8_chgobihailfire` (update) | state, timer, latch, bit 19, bit 30, partner | C1. 1: `step_timer(timer)` → `start_dialog(0x126E, 4, None, 0x38)`; timer = 0 → `follow_path`; `at_path_end` → `delete_actor`; latch → `start_cutscene_keeping_music(0x129, 0xEA, 0x47)`, else `start_cutscene(0x129, 0x47)`. 2: `follow_path`; end → set 0x1C6, `play_animation(3)`. 5: `player_holding(marker)` (5a-5) ≠ −1 and bit 19 → bit 30 clear → set, `start_dialog(0x12C3, 4, position, 0x38)`; `play_animation(6)`, timer 0.6. 6: not held or bit 19 clear → `step_timer` → `play_animation(5)`; else timer 0.6. 7: stopped → `mark_for_deletion(partner)`, partner none, `play_animation(5)`. 8: stopped → 5. Shadow; bit 19 := 0 | timer compared to 0 exactly after the step | states 1, 2, 5..8, other | – | – |
| C8 | `func_8080032C_chgobihailfire` (message hook) | bit 19, state, partner, collidable | `MAP_LOADED` → C9's result. `TOUCHED`: bit 19 := 1; `main_player_attack_on(marker)` (4c, `func_8008FCC8`) = 1 → 0x171 clear and 0x4F2 set: state ≠ 7 → `set_input_frozen(true)` [`func_80090658`], `start_node_camera(marker, None, 0x11, 0)`, the open dialog (`func_800C064C`) is 0x12C3 → `close_dialog(0x12C3)` [`func_800C067C`], `start_dialog(0x12C4, 4, position, 0x38)`, one-shot (row G), `play_animation(7)`, `defer_message(0)`, not collidable, set 0x171; else state ≠ 8 → `play_animation(8)`, one-shot G; reply 0. `SHOT_END`: shot 0x11 → `start_dialog(0x12C6, 0x44, position, 0x42)`, `set_input_frozen(false)`, collidable; reply 3. `AFTER_LOOP`: `spawn_at_actor(SPIT)` [G1], its scale := Gobi's, partner := its marker, `set_timer(0)`; reply 0. Others 0 | `TOUCHED` and `AFTER_LOOP` reply 0 (a `break`) [kept] | each message | – | – |
| C9 | `func_80800538_chgobihailfire` (cutscene step) → `i32` | state, latch, timer | has := 0x1C6; cut := `cutscene_runs(0x47)`; by `current_map`: 0x127: appear := 0x97 and not has and not `in_cutscene` (`func_800DB9B0`) [short-circuit]; ending cutscene → `delete_actor`, 0; `play_animation(1)`; latch := cut; cut or appear → timer 5, `start_node_camera(marker, None, 0, cut ? 0x2830 : 0x830)`, 1; else delete, 0. 0x129: ending cutscene → 0; cut → `play_animation(2)`, `set_path_progress(0)` [`func_801056EC`], `start_node_camera(marker, None, 1, 0x2900)`, 1; has → `play_animation(5)`, progress 1, `probe_floor`; else delete. 0 | the argument is not read | maps 0x127, 0x129, other | – | – |
| C10 | `func_8080000C_chgobiwitchy` (update) | state | `update_expression(None)` (block 1); C1; `main_player_push_out_of_cylinder(position, 240, 0, 150)` [`func_8008FB10`]; 1 → C14; 4: `follow_path`; end → `delete_actor`, `main_release_pod`, `level_ready(0x17)` [`_gclevel_entrypoint_3`] → `start_cutscene(0x127, 0x47)`; (falls into 2: nothing). Shadow | – | states 1, 2, 4, other | – | – |
| C11 | `func_80800104_chgobiwitchy` (message hook) | – | `DIALOG_ENDED` → C13(dialog, answer) (`i16` halves); `DIALOG_AIM_YOURSELF` → `set_shot_scaled(framing, scale)`; `ACTIVATED` → `acquire_expression(1, 0x38)`, `set_look_limits(40, 60)`, `set_look_speed(1, 1)` [`_suexpression_entrypoint_14`]; reply 1; others 0 | – | – | – | – |
| C12 | `func_808001C8_chgobiwitchy` (on remove), `func_808001E8_chgobiwitchy` (first update) | scale | on remove: `release_expression(1)`. First: 0x97 set → `delete_actor`, return; `set_path_speed(500)`, `set_scale(0.25)` [K&R], `set_shadow_at_spawn(true)` | – | – | – | – |
| C13 | `func_8080024C_chgobiwitchy` (dialog ended) | state | `main_release_pod` [`_capod_entrypoint_22` without argument: D]; 0x107B → the expression's `set_look_limits(0, 0)`, `start_animation(4)`, `start_node_camera(marker, None, 1, 0x2031)`; else `start_animation(1)` | the answer is not read | – | – | – |
| C14 | `func_808002DC_chgobiwitchy` (idle) | – | 0x97: not `in_cutscene` → `set_control_lock(main, 0)`, clear 0x87, `start_dialog(0x107B, 0xE, None, 0x38)`, `start_animation(3)`, started. Else started := `approach_by_form(position, rules, texts, 5)`. Started → `enter_pod_shot(marker, 0, 0xA, 0)` [`_capod_entrypoint_21`] | – | each branch | – | – |

G row: **G1** C8 spit not spawned: "gobi: no spit spawned".
Exceptions: none to O6/O7. O9: no stop points.

### 2.1 Main items of the calls (plan check 5c-4, 2026-12-22)

Reach by rule 19a (as 5c-11's §2.1): **direct** for pure functions,
`Actor`/`Framework` methods and items bound by `ActorWorld`; else a
method of `GobiServices` with the name and signature given
(a world trait's name first, then a content precedent's, else the port
item's). The first column is the rows' word where a row names the
callee next to its original (–: the rows name it otherwise); where a
row's word differs, §2.1 wins.

| Plan word (rows) | Original | Main item | Reach |
|---|---|---|---|
| – | `func_80100094` | `actors::framework::array::Actor::local_data` | direct: `block`/`block_mut` of the kind's state (5-0 §3.6) |
| – | `func_80102FDC` | `actors::framework::body::Actor::set_scale` | direct (through `ActorWorld`) |
| – | `func_800FFAB0` | `actors::framework::manager::Framework::mark_for_deletion` | direct (through `ActorWorld`) |
| – | `func_800FFA88` | `actors::framework::manager::Framework::mark_marker_for_deletion` | direct (through `ActorWorld`) |
| – | `func_8010A570` | `actors::framework::markers::set_collidable` | direct |
| – | `func_8010A590` | `actors::framework::markers::set_collidable` | direct |
| – | `func_801084B0` | `actors::framework::spawn::spawn_at_actor` | direct |
| – | `func_800D9078` | `bt_core::time::FrameTime::step_timer` | services: `step_timer(&mut self, timer: &mut f32) -> bool` (as `BeehiveServices`, `BillDrillServices`, `DumbwaiterServices`, x8) |
| – | `func_801022E4` | `actors::framework::animation::playback::animation_id` | services: `animation_id(&mut self, actor: ActorIndex) -> i32` (as `BeehiveServices`) |
| – | `func_80101DDC` | `actors::framework::animation::playback::is_stopped` | services: `is_stopped(&mut self, actor: ActorIndex) -> bool` (as `IceCubeServices`, `SwitchServices`, `TntServices`, x3) |
| – | `func_80102424` | `actors::framework::animation::playback::play_animation` | services: `play_animation(&mut self, actor: ActorIndex, index: AnimationIndex)` (as `BatteryServices`, `BeehiveServices`, `CannonServices`, x10) |
| – | `func_80101EE4` | `actors::framework::animation::playback::set_timer` | services: `set_animation_timer(&mut self, actor: ActorIndex, time: f32)` (as `SwitchServices`) |
| – | `func_80101FDC` | `actors::framework::animation::playback::start_animation` | services: `start_animation(&mut self, actor: ActorIndex, index: AnimationIndex)` (as `BillDrillServices`, `BubbleElevatorServices`, `CanaryMaryCageServices`, x18) |
| – | `_suexpression_entrypoint_7` | `actors::framework::expression::Actor::acquire_expression` | services: `acquire_expression(&mut self, actor: ActorIndex, slot: usize, model: i16, yaw_limit: f32, pitch_limit: f32)` with `_12` (5a `jinjo`'s method, D-W5-52: the block is the handle table's); `set_range` (`_17`) on the block the services hand back, or one more method |
| – | `_suexpression_entrypoint_20` | `actors::framework::expression::Actor::expression` | services `has_expression(&mut self, actor: ActorIndex) -> bool` (D-W5-52: the block is the handle table's) |
| – | `_suexpression_entrypoint_8` | `actors::framework::expression::Actor::release_expression` | services: `release_expression(&mut self, actor: ActorIndex, slot: usize)` (5a `jinjo`, D-W5-52) |
| – | `_suexpression_entrypoint_14` | `actors::framework::expression::ExpressionBlock::set_head_shares` | services: `set_head_shares` (the port item's name) |
| – | `_suexpression_entrypoint_12` | `actors::framework::expression::ExpressionBlock::set_look_limits` | with `_7` (above); alone: services `set_expression_limits(&mut self, actor: ActorIndex, yaw_limit: f32, pitch_limit: f32)` (5a `jinjo`) |
| – | `_suexpression_entrypoint_10` | `actors::framework::expression::update_expression` | services: `update_expression(&mut self, actor: ActorIndex, target: Option<&Vec3>)` (as `JinjoServices`) |
| – | `func_80104E78` | `actors::framework::floor::probe_floor` | services: `probe_floor(&mut self, actor: ActorIndex) -> bool` (as `PerspexBoxSwitchServices`) |
| `play_timed_sounds` | `_subaddieaudioquick_entrypoint_4` | `actors::framework::kit::audio::play_one_shot_at_any` | services: `play_one_shot_at_any( &mut self, actor: ActorIndex, position: Option<&Vec3>, sound: SoundDesc, times: &[f32], ) -> bool` (as `FootwearServices`) |
| – | `_subaddieaudioquick_entrypoint_3` | `actors::framework::kit::audio::play_one_shot_at` | services: `play_one_shot_at( &mut self, actor: ActorIndex, position: Option<&Vec3>, sound: SoundDesc, time: f32, ) -> bool` (as `BatteryServices`, `FootwearServices`, x2) |
| – | `_subaddieaudioquick_entrypoint_2` | `actors::framework::kit::audio::play_one_shot` | services: `play_one_shot(&mut self, actor: ActorIndex, position: Option<&Vec3>, sound: SoundDesc)` (as `Area51GateServices`, `DumbwaiterServices`, `WallCrusherServices`, x4) |
| – | `_subaddiedialog_entrypoint_8` | `actors::framework::kit::talk::approach_by_form` | services: `approach_by_form( &mut self, actor: ActorIndex, point: &Vec3, rules: &ApproachRules, texts: &[FormDialog], ) -> Option<u32>` (as `IceCubeServices`, `SuperstashServices`, x2) |
| – | `_subaddiedialog_entrypoint_11` | `actors::framework::kit::talk::start_dialog` | services `start_dialog(&mut self, owner: Option<MarkerId>, dialog: u32, options: u32, camera_target: Option<&Vec3>, argument: i16) -> u32`: the rows pass no target (`None`) too, as L8's `ChuffyServices::start_dialog`; the port item `kit::talk::start_dialog` takes `&Vec3` (5c-5's M4: the first lander widens it to `Option<&Vec3>`; record M-5c4-4) |
| `place_shadow_at_bone` | `_chbadshad_entrypoint_2` | `actors::framework::shadow::place_shadow_at_bone` | services: `place_shadow_at_bone` (the port item's name) |
| – | `func_80108B04` | `actors::framework::spawn::defer_message` | services: `defer_message(&mut self, actor: ActorIndex, argument: u32)` (as `BillDrillServices`, `FlightPadServices`, `JiggyServices`, x5) |
| `main_player_attack_on` | `func_8008FCC8` | `actors::player::api::main_player::main_player_attack_on` | services: `PlayerWorld::main_player_attack_on(&mut self, target: Option<MarkerId>) -> AttackKind` |
| `main_player_push_out_of_cylinder` | `func_8008FB10` | `actors::player::api::main_player::main_player_push_out_of_cylinder` | services: `PlayerWorld::main_player_push_out_of_cylinder( &mut self, centre: &Vec3, top: f32, bottom: f32, radius: f32, ) -> bool` |
| `set_input_frozen` | `func_80090658` | `actors::player::api::main_player::set_input_frozen` | services: `PlayerWorld::set_input_frozen(&mut self, frozen: bool)` |
| – | `func_800F82D4` | `actors::player::lifecycle::Player::set_control_lock` | services: `PlayerWorld::set_control_lock(&mut self, player: PlayerSlot, lock: ControlLock)` |
| – | `func_800F54E4` | `actors::player::party::roster::Players::main` | services: `PartyWorld::main_player(&mut self) -> PlayerSlot` |
| – | `_plsu_entrypoint_3` | `actors::player::party::roster::Players::slot_standing_on` | services: `PartyWorld::player_standing_on(&mut self, marker: MarkerId) -> PlayerSlot` |
| – | `_capod_entrypoint_21` | `subsystems::camera::pod::main_enter_pod_with_fixed_camera` | services `main_enter_pod_with_fixed_camera` of the port item's signature (bound `PodWorld`; as 5c-11's Mr. Fit) |
| – | `_capod_entrypoint_13` | `subsystems::camera::pod::main_enter_pod_with_node_camera` | services `main_enter_pod_with_node_camera` of the port item's signature (bound `PodWorld`; as 5c-11's Mr. Fit) |
| – | `_capod_entrypoint_14` | `subsystems::camera::pod::main_release_pod` | services `main_release_pod` of the port item's signature (bound `PodWorld`; as 5c-11's Mr. Fit) |
| `main_release_pod` | `_capod_entrypoint_22` | `subsystems::camera::pod::main_release_pod` | services `main_release_pod` of the port item's signature (bound `PodWorld`; as 5c-11's Mr. Fit) |
| – | `_glcutDll_entrypoint_19` | `subsystems::cutscene::director::cutscene_runs` | services: `CutsceneWorld::cutscene_runs(&mut self, cutscene: i32) -> bool` |
| – | `_glcutDll_entrypoint_20` | `subsystems::cutscene::director::ending_cutscene_runs` | services: `CutsceneWorld::ending_cutscene_runs(&mut self) -> bool` |
| – | `_glcutDll_entrypoint_24` | `subsystems::cutscene::director::start_cutscene_keeping_music` | services: `CutsceneWorld::start_cutscene_keeping_music( &mut self, cutscene_map: crate::world::manager::MapId, return_map: Option<crate::world::manager::MapId>, cutscene: Option<i32>, )` |
| – | `_glcutDll_entrypoint_6` | `subsystems::cutscene::director::start_cutscene` | services: `CutsceneWorld::start_cutscene(&mut self, cutscene_map: crate::world::manager::MapId, cutscene: i32)` |
| `in_cutscene` | `func_800DB9B0` | `subsystems::cutscene::in_cutscene` | services: `CutsceneWorld::in_cutscene(&mut self) -> bool` |
| – | `func_800C0638` | `subsystems::dialog::Conversation::active` | services: `DialogWorld::dialog_active(&mut self) -> bool` |
| – | `func_800C064C` | `subsystems::dialog::Conversation::current` | services: `current` (the port item's name) |
| – | `_gcdialogcamera_entrypoint_3` | `subsystems::dialog::camera::set_shot_scaled` | services: `set_shot_scaled(&mut self, framing: &[f32; 4], scale: f32)` (as `IceCubeServices`, `SignpostServices`, `StopNSwopServices`, x3) |
| `close_dialog` | `func_800C067C` | `subsystems::dialog::end_dialog_if` | services: `end_dialog_if(&mut self, id: i32) -> bool` (as `MumboPadServices`) |
| – | `func_80105A5C` | `subsystems::paths::follower::at_path_end` | services: `at_path_end` (the port item's name) |
| – | `func_80105834` | `subsystems::paths::follower::follow_path` | services: `follow_path(&mut self, actor: ActorIndex)` (as `HoneyServices`, `JiggyServices`, x2) |
| `set_path_progress` | `func_8010573C` | `subsystems::paths::follower::place_and_orient` | services: `place_and_orient` (the port item's name) |
| – | `func_801056EC` | `subsystems::paths::follower::set_path_parameter` | services: `set_path_parameter` (the port item's name) |
| – | `func_80105A9C` | `subsystems::paths::follower::set_path_speed` | services: `set_path_speed` (the port item's name) |
| – | `func_800DA524` | `subsystems::progress::GameFlags::clear` | services: `ProgressWorld::clear_progress_flag(&mut self, flag: GameFlag)` |
| – | `func_800DA298` | `subsystems::progress::GameFlags::get` | services: `ProgressWorld::progress_flag(&mut self, flag: GameFlag) -> bool` |
| – | `func_800DA544` | `subsystems::progress::GameFlags::set` | services: `ProgressWorld::set_progress_flag(&mut self, flag: GameFlag)` |
| – | `func_800EA05C` | `world::manager::WorldManager::current_map` | services: `ManagerWorld::current_map(&mut self) -> MapId` |
| – | `_gclevel_entrypoint_3` | `world::manager::level::level_is_open` | services: `ManagerWorld::level_is_open(&mut self, level: crate::world::manager::LevelId) -> bool` |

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
| F2 | `func_80800070_chgobicommon`, `func_808000EC_chgobicommon`, `func_808001AC_chgobicommon` | `common::{spit_sounds, grunt_sounds, breath_sounds}` | ported | C2–C4 | preferred |
| F3 | `chgobihailfire_entrypoint_0`, `chgobihailfire_entrypoint_1` | `hailfire::{hailfire_info, spit_info}` | ported | C5 | fixed |
| F4 | `func_80800018_chgobihailfire` | `hailfire::first_update` | ported | C6 | fixed |
| F5 | `func_808000C8_chgobihailfire` | `hailfire::update` | ported | C7 | fixed |
| F6 | `func_8080032C_chgobihailfire` | `hailfire::on_message` | ported | C8 | fixed |
| F7 | `func_80800538_chgobihailfire` | `hailfire::cutscene_step(world, actor) -> i32` | ported | C9 | fixed |
| F8 | `chgobiwitchy_entrypoint_0` | `witchy::witchy_info` | ported | C5 | fixed |
| F9 | `func_8080000C_chgobiwitchy` | `witchy::update` | ported | C10 | fixed |
| F10 | `func_80800104_chgobiwitchy` | `witchy::on_message` | ported | C11 | fixed |
| F11 | `func_808001C8_chgobiwitchy`, `func_808001E8_chgobiwitchy` | `witchy::{on_remove, first_update}` | ported | C12 | fixed |
| F12 | `func_8080024C_chgobiwitchy` | `witchy::dialog_ended(world, actor, dialog: i32, answer: i32)` | ported | C13 | fixed |
| F13 | `func_808002DC_chgobiwitchy` | `witchy::idle` | ported | C14 | fixed |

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
