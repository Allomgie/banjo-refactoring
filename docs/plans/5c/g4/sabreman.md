# Plan: `actors::npc::sabreman` (from `ch/sabreman.c`, decomp `dd255b2`; inline modules sabreman::rescued, sabreman::companion of the mapped `sabreman`)

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

> **Plan check 5c-4 (2026-12-22):** §2 names in full and the heading
> gives the TUs; §2.1 gives main's items of the calls (where a row's
> word differs, §2.1 wins); the rows' message names, flag views and
> callee words of the record's §4 now say main's. Also: `DialogShotWorld` is `DialogShotServices` (5c-5 §8).
> Record `claude-workspace/wave5/coord/plancheck/PC_5c-4.md`.

Group conventions: `chuffy.md` §0 (5c-4). 27 functions, 1,023 lines.

## 1. Summary

Sabreman, the frozen explorer of Hailfire Peaks (kind 0x346, descriptor
`chsabreman_entrypoint_1`): thawed by Mumbo's life-force spell (5a-2),
hit three times by the player, then carried in the taxi pack (4c g6,
slot 11) to his camp, where he gives jiggy 0x3F. His progress is the
two-bit counter at flag 0x1CA (0 frozen, 1 thawed, 2 woken, 3 home).
Two more kinds: **rescued** (0x347, `entrypoint_2`), Sabreman at his
camp after the story (deletes itself unless the counter is 3), and the
**companion** (0x1FE, `entrypoint_3`), the figure Sabreman spawns beside
him and wakes. `entrypoint_0` is Sabreman's passenger-handler table.

## 2. Contract (ids C)

Sabreman's data block 0 (0x824 bytes, `SabremanBlock`, T1): the palette
(4a g1 `ActorPalette`, +0x000), the companion's link (+0x810, 4a g3), the
landing heading (`i16` +0x818), the landing point as shorts (+0x81A, 4a
g1 `ShortVec3`), the shot phase (`i16` +0x820). `target_pitch` (+0x50)
holds an `i32` hit count (T26). "Counter" is `progress_counter(0x1CA, 2)`;
"slot" is 11. Shot helpers: §0.5 (F-S1..F-S5).

