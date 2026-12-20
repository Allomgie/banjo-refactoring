# Unit plan 5a-2 U8: the small triggers, the electric fence and Area 51's gate (`interactables::{climb_base, signpost, footwear, deflector, crash_mat, bounce, bob_panel, wasp_statue, electric_fence, area51_gate}`) (from `ch/climbbase.c`, `ch/signpost.c`, `ch/footwear.c`, `ch/deflect.c`, `ch/crashmat.c`, `ch/jellycastle.c`, `ch/fantasy/bounce.c`, `ch/bobpanel.c`, `ch/waspstatue.c`, `ch/electricfence.c`, `ch/area51gate.c`)

> **Decision round 5a (2026-12-19, provisional):** the decisions in the
> section "Decision round 5a" at the end of this plan override its text
> where the two differ (`claude-workspace/wave5/coord/plancheck/DECISIONS_5A_DRAFT.md`).

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

Decomp `dd255b2`, port snapshot `af49620`. Rust: `workers/p5/g5a2/src/small_triggers.rs`.

## 1. Summary

Eleven TUs (1,489 lines with the jelly castle; 53 functions of this group
plus the jelly castle's 2, N-6) of small kinds with one job each:

- `ch/climbbase.c` (6): the foot of a pole or rope: finds the nearest top
  marker (prop 0x1FA or 0x1FB), picks a climb style, offers the climb to
  the main player inside its radius.
- `ch/signpost.c` (7): hint signs: the first sign read shows a tutorial
  text (flag 0x3A); later a sign faced with the talk button shows its
  hint (0x1686 + the hint; eight texts need cheat 6).
- `ch/footwear.c` (12): five pickups of special shoes; touching one with
  its move learned hands the shoes over by an interrupt; they come back
  when worn off.
- `ch/deflect.c` (3): a player blocker until ability 0x14 is learned.
- `ch/crashmat.c` (2) and `ch/jellycastle.c` (2, N-6): a sound when the
  main player lands on the mat.
- `ch/fantasy/bounce.c` (3): two descriptors; one places its actor at a
  fixed point.
- `ch/bobpanel.c` (3): a panel that deflects projectiles and picks three
  model parts.
- `ch/waspstatue.c` (8): Cloud Cuckooland's wasp statue (20 hits in 10 s
  set flag 0x35A) and its Bee-only door.
- `ch/electricfence.c` (4 of 6): the fence; `entrypoint_1` (the zap) and
  `_2` (the arc) are 4d's `electric_zap` / `electric_arc`, called here.
- `ch/area51gate.c` (5): the electric gate of Area 51; an explosion
  destroys it (flag 0xA7).

Planned 55 of 55: merged 1 (the jelly castle's update into the crash
mat's, N-6); split 0; deferred 0; dropped 1 (signpost's empty cue
handler: the message still answers 1).

## 2. Contract

