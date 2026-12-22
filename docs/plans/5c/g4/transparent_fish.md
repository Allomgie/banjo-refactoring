# Plan: `actors::npc::transparent_fish` (from `ch/transparentfish.c`, decomp `dd255b2`)

> **Erratum (2026-12-19, wave-6 answers):** Bottles' revenge (6-3) is the only sender of messages 1, 2 and 0x97, so they are global `Message` constants (P1-01, Q-63-1, Q-63-3): `RESUME` → `Message::POSSESSED` (1); `RESPAWN` → `Message::RELEASED` (2). The provisional module constants are not declared; the first porter who needs one adds it to 4a's `impl Message` under the global name.

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

> **Plan check 5c-4 (2026-12-22):** §2 names in full and the heading
> gives the TUs; §2.1 gives main's items of the calls (where a row's
> word differs, §2.1 wins); the rows' message names, flag views and
> callee words of the record's §4 now say main's. Territory bit 16 has no accessor on main (D-W5-70, D-W5-78; record M-5c4-1).
> Record `claude-workspace/wave5/coord/plancheck/PC_5c-4.md`.

Group conventions: `chuffy.md` §0 (5c-4). 12 functions; 459 lines.

## 1. Summary

The see-through fish of Jolly Roger's Lagoon (kind 0x295,
`chtransparentfish_entrypoint_0`; the decomp's comment says "probably
Seemee"): each fish carries an item inside its body (a collectible or an
actor), assigned once per save by a seeded shuffle over the fish markers
(flags 0x6C0, 0x6C1; 0x9F4 marks the shuffle done for the map visit). A
fish wanders its territory volume or is steered (lifecycle bit 29), blows
bubbles and pushes the player away unless the player attacks with move
0x14. The item follows the fish's bone 4 while the fish is drawn.

## 2. Contract (ids C)

