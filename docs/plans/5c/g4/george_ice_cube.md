# Plan: `actors::npc::george_ice_cube` (from `ch/mricecube.c`, decomp `dd255b2`)

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

> **Plan check 5c-4 (2026-12-22):** §2 names in full and the heading
> gives the TUs; §2.1 gives main's items of the calls (where a row's
> word differs, §2.1 wins); the rows' message names, flag views and
> callee words of the record's §4 now say main's. Message 0x0A to 0x439 and flag 0x31B are shared with 5d-3 U8's hot pool (PC-5c4-2, D-W5-95: the first lander adds them); services names as `IceCubeServices` where the callee is the same.
> Record `claude-workspace/wave5/coord/plancheck/PC_5c-4.md`.

Group conventions: `chuffy.md` §0 (5c-4). 8 functions; 298 lines.

## 1. Summary

George the ice cube in Hailfire Peaks (kind 0x3E7,
`chmricecube_entrypoint_0`): he talks on approach; shot (`SHOT`), he
slides away along his yaw, spins and falls off the edge; 8000 units
down the Lava Side cutscene (map 0x127, cutscene 0x49) starts, in which
he drops into the lava, steams, melts and sets flag 0x31B (the lava pool
cooled); he tells actor 0x439 (message 0x0A, 999). In the ending
cutscene he stands turned round in state 6.

## 2. Contract (ids C)

Local block (T1): the start point (words 0..2), the slide speed (3), the
steam timer (4), the fall speed (5), the spin speed (6). `kind_latch`
(§0.3) is "fall sound played", `kind_latch_2` the model part 3 (C5).

