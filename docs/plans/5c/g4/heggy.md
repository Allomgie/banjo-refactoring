# Plan: `actors::npc::heggy` (from `ch/heggy.c`, decomp `dd255b2`)

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

> **Plan check 5c-4 (2026-12-22):** §2 names in full and the heading
> gives the TUs; §2.1 gives main's items of the calls (where a row's
> word differs, §2.1 wins); the rows' message names, flag views and
> callee words of the record's §4 now say main's. The private shot phase agrees with Mr. Fit's `MrFitShot` (D-W5-91) in numbers and helper names; its type is the private `HeggyShot` (PC-5c4-3, D-W5-95); the Stop 'n' Swop egg flags become public `GameFlag` constants here (PC-5c4-5, D-W5-95).
> Record `claude-workspace/wave5/coord/plancheck/PC_5c-4.md`.

Group conventions: `chuffy.md` §0 (5c-4). 13 functions of 16 (the
split-up cover's three, `chheggy_entrypoint_1`, `808019CC`, `80801A00`,
are 5a-3's); 585 lines.

## 1. Summary

Heggy the hen in Heggy's Egg Shed (kind 0x514, `chheggy_entrypoint_0`):
she greets the player, takes the Stop 'n' Swop eggs (blue 0x515 and pink
0x516; flags 0x3E3, 0x3E5), walks the player and herself to the
incubator, hatches each egg (flags 0x3E4, 0x3E6) and gives the rewards
(a cheat page and an ability). Her helpers move the player (4c's drone
walk), run her own pod shots and play her footsteps.

**Shared TU** (5-0 §7.2): `heggy.c` also holds 5a-3's split-up cover.
The cover uses only its own tables (two particle scripts, its
descriptor); no variable or table is used by both parts.

## 2. Contract (ids C)

Local block: the shot phase (word 4, +0x28) and the egg's kind (word 7,
+0x34). Data block 0 (0x7C, `HeggyPaths`, T1): five points (+0x00), the
start point (+0x3C), seven words (+0x48: paths 0..4, the eggs' markers 5
and 6), two lerp ends (+0x64, +0x70). Data block 1 (0x14) is the kit's
carried item (4a g3, allocated in state 8). The phase helpers C5 to C8
are **not** 5c-5's `dialog_shot` shape (§0.5): Heggy's numbers are 1
framed, 2 node shot, 3 fixed shot.