Local block (T1): the bubble origin (words 0..2, bone 5's point), the
speed (3), the roll target (4), the section (5, an integer stored as a
float), the target speed (7). Data block 0 is the kit's `ActorLink` to
the item (4a g3). The shuffle table is Content state (T2, the C's BSS).

| Id | Original | Reads / writes | Calls, in order | Raw values | Domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|
| C1 | `chtransparentfish_entrypoint_0` | – | – | the descriptor (`transparent_fish_info`): update C4, `follow_path`, draw C5, on-remove C8, first update C3, message C6, the descriptor's extra table (T3) | – | the registry's row | – |
| C2 | `func_80800000_chtransparentfish` (wander) | target pitch, target yaw, timer, word 7 | v := `territory_volume(group − 1, volume − 1)` [`func_800CC63C`, 4b; the volume view, Q-5c4-3]; y ≥ v.y + v.half_height → clamped, `set_target_pitch(355)`; y ≤ v.y − half → clamped, `set_target_pitch(5)`; not `stays_in_territory_after(actor, target yaw as i32, (scale × 3 × speed) as i32)` [`_subaddieDll_entrypoint_11`] → `set_target_yaw(yaw_towards(v's point))`, timer := `random_float(1, 3)`; else timer −= `frame_time()`; ≤ 0 → timer := random(1, 3); word 7 := random(105, 150); not clamped → `set_target_pitch(random(−8.333333, 8.333333))`; turn := random(−35, 35); `yaw_reached` → `set_target_yaw(yaw + turn)` | the `i32` truncations | – | `random_float` (the turn is drawn also when the yaw is not reached) | – |
| C3 | `func_808002B8_chtransparentfish` (first update) | flags, `kind_value`, words 3, 5, 7 | flag 0x9F4 clear → set it, C10; `kind_value := C12(the actor's marker id)` (ids +0x6C bits 31..21, Q-5c4-3); speed := 150; word 7 := 150; word 5 := `section_of(actor)` [`_subaddiesect_entrypoint_1`] as `f32` | C12's −1 (an unassigned row) stored in the 9-bit field | – | – | – |
| C4 | `func_80800348_chtransparentfish` (update) | local, timer, rotation, targets | `follow_section(actor, word 5 as i32, 11)` [`_subaddiesect_entrypoint_0`]; C9(None, `drawn_this_frame`); `attack_on(main, marker)` ≠ 0x14 → big := `func_800F690C(main)` (4c, provisional `is_large`); h := `height(actor)` [`func_80103EAC`]; p := (x, y + (0.5 if big else 0.25) × h, z); `push_out(p, 0, (0.75 or 0.5) × h, 30)` [`_sudeflect_entrypoint_0`]. `has_passed(0.01)` and `yaw_reached` → e := `new_emitter(10)`; `emitter_preset(e, words 0..2, None, scale, bubble script)`; `set_velocity_cone(e, pitch, yaw − 35, speed × 1.1, pitch, yaw + 35, speed + speed)`; `emit(e, 10)`. State 1: lifecycle bit 29 (Q-5c4-3) → C7, `set_duration(remap_clamped(speed, 0, 300, 3, 1.5))`; else C2, `turn_yaw_damped(0.05, 0.05, 4)`, `turn_pitch_damped(0.05, 0.01, 0.5)`, speed := `approach_value(speed, word 7, 2)`, `move_actor_or_stay(actor, 0x26, 0x10)` [`func_8010BA80`, 4a, provisional] → target yaw += 10; word 4 := `clamp_abs(angle_diff(yaw, target yaw) × 0.5, 15)` [`func_800F1DCC`, `func_800F0DC0`]; roll := `approach_angle(roll, word 4, 0.01, 0.005, 0.1)` | the cone's `i16` and `i32` truncations (the C's casts) | state 1, other (nothing) | – | – |
| C5 | `func_80800690_chtransparentfish` (draw) | words 0..2 | `standard_draw`; `drawn_this_frame` → `bone_point(drawn_model(), 5, &mut words 0..2)` [`func_800DBEFC`, `func_80104130`]; row := `kind_value`; the row's item (rows 1..12, else 0) ≠ 0 → `bone_point(…, 4, &mut p)`; p.y += the row's offset; C9(Some(p), true) | – | rows 0..12, other | – | – |
| C6 | `func_8080078C_chtransparentfish` (message hook) | the item, the link | `AFTER_LOOP`: by the row's item: 0x21F → `collected_state(0x26, 1)` [`func_800D0B68`, P1-24] → 0; else item := `actor_of(spawn_collectible_at(0x26, 1, position, 3, marker))` [`func_800D10D4`]; 0x136 → (0xB, 4); 0x220 → (0xA, 2); other ids → item := `spawn_at_point(id, position, 0)` [G1]; on the item: `marker_fixed`, behaviour bit 20, territory bit 16 and lifecycle bit 31 cleared (§0.3, Q-5c4-3); fish := `actor_of(marker)` (the re-read, §0.2); `link_set(block 0, item's marker)` [`_subaddielink_entrypoint_1`]; C9(fish position, false); item scale := the row's percent / 100 × fish scale (rows 1..12) else 0; 1. `RESUME` (1, provisional, Q-5c4-7; sender: Bottles' revenge (`ch/evilspirit.c`, wave 6, 6-3); names settled with 6-3 (P4-09)): `play_animation(1)`; 1. `RESPAWN` (2, provisional, as `RESUME`): `set_respawn_state(actor, 1)`; 1. `ACTIVATED`: `link_target(block 0)` [`_subaddielink_entrypoint_3`] none → `defer_message(0)`; 1. Others 0 | – | each message; rows | – | – |
| C7 | `func_80800204_chtransparentfish` (steered) | speed | t := `steer_by_stick(actor)` [`_subaddiejoy_entrypoint_3`] × 300; `turn_yaw_damped(0.5, 0.5, 5)`; speed ≤ t → speed := t; else speed −= speed × 0.02, < 30 → 0; `move_actor_or_stay(actor, 0x200006, 0x20)` (unread) | – | – | – | – |
| C8 | `func_80800B30_chtransparentfish` (on remove) | flag | `clear_progress_flag(0x9F4)` [`func_800DA524`] | – | – | – | the argument |
| C9 | `func_80800AC4_chtransparentfish` (move the item) | the item | item := `link_actor(block 0)` [`_subaddielink_entrypoint_4`]; some → position given → item position := it; item `visible := visible` | – | – | – | – |
| C10 | `func_80800B60_chtransparentfish` (shuffle) | T2, flags, the RNG | rows 0..19 := (0, −1, −1); n := `props_with_id(0x295, &mut markers, 20)` [`_gccubesearch_entrypoint_9`]; row i := (marker i's id, `prop_variant(marker i)` [`_gspropctrl_entrypoint_8`] − 50); the double loop swaps the marker ids only (the variants stay); seed := flag 0x6C0 → `progress_value(0x6C1, 8)` [`func_800DA564`]; else `random_int(0, 256)`, `set_progress_value(0x6C1, seed, 8)` [`func_800DA7A8`], set 0x6C0; saved := `rng_state()` [`func_800DC090`]; `seed_rng(seed)` [`func_800DC324`]; until C11(n): j := `random_int(0, n)`; row j's item unassigned → := row (next)'s variant, next += 1; `seed_rng(saved)` | – | n 0..20 | the RNG (seeded) | – |
| C11 | `func_80800E10_chtransparentfish` (all assigned) → `bool` | T2 | every row < n has an item ≠ −1 | – | n 0..20 | – | – |
| C12 | `func_80800EE0_chtransparentfish` (item of a marker) → `i32` | T2 | the first of the 20 rows whose marker equals the argument: its item; none → 0 | the C's unrolled scan (four rows a step) | – | – | – |

G rows: **G1** C6 the row's item is 0 or the spawn fails (the C writes
the item's bytes unchecked): "transparent_fish: no item spawned".

Exceptions: none to O6/O7. O9: no stop points.

### 2.1 Main items of the calls (plan check 5c-4, 2026-12-22)

Reach by rule 19a (as 5c-11's §2.1): **direct** for pure functions,
`Actor`/`Framework` methods and items bound by `ActorWorld`; else a
method of `TransparentFishServices` with the name and signature given
(a world trait's name first, then a content precedent's, else the port
item's). The first column is the rows' word where a row names the
callee next to its original (–: the rows name it otherwise); where a
row's word differs, §2.1 wins. Messages 1 and 2 are `POSSESSED` and `RELEASED` (the 2026-12-19 erratum).

| Plan word (rows) | Original | Main item | Reach |
|---|---|---|---|
| `angle_diff` | `func_800F1DCC` | `bt_core::math::angle::signed_angle_difference` | direct |
| – | `func_800F1FF0` | `bt_core::math::angle::turn_towards_damped` | direct |
| – | `func_800F15F8` | `bt_core::math::scalar::approach` | direct |
| – | `func_800F0DC0` | `bt_core::math::scalar::clamp_symmetric` | direct |
| – | `func_800F10B4` | `bt_core::math::scalar::remap_clamped` | direct |
| – | `func_800EE7F8` | `bt_core::math::vec3::copy` | direct |
| – | `func_800EFA4C` | `bt_core::math::vec3::set` | direct |
| – | `func_80100094` | `actors::framework::array::Actor::local_data` | direct: `block`/`block_mut` of the kind's state (5-0 §3.6) |
| – | `func_80106790` | `actors::framework::array::ActorArray::of_marker` | direct (through `ActorWorld`) |
| – | `func_80102950` | `actors::framework::rotation::Actor::set_target_pitch` | direct (through `ActorWorld`) |
| – | `func_80102924` | `actors::framework::rotation::Actor::set_target_yaw` | direct (through `ActorWorld`) |
| – | `func_80102C58` | `actors::framework::rotation::Actor::turn_pitch_damped` | direct (through `ActorWorld`) |
| – | `func_80102BAC` | `actors::framework::rotation::Actor::turn_yaw_damped` | direct (through `ActorWorld`) |
| – | `func_80102CCC` | `actors::framework::rotation::Actor::yaw_reached` | direct (through `ActorWorld`) |
| – | `func_80102D78` | `actors::framework::rotation::yaw_towards` | direct (a pure function of the `Actor`) |
| – | `func_80108474` | `actors::framework::spawn::spawn_at_point` | direct |
| – | `func_800DC178` | `bt_core::math::rng::Rng::next_float_in` | services: `next_float_in(&mut self, low: f32, high: f32) -> f32` (as `BatteryServices`, `BreakServices`, `FireTorchServices`, x5) |
| – | `func_800DC128` | `bt_core::math::rng::Rng::next_int_in` | services: `next_int_in(&mut self, low: i32, high: i32) -> i32` (as `BatteryServices`, `BillDrillServices`, `HoneyServices`, x4) |
| `rng_state` | `func_800DC090` | `bt_core::math::rng::Rng::next_u32` | services: `next_u32(&mut self) -> u32` (as `BillDrillServices`) |
| `seed_rng` | `func_800DC324` | `bt_core::math::rng::Rng::set_primary_seed` | services: `set_primary_seed(&mut self, seed: u32)` (as `BillDrillServices`) |
| – | `func_800D8FF8` | `bt_core::time::FrameTime::delta` | services `frame_delta(&mut self) -> f32` (content ×8; `DialogCameraWorld::frame_delta`) |
| – | `func_80101E14` | `actors::framework::animation::playback::has_passed` | services: `has_passed(&mut self, actor: ActorIndex, time: f32) -> bool` (as `BeehiveServices`, `SwitchServices`, `WarpSiloServices`, x3) |
| – | `func_80102424` | `actors::framework::animation::playback::play_animation` | services: `play_animation(&mut self, actor: ActorIndex, index: AnimationIndex)` (as `BatteryServices`, `BeehiveServices`, `CannonServices`, x10) |
| – | `func_80101CDC` | `actors::framework::animation::playback::set_duration` | services: `set_animation_duration(&mut self, actor: ActorIndex, duration: f32)` (as `FireTorchServices`) |
| `steer_by_stick` | `_subaddiejoy_entrypoint_3` | `actors::framework::kit::joy::steer_by_stick` | services: `steer_by_stick(&mut self, actor: ActorIndex) -> f32` (as `BatteryServices`) |
| `link_actor` | `_subaddielink_entrypoint_4` | `actors::framework::kit::link::TrackedActor::actor` | services: `actor` (the port item's name) |
| – | `_subaddielink_entrypoint_3` | `actors::framework::kit::link::TrackedActor::rebind` | services: `rebind` (the port item's name) |
| `link_set` | `_subaddielink_entrypoint_1` | `actors::framework::kit::link::TrackedActor::track` | services: `track` (the port item's name) |
| `follow_section` | `_subaddiesect_entrypoint_0` | `actors::framework::kit::section::SectionOptions::follow_section` | services: `follow_section(&mut self, actor: ActorIndex, section: i32, options: SectionOptions) -> bool` (as `BeehiveServices`, `GlowboServices`, x2) |
| `section_of` | `_subaddiesect_entrypoint_1` | `actors::framework::kit::section::section_of` | services: `section_of(&mut self, actor: ActorIndex) -> i32` (as `BeehiveServices`, `GlowboServices`, `MovePadsServices`, x5) |
| `stays_in_territory_after` | `_subaddieDll_entrypoint_11` | `actors::framework::kit::util::stays_in_territory_after` | services: `stays_in_territory_after` (the port item's name) |
| – | `func_80103EAC` | `actors::framework::metrics::scaled_model_radius` | services: `scaled_model_radius(&mut self, actor: ActorIndex) -> f32` (as `BatteryServices`, `BillDrillServices`, `BobPanelServices`, x6) |
| – | `func_80101870` | `actors::framework::model_draw::set_standard_draw` | services: `standard_draw(&mut self, actor: ActorIndex, list: &mut DisplayList)` (as `CannonServices`, `DumbwaiterServices`, `MovePadsServices`, x8) |
| `prop_variant` | `_gspropctrl_entrypoint_8` | `actors::framework::props::node::NodeProp::radius` | services: `prop_radius(&mut self, prop: NodePropRef) -> u32` (as `CannonServices`) |
| – | `func_80107070` | `actors::framework::respawn::set_respawn_state` | services: `set_respawn_state(&mut self, actor: ActorIndex, state: RespawnState) -> bool` (as `BatteryServices`, `BeehiveServices`, x2) |
| – | `func_80108B04` | `actors::framework::spawn::defer_message` | services: `defer_message(&mut self, actor: ActorIndex, argument: u32)` (as `BillDrillServices`, `FlightPadServices`, `JiggyServices`, x5) |
| – | `func_80104130` | `actors::framework::state::BodyState::shared_points` | `EngineWorld::model_points(handle)` with `BodyState::shared_points`, then `ModelPoints::get` (func_800DBEFC): services `model_point(&mut self, points: ModelPointsHandle, index: i32) -> Vec3` (the name `bt_game` forwards) |
| – | `func_800F52B8` | `actors::player::abilities::attack_on` | services: `PlayerWorld::attack_on(&mut self, player: PlayerSlot, target: Option<MarkerId>) -> AttackKind` |
| – | `func_800F690C` | `actors::player::api::state::has_flag_17` | services: `PlayerWorld::has_flag_17(&mut self, player: PlayerSlot) -> bool` |
| – | `func_800F54E4` | `actors::player::party::roster::Players::main` | services: `PartyWorld::main_player(&mut self) -> PlayerSlot` |
| `collected_state` | `func_800D0B68` | `collectibles::registry::collected_state` | services: `CollectiblesWorld::collected_state(&mut self, item: CollectibleRef) -> i32` |
| `spawn_collectible_at` | `func_800D10D4` | `collectibles::registry::spawn_collectible_now` | services: `CollectiblesWorld::spawn_collectible_now( &mut self, item: CollectibleRef, position: Option<&Vec3>, mode: u32, parent: Option<MarkerId>, ) -> Option<MarkerId>` |
| – | `_sudeflect_entrypoint_0` | `subsystems::physics::deflect::keep_out_of_sphere` | services: `keep_out_of_sphere` (the port item's name; D-W5-18's `DeflectWorld`) |
| – | `func_8010BA80` | `subsystems::physics::steps::move_actor_or_stay` | services: `move_actor_or_stay( &mut self, actor: ActorIndex, motion: &mut Motion, steps: MoveSteps, undo_on: MoveResult, ) -> MoveResult` (as `BatteryServices`) |
| `clear_progress_flag` | `func_800DA524` | `subsystems::progress::GameFlags::clear` | services: `ProgressWorld::clear_progress_flag(&mut self, flag: GameFlag)` |
| `progress_value` | `func_800DA564` | `subsystems::progress::GameFlags::counter` | services: `ProgressWorld::progress_counter(&mut self, first: GameFlag, bits: i32) -> i32` |
| – | `func_800DA298` | `subsystems::progress::GameFlags::get` | services: `ProgressWorld::progress_flag(&mut self, flag: GameFlag) -> bool` |
| `set_progress_value` | `func_800DA7A8` | `subsystems::progress::GameFlags::set_counter` | services: `ProgressWorld::set_progress_counter(&mut self, first: GameFlag, value: i32, bits: i32)` |
| – | `func_800DA544` | `subsystems::progress::GameFlags::set` | services: `ProgressWorld::set_progress_flag(&mut self, flag: GameFlag)` |
| `props_with_id` | `_gccubesearch_entrypoint_9` | `world::spatial::prop_search::props_with_id` | services: `props_with_id(&mut self, id: i32, limit: usize) -> Vec<NodePropRef>` (as `BillDrillServices`, `JiggyServices`, x2) |
| `territory_volume` | `func_800CC63C` | `world::spatial::zones::ZoneBounds::territory_volume` | services: `territory_volume(&mut self, group: i32, volume: i32) -> ZoneVolume` (as `BatteryServices`) |
| `drawn_model` | `func_800DBEFC` | `bt_render::model::points::ModelPoints::get` | with `func_80104130` (above) |
| – | `func_800BA22C` | `bt_render::particles::emitter::Emitter::spawn` | services: `spawn_particles(&mut self, emitter: EmitterId, count: i32)` (as `BreakServices`, `JiggyServices`, x2) |
| – | `func_800BA994` | `bt_render::particles::emitter::EmitterSettings::set_velocity_cone` | services: `set_velocity_cone` (the port item's name) |
| – | `func_800B53A4` | `bt_render::particles::manager::EmitterManager::add` | services: `add_emitter(&mut self, capacity: i32) -> EmitterId` (as `BreakServices`) |
| – | `func_800BABB8` | `bt_render::particles::script::run_script` | services: `run_particle_script( &mut self, emitter: EmitterId, position: Option<&Vec3>, point: Option<&Vec3>, scale: f32, script: ParticleScriptRef, ) -> EmitterId` (as `BreakServices`, `JiggyServices`, `PerspexBoxServices`, x4) |

## 3. State (ids T)

- **T2 `FishItemTable`** (Content state, the C's BSS; zero at boot): 20
  rows `{ marker: i32, variant: i32, item: i32 }`. Written by C10, read by
  C11 and C12; it survives the map visit (flag 0x9F4 guards the shuffle;
  C8 clears the flag on removal).
- **T3 `TransparentFishData`** (ROM): the item rows (13: index 0 empty,
  1..12 `{ item id, y offset, scale percent }`), the animation table, the
  bubble script, the descriptor's extra table.

## 4. Types (ids T)

```rust
/// T1. The local block.
pub struct FishLocal { pub bubble_origin: Vec3, pub speed: f32, pub roll_target: f32,
    pub section: f32, pub unread_30: u32, pub target_speed: f32 }
