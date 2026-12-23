# Plan: `actors::npc::dippy` (from `ch/dippy.c`, decomp `dd255b2`)

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

> **Plan check 5c-4 (2026-12-22):** §2 names in full and the heading
> gives the TUs; §2.1 gives main's items of the calls (where a row's
> word differs, §2.1 wins); the rows' message names, flag views and
> callee words of the record's §4 now say main's. The territory volume's raw 1 is `set_territory_volume(0)` (main stores v + 1).
> Record `claude-workspace/wave5/coord/plancheck/PC_5c-4.md`.

Group conventions: `chuffy.md` §0 (5c-4). 13 functions of 20 (the
pool's seven, `chdippy_entrypoint_1`, `_2`, `_3`, `80800D84`, `80800D9C`,
`80801110`, `80801200`, are 5d-4's); 450 lines.

## 1. Summary

Dippy the thirsty Diplodocus in Terrydactyland (kind 0x42D,
`chdippy_entrypoint_0`): he talks when the player comes close in the
right form, asks for water (flag 0x328 after the first talk), drinks
once the pool is filled (flag 0x327; cutscene 0x36 is 5d-4's pool), sprays
water and gives the jiggy (0x2A). In the credits (shot 0x61) he only
drinks. His shots use the pod's node camera directly (no phase; §0.5).

**Shared TU** (5-0 §7.2): `dippy.c` also holds 5d-4's pool. Two
particle scripts are used by both parts (the splash, the falling water;
both in 5d-4's `DippyPoolData`, D-W5-103) and the spray's particles end in the pool's `chdippy_entrypoint_2`
(a callback, R-hook): **Q-5c4-6**.

## 2. Contract (ids C)

No local or data block (the descriptor gives none). The state is the
territory word's bits 15..10 (§0.3).

| Id | Original | Reads / writes | Calls, in order | Raw values | Domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|
| C1 | `chdippy_entrypoint_0` | – | – | the descriptor (`dippy_info`) | – | the registry's row | – |
| C2 | `func_80800018_chdippy` (first update) | territory word | credits := `in_cutscene()` [`_glcutDll_entrypoint_20`] and `parade_camera_node()` [`_chcredits_entrypoint_1`, 4d L2 C122] = 0x61; `prop_position_by_id_float(0x3AD, &mut point)` [`_gccubesearch_entrypoint_3`, 4b g1]; `territory_group` := `territory_group_at(point)` + 1; the volume view (bits 9..4, Q-5c4-3) := 1; flag 0x327 → set 0x328; C7(14 if credits else 1) | the group + 1 truncated to 7 bits | – | – | – |
| C3 | `func_808000D8_chdippy` (update) | state | 1: C6. 3: `has_passed(0.6)` → `show_intro_text(0x18B9, 0xE, 1, 0)` [`_chintrotext_entrypoint_1`, 4d L4]; C8; `is_stopped` → `start_dialog(marker, 0x17E9, 6, position, 0xAC)`, C7(5). 4: C9; stopped → 0x327 → C7(10); else `start_dialog(0x17EA, 7)`, C7(5). 6, 9, 13: stopped → C13, C7(1). 7: C10; stopped → `start_dialog(0x17EB, 6)`, C7(8). 10: C11; stopped → `start_dialog(0x17EC, 6)`, C7(8). 11: stopped → `start_dialog(0x17ED, 7)`, C7(12). 14: C10; stopped → C7(15) | – | states 1, 3, 4, 6, 7, 9..11, 13, 14, other (nothing) | – | – |
| C4 | `func_80800374_chdippy` (message hook) | – | `DIALOG_ENDED`: C5(the text half), 1. `SHOT_END`: 0x47 → C7(7), 4; 0x37 → C13, `cutscene_runs(0x36)` [`_glcutDll_entrypoint_19`] → `end_cutscene()` [`_glcutDll_entrypoint_17`, 4d L2 C21], 4; other shots 3. `ACTIVATED`: cutscene 0x36 runs → `reset_activity_radius(actor, true)` [`_subaddieDll_entrypoint_4`], C7(2), C12(0x47, 0x2030); 1. Others 0 | the text as the argument's high half | each message | – | – |
| C5 | `func_8080047C_chdippy` (dialog ended) | – | text − 0x17E9: 0, 1 → C7(6); 2 → C7(10); 3 → `collect_jiggy(0x2A, 1, 0)` [`func_800D0C78`, 5a-5], C7(9); 4 → C7(13); else nothing | K&R: the actor as a word, the text unsigned; no return value (the caller ignores it) | 0..4, other | – | the returned register |
| C6 | `func_80800530_chdippy` (talk check) | – | player := `main_player`; `func_8010D23C()` (4a g3 `player_sense` C2, provisional `player_free`) and `is_stable(player)` and `has_transformation_in(player, 0x601)` and `func_8010C500(actor)` (4a g3, provisional `player_near`): not 0x328 → C7(3); else `button_pressed(0, 1)` [`func_80016B30`] = 1 and `can_talk_on_button(player, −1, 0)`: `player_position(&mut p)`; not `is_angle_within(yaw_of(player), yaw_from_to(p, position), 60)` [`func_800F20BC`, `func_800F1DF4`] → `cancel_talk(player)`; else C7(11 if 0x327 else 4) | – | – | – | – |
| C7 | `func_80800654_chdippy` (set state) | state, `visible` | `drawn_point_or_position(marker, 5, &mut p)` [`_subaddieskeleton_entrypoint_3`; a fourth argument the callee does not read]; `play_animation(state)`; `visible := true`; 1, 2 → false; 3: set 0x328, C12(0x29, 0x30); 4, 7, 11: C12(0x2E, 0x30); 5, 8, 12: C12(0x31, 0x30); 6: C12(0x37, 0x30), `play_one_shot(actor, p, sound)` [`_subaddieaudioquick_entrypoint_2`]; 9, 13: C12(0x37, 0x30); 10: C12(0x34, 0x30) | – | states 1..15 | – | – |
| C8 | `func_80800800_chdippy` (drink sounds) | – | t := `timer`; frame := `frame_counter()`; `drawn_point_or_position(5)`; `play_quick_at_times(sound, times)` [`_4`] twice and `play_one_shot_at(sound, time)` [`_3`] three times (0.43, 0.9, 0.61) in the C's order; 0.61 < t < 0.66 and an even frame and `drawn_point(marker, 4, &mut p)` [`_subaddieskeleton_entrypoint_2`] → `create_from_script(p, None, 1.0, 1, drip script)` [`func_800BBCB8`] | – | – | – | – |
| C9 | `func_80800948_chdippy` (gulp) | – | `drawn_point_or_position(5)`; `play_one_shot_at(gulp, 0.4)` | declared `int`, returns nothing (no caller reads it) | – | – | – |
| C10 | `func_80800990_chdippy` (loud gulp) | – | `drawn_point_or_position(5)`; `play_one_shot_at(sound, 0.15)` | the sound record is typed as floats in the C (the bits are the record) | – | – | – |
| C11 | `func_808009D8_chdippy` (spray) | – | t := `timer`; `drawn_point_or_position(5)`; two `play_quick_at_times`; mouth := `drawn_point(4)`: drawn and mouth.y < 1500 → bones 5 and 7 at y 1500: `create_from_script(…, 1.5, 1, DippyPoolData.splash)` each. t > 0.3 and `drawn_this_frame` and mouth.y > 1500 [G1] → pair := `random_int(0, 3)`; bones 5..8; emitter := `new_emitter(1)`; `set_velocity_cone(emitter, −45, yaw − 25, 25, −25, yaw + 25, 75)`; `set_flags(0x1200)`; `emitter_preset(emitter, mouth, None, 1.0, DippyPoolData.falling_water)`; `func_800BA4D0(emitter, 1500)` (provisional `set_limit`); `func_800BA544(emitter, pool::particle_landed)` (provisional `on_particle_end`; the callback is 5d-4's, Q-5c4-6); `spawn_in_box(emitter, bone a, bone b, 1)` [`func_800BA1D0`] | the yaws truncated to `i16` and `i32` | the pair rows 0..3 | `random_int` | – |
| C12 | `func_80800CBC_chdippy` (start shot) | `kind_latch` | latch → `main_release_pod()`, flags \| 0x2000; `cutscene_runs(0x36)` → flags \| 0x800; `start_node_camera(marker, 0, shot, flags)`; latch := true | – | – | – | – |
| C13 | `func_80800D44_chdippy` (end shot) | `kind_latch` | latch → `main_release_pod(actor)` (an argument the callee does not read), latch := false (the byte's bit 4) | – | – | – | – |

G rows: **G1** C11 the mouth's point is read when `drawn_point`
gave none (the C reads an unset local): "dippy: spray without a mouth
point".

Exceptions: none to O6/O7. O9: no stop points.

### 2.1 Main items of the calls (plan check 5c-4, 2026-12-22)

Reach by rule 19a (as 5c-11's §2.1): **direct** for pure functions,
`Actor`/`Framework` methods and items bound by `ActorWorld`; else a
method of `DippyServices` with the name and signature given
(a world trait's name first, then a content precedent's, else the port
item's). The first column is the rows' word where a row names the
callee next to its original (–: the rows name it otherwise); where a
row's word differs, §2.1 wins. `_chdippy_entrypoint_2` is 5d-4's pool callback, not on main (D12); Dippy lands after 5d-4's pool (D-W5-95).

| Plan word (rows) | Original | Main item | Reach |
|---|---|---|---|
| – | `func_800F20BC` | `bt_core::math::angle::is_angle_within` | direct |
| – | `func_800F1DF4` | `bt_core::math::angle::yaw_between_points` | direct |
| `reset_activity_radius` | `_subaddieDll_entrypoint_4` | `actors::framework::kit::util::reset_activity_radius` | direct; a services method `reset_activity_radius(&mut self, actor: ActorIndex, everywhere: bool)` where the case cannot hold the kind's descriptor (D-W5-52, 5a `jinjo`, `bubble_elevator`) |
| – | `func_8010D254` | `actors::framework::player_sense::PlayerSense::position` | direct (through `ActorWorld`) |
| – | `func_8010D23C` | `actors::framework::player_sense::PlayerSense::present` | direct (through `ActorWorld`) |
| – | `_chdippy_entrypoint_2` | (none on main) | missing |
| – | `func_800DC128` | `bt_core::math::rng::Rng::next_int_in` | services: `next_int_in(&mut self, low: i32, high: i32) -> i32` (as `BatteryServices`, `BillDrillServices`, `HoneyServices`, x4) |
| – | `func_8001211C` | `bt_core::time::FrameCounter::frames` | services: `EngineWorld::frame_counter(&self) -> &FrameCounter` |
| – | `func_80101E14` | `actors::framework::animation::playback::has_passed` | services: `has_passed(&mut self, actor: ActorIndex, time: f32) -> bool` (as `BeehiveServices`, `SwitchServices`, `WarpSiloServices`, x3) |
| – | `func_80101DDC` | `actors::framework::animation::playback::is_stopped` | services: `is_stopped(&mut self, actor: ActorIndex) -> bool` (as `IceCubeServices`, `SwitchServices`, `TntServices`, x3) |
| – | `func_80102424` | `actors::framework::animation::playback::play_animation` | services: `play_animation(&mut self, actor: ActorIndex, index: AnimationIndex)` (as `BatteryServices`, `BeehiveServices`, `CannonServices`, x10) |
| – | `func_80101F24` | `actors::framework::animation::playback::timer` | services: `animation_timer(&mut self, actor: ActorIndex) -> f32` (as `BatteryServices`, `BeehiveServices`, `CannonServices`, x5) |
| – | `_subaddieaudioquick_entrypoint_4` | `actors::framework::kit::audio::play_one_shot_at_any` | services: `play_one_shot_at_any( &mut self, actor: ActorIndex, position: Option<&Vec3>, sound: SoundDesc, times: &[f32], ) -> bool` (as `FootwearServices`) |
| – | `_subaddieaudioquick_entrypoint_3` | `actors::framework::kit::audio::play_one_shot_at` | services: `play_one_shot_at( &mut self, actor: ActorIndex, position: Option<&Vec3>, sound: SoundDesc, time: f32, ) -> bool` (as `BatteryServices`, `FootwearServices`, x2) |
| `play_one_shot` | `_subaddieaudioquick_entrypoint_2` | `actors::framework::kit::audio::play_one_shot` | services: `play_one_shot(&mut self, actor: ActorIndex, position: Option<&Vec3>, sound: SoundDesc)` (as `Area51GateServices`, `DumbwaiterServices`, `WallCrusherServices`, x4) |
| `drawn_point_or_position` | `_subaddieskeleton_entrypoint_3` | `actors::framework::kit::skeleton::drawn_point_or_position` | services: `drawn_point_or_position` (the port item's name) |
| – | `_subaddieskeleton_entrypoint_2` | `actors::framework::kit::skeleton::drawn_point` | services: `drawn_point(&mut self, actor: ActorIndex, point: i32) -> Option<Vec3>` (as `BatteryServices`) |
| – | `_subaddiedialog_entrypoint_11` | `actors::framework::kit::talk::start_dialog` | services: `start_dialog( &mut self, owner: Option<MarkerId>, dialog: u32, options: u32, camera_target: &Vec3, argument: i16, ) -> u32` (as `BatteryDoorServices`, `BubbleElevatorServices`, `JiggyServices`, x9) |
| – | `func_8010C500` | `actors::framework::player_sense::player_in_territory` | services: `player_in_territory(&mut self, actor: ActorIndex) -> bool` (as `BatteryServices`, `BeehiveServices`, `BubbleElevatorServices`, x6) |
| – | `func_800F5FE0` | `actors::player::api::actions::cancel_talk` | services: `PlayerWorld::cancel_talk(&mut self, player: PlayerSlot) -> bool` |
| – | `func_800F64A4` | `actors::player::api::queries::has_transformation_in` | services: `PlayerWorld::has_transformation_in( &mut self, player: PlayerSlot, transformations: TransformationMask, ) -> bool` |
| – | `func_800F6C5C` | `actors::player::input::conditions::Player::is_stable` | services: `PlayerWorld::is_stable(&mut self, player: PlayerSlot) -> bool` |
| – | `func_800F4BB8` | `actors::player::lifecycle::queries::can_talk_on_button` | services: `PlayerWorld::can_talk_on_button( &mut self, player: PlayerSlot, transformations: TransformationMask, classes: u32, ) -> bool` |
| – | `func_800F5F24` | `actors::player::movement::yaw::Yaw::get` | services: `PlayerWorld::yaw_of(&mut self, player: PlayerSlot) -> f32` |
| – | `func_800F54E4` | `actors::player::party::roster::Players::main` | services: `PartyWorld::main_player(&mut self) -> PlayerSlot` |
| `collect_jiggy` | `func_800D0C78` | `collectibles::registry::collect_jiggy` | services: `CollectiblesWorld::collect_jiggy(&mut self, jiggy: CollectibleRef, silent: bool)` |
| – | `_capod_entrypoint_13` | `subsystems::camera::pod::main_enter_pod_with_node_camera` | services `main_enter_pod_with_node_camera` of the port item's signature (bound `PodWorld`; as 5c-11's Mr. Fit) |
| – | `_capod_entrypoint_14` | `subsystems::camera::pod::main_release_pod` | services `main_release_pod` of the port item's signature (bound `PodWorld`; as 5c-11's Mr. Fit) |
| `parade_camera_node` | `_chcredits_entrypoint_1` | `subsystems::cutscene::credits::parade_camera_node` | services: `parade_camera_node` (the port item's name) |
| `cutscene_runs` | `_glcutDll_entrypoint_19` | `subsystems::cutscene::director::cutscene_runs` | services: `CutsceneWorld::cutscene_runs(&mut self, cutscene: i32) -> bool` |
| `end_cutscene` | `_glcutDll_entrypoint_17` | `subsystems::cutscene::director::end_cutscene` | services: `CutsceneWorld::end_cutscene(&mut self)` |
| `in_cutscene` | `_glcutDll_entrypoint_20` | `subsystems::cutscene::director::ending_cutscene_runs` | services: `CutsceneWorld::ending_cutscene_runs(&mut self) -> bool` |
| – | `func_800DA298` | `subsystems::progress::GameFlags::get` | services: `ProgressWorld::progress_flag(&mut self, flag: GameFlag) -> bool` |
| – | `func_800DA544` | `subsystems::progress::GameFlags::set` | services: `ProgressWorld::set_progress_flag(&mut self, flag: GameFlag)` |
| `show_intro_text` | `_chintrotext_entrypoint_1` | `subsystems::ui::intro_text::show_intro_text` | services: `UiWorld::show_intro_text( &mut self, strings: u16, index: i16, timing: u8, placement: crate::subsystems::ui::intro_text::IntroPlacement, )` |
| `prop_position_by_id_float` | `_gccubesearch_entrypoint_3` | `world::spatial::prop_search::prop_position_by_id_float` | services: `prop_position_by_id_float` (the port item's name) |
| – | `func_800CBC3C` | `world::spatial::zones::ZoneBounds::territory_group_at` | services: `ZoneWorld::territory_group_at(&mut self, position: &Vec3) -> i32` |
| `button_pressed` | `func_80016B30` | `bt_input::controller::InputState::hold_frames` | services: `hold_frames(&mut self, pad: usize, button: Button) -> i32` (as `WarpPadServices`) |
| – | `func_800BA1D0` | `bt_render::particles::emitter::Emitter::spawn_in_box` | services: `spawn_in_box` (the port item's name) |
| – | `func_800BA5A8` | `bt_render::particles::emitter::EmitterSettings::set_flags` | services: `set_flags` (the port item's name) |
| – | `func_800BA544` | `bt_render::particles::emitter::EmitterSettings::set_last_bounce_callback` | services: `set_last_bounce_callback` (the port item's name) |
| – | `func_800BA4D0` | `bt_render::particles::emitter::EmitterSettings::set_min_y` | services: `set_min_y` (the port item's name) |
| – | `func_800BA994` | `bt_render::particles::emitter::EmitterSettings::set_velocity_cone` | services: `set_velocity_cone` (the port item's name) |
| – | `func_800B53A4` | `bt_render::particles::manager::EmitterManager::add` | services: `add_emitter(&mut self, capacity: i32) -> EmitterId` (as `BreakServices`) |
| `create_from_script` | `func_800BBCB8` | `bt_render::particles::script::create_from_script` | services: `create_from_script( &mut self, position: &Vec3, point: Option<&Vec3>, scale: f32, count: i32, script: ParticleScriptRef, )` (as `BreakServices`, `LinkGrillsServices`, `WashingMachineSwitchServices`, x4) |
| – | `func_800BABB8` | `bt_render::particles::script::run_script` | services: `run_particle_script( &mut self, emitter: EmitterId, position: Option<&Vec3>, point: Option<&Vec3>, scale: f32, script: ParticleScriptRef, ) -> EmitterId` (as `BreakServices`, `JiggyServices`, `PerspexBoxServices`, x4) |

## 3. State (ids T)

- **T1 `DippyData`** (ROM): the animation table, the sound records (nine)
  and their time lists (four), the drip script, the bone pairs (four rows),
  the framing none. The splash and falling-water scripts are **not** here:
  they lie in 5d-4's `dippy_pool::DippyPoolData` and C11 reads them there
  (Q-5c4-6, D-W5-103).

## 4. Types (ids T)

```rust
pub mod states { /* IDLE 1, CUTSCENE 2, FIRST_TALK 3, ASKING 4, WAITING 5,
    DONE_ASKING 6, DRINKING 7, AFTER_DRINK 8, JIGGY_GIVEN 9, SPRAYING 10,
    TALK_AGAIN 11, AFTER_TALK 12, DONE 13, CREDITS_DRINK 14, CREDITS_END 15 */ }
pub const SHOT_FILLED: i32 = 0x47; pub const SHOT_END_TALK: i32 = 0x37;
```

## 5. Functions (ids F)

| Id | Original | Rust item | Kind | Row | |
|---|---|---|---|---|---|
| F1 | `chdippy_entrypoint_0` | `dippy_entry`, `dippy_info` | ported | C1 | fixed |
| F2 | `func_80800018_chdippy` | `first_update` | ported | C2 | fixed |
| F3 | `func_808000D8_chdippy` | `update` | ported | C3 | fixed |
| F4 | `func_80800374_chdippy` | `on_message` | ported | C4 | fixed |
| F5 | `func_8080047C_chdippy` | `dialog_ended(world, actor, text)` | ported | C5 | fixed |
| F6 | `func_80800530_chdippy` | `talk_check` | ported | C6 | fixed |
| F7 | `func_80800654_chdippy` | `set_state` | ported | C7 | fixed |
| F8 | `func_80800800_chdippy` | `drink_sounds` | ported | C8 | fixed |
| F9 | `func_80800948_chdippy` | `gulp` | ported | C9 | fixed |
| F10 | `func_80800990_chdippy` | `loud_gulp` | ported | C10 | fixed |
| F11 | `func_808009D8_chdippy` | `spray` | ported | C11 | fixed |
| F12 | `func_80800CBC_chdippy` | `start_shot(world, actor, shot, flags)` | ported | C12 | fixed |
| F13 | `func_80800D44_chdippy` | `end_shot` | ported | C13 | fixed |

13 originals, all ported. Bundle `DippyWorld`: ActorWorld, ContentWorld,
ProgressWorld, CutsceneWorld, PlayerWorld, TalkWorld, PodWorld,
SpatialWorld, CollectiblesWorld, SoundWorld, RenderWorld, FrameworkWorld,
EngineWorld.

## 6. The cut

`dippy.rs`; the pool's module is 5d-4's.

## 7. Idioms

- C5's K&R signature: a typed `(actor, text: u32)`; the unused third
  parameter dropped (the caller's second half; not read).
- C11's G1 as `Option` on the bone point with an `expect` of G1's
  message.

## 8. Names (ids N)

N1 texts 0x17E9..0x17ED, 0x18B9; voice 0xAC. N2 flags 0x327 (pool
filled), 0x328 (asked). N3 shots 0x29, 0x2E, 0x31, 0x34, 0x37, 0x47 and
pod flags 0x30, 0x800, 0x2000, 0x2030. N4 jiggy 0x2A. N5 prop 0x3AD.
N6 the form mask 0x601.

## 9. For the specification and the adapter

- C8 to C11: the sound and particle calls in order.
- C11: the random pair; the callback's identity (R-hook).
- G1: its input.

## 10. Considered and rejected

- 5c-5's `dialog_shot`: Dippy has no phase, only the latch (§0.5).

## 11. Open questions

- **Q-5c4-6**: `dippy.c`'s two particle scripts (splash, falling water)
  are read by Dippy and by 5d-4's pool, and Dippy's spray names the pool's
  `chdippy_entrypoint_2` as its particles' end callback. Planned: the
  scripts in `DippyData` (this unit), the pool reads them there; the
  callback is 5d-4's function, reached by path (`dippy_pool::particle_
  landed`, provisional) as a `fn` value (R-hook). Alternative: the scripts
  in 5d-4's data and Dippy reads them there. For 5d-4 and the coordinator;
  recommendation: as planned (the spray is the first user in the file).
  **Settled (2026-12-12, P3-04):** answered by 5d-4, which agrees with
  the plan (the scripts in `DippyData`, the pool's callback by path).
  **Answered (provisional, D-W5-103, 2026-12-23):** (PC-5d4-5) the alternative: both
  scripts in 5d-4's `DippyPoolData`, Dippy reads them there; the callback
  stays as settled. The pool lands first (D-W5-95), so every dependency
  points from Dippy to the pool. For the author: changes P3-04.

- **PC-5c4-6** (plan check 5c-4, 2026-12-22; against 5d-4): Dippy's
  splash emitter ends through the pool's `chdippy_entrypoint_2` (D12),
  which is 5d-4's `dippy_pool` and not on main. Recommended: Dippy waits
  for 5d-4's pool unit (the callback is the pool's code, not a shared
  core item that a first lander could add as a stub, D-W5-78). Also
  (same check): flag 0x327 (Dippy watered) has a public constant on main
  as `map_exits::CONDITION_11_NEXT_EXIT` and two private copies
  (`progress::fixups`, `player::lifecycle::spawn`); Dippy uses the
  public one (T8: one home; the name is the coordinator's, PC-5c4-5).
  **Answered (provisional, D-W5-95, 2026-12-22):** as recommended: Dippy is ported after 5d-4's
  `dippy_pool` unit lands. Flag 0x327: Dippy uses the public
  `map_exits::CONDITION_11_NEXT_EXIT`; if it is the first unit that needs the flag beside
  `GameFlag`, it moves it there and switches the private copies (`progress::fixups`,
  `player::lifecycle::spawn`) in local hunks (PC-5c4-5, D-W5-95).
