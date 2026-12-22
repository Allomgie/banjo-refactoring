# Plan: `bt_game_content::world::environments::witchyworld::food_stands`, `bt_game_content::world::environments::witchyworld::burger_stand` (from `ch/friesstand.c`, `ch/foodwarn.c`, `ch/burgerstand.c`, decomp `dd255b2`)

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

> **Plan check 5d-2 (2026-12-22):** tool 47 = plan 47, names in full; §2.1 gives main's items (the
> group's map is `power_huts.md` §0.4; where a row's word differs, they
> win); row C6f: an undrawn point at the first time ends the function;
> the content state is `Content::environments.food_stands`; record `claude-workspace/wave5/coord/plancheck/PC_5d-2.md`.

Group 5d-2; shared sections in `power_huts.md` §0. 5-0 N-11: the two
stands are **copies that differ**, with `food_stands` as the common
module.

## 1. Summary

Witchyworld's two food stands, each four kinds: a **vendor** (burger
0x32B, fries 0x32D) behind a **shutter door** (0x32F, 0x331; 5a-1's
sliding door bound to the stand's flag), opened by a **switch** (0x330,
0x332; 5a-2's switch library) that also wakes the vendor
(`messages::SWITCH_REPORTED`, §0.2); the vendor talks through 4a g3's approach kit and
sells the item (burgers 0x4B, fries 0x4C: topped up to five) shown by a
spawned **counter item** (0x32C, 0x32E) as its partner. The **food
warning** (0x4BF) talks to a player who walks off with food. 47
functions: fries 21, warning 6, burger 20. The near copies merge into
`food_stands::common` (R-param, `StandParams`); each original keeps a
thin wrapper with its alias where its kind's descriptor names it.

## 2. Contract (ids C)

Vendor: local block T1 `VendorLocal` (the talk point at +0x18: the
door's position at the vendor's height); partner (+0x3C) the counter
item's marker; lifecycle bit 16 `visible` (4a g3); the ids word's nine
bits `kind_value` (fries: the idle count). Data block 1: the expression.
Warning: local block T2 `WarningLocal` (two side points); `kind_latch`
(the side at entry); `kind_value` (was in range). The approach records,
text tables and framings are ROM rows of `StandParams`.

| Id | Original | Reads / writes | Calls, in order | Stop points | Raw values | Wraps | Domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `chburgerstand_entrypoint_0`, `chburgerstand_entrypoint_1`, `chburgerstand_entrypoint_2`, `chburgerstand_entrypoint_3`, `chfriesstand_entrypoint_0`, `chfriesstand_entrypoint_1`, `chfriesstand_entrypoint_2`, `chfriesstand_entrypoint_3`, `chfoodwarn_entrypoint_0` | – | – | – | – | descriptors: vendor (animation table, update C3/C4, `follow_path`, standard draw, on-remove C7, first update C2, spawn hook, message C8); counter item (C14 first update; `do_nothing`); door (`door::update`, C15, `door::on_message`); switch (`switch::update`, C16, C17); warning (C22, C23, C24) | – | registry rows | – |
| C2 | `func_80800030_chburgerstand`, `func_80800030_chfriesstand` (vendor: first update) | visible; local | `ending_cutscene_runs` → `play_animation(params.ending)`; else visible := `progress_flag(params.flag)`; `set_active(visible)`; door := `first_of_id(params.door)` → talk point := its position, y := own y | none | the visible bit stored by a byte write of +0x65 (the same bit) | none | ending; door found | – | – |
| C3 | `func_808000C4_chburgerstand` (burger: update) | state; partner | C9 expression step (animation 0xDC, 0.32..0.95); `push_out_of_cylinder(main player, talk point, 300, −10, 260)`. `IDLE`: C5, C6, C10. `SERVING`, `ENDING`: C5, C6. `SELLING`: `play_one_shot_at(position, sale, 0.7)`; `is_stopped` → `add_items(BURGERS, 5 − item_count(BURGERS))`, `start_track(14)`, `play_animation(IDLE)`, `mark_marker_for_deletion(partner)`, partner := none, `start_dialog(own, SOLD_BURGER, 6, position, 0x51)` | none | – | none | states 1..4 | – | – |
| C4 | `func_808000C4_chfriesstand` (fries: update) | state; partner; `kind_value` | C9 (animation 0xD0, 0.45..0.85); cylinder radius 200. `IDLE`: C5f idle; `has_passed(0.999)` → count < 2 → +1, else `play_animation(COOKING)`; C10. `COOKING`: C5f cook, C6f; `is_stopped` → count 0, `IDLE`; C10. `SERVING`: idle. `SELLING`: sale sound 0.7; `has_passed(0.837)` → partner present → `start_track(14)`, `add_items(FRIES, 5 − count)`, delete partner, none; text := `has_transformation_in(main player, TransformationMask(0x200))` ? `SOLD_FRIES_ALT` : `SOLD_FRIES`, `start_dialog`; `is_stopped` → count 0, `IDLE`. `ENDING`: idle; stopped → `ENDING_COOK`. `ENDING_COOK`: cook, C6f; stopped → `ENDING` | none | the count compared unsigned | none | states 1..6; counts 0..2 | – | – |
| C5 | `func_808004DC_chburgerstand` (burger sounds) | – | `play_one_shot_at` ×3 (three rows, 0.02, 0.04, 0.11), `play_one_shot_at_any` ×3 (rows with their times) | none | K&R (`actor | 0`) | none | – | sound stubs | the results |
| C5f | `func_808005F0_chfriesstand` (idle), `func_80800620_chfriesstand` (cook) | – | idle: `play_one_shot_at_any(row, times)`. Cook: `play_one_shot_at` ×4 (0.08, 0.23, 0.34, 0.42), `play_one_shot_at_any` ×1 | none | K&R | none | – | stubs | – |
| C6 | `func_808005AC_chburgerstand` (steam) | – | `first_passed(times)` and `drawn_point_or_position(marker, 4)` drawn → y − 30; emitter := `run_particle_script(none, point, None, scale, steam)`; `configure_emitter(emitter, EmitterSetting::VelocityCone)`: cone (45, (yaw − 50) as i16, (scale × 10) as i16, 60, (yaw + 50) as i32, (scale × 20) as i32)`; `spawn_particles(emitter, 3)` | **O9**: the four float-to-integer conversions (finite in the domain) | – | none | – | – | – |
| C6f | `func_808006D4_chfriesstand` (steam) | – | `has_passed(0.345)`: the point not drawn → return (the second time point is not tested); point 20 along the yaw; `add_emitter(12)`, `run_particle_script`, `set_vertical_acceleration_range(−100, −100)`, cone (15, yaw ∓ 50, scale × 300 / 450), `spawn_particles(emitter, 12)`. `has_passed(0.43)` and drawn: `add_emitter(5)`, script at scale × 1.2, accel (−800, −1000), cone (−25, yaw + 90 ∓ 10, scale × 200 / 400), `spawn_particles(emitter, 5)` | **O9** as C6 | – | none | – | – | – |
| C7 | `func_80800284_chburgerstand`, `func_80800398_chfriesstand` (on-remove) | – | C12 | none | – | none | – | – | – |
| C8 | `func_808002A4_chburgerstand`, `func_808003B8_chfriesstand` (vendor: message hook) | visible; partner | `DIALOG_ENDED` → C13; `DIALOG_STEP` → C18; `PLAYER_NOTICE` → `main_player_set_control_lock_at(ControlLock::LISTENING, Some(position))`; `AFTER_LOOP` → C19; `DIALOG_AIM_YOURSELF` → `set_shot_scaled(framing, scale)`; `messages::SWITCH_REPORTED` → visible := true, `play_animation(params.serving)`, `set_timer(0)`, `set_active(true)`, partner → its visible := own, `main_enter_pod_with_node_camera(own, None, params.shot, 0x30)`, `start_dialog(own, params.opening, 4, position, params.voice)`; `RESOURCES_ACQUIRED` → C11; `RESOURCES_RELEASED` → C12; `ACTIVATED` → `item_count(params.item) == 0` → `defer_message(actor, 0)`; `RESOLVE_DIALOG` (0xB8, 4a g3; P1-03): low half 1 → partner ? `params.query[0]` : `[1]`; 2 → `[2]` : `[3]`; else 0. Handled 1, others 0 | none | the halves of the argument as `i16`; the query's reply is a text id | none | messages; query 1, 2, others | – | – |
| C9 | (inside C3, C4) | – | block 1 present → `update_expression` (no given target); `animation_id ≠ params.talk_animation` or not `timer_within(params.look_window)` → `set_look_pause(1)` | none | – | none | – | – | – |
| C10 | `func_80800754_chburgerstand`, `func_808009A4_chfriesstand` (approach) | – | `approach_by_form(position, rules, texts)` some → `main_player_set_control_lock_at(ControlLock::LOCKED, Some(position))` | none | the table passed with its count | none | – | – | – |
| C11 | `func_808006B4_chburgerstand`, `func_80800904_chfriesstand` (acquire) | block 1 | absent → `acquire_expression(1, params.expression_model)`, `set_look_limits(50, 20)`, `set_range(1000)` | none | fries passes the floats as their bits (K&R) [D] | none | – | – | – |
| C12 | `func_80800720_chburgerstand`, `func_80800970_chfriesstand` (release) | block 1 | present → `release_expression(1)` | none | identical | none | – | – | – |
| C13 | `func_808007A0_chburgerstand`, `func_808009F0_chfriesstand` (dialog ended) | state; count | `params.opening` → `main_release_pod(false)`, (fries: count 0), `play_animation(IDLE)`. The sold texts (burger one, fries two) → `main_player_rest_and_lock(ControlLock::NONE)`, `play_animation(IDLE)`. Else partner and `role_of_dialog(dialog, texts) == DialogRole::REPEAT` → `play_animation(params.selling)`, the partner's `play_animation(2)`; else `play_animation(IDLE)`, `set_main_player_control_lock(ControlLock::NONE)`, (fries: count 0) | none | the answer is not read | none | dialogs; role `REPEAT` and others | – | – |
| C14 | `func_808009C4_chburgerstand`, `func_80800C34_chfriesstand` (counter item: first update) | – | nothing | none | – | none | – | – | – |
| C15 | `func_808009CC_chburgerstand`, `func_80800C3C_chfriesstand` (door: first update) | position | map `SAUCER_OF_PERIL` → `clear_prop_flag`; y −= 225; ending → flag none, `start_animation(4)`; else `params.flag`; `make_sliding(0, 90, 225, 0x20, flag)` exists → `set_move_time(2.0)` (burger twice), `use_sound_preset(3)` | none | burger's second `set_move_time` stores the same value again (not observable, PORTING_GUIDE §6.7: merged into one call) | none | ending; door kept or deleted | – | the second store |
| C16 | `func_80800A8C_chburgerstand`, `func_80800CF0_chfriesstand` (switch: first update) | switch part | `bind_flag(params.flag)`; `deactivate_when_pressed` | none | – | none | – | – | the result of `bind_flag` |
| C17 | `func_80800AB8_chburgerstand`, `func_80800D1C_chfriesstand` (switch: message hook) | – | `switch::messages::SWITCH_PRESSED` → `door::messages::OPEN` to `params.door`, `messages::SWITCH_REPORTED` to `params.vendor`, 1; else `switch::on_message` | none | K&R: the argument passed through in its register to `switch::on_message` [D] | none | – | – | – |
| C18 | `func_8080087C_chburgerstand`, `func_80800AEC_chfriesstand` (dialog step) | – | partner and role `DialogRole::REPEAT` → front := own position + `params.walk_distance` along the yaw; player := the main player's sensed position; `distance > 50` → `set_main_player_control_lock(ControlLock::NONE)`, `main_player_reset_drone_walk()`, `main_player_set_drone_on_arrival(Some(hook that calls `forward_player_notice`), own marker as `i32`)`, `main_player_walk_to(front, WalkPace::Speed(170.0))` | none | – | none | distance band 50 | – | – |
| C19 | `func_80800940_chburgerstand`, `func_80800BB0_chfriesstand` (spawn the counter item) | partner | item := `spawn_at_actor(params.counter_item, actor)` (re-lookup, K5); `set_scale(item, own scale)`; `set_tint(item, tint_as(own))`; partner := item's marker; item's visible := own | none | the spawn panics when it fails (4a g2) | none | – | – | – |
| C20 | `func_80800000_chfoodwarn` (`side_point`) | – | `first_prop_with_id_near(0x521 + side, position)`, its position | none | no prop: outside the domain | none | sides 0, 1 | – | – |
| C21 | `func_80800074_chfoodwarn` (`nearer_first_side`) | local | `distance_squared_xz(player, side 0) < (player, side 1)` | none | – | none | equal distances | – | – |
| C22 | `func_8080003C_chfoodwarn` (first update) | local | side 0 := C20(0) (+0x28); side 1 := C20(1) (+0x18) | none | K&R | none | – | – | – |
| C23 | `func_808000D4_chfoodwarn` (update) | latch; `kind_value`; content | has food := `item_count(BURGERS) ≠ 0 or item_count(FRIES) ≠ 0`; player := sensed position; in range := `player_in_territory`; in range and not was → latch := C21. In range: latch, not was, food → content warning's `first_dialog` := `WARNING_TEXTS + variant`, `approach(position, warning)`; else `approach(position, plain)`. Was := in range | none | the text written into the record (a mutable static: content state, K6) | none | in range, was, food | – | – |
| C24 | `func_808001F4_chfoodwarn` (message hook) | `kind_value` | `DIALOG_ENDED` → 1. `ACTIVATED` → `probe_floor_ahead` (result dropped), was := `player_in_territory` (nine bits), 1. Others 0 | none | a dead comparison on the message (no effect) | none | – | – | – |

O6, O7: none (C13's and C15's differences are parameters). O9: C6, C6f.

### 2.1 Main items of the calls (plan check 5d-2, 2026-12-22)

Trait `FoodStandsServices: ActorWorld` for both modules; the doors and
switches add `DoorWorld` and `SwitchWorld`, the food warning
`ContentWorld`. The rest is `power_huts.md` §0.4.

| Plan word (rows) | Original | Main item | Reach |
|---|---|---|---|
| the expression (C9, C11, C12) | `_suexpression_entrypoint_7`, `_8`, `_10`, `_12`, `_17`, `_18` | `Actor::{acquire_expression, release_expression}`, `ExpressionBlock::{set_look_limits, set_range, set_look_pause}` | D; `expression::update_expression` S |
| the lock (C8, C10, C13, C18) | `func_80090734`, `func_80090708`, `func_8008FC9C` | `main_player_set_control_lock_at(lock: ControlLock, target: Option<&Vec3>)`, `set_main_player_control_lock`, `main_player_rest_and_lock`; `ControlLock::{NONE, LOCKED, LISTENING}` | S |
| the walk (C18) | `func_8008F8B0`, `func_8008F904`, `func_8008F990` | `main_player_{reset_drone_walk, set_drone_on_arrival, walk_to}`; the arrival hook as `ice_key_vault_door`'s `notice_on_arrival` | S |
| the steam (C6, C6f) | `func_800B53A4`, `func_800BABB8`, `func_800BA994`, `func_800BA610`, `func_800BA22C` | `ParticleWorld` methods; `EmitterSetting::VelocityCone`; the vertical acceleration range has **no** `EmitterSetting` variant on main: this unit adds `VerticalAccelerationRange(f32, f32)` | S |
| `drawn_point_or_position` (C6, C6f) | `_subaddieskeleton_entrypoint_3` | `kit::skeleton::drawn_point_or_position` | S |
| the dialogs (C13, C18, C23) | `_subaddiedialog_entrypoint_7`, `_8`, `_9`, `_11` | §0.4's talk kit; the warning's text is `ApproachDialog::first_dialog` | S |
| the food (C3, C4, C8, C23) | `func_800D175C`, `func_800D1A04` | `inventory::add_items(world, item: i32, delta)`, `Inventory::count(item)`; `ItemId(i32)` holds the numbers | S |
| text ids (T4) | – | `DialogId(pub u32)` (D-W5-84; was `TextId`) | – |
| the switches' descriptors (C1) | – | the library's animation table and `switch::update`; no handler entry | – |

## 3. State (ids T)

T3 content: `FoodStandsContent { warning: ApproachDialog }` as
`Content::environments.food_stands` (`Environments` in `state.rs` is
still empty) (the warning record, initialised from ROM; C23
writes its text). ROM: `FoodStandsData { burger: StandRows, fries:
StandRows, plain: ApproachDialog, warning: ApproachDialog }` with
`StandRows { animations, rules: ApproachRules, texts: [FormDialog; 5],
framing: [f32; 4], sounds, steam }` (O14).

## 4. Types (ids T)

```rust
/// T1. The vendor's local block: the talk point.
pub struct VendorLocal { pub talk_point: Vec3, pub unread_24: [u32; 5] }
/// T2. The warning's local block (R-local).
pub struct WarningLocal { pub second_side: Vec3, pub unread_24: u32, pub first_side: Vec3, pub unread_34: u32 }
/// T4. What the two stands' copies differ in (R-param; one `const` per stand).
pub struct StandParams { pub vendor: ActorId, pub counter_item: ActorId, pub door: ActorId,
    pub flag: GameFlag, pub item: ItemId, pub serving: AnimationIndex, pub selling: AnimationIndex,
    pub ending: AnimationIndex, pub talk_animation: i32, pub look_window: (f32, f32),
    pub shot: i32, pub opening: DialogId, pub voice: i16, pub sold: &'static [DialogId],
    pub query: [DialogId; 4], pub expression_model: i16, pub walk_distance: f32,
    pub counts_idles: bool, pub rows: fn(&FoodStandsData) -> &StandRows }
pub mod burger_stand::states { /* IDLE 1, SERVING 2, SELLING 3, ENDING 4 */ }
pub mod food_stands::fries_states { /* IDLE 1, COOKING 2, SERVING 3, SELLING 4, ENDING 5, ENDING_COOK 6 */ }
```

## 5. Functions (ids F)

| Id | Original(s) | Rust item | Kind | Row | |
|---|---|---|---|---|---|
| F1 | `chburgerstand_entrypoint_0`, `chburgerstand_entrypoint_1`, `chburgerstand_entrypoint_2`, `chburgerstand_entrypoint_3` | `burger_stand::{vendor, burger, door, switch}_info` | kind | C1 | fixed |
| F2 | `chfriesstand_entrypoint_0`, `chfriesstand_entrypoint_1`, `chfriesstand_entrypoint_2`, `chfriesstand_entrypoint_3` | `food_stands::{fries_vendor, fries_tray, fries_door, fries_switch}_info` | kind | C1 | fixed |
| F3 | `chfoodwarn_entrypoint_0` | `food_stands::food_warning_info` | kind | C1 | fixed |
| F4 | `func_80800030_chburgerstand`, `func_80800030_chfriesstand` | `common::vendor_first_update(world, actor, &StandParams)` + two thin hooks | merged (R-param) | C2 | preferred |
| F5 | `func_808000C4_chburgerstand` | `burger_stand::vendor_update` | hook | C3 | fixed |
| F6 | `func_808000C4_chfriesstand` | `food_stands::fries_vendor_update` | hook | C4 | fixed |
| F7 | `func_808004DC_chburgerstand` | `burger_stand::play_stand_sounds` | private | C5 | preferred |
| F8 | `func_808005F0_chfriesstand`, `func_80800620_chfriesstand` | `play_idle_sounds`, `play_cook_sounds` | private | C5f | preferred |
| F9 | `func_808005AC_chburgerstand` | `burger_stand::emit_steam` | private | C6 | preferred |
| F10 | `func_808006D4_chfriesstand` | `food_stands::emit_fries_steam` | private | C6f | preferred |
| F11 | `func_80800284_chburgerstand`, `func_80800398_chfriesstand` | `common::vendor_on_remove` | merged (identical) | C7 | fixed |
| F12 | `func_808002A4_chburgerstand`, `func_808003B8_chfriesstand` | `common::vendor_on_message(…, params) -> i32` + thin hooks | merged | C8 | preferred |
| F13 | `func_808006B4_chburgerstand`, `func_80800904_chfriesstand` | `common::acquire_expression(…, params)` | merged | C11 | preferred |
| F14 | `func_80800720_chburgerstand`, `func_80800970_chfriesstand` | `common::release_expression` | merged (identical) | C12 | fixed |
| F15 | `func_80800754_chburgerstand`, `func_808009A4_chfriesstand` | `common::approach(…, params)` | merged | C10 | preferred |
| F16 | `func_808007A0_chburgerstand`, `func_808009F0_chfriesstand` | `common::dialog_ended(…, params, dialog)` | merged | C13 | preferred |
| F17 | `func_8080087C_chburgerstand`, `func_80800AEC_chfriesstand` | `common::dialog_step(…, params, dialog)` | merged | C18 | preferred |
| F18 | `func_80800940_chburgerstand`, `func_80800BB0_chfriesstand` | `common::spawn_counter_item(…, params)` | merged | C19 | preferred |
| F19 | `func_808009C4_chburgerstand`, `func_80800C34_chfriesstand` | `common::counter_item_first_update` | merged (identical, empty) | C14 | fixed |
| F20 | `func_808009CC_chburgerstand`, `func_80800C3C_chfriesstand` | `common::door_first_update(…, params)` + thin hooks | merged | C15 | preferred |
| F21 | `func_80800A8C_chburgerstand`, `func_80800CF0_chfriesstand` | `common::switch_first_update(…, params)` + thin hooks | merged | C16 | preferred |
| F22 | `func_80800AB8_chburgerstand`, `func_80800D1C_chfriesstand` | `common::switch_on_message(…, params) -> i32` + thin hooks | merged | C17 | preferred |
| F23 | `func_80800000_chfoodwarn` | `food_warning::side_point(world, actor, side) -> Vec3` | private | C20 | preferred |
| F24 | `func_80800074_chfoodwarn` | `food_warning::nearer_first_side -> bool` | private | C21 | preferred |
| F25 | `func_8080003C_chfoodwarn` | `food_warning::first_update` | hook | C22 | fixed |
| F26 | `func_808000D4_chfoodwarn` | `food_warning::update` | hook | C23 | fixed |
| F27 | `func_808001F4_chfoodwarn` | `food_warning::on_message` | hook | C24 | fixed |

47 originals: 18 merged in nine pairs; each merged pair keeps two thin
hooks (`burger_stand::…`, `food_stands::…`) carrying the aliases where a
descriptor names the function (F4, F12, F20, F21, F22, F11, F19); the
private helpers name both originals in their docs (one alias each on
the shared function). Trait `FoodStandsServices` (§2.1), over: 4a g1 (expression,
animation, presentation, sound), 4a g2 (spawn, defer), 4a g3 (talk kit,
find, player sense), 4b progress, music, 4c main player, 4d L1, L3, 5a-1
door, 5a-2 switch, 5a-5 collectibles.

## 6. The cut

`food_stands.rs` with `mod common` (F4, F11 to F22), the fries' kinds
and `mod food_warning`; `burger_stand.rs` with its kinds, F5, F7, F9. The
updates stay per stand (their state machines differ in shape).

## 7. Idioms

- C2: the vendor is visible only once its stand is open (the switch's
  flag); the counter item copies the vendor's visible bit (C8, C19).
- C8's `RESOLVE_DIALOG` reply is a text id, not 0/1.
- C23 writes the warning text into content state before each approach.

## 8. Names (ids N)

N1 flags `BURGER_STAND_OPEN` 0x9F, `FRIES_STAND_OPEN` 0xA0. N2 items
`BURGERS` 0x4B, `FRIES` 0x4C; kinds as §1; map `SAUCER_OF_PERIL` 0x124.
N3 texts: `OPENING_BURGER` 0x10DF, `OPENING_FRIES` 0x10E0,
`SOLD_BURGER` 0x10FE, `SOLD_FRIES` 0x10FD, `SOLD_FRIES_ALT` 0x110B, the
query texts (four per stand), `WARNING_TEXTS` 0x541 (+ variant). N4
message 0xB8 4a g3's `RESOLVE_DIALOG` (P1-03; was `TEXT_QUERY`); 0x0A
from the stands' switches to the vendors: `messages::SWITCH_REPORTED`
(P), this module's constant (P1-01 rule 2; D-W5-100: sent when
the switch reports a press, so not `MUMBO_CAST`). N5 the counter item:
the food on the counter (the mapping's "shutter" is the door).

## 9. For the specification and the adapter

- C4: the idle count 0..2; C18 the distance band at 50.
- C6, C6f: the cone's conversions with finite inputs.
- C23: the content warning record is compared (its text word).

## 10. Considered and rejected

- Two independent copies (one per TU): N-11 fixes the common module.
- One update with the state numbers as parameters: the fries' machine
  has two more states and the idle count (different shape, not values).
- Burger's second `set_move_time` kept as a parameter: a repeated store.

## 11. Open questions

- 0xB8 `TEXT_QUERY`: in Q-5d2-1. Answered (2026-12-12, P1-03): 4a g3's
  `RESOLVE_DIALOG`.

- **Q-PC5d2-2** (plan check): this module's 0x0A constant had the name of
  the switch library's `switch::messages::SWITCH_PRESSED` (0x07), and the
  switch's hook uses both.
  **Answered (provisional, D-W5-100, 2026-12-22):** the 0x0A constant is
  `messages::SWITCH_REPORTED` (replaces the name of APPLY_ROUND2 D5; for
  the author); the value and P1-01 rule 2 stay.

## 12. Checks

- [x] 47 functions; O9 rows C6, C6f
- [x] raw values named; no data values; no quoted C
- [x] declarations: `workers/p5/g5d2/src/witchyworld/food_stands.rs`, `burger_stand.rs`; compiled (group report)
