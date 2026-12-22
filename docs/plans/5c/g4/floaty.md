# Plan: `actors::npc::floaty` (from `ch/floaty.c`, decomp `dd255b2`)

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

> **Plan check 5c-4 (2026-12-22):** §2 names in full and the heading
> gives the TUs; §2.1 gives main's items of the calls (where a row's
> word differs, §2.1 wins); the rows' message names, flag views and
> callee words of the record's §4 now say main's. The marker's +0x20 is `centre.y`; `func_800FC618` is `start_track_unforced` (D-W5-91).
> Record `claude-workspace/wave5/coord/plancheck/PC_5c-4.md`.

Group conventions: `chuffy.md` §0 (5c-4). 12 functions; 405 lines.

## 1. Summary

Floaty (kind 0x486, `chfloaty_entrypoint_1`): an egg (model 0x923) the
player carries; when it hatches (`DONE_WITH_EGG`) a second actor of the same kind
spawns as the hatchling (model 0x924), grows with a wobble, comments
(texts 0x1431..0x1433) and becomes a taxi-pack passenger (4c g6; the
passenger slot is the variant − 0x25, its flag the variant + 0x320). Near
the player a music layer (track 0x1C) fades in. The C's own comment says
the kind is not fully understood; the plan follows the code.

## 2. Contract (ids C)

Local block: the landing point (words 0..2), the landing timer (word 3),
the start point (words 4..6) (T1). The variant (`placement_value`,
§0.3) is 50..52 in the rows the C indexes (G1).

