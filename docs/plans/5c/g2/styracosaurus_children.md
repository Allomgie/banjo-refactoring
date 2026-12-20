# Plan: `actors::npc::styracosaurus_family::{sick, small}`, `dino_family::baby` (from `ch/dino/familysick.c`, `familysmall.c`, `ch/babydino.c`, decomp `dd255b2`)

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

Group 5c-2, unit 7 of 7. Group conventions, flag views, messages and
demand: `alien_family.md` §0; the family's ids and `fx`:
`styracosaurus_family.md`.

## 1. Summary

The Styracosaurus children and the baby dinosaur. The **sick child**
lies ill at the train station (0x291, a taxi passenger in Chuffy's
wagon, slot 2) and has a second kind (0x52D) for the cutscenes at the
station, the cave and the wagon, with a green light; the **small
child** (0x292) is made big by Humba's (Mumbo's) magic; the **baby
dinosaur** (0x138) is lost in the Terrydactyland maps and goes home on
a path in a cutscene. 28 functions.

## 2. Contract (ids C)

The sick variant keeps a light id in `target_yaw` (T26). The small
child's local block: words 4..6 the extra scale, word 7 its home
height; its data block 1 is the Mumbo magic effect (4d L5). The baby's
lifecycle bits 19 and 20 are `kind_latch_2` ("shot taken") and
`kind_latch` ("talked").