| Id | Original | Reads / writes | Calls, in order | Raw values | Domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|
| C1 | `chmricecube_entrypoint_0` | – | – | the descriptor (`george_info`): update C3, `follow_path`, draw C5, first update C2, message C4 | – | the registry's row | – |
| C2 | `func_8080000C_chmricecube` (first update) | local, target yaw, yaw | start := position; word 5 := 0; target yaw := yaw; `set_collidable(flag 0x1C9)` [`func_8010A5B0`]; `in_cutscene()` → yaw −= 180, `play_animation(6)`, return; flag 0x31B → `delete_actor(actor)` | – | – | – | – |
| C3 | `func_808000AC_chmricecube` (update) | state, local, position, yaw, timer, flags | 1: C6. 2: bit 19 := 1; C7; `is_stopped` → play 3. 4: stopped → bit 19 := 0, play 1. 5: dt := `frame_time()` [`func_800D8FF8`]; word 3 := `approach(word 3, 200, dt × 150)` [`func_800F15F8`, provisional]; `add_assign_xz_direction(position, target yaw, −(word 3 × dt))` [`func_800EF1B8`]; bit 19 := 1; word 6 := approach(word 6, 100, dt × 120); yaw += word 6 × dt; `distance_squared_xz(position, start)` [`func_800EFC7C`] > 160000 → latch clear → `play_one_shot(actor, position, fall sound)` [`_subaddieaudioquick_entrypoint_2`], latch := 1; word 5 += dt × 800; y −= dt × word 5; y < start.y − 8000 → `main_release_pod()`, `start_cutscene(0x127, 0x49)` [`_glcutDll_entrypoint_6`]; else `update_loop_sound(actor, position, 1, slide sound)` [`_subaddieaudioloop_entrypoint_4`]. 8: dt; word 6 toward 100 (dt × 120); word 5 += dt × 800; y −= dt × word 5; yaw += word 6 × dt; y < 600 → y := 600, `play_sound_script(position, sizzle)` [`func_800C4AF0`], play 9, timer 4, `send_to_actor_id(0x439, 0x0A, 999)` [`func_80101180`]. 9: done := `step_timer(timer)`; dt; y := `remap(timer, 0, 4, 400, 600)` [`func_800F12D4`]; `set_scale(remap(…, 0.5, 1))`; `kit::fade::set_alpha(actor, remap(…, 0, 255) as i32)` [`_subaddiefade_entrypoint_1`]; timer > 1 → word 6 toward 0 (dt × 40), C8; yaw += word 6 × dt; done → set flag 0x31B, `end_cutscene()` [`_glcutDll_entrypoint_17`]. 6: C7; bit 19 := 1; stopped → play 7 | the alpha truncated to `i32` | states 1, 2, 4..6, 8, 9; 3, 7, other (nothing) | – | – |
| C4 | `func_8080050C_chmricecube` (message hook) | state | `DIALOG_ENDED`: `role_of_dialog(actor, text, texts, 5)` [`_subaddiedialog_entrypoint_9`, 5c-5] = 1 → `set_collidable(true)`; state 2 or 3 → play 4; 1. `SHOT` (the argument is the shooter's marker): `clear_prop_flag`; p := position + 300 along yaw (`add_assign_xz_direction`); `throw_from(player_of_marker(shooter), p)` [`func_800F77E8`; the view Q-5c4-3]; `start_node_camera(marker, 0, 0, 0x831)`; play 5; `reset_activity_radius(actor, true)`; `set_collidable(false)`; `start_track(14)` [`func_800FC660`, provisional]; 1. `MAP_LOADED`: `current_map()` [`func_800EA05C`] = 0x127 and `cutscene_runs(0x49)` → `start_dialog(marker, 0x13CC, 4, None, 0xA9)`, play 8, enable(true), word 6 := 100, word 5 := 1200, `start_node_camera(marker, 0, 0x13, 0x2831)`, 1; else 0. `DIALOG_AIM_YOURSELF`: `set_shot_scaled(framing, scale)`; 1. `ACTIVATED`: map 0x127 and cutscene 0x49 not running → `delete_actor(actor)`; 1. Others 0 | the text as the argument's low-address half | each message | – | – |
| C5 | `func_80800734_chmricecube` (draw) | – | `set_part_selector(3, kind_latch_2)` [`func_800DF744`]; `standard_draw(actor, argument)` [`func_80101870`] | – | – | – | – |
| C6 | `func_80800778_chmricecube` (approach) | – | `approach_by_form(actor, position, rules, texts, 5)` [`_subaddiedialog_entrypoint_8`, 5c-5] | K&R: the actor as a word; declared `int`, returns nothing (no caller reads it) | – | – | the returned register |
| C7 | `func_80800850_chmricecube` (timed sound) | – | `play_one_shot_at(actor, position, sound, 0.1)` [`_subaddieaudioquick_entrypoint_3`] | K&R: 0.1 as bits (§0.2); no return value | – | – | the returned register |
| C8 | `func_808007B0_chmricecube` (steam) | word 4 | `step_timer_or_expire(word 4)` → low := position at y 200, high := position at y 600; `create_from_script(high, Some(low), scale, 5, steam script)` [`func_800BBCB8`]; word 4 := `random_float(0.1, 0.15)` | – | – | `random_float` | – |

G rows: none.

Exceptions: none to O6/O7. O9: no stop points.

### 2.1 Main items of the calls (plan check 5c-4, 2026-12-22)

Reach by rule 19a (as 5c-11's §2.1): **direct** for pure functions,
`Actor`/`Framework` methods and items bound by `ActorWorld`; else a
method of `GeorgeServices` with the name and signature given
(a world trait's name first, then a content precedent's, else the port
item's). The first column is the rows' word where a row names the
callee next to its original (–: the rows name it otherwise); where a
row's word differs, §2.1 wins. George follows main's `interactables::ice_cube` (Mildred, 5a-3) in pattern only, no shared code: where both call the same original, the services method keeps `IceCubeServices`' name and signature (`approach_by_form`, `role_of_dialog`, `play_one_shot_at`, `set_shot_scaled`, `is_stopped`, `nearest_prop_with_ids_nearby`).

| Plan word (rows) | Original | Main item | Reach |
|---|---|---|---|
| `approach` | `func_800F15F8` | `bt_core::math::scalar::approach` | direct |
| – | `func_800F12D4` | `bt_core::math::scalar::remap_cosine_eased` | direct |
| `add_assign_xz_direction` | `func_800EF1B8` | `bt_core::math::vec3::add_assign_xz_direction` | direct |
| – | `func_800EE7F8` | `bt_core::math::vec3::copy` | direct |
| `distance_squared_xz` | `func_800EFC7C` | `bt_core::math::vec3::distance_squared_xz` | direct |
| – | `func_80102FDC` | `actors::framework::body::Actor::set_scale` | direct (through `ActorWorld`) |
| – | `_subaddiefade_entrypoint_1` | `actors::framework::kit::fade::Actor::set_alpha_and_stop_fade` | direct (through `ActorWorld`) |
| – | `_subaddieDll_entrypoint_4` | `actors::framework::kit::util::reset_activity_radius` | direct; a services method `reset_activity_radius(&mut self, actor: ActorIndex, everywhere: bool)` where the case cannot hold the kind's descriptor (D-W5-52, 5a `jinjo`, `bubble_elevator`) |
| – | `func_800FFAB0` | `actors::framework::manager::Framework::mark_for_deletion` | direct (through `ActorWorld`) |
| – | `func_8010A624` | `actors::framework::markers::clear_prop_flag` | direct |
| `set_collidable` | `func_8010A5B0` | `actors::framework::markers::set_collidable` | direct |
| – | `func_8010A590` | `actors::framework::markers::set_collidable` | direct |
| – | `func_8010A570` | `actors::framework::markers::set_collidable` | direct |
| `send_to_actor_id` | `func_80101180` | `actors::framework::messages::send_to_actor_id` | direct |
| – | `func_800FC660` | `bt_audio::music::tracks::Music::start_track_at` | services: `MusicWorld::start_track(&mut self, track: i32)` |
| – | `func_800C4AF0` | `bt_audio::sfx::script::SoundSources::play_script` | services: `SoundWorld::play_sound_script(&mut self, position: Option<&Vec3>, script: Option<SoundScriptRef>)` |
| – | `func_800DC178` | `bt_core::math::rng::Rng::next_float_in` | services: `next_float_in(&mut self, low: f32, high: f32) -> f32` (as `BatteryServices`, `BreakServices`, `FireTorchServices`, x5) |
| `frame_time` | `func_800D8FF8` | `bt_core::time::FrameTime::delta` | services `frame_delta(&mut self) -> f32` (content ×8; `DialogCameraWorld::frame_delta`) |
| – | `func_800D90A4` | `bt_core::time::FrameTime::step_timer_or_expire` | services: `step_timer_or_expire(&mut self, timer: &mut f32) -> bool` (as `BillDrillServices`, `CrashMatServices`, `FootwearServices`, x5) |
| – | `func_800D9078` | `bt_core::time::FrameTime::step_timer` | services: `step_timer(&mut self, timer: &mut f32) -> bool` (as `BeehiveServices`, `BillDrillServices`, `DumbwaiterServices`, x8) |
| – | `func_80101DDC` | `actors::framework::animation::playback::is_stopped` | services: `is_stopped(&mut self, actor: ActorIndex) -> bool` (as `IceCubeServices`, `SwitchServices`, `TntServices`, x3) |
| – | `func_80102424` | `actors::framework::animation::playback::play_animation` | services: `play_animation(&mut self, actor: ActorIndex, index: AnimationIndex)` (as `BatteryServices`, `BeehiveServices`, `CannonServices`, x10) |
| `play_one_shot_at` | `_subaddieaudioquick_entrypoint_3` | `actors::framework::kit::audio::play_one_shot_at` | services: `play_one_shot_at( &mut self, actor: ActorIndex, position: Option<&Vec3>, sound: SoundDesc, time: f32, ) -> bool` (as `BatteryServices`, `FootwearServices`, x2) |
| `play_one_shot` | `_subaddieaudioquick_entrypoint_2` | `actors::framework::kit::audio::play_one_shot` | services: `play_one_shot(&mut self, actor: ActorIndex, position: Option<&Vec3>, sound: SoundDesc)` (as `Area51GateServices`, `DumbwaiterServices`, `WallCrusherServices`, x4) |
| `update_loop_sound` | `_subaddieaudioloop_entrypoint_4` | `actors::framework::kit::audio::update_loop_sound` | services: `update_loop_sound( &mut self, actor: ActorIndex, position: &Vec3, enable: bool, sound: SoundDesc, ) -> bool` (as `BatteryServices`, `DumbwaiterServices`, `SpellServices`, x3) |
| `approach_by_form` | `_subaddiedialog_entrypoint_8` | `actors::framework::kit::talk::approach_by_form` | services: `approach_by_form( &mut self, actor: ActorIndex, point: &Vec3, rules: &ApproachRules, texts: &[FormDialog], ) -> Option<u32>` (as `IceCubeServices`, `SuperstashServices`, x2) |
| `role_of_dialog` | `_subaddiedialog_entrypoint_9` | `actors::framework::kit::talk::role_of_dialog` | services: `role_of_dialog( &mut self, actor: ActorIndex, dialog: i32, texts: &[FormDialog], ) -> DialogRole` (as `IceCubeServices`) |
| – | `_subaddiedialog_entrypoint_11` | `actors::framework::kit::talk::start_dialog` | services `start_dialog(&mut self, owner: Option<MarkerId>, dialog: u32, options: u32, camera_target: Option<&Vec3>, argument: i16) -> u32`: the rows pass no target (`None`) too, as L8's `ChuffyServices::start_dialog`; the port item `kit::talk::start_dialog` takes `&Vec3` (5c-5's M4: the first lander widens it to `Option<&Vec3>`; record M-5c4-4) |
| `standard_draw` | `func_80101870` | `actors::framework::model_draw::set_standard_draw` | services: `standard_draw(&mut self, actor: ActorIndex, list: &mut DisplayList)` (as `CannonServices`, `DumbwaiterServices`, `MovePadsServices`, x8) |
| – | `func_800F77E8` | `actors::player::state_machine::requests::throw_from` | services: `throw_from( &mut self, player: PlayerSlot, point: &Vec3, speed: f32, fall: f32, hard: bool, ) -> bool` (as `BillDrillServices`) |
| – | `_capod_entrypoint_13` | `subsystems::camera::pod::main_enter_pod_with_node_camera` | services `main_enter_pod_with_node_camera` of the port item's signature (bound `PodWorld`; as 5c-11's Mr. Fit) |
| – | `_capod_entrypoint_14` | `subsystems::camera::pod::main_release_pod` | services `main_release_pod` of the port item's signature (bound `PodWorld`; as 5c-11's Mr. Fit) |
| – | `_glcutDll_entrypoint_19` | `subsystems::cutscene::director::cutscene_runs` | services: `CutsceneWorld::cutscene_runs(&mut self, cutscene: i32) -> bool` |
| – | `_glcutDll_entrypoint_17` | `subsystems::cutscene::director::end_cutscene` | services: `CutsceneWorld::end_cutscene(&mut self)` |
| – | `_glcutDll_entrypoint_20` | `subsystems::cutscene::director::ending_cutscene_runs` | services: `CutsceneWorld::ending_cutscene_runs(&mut self) -> bool` |
| – | `_glcutDll_entrypoint_6` | `subsystems::cutscene::director::start_cutscene` | services: `CutsceneWorld::start_cutscene(&mut self, cutscene_map: crate::world::manager::MapId, cutscene: i32)` |
| – | `_gcdialogcamera_entrypoint_3` | `subsystems::dialog::camera::set_shot_scaled` | services: `set_shot_scaled(&mut self, framing: &[f32; 4], scale: f32)` (as `IceCubeServices`, `SignpostServices`, `StopNSwopServices`, x3) |
| – | `func_800DA298` | `subsystems::progress::GameFlags::get` | services: `ProgressWorld::progress_flag(&mut self, flag: GameFlag) -> bool` |
| – | `func_800DA544` | `subsystems::progress::GameFlags::set` | services: `ProgressWorld::set_progress_flag(&mut self, flag: GameFlag)` |
| `current_map` | `func_800EA05C` | `world::manager::WorldManager::current_map` | services: `ManagerWorld::current_map(&mut self) -> MapId` |
| `set_part_selector` | `func_800DF744` | `bt_render::model::settings::DrawSettings::set_part_selector` | services: `set_part_selector(&mut self, part: i32, value: i32)` (as `BobPanelServices`, `BreakServices`, `HoneyServices`, x6) |
| – | `func_800BBCB8` | `bt_render::particles::script::create_from_script` | services: `create_from_script( &mut self, position: &Vec3, point: Option<&Vec3>, scale: f32, count: i32, script: ParticleScriptRef, )` (as `BreakServices`, `LinkGrillsServices`, `WashingMachineSwitchServices`, x4) |

