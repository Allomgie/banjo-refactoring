# Plan: `actors::npc::roysten` (from `ch/gold/fish.c`, decomp `dd255b2`)

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

> **Plan check 5c-4 (2026-12-22):** §2 names in full and the heading
> gives the TUs; §2.1 gives main's items of the calls (where a row's
> word differs, §2.1 wins); the rows' message names, flag views and
> callee words of the record's §4 now say main's.
> Record `claude-workspace/wave5/coord/plancheck/PC_5c-4.md`.

Group conventions: `chuffy.md` §0 (5c-4). 9 functions; 395 lines.

## 1. Summary

Roysten, Banjo's goldfish, stranded on the Isle o' Hags (kind 0x3EF,
`chgoldfish_entrypoint_0`): he hops about in his territory, talks on
approach, is picked up by Banjo-Kazooie (form 1) and carried above the
player, is thrown into water when the player is ready (a ray search for
water ahead), splashes in, turns to the player and teaches an ability
(0x30), then fades out. Flags: 0x51E (met), 0x1DA (first text said),
0x1BF (rescued: he is deleted at the first update).

## 2. Contract (ids C)

Local block (T1): the target point (words 0..2), the base scale (word 3),
the start point (words 4..6), the water's height (word 7). The target
pitch (+0x50) is the roll's target and the target yaw (+0x54) the yaw's
(§0.3); the roll is `rotation.z`.