| Id | Original | Reads / writes | Calls, in order | Raw values | Domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|
| C1 | `chfloaty_entrypoint_0` | – | – | the passenger handlers (`floaty::passenger_handlers`: C2, C3; §0.5) | – | the taxi pack's table | – |
| C2 | `func_8080000C_chfloaty` (pick a point) → 1 | – | – | – | – | – | the arguments |
| C3 | `func_80800020_chfloaty` (place) | – | `queue_spawn_passenger(spawn_passenger, point, the three words, a, b)` [`_chbaddiesetup_entrypoint_6`, 4a g2; 4c g6's `spawn_passenger`] | the words passed as the C reads them | – | – | – |
| C4 | `func_8080007C_chfloaty` (taxi event) | scale, state | `set_scale(1.0)` (K&R bits, §0.2); `taxi_state(argument)` (F1; Q-5c4-1): `STORED` → C7(4 if flag variant + 0x320 else 1); `DROPPED`, `DELIVERED`, `FLYING` → C7(6); else nothing | – | the taxi states | – | – |
| C5 | `func_80800118_chfloaty` (update) | state, timer, scale, target yaw, pitch, local, alpha | 1: player := `player_holding(marker)`; some → `send_interrupt_from(player, 0x53, marker)`. 2: `has_passed(0.47)` → `defer_message(0)`, `play_packed_positional_sound(sound word, position, range word)` [`func_800C4140`]; `is_stopped` → `mark_for_deletion(marker)`. 3: `step_timer_or_expire(target_pitch)` (the pitch as a timer, T25) → flag 0x340 clear → set it, `start_dialog(marker, 0x1431, 0xE, position, 0x6F)`; C7(4); else: s := `remap_clamped(pitch, 1.5, 0, 0.01, 1)`, a := remap(1.5, 0.75 → 0, 1), b := remap(0.75, 0 → 0, 1); s += \|sin(s × 720)\| × 0.25, a, b += \|sin(× 180)\| × 2; bones := `bone_overrides_of(marker, 8)` [`func_8010262C`, provisional]: some → `set_bone_scale(bones, id, −1, v, v, v)` [`func_800E0B8C`] for bones 0x2A (a), 0x2D (b), 0x30 (a), 0x33 (b), 0x39 (a), 0x3C (b), 0x3F (a), 0x36 (b) in this order; scale := s. Then C9(1), `func_8010C964(actor)` (4a g3, provisional `face_draw_update`). 4: `has_transformation_in(main, 10)` → flag 0x6DD else 0x6DE: clear and `player_in_range(position, 500, 0)` [`_subaddiedialog_entrypoint_4`] → set it, `start_dialog(0x1432 / 0x1433)`; `target_yaw := yaw_to_player`; `turn_yaw_damped(0.1, 0.5, 8)`; `func_8010C964`; C9(1). 6: `step_timer_or_expire(word 3)` → `reset_activity_radius(actor, false)`, `restore(actor, slot)` (`_subaddietaxi_entrypoint_5`), C7(4); else word 3 ≥ 7 → u := `remap(word 3, 8, 7, 0, 1)` [`func_800F12D4`]; scale := u / 2 + 0.5; position := `lerp(start, landing, u)`; y += sin(u × 180) × 100. Word 3 < 1 → alpha := remap(word 3, 1, 0, 255, 0) as a byte; `func_8010C964`; C9(1) | the alpha truncated to `i32`, stored as a byte | states 1..4, 6, other (nothing; 5) | – | – |
| C6 | `func_80800B68_chfloaty` (pick-up distance) → `f32` | – | variant − 0x32: 0, 1, 2 → 15; else 1000 | – | the variants | – | – |
| C7 | `func_808006AC_chfloaty` (set state) | state, flags, model, local | 1: `set_prop_flag` twice (the C calls it twice), `set_model(0x923, the marker's animation word)` [`func_80103140`], `set_scale(1.0)`. 2: set flag variant + 0x320; `clear_prop_flag`; `set_collidable(false)`; `throw_from(main, row (variant − 50))` [`func_800F77E8`; G1]. 3: `invalidate_floor`; target pitch := 1.5; model 0x924; yaw := `yaw_to_player`; C9(10); y := `floor_height(position, 1000, −1000, 0)` [`func_800C6920`] + 100. 4: `invalidate_floor`; `clear_prop_flag`; model 0x924; scale 1; y := floor + 100. 5: `send_interrupt_with_value(main, 0x6E, C6)` [`func_800F7C0C`]. 6: `TaxiPack::set_state(slot, LANDING)` (F7); landing := `point_along_yaw(yaw, 300)` + position; landing.y := floor(landing) + 100; start := position; word 3 := 8; `reset_activity_radius(actor, true)`. Then `play_animation(state)` | – | states 1..6 | – | – |
| C8 | `func_8080090C_chfloaty` (message hook) | state | `DONE_WITH_EGG`: state ≠ 2 → C7(2); 1. `PASSENGER_ID`: C4; 1. `TOUCHED`: flag variant + 0x320 and `can_pick_up(actor, slot)` → C7(5); 1. `PRE_DRAW`: `standard_pre_draw`; state 1 → `set_part_selector(3, 1)` [`func_800DF744`]; 2 → (3, 2); 1. `AFTER_LOOP`: spawned := `spawn_at_point(0x486, position, yaw as i32)` with the re-read (§0.2; G2); C7(spawned, 3); its variant := ours; 1. `ACTIVATED`: `claim(actor, slot, floaty_passenger_handlers, 1)` → `set_scale(1.0)`, C7(4 if the flag else 1); else presentation bit 5 (§0.3) → `mark_for_deletion(marker)`, 1; then the marker's model 0x924 → `set_collision_scale(0.5)` (K&R bits), the marker's `i16` at +0x20 := −80 (Q-5c4-3); 1. Others 0 | the yaw truncated to `i32` | each message | – | – |
| C9 | `func_80800BD8_chfloaty` (sparkle) | – | `frame_tick(1)` [`func_8001210C`, provisional] → emitter := `new_emitter_of(0x1C)` [`func_800B5BE4`]; `emitter_preset(emitter, position, position, 1.0, sparkle script)`; `emit(emitter, count)`; always C11 | K&R: the actor as a word, its position as the word + 4; 1.0 as bits | – | – | – |
| C10 | `func_80800C4C_chfloaty` (on remove) | `kind_latch_2` | bit 19 → `fade_track(0x1C, 0, 2000)` [`func_800FCAE0`], `stop_track_at_zero(0x1C)` [`func_800FCA90`], bit := 0 | – | – | – | – |
| C11 | `func_80800CA0_chfloaty` (music) | `kind_latch_2` | d := `squared_distance_to_player`; d > 250000: bit 19 → fade to 0 over 2000, stop, bit := 0. Else v := `remap_clamped(d, 0, 250000, 22000, 0)` as `i32`: bit 19 → `fade_track(0x1C, v, 2000)`; else `start_track_unforced(0x1C, v)` [`func_800FC618`], bit := 1 | the volumes truncated to `i32` | – | – | – |
| C12 | `chfloaty_entrypoint_1` | – | – | the descriptor (`floaty_info`): update C5, `follow_path`, `draw_with_message_setup` [`func_801018A4`], on-remove C10, message C8 | – | the registry's row | – |

G rows: **G1** C7(2) a variant outside 50..52 indexes past the three
player rows: "floaty: no player row for the variant". **G2** C8 the spawn
fails (the C uses the result unchecked): "floaty: hatchling not spawned".

Exceptions: none to O6/O7. O9: no stop points.

### 2.1 Main items of the calls (plan check 5c-4, 2026-12-22)

Reach by rule 19a (as 5c-11's §2.1): **direct** for pure functions,
`Actor`/`Framework` methods and items bound by `ActorWorld`; else a
method of `FloatyServices` with the name and signature given
(a world trait's name first, then a content precedent's, else the port
item's). The first column is the rows' word where a row names the
callee next to its original (–: the rows name it otherwise); where a
row's word differs, §2.1 wins. The taxi calls are 5a `battery`'s services names (`taxi_state`, `taxi_claim`, …; §0.5 of `chuffy.md`); `func_800FC618` is `start_track_unforced` (D-W5-91).

| Plan word (rows) | Original | Main item | Reach |
|---|---|---|---|
| – | `func_800EFE50` | `bt_core::math::geometry::lerp` | direct |
| – | `mlAbsF` | `bt_core::math::scalar::abs_f32` | direct |
| – | `func_800F10B4` | `bt_core::math::scalar::remap_clamped` | direct |
| – | `func_800F12D4` | `bt_core::math::scalar::remap_cosine_eased` | direct |
| – | `func_80013970` | `bt_core::math::trig::sin_degrees` | direct |
| – | `func_800EF04C` | `bt_core::math::vec3::add_assign` | direct |
| – | `func_800EE7F8` | `bt_core::math::vec3::copy` | direct |
| – | `func_800EEB9C` | `bt_core::math::vec3::set_xz_direction` | direct |
| – | `func_8010A3E8` | `actors::framework::array::Actor::set_collision_scale` | direct (through `ActorWorld`) |
| – | `func_80102FDC` | `actors::framework::body::Actor::set_scale` | direct (through `ActorWorld`) |
| – | `_subaddieDll_entrypoint_4` | `actors::framework::kit::util::reset_activity_radius` | direct; a services method `reset_activity_radius(&mut self, actor: ActorIndex, everywhere: bool)` where the case cannot hold the kind's descriptor (D-W5-52, 5a `jinjo`, `bubble_elevator`) |
| – | `func_800FFA88` | `actors::framework::manager::Framework::mark_marker_for_deletion` | direct (through `ActorWorld`) |
| – | `func_8010A624` | `actors::framework::markers::clear_prop_flag` | direct |
| – | `func_8010A570` | `actors::framework::markers::set_collidable` | direct |
| – | `func_8010A63C` | `actors::framework::markers::set_prop_flag` | direct |
| – | `func_8010C710` | `actors::framework::player_sense::squared_distance_to_player` | direct (through `ActorWorld`) |
| – | `func_8010CD28` | `actors::framework::player_sense::yaw_to_player` | direct (through `ActorWorld`) |
| – | `func_80102BAC` | `actors::framework::rotation::Actor::turn_yaw_damped` | direct (through `ActorWorld`) |
| – | `func_80108528` | `actors::framework::spawn::spawn_at_point` | direct |
| `bone_overrides_of` | `func_8010262C` | `ClearBoneMatrixVariant::bone_overrides_of` | services: `bone_overrides_of(&mut self, marker: MarkerId, capacity: u32) -> Option<BoneOverridesRef>` (as `SuperstashServices`) |
| `floor_height` | `func_800C6920` | `CollisionEnv::floor_height_or_default` | services: `floor_height_or_default` (the port item's name) |
| `fade_track` | `func_800FCAE0` | `bt_audio::music::tracks::Music::fade_track` | services: `MusicWorld::fade_track(&mut self, track: i32, volume: i32, step: i32)` |
| – | `func_800FC618` | `bt_audio::music::tracks::Music::start_track_at` | services `start_track_unforced(&mut self, track: i32, volume: i32)` (D-W5-91) |
| `stop_track_at_zero` | `func_800FCA90` | `bt_audio::music::tracks::Music::stop_track_at_zero` | services `stop_track_at_zero(&mut self, track: i32)` (as `ControlZoneServices`, `TickerServices`, `PauseMenuServices`, `AppearServices`, `MagicServices`; 5a `jiggy`'s `stop_track_when_silent` is the odd one) |
| `play_packed_positional_sound` | `func_800C4140` | `bt_audio::sfx::SoundSources::play_packed_positional` | services: `SoundWorld::play_packed_positional_sound( &mut self, packed_sound: i32, position: &Vec3, packed_distances: i32, )` |
| `frame_tick` | `func_8001210C` | `bt_core::time::FrameCounter::masked` | services: `EngineWorld::frame_counter(&self) -> &FrameCounter` |
| – | `func_800D90A4` | `bt_core::time::FrameTime::step_timer_or_expire` | services: `step_timer_or_expire(&mut self, timer: &mut f32) -> bool` (as `BillDrillServices`, `CrashMatServices`, `FootwearServices`, x5) |
| – | `func_80101E14` | `actors::framework::animation::playback::has_passed` | services: `has_passed(&mut self, actor: ActorIndex, time: f32) -> bool` (as `BeehiveServices`, `SwitchServices`, `WarpSiloServices`, x3) |
| – | `func_80101DDC` | `actors::framework::animation::playback::is_stopped` | services: `is_stopped(&mut self, actor: ActorIndex) -> bool` (as `IceCubeServices`, `SwitchServices`, `TntServices`, x3) |
| – | `func_80102424` | `actors::framework::animation::playback::play_animation` | services: `play_animation(&mut self, actor: ActorIndex, index: AnimationIndex)` (as `BatteryServices`, `BeehiveServices`, `CannonServices`, x10) |
| `queue_spawn_passenger` | `_chbaddiesetup_entrypoint_6` | `actors::framework::deferred::DeferredCalls::push` | services `queue_spawn_passenger(&mut self, words: &[u32; 6])` (5a `battery`'s name) |
| – | `func_80104580` | `actors::framework::floor::FloorRecords::invalidate_floor` | services: `invalidate_floor` (the port item's name) |
| – | `_subaddiedialog_entrypoint_11` | `actors::framework::kit::talk::start_dialog` | services: `start_dialog( &mut self, owner: Option<MarkerId>, dialog: u32, options: u32, camera_target: &Vec3, argument: i16, ) -> u32` (as `BatteryDoorServices`, `BubbleElevatorServices`, `JiggyServices`, x9) |
| `player_in_range` | `_subaddiedialog_entrypoint_4` | `actors::framework::kit::talk::talk_button` | services: `talk_button(&mut self, point: Option<&Vec3>, range: i32, classes: TalkClasses) -> i32` (as `DumbwaiterServices`, `WarpPadServices`, x2) |
| `set_model` | `func_80103140` | `actors::framework::model::set_model` | services: `set_model(&mut self, actor: ActorIndex, model: u16, animation: u16) -> u16` (as `BatteryDoorServices`, `DinoSwitchesServices`, `EntranceSwitchesServices`, x7) |
| – | `func_801015D0` | `actors::framework::model_draw::standard_pre_draw` | services: `standard_pre_draw` (the port item's name) |
| – | `func_80108B04` | `actors::framework::spawn::defer_message` | services: `defer_message(&mut self, actor: ActorIndex, argument: u32)` (as `BillDrillServices`, `FlightPadServices`, `JiggyServices`, x5) |
| – | `func_800CB698` | `actors::player::abilities::taxi_pack::TaxiPack::set_state` | services: `set_state` (the port item's name) |
| – | `func_800CB3E0` | `actors::player::abilities::taxi_pack::TaxiPack::state` | services: `taxi_state(&mut self, slot: usize) -> TaxiState` (5a `battery`'s name; `TaxiPack::state`) |
| – | `_subaddietaxi_entrypoint_2` | `actors::player::abilities::taxi_pack::can_pick_up` | services: `taxi_can_pick_up(&mut self, actor: ActorIndex, slot: usize) -> bool` (5a `battery`) |
| – | `_subaddietaxi_entrypoint_13` | `actors::player::abilities::taxi_pack::claim` | services: `taxi_claim(&mut self, actor: ActorIndex, slot: usize, passenger: PassengerRef, events: TaxiEvents) -> bool` (5a `battery`) |
| – | `_subaddietaxi_entrypoint_5` | `actors::player::abilities::taxi_pack::restore` | services: `taxi_restore(&mut self, actor: ActorIndex, slot: usize) -> bool` (5a `battery`) |
| – | `_subaddietaxi_entrypoint_16` | `actors::player::abilities::taxi_pack::spawn_passenger` | services: `spawn_passenger` (the port item's name) |
| – | `func_800F64A4` | `actors::player::api::queries::has_transformation_in` | services: `PlayerWorld::has_transformation_in( &mut self, player: PlayerSlot, transformations: TransformationMask, ) -> bool` |
| – | `func_800F54E4` | `actors::player::party::roster::Players::main` | services: `PartyWorld::main_player(&mut self) -> PlayerSlot` |
| – | `_plsu_entrypoint_3` | `actors::player::party::roster::Players::slot_standing_on` | services: `PartyWorld::player_standing_on(&mut self, marker: MarkerId) -> PlayerSlot` |
| – | `func_800F7BC8` | `actors::player::state_machine::requests::send_interrupt_from` | services: `send_interrupt_from( &mut self, player: PlayerSlot, interrupt: InterruptId, marker: Option<MarkerId>, )` (as `StopNSwopServices`) |
| `send_interrupt_with_value` | `func_800F7C0C` | `actors::player::state_machine::requests::send_interrupt_with_value` | services: `send_interrupt_with_value( &mut self, player: PlayerSlot, interrupt: InterruptId, value: f32, ) -> InterruptReply` (as `FootwearServices`) |
| `throw_from` | `func_800F77E8` | `actors::player::state_machine::requests::throw_from` | services: `throw_from( &mut self, player: PlayerSlot, point: &Vec3, speed: f32, fall: f32, hard: bool, ) -> bool` (as `BillDrillServices`) |
| – | `func_8010C964` | `subsystems::physics::push_out::push_main_player_out_of_actor_sphere` | services: `push_main_player_out_of_actor_sphere` (the port item's name) |
| – | `func_800DA298` | `subsystems::progress::GameFlags::get` | services: `ProgressWorld::progress_flag(&mut self, flag: GameFlag) -> bool` |
| – | `func_800DA544` | `subsystems::progress::GameFlags::set` | services: `ProgressWorld::set_progress_flag(&mut self, flag: GameFlag)` |
| `set_bone_scale` | `func_800E0B8C` | `bt_render::model::bone_overrides::BoneOverrideList::add` | services: `add` (the port item's name) |
| – | `func_800DF744` | `bt_render::model::settings::DrawSettings::set_part_selector` | services: `set_part_selector(&mut self, part: i32, value: i32)` (as `BobPanelServices`, `BreakServices`, `HoneyServices`, x6) |
| – | `func_800BA22C` | `bt_render::particles::emitter::Emitter::spawn` | services: `spawn_particles(&mut self, emitter: EmitterId, count: i32)` (as `BreakServices`, `JiggyServices`, x2) |
| – | `func_800BABB8` | `bt_render::particles::script::run_script` | services: `run_particle_script( &mut self, emitter: EmitterId, position: Option<&Vec3>, point: Option<&Vec3>, scale: f32, script: ParticleScriptRef, ) -> EmitterId` (as `BreakServices`, `JiggyServices`, `PerspexBoxServices`, x4) |
| `new_emitter_of` | `func_800B5BE4` | `bt_render::particles::shared_emitters::SharedEmitterCache::move_slot_emitter` | services: `slot_emitter(&mut self, slot: usize) -> EmitterId` (as `CannonServices`, `SwappyServices`, x2) |

## 3. State (ids T)

- **T2 `FloatyData`** (ROM): the animation table, the three player rows
  (`[Vec3; 3]`), the sparkle script.

## 4. Types (ids T)

```rust
/// T1. The local block.
pub struct FloatyLocal { pub landing: Vec3, pub timer: f32, pub start: Vec3 }
pub mod states { /* EGG 1, HATCHING 2, GROWING 3, WAITING 4, PICKED_UP 5, LANDING 6 */ }
pub const MUSIC_TRACK: u16 = 0x1C; // MusicWorld's track id type where bt_audio names one
```

## 5. Functions (ids F)

| Id | Original | Rust item | Kind | Row | |
|---|---|---|---|---|---|
| F1 | `chfloaty_entrypoint_0` | `floaty::passenger_handlers()` | ported | C1 | fixed |
| F2 | `func_8080000C_chfloaty` | `pick_passenger_point` | ported | C2 | fixed |
| F3 | `func_80800020_chfloaty` | `place_passenger` | ported | C3 | fixed |
| F4 | `func_8080007C_chfloaty` | `taxi_event(world, actor, argument)` | ported | C4 | fixed |
| F5 | `func_80800118_chfloaty` | `update` | ported | C5 | fixed |
| F6 | `func_80800B68_chfloaty` | `pick_up_distance(world, actor) -> f32` | ported | C6 | fixed |
| F7 | `func_808006AC_chfloaty` | `set_state` | ported | C7 | fixed |
| F8 | `func_8080090C_chfloaty` | `on_message` | ported | C8 | fixed |
| F9 | `func_80800BD8_chfloaty` | `sparkle(world, actor, count)` | ported | C9 | fixed |
| F10 | `func_80800C4C_chfloaty` | `on_remove` | ported | C10 | fixed |
| F11 | `func_80800CA0_chfloaty` | `proximity_music` | ported | C11 | fixed |
| F12 | `chfloaty_entrypoint_1` | `floaty_entry`, `floaty_info` | ported | C12 | fixed |

12 originals, all ported. Bundle `FloatyWorld`: ActorWorld, ContentWorld,
ProgressWorld, PlayerWorld, TalkWorld, SpatialWorld, SoundWorld,
MusicWorld, RenderWorld, FrameworkWorld, EngineWorld, TaxiWorld.

## 6. The cut

`floaty.rs`.

## 7. Idioms

- C5 state 3: the target pitch is a timer (T25/T26); a view
  `growth_timer()` over the field (O3).
- C9: K&R's word actor as `ActorIndex` (§0.2).

## 8. Names (ids N)

N1 models 0x923 (egg), 0x924 (hatchling). N2 flags 0x340, 0x6DD, 0x6DE,
the variant + 0x320. N3 texts 0x1431..0x1433, voice 0x6F. N4 interrupts
0x53 (hold), 0x6E (pick up). N5 track 0x1C. N6 form 10.

## 9. For the specification and the adapter

- C5: the wobble's bone order; C11's volume formula's inputs.
- C8: the spawn's re-read and the copied variant.
- G1, G2: their inputs.

## 10. Considered and rejected

- Merging C10 into C11: two originals, two hooks (on-remove and update).

## 11. Open questions

None of its own; Q-5c4-1 (the taxi state) and Q-5c4-3 (the marker's
+0x20) apply.