## 3. State (ids T)

- **T2 `GeorgeData`** (ROM): the animation table, the approach rules and
  texts (5c-5's `ApproachRules`, `FormDialog`), the framing, the three
  sound records (fall, slide, the timed one) and the sizzle script, the
  steam script.

## 4. Types (ids T)

```rust
/// T1. The local block.
pub struct GeorgeLocal { pub start: Vec3, pub slide_speed: f32, pub steam_timer: f32,
    pub fall_speed: f32, pub spin_speed: f32 }
pub mod states { /* IDLE 1, TALKING 2, AFTER_TALK 3, CALMING 4, SLIDING 5,
    ENDING 6, ENDING_DONE 7, FALLING 8, MELTING 9 */ }
pub const LAVA_SIDE_MAP: u16 = 0x127; pub const LAVA_CUTSCENE: i32 = 0x49;
```

## 5. Functions (ids F)

| Id | Original | Rust item | Kind | Row | |
|---|---|---|---|---|---|
| F1 | `chmricecube_entrypoint_0` | `george_entry`, `george_info` | ported | C1 | fixed |
| F2 | `func_8080000C_chmricecube` | `first_update` | ported | C2 | fixed |
| F3 | `func_808000AC_chmricecube` | `update` | ported | C3 | fixed |
| F4 | `func_8080050C_chmricecube` | `on_message` | ported | C4 | fixed |
| F5 | `func_80800734_chmricecube` | `draw` | ported | C5 | fixed |
| F6 | `func_80800778_chmricecube` | `approach` | ported | C6 | fixed |
| F7 | `func_808007B0_chmricecube` | `steam` | ported | C8 | fixed |
| F8 | `func_80800850_chmricecube` | `timed_sound` | ported | C7 | fixed |

8 originals, all ported. Bundle `GeorgeWorld`: ActorWorld, ContentWorld,
ProgressWorld, CutsceneWorld, PlayerWorld, TalkWorld, ApproachWorld,
PodWorld, DialogCameraWorld, SpatialWorld, SoundWorld, MusicWorld,
RenderWorld, FrameworkWorld, EngineWorld.

## 6. The cut

`george_ice_cube.rs` (module by the character; the TU is
`mricecube.c`).

## 7. Idioms

- C4's `SHOT` argument as the shooter's `MarkerId` (the message's
  argument type, 4a g3).
- `kind_latch_2` read by the draw as the model part (no own field).

## 8. Names (ids N)

N1 flags 0x1C9 (collidable at spawn), 0x31B (melted). N2 text 0x13CC,
voice 0xA9. N3 map 0x127, cutscene 0x49; pod flags 0x831, 0x2831, node
0x13. N4 the receiver 0x439 and its message 0x0A: 5d-3 U8's hot pool (`world::environments::hailfire_peaks::hot_pool`), whose plan names 0x0A `messages::CHANGE`; flag 0x31B is the pool's "cooled" too (plan check 5c-4, PC-5c4-2).
N5 music 14.

## 9. For the specification and the adapter

- C3: the slide and fall integration order (frame time read once per
  state per frame).
- C4: the shooter's player (Q-5c4-3's view).