| Id | Original | Reads / writes | Calls | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `func_80800000_chclimbbase` (find top) | w ids bits 8..0 (1: prop 0x1FA, 2: 0x1FB), the top point | 4d L7 `nearest_prop_position_by_id_flat` (0x1FA, 0x1FB); both → `distance` decides (0x1FB on strictly nearer) | none | – | – | – | – | – |
| C2 | `func_808000FC_chclimbbase` (style), `func_80800128` (first update) | w words 0..3, activity bits 31..16 | C1 into words 0..2; scale exactly 1.0 → `level_feature(0x80)` ? 2 : 1; else the preset walk (by exact scale, ends at style 4) → word 3; activity range = `distance(position, top)` + 500 | **the distance's truncation** (O9) | the store of the truncated value in 16 bits | the 16-bit store | – | – | – |
| C3 | `func_80800200_chclimbbase` (update) | r variant, ids bits 20..9 and 8..0, words 0..3 | `PlayerSense::position` (`func_8010D254`; formerly sensed_player_position); inside the radius (variant + 25, horizontal), above the base, not above the top: id 0x1F9 → `PlayerWorld::offer_climb(main, position, top, variant, ids bits 8..0, word 3)` (`func_800F7F50`); 0x16E → `PlayerWorld::offer_climb(…, rotation y)` (its facing form, `func_800F7F00`; formerly offer_climb_facing) | none | – | – | – | – | – |
| C4 | `func_8080000C_chsignpost` (first update) | w local word 4 | `set_scale(scale · 0.75)`; word 4 = variant − 0x32 | none | – | – | – | – | – |
| C5 | `func_80800058_chsignpost` (update) | r/w state; r territory bit 0 | state 1: flag 0x3A clear → `player_within(0x15E)`, `faces_player(360, 70)`, `can_talk(main, −1, 0)` → `say(0x16C2, 0xE, position, 0x28)`, `play_animation(2)`, set 0x3A; set → `talk_button_face_to_face(position, yaw, bit 0 ? 0x15E : 0xFA, 70, bit 0 ? 4 : 0)` → state 2, C7 | **the yaw's truncation** | – | – | – | – | – |
| C6 | `func_8080019C_chsignpost` (message), `func_80800230`, `func_80800264` | w state | `DIALOG_ENDED`: state 2 → 1 (bits 9..8 of the territory word kept); `DIALOG_STEP` (0x2F, 4a group 3's; P1-03): nothing; `DIALOG_CAMERA` (0x52): `set_shot_scaled(the sign's framing, scale)`; all three → 1; others 0 | none | – | – | – | – | the halves passed to the empty cue handler |
| C7 | `func_80800274_chsignpost` (hint) | r word 4 | text 0x1686 + word 4; 0x16B7..0x16BE without `cheat_active(6)` → 0x16BF; `say(text, 0xF, position, 0x28)` | none | – | – | hint 0..56 | – | the cheat call's second argument |
| C8 | `func_80800000_chfootwear` (first update) | w words 0..2, 5, 7, the +0x50 field | kind by actor id (0x21A, 0x22E, 0x3DB, 0x16A, 0x471 → 0..4; another id keeps word 5); home = position; +0x50 = rotation y; word 7 = 0; C10 (1) | none | – | – | – | – | the copy's extra argument |
| C9 | `func_808000B8_chfootwear` (update) | r/w words 0..7, alpha, rotation y, target yaw | state 1, by kind: 0, 4 → loop sound in range (ROM), circle 40 around home at word 7, word 7 += 70·delta, rotation y = `wrap(word 7 + 90)`; 1 → one-shot (ROM, 0.25); 2, 3 → `PlayerSense::present` (`func_8010D23C`; formerly player_sense_state) ? sensed position : camera, `player_or_camera_position`, target yaw = `yaw_towards`, `turn_yaw(0.1, 3, 120)`; then C11 (main) or `ending_cutscene_runs` → word 4 = 255, else 120; alpha steps 5 towards word 4; 2: `step_timer_or_expire(word 3)` → row.timer ≠ 0 ? 3 : 4; 3: `state_timer_of(presentation bits, row.timer) == 0` → 4; 4: `step_timer_or_expire` → 1 | none | – | – | kind 0..4 | – | – |
| C10 | `func_80800424_chfootwear` (set state) | w word 6, lifecycle bit 16, alpha, word 3 | 1: `reset_activity_radius(false)`, bit 16, collidable on; 2: off, `spawn_sparkle(position, row.sparkle)`, `reset(true)`, bit 16 clear, word 3 = 1.0 (falls into 3); 4: alpha 0, word 3 = 1.0; word 6 = state | none | – | – | 1..4 | – | – |
| C11 | `func_8080050C_chfootwear` (can take), `func_80800644` (may), `func_80800664` (take) | r lifecycle bit 16, the +0x50 field | bit 16 clear, `is_locked`, `!is_controlled` → false; `!ability_learned(row.ability)` → commit and row.hint ≠ 0 → `show_first_time_text(row.hint, 0xE)`; false; `!has_transformation_in(player, 0x501)` → false; commit and `send_interrupt_with_value(player, row.interrupt, +0x50) ≠ 2` → false; true | none | – | – | – | – | **[D]** the two wrappers have no `return`: the result is the callee's, left in the register (§9) |
| C12 | `func_80800364_chfootwear` (message) | w presentation bits 23..20 | `TOUCHED`, the contact marker's kind 0, flag 0x64F, C11 take with the contact's player → bits = player, C10 (2) → 1; else 0 | none | – | – | – | – | – |
| C13 | `func_80800000_chdeflect`, `func_80800034` | – | first update: `ability_learned(0x14)` → `mark_for_deletion`; update: `physics::deflect::keep_out_of_sphere(position, 0, scale · 100, 2)` (`_sudeflect_entrypoint_0`; formerly deflect_cylinder) | none | – | – | – | – | the first update's missing `return` |
| C14 | `func_80800000_chcrashmat`, `func_80800000_chjellycastle` (N-6) | r/w timer, lifecycle bit 20 | `slot_standing_on(marker) == 0` (the main player), `step_timer_or_expire(timer)`, bit 20 clear → `play_packed(a code constant)`, timer = 0.5; bit 20 = (slot ≠ 0) | none | – | – | – | – | – |
| C15 | `func_80800000_chfantasybounce` | w position | position = a fixed point (three code constants) | none | – | – | – | – | the C's missing `return` |
| C16 | `func_80800000_chbobpanel`, `func_8080004C` | – | first update: `physics::deflect::keep_out_of_cylinder(position, scaled_model_height, 0, scaled_model_radius, 0x1E)` (`_sudeflect_entrypoint_1`); `PRE_DRAW`: `standard_pre_draw`, model parts (2, 3), (3, 1), (4, 1) → 1; else 0 | none | – | – | – | – | **[D]** `func_80103EF4` gets the actor from the argument register (no argument written) |
| C17 | `func_80800000_chwaspstatue`, `func_8080003C` (update) | r/w state, timer, ids bits 8..0 | first: flag 0x35A ? 6 : 1; update: 2: `count_up_to_limit(timer, 2)` and flag 0x6D8 → 3; 2, 3: `show_counter(0xFF, ids bits 8..0, 0)`; 4: `step_timer_or_expire` → 1; 5 → 6; then `push_out_of_box`-style `physics::push_out::push_players_out_of_actor(position, 0.75)` (`func_8010C93C`) | none | – | – | – | – | – |
| C18 | `func_80800134_chwaspstatue` (set state) | w ids bits 8..0 (20), timer | 1, 6: `reset_activity_radius(false)`; 2: reset(true), `start_timer(0, 10, 10)`, `set_timer_expiry(0, (WASP_STATUE, marker))`, hits 20, timer 0; flag 0x6D8 clear → `main_enter_pod_with_node_camera(own, own, 0x15, 0x810)`, `say(0x1416, 0xF, …, 0x6D)`, else `enable_timer(0, true)` (4b group 2's F11, P4-01); 3: 0x6D8 clear → show; timer 2; 4: flag 0x6D9 once → say 0x1419, node camera 0x1B; `start_track_if_free(0x19)`; timer 2; 5: `start_track_if_free(0x10)`, counter off, say 0x1418, `send_to_actor_id(0x411, SWITCH_PRESSED)`, set 0x35A, timer 2, hide the timer; 6: timer 2; then `play_animation(state)` | none | – | – | 1..6 | – | – |
| C19 | `func_80800350_chwaspstatue` (message), `chwaspstatue_entrypoint_0` (time up) | r/w state, ids bits 8..0 | `STRUCK`: flag 0x6DA once → say 0x1417 → 1; `SHOT`: state 1 → 2, `start_track(14)`; state 3 → hits −1, 0 → 5, `start_track(14)` → 1; `SHOT_END` 21 → 3, set 0x6D8 → 3; `PRE_DRAW`: `standard_pre_draw`, `set_fade_color(remap_clamped(timer, 0, 2, 0, 255), 255)` (`func_800DF6BC`) → 1; `DIALOG_CHOICE` (0x30, 4a group 3's; P1-03): high half 0x1416 → low half ≠ 0 ? 20 : 10; else 0; time up: the marker's actor → state 4 | **the fade value's truncation** | the hit count's 9-bit wrap below 0 (hits only in state 3, which ends at 0) | – | – | – | the expiry's first argument |
| C20 | `func_80800544_chwaspstatue` (door first update) | – | `store_progress_flag(0x9FD, main has 0x20 and flag 0x35A)`; 5a-1 `door::make_sliding(rotation y, rotation x + 90, scale · 346, 0x83, 0x9FD)`, `set_move_time(2)`, `set_open_delay(0.5)`, `use_sound_preset(5)`, `set_event(0, 0x1D, 0x810)`, `set_event_flag(0, 0x3DF)` | as 5a-1's C4, C7 | – | – | – | – | – |
| C21 | `func_8080000C_chelectricfence` (first update), `func_8080000C_charea51gate` | w words 0..2, 4..6 (the gate: word 6 = word 2 + 40) | fence: `current_map() == 0x124` → `clear_prop_flag`, collidable off; both: `scaled_model_bounds` → words 0..2 / 4..6; gate: `set_target_class(2)` | none | – | – | – | – | the fence's missing `return` |
| C22 | `func_80800060_chelectricfence` (update), `func_80800054_charea51gate` | r/w timer; r state, activity bit 12 | fence: `step_timer(timer)` → collidable on; loop sound while state 1 (ROM); state 1, bit 12, `chance(0.2)` → 4d `electric_arc(words 0..2, 4..6)`; gate: bit 12 and `chance(0.15)` → the arc | none | – | – | – | – | – |
| C23 | `func_8080010C_chelectricfence` (message) | w timer | `STRUCK`: `marker_position(contact)`, 4d `electric_zap`, timer 0.2, collidable off → 1 (a test of the contact's kind with an empty body); `ACTIVATED`: collidable = main present and not 0x8000 → 1; else 0 | none | – | – | – | – | the empty test |
| C24 | `func_808000A0_charea51gate` (message), `func_80800228` (blown up) | – | `TOUCHED`: contact position; kind 0: the toucher lacks 0x8000 → `StateMachineWorld::hit(player, 5, own, contact)` (`func_800F79DC`; formerly hit_player), else shock only when `bt_core::time::masked(3) == 0`; shock → `electric_zap` → 1; `SHOT`: `explode_at(the shot's position, 2)` → 1; `EXPLODED` (0x90, 4d L5's; P1-03): blown up → 1; `ACTIVATED`: present and not 0x8000 → `heed_hit_sources(1)`, else `ignore_hit_sources(1)` → 1; else 0. Blown up: 4d `exploder::api::set_exploder_radius(of_marker(MessageReplies::pointer()), 0x3C)` (`chexploder_entrypoint_12`), one-shot (ROM), `mark_for_deletion`, set 0xA7 | none | – | – | `SHOT` with a projectile marker | – | – |
| C25 | the 15 getters | – | – | none | – | – | – | descriptors (Q-5a2-4: footwear's word 15) | – |

## 3. State

- **T1 `ClimbBase`** (local): words 0..2 `top`, word 3 `style`.
- **T2 `Signpost`** (local): word 4 `hint`.
- **T3 `Footwear`** (local): words 0..2 `home`, 3 `cooldown`, 4
  `target_alpha`, 5 `kind`, 6 `state` (the kind's own state, not the
  territory bits), 7 `angle`.
- **T4 `FieldBox`** (local, fence and gate): words 0..2 `low`, words 4..6
  `high`; word 3 unused.
- **Views (R-view), L1:** climb base: ids bits 8..0 `top_kind`, activity bits 31..16 `activity_range` (main's `ActivityFlags::radius()` / `set_radius`: the demand is met, Q-5a2-8); ids bits 8..0 have no accessor on main (missing item, see U1); signpost: territory bit 0 `long_reach`; footwear: lifecycle
  bit 16 `available` (main's `LifecycleFlags::visible`, Q-5a2-8), presentation bits 23..20 `wearer` (no accessor on main: missing item, see U2), the
  +0x50 field `pickup_yaw` (stage F's `target_pitch` slot, used for a
  yaw); crash mat: lifecycle bit 20 `off_last_frame` (`LifecycleFlags::kind_latch` (PS-1; provisional, D-W5-8)), `timer` as
  `cooldown`; wasp statue: ids bits 8..0 `hits_left`, `timer`; fence:
  `timer` as `stun`.

## 4. Types

- **`ClimbBaseData { scale_presets: Vec<(i32, f32)> }`** (K6, O14; ends
  at style 4).
- **`FootwearRow { ability, interrupt, timer, sparkle, hint }`** (five
  halfwords) and **`FootwearData { rows: Vec<FootwearRow>, sounds }`**.
- `TimerExpiry` 3 `WASP_STATUE` (P3-21's list, as U3's): not on main; this module declares `WASP_STATUE: TimerExpiry = TimerExpiry(3)` (main declares expiry ids at their owners, as `vitals::air::AIR_RAN_OUT`) and sets it with `timers::set_timer_expiry`.
- Bundles: `TriggersWorld` (K3) over main's `ActorWorld + ProgressWorld + PlayerWorld + PartyWorld + StateMachineWorld + PhysicsWorld + EffectsWorld + TalkWorld + DialogWorld + PodWorld + TimerWorld + TimerState + SoundWorld + EngineWorld` + 5a-1's `DoorWorld` (the wasp statue's door).
- Messages used: `TOUCHED`, `STRUCK`, `SHOT`, `SHOT_END` (0xB, not in main's catalogue: missing item, see U2), `PRE_DRAW`,
  `ACTIVATED`, `DIALOG_ENDED`, `EXPLODED` (0x90, 4d L5), U1's
  `switch::messages::SWITCH_PRESSED`; 4a group 3's 0x2F `DIALOG_STEP` and
  0x30 `DIALOG_CHOICE` (P1-03: not 5c-6's `DIALOG_CUE`, 5b-2's
  `COUNT_QUERY`), 0x52 `DIALOG_AIM_YOURSELF` (main's catalogue name; formerly the working name DIALOG_CAMERA).

## 5. Functions

| Id | Original(s) | Rust item | Kind | Contract row | fixed/preferred |
|---|---|---|---|---|---|
| F1 | `func_80800000_chclimbbase` | `climb_base::find_top(world, actor) -> Option<Vec3>` | private | C1 | preferred |
| F2 | `func_808000FC_chclimbbase` | `climb_style(world) -> i32` | private | C2 | preferred |
| F3 | `func_80800128_chclimbbase` | `climb_base::first_update` | hook | C2 | fixed |
| F4 | `func_80800200_chclimbbase` | `climb_base::update` | hook | C3 | fixed |
| F5 | `chclimbbase_entrypoint_0`, `_1` | `climb_entry`/`_info`, `climb_facing_entry`/`_info` | pub | C25 | fixed |
| F6 | `chsignpost_entrypoint_0` | `signpost::entry`/`info` | pub | C25 | fixed |
| F7 | `func_8080000C_chsignpost` | `signpost::first_update` | hook | C4 | fixed |
| F8 | `func_80800058_chsignpost` | `signpost::update` | hook | C5 | fixed |
| F9 | `func_8080019C_chsignpost` | `signpost::on_message` | message hook | C6 | fixed |
| F10 | `func_80800230_chsignpost` | `on_dialog_ended(world, actor)` | private | C6 | preferred |
| – | `func_80800264_chsignpost` | dropped (empty; `DIALOG_STEP` answers 1) | – | C6 | – |
| F11 | `func_80800274_chsignpost` | `show_hint(world, actor)` | private | C7 | preferred |
| F12 | `func_80800000_chfootwear` | `footwear::first_update` | hook | C8 | fixed |
| F13 | `func_808000B8_chfootwear` | `footwear::update` | hook | C9 | fixed |
| F14 | `func_80800364_chfootwear` | `footwear::on_message` | message hook | C12 | fixed |
| F15 | `func_80800424_chfootwear` | `set_state(world, actor, state: u32)` | private | C10 | preferred |
| F16 | `func_8080050C_chfootwear` | `can_take(world, actor, player, commit: bool) -> bool` | private | C11 | preferred |
| F17 | `func_80800644_chfootwear`, `func_80800664_…` | `may_take(world, actor, player)`, `take(world, actor, player)` | private (thin) | C11 | preferred |
| F18 | `chfootwear_entrypoint_0` to `_4` | `footwear::entry_0`/`info_0` … `entry_4`/`info_4` (Q-5a2-10) | pub | C25 | fixed |
| F19 | `func_80800000_chdeflect` | `deflector::first_update` | hook | C13 | fixed |
| F20 | `func_80800034_chdeflect` | `deflector::update` | hook | C13 | fixed |
| F21 | `chdeflect_entrypoint_0` | `deflector::entry`/`info` | pub | C25 | fixed |
| F22 | `func_80800000_chcrashmat`, `func_80800000_chjellycastle` | `crash_mat::update` (both aliases) | hook (merged, N-6) | C14 | fixed |
| F23 | `chcrashmat_entrypoint_0`, `chjellycastle_entrypoint_0` | `crash_mat::entry`/`info`, `jelly_castle_entry`/`_info` | pub | C25 | fixed |
| F24 | `func_80800000_chfantasybounce` | `bounce::first_update` | hook | C15 | fixed |
| F25 | `chfantasybounce_entrypoint_0`, `_1` | `bounce::placed_entry`/`_info`, `free_entry`/`_info` | pub | C25 | fixed |
| F26 | `func_80800000_chbobpanel` | `bob_panel::first_update` | hook | C16 | fixed |
| F27 | `func_8080004C_chbobpanel` | `bob_panel::on_message` | message hook | C16 | fixed |
| F28 | `chbobpanel_entrypoint_0` | `bob_panel::entry`/`info` | pub | C25 | fixed |
| F29 | `func_80800000_chwaspstatue` | `wasp_statue::first_update` | hook | C17 | fixed |
| F30 | `func_8080003C_chwaspstatue` | `wasp_statue::update` | hook | C17 | fixed |
| F31 | `func_80800134_chwaspstatue` | `set_state(world, actor, state: u32)` | private | C18 | preferred |
| F32 | `func_80800350_chwaspstatue` | `wasp_statue::on_message` | message hook | C19 | fixed |
| F33 | `chwaspstatue_entrypoint_0` | `wasp_statue::time_up(world, marker: MarkerId)` | pub (TimerExpiry 3) | C19 | fixed |
| F34 | `chwaspstatue_entrypoint_1`, `_2` | `wasp_statue::entry`/`info`, `door_entry`/`door_info` | pub | C25 | fixed |
| F35 | `func_80800544_chwaspstatue` | `wasp_statue::door_first_update` | hook | C20 | fixed |
| F36 | `chelectricfence_entrypoint_0` | `electric_fence::entry`/`info` | pub | C25 | fixed |
| F37 | `func_8080000C_chelectricfence` | `electric_fence::first_update` | hook | C21 | fixed |
| F38 | `func_80800060_chelectricfence` | `electric_fence::update` | hook | C22 | fixed |
| F39 | `func_8080010C_chelectricfence` | `electric_fence::on_message` | message hook | C23 | fixed |
| F40 | `charea51gate_entrypoint_0` | `area51_gate::entry`/`info` | pub | C25 | fixed |
| F41 | `func_8080000C_charea51gate` | `area51_gate::first_update` | hook | C21 | fixed |
| F42 | `func_80800054_charea51gate` | `area51_gate::update` | hook | C22 | fixed |
| F43 | `func_808000A0_charea51gate` | `area51_gate::on_message` | message hook | C24 | fixed |
| F44 | `func_80800228_charea51gate` | `blow_up(world, actor)` | private | C24 | preferred |

Counting (originals): climb base 6 (F1..F5: 4 + 2 getters), signpost 7
(F6..F11 with the dropped one), footwear 12 (F12..F16: 5, F17: 2, F18:
5), deflector 3, crash mat 2 + jelly castle 2 (F22: 2, F23: 2), bounce 3,
bob panel 3, wasp statue 8 (F29..F33: 5, F34: 2, F35), electric fence 4,
gate 5: 55.

## 6. The cut

| Module (mapping) | Functions | C lines |
|---|---|---|
| `interactables::climb_base` | 6 | 155 |
| `interactables::signpost` | 7 | 143 |
| `interactables::footwear` | 12 | 364 |
| `interactables::deflector` | 3 | 52 |
| `interactables::crash_mat` (with the jelly castle, N-6) | 2 + 2 | 52 + 51 |
| `interactables::bounce` | 3 | 65 |
| `interactables::bob_panel` | 3 | 63 |
| `interactables::wasp_statue` | 8 | 252 |
| `interactables::electric_fence` | 4 (of 6) | 176 (the TU; 4d owns `_1`, `_2`) |
| `interactables::area51_gate` | 5 | 116 |

## 7. Idioms

- **N-6:** one update for both mats; two `kind!` entries; the jelly
  castle's update alias sits on `crash_mat::update`.
- **Timers:** `bt_core::time::FrameTime::step_timer` (`func_800D9078`),
  `step_timer_or_expire` (`func_800D90A4`), `count_up_to_limit`
  (`func_800D91EC`); `remap_clamped` (`func_800F10B4`); `distance`
  (`func_800EEAD4`).
- **Footwear's two wrappers** are kept (F17): each caller states its
  intent (look or take).
- **The fence's zap and arc** are 4d's functions, called with this
  kind's box (T4) and 4d's ROM records.
- **The wasp statue's door** is 5a-1's library with this kind's numbers
  (as U2's members).

## 8. Names

`climb_base` (`ClimbBase`: `top`, `style`; `find_top`, `climb_style`,
`climb`, `climb_facing`); `signpost` (`Signpost`: `hint`;
`show_hint`, `long_reach`); `footwear` (`Footwear`, `FootwearRow`,
`can_take`, `may_take`, `take`, `available`, `wearer`, `pickup_yaw`);
`deflector`; `crash_mat` (`jelly_castle`); `bounce` (`placed`, `free`);
`bob_panel`; `wasp_statue` (`hits_left`, `time_up`, `door`);
`electric_fence`, `area51_gate` (`FieldBox`: `low`, `high`; `stun`,
`blow_up`).

## 9. For spec and adapter

- **Assembly checks:** C11's wrappers without `return` (the result is
  the callee's: the port returns it); C16's height call without an
  argument; C2's 16-bit store; C19's fade truncation.
- **Oracle trials:** a climb at scale 1 and at a preset scale; the first
  sign and a later one with and without cheat 6; footwear taken, worn
  off, returned (each kind once); the wasp statue solved and timed out;
  the fence struck; the gate touched with and without 0x8000 and blown
  up.
- **Adapter:** T1..T4 words; the views; `ClimbBaseData`, `FootwearData`
  from the tables (rows as they are).

## 10. Considered and rejected

- **The jelly castle under `world::environments`:** N-6 and Q-5-8
  (assumed moved).
- **Footwear's state in the territory bits:** the C keeps it in word 6;
  the territory bits are untouched, so the port keeps word 6.
- **One first update for the fence and the gate:** the map test and the
  word-6 adjustment differ; the box is shared (T4).

## 11. Open questions

- **Q-5a2-10** (footwear names): the five entries are named by index
  (`entry_0` … `entry_4`); the move each row tests (its ability) names
  it. Options: (a) name them by the move (adapter reads the table);
  (b) keep the index. Recommendation (a) when the K0 author has the
  ability names; provisional (b).
  **Answered (2026-12-12, P2-22):** (b) stands: the index names stay
  provisional; they are renamed by their move once the ability names
  exist (the author renames at will).
- Q-5a2-4 (footwear's descriptor word 15), Q-5a2-8 (lifecycle bit 16,
  activity bits 31..16): in `switch_sets.md` and `mumbo_pad.md`
  (answered there: P3-10, P1-17).

## 12. Checks

Read in full: the eleven TUs (with `ch/jellycastle.c`); 4d L7's
`prop_search.rs` (F21); 5a-1's `door.md` (the library's entry points);
`bt_core::time` and `math::scalar` (the timer and remap names). L1:
named (T1..T4, the views). O7: F22, F17. O9: C2, C5, C19. Compiled
(`cargo check`).

## Decision round 5a (2026-12-19, provisional)

Decided provisionally by the coordinator (the author's rule of 2026-12-19); rows in `claude-workspace/wave5/coord/plancheck/DECISIONS_5A_DRAFT.md`. Where this section and the text above differ, this section holds.

- **Order (D-W5-33).** Before this unit: U1, PS-0 (the jelly castle mapping), PS-1, PS-2.
- **Fade colour (D-W5-19).** `set_fade_color` is PS-2's `ModelRenderWorld` method (not on main before PS-2).
- **Mapping (D-W5-31).** PS-0 moves `ch/jellycastle.c` to `interactables::crash_mat`.
- **Flag names (D-W5-8, D-W5-9).** PS-1 (a pre-step before the group units) adds the neutral accessors by storage: lifecycle bit 20 `LifecycleFlags::kind_latch`, bit 19 `kind_latch_2` (main's `ambient_alternate` and `loop_volume_raised` become the effects kinds' private views), bit 24 `lifecycle_bit_24`, bits 28..27 the setter `set_controller`; ids bits 8..0 `ActorIds::kind_value` (no longer K0c's); presentation bits 23..20 `PresentationFlags::kind_index`, bit 2 `presentation_bit_2`; behaviour bit 29 `BehaviourFlags::kind_behaviour_bit_29`; the marker word +0x28 bits 12 and 13 `marker_bit_12`, `marker_bit_13`; the marker +0x18 bits 20..17 `contact_kind` (each with its setter). Where this plan calls one of them "not on main", "missing", "W-3" or "K0c adds it", PS-1 holds; each kind wraps the accessor in its private view by meaning. Bits main names after a framework decider keep main's name (territory 17 `cutscene_only`, behaviour 30 `talk_latched`, lifecycle 16 `visible`); the kind's view wraps them.
- **Message 0x0B (D-W5-10).** `Message::SHOT_END`, added by PS-1 (with `pod.rs`'s literal and `heal.rs`'s local `CANCEL` pointed at it). Where this plan says it is not in the catalogue, PS-1 holds.
- **Shared up-calls (D-W5-19).** PS-2 adds to the owner traits, with the stubs of every implementor: `SoundWorld::{set_default_sound, set_default_volume, set_default_pitch, play_sound_list, play_sound_with_pitch_and_volume, play_packed_sound, play_packed_positional_sound, play_sound_script, play_positional_sound_muffled, play_positional_sound_muffled_underwater, set_source_position, set_source_audible_range, stop_source}`, `ModelRenderWorld::{set_extra_scale, set_fade_color}`, `ViewWorld::{current_view_rotation, current_view_sees_sphere}`, `SessionWorld::unlock_frontend_entry`, and 5d-1's `tannoy::announce` with `TannoyWorld` (D-W5-20). Where this plan calls one of them missing, plans an R-up for it in this unit, or names it as if it were on main, PS-2 holds and this unit uses PS-2's name.