| Id | Original | Reads / writes | Calls, in order | Raw values | Domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|
| C1 | `chheggy_entrypoint_0` | – | – | the descriptor (`heggy_info`); update and alternative update are the same hook | – | the registry's row | – |
| C2 | `func_80800000_chheggy` (walk the player) | – | `walk_main_player_to(marker, point i, 500)` (the drone calls, 5c-5's stand-in; arrival `forward_player_notice`) | – | i 0..4 | – | – |
| C3 | `func_8080006C_chheggy` (eggs handed over) → `i32` | – | 0x3E3 + 0x3E5 as 0/1 each | – | 0..2 | – | – |
| C4 | `func_808000C0_chheggy` (walk the spline) → `bool` | rotation, target yaw | saved := yaw; `set_path_speed(sample_curve(timer, curve, 6) × 500)` [`func_800F3780`]; `follow_path`; `target_yaw` := yaw; yaw := saved; `turn_yaw_damped(0.1, 0.1, 6)`; `at_path_end` | – | – | – | – |
| C5 | `func_808006C4_chheggy` (node shot) | phase | 0 → `main_enter_pod(marker, 0x28, 0)`; 0, 1, 3 → phase 2; all → `main_start_node_camera(marker, node, flags)` | – | phases 0..3, other (nothing) | – | – |
| C6 | `func_80800750_chheggy` (fixed shot) | phase | 0 → enter pod; 0..2 → phase 3; all → `main_start_fixed_camera(marker, node, flags)` [`_capod_entrypoint_20`] | – | 0..3, other | – | – |
| C7 | `func_808007D4_chheggy` (frame for dialog) | phase | 0 → enter pod; 0, 2, 3 → phase 1, `main_set_pod_camera_kind(1)`, shot := 2, variant := 1 (the arguments replaced), `aim_at(marker)` [`_gcdialogcamera_entrypoint_6`], `place_at_player`; all → `main_set_dialog_shot(shot, variant)` | – | 0..3, other | – | – |
| C8 | `func_8080087C_chheggy` (end the shot) | phase | phase ≠ 0 and flag 0x64B → `main_leave_pod(false)`, phase 0 | – | – | – | – |
| C9 | `func_808008C4_chheggy` (first update: the paths) | block 0 | props 0x299 (up to 6): point (variant − 50) := its position [G1]; props 0x511 (up to 5): path (variant − 50) := `path_near(its position)` [G1]; start := position | – | the props' variants | – | – |
| C10 | `func_8080015C_chheggy` (footsteps) | – | by `animation_id`: 0x4A5: s2 := passed 0 or 0.8, s1 := 0.35, s0 := 0.45, 0.5 or 0.56; 0x4A7: s0 := 0.4 or 0.9; passed 0 → bone 0x2F's point, emit; else 0.5 → bone 0x2C; 0x4A6: s2 0.07, s1 0.88, s0 0.46/0.54/0.6; 0.035 or else 0.92 → the position, emit. Emit: emitters 2 and 3 (`new_emitter`); `xz_vector(10, yaw − 180, 50)`, `(25, yaw − 180, 150)` as velocity ranges (`i16` truncations of the first); both × −0.5 as acceleration ranges with y −200 / −400; `run_script(emitter, point, None, 1, script 2 or 3)`, `emit(emitter, 2 / 3)`; `play_packed_positional_sound(the dust word, position, range)`. No dialog open: s0 → a footstep (random_float < 0.5 picks one of two), s1, s2 → their words | the packed words are code literals; the `i16` casts | each animation | `random_float` | – |
| C11 | `func_808009DC_chheggy` (update) | state, timer, block, latch, `kind_latch_2`, partner | 7: `step_timer_or_expire` → C12(8). 8: egg := `first_of_id(kind, 0)` [`_subaddiefind_entrypoint_2`]; egg and partner → the partner's yaw := the egg's; `ItemExchange::update(point 3 or 4)` [`_subaddieitem_entrypoint_3`] done → blue: set 0x3E3, latch; pink held → C12(6) else C12(9); pink: set 0x3E5, `kind_latch_2`, C12(9). 10: timer → C12(11). 12: C4 → 13. 13: t := `timer`: < 0.035 → 0; ≤ 0.16 → `remap_clamped(t, 0.035, 0.16, 0, 1)`; else 1 and C12(14); position := `lerp(from, to, t)`. 14: `has_passed(0.84)` → 15. 15: ≤ 0.92 → remap(0.84, 0.92); else 1, C12(16); lerp; `add_items(0x52, -1)` (the use form, P2-01). 16: timer → 17; `turn_yaw_damped(0.2, 0.1, 8)`. 18: C4 → 19. 19: `push_out(position, height, 0, radius × 0.8, 0xE)` [`_sudeflect_entrypoint_1`]; `can_talk_face_to_face(position, yaw as i32, 600, 60, 0)` → text by the hatched flags (none 0x1546; both: 0x3E7 → 0x1549 else 0x1548; one 0x1547), `start_dialog(text, 0xE, position, 0xCB)`. Last: C10; not both hatched and no ending cutscene → `add_items(0x52, 0)` (the show form, P2-01) | the yaw truncated to `i32` | states 3, 7, 8, 10, 12..16, 18..20, other | – | – |
| C12 | `func_80800ECC_chheggy` (set state) | state, block, partner, timers | current 8 → the egg found → `mark_for_deletion(its marker)`; the partner's actor `visible := true` [G3]. By the new state: 1: C2(0), set 0x3E8, C6(8, 0x40). 3, 4, 5: texts 0x153C; 0x153E or 0x153D (a hatched egg); 0x153F. 6: kind := 0x515 when 0x3E3 is set, else 0x516; C2(1 or 2); C6(3 or 1, 0x40). 7: `main_player_set_control_lock_at(2, point 3 or 4)`, timer 0.5. 8: block 1 := `ItemExchange` (`allocate_block(1, 0x14)`), `set_main_player_control_lock(0)`, `init(kind, 0x3E8, 2)`, `start`, `defer_message(0)`. 9: C2(0). 10: lock at point 1 or 2, timer 0.5. 11: lock 0, `start_dialog(0x1540, …)`. 12: `set_control_lock(main, 2)`; latch: blue hatched → partner := word 6, `start_path(path 4, 500, true)`, latch := 0, C6(2, 0x11); else partner := word 5, path 0, C6(3, 0x11); else `kind_latch_2` → partner := word 6, path 2, C6(2, 0x11); `set_snap_to_floor`. 13: `release_path_follower`; timer 1; from := position; to := the partner's position; C5(4 or 6, 0x30). 15: `send_to_marker(partner, HATCH, 0)`; timer 1; from := position; to := `path_position(path 1 or 3, 0)`. 16: timer 2; `target_yaw := yaw_to_player_of(main)`. 17: `set_control_lock(main, 0)`; latch: set 0x3E4, `unlock_cheat(0xC)` [`func_800D3EF4`], `start_dialog(0x1541)`; else set 0x3E6, `learn_ability_announced(0x32, 1)` [`func_800C7074`], `start_dialog(0x1542)`. 18: latch → 0, path 1, C6(3, 0x11); `kind_latch_2` → 0, path 3, C6(1, 0x11); snap. 19: C8. Then `play_animation(state)` | – | states 1..19 | – | – |
| C13 | `func_80801570_chheggy` (message hook) | state, block, partner | `ACTIVATED`: ending cutscene → C12(20); 0x3E8: an egg acquired → C12(1) else C12(19); else C12(1); 1. `PLAYER_NOTICE`: state 1 → C7(2, 0), `start_dialog(0x153B or 0x153A by 0x3E8)`; 6 → C12(7); 9 → C12(10); 1. `DIALOG_ENDED` (the dialog half): 0x153A, 0x153B → C3: 0 → 3, 1 → 4, 2 → 5; 0x153D..F → 6; 0x1540 → 12; 0x1541 → 12 (`kind_latch_2`) or 18, `unlock_cheat(0xC)`; 0x1542 → 18, `learn_ability_announced(0x32, 1)`; 0x1543 → set 0xC0B; 0x153C → 19; 1. `AFTER_LOOP`: `spawn_at_point(EGG 0x517, point 3 or 4, 0)` [G2]; partner := its marker; its `visible := false`; blue: word 5 := its marker, `set_model(0x975, Heggy's animation word)`; pink: word 6, 0x974; `play_animation(egg, 1)`; 1. `DONE_WITH_EGG`: argument ≠ 0 → `start_dialog(0x1543)`; 1. `DIALOG_AIM_YOURSELF`: `set_shot_position(position)`, `set_shot_scaled(framing, scale)`; 3. `DIALOG_FRAME_SHOT`: lo, hi (unsigned) → `dialog_camera_takes` → C7(lo, hi), 2; else 1. Others 0 | the rewards of 0x1541/0x1542 also run in C12(17) [kept: the C rewards twice] | each message | – | – |

G rows: **G1** C9 a prop's variant outside 50..54 (points) or 50..56
(words): "heggy: path prop outside the table"; **G2** C13 egg not
spawned: "heggy: no egg spawned"; **G3** C12 leaving state 8 without a
partner: "heggy: no egg partner".

Exceptions: none to O6/O7. O9: no stop points.

### 2.1 Main items of the calls (plan check 5c-4, 2026-12-22)

Reach by rule 19a (as 5c-11's §2.1): **direct** for pure functions,
`Actor`/`Framework` methods and items bound by `ActorWorld`; else a
method of `HeggyServices` with the name and signature given
(a world trait's name first, then a content precedent's, else the port
item's). The first column is the rows' word where a row names the
callee next to its original (–: the rows name it otherwise); where a
row's word differs, §2.1 wins. The pod calls are services of the port items' names (bound `PodWorld`), as Mr. Fit's §2.1 (5c-11).

| Plan word (rows) | Original | Main item | Reach |
|---|---|---|---|
| `sample_curve` | `func_800F3780` | `bt_core::math::curve_lookup::CurvePoint::evaluate` | direct |
| – | `func_800EFE50` | `bt_core::math::geometry::lerp` | direct |
| – | `func_800F10B4` | `bt_core::math::scalar::remap_clamped` | direct |
| – | `func_800C7A68` | `bt_core::math::spline_path::position` | direct |
| – | `func_800EE7F8` | `bt_core::math::vec3::copy` | direct |
| – | `func_800EF334` | `bt_core::math::vec3::scale_assign` | direct |
| – | `func_800EEC30` | `bt_core::math::vec3::set_direction` | direct |
| – | `_gspropctrl_entrypoint_11` | `bt_core::math::vec3::short_to_float` | direct |
| – | `func_801000D8` | `actors::framework::array::Actor::local_data_or_new` | direct (through `ActorWorld`) |
| – | `func_80100094` | `actors::framework::array::Actor::local_data` | direct: `block`/`block_mut` of the kind's state (5-0 §3.6) |
| – | `func_80106790` | `actors::framework::array::ActorArray::of_marker` | direct (through `ActorWorld`) |
| `first_of_id` | `_subaddiefind_entrypoint_2` | `actors::framework::kit::find::first_of_id` | direct (through `ActorWorld`) |
| – | `_subaddieitem_entrypoint_0` | `actors::framework::kit::item_exchange::ItemExchange::init` | direct (a method of the `ItemExchange` the kind's block holds; no world) |
| – | `func_800FFA88` | `actors::framework::manager::Framework::mark_marker_for_deletion` | direct (through `ActorWorld`) |
| – | `func_8010114C` | `actors::framework::messages::send_to_marker` | direct |
| – | `func_8010D5DC` | `actors::framework::player_sense::forward_player_notice` | direct |
| – | `func_80102BAC` | `actors::framework::rotation::Actor::turn_yaw_damped` | direct (through `ActorWorld`) |
| – | `func_80108528` | `actors::framework::spawn::spawn_at_point` | direct |
| – | `func_800C4140` | `bt_audio::sfx::SoundSources::play_packed_positional` | services: `SoundWorld::play_packed_positional_sound( &mut self, packed_sound: i32, position: &Vec3, packed_distances: i32, )` |
| – | `func_800DC0C0` | `bt_core::math::rng::Rng::next_unit` | services: `next_unit(&mut self) -> f32` (as `CannonServices`, `FireTorchServices`, `OnionPlatformServices`, x4) |
| – | `func_800D90A4` | `bt_core::time::FrameTime::step_timer_or_expire` | services: `step_timer_or_expire(&mut self, timer: &mut f32) -> bool` (as `BillDrillServices`, `CrashMatServices`, `FootwearServices`, x5) |
| – | `func_801022E4` | `actors::framework::animation::playback::animation_id` | services: `animation_id(&mut self, actor: ActorIndex) -> i32` (as `BeehiveServices`) |
| – | `func_80101E14` | `actors::framework::animation::playback::has_passed` | services: `has_passed(&mut self, actor: ActorIndex, time: f32) -> bool` (as `BeehiveServices`, `SwitchServices`, `WarpSiloServices`, x3) |
| – | `func_80102424` | `actors::framework::animation::playback::play_animation` | services: `play_animation(&mut self, actor: ActorIndex, index: AnimationIndex)` (as `BatteryServices`, `BeehiveServices`, `CannonServices`, x10) |
| – | `func_80101F24` | `actors::framework::animation::playback::timer` | services: `animation_timer(&mut self, actor: ActorIndex) -> f32` (as `BatteryServices`, `BeehiveServices`, `CannonServices`, x5) |
| – | `_subaddieitem_entrypoint_2` | `actors::framework::kit::item_exchange::ItemExchange::begin` | services: `item_exchange_begin(&mut self, exchange: &mut ItemExchange)` (bound `PlayerWorld`) |
| `CarriedItem::hand_over` | `_subaddieitem_entrypoint_3` | `actors::framework::kit::item_exchange::ItemExchange::update` | services: `item_exchange_update(&mut self, exchange: &mut ItemExchange, receiver: ActorIndex, hand_over_point: Option<&Vec3>) -> bool` (bound `ExchangeWorld`) |
| – | `_subaddieskeleton_entrypoint_0` | `actors::framework::kit::skeleton::bone_position` | services: `bone_position(&mut self, actor: ActorIndex, bone: i32) -> Option<Vec3>` (as `HoneyServices`, `IceCubeServices`, `JinjoServices`, x4) |
| – | `_subaddiedialog_entrypoint_11` | `actors::framework::kit::talk::start_dialog` | services: `start_dialog( &mut self, owner: Option<MarkerId>, dialog: u32, options: u32, camera_target: &Vec3, argument: i16, ) -> u32` (as `BatteryDoorServices`, `BubbleElevatorServices`, `JiggyServices`, x9) |
| – | `_subaddiedialog_entrypoint_6` | `actors::framework::kit::talk::talk_button_face_to_face` | services: `talk_button_face_to_face( &mut self, point: &Vec3, yaw: i32, range: i32, angle: i32, classes: TalkClasses, ) -> i32` (as `SignpostServices`) |
| – | `func_80103EF4` | `actors::framework::metrics::scaled_model_height` | services: `scaled_model_height(&mut self, actor: ActorIndex) -> f32` (as `BatteryDoorServices`, `BatteryServices`, `BillDrillServices`, x9) |
| – | `func_80103EAC` | `actors::framework::metrics::scaled_model_radius` | services: `scaled_model_radius(&mut self, actor: ActorIndex) -> f32` (as `BatteryServices`, `BillDrillServices`, `BobPanelServices`, x6) |
| – | `func_80103140` | `actors::framework::model::set_model` | services: `set_model(&mut self, actor: ActorIndex, model: u16, animation: u16) -> u16` (as `BatteryDoorServices`, `DinoSwitchesServices`, `EntranceSwitchesServices`, x7) |
| – | `func_8010CD50` | `actors::framework::player_sense::yaw_to_player_of` | services: `yaw_to_player_of(&mut self, actor: ActorIndex, player: PlayerSlot) -> f32` (as `BatteryServices`, `GlowboServices`, x2) |
| – | `_gspropctrl_entrypoint_8` | `actors::framework::props::node::NodeProp::radius` | services: `prop_radius(&mut self, prop: NodePropRef) -> u32` (as `CannonServices`) |
| – | `func_80108B04` | `actors::framework::spawn::defer_message` | services: `defer_message(&mut self, actor: ActorIndex, argument: u32)` (as `BillDrillServices`, `FlightPadServices`, `JiggyServices`, x5) |
| – | `func_8008F8B0` | `actors::player::api::main_player::main_player_reset_drone_walk` | services: `PlayerWorld::main_player_reset_drone_walk(&mut self)` |
| – | `func_80090734` | `actors::player::api::main_player::main_player_set_control_lock_at` | services: `PlayerWorld::main_player_set_control_lock_at(&mut self, lock: ControlLock, target: Option<&Vec3>)` |
| – | `func_8008F8D8` | `actors::player::api::main_player::main_player_set_drone_byte_04` | services: `PlayerWorld::main_player_set_drone_byte_04(&mut self, value: u8)` |
| – | `func_8008F938` | `actors::player::api::main_player::main_player_set_drone_byte_05` | services: `PlayerWorld::main_player_set_drone_byte_05(&mut self, value: u8)` |
| – | `func_8008F904` | `actors::player::api::main_player::main_player_set_drone_on_arrival` | services: `PlayerWorld::main_player_set_drone_on_arrival(&mut self, hook: Option<ArrivalHook<Self>>, argument: i32)` |
| – | `func_8008F990` | `actors::player::api::main_player::main_player_walk_to` | services: `PlayerWorld::main_player_walk_to(&mut self, target: &Vec3, pace: WalkPace)` |
| – | `func_80090708` | `actors::player::api::main_player::set_main_player_control_lock` | services: `PlayerWorld::set_main_player_control_lock(&mut self, lock: ControlLock)` |
| – | `func_800F82D4` | `actors::player::lifecycle::Player::set_control_lock` | services: `PlayerWorld::set_control_lock(&mut self, player: PlayerSlot, lock: ControlLock)` |
| – | `func_800F54E4` | `actors::player::party::roster::Players::main` | services: `PartyWorld::main_player(&mut self) -> PlayerSlot` |
| – | `func_800D1804` | `collectibles::inventory::add_items` | services: `add_items` (the port item's name) |
| – | `func_800D1824` | `collectibles::inventory::add_items` | services: `CollectiblesWorld::add_to_counter(&mut self, counter: i32, amount: i32)` with amount 0 (D-W5-23) |
| – | `_capod_entrypoint_2` | `subsystems::camera::pod::main_enter_pod` | services `main_enter_pod` of the port item's signature (bound `PodWorld`; as 5c-11's Mr. Fit) |
| – | `_capod_entrypoint_3` | `subsystems::camera::pod::main_leave_pod` | services `main_leave_pod` of the port item's signature (bound `PodWorld`; as 5c-11's Mr. Fit) |
| – | `_capod_entrypoint_7` | `subsystems::camera::pod::main_set_dialog_shot` | services `main_set_dialog_shot` of the port item's signature (bound `PodWorld`; as 5c-11's Mr. Fit) |
| – | `_capod_entrypoint_8` | `subsystems::camera::pod::main_set_pod_camera_kind` | services `main_set_pod_camera_kind` of the port item's signature (bound `PodWorld`; as 5c-11's Mr. Fit) |
| `main_start_fixed_camera` | `_capod_entrypoint_20` | `subsystems::camera::pod::main_start_fixed_camera` | services `main_start_fixed_camera` of the port item's signature (bound `PodWorld`; as 5c-11's Mr. Fit) |
| – | `_capod_entrypoint_6` | `subsystems::camera::pod::main_start_node_camera` | services `main_start_node_camera` of the port item's signature (bound `PodWorld`; as 5c-11's Mr. Fit) |
| – | `func_800D3EF4` | `subsystems::cheats::unlock_cheat` | services: `unlock_cheat` (the port item's name) |
| – | `_glcutDll_entrypoint_20` | `subsystems::cutscene::director::ending_cutscene_runs` | services: `CutsceneWorld::ending_cutscene_runs(&mut self) -> bool` |
| – | `func_800C0638` | `subsystems::dialog::Conversation::active` | services: `DialogWorld::dialog_active(&mut self) -> bool` |
| – | `_gcdialogcamera_entrypoint_0` | `subsystems::dialog::camera::ShotCode::dialog_camera_takes` | services: `dialog_camera_takes` (the port item's name) |
| `aim_at` | `_gcdialogcamera_entrypoint_6` | `subsystems::dialog::camera::aim_at` | services: `aim_at` (the port item's name) |
| – | `_gcdialogcamera_entrypoint_8` | `subsystems::dialog::camera::place_at_player` | services: `DialogWorld::place_dialog_camera_at_player(&mut self)` |
| – | `_gcdialogcamera_entrypoint_4` | `subsystems::dialog::camera::set_shot_position` | services: `set_shot_position(&mut self, position: &Vec3)` (as `StopNSwopServices`) |
| – | `_gcdialogcamera_entrypoint_3` | `subsystems::dialog::camera::set_shot_scaled` | services: `set_shot_scaled(&mut self, framing: &[f32; 4], scale: f32)` (as `IceCubeServices`, `SignpostServices`, `StopNSwopServices`, x3) |
| – | `_glsplinefind_entrypoint_3` | `subsystems::paths::find::find_path_at_point` | services: `find_path_at_point(&mut self, position: &Vec3) -> PathId` (as `OnionPlatformServices`) |
| – | `func_80105A5C` | `subsystems::paths::follower::at_path_end` | services: `at_path_end` (the port item's name) |
| – | `func_80105834` | `subsystems::paths::follower::follow_path` | services: `follow_path(&mut self, actor: ActorIndex)` (as `HoneyServices`, `JiggyServices`, x2) |
| – | `func_80105634` | `subsystems::paths::follower::release_path_follower` | services: `release_path_follower(&mut self, actor: ActorIndex)` (as `OnionPlatformServices`) |
| – | `func_80105A9C` | `subsystems::paths::follower::set_path_speed` | services: `set_path_speed` (the port item's name) |
| – | `func_80105BAC` | `subsystems::paths::follower::set_snap_to_floor` | services: `set_snap_to_floor` (the port item's name) |
| – | `func_801058C4` | `subsystems::paths::follower::start_path` | services: `start_path` (the port item's name) |
| – | `func_800D7520` | `subsystems::paths::registry::path` | services: `path` (the port item's name) |
| `push_out` | `_sudeflect_entrypoint_1` | `subsystems::physics::deflect::keep_out_of_cylinder` | services: `keep_out_of_cylinder( &mut self, centre: &Vec3, y_max: f32, y_min: f32, radius: f32, mask: KeepOutMask, ) -> KeepOutMask` (as `BobPanelServices`, `SplitUpPadsServices`, `SwappyServices`, x3) |
| – | `func_800DA524` | `subsystems::progress::GameFlags::clear` | services: `ProgressWorld::clear_progress_flag(&mut self, flag: GameFlag)` |
| – | `func_800DA298` | `subsystems::progress::GameFlags::get` | services: `ProgressWorld::progress_flag(&mut self, flag: GameFlag) -> bool` |
| – | `func_800DA544` | `subsystems::progress::GameFlags::set` | services: `ProgressWorld::set_progress_flag(&mut self, flag: GameFlag)` |
| – | `func_800C7074` | `subsystems::progress::learn_ability_announced` | services: `ProgressWorld::learn_ability_announced(&mut self, ability: AbilityId, learned: i32)` |
| – | `_gccubesearch_entrypoint_9` | `world::spatial::prop_search::props_with_id` | services: `props_with_id(&mut self, id: i32, limit: usize) -> Vec<NodePropRef>` (as `BillDrillServices`, `JiggyServices`, x2) |
| – | `func_800BA22C` | `bt_render::particles::emitter::Emitter::spawn` | services: `spawn_particles(&mut self, emitter: EmitterId, count: i32)` (as `BreakServices`, `JiggyServices`, x2) |
| – | `func_800BA450` | `bt_render::particles::emitter::EmitterSettings::set_acceleration_range` | services: `set_acceleration_range` (the port item's name) |
| – | `func_800BA930` | `bt_render::particles::emitter::EmitterSettings::set_velocity_box` | services: `configure_emitter(&mut self, emitter: EmitterId, setting: EmitterSetting)` (as `BreakServices`) |
| – | `func_800B53A4` | `bt_render::particles::manager::EmitterManager::add` | services: `add_emitter(&mut self, capacity: i32) -> EmitterId` (as `BreakServices`) |
| – | `func_800BABB8` | `bt_render::particles::script::run_script` | services: `run_particle_script( &mut self, emitter: EmitterId, position: Option<&Vec3>, point: Option<&Vec3>, scale: f32, script: ParticleScriptRef, ) -> EmitterId` (as `BreakServices`, `JiggyServices`, `PerspexBoxServices`, x4) |

## 3. State (ids T)

- **T2 `HeggyData`** (ROM): the speed curve (12 floats), the two
  particle scripts, the framing. The cover's two scripts are 5a-3's.

## 4. Types (ids T)

```rust
/// T1. Data block 0 (0x7C bytes).
pub struct HeggyPaths { pub points: [Vec3; 5], pub start: Vec3,
    pub words: [i32; 7] /* paths 0..4, egg markers 5, 6 (Q-5c4-5) */,
    pub from: Vec3, pub to: Vec3 }
/// The local block: the shot phase (word 4) and the egg kind (word 7).
pub struct HeggyLocal { pub unread_18: [u32; 4], shot: HeggyShot, pub unread_2c: [u32; 2], pub egg: i32 }
/// The shot phase (private; Mr. Fit's `MrFitShot` names, plus the fixed shot; D-W5-95).
struct HeggyShot(i32);
impl HeggyShot { const NONE: Self = Self(0); const FRAMED: Self = Self(1); const NODE_SHOT: Self = Self(2); const FIXED_SHOT: Self = Self(3); }
pub mod states { /* GREETING 1, NO_EGGS 3, ONE_EGG 4, TWO_EGGS 5, TO_EGG 6,
    TAKING 7, CARRYING 8, BACK 9, TO_INCUBATOR 10, AT_INCUBATOR 11,
    WALKING 12, LIFTING 13, LIFTED 14, HATCHING 15, TURNING 16, REWARD 17,
    RETURNING 18, IDLE 19, CUTSCENE 20 */ }
```

## 5. Functions (ids F)

| Id | Original(s) | Rust item | Kind | Row | |
|---|---|---|---|---|---|
| F1 | `chheggy_entrypoint_0` | `heggy_entry`, `heggy_info` | ported | C1 | fixed |
| F2 | `func_80800000_chheggy` | `walk_player_to(world, actor, point: usize)` | ported | C2 | fixed |
| F3 | `func_8080006C_chheggy` | `eggs_handed_over(world) -> i32` | ported | C3 | fixed |
| F4 | `func_808000C0_chheggy` | `walk_spline(world, actor) -> bool` | ported | C4 | fixed |
| F5 | `func_808006C4_chheggy`, `func_80800750_chheggy`, `func_808007D4_chheggy`, `func_8080087C_chheggy` | `node_shot`, `fixed_shot`, `frame_for_dialog`, `end_shot` (private helpers; phase in the local block) | ported | C5–C8 | fixed |
| F6 | `func_808008C4_chheggy` | `first_update` | ported | C9 | fixed |
| F7 | `func_8080015C_chheggy` | `footsteps` | ported | C10 | fixed |
| F8 | `func_808009DC_chheggy` | `update` (both slots) | ported | C11 | fixed |
| F9 | `func_80800ECC_chheggy` | `set_state` | ported | C12 | fixed |
| F10 | `func_80801570_chheggy` | `on_message` | ported | C13 | fixed |

13 originals, all ported. Bundle `HeggyWorld`: ActorWorld, ContentWorld,
ProgressWorld, CutsceneWorld, PlayerWorld, TalkWorld, PodWorld,
DialogCameraWorld, SpatialWorld, CollectiblesWorld, SoundWorld,
RenderWorld, FrameworkWorld, EngineWorld, ItemCarryWorld,
PathFollowWorld.

## 6. The cut

`heggy.rs`; the cover's module is 5a-3's.

## 7. Idioms

- C5 to C7's fall-through switches as `if` chains on the phase, the
  stores before the pod call (the C's order).
- `HeggyPaths::words` mixes path ids and markers (O3: one storage, two
  uses): views `path(i) -> PathId` (0..4) and `egg_marker(i)` (5, 6).

## 8. Names (ids N)

N1 actors/items `BLUE_EGG` (0x515), `PINK_EGG` (0x516), `HATCHING_EGG`
(0x517); models 0x974, 0x975; the item 0x52 (the egg counter). N2 flags
0x3E3..0x3E8, 0x64B, 0xC0B. N3 texts 0x153A..0x1549. N4 pod owner 0x28.
N5 props 0x299 (points), 0x511 (paths).

## 9. For the specification and the adapter

- C10: the random footstep draw.
- C12/C13: the doubled rewards (two calls each).
- G1 to G3: their inputs.

## 10. Considered and rejected

- Merging C5 to C8 into 5c-5's `dialog_shot`: other phase numbers, another
  dialog-camera call and a flag-gated end (as 5c-2's mother); P1-04 keeps
  the "heggy shape" a copy.

## 11. Open questions

- **Q-5c4-5**: `HeggyPaths::words` holds path ids (0..4) and markers (5,
  6) in one array, and the partner takes a marker from it; planned as one
  `[i32; 7]` with two views (O3). Alternative: two fields (the original's
  storage split). Recommendation: as planned.
  **Answered (2026-12-12, P2-08):** as planned: one array with two O3
  views (`path(i)`, `egg_marker(i)`), the owner's storage kept.

- **PC-5c4-3** (plan check 5c-4, 2026-12-22; against 5c-11
  `mr_fit.md`, D-W5-91): Mr. Fit keeps a private `MrFitShot(u8)` (NONE 0,
  FRAMED 1, NODE_SHOT 2) "in the Heggy shape". Heggy's helpers C5..C8
  agree: the same numbers (0 none, 1 framed for dialog, 2 node shot) plus
  3 (fixed shot, C6), and the same helper names (`node_shot`,
  `frame_for_dialog`, `end_shot`; Heggy adds `fixed_shot`). Heggy's T
  block stores the phase as a plain `shot: i32`. Recommended: a private
  `HeggyShot(i32)` newtype with NONE 0, FRAMED 1, NODE_SHOT 2,
  FIXED_SHOT 3 (Mr. Fit's names; the width of the C's word), not 5c-5's
  `ShotPhase` (other numbers).
  **Answered (provisional, D-W5-95, 2026-12-22):** as recommended: the private `HeggyShot(i32)` with NONE 0,
  FRAMED 1, NODE_SHOT 2, FIXED_SHOT 3 (T block, §4), not `ShotPhase`.
- **PC-5c4-5** (plan check 5c-4; against T8, one home per space): the
  Stop 'n' Swop egg flags Heggy sets (0x3E3..0x3E6) are private
  constants of `collectibles::stop_n_swop` on main (`eggs.rs`,
  `bk_cart.rs`), not constants beside `GameFlag`. Recommended: Heggy's
  unit moves the ones it uses beside `GameFlag` (names from
  gameflags.h) and points the private ones at them, in its own commit
  (as D-W5-84 and D-W5-93 did for other flags).
  **Answered (provisional, D-W5-95, 2026-12-22):** as recommended: the first unit that needs one of these flags
  makes it a public `GameFlag` constant beside the type (name from gameflags.h)
  and switches the private users (`stop_n_swop`'s `eggs.rs`, `bk_cart.rs`) in local
  hunks of its own commit; for Heggy that is 0x3E3..0x3E6.