## 10. Considered and rejected

- Merging C6 and C7 into the update: separate originals.

## 11. Open questions

None of its own; Q-5c4-3 (the marker's player view) applies.

- **PC-5c4-2** (plan check 5c-4, 2026-12-22; against 5d-3 U8
  `hot_pool.md`): George sends message 0x0A with 999 to actor 0x439 and
  sets flag 0x31B. Actor 0x439 is 5d-3 U8's hot pool
  (`world::environments::hailfire_peaks::hot_pool`), whose plan names
  0x0A `messages::CHANGE` (`ufo_interior.md` §0) and reads 0x31B as the
  pool's "cooled" (gameflags.h: the HFP water cooled). Recommended:
  George sends `hot_pool::messages::CHANGE` to the pool's `ActorId`
  constant (5-0 §4.3, `bt_game_content::actor_ids`); 0x31B becomes one
  `GameFlag` constant beside the type (T8), used by both. The first of
  the two units that lands adds the stub module with the constant and
  the flag constant (D-W5-78).
  **Answered (provisional, D-W5-95, 2026-12-22):** as recommended: George sends `hot_pool::messages::CHANGE`
  to the pool's `ActorId` constant; 0x31B is one `GameFlag` constant; whichever of
  George and 5d-3 U8 lands first adds the stub module and both constants (D-W5-78).