| Id | Original | Reads / writes | Calls, in order | Raw values | Domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|
| C1 | `chsabreman_entrypoint_0` | – | – | the passenger handlers: pick C7, place C6 (4c g6) | – | the table's words | – |
| C2 | `chsabreman_entrypoint_1`, `chsabreman_entrypoint_2`, `chsabreman_entrypoint_3` | – | – | the descriptors (`sabreman_info`, `rescued_info`, `companion_info`); Sabreman has no first update (C3 runs from `ACTIVATED` and `PASSENGER_ID`) | – | the registry's rows | – |
| C3 | `func_80800030_chsabreman` (set up by the counter) → `bool` | block, scale, state, collidable, behaviour bit 20 | `set_scale(0.45)`; `reset_lighting_options(0x10002000, None)`; `clear_link(companion)` [`_subaddielink_entrypoint_0`]. Ending cutscene → `load_palette(0x7F1)`, `play_animation(25)`, y := C8, true. Counter 0 → `set_draw_mode(2)`, palette 0x7F0, `defer_message(0)`, C12(1), not collidable, behaviour bit 20 := 0. 1 → palette 0x7F0; `taxi_state(slot)` = `STORED` → `defer_message(0)`; C12(5), collidable, y := C8. 2 → palette 0x7F1, C12(10), collidable, y := C8. 3 → `delete_actor`, false. True | – | counters 0..3; cutscene | – | – |
| C4 | `func_80800218_chsabreman` (update) | state, block, timer, latch, hits, local word 3, behaviour bit 20 | masks a := 2, b := 8. 2: `step_timer(timer)` → C12(3), `send_to_actor_id(COMPANION, WAKE 0x0A, 0)`, `set_draw_mode(1)`, behaviour bit 20 := 1. 3: stopped → 4. 4: stopped → F-S2(3, 1), collidable, `start_dialog(0x1271, 0xE, position, 0xAA)`, C12(6), counter := 1. 5: b := 0; rules' animation byte := 6; `approach_by_form(position, rules, texts A, 5)`. 7: stopped → `reset_activity_radius(false)` [`_subaddieDll_entrypoint_4`]; hits ≥ 3: `set_control_lock(main, 0)`; not `is_noticeable(main)` → `fade_palette_to(0x7F1, 3)`, C12(8), F-S3(1, 0x30); else C12(5); hits < 3 → C12(5). 8: the palette's fade word (+4) is 0 → C12(9), latch := 0. 9: `has_passed(0.23)` → `send_to_actor_id(COMPANION, SPELL_FED 0x48, 3)`, latch := 1; stopped → text 0x12D9 when the main player has a transformation in 0x400, else 0x1273; C12(11), counter := 2, F-S2(2, 1), `start_dialog(text, 0xE, position, 0xAA)`. 10: C11; byte := 0xB; `approach_by_form(…, texts B, 4)`. 11, 16, 17: C11. 13: a := 0. 14: a := 0, C11; `fly(actor, slot)` → C12(17), `start_dialog(0x1275, …)`, counter := 3. 15: `drop(actor, slot)` and `restore(actor, slot)` → `start_fade_in(actor, slot)`, C12(18), collidable; a := `landed(actor)`. 18: `fade_in(actor, slot)` → C12(12). 19: target := the landing point; `target_yaw := yaw_towards`; `turn_yaw(0.1, 4, 150)`; `facing_target(8)` → C12(20), local word 3 := 50. 20: as 19 with `move_actor(0x1005)` [`func_8010B990`]; distance² < 2500 → C12(21). 21: `target_yaw` := heading; turn; facing → C12(22). 22: stopped → 23. 23: no dialog open (`func_800C0638`), `step_timer_or_expire(timer)`, `player_within(position, 400)`, timer ≤ 0 → `start_dialog(0x1293 + random_int(0, 3), 0, position, 0xAA)`, `play_animation(24)`, timer := random(8, 12). Last: `store_position(actor, slot)`; `update_palette`; C13; a | b ≠ 0 and bone 1's point → `keep_out_of_sphere(point, 0, 90, a | b)` | the hit count as `i32` in a float field (T26); 14's says 0x1275 with options 0xE | states 1..24, other; hits 2, 3 | `random_int`, `random_float` in 23 | – |
| C5 | `func_808008C8_chsabreman` (message hook) | state, hits, partner, block | `TOUCHED`: counter 2 and `can_pick_up(actor, slot)` → C12(13). `SHOT`: counter 1, state 5 → `start_track(0xE)`, C12(7), `reset_activity_radius(true)`, hits + 1, = 3 → `set_control_lock_at(main, 2, position)`. `AFTER_LOOP` 0 → `spawn_at_actor(COMPANION)` [G1], link := its marker, its scale := Sabreman's, its partner := Sabreman's marker; 1 → partner := `life_force::spawn(position, 0x64, 4, 0x12)` (5a-2), F-S3(0x1B, 0x30). `DIALOG_ENDED`: state 6 → F-S1, C12(5), `reset_activity_radius(false)`; 11 → F-S1, C12(10); 24 → C12(23); then dialog 0x1275 → `func_800C01A8(0x64, 0)`, F-S3(8, 0x2030), `spawn_collectible(jiggy 0x3F, 1, 0, 1, 0)`. `SHOT_END`: 8 → F-S1, C12(19), reply 4; else 3. `PASSENGER_ID` → C9. `MUMBO_SPELL` → `defer_message(1)`, `reset_activity_radius(true)`, C12(2), timer 14. `SPELL_DONE` → partner none. `DIALOG_AIM_YOURSELF` → `set_shot_scaled(framing, scale)`. `PRE_DRAW` → C10. `DIALOG_FRAME_SHOT` → F-S5 with the halves (the high half unsigned). `ACTIVATED`: hits := 0; ending cutscene or `claim(actor, slot, SABREMAN_PASSENGER, events 3)` → C3; else presentation bit 5 → `delete_actor`. `RESOURCES_ACQUIRED` → `reload_palette`. Reply 1; others 0 | the halves as 5c-5 | each message; shot 8 and not | – | – |
| C6 | `func_80800F04_chsabreman` (passenger: place) | – | counter ≠ 3 → `defer(spawn_passenger, [slot, the point's three words, a, b])` | K&R words | – | 4c g6's call shape | – |
| C7 | `func_80800F74_chsabreman` (passenger: pick) | – | map 0x127: node prop 0x154 near the point (`_gccubesearch_entrypoint_15`) → out := its short point; `territory_group_at(out)` = `territory_group_at(point)` → 2. `start_dialog_without_choice(0x1276, 1, …)` [`func_800C05B8`]; 1 | – | map, node, group each way | – | – |
| C8 | `func_8080112C_chsabreman` (floor below) → `f32` | – | `map_segment_hit(position + y 100, position − y 400, mask: the actor's floor mask word)`; the second point's y (the hit's, or −400 below when none) | – | hit and not | – | – |
| C9 | `func_80801010_chsabreman` (taxi event) | block, state | C3 true → by `taxi_state(argument)`: `STORED` nothing; `DROPPED` → `start_drop(actor, argument, 15)`; `DELIVERED` → anchor := node 0x154's short point [none: G2]; node 0x347 near → the landing point := its short point, heading := its word +0xC's bits 31..23 [none: G3]; not collidable; `start_flight(actor, argument, anchor, 14)`; `FLYING` → C12(16), not collidable | – | states 1, 3, 4, 6, other | – | – |
| C10 | `func_80800D30_chsabreman` (pre-draw) | partner, latch | partner set → saved := `tint_as`; the spell's colour (`life_force::tint(partner)`, `_chlifeforcespell_entrypoint_2`); `set_tint(colour)`; `standard_pre_draw`; `set_tint(saved)`; else `standard_pre_draw`. Parts by `animation_id`: 0x2FB: early := `timer` < 0.602; parts 5 := 1, 3 := 0, 6 := early and latch, 4 := `timer_within(0.602, 0.819)`; 0x2FA: w := `timer_within(0.33, 0.93)`: 5 := !w, 3 := w, 6, 4 := 0; else 5 := 1, 3, 6, 4 := 0. `apply_palette(argument)` | the colours named "pos" in the decomp are colours | each animation | – | – |
| C11 | `func_808011AC_chsabreman` (turn to the viewer) | target yaw | `target_yaw := yaw_towards(player_or_camera_position)`; `turn_yaw(0.1, 4, 150)` | the C returns the callee's result; no caller reads it | – | – | – |
| C12 | `func_808011F8_chsabreman` (set state) | state | `play_animation(actor, state)` [K&R: the call has no arguments; the registers hold the caller's two: D] | – | – | – | – |
| C13 | `func_80801218_chsabreman` (sounds and dust by animation) | sound source | 0x2F7: timed row M with times (0.24, 0.28), timed row N at 0.2. 0x2F9: `has_passed(0.02)` → bone 5's point (`drawn_point`) → to := it + xz(yaw, −50) + y 30, `run_particle_script(point, to, 1, dust)`; one-shot O; timed row P with its times. 0x2FA: rows Q (0), M (0.75); `timer` < 0.7, `func_8001210C(1)`, bone 4's point → `create_from_script(point, None, 1, 1, frost)`. 0x2FB: rows R (0.6), S (0.8). 0x2FC: rows T (0.025), U (0.12), V with times. 0x2FD: row M with (0.1, 0.6). 0x2FE: row S (0.8). 0x2FF: source none → `run_sound_script(None, position, W)`; source set: `has_passed(0)` → X; `has_passed(0.65)` → Y | the times rows end with −1 (the kit's form) | each animation | – | – |
| C14 | `func_8080158C_chsabreman` (rescued: first update) | – | `set_scale(0.45)`; counter ≠ 3 → `delete_actor` | – | – | – | – |
| C15 | `func_808015D4_chsabreman` (rescued: update) | – | bone 1's point exists → `keep_out_of_sphere(position, 0, 100, 10)` (the position, not the point); C13 | – | – | – | – |
| C16 | `func_80801620_chsabreman` (rescued: draw) | – | parts 5 := 1, 3, 6, 4 := 0; `standard_draw` | [D] an `int` without `return` | – | – | – |
| C17 | `func_8080167C_chsabreman`, `func_808016E4_chsabreman`, `func_80801724_chsabreman`, `func_808017D8_chsabreman` | phase (`i16` +0x820) | F-S5, F-S1, F-S2 (owner 14, Sabreman's framing, the position), F-S3 (no speaker) | the phase as a half-word; F-S5's null test of the block | phases 0..2, 3 | – | the null test (the block always exists) |
| C18 | `func_80801864_chsabreman` (companion: first update) | latch | counter > 0 → `play_animation(3)`, `set_active(false)`; counter ≥ 2 → latch := 1 (byte +0x65 bit 4); `set_target_class(2)` | – | counters 0..3 | – | – |
| C19 | `func_808018DC_chsabreman` (companion: update) | state | 2 and stopped → `play_animation(3)`, `set_active(false)` (3 falls into nothing) | – | – | – | – |
| C20 | `func_8080193C_chsabreman` (companion: draw) | latch | parts 3 := !latch, 4 := 1, 5 := 1; `standard_draw` | – | – | – | – |
| C21 | `func_808019A4_chsabreman` (companion: message hook) | latch | `WAKE` (0x0A) → `play_animation(2)`; `SPELL_FED` (0x48) → latch := 1; reply 1; others 0 | – | – | – | – |
| C22 | `func_80800CDC_chsabreman` (Sabreman's draw) | link | `draw_with_hook(list, standard pre-draw hook)` true → the companion through the link present → `draw_with_kind(companion, list)` | – | linked and not | – | – |

G rows: **G1** C5 companion not spawned: "sabreman: no companion";
**G2**, **G3** C9 without the node props 0x154 / 0x347 near (the C reads
through null): "sabreman: no drop anchor", "sabreman: no landing node".

Exceptions: none to O6/O7. O9: no stop points.

### 2.1 Main items of the calls (plan check 5c-4, 2026-12-22)

Reach by rule 19a (as 5c-11's §2.1): **direct** for pure functions,
`Actor`/`Framework` methods and items bound by `ActorWorld`; else a
method of `SabremanServices` with the name and signature given
(a world trait's name first, then a content precedent's, else the port
item's). The first column is the rows' word where a row names the
callee next to its original (–: the rows name it otherwise); where a
row's word differs, §2.1 wins. The four pod helpers are 5c-5's `actors::npc::jolly_roger::dialog_shot` (F-S1, F-S2, F-S3 with `speaker: None`, F-S5) over `DialogShotServices` (PC_5c-5 §8); the taxi calls by 5a `battery`'s names.

| Plan word (rows) | Original | Main item | Reach |
|---|---|---|---|
| – | `func_800EF1B8` | `bt_core::math::vec3::add_assign_xz_direction` | direct |
| – | `func_800EE814` | `bt_core::math::vec3::copy_short` | direct |
| – | `func_800EE7F8` | `bt_core::math::vec3::copy` | direct |
| – | `func_800EEB40` | `bt_core::math::vec3::distance_squared` | direct |
| – | `func_800EE88C` | `bt_core::math::vec3::short_to_float` | direct |
| – | `func_80100094` | `actors::framework::array::Actor::local_data` | direct: `block`/`block_mut` of the kind's state (5-0 §3.6) |
| – | `func_80103110` | `actors::framework::body::Actor::set_active` | direct (through `ActorWorld`) |
| – | `func_80102FDC` | `actors::framework::body::Actor::set_scale` | direct (through `ActorWorld`) |
| – | `func_8010A764` | `actors::framework::draw::draw_with_kind` | direct |
| – | `_subaddiefade_entrypoint_9` | `actors::framework::kit::fade::Actor::tint_as` | direct (through `ActorWorld`) |
| – | `_subaddiefade_entrypoint_11` | `actors::framework::kit::fade::set_tint` | direct |
| `reset_activity_radius` | `_subaddieDll_entrypoint_4` | `actors::framework::kit::util::reset_activity_radius` | direct; a services method `reset_activity_radius(&mut self, actor: ActorIndex, everywhere: bool)` where the case cannot hold the kind's descriptor (D-W5-52, 5a `jinjo`, `bubble_elevator`) |
| – | `func_800FFAB0` | `actors::framework::manager::Framework::mark_for_deletion` | direct (through `ActorWorld`) |
| – | `func_8010A570` | `actors::framework::markers::set_collidable` | direct |
| – | `func_8010A590` | `actors::framework::markers::set_collidable` | direct |
| – | `func_8010A800` | `actors::framework::markers::set_draw_layer` | direct (through `ActorWorld`) |
| – | `func_80101180` | `actors::framework::messages::send_to_actor_id` | direct |
| – | `func_8010CAC0` | `actors::framework::player_sense::PlayerSense::player_within` | direct (through `ActorWorld`) |
| – | `func_80102CF4` | `actors::framework::rotation::Actor::facing_target` | direct (through `ActorWorld`) |
| – | `func_80102BF8` | `actors::framework::rotation::Actor::turn_yaw` | direct (through `ActorWorld`) |
| – | `func_80102D78` | `actors::framework::rotation::yaw_towards` | direct (a pure function of the `Actor`) |
| – | `func_801084B0` | `actors::framework::spawn::spawn_at_actor` | direct |
| – | `_subaddietaxi_entrypoint_12` | `actors::player::abilities::taxi_pack::landed` | direct (a pure function of the `Motion`) |
| – | `func_800FC660` | `bt_audio::music::tracks::Music::start_track_at` | services: `MusicWorld::start_track(&mut self, track: i32)` |
| – | `func_800C4350` | `bt_audio::sfx::script::SoundSources::run_script` | services: `SoundWorld::run_sound_script( &mut self, source: Option<SourceId>, position: Option<&Vec3>, script: Option<SoundScriptRef>, ) -> Option<SourceId>` |
| – | `func_800DC178` | `bt_core::math::rng::Rng::next_float_in` | services: `next_float_in(&mut self, low: f32, high: f32) -> f32` (as `BatteryServices`, `BreakServices`, `FireTorchServices`, x5) |
| – | `func_800DC128` | `bt_core::math::rng::Rng::next_int_in` | services: `next_int_in(&mut self, low: i32, high: i32) -> i32` (as `BatteryServices`, `BillDrillServices`, `HoneyServices`, x4) |
| – | `func_8001210C` | `bt_core::time::FrameCounter::masked` | services: `EngineWorld::frame_counter(&self) -> &FrameCounter` |
| – | `func_800D90A4` | `bt_core::time::FrameTime::step_timer_or_expire` | services: `step_timer_or_expire(&mut self, timer: &mut f32) -> bool` (as `BillDrillServices`, `CrashMatServices`, `FootwearServices`, x5) |
| – | `func_800D9078` | `bt_core::time::FrameTime::step_timer` | services: `step_timer(&mut self, timer: &mut f32) -> bool` (as `BeehiveServices`, `BillDrillServices`, `DumbwaiterServices`, x8) |
| – | `_chlifeforcespell_entrypoint_1` | `bt_game_content::interactables::mumbo_pad::spells::life_force::spawn` | services: `spawn` (the port item's name) |
| `life_force::colour_of` | `_chlifeforcespell_entrypoint_2` | `bt_game_content::interactables::mumbo_pad::spells::life_force::tint` | services: `tint` (the port item's name) |
| – | `func_801022E4` | `actors::framework::animation::playback::animation_id` | services: `animation_id(&mut self, actor: ActorIndex) -> i32` (as `BeehiveServices`) |
| – | `func_80101E14` | `actors::framework::animation::playback::has_passed` | services: `has_passed(&mut self, actor: ActorIndex, time: f32) -> bool` (as `BeehiveServices`, `SwitchServices`, `WarpSiloServices`, x3) |
| – | `func_80101DDC` | `actors::framework::animation::playback::is_stopped` | services: `is_stopped(&mut self, actor: ActorIndex) -> bool` (as `IceCubeServices`, `SwitchServices`, `TntServices`, x3) |
| – | `func_80102424` | `actors::framework::animation::playback::play_animation` | services: `play_animation(&mut self, actor: ActorIndex, index: AnimationIndex)` (as `BatteryServices`, `BeehiveServices`, `CannonServices`, x10) |
| – | `func_80102320` | `actors::framework::animation::playback::timer_within` | services: `timer_within` (the port item's name) |
| – | `func_80101F24` | `actors::framework::animation::playback::timer` | services: `animation_timer(&mut self, actor: ActorIndex) -> f32` (as `BatteryServices`, `BeehiveServices`, `CannonServices`, x5) |
| – | `_chbaddiesetup_entrypoint_6` | `actors::framework::deferred::DeferredCalls::push` | services `queue_spawn_passenger(&mut self, words: &[u32; 6])` (5a `battery`'s name) |
| – | `func_8010A85C` | `actors::framework::draw::BehaviourFlags::set_draw_mode` | services: `set_draw_mode` (the port item's name) |
| – | `_subaddieaudioquick_entrypoint_4` | `actors::framework::kit::audio::play_one_shot_at_any` | services: `play_one_shot_at_any( &mut self, actor: ActorIndex, position: Option<&Vec3>, sound: SoundDesc, times: &[f32], ) -> bool` (as `FootwearServices`) |
| – | `_subaddieaudioquick_entrypoint_3` | `actors::framework::kit::audio::play_one_shot_at` | services: `play_one_shot_at( &mut self, actor: ActorIndex, position: Option<&Vec3>, sound: SoundDesc, time: f32, ) -> bool` (as `BatteryServices`, `FootwearServices`, x2) |
| – | `_subaddieaudioquick_entrypoint_2` | `actors::framework::kit::audio::play_one_shot` | services: `play_one_shot(&mut self, actor: ActorIndex, position: Option<&Vec3>, sound: SoundDesc)` (as `Area51GateServices`, `DumbwaiterServices`, `WallCrusherServices`, x4) |
| – | `_subaddielink_entrypoint_4` | `actors::framework::kit::link::TrackedActor::actor` | services: `actor` (the port item's name) |
| `clear_link` | `_subaddielink_entrypoint_0` | `actors::framework::kit::link::TrackedActor::clear` | services: `clear` (the port item's name) |
| – | `_subaddielink_entrypoint_1` | `actors::framework::kit::link::TrackedActor::track` | services: `track` (the port item's name) |
| – | `_subaddiepalette_entrypoint_0` | `actors::framework::kit::palette::ActorPalette::load_palette` | services: `load_palette` (the port item's name) |
| – | `_subaddiepalette_entrypoint_4` | `actors::framework::kit::palette::ActorPalette::request_upload` | services: `request_upload` (the port item's name) |
| – | `_subaddiepalette_entrypoint_2` | `actors::framework::kit::palette::start_palette_fade` | services: `start_palette_fade` (the port item's name) |
| – | `_subaddiepalette_entrypoint_1` | `actors::framework::kit::palette::update_palette` | services: `update_palette` (the port item's name) |
| – | `_subaddiepalette_entrypoint_3` | `actors::framework::kit::palette::upload_palette` | services: `upload_palette` (the port item's name) |
| – | `_subaddieskeleton_entrypoint_0` | `actors::framework::kit::skeleton::bone_position` | services: `bone_position(&mut self, actor: ActorIndex, bone: i32) -> Option<Vec3>` (as `HoneyServices`, `IceCubeServices`, `JinjoServices`, x4) |
| – | `_subaddieskeleton_entrypoint_2` | `actors::framework::kit::skeleton::drawn_point` | services: `drawn_point(&mut self, actor: ActorIndex, point: i32) -> Option<Vec3>` (as `BatteryServices`) |
| – | `_subaddiedialog_entrypoint_8` | `actors::framework::kit::talk::approach_by_form` | services: `approach_by_form( &mut self, actor: ActorIndex, point: &Vec3, rules: &ApproachRules, texts: &[FormDialog], ) -> Option<u32>` (as `IceCubeServices`, `SuperstashServices`, x2) |
| – | `_subaddiedialog_entrypoint_11` | `actors::framework::kit::talk::start_dialog` | services: `start_dialog( &mut self, owner: Option<MarkerId>, dialog: u32, options: u32, camera_target: &Vec3, argument: i16, ) -> u32` (as `BatteryDoorServices`, `BubbleElevatorServices`, `JiggyServices`, x9) |
| – | `func_80101808` | `actors::framework::model_draw::draw_with_hook` | services: `draw_with_hook` (the port item's name) |
| – | `func_801017D0` | `actors::framework::model_draw::pre_draw_by_message` | services: `pre_draw_by_message` (the port item's name) |
| – | `func_80101870` | `actors::framework::model_draw::set_standard_draw` | services: `standard_draw(&mut self, actor: ActorIndex, list: &mut DisplayList)` (as `CannonServices`, `DumbwaiterServices`, `MovePadsServices`, x8) |
| – | `func_801015D0` | `actors::framework::model_draw::standard_pre_draw` | services: `standard_pre_draw` (the port item's name) |
| – | `func_8010D600` | `actors::framework::player_sense::player_or_camera_position` | services: `player_or_camera_position(&mut self) -> Vec3` (as `FootwearServices`) |
| – | `func_80108B04` | `actors::framework::spawn::defer_message` | services: `defer_message(&mut self, actor: ActorIndex, argument: u32)` (as `BillDrillServices`, `FlightPadServices`, `JiggyServices`, x5) |
| – | `func_801088A8` | `actors::framework::spawn::reset_lighting_options` | services: `reset_lighting_options` (the port item's name) |
| – | `func_800CB3E0` | `actors::player::abilities::taxi_pack::TaxiPack::state` | services: `taxi_state(&mut self, slot: usize) -> TaxiState` (5a `battery`'s name; `TaxiPack::state`) |
| – | `_subaddietaxi_entrypoint_2` | `actors::player::abilities::taxi_pack::can_pick_up` | services: `taxi_can_pick_up(&mut self, actor: ActorIndex, slot: usize) -> bool` (5a `battery`) |
| – | `_subaddietaxi_entrypoint_13` | `actors::player::abilities::taxi_pack::claim` | services: `taxi_claim(&mut self, actor: ActorIndex, slot: usize, passenger: PassengerRef, events: TaxiEvents) -> bool` (5a `battery`) |
| – | `_subaddietaxi_entrypoint_11` | `actors::player::abilities::taxi_pack::drop` | services: `taxi_drop(&mut self, actor: ActorIndex, motion: &mut Motion, slot: usize) -> bool` (5a `battery`) |
| – | `_subaddietaxi_entrypoint_15` | `actors::player::abilities::taxi_pack::fade_in` | services: `taxi_fade_in(&mut self, actor: ActorIndex) -> bool` |
| – | `_subaddietaxi_entrypoint_1` | `actors::player::abilities::taxi_pack::fly` | services: `taxi_fly(&mut self, actor: ActorIndex, slot: usize) -> bool` (5a `battery`) |
| – | `_subaddietaxi_entrypoint_5` | `actors::player::abilities::taxi_pack::restore` | services: `taxi_restore(&mut self, actor: ActorIndex, slot: usize) -> bool` (5a `battery`) |
| – | `_subaddietaxi_entrypoint_16` | `actors::player::abilities::taxi_pack::spawn_passenger` | services: `spawn_passenger` (the port item's name) |
| – | `_subaddietaxi_entrypoint_10` | `actors::player::abilities::taxi_pack::start_drop` | services: `taxi_start_drop(&mut self, actor: ActorIndex, motion: &mut Motion, animation: i32)` (5a `battery`) |
| – | `_subaddietaxi_entrypoint_14` | `actors::player::abilities::taxi_pack::start_fade_in` | services: `taxi_start_fade_in(&mut self, actor: ActorIndex)` (`taxi_` as 5a `battery`: `start_fade_in` is also the kit's fade) |
| – | `_subaddietaxi_entrypoint_0` | `actors::player::abilities::taxi_pack::start_flight` | services: `taxi_start_flight(&mut self, actor: ActorIndex, target: &Vec3, animation: i32)` (5a `battery`'s name) |
| – | `_subaddietaxi_entrypoint_9` | `actors::player::abilities::taxi_pack::store_position` | services: `taxi_store_position(&mut self, actor: ActorIndex, slot: usize)` (5a `battery`) |
| – | `func_800F64A4` | `actors::player::api::queries::has_transformation_in` | services: `PlayerWorld::has_transformation_in( &mut self, player: PlayerSlot, transformations: TransformationMask, ) -> bool` |
| – | `func_800F6CC8` | `actors::player::api::state::is_busy` | services: `PlayerWorld::is_busy(&mut self, player: PlayerSlot) -> bool` |
| – | `func_800F8300` | `actors::player::lifecycle::Player::set_control_lock_at` | services: `PlayerWorld::set_control_lock_at(&mut self, player: PlayerSlot, lock: ControlLock, target: Option<&Vec3>)` |
| – | `func_800F82D4` | `actors::player::lifecycle::Player::set_control_lock` | services: `PlayerWorld::set_control_lock(&mut self, player: PlayerSlot, lock: ControlLock)` |
| – | `func_800F54E4` | `actors::player::party::roster::Players::main` | services: `PartyWorld::main_player(&mut self) -> PlayerSlot` |
| – | `func_800D1000` | `collectibles::registry::spawn_collectible` | services: `CollectiblesWorld::spawn_collectible( &mut self, item: CollectibleRef, position: Option<&Vec3>, mode: u32, parent: Option<MarkerId>, )` |
| – | `_capod_entrypoint_2` | `subsystems::camera::pod::main_enter_pod` | services `main_enter_pod` of the port item's signature (bound `PodWorld`; as 5c-11's Mr. Fit) |
| – | `_capod_entrypoint_3` | `subsystems::camera::pod::main_leave_pod` | services `main_leave_pod` of the port item's signature (bound `PodWorld`; as 5c-11's Mr. Fit) |
| – | `_capod_entrypoint_7` | `subsystems::camera::pod::main_set_dialog_shot` | services `main_set_dialog_shot` of the port item's signature (bound `PodWorld`; as 5c-11's Mr. Fit) |
| – | `_capod_entrypoint_8` | `subsystems::camera::pod::main_set_pod_camera_kind` | services `main_set_pod_camera_kind` of the port item's signature (bound `PodWorld`; as 5c-11's Mr. Fit) |
| – | `_capod_entrypoint_6` | `subsystems::camera::pod::main_start_node_camera` | services `main_start_node_camera` of the port item's signature (bound `PodWorld`; as 5c-11's Mr. Fit) |
| – | `_glcutDll_entrypoint_20` | `subsystems::cutscene::director::ending_cutscene_runs` | services: `CutsceneWorld::ending_cutscene_runs(&mut self) -> bool` |
| – | `func_800C0638` | `subsystems::dialog::Conversation::active` | services: `DialogWorld::dialog_active(&mut self) -> bool` |
| – | `_gcdialogcamera_entrypoint_0` | `subsystems::dialog::camera::ShotCode::dialog_camera_takes` | services: `dialog_camera_takes` (the port item's name) |
| – | `_gcdialogcamera_entrypoint_8` | `subsystems::dialog::camera::place_at_player` | services: `DialogWorld::place_dialog_camera_at_player(&mut self)` |
| – | `_gcdialogcamera_entrypoint_5` | `subsystems::dialog::camera::set_shot_direction` | services: `set_shot_direction` (the port item's name) |
| – | `_gcdialogcamera_entrypoint_4` | `subsystems::dialog::camera::set_shot_position` | services: `set_shot_position(&mut self, position: &Vec3)` (as `StopNSwopServices`) |
| – | `_gcdialogcamera_entrypoint_3` | `subsystems::dialog::camera::set_shot_scaled` | services: `set_shot_scaled(&mut self, framing: &[f32; 4], scale: f32)` (as `IceCubeServices`, `SignpostServices`, `StopNSwopServices`, x3) |
| – | `func_800C01A8` | `subsystems::dialog::set_dialog_camera` | services: `DialogWorld::set_dialog_camera(&mut self, shot: i16, argument: i32)` |
| `start_dialog_without_choice` | `func_800C05B8` | `subsystems::dialog::start_dialog_without_choice` | services: `DialogWorld::start_dialog_without_choice( &mut self, dialog: i16, options: u32, camera_target: Option<&Vec3>, owner: Option<MarkerId>, on_close: Option<DialogHook<Self>>, on_page: Option<DialogHook<Self>>, argument: i16,` |
| – | `_sudeflect_entrypoint_0` | `subsystems::physics::deflect::keep_out_of_sphere` | services: `keep_out_of_sphere` (the port item's name; D-W5-18's `DeflectWorld`) |
| – | `func_8010B990` | `subsystems::physics::steps::move_actor` | services: `move_actor( &mut self, actor: ActorIndex, motion: &mut Motion, steps: MoveSteps, ) -> MoveResult` (as `GlowboServices`) |
| – | `func_800DA564` | `subsystems::progress::GameFlags::counter` | services: `ProgressWorld::progress_counter(&mut self, first: GameFlag, bits: i32) -> i32` |
| – | `func_800DA7A8` | `subsystems::progress::GameFlags::set_counter` | services: `ProgressWorld::set_progress_counter(&mut self, first: GameFlag, value: i32, bits: i32)` |
| – | `func_800EA05C` | `world::manager::WorldManager::current_map` | services: `ManagerWorld::current_map(&mut self) -> MapId` |
| – | `func_800BEF00` | `world::spatial::map_query::map_segment_hit` | services: `map_segment_hit( &mut self, from: &Vec3, to: &mut Vec3, normal: &mut Vec3, skip: SurfaceFlags, ) -> Option<TriangleHit>` (as `BillDrillServices`, `CannonServices`, `OnionPlatformServices`, x3) |
| – | `_gccubesearch_entrypoint_15` | `world::spatial::prop_search::prop_with_id_and_value_nearby` | services: `prop_with_id_and_value_nearby` (the port item's name) |
| – | `func_800CBC3C` | `world::spatial::zones::ZoneBounds::territory_group_at` | services: `ZoneWorld::territory_group_at(&mut self, position: &Vec3) -> i32` |
| – | `func_800DF744` | `bt_render::model::settings::DrawSettings::set_part_selector` | services: `set_part_selector(&mut self, part: i32, value: i32)` (as `BobPanelServices`, `BreakServices`, `HoneyServices`, x6) |
| – | `func_800BBCB8` | `bt_render::particles::script::create_from_script` | services: `create_from_script( &mut self, position: &Vec3, point: Option<&Vec3>, scale: f32, count: i32, script: ParticleScriptRef, )` (as `BreakServices`, `LinkGrillsServices`, `WashingMachineSwitchServices`, x4) |
| – | `func_800BABB8` | `bt_render::particles::script::run_script` | services: `run_particle_script( &mut self, emitter: EmitterId, position: Option<&Vec3>, point: Option<&Vec3>, scale: f32, script: ParticleScriptRef, ) -> EmitterId` (as `BreakServices`, `JiggyServices`, `PerspexBoxServices`, x4) |

## 3. State (ids T)

- **T2 `SabremanRules`** (`Content::npc.sabreman_rules`): the approach
  rules record (`ApproachRules`) whose animation byte C4 writes before
  each use (6 or 0xB); the loader sets its initial value from the ROM
  (5c-5's T1 form). Its symbol `D_80801E08`, the written byte
  `D_80801E16`.
- **T3 `SabremanData`** (ROM): texts A (`D_80801BF8`) and B
  (`D_80801C20`) as `[FormDialog]`, the framing, the sound rows M to Y
  with their times, the two particle scripts.

## 4. Types (ids T)

```rust
/// T1. Data block 0 (0x824 bytes).
pub struct SabremanBlock {
    pub palette: ActorPalette,      // +0x000 (0x800 bytes; +4 is the fade word C4 reads)
    pub unread_800: [u32; 4],
    pub companion: ActorLink,       // +0x810
    pub heading: i16,               // +0x818
    pub landing_point: ShortVec3,   // +0x81A
    pub shot: i16,                  // +0x820 (F-S's phase as a half-word)
    pub unread_822: u16,
}
pub mod states { /* FROZEN 1, THAWING 2, WAKING 3, STANDING 4, WAITING 5,
    TALKING 6, HIT 7, FADING 8, WOKEN 9, WAITING_TO_GO 10, TALKING_TO_GO 11,
    HOME 12, PICKED 13, CARRIED 14, DROPPED 15, FLYING 16, DELIVERED 17,
    FADING_IN 18, TURNING 19, WALKING 20, FACING 21, SITTING 22, CAMP 23,
    REMARK 24, ENDING 25 */ }
pub mod companion_states { /* ASLEEP 1, WAKING 2, AWAKE 3 */ }
```

## 5. Functions (ids F)

| Id | Original(s) | Rust item | Kind | Row | |
|---|---|---|---|---|---|
| F1 | `chsabreman_entrypoint_0` | `sabreman_passenger_handlers<W>() -> PassengerHandlers<W>` | ported | C1 | fixed |
| F2 | `chsabreman_entrypoint_1`, `chsabreman_entrypoint_2`, `chsabreman_entrypoint_3` | `sabreman_info`, `rescued::rescued_info`, `companion::companion_info` (with the entries) | ported | C2 | fixed |
| F3 | `func_80800030_chsabreman` | `set_up(world, actor) -> bool` | ported | C3 | fixed |
| F4 | `func_80800218_chsabreman` | `update` | ported | C4 | fixed |
| F5 | `func_808008C8_chsabreman` | `on_message` | ported | C5 | fixed |
| F6 | `func_80800CDC_chsabreman` | `draw` | ported | C22 | fixed |
| F7 | `func_80800D30_chsabreman` | `pre_draw(world, actor, argument)` | ported | C10 | fixed |
| F8 | `func_80800F04_chsabreman` | `place_passenger` | ported | C6 | fixed |
| F9 | `func_80800F74_chsabreman` | `pick_passenger_point` | ported | C7 | fixed |
| F10 | `func_80801010_chsabreman` | `taxi_event(world, actor, slot: i32)` | ported | C9 | fixed |
| F11 | `func_8080112C_chsabreman` | `floor_below(world, actor) -> f32` | ported | C8 | preferred |
| F12 | `func_808011AC_chsabreman` | `turn_to_viewer` | ported | C11 | preferred |
| F13 | `func_808011F8_chsabreman` | `set_state` | ported [D] | C12 | fixed |
| F14 | `func_80801218_chsabreman` | `play_animation_sounds` | ported | C13 | fixed |
| F15 | `func_8080158C_chsabreman`, `func_808015D4_chsabreman`, `func_80801620_chsabreman` | `rescued::{first_update, update, draw}` | ported | C14–C16 | fixed |
| F16 | `func_8080167C_chsabreman` | `answer_dialog_shot` → F-S5 | merged (§0.5) | C17 | fixed |
| F17 | `func_808016E4_chsabreman` | `end_shot` → F-S1 | merged | C17 | fixed |
| F18 | `func_80801724_chsabreman` | `frame_for_dialog` → F-S2 | merged | C17 | fixed |
| F19 | `func_808017D8_chsabreman` | `start_node_shot` → F-S3 | merged | C17 | fixed |
| F20 | `func_80801864_chsabreman`, `func_808018DC_chsabreman`, `func_8080193C_chsabreman`, `func_808019A4_chsabreman` | `companion::{first_update, update, draw, on_message}` | ported | C18–C21 | fixed |

27 originals: 23 ported, 4 merged into 5c-5's `dialog_shot` through
thin wrappers that carry the aliases; none split, deferred or dropped.
Bundle `SabremanWorld`: ActorWorld, ContentWorld, ProgressWorld,
CutsceneWorld, PlayerWorld, ManagerWorld, SpatialWorld, TalkWorld,
ApproachWorld, DialogShotWorld, CollectiblesWorld, SoundWorld,
RenderWorld, FrameworkWorld, EngineWorld, TaxiWorld, SpellWorld,
PaletteWorld, LinkWorld.

## 6. The cut

`sabreman.rs` with inline `rescued` and `companion` modules.

## 7. Idioms

- C4's masks a and b as two locals, OR-ed at the end (the deflection's
  mask is their OR, 0 skips it).
- C17: `let phase = ShotPhase(block.shot as i32); … block.shot = new.0 as i16`.

## 8. Names (ids N)

N1 actors `COMPANION` (0x1FE), `RESCUED` (0x347); `SABREMAN_SLOT` (11),
`SABREMAN_PASSENGER` (3, the events). N2 flags `SABREMAN_PROGRESS`
(0x1CA, 2 bits). N3 palettes `FROZEN_PALETTE` (0x7F0), `THAWED_PALETTE`
(0x7F1). N4 texts 0x1271, 0x1273, 0x12D9, 0x1275, 0x1276, 0x1293..0x1295.
N5 jiggy 0x3F. N6 pod owner `SABREMAN_SHOT` (14). N7 messages
`companion::messages::{WAKE (0x0A), SPELL_FED (0x48)}` (provisional).

## 9. For the specification and the adapter

- C4: the random draws of state 23.
- C17: entries per original; the phase's half-word read and write.
- G1 to G3: their inputs (no spawn; no node props near).

## 10. Considered and rejected

- A first-update hook for Sabreman: the descriptor has none (C3 runs on
  `ACTIVATED` and `PASSENGER_ID`); kept as the C.

## 11. Open questions

None of its own; the group's Q-5c4-1 (taxi state) and Q-5c4-3 (behaviour
bit 20, presentation bit 5) apply.
