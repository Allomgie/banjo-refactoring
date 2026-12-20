# Plan: `world::environments::witchyworld::hellter_skelter` (from `ch/hellterskelter.c`, `ch/hellterskeltermouth.c`, decomp `dd255b2`)

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

Group 5d-2; shared sections in `power_huts.md` §0.

## 1. Summary

The Hellter Skelter slide: a **controller** (0x339) that spawns a
**rider** (0x33A) every six to eight seconds; each rider follows the
slide's path, screams once near the player, trails sparks, splashes into
the water at y −110 and is deleted at the path's end. The controller
also owns a **shock jump pad** (4d's kind 0x210) at a second prop point:
its **switch** (0x33B, flag 0xA4B) sends `messages::SWITCH_PRESSED` to the controller,
which shows a node shot and spawns the pad; until the switch is pressed
a pad that exists is shattered. The **mouth** (0x340) moves up and down
in a loop once paid at 5a-4's coin box (`PAID`, C15) or with flag 0xA4. 19 functions:
slide 14, mouth 5.

## 2. Contract (ids C)

Controller: local block T1 `SlideLocal` (the rider start point +0x18,
the pad point +0x28); partner +0x3C (the pad's marker); bit 19
`kind_latch_2` (pad present); bit 20 `kind_latch` (the pad appears with
an effect); the timer. Rider: bit 20 `kind_latch` (scream played); the
state; the loop sound +0x5F. Mouth: local block T2 `MouthLocal` (upper
point +0x18, lower point +0x28); the timer; the state.

| Id | Original | Reads / writes | Calls, in order | Stop points | Raw values | Wraps | Domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `chhellterskelter_entrypoint_0` to `_2`, `chhellterskeltermouth_entrypoint_0` | – | – | – | – | descriptors: controller (update C3, `follow_path`, standard draw, first update C2, spawn hook, message C4); switch (`switch::update`, `toggle_handlers`, C5, C6); rider (animation table, the empty hook as update, C8 as the alternative update, standard draw, handlers `func_80108ED0` (4a), first update C7); mouth (C13, `follow_path`, draw, C14, C15) | – | registry rows | – |
| C2 | `80800024` (controller: first update) | local; latch | start point := `short_to_float(first_prop_with_id_near_actor(0x154))`; pad point := (prop 0x320); `progress_flag(PAD_SWITCH)` → latch := false, `defer_message(actor, SHOCK_JUMP_PAD)` | none | K&R; the char-sized offset expression of the C (+0x18) | none | prop missing: outside the domain | – | – |
| C3 | `808000A8` (controller: update) | bit 19; partner; timer | bit 19 and not `PAD_SWITCH` → `replace_progress_flag(PAD_SHATTER_SEEN, true)` was clear → `main_enter_pod_with_node_camera(own, None, 5, 0x10)`; `shatter(partner)`; partner := none; bit 19 := false. `step_timer_or_expire(timer)` → `defer_message(actor, RIDER)`, timer := `next_float_in(6, 8)` | none | – | none | flag; timer | RNG stub | – |
| C4 | `80800158` (controller: message hook) | latch; partner | `AFTER_LOOP` → C12(argument). `POD_NODE_REACHED` (0x0E, P1-03): argument 1 and `main_node_camera_passed(0.9)` → latch := true, `defer_message(actor, SHOCK_JUMP_PAD)`; reply 3. `messages::SWITCH_PRESSED`: `replace_progress_flag(PAD_CAST_SEEN, true)` was clear → pod (node 1, 0x10); else latch := false, `defer_message(SHOCK_JUMP_PAD)`. `ACTIVATED`: partner none → `target_instance(actor, SHOCK_JUMP_PAD, 0)`. 1; others 0 | none | the reply 3 (pod contract) | none | messages | – | – |
| C5 | `80800274` (switch: first update) | switch part | `bind_flag(PAD_SWITCH)` | none | K&R | none | – | – | the result |
| C6 | `80800294` (switch: message hook) | – | `PRESSED` → `send_to_actor_id(CONTROLLER, messages::SWITCH_PRESSED, 0)`; then `switch::on_message` | none | **the C returns no value**: the reply is what `switch::on_message` left in the return register (= its reply) [D]; the port returns it (P1-23, checked against the assembly at port time) | none | – | – | – |
| C7 | `808002E8` (rider: first update) | – | nothing | none | – | none | – | – | – |
| C8 | `808002F0` (rider: alternative update) | state; latch; loop sound | before := y; player := `main_player`; `has_transformation_in(player, 0x8000)` or not `is_noticeable(player)` → `push_out_of_sphere(player, position, 50, 80)`; `follow_path`; C9; latch clear and `player_within(position, 400)` → `play_one_shot(position, scream)`, latch := true. `SLIDING`: near := `player_within(position, 1500)`; near or a loop sound → `update_loop_sound_in_range(position, near, 1200, slide)`; parameter > 0.94 → `start_animation(FALLING)`. `FALLING`: before > −110 ≥ y → C10; `parameter_passed(0.985)` → C11; `at_path_end` → `mark_for_deletion` | none | the path parameter read from the follower state's fourth float | none | states 1, 2; the bands | – | – |
| C9 | `808004D0` (`trail`) | – | parameter not > 0.9 and `chance(0.1)` → `create_from_script(position, None, 1.0, 1, sparks)` | none | K&R | none | – | RNG stub | – |
| C10 | `80800540` (`splash`) | – | point := position − 100 in y, then 50 along yaw + 180; `create_from_script(position, point, 1.0, 10, splash)`; `play_one_shot(position, splash sound)` | none | the point passed as a word [D] | none | – | – | – |
| C11 | `808005E0` (`spray`) | – | same point; `run_script(None, position, Some(point), 1.0, spray)`; `play_one_shot(position, spray sound)` | none | – | none | – | – | – |
| C12 | `80800680` (`spawn`) | partner; bits | `RIDER`: rider := `spawn_pitched(RIDER, start point, 0, own yaw)`; actor re-looked up (K5); `set_scale(rider, own scale)`; `set_path_speed(rider, 700)`. `SHOCK_JUMP_PAD`: pad := `spawn_at_point(pad point, 0, actor)` (re-lookup); `set_scale(pad, 0.7)`; latch → `start_fade_in(pad)`, `appear_effect(pad, 0x22, 1, 1.0)`; latch := false; bit 19 := true; partner := pad's marker. Others nothing | none | the spawns panic on failure (4a g2) | none | ids | – | – |
| C13 | `8080000C_chhellterskeltermouth` (mouth: update) | state; timer; position | `CLOSED` 1: nothing. `RISING` 2: done := `step_timer(timer)`; position := `lerp(lower, upper, remap_cosine_eased(timer, 0, 2.5, 1, 0))`; done → timer 0.7, `start_animation(UP)`, `play_one_shot(position, clunk)`; C16. `UP` 3: `step_timer` → timer 2.5, `LOWERING`. `LOWERING` 4: as 2 with (…, 0, 1); done → 0.7, `DOWN`, clunk; C16. `DOWN` 5: → 2.5, `RISING` | none | – | none | states 1..5 | – | – |
| C14 | `808001BC_chhellterskeltermouth` (mouth: first update) | local; timer | upper := position; lower := position, y − 350; `MOUTH_OPEN` → `set_collidable(true)`, `set_marker_fixed(false)`, `start_animation(LOWERING)`, timer 2.5; else `set_active(false)` | none | K&R | none | flag | – | – |
| C15 | `80800258_chhellterskeltermouth` (mouth: message hook) | timer | `coin_box::messages::PAID` (0x0A: 5a-4's coin box sends it to actor 0x340, the mouth; P1-01 rule 2) → pod (node 0x1A, 0x2010), `set_collidable(true)`, `set_active(true)`, `set_marker_fixed(false)`, `start_animation(LOWERING)`, timer 2.5; 1. Others 0 | none | – | none | – | – | – |
| C16 | `808002E4_chhellterskeltermouth` (`grind_sound`) | loop sound | `update_loop_sound(position, true, grind)` | none | K&R | none | – | – | – |

O6, O7, O9: none. C6's missing return is noted as a raw value; the port
returns `switch::on_message`'s reply (the register's content).

## 3. State (ids T)

ROM: `HellterSkelterData { rider_animations, scream, slide, sparks,
splash, splash_sound, spray, spray_sound, clunk, grind }` (O14). No
content state.

## 4. Types (ids T)

```rust
/// T1. The controller's local block.
pub struct SlideLocal { pub start_point: Vec3, pub unread_24: u32, pub pad_point: Vec3, pub unread_34: u32 }
/// T2. The mouth's local block.
pub struct MouthLocal { pub upper: Vec3, pub unread_24: u32, pub lower: Vec3, pub unread_34: u32 }
pub mod rider_states { /* SLIDING 1, FALLING 2 */ }
pub mod mouth_states { /* CLOSED 1, RISING 2, UP 3, LOWERING 4, DOWN 5 */ }
```

## 5. Functions (ids F)

| Id | Original | Rust item | Kind | Row | |
|---|---|---|---|---|---|
| F1 | `chhellterskelter_entrypoint_0` to `_2` | `slide_controller_info`, `slide_switch_info`, `rider_info` | kind | C1 | fixed |
| F2 | `chhellterskeltermouth_entrypoint_0` | `mouth::mouth_info` | kind | C1 | fixed |
| F3 | `80800024` | `controller_first_update` | hook | C2 | fixed |
| F4 | `808000A8` | `controller_update` | hook | C3 | fixed |
| F5 | `80800158` | `controller_on_message` | hook | C4 | fixed |
| F6 | `80800274` | `switch_first_update` | hook | C5 | fixed |
| F7 | `80800294` | `switch_on_message` | hook | C6 | fixed |
| F8 | `808002E8` | `rider_first_update` | hook | C7 | fixed |
| F9 | `808002F0` | `rider_update` | hook | C8 | fixed |
| F10 | `808004D0` | `trail` | private | C9 | preferred |
| F11 | `80800540` | `splash` | private | C10 | preferred |
| F12 | `808005E0` | `spray` | private | C11 | preferred |
| F13 | `80800680` | `spawn(world, actor, id)` | private | C12 | preferred |
| F14 | `8080000C_chhellterskeltermouth` | `mouth::update` | hook | C13 | fixed |
| F15 | `808001BC_chhellterskeltermouth` | `mouth::first_update` | hook | C14 | fixed |
| F16 | `80800258_chhellterskeltermouth` | `mouth::on_message` | hook | C15 | fixed |
| F17 | `808002E4_chhellterskeltermouth` | `mouth::grind_sound` | private | C16 | preferred |

19 originals. Bundle `HellterSkelterWorld`: 4a g1 (animation, body,
presentation, loop sounds), 4a g2 (spawn, defer, delete, `spawn_pitched`),
4a g3 (find, player sense, path follower), 4b progress, 4c main player
(sphere push, transformations), 4d L5 (appear effect, shock pad
`shatter`), pod, particles, 5a-2 switch.

## 6. The cut

One file `hellter_skelter.rs` with `mod mouth`.

## 7. Idioms

- The controller spawns through `defer_message` and its own
  `AFTER_LOOP` (C12), as the bouncy castle does.
- The rider's work is in the alternative update; its update is the
  empty hook.

## 8. Names (ids N)

N1 kinds `CONTROLLER` 0x339, `RIDER` 0x33A, `SLIDE_SWITCH` 0x33B,
`MOUTH` 0x340, `SHOCK_JUMP_PAD` 0x210 (4d). N2 flags `PAD_SWITCH`
0xA4B, `PAD_CAST_SEEN` 0x6A1, `PAD_SHATTER_SEEN` 0x6A2, `MOUTH_OPEN`
0xA4. N3 props 0x154 (rider start), 0x320 (pad point). N4 message 0x0E
the global `POD_NODE_REACHED` (P1-03; was `NODE_CAMERA_STEP`); 0x0A
`messages::SWITCH_PRESSED` (P), this module's constant (P1-01 rule 2:
its switch is the sender; APPLY_ROUND2 D5); the mouth receives 0x0A from
5a-4's coin box as `coin_box::messages::PAID`.

## 9. For the specification and the adapter

- C8: y crossing −110 between frames; the path parameter bands.
- C13: the lerp's end points.

## 10. Considered and rejected

- The mouth in its own file: five functions; kept beside the slide
  (one module family, the mapping's `hellter_skelter`).

## 11. Open questions

- 0x0E in Q-5d2-1: answered (2026-12-12, P1-03): `POD_NODE_REACHED`.

## 12. Checks

- [x] 19 functions; no stop points; no data values; no quoted C
- [x] declarations: `workers/p5/g5d2/src/witchyworld/hellter_skelter.rs`; compiled (group report)