| Id | Original | Reads / writes | Calls, in order | Raw values | Domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|
| C1 | `chgoldfish_entrypoint_0` | – | – | the descriptor (`roysten_info`) | – | the registry's row | – |
| C2 | `func_80800000_chgoldfish` (first update) | state, local, roll, position | flag 0x1BF → `mark_for_deletion(marker)`, return; 0x1DA → C5(6); else 0x51E → C5(3); word 3 := scale; roll := 90; C9(position) (the result unread) | – | – | – | – |
| C3 | `func_8080009C_chgoldfish` (update) | state, timer, local, position, scale, rotation, targets | states 2, 6..10 first: `func_8010C964(actor)` (4a g3, provisional, as `floaty.md`). 1: 0x51E → C5(2), return; else `approach(actor, position, rules)` [`_subaddiedialog_entrypoint_7`, 5c-5]. 2: 0x1DA clear → set, `start_dialog(marker, 0x15BF, 0xE, position, 0x67)`. 3: `step_timer_or_expire(timer)` → target yaw := `random_float(0, 360)`; target pitch := 270 if roll = 90 else 90; start := position; `random_point_in_territory(group − 1, &mut target)` [`func_800CD08C`, 4b]; C9(target) → C5(4). 4: C8(start, target, position, 0.5, 50) = 1.0 → C5(3). 5: `main_player_anchor(1, &mut target)` [`func_8008FE94`]; t := C8(…, 1.0, 150); 1 − t = 0 → `set_main_player_control_lock(0)`, C5(6); scale := word 3 × (1 − t × 0.5); C6. 6: `main_player_position(&mut position)` [`func_8008FE68`]; y += 200; `step_timer_or_expire` → timer := 40, `start_dialog(random_int(0x15C2, 0x15C5), …)`; `func_800F71D4(main)` (4c, provisional `ready_to_throw`) → C5(7). 7: y0 := y; p := C8(…, 1.0, 200); roll := sin(`lerp(p, 270, 540)` [`func_800F1214`]) × 70; timer expired → C5(8); y ≤ word 7 and word 7 < y0 → C7(position); scale := word 3 × p. 8: `turn_to_player_and_animate(6, −1)` → C5(9) | – | states 1..10, other (nothing) | `random_float`, `random_int` | – |
| C4 | `func_808004AC_chgoldfish` (message hook) | state | `DIALOG_ENDED` (text half): 0x15BF → C5(3); 0x15C0 → `learn_ability_announced(0x30, not flag 0x648)` [`func_800C7074`], C5(10); 1. `DIALOG_STEP`: text 0x15C0, answer 1 and flag 0x649 → `func_800CF700()` (4b, provisional; §0.6 D11); 1. `DIALOG_AIM_YOURSELF`: `set_shot_scaled(framing, scale)`; 1. `TOUCHED`: state 3 or 4 and `has_transformation_in(main, 1)` → C5(5); 1. Others 0 | the halves as 5c-5 §0.4 | each message | – | – |
| C5 | `func_808005F0_chgoldfish` (set state) | state, timer, targets, local, `visible`, roll | 3: timer 1, play 3. 4: timer 0.5, play 4. 5: `start_track_if_free(0xE)` [`func_800FC6B0`, provisional]; `main_player_anchor(1, &mut target)`; start := position; timer 1; target yaw := `main_player_yaw()` [`func_80090010`]; target pitch := 0; `set_main_player_control_lock(1)`; play 5. 6: `visible := false`; timer 40; play 6. 7: timer 1; `main_player_anchor(1, &mut start)`; target yaw := main yaw; up to four tries: target := start + `xz_vector(target yaw, 300)` [`func_800EFCD8`]; ray from target at start.y + 500; roll := 0; target pitch := 0; target.y := start.y − 500; hit := `map_segment_hit(from, &mut target, &mut normal, 0)` [`func_800BEF00`]; hit and `surface_kind(hit)` [`func_800C84B0`] = 4 (water) → word 7 := target.y; from := target; target.y −= 3 × `height(actor)` [`func_80103EF4`]; no second hit → `visible := true`, play 7, return; a hit → target yaw += 90. Four tries without water: no state change (the state stays 6; timer and targets as written). 8: `start_track_if_free(0xE)`; target yaw := `yaw_to_player`; `func_800F8300(main, 1, position)` (4c, provisional `face_point`); play 8. 9: `start_dialog(0x15C0, 0x4E, position, 0x67)`; play 9. 10: `func_800F82D4(main, 0)` (4c, provisional); `kit::fade::start(actor)` [`_subaddiefade_entrypoint_3`]; play 10. Other: play | – | states 1..10 | – | – |
| C6 | `func_80800924_chgoldfish` (trail) | – | `create_from_script(position, None, scale, 1, trail script)` [`func_800BBCB8`] | K&R: the scale's bits as a word (§0.2: the float) | – | – | – |
| C7 | `func_80800964_chgoldfish` (splash) | – | w := `ground_height_below()` [`func_800BED50`]; p := (x, w, z); `play_packed_positional_sound(sound word, position, range word)`; fx := `splash(p, 35)` [`_fxsplash_entrypoint_2`]; `ripple(3, p)` [`_fxripple_entrypoint_0`]; `set_velocity_box(fx, …)` [`func_800BA930`], `emit(fx, 10)` twice with two boxes; `splash_25d(p)` [`_fxsplash25d_entrypoint_0`]; p.y −= 30; fx := `air_bubbles(p, 20, w, 1.0)` [`_fxairbub_entrypoint_1`]; box; `emit(fx, 8)` | the boxes are code literals | – | – | – |
| C8 | `func_80800AB4_chgoldfish` (hop) → `f32` | timer, position (out), yaw, roll | `step_timer_or_expire(timer)` (unread); t := `remap_clamped(timer, duration, 0, 0, 1)`; out := `lerp(start, end, t)`; out.y += sin(t × 180) × height; yaw := `turn_towards_damped(yaw, target yaw, 0.5, 0.1, 10)` [`func_800F1FF0`]; roll := approach(roll, target pitch, …); t | – | – | – | – |
| C9 | `func_80800BA8_chgoldfish` (snap to floor) → `bool` | the point | from := point + 300 up; point.y −= 300; `map_segment_hit(from, &mut point, &mut normal, 0)` → point.y += 20, true; else false (the point stays 300 lower) | – | hit, no hit | – | – |

G rows: none (the C has no unchecked lookup in this file; the raycast's
result is tested).

Exceptions: none to O6/O7. O9: no stop points.

### 2.1 Main items of the calls (plan check 5c-4, 2026-12-22)