pub struct FishRow { pub marker: i32, pub variant: i32, pub item: i32 }
pub struct FishItemTable(pub [FishRow; 20]);
pub struct ItemRow { pub item: u32, pub y_offset: i32, pub scale_percent: i32 }
pub mod messages { /* RESUME 1, RESPAWN 2 (provisional, Q-5c4-7; sender: Bottles' revenge
    (`ch/evilspirit.c`, wave 6, 6-3); names settled with 6-3 (P4-09)) */ }
```

## 5. Functions (ids F)

| Id | Original | Rust item | Kind | Row | |
|---|---|---|---|---|---|
| F1 | `func_80800000_chtransparentfish` | `wander` | ported | C2 | fixed |
| F2 | `func_80800204_chtransparentfish` | `steered` | ported | C7 | fixed |
| F3 | `func_808002B8_chtransparentfish` | `first_update` | ported | C3 | fixed |
| F4 | `func_80800348_chtransparentfish` | `update` | ported | C4 | fixed |
| F5 | `func_80800690_chtransparentfish` | `draw` | ported | C5 | fixed |
| F6 | `func_8080078C_chtransparentfish` | `on_message` | ported | C6 | fixed |
| F7 | `func_80800AC4_chtransparentfish` | `move_item(world, actor, position: Option<Vec3>, visible: bool)` | ported | C9 | fixed |
| F8 | `func_80800B30_chtransparentfish` | `on_remove` | ported | C8 | fixed |
| F9 | `chtransparentfish_entrypoint_0` | `transparent_fish_entry`, `transparent_fish_info` | ported | C1 | fixed |
| F10 | `func_80800B60_chtransparentfish` | `shuffle_items(world)` | ported | C10 | fixed |
| F11 | `func_80800E10_chtransparentfish` | `all_assigned(table, count) -> bool` | ported | C11 | fixed |
| F12 | `func_80800EE0_chtransparentfish` | `item_of_marker(table, marker) -> i32` | ported | C12 | fixed |

12 originals, all ported. Bundle `TransparentFishWorld`: ActorWorld,
ContentWorld, ProgressWorld, PlayerWorld, SpatialWorld, CollectiblesWorld,
RenderWorld, FrameworkWorld, EngineWorld, LinkWorld, SectionSkipWorld.

## 6. The cut

`transparent_fish.rs`.

## 7. Idioms

- C12's unrolled scan as a loop over the 20 rows (the same result).
- C10's sort swaps only the marker ids (kept: the variants stay with
  their row index; a DEVIATIONS note candidate if the author wants the
  observation recorded).
- C6's item bits through 4a's neutral accessors by position (§0.3,
  P1-17).

## 8. Names (ids N)

N1 flags 0x9F4, 0x6C0, 0x6C1 (8 bits). N2 items 0x21F, 0x136, 0x220
and the collectibles (0x26, 1), (0xB, 4), (0xA, 2). N3 the attack 0x14
(the player's torpedo move, 4c). N4 the section count 11.

## 9. For the specification and the adapter

- C10: the seeded RNG and its restore; the sort's half-swap.
- C2: the random draws' order.
- G1: its input.

## 10. Considered and rejected

- Moving T2 into the actor: rejected (one table for all fish of the map,
  read by each fish's first update).

## 11. Open questions

- **Q-5c4-7**: the fish answer messages 1 and 2 (play animation 1; set
  the respawn state), but no sender is in this group. Planned as
  provisional per-receiver names `transparent_fish::messages::{RESUME,
  RESPAWN}` (5c-5 Q-5c5-4's form). For the coordinator: whoever sends
  them names them; recommendation: as planned until a sender is found.
  **Answered (2026-12-12, P1-03):** the fish's names stay module
  constants of the receiver, provisional, until the sender's plan names
  them. Sender: Bottles' revenge (`ch/evilspirit.c`, wave 6, 6-3); names
  settled with 6-3 (P4-09).

- (plan check 5c-4, 2026-12-22) Territory bit 16 has no accessor on
  main. D-W5-70 names it `territory_bit_16` (5b-2's shovel); whichever
  unit lands first adds it to `flags.rs` (D-W5-78). Settled by those
  decisions; no question.