| Id | Original | Reads / writes | Calls, in order | Raw values | Domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|
| C1 | `chdinofamilysick_entrypoint_0` | – | – | the passenger handlers: pick C6, place C5 (4c g6) | – | the table's words | – |
| C2 | `8080000C_chdinofamilysick` (update of 0x291) | state | **1** `talk_button(position, 600, 0)` → `say(0x17C7, 15, position, 0x39)`; `deflect_projectiles(position, scale × 235, 0, scale × 179, 30)`. **3** `fly(2)` → set 0x189, state 5. **4** `drop(2)` and `restore(2)` → state 1; deflect. **5** talk → `say(0x17C8)`; deflect. `store_position(2)`; `fx::update_footsteps` | the extra pointer to the position is a no-op [D] | states 1, 3..5 | – | – |
| C3 | `808001FC_chdinofamilysick` (the wagon's pose) | – | `props_with_id(0x52D, 1)` → prop; `prop_position(prop)` into the out point; → `prop_yaw(prop)` | the prop assumed found (the original reads an unset id otherwise: panic "sick child: no wagon prop") | – | – | – |
| C4 | `80800244_chdinofamilysick` (taxi event) | state, yaw | `TaxiPack::state(argument)` (4c g6 F1, P4-02): 1 → state 1; 3 → `start_drop(argument, 4)`; 4 → yaw := C3(point), state 3, `start_flight(argument, point, −1)`; 6 → state 5 | – | 1, 3, 4, 6 | – | – |
| C5 | `8080030C_chdinofamilysick` (passenger: place) | – | `defer(spawn_passenger, [slot, the point's three words, a, b])` | a dead test [D] | – | 4c g6's call shape | – |
| C6 | `80800368_chdinofamilysick` (passenger: pick) | – | `current_map` [D: an extra argument] = 0x121 → C3(out point), → 2; → 1 | – | – | – | – |
| C7 | `808003B0_chdinofamilysick` (message of 0x291) | – | `TOUCHED` in states 1, 2, 4: flag 0x15D and `can_pick_up(2)` → state 2; → 1; other states → 0. `TAXI_EVENT` → C4 → 1. `PRE_DRAW` → `standard_pre_draw`; animation 0x3F7 → part (3, 1); else (1, 0), (2, 1), (3, 2) → 1. `MOTHER_CALLS` → `set_animation_timer(0)` → 1. `ACTIVATED`: ending → delete; presentation bit 5 → flags 0x189 or 0x15E → delete; `claim(2, SICK_PASSENGER, 7)` false → delete; bit 5 clear → `state(2)` (the same 4c g6 F1, P4-02) = 6 or 0x189 or 0x15E → delete; → 1. `DIALOG_CAMERA` → `set_shot_position(position)`, `set_shot_scaled(framing, scale)` → 3. Others 0 | presentation bit 5: stage F keeps its value, the neutral view is named in 4a's plan check (P1-18, Q-5c2-4) | – | – | – |
| C8 | `chdinofamilysick_entrypoint_1`, `_2` | – | – | the descriptors (0x291; 0x52D with the same update in both slots) | – | registry rows | – |
| C9 | `808005F8_chdinofamilysick` (first update of 0x52D) | state | by `current_map`: 0x114: not `cutscene_runs(0x38)` → `mark_marker_for_deletion(own marker)`. 0x118: ending → on a path → delete, else state 7; not 0x38: not on a path → (not 0x189 and 0x15E → state 6), else delete; on a path → delete. 0x121: 0x189 → (0x15E → 3, else 1); else mark the marker. Others: mark the marker | the marker deletion and the actor deletion are two calls (both kept) | three maps | – | – |
| C10 | `80800768_chdinofamilysick` (update of 0x52D) | state, the light | **1** talk → `say(0x17C8)`. **2** colour := `lerp_int_rgb(ROM green, ROM white, animation_timer)`; `lighting.set_color(light, colour)`. **3** talk → `say(0x17C9)`; deflect. **4** `at_path_end` → `start_cutscene_keeping_music(0x118, None, 0x38)`, mark the marker; else `past_path_point(0.15)` → `say(0x180D)`; C11. **5** `at_path_end` → clear 0x189, `send_to_actor_id(MOTHER, CHILD_HELPED, 0)`, state 6, draw mode 0; else C11. **6** talk → `say(0x17CA)`. Deflect; `fx::update_footsteps` | the light id from `target_yaw` (T26) | states 1..6 | – | – |
| C11 | `80800A1C_chdinofamilysick` (walk) | – | `evaluate(animation_timer [D: no argument], ROM curve, 4)`; `set_path_speed((state 4 ? 0.75 : 1) × curve × 1200)`; `follow_path` | – | – | – | – |
| C12 | `80800AB0_chdinofamilysick` (message of 0x52D) | state, draw mode, light | `MAP_LOADED` by map: 0x114, cutscene 0x38 → state 4, node (5, 0x2831), draw mode 0 → 1. 0x118, 0x38: on a path → state 5, node (0xC, flags 0x8A and 0x15F ? 0x2831 : 0x2931), draw mode 0 → 1; else delete. 0x121, cutscene 0x71 → light := `lighting.allocate` into `target_yaw`; `set_radii_pair(radius × 1.5, radius × 2)`; `func_800C8FB0(light, 0, 0xFF, 0)` (a lighting colour call without a planned name, D10); `set_flags(light, 3)`; point := position + `set_direction(45, yaw, radius × 2)`; `set_position(light, point)`; state 2 → 1. → 0. `PRE_DRAW` as C7. `CHILD_HELPED` → state 3 → 1. `DIALOG_CAMERA` as C7 → 3. Others 0 | the light id stored as a word in `target_yaw`: an O3 view, T26's `word_of` / `float_of_word` (P2-08, Q-5c2-11) | – | – | – |
| C13 | `80800000_chdinofamilysmall` (first update) | state, local | `ending_cutscene_runs` → state 10; flag 0x15F clear → 1; else 9; local word 7 := y; local words 4..6 := (1, 1, 1) | – | – | – | – |
| C14 | `80800090_chdinofamilysmall` (update) | state, scale, local, latches, behaviour bit 30 | **1, 9** `talk_button(600)` → `say(0x17CB / 0x17CC, 0xF, position, 0x39)`; `deflect_projectiles(scale × 235, 0, scale × 179, 0x1E)`. **2** flag 0x9DE → state 3. **3..7** the magic effect (block 1): `update_magic_sphere(model_centre, scaled_model_radius, 0, 0x28)`; `update_magic_effect`; `is_finished` → next state. **5, 7** y := `remap_cosine_eased(progress, …)` × 800 + local word 7. **6** scale and the extra scale (words 4..6) wobble by `cos_degrees` of the effect's progress; two one-shots once each, latched by `kind_latch_2` / `kind_latch`. **7** time left in [1.05, 1.65] → y by `cos_degrees(remap_clamped(time, 1.65, 1.05, 0, 90))`; time left < 1.05 and not behaviour bit 30 → `play_positional`, bit 30 := true, `start_shake_at(3, 100, 0.6, position)` (once per landing). **8** → state 9. **10** nothing. `fx::update_footsteps` | – | states 1..10 | – | – |
| C15 | `808008B4_chdinofamilysmall` (enter a state) | state, block 1, flags | **1** scale 0.5. **3** `create_magic_effect(actor, 1, 0x28, spell_target(7))`, `reset_magic_effect`, `set_tint(0x7D, zero)`, `set_scale(0.2)`, `fade_in_magic_effect(3)`, `main_start_node_camera(own, 0, 0x15, 0x210)`, `set_target_class(2)`. **4** `begin_magic_held(2)`, `queue_glowbo_reward`. **5** `begin_magic_steady(3)`. **6** both latches false, `set_duration(4)`, y := word 7 + 800. **7** bit 30 := false (re-arms the landing), `begin_magic_fade_out(3)`, draw mode 0, scale 1. **8** `free_magic_effect`, `set_target_class(0)`, y := word 7, clear 0x9DE, set 0x9DF and 0x15F. **9, 10** scale 1. Then `play_animation(state)` | – | states 1..10 | – | – |
| C16 | `80800AF4_chdinofamilysmall` (message) | – | `SHOT_END` → `main_release_pod`, `send_to_actor_id(MOTHER, CHILD_HELPED, 1)` → 4. `MUMBO_SPELL` → `start_animation(2)` → 1. `DIALOG_CAMERA` → `set_shot_position`, `set_shot_scaled` → 3. `PRE_DRAW` → `standard_pre_draw`, part selectors by the state's ROM animation row. Others 0 | – | – | – | – |
| C17 | `80800C10_chdinofamilysmall` (draw) | **module state**: the ghost trail (two BSS arrays) | `apply_magic_tint`; state 6: the trail's four entries shifted by one (`set` copies), the current pose stored; for i in 0..4: an extra model at the stored pose with `set_env_alpha(160 − 30 i)`, `set_render_mode(2)`, the model `cached_asset(marker kind)`; the extra scale from words 4..6 when all ≠ 0 (`set_extra_scale`); `draw_with_message_setup`; `draw_magic_effect` | BSS written by the code: `Content::npc.small_child_trail`, zero at load (P2-05, Q-5c2-12) | state 6 or not | – | – |
| C18 | `chdinofamilysmall_entrypoint_0` | – | – | the descriptor (update C14, alternative update `follow_path`, draw C17, first update C13, message C16) | – | registry row | – |
| C19 | `chbabydino_entrypoint_0` | – | – | the descriptor | – | registry row | – |
| C20 | `8080000C_chbabydino` (first update) | state, `kind_latch` | on a path → `set_path_speed(500)` [D: passed as its bits]; by `current_map`: 0xEA: flag 0x98 → `kind_latch` := true; 0x8A or 0x588 → delete; else state 2. 0xEC: not `cutscene_runs(0x1F)` → delete. 0x121: 0x588 → state 5, else delete | the latch written as byte +0x65 bit 4 [D] | three maps; others nothing | – | – |
| C21 | `8080011C_chbabydino` (update) | state | `deflect_cylinder(position, scale × 100, scale × 150, 0xA)`; `update_expression(None)`. **2** C25. **3** C26(true) false → `main_release_pod`; cutscene 0x1F → `start_cutscene_keeping_music(0xEC, None, 0x1F)`, else `start_cutscene(0xEC, 0x1F)`. **4** C26(false) false → set 0x588, state 5, delete, `unlock_player(1)`, `end_cutscene`, release. **5** `talk_on_approach(position, ROM talk)`. `fx::update_footsteps` | – | states 2..5 | – | – |
| C22 | `8080028C_chbabydino` (on remove) | – | `release_expression(1)` | – | – | – | – |
| C23 | `808002AC_chbabydino` (message) | – | `DIALOG_ENDED` → C24(halves). `MAP_LOADED` → C27. `ACTIVATED` → `acquire_expression(1, 0x39)`, limits 50/20, range 1000. `PRE_DRAW` → `standard_pre_draw`, part (3, 1). `RESOLVE_DIALOG` low half 1 → flag 0x98 ? 0x107F : 0x107D. Handled → 1; others 0 | – | – | – | – |
| C24 | `808003BC_chbabydino` (dialog ended) | `kind_latch_2`, state | `kind_latch_2` → `main_release_pod`, flag false; dialog not 0x107E and not 0x1080 → state 0x588 ? 5 : 2 | K&R | – | – | – |
| C25 | `80800448_chbabydino` (talk) | `kind_latch`, `kind_latch_2` | flag 0x98 and not `kind_latch` and not `in_cutscene`: set 0x89, latch, `set_control_lock(main, 0)`; flag 0x4EE → state 3, `clear_activity_radius`, `say(0x107E, 12, None, 0x39)`, `main_enter_pod_with_node_camera(own, 0, 3, 0x31)`; else `say(0x107F, 14, None, 0x39)`, state 1; started := true. Else started := `approach_by_form(position, ROM rules, ROM texts, 5)` ≠ none. Started → `main_start_fixed_camera_for_player(own, 0, 11, 0)` (pod 21), `kind_latch_2` := true | – | – | – | – |
| C26 | `808005A0_chbabydino` (walk the path) | – | `follow_path`; `at_path_end` → delete when asked, → false; → true | K&R `int` | – | – | – |
| C27 | `808005F0_chbabydino` (cutscene step) | state | map 0xEA and cutscene 0x1F → state 3, reset, `say(0x1080, 0xC, None, 0x39)`, node (3, 0x2821) → 1; map 0xEC and 0x1F → state 4, reset, node (7, 0x2821) → 1; → 0 | K&R | – | – | – |

Exceptions: none to O6/O7. **O9**: none in this unit (the pitch
conversions are `fx`'s). Random: none.

## 3. State (`Content::npc`)

- **`SmallChildTrail`** (C17): the two BSS arrays the small child's draw
  shifts and reads each frame (four poses: positions and rotations).
  BSS is zero at load; the code writes it: `Content::npc.small_child_trail`,
  zeroed at load (K6; P2-05, Q-5c2-12).

## 4. Types

```rust
// sick.rs
pub mod sick_states { /* LYING 1, PICKED_UP 2, FLYING 3, DROPPED 4, HOME 5 */ }
pub mod wagon_states { /* TALK 1, LIGHT 2, IN_WAGON 3, STATION_WALK 4, CAVE_WALK 5, HOME 6, ENDING 7 */ }
pub fn sick_passenger_handlers<W: SickWorld>() -> PassengerHandlers<W>;   // C1
// small.rs
pub struct SmallChildLocal { pub unread_18: [u32; 4], pub extra_scale: [f32; 3] /* +0x28 */, pub home_y: f32 /* +0x34 */ }
pub struct SmallChildTrail { pub positions: [Vec3; 4], pub rotations: [Vec3; 4] }   // R-state, zero at load
pub mod small_states { /* SMALL 1, WAITING 2, SPELL 3, HELD 4, RISING 5, GROWING 6, LANDING 7, DONE 8, BIG 9, ENDING 10 */ }
// dino_family/baby.rs
pub mod baby_states { /* TALKED 1, LOST 2, LEAVING 3, ARRIVING 4, HOME 5 */ }
```

## 5. Functions (ids F)

| Id | Original | Rust item | Kind | Row | |
|---|---|---|---|---|---|
| F1 | `chdinofamilysick_entrypoint_0` | `sick::sick_passenger_handlers` | ported | C1 | fixed |
| F2 | `8080000C_chdinofamilysick` | `sick::update` | ported | C2 | fixed |
| F3 | `808001FC_chdinofamilysick` | `sick::wagon_pose(world, point: &mut Vec3) -> f32` | ported | C3 | preferred |
| F4 | `80800244_chdinofamilysick` | `sick::taxi_event` | ported | C4 | fixed |
| F5 | `8080030C_chdinofamilysick` | `sick::place_passenger` | ported | C5 | fixed |
| F6 | `80800368_chdinofamilysick` | `sick::pick_passenger_point` | ported | C6 | fixed |
| F7 | `808003B0_chdinofamilysick` | `sick::on_message` | ported | C7 | fixed |
| F8 | `chdinofamilysick_entrypoint_1` | `sick::sick_info` | ported | C8 | fixed |
| F9 | `808005F8_chdinofamilysick` | `sick::wagon_first_update` | ported | C9 | fixed |
| F10 | `80800768_chdinofamilysick` | `sick::wagon_update` (both slots) | ported | C10 | fixed |
| F11 | `80800A1C_chdinofamilysick` | `sick::walk` | ported | C11 | preferred |
| F12 | `80800AB0_chdinofamilysick` | `sick::wagon_on_message` | ported | C12 | fixed |
| F13 | `chdinofamilysick_entrypoint_2` | `sick::wagon_info` | ported | C8 | fixed |
| F14 | `80800000_chdinofamilysmall` | `small::first_update` | ported | C13 | fixed |
| F15 | `80800090_chdinofamilysmall` | `small::update` | ported | C14 | fixed |
| F16 | `808008B4_chdinofamilysmall` | `small::enter_state` | ported | C15 | fixed |
| F17 | `80800AF4_chdinofamilysmall` | `small::on_message` | ported | C16 | fixed |
| F18 | `80800C10_chdinofamilysmall` | `small::draw` | ported | C17 | fixed |
| F19 | `chdinofamilysmall_entrypoint_0` | `small::small_info` | ported | C18 | fixed |
| F20 | `chbabydino_entrypoint_0` | `dino_family::baby::baby_info` | ported | C19 | fixed |
| F21 | `8080000C_chbabydino` | `baby::first_update` | ported | C20 | fixed |
| F22 | `8080011C_chbabydino` | `baby::update` | ported | C21 | fixed |
| F23 | `8080028C_chbabydino` | `baby::on_remove` | ported | C22 | fixed |
| F24 | `808002AC_chbabydino` | `baby::on_message` | ported | C23 | fixed |
| F25 | `808003BC_chbabydino` | `baby::dialog_ended` | ported | C24 | fixed |
| F26 | `80800448_chbabydino` | `baby::talk` | ported | C25 | preferred |
| F27 | `808005A0_chbabydino` | `baby::walk_path(world, actor, delete_at_end: bool) -> bool` | ported | C26 | preferred |
| F28 | `808005F0_chbabydino` | `baby::cutscene_step` | ported | C27 | fixed |

28 originals, 28 items. The mapping puts the baby in
`dino_family::baby` (not under `styracosaurus_family`); kept.

## 6. The cut

`styracosaurus_family/sick.rs`, `small.rs`; `dino_family/baby.rs`
(calls `styracosaurus_family::fx`).

## 7. Idioms

- The small child's states as a two-function pair (`enter_state` sets,
  `update` steps), as the original.
- C17's trail: a ring of four poses shifted by copy each frame in the
  original's order (the oracle's BSS addresses are the adapter's).

## 8. Names

N1 ids from `styracosaurus_family::ids`; `BABY_DINO` (0x138). N2 flags:
`SICK_TAXI_READY` (0x15D), `SMALL_SPELL` (0x9DE), `SMALL_GROWN_ONCE`
(0x9DF), `BABY_MET` (0x98), `BABY_HOME` (0x588), `BABY_SPOKEN` (0x89),
`BABY_CAN_LEAVE` (0x4EE). N3 cutscenes `BABY_LEAVES` (0x1F),
`SICK_LIGHT` (0x71). N4 maps 0xEA, 0xEC, 0x121 (`STATION_WAGON`).

## 9. For the specification and the adapter

- C12: the light allocated in the wagon map is not freed by this TU
  (the lighting kit's map reset frees it: not checked).
- C17: the trail is per kind (one BSS for all small children; only one
  exists).
- C9: `mark_marker_for_deletion` on the own marker (not the actor).

## 10. Considered and rejected

- Planning the sick child's two kinds as two modules: they share the
  wagon pose, the walk and the passenger handlers; one module.

## 11. Open questions

- **Q-5c2-11** (T26): the sick variant stores a light id (an integer)
  in `target_yaw` and reads it back in state 2. Planned with T26's
  `word_of` / `float_of_word`; (a) as planned (recommended); (b) a
  kind-local field (the local block is unused by this kind). Assumed
  (a).
  **Answered (2026-12-12, P2-08):** (a): an O3 view over the owner's
  field, T26's `word_of` / `float_of_word` for the light id in
  `target_yaw` (C10, C12).
- **Q-5c2-12** (R-state for BSS): the small child's draw keeps a ghost
  trail in two BSS arrays. (a) `Content::npc.small_child_trail`, zero
  at load (recommended: the conventions' rule for written data,
  extended to BSS); (b) the kind's local block (it has no room: 0x20
  bytes against 96). Assumed (a).
  **Answered (2026-12-12, P2-05):** (a): content state (K6),
  `Content::npc.small_child_trail`, zeroed at load (§3).

## 12. Checks

- [x] 28 functions, 28 items
- [x] `Content` state named (§3)
- [x] no values of initialised data quoted
- [x] declarations in the scratch crate (`src/npc/styracosaurus_family.rs`, `src/npc/dino_family.rs`); `cargo check` passes