Reach by rule 19a (as 5c-11's §2.1): **direct** for pure functions,
`Actor`/`Framework` methods and items bound by `ActorWorld`; else a
method of `RoystenServices` with the name and signature given
(a world trait's name first, then a content precedent's, else the port
item's). The first column is the rows' word where a row names the
callee next to its original (–: the rows name it otherwise); where a
row's word differs, §2.1 wins.

| Plan word (rows) | Original | Main item | Reach |
|---|---|---|---|
| – | `func_800F1FF0` | `bt_core::math::angle::turn_towards_damped` | direct |
| – | `func_800EFE50` | `bt_core::math::geometry::lerp` | direct |
| – | `func_800F1214` | `bt_core::math::scalar::lerp` | direct |
| – | `func_800F10B4` | `bt_core::math::scalar::remap_clamped` | direct |
| – | `func_80013970` | `bt_core::math::trig::sin_degrees` | direct |
| – | `func_800EF04C` | `bt_core::math::vec3::add_assign` | direct |
| – | `func_800EE7F8` | `bt_core::math::vec3::copy` | direct |
| – | `func_800EFCD8` | `bt_core::math::vec3::set_xz_direction_keep_y` | direct |
| – | `func_800EFA4C` | `bt_core::math::vec3::set` | direct |
| – | `_subaddiefade_entrypoint_3` | `actors::framework::kit::fade::Actor::start_fade_out_and_delete` | direct (through `ActorWorld`) |
| – | `func_800FFA88` | `actors::framework::manager::Framework::mark_marker_for_deletion` | direct (through `ActorWorld`) |
| – | `func_8010CD28` | `actors::framework::player_sense::yaw_to_player` | direct (through `ActorWorld`) |
| `start_track_if_free` | `func_800FC6B0` | `bt_audio::music::tracks::Music::start_track_if_free` | services: `MusicWorld::start_track_if_free(&mut self, track: i32)` |
| – | `func_800C4140` | `bt_audio::sfx::SoundSources::play_packed_positional` | services: `SoundWorld::play_packed_positional_sound( &mut self, packed_sound: i32, position: &Vec3, packed_distances: i32, )` |
| – | `func_800DC178` | `bt_core::math::rng::Rng::next_float_in` | services: `next_float_in(&mut self, low: f32, high: f32) -> f32` (as `BatteryServices`, `BreakServices`, `FireTorchServices`, x5) |
| – | `func_800DC128` | `bt_core::math::rng::Rng::next_int_in` | services: `next_int_in(&mut self, low: i32, high: i32) -> i32` (as `BatteryServices`, `BillDrillServices`, `HoneyServices`, x4) |
| – | `func_800D90A4` | `bt_core::time::FrameTime::step_timer_or_expire` | services: `step_timer_or_expire(&mut self, timer: &mut f32) -> bool` (as `BillDrillServices`, `CrashMatServices`, `FootwearServices`, x5) |
| – | `func_80102424` | `actors::framework::animation::playback::play_animation` | services: `play_animation(&mut self, actor: ActorIndex, index: AnimationIndex)` (as `BatteryServices`, `BeehiveServices`, `CannonServices`, x10) |
| `approach` | `_subaddiedialog_entrypoint_7` | `actors::framework::kit::talk::approach` | services: `approach(&mut self, actor: ActorIndex, point: &Vec3, dialog: &ApproachDialog) -> Option<u32>` (as `LobbyDoorServices`, `TempleDoorsServices`, x2) |
| – | `_subaddiedialog_entrypoint_11` | `actors::framework::kit::talk::start_dialog` | services: `start_dialog( &mut self, owner: Option<MarkerId>, dialog: u32, options: u32, camera_target: &Vec3, argument: i16, ) -> u32` (as `BatteryDoorServices`, `BubbleElevatorServices`, `JiggyServices`, x9) |
| – | `func_80103EF4` | `actors::framework::metrics::scaled_model_height` | services: `scaled_model_height(&mut self, actor: ActorIndex) -> f32` (as `BatteryDoorServices`, `BatteryServices`, `BillDrillServices`, x9) |
| – | `func_8010CE70` | `actors::framework::player_sense::turn_to_player_and_animate` | services: `turn_to_player_and_animate` (the port item's name) |
| `main_player_anchor` | `func_8008FE94` | `actors::player::api::main_player::main_player_anchor` | services: `PlayerWorld::main_player_anchor(&mut self, anchor: AnchorId) -> Vec3` |
| `main_player_yaw` | `func_80090010` | `actors::player::api::main_player::main_player_yaw` | services: `PlayerWorld::main_player_yaw(&mut self) -> f32` |
| – | `func_8008FE68` | `actors::player::api::main_player::player_position` | services: `PlayerWorld::player_position(&mut self) -> Vec3` |
| – | `func_80090708` | `actors::player::api::main_player::set_main_player_control_lock` | services: `PlayerWorld::set_main_player_control_lock(&mut self, lock: ControlLock)` |
| – | `func_800F64A4` | `actors::player::api::queries::has_transformation_in` | services: `PlayerWorld::has_transformation_in( &mut self, player: PlayerSlot, transformations: TransformationMask, ) -> bool` |
| – | `func_800F71D4` | `actors::player::input::conditions::Player::water_byte_1` | services: `PlayerWorld::water_byte_of(&mut self, player: PlayerSlot) -> u8` |
| – | `func_800F8300` | `actors::player::lifecycle::Player::set_control_lock_at` | services: `PlayerWorld::set_control_lock_at(&mut self, player: PlayerSlot, lock: ControlLock, target: Option<&Vec3>)` |
| – | `func_800F82D4` | `actors::player::lifecycle::Player::set_control_lock` | services: `PlayerWorld::set_control_lock(&mut self, player: PlayerSlot, lock: ControlLock)` |
| – | `func_800F54E4` | `actors::player::party::roster::Players::main` | services: `PartyWorld::main_player(&mut self) -> PlayerSlot` |
| – | `func_800CF700` | `actors::player::vitals::air::learn_air_upgrade` | services: `learn_air_upgrade` (the port item's name) |
| `surface_kind` | `func_800C84B0` | `subsystems::collision::queries::surface_kind` | services: `surface_kind` (the port item's name) |
| – | `_gcdialogcamera_entrypoint_3` | `subsystems::dialog::camera::set_shot_scaled` | services: `set_shot_scaled(&mut self, framing: &[f32; 4], scale: f32)` (as `IceCubeServices`, `SignpostServices`, `StopNSwopServices`, x3) |
| – | `_fxairbub_entrypoint_1` | `subsystems::effects::water::air_bubbles::spawn_air_bubbles` | services: `spawn_air_bubbles` (the port item's name) |
| `ripple` | `_fxripple_entrypoint_0` | `subsystems::effects::water::ripple::spawn_ripple` | services: `spawn_ripple` (the port item's name) |
| `splash` | `_fxsplash_entrypoint_2` | `subsystems::effects::water::splash::spawn_splash` | services: `spawn_splash` (the port item's name) |
| – | `_fxsplash25d_entrypoint_0` | `subsystems::effects::water::splash_25d::spawn_flat_splash` | services: `spawn_flat_splash` (the port item's name) |
| – | `func_8010C964` | `subsystems::physics::push_out::push_main_player_out_of_actor_sphere` | services: `push_main_player_out_of_actor_sphere` (the port item's name) |
| – | `func_800DA298` | `subsystems::progress::GameFlags::get` | services: `ProgressWorld::progress_flag(&mut self, flag: GameFlag) -> bool` |
| – | `func_800DA544` | `subsystems::progress::GameFlags::set` | services: `ProgressWorld::set_progress_flag(&mut self, flag: GameFlag)` |
| `learn_ability_announced` | `func_800C7074` | `subsystems::progress::learn_ability_announced` | services: `ProgressWorld::learn_ability_announced(&mut self, ability: AbilityId, learned: i32)` |
| `ground_height_below` | `func_800BED50` | `world::spatial::map_query::ground_height_below` | services: `ground_height_below` (the port item's name) |
| `map_segment_hit` | `func_800BEF00` | `world::spatial::map_query::map_segment_hit` | services: `map_segment_hit( &mut self, from: &Vec3, to: &mut Vec3, normal: &mut Vec3, skip: SurfaceFlags, ) -> Option<TriangleHit>` (as `BillDrillServices`, `CannonServices`, `OnionPlatformServices`, x3) |
| – | `func_800CD08C` | `world::spatial::zones::random_point_in_territory` | services: `random_point_in_territory` (the port item's name) |
| – | `func_800BA22C` | `bt_render::particles::emitter::Emitter::spawn` | services: `spawn_particles(&mut self, emitter: EmitterId, count: i32)` (as `BreakServices`, `JiggyServices`, x2) |
| `set_velocity_box` | `func_800BA930` | `bt_render::particles::emitter::EmitterSettings::set_velocity_box` | services: `configure_emitter(&mut self, emitter: EmitterId, setting: EmitterSetting)` (as `BreakServices`) |
| `create_from_script` | `func_800BBCB8` | `bt_render::particles::script::create_from_script` | services: `create_from_script( &mut self, position: &Vec3, point: Option<&Vec3>, scale: f32, count: i32, script: ParticleScriptRef, )` (as `BreakServices`, `LinkGrillsServices`, `WashingMachineSwitchServices`, x4) |

## 3. State (ids T)

- **T2 `RoystenData`** (ROM): the animation table, the approach rules
  (5c-5's `ApproachRules`), the framing, the trail script.

## 4. Types (ids T)

```rust
/// T1. The local block.
pub struct RoystenLocal { pub target: Vec3, pub base_scale: f32, pub start: Vec3, pub water_y: f32 }
pub mod states { /* WAITING 1, MET 2, RESTING 3, HOPPING 4, PICKED_UP 5,
    CARRIED 6, THROWN 7, LANDED 8, REWARD 9, FADING 10 */ }
```

## 5. Functions (ids F)

| Id | Original | Rust item | Kind | Row | |
|---|---|---|---|---|---|
| F1 | `chgoldfish_entrypoint_0` | `roysten_entry`, `roysten_info` | ported | C1 | fixed |
| F2 | `func_80800000_chgoldfish` | `first_update` | ported | C2 | fixed |
| F3 | `func_8080009C_chgoldfish` | `update` | ported | C3 | fixed |
| F4 | `func_808004AC_chgoldfish` | `on_message` | ported | C4 | fixed |
| F5 | `func_808005F0_chgoldfish` | `set_state` | ported | C5 | fixed |
| F6 | `func_80800924_chgoldfish` | `trail` | ported | C6 | fixed |
| F7 | `func_80800964_chgoldfish` | `splash(world, position)` | ported | C7 | fixed |
| F8 | `func_80800AB4_chgoldfish` | `hop(world, actor, start, end, out, duration, height) -> f32` | ported | C8 | fixed |
| F9 | `func_80800BA8_chgoldfish` | `snap_to_floor(world, point: &mut Vec3) -> bool` | ported | C9 | fixed |

9 originals, all ported. Bundle `RoystenWorld`: ActorWorld,
ContentWorld, ProgressWorld, PlayerWorld, TalkWorld, ApproachWorld,
DialogCameraWorld, SpatialWorld, PhysicsWorld, SoundWorld, MusicWorld,
RenderWorld, WaterFxWorld, FrameworkWorld, EngineWorld.

## 6. The cut

`roysten.rs` (module name by the character; the TU is `gold/fish.c`).

## 7. Idioms

- C8 takes the local block's points by value and writes the position
  through the world (no aliasing of the block and the actor, O8).
- C9's lowered point on a miss is kept (observable at the first update).

## 8. Names (ids N)

N1 flags 0x1BF, 0x1DA, 0x51E, 0x648, 0x649. N2 texts 0x15BF, 0x15C0,
0x15C2..0x15C5; voice 0x67. N3 ability 0x30. N4 jingle 0xE. N5 surface
kind 4 (water). N6 form 1.

## 9. For the specification and the adapter

- C5(7): the four tries and their order; the no-water outcome.
- C3: the random draws.
- C9: the miss's lowered point.

## 10. Considered and rejected

- Dropping C8's unread timer result: kept (the step is the effect).

## 11. Open questions

None of its own.
