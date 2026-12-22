# Plan: `actors::npc::{captain_blackeye, captain_blubber}` (from `ch/blackeye.c`, `ch/captainblubber.c`, decomp `dd255b2`)

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

> **Plan check 5c-5 (2026-12-22):** §2 names every original in full (tool check); names aligned to main at `29b3c97` (record `claude-workspace/wave5/coord/plancheck/PC_5c-5.md` §4): `Message::DIALOG_AIM_YOURSELF` (0x52), `Message::DIALOG_FRAME_SHOT` (0x57), `drawn_this_frame`, the flag views as 4a named them, and the other calls listed there; items missing on main are in its §5, open points in its §6 (not answered here).

Group 5c-5; shared sections in `jolly_roger.md` §0. The scratch crate
declares both modules under `npc::jrl_captains` (one file for the
check); the port has the mapping's two modules.

## 1. Summary

Two pirate captains of JRL who deal in doubloons. **Captain Blackeye**
(13 functions) sits on his ship, grumbles, smokes and, after the
accepting dialog, hands the player the two doubloons he holds (the two
doubloon collectibles are marked collected; P2-01), then keeps the
player out of his corner. **Captain Blubber** (9 functions) has lost his gold: he
greets, asks for a doubloon, takes it through `ItemExchange`, spawns his
treasure (actor 0x1F0) after the loop and leaves along his path. No
shared helper; they share only the kit and the dialog camera.

## 2. Contract (ids C)

**Blackeye.** Local block (T1): `high` (+0x18), `idle_timer` (+0x24),
`low` (+0x28), `grumble_timer` (+0x34). Data block 1 is the expression.
Views (§0.3): `kind_latch` "holds the doubloons" (model part 3), lifecycle
bit 19 (`kind_latch_2`) "paid", `kind_value` the close-talk rotation
(0..2), behaviour bit 30 (`talk_latched`) "talking", `timer`
(+0x58) the talk delay. The doubloons are `CollectibleRef(0x19, 7)` and
`(0x1A, 7)` (code literals). `D0B68` is called by 5a-5's name
`collected_state` and read here as **collected** (P1-24). Particle
emitters are 4a g1's `ParticleWorld` (`add`, the setters, `run_script`).

| Id | Original | Reads / writes | Calls, in order | Raw values | Domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|
| C1 | `chblackeye_entrypoint_0` | – | – | descriptor: update C12, alternative update `follow_path`, draw `draw_with_message_setup`, on-remove C8, first update C7, spawn hook, message C13 | – | registry row | – |
| C2 | `func_80800000_chblackeye` | – | flag 0 clear → `play_one_shot(position, sound)` | flag 0: `progress::FLAG_0` through Blackeye's alias `MUTE_SOUNDS` (P1-06; set by the demonstrations and others, P3-02); declared `s32` without a return [D] | flag 0 set and not | – | the result |
| C3 | `func_8080003C_chblackeye` | the two timers | `frame_delta`; idle timer > 0 → minus the delta; else `set_default_sound(idle_sound_ids[next_int_in(0, 5)])`, C2(idle sound), timer := `next_float_in(2.5, 5.0)`; the grumble timer the same with the second sound and without the default sound | the index is `next_int_in`'s value as it is (the sixth entry is reachable only if the range is inclusive: 4b's semantics) | timers > 0, ≤ 0, NaN (falls to the else arm) | the two draws are stubs | – |
| C4 | `func_80800128_chblackeye` (start talk) | `kind_value`, behaviour bit 30 | `replace_progress_flag(0xE4, true)` was clear → 0x100C, options 12; else `close` and the first doubloon not collected → 0x1010 + `kind_value`, options 12, `kind_value` := next (0, 1, 2, 0); else `next_int_in(0x100D, 0x1010)`, options 4; `start_dialog(marker, dialog, options, talk_point, 0x6E)`; bit 30 := true | the dialog as `i16` | the three branches; `kind_value` 0..2 and beyond 2 (→ 0) | – | – |
| C5 | `func_80800224_chblackeye` (box) | high, low | high := (−250, 0, −200), low := (250, 450, −950); both scaled by `scale`, rotated by yaw (`rotate_y`), moved to the position; per axis the larger to `high`, the smaller to `low` | – | – | – | – |
| C6 | `func_80800314_chblackeye` (set mode) | high | `play_animation(mode)`; 1: high := position moved by `350 × scale` along yaw + 180 (`add_assign_xz_direction`); 2, 3: C5 | – | modes 1..3, others | – | – |
| C7 | `func_808003C0_chblackeye` (first update) | latch, bit 19 | latch := true; bit 19 := bit 0 of `collected_state(first doubloon)` (the call passes the actor as a third argument it does not read [D]); bit 19 clear → C6(1), else C6(3) | −1 stores 1 | −1, 0, 1 | – | – |
| C8 | `func_80800444_chblackeye` (on remove) | – | data block 1 present → `release_expression(1)` | – | with and without the block | – | – |
| C9 | `func_80800478_chblackeye` (pipe smoke) | – | `add(4)`; box range (±5 × scale, −10, −15), min y 350 × scale, start and end sizes, the velocity cone from yaw + 155 and yaw + 205; bone point 4 of the model; `run_script(emitter, point, None, 1.0, smoke)` | **stop points**: the float-to-integer conversions of the scaled values and angles (O9); kept in the C's order | scale and yaw at the conversion limits | – | – |
| C10 | `func_8080061C_chblackeye` (stamp dust) | – | as C9 with `add(10)`, box ±30 × scale, no cone, the dust script; then C2(stamp sound) | as C9 | as C9 | – | – |
| C11 | `func_80800774_chblackeye` (throw) | latch | point (0, 40, −800) scaled, rotated by yaw, moved to the position; `create_from_script(point, point, 1.0, 3, splash)`, `create_from_script(…, 1, ripple)`; C2(throw sound); latch := false | – | – | – | – |
| C12 | `func_80800838_chblackeye` (update) | timers, `timer`, bit 30 | only while `resources_acquired`: `update_expression(None)`; C3. State 1: `drawn_this_frame` and `first_passed(step times)` → C10; `first_passed(times a)` → C2(sound a), else `first_passed(times b)` → C2(sound b); `push_out_of_cylinder(high, 600 × scale, 0, 250 × scale)`. State 2: t := `animation timer`; then the first of: `first_passed(times c)` → C2(a); `first_passed(times d)` → C2(b); `has_passed(0.04)` → C2(clap); stopped → C6(3); `has_passed(0.815)` → C11; then `drawn_this_frame` and 0.73 < t < 0.83 → C9; `push_out_of_box(low, high)`. State 3: `push_out_of_box(low, high)`. Then `drawn_this_frame` → bone point 4, `push_out_of_cylinder(it, 10, −50, 50)`. Bit 30 clear and `player_within(position, 500)` and `main_player_can_talk_on_button(1, 0)` → talk point := position + (0, 100, 0); `talk_button(Some(point), 500, 0)` → C4(true); else `timer` ≤ 0 → C4(false). Last: `timer` > 0 and bit 30 clear → `timer` −= delta | – | states 1..3, others; t at both bounds | – | – |
| C13 | `func_80800BC4_chblackeye` (message hook) | bit 30, bit 19, `timer` | `RESOURCES_ACQUIRED` → `acquire_expression(1, model 0x6E)`, look limits (60, 15); `RESOURCES_RELEASED` → `release_expression(1)`; `DIALOG_ENDED` → bit 30 := false; dialog 0x1012 → `add_items(DOUBLOONS, 2)` [5a-5's name of `D175C`; the delta signed, P2-01: Blackeye **hands the player** two doubloons, not a payment], `mark_collected` both doubloons, `start_track(14)`, bit 19 := true, C6(2); then `timer` := 25. `DIALOG_AIM_YOURSELF`: states 1, 2 → point := position moved by −150 along yaw, `set_shot_scaled(near framing, scale)`, `set_shot_position(point)`; state 3 → −450 and the far framing. `PRE_DRAW` → `standard_pre_draw`, `set_part_selector(3, latch)`, `set_part_selector(4, 1)`. Handled 1, others 0 | the dialog is the high half (`i16`) | messages; states of the camera | – | – |

**Blubber.** Local block (T2): `treasure_point` (+0x18) and word 7
(+0x34, written only). Data block 0 is an `ItemExchange` made on demand
(`local_data_or_new(0, 0x14)`) and dropped after the exchange
(`resize_local_data(0, 0)`); data block 1 is the expression. Views:
`kind_latch` "the walk is set", `kind_latch_2` "may leave", presentation
bits 23..20 (`kind_index`, 4a's neutral accessor, D3, P1-17), `target_yaw` (+0x54) the
prop's yaw. The kind has **no update**; its update is the
**alternative update** (+0x10) C18. The state's animation id is read
from the kind's own animation table (`CaptainBlubberData.state_animations`,
the descriptor's table read as ROM data).

| Id | Original | Reads / writes | Calls, in order | Raw values | Domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|
| C14 | `chcaptainblubber_entrypoint_0` | – | – | descriptor: update none, alternative update C18, standard draw, on-remove C22, first update C17, spawn hook, message C19 | – | registry row | – |
| C15 | `func_80800000_chcaptainblubber` (walk the player to him) | latch | latch clear → `walk_main_player_to(marker with forward_player_notice, walk_target, 500)` (4c's five drone calls, services `walk_main_player_to`); latch := true | – | latch set and not | – | – |
| C16 | `func_80800078_chcaptainblubber` (start the exchange) | block 0 | block 0 := `local_data_or_new(0, 0x14)` as `ItemExchange`; `init(DOUBLOON_MODEL, 1000, 3)`, `begin`; `play_animation(5)` | declared `s32` without a return [D] | – | – | the result |
| C17 | `func_808000CC_chcaptainblubber` (first update) | position, local, `target_yaw`, presentation field | `ending_cutscene_runs` → position := ending position, `play_animation(11)`, done. Else prop := `first_prop_with_id_near(0x299, position)`; none → `mark_marker_for_deletion(marker)`, done; treasure point := `prop_position`, `target_yaw` := `prop_yaw` (as float); presentation field := 0; `distance(position, treasure point)` > 1e6 → delete by marker, done; word 7 := 0; position x += 175, z −= 33; flag 0xE0 → `defer_message(actor, 1)` | – | prop found or not; distance beyond 1e6 | – | – |
| C18 | `func_808001F0_chcaptainblubber` (alternative update) | state, block 0, bit 19, position | `push_players_out_of_actor(actor, position, 0.75)` [5a-2's name of `8010C93C`]; `resources_acquired` → `update_expression(None)`; `add_items(DOUBLOONS, 0)` (the show form, P2-01). States 1, 2: the main player Banjo-Kazooie (0x201): flag 0xDF → `talk_button_face_to_face(position, yaw as i32, 300, 60, 0)` → C15; else `can_talk_face_to_face(…)` → C15; not Banjo-Kazooie: `talk_button_face_to_face(…)` → `start_dialog(marker, 0x1208, 14, position, 0x64)`. 5: bone 0x1E → `ItemExchange::update(actor, bone)` → `play_animation(6)`, `resize_local_data(0, 0)`, `set_control_lock(main, 1)`. 6: stopped → `start_dialog(0x100B, 14)`, bit 19 := false, `play_animation(7)`, position x −= 175, z += 33. 7: `has_passed(0.999)` and bit 19 → `set_control_lock(main, 0)`, `play_animation(8)`, `set_path_speed(500)`. 8: `follow_path`, `set_main_fixed_camera_place(position)`, `parameter_passed(0.84)` → 9. 9: the camera place; stopped → 10. 10: `follow_path`; `at_path_end` → `main_release_pod`, delete by marker. 12 ↔ 13 on stopped. Last: C20, C21 | **stop point**: the yaw's conversion to `i32` (O9), before the talk call | states listed, others | – | – |
| C19 | `func_80800580_chcaptainblubber` (message hook) | latch, bit 19 | `ACTIVATED` → expression (1, model 0x64), look limits (30, 15); 1. `DIALOG_ENDED` by dialog: 0x1006, 0x1007, 0x106B → `start_dialog(0x1008, 0x4E)`, `play_animation(2)`; 0x1008: answer > 0: `item_count(DOUBLOONS)` ≤ 0 → 0x100A, else C16; answer ≤ 0 → 0x1009; 0x1009, 0x100A → `play_animation(2)`; 0x100B → `start_dialog(0x103F, 0x4E)`, set 0xE0, `add_items(DOUBLOONS, −1)` (the use form, P2-01); 0x103F → 1; others 0. `DIALOG_CHOICE` → 1 for 0x1006, 0x1007, 0x1008, 0x106B, else 0. `POD_NODE_REACHED` (0xE) → `main_node_camera_passed(0.3)` → `defer_message(actor, 0)`; reply 3. `SHOT_END` → `main_release_pod`; `Conversation::current()` ≠ 0 → `set_dialog_camera(0x6B, 0)`, `main_enter_pod_with_fixed_camera(marker, marker, 4, 0x2011)`; reply 4. `DIALOG_STEP`: 0x100B → `set_dialog_camera(0x6B, 0)`, `main_enter_pod_with_node_camera(marker, marker, 0, 0x6010)`, `start_track_if_free(14)`; 0x103F → bit 19 := true; 1. `DIALOG_AIM_YOURSELF` → framing; 1. `AFTER_LOOP` → `spawn_at_point(TREASURE, treasure point, target_yaw as i32)`, its `placement_value` := 0x33, `in_cutscene` → `appear_effect(it, 0x20, 0, 1.0)`; argument ≠ 0 → delete self by marker; 1. `PLAYER_NOTICE`: state 1: 0xDF set → 0x1007; else set 0xDF, the transformation 1 → 0x1006, 10 → 0x106B, others none; state 2: 0x1008 with options 0x4E; a dialog → `start_dialog`; latch := false; 1. Others 0 | the dialog high half, the answer low half (`i16`); **stop points**: the yaw's conversion and the spawn (O9); no new actor: the original writes through null [port: panic] | messages, dialogs, transformations | – | – |
| C20 | `func_80800A1C_chcaptainblubber` (animation sounds) | – | by the state's animation id (six ids, the others nothing): `first_passed` / `has_passed` tests against the times rows and fractions; each hit plays `play_packed_positional(word, position, range word)` or `play_packed(word)` (state 9 or 11); the pitched words are `pitched(next_float_in(0.9..1.1 or 0.95..1.05), base)`; id 0x17B adds `((next_int_in(0x36B0, 0x3E81) >> 5) & 0x3FF) << 11`; a hit marked "particles" → bones 0x14 and 6, `create_from_script(bone, None, 1.0, 1, splash)` each | **wrap**: `pitched` converts `random × 1023` to `u32`, keeps 16 bits, shifts by 21 (bits beyond 31 lost) and adds the base wrapping; the conversion is a stop point (O9); the times rows are copied to the stack first (no effect) | the six ids; each time row's hits | the draws are stubs | the stack copies |
| C21 | `func_8080143C_chcaptainblubber` (shadow) | – | the state's animation 0x1C0 → bone 3 with y := 0; else (x, 0, z) of the position; `place_shadow(actor, point, 2 × scale)` | – | – | – | – |
| C22 | `func_808014C8_chcaptainblubber` (on remove) | – | `release_expression(1)` | – | – | – | – |

Exceptions to O6/O7: none. O9: C9, C10, C18, C19, C20.

## 3. State (ids T)

No written ROM variables. Tables (read-only): `CaptainBlackeyeData` (the
idle sound ids, the sound and particle rows, the talk point, the times
rows, the two framings), `CaptainBlubberData` (the state animations, the
walk target, the ending position, the framing, six times rows, the
splash script).

## 4. Types (ids T)

```rust
/// T1. Blackeye's local block.
pub struct CaptainBlackeyeLocal { pub high: Vec3, pub idle_timer: f32, pub low: Vec3, pub grumble_timer: f32 }
/// T2. Blubber's local block.
pub struct CaptainBlubberLocal { pub treasure_point: Vec3, pub unread_24: [u32; 4], pub word_7: f32 }
pub mod captain_blackeye::states { /* WAITING 1, TAKING_DOUBLOONS 2, PAID 3 */ }
pub mod captain_blubber::states {
    // GREETING 1, ASKING 2, TAKING_DOUBLOON 5, THANKING 6, WAITING_TO_LEAVE 7,
    // LEAVING 8, PAUSING 9, GOING 10, ENDING 11, ENDING_IDLE_A 12, ENDING_IDLE_B 13
}
// 0x0E is the global `Message::POD_NODE_REACHED` (P1-03; the pod is the sender): no constant here
pub fn pitched(pitch: f32, base: u32) -> u32;  // C20's raw word
```

## 5. Functions (ids F)

| Id | Original | Rust item | Kind | Row | |
|---|---|---|---|---|---|
| F1 | `chblackeye_entrypoint_0` | `captain_blackeye::captain_blackeye_info` | ported | C1 | fixed |
| F2 | `80800000_chblackeye` | `captain_blackeye::play_sound(world, actor, sound)` | ported | C2 | preferred |
| F3 | `8080003C` | `update_idle_sounds` | ported | C3 | preferred |
| F4 | `80800128` | `start_talk(world, actor, close: bool)` | ported | C4 | preferred |
| F5 | `80800224` | `set_box` | ported | C5 | preferred |
| F6 | `80800314` | `set_mode(world, actor, mode: AnimationIndex)` | ported | C6 | preferred |
| F7 | `808003C0` | `first_update` | ported | C7 | fixed |
| F8 | `80800444` | `release_expression_on_remove` | ported | C8 | fixed |
| F9 | `80800478` | `emit_pipe_smoke` | ported | C9 | preferred |
| F10 | `8080061C` | `emit_stamp_dust` | ported | C10 | preferred |
| F11 | `80800774` | `throw_effects` | ported | C11 | preferred |
| F12 | `80800838` | `update` | ported | C12 | fixed |
| F13 | `80800BC4` | `on_message` | ported | C13 | fixed |
| F14 | `chcaptainblubber_entrypoint_0` | `captain_blubber::captain_blubber_info` | ported | C14 | fixed |
| F15 | `80800000_chcaptainblubber` | `walk_player_to_him` | ported | C15 | preferred |
| F16 | `80800078` | `start_exchange` | ported | C16 | preferred |
| F17 | `808000CC` | `first_update` | ported | C17 | fixed |
| F18 | `808001F0` | `alternative_update` | ported | C18 | fixed |
| F19 | `80800580` | `on_message` | ported | C19 | fixed |
| F20 | `80800A1C` | `play_animation_sounds` (with `pitched`) | ported | C20 | preferred |
| F21 | `8080143C` | `place_shadow` | ported | C21 | preferred |
| F22 | `808014C8` | `release_expression_on_remove` | ported | C22 | fixed |

22 originals, 22 entry points, plus `pitched` (no original of its own;
the expression C20 repeats). Bundles: `CaptainBlackeyeWorld` and
`CaptainBlubberWorld` over the service traits the rows name (as in the
scratch crate, with `ParticleWorld`, `ShadowWorld`, `PathWorld`,
`CameraWorld`, `EffectsWorld` of the real crates).

## 6. The cut

`captain_blackeye.rs` (F1 to F13), `captain_blubber.rs` (F14 to F22):
the mapping's two targets; no shared code.

## 7. Idioms

- C3, C12, C18: the timers and the local block read into locals, written
  back after the calls (K5); nothing between can stop except where O9 is
  named.
- C12 state 2's chain as `if … else if …` in the C's order (the tests
  are calls with no effect but the reads).
- C20 as a `match` over the animation id; the sound words built by
  `pitched` (one place for the wrap).

## 8. Names (ids N)

N1 Blackeye: `DOUBLOONS` (item 0x4E), `FIRST_DOUBLOON`
(`CollectibleRef(0x19, 7)`), `SECOND_DOUBLOON` (`(0x1A, 7)`), flag
`MET_BLACKEYE` (0xE4), texts `INTRO` 0x100C, `CLOSE_TALK` 0x1010..,
`ACCEPTED` 0x1012; `MUTE_SOUNDS`, Blackeye's alias of `progress::FLAG_0`
(P1-06). N2 Blubber: `TREASURE` (actor 0x1F0), `TREASURE_PROP`
(prop 0x299), flags `MET_BLUBBER` (0xDF), `TREASURE_OWED` (0xE0), texts
`ASK` 0x1008, `NO_DOUBLOONS` 0x100A, `DECLINED` 0x1009, `THANKS`
0x100B, `GOODBYE` 0x103F, `WRONG_FORM` 0x1208.

## 9. For the specification and the adapter

- C9, C10, C18, C19, C20: the conversions with values at and beyond the
  integer limits (O9 entries).
- C20: `pitched` with the extreme draws (the wrap of the shift).
- C18: Blubber has no update; the registry row carries the alternative
  update only.
- C13: the oracle run on Blackeye's dialog 0x1012 confirms that the
  doubloon count rises by two (P2-01).
- `CaptainBlubberData.state_animations` is the descriptor's animation
  table read as ROM data (row 13 included: the table holds 14 rows).

## 10. Considered and rejected

- Reading Blubber's state animation through the animation controller
  (`animation_id`): the C reads the table row of the state, which is not
  the same value while an animation changes; kept as a table read.
- One module for both captains: the mapping has two targets and they
  share nothing.
- Reading Blackeye's `add_items(DOUBLOONS, 2)` as the player paying two
  doubloons (Q-5c5-6): it is Blackeye handing them over (P2-01).
- `SHOT_STEP` as a constant of this module for 0x0E: the global
  `POD_NODE_REACHED` (P1-03).

## 11. Open questions

- Q-5c5-4 gains 0x0E (`SHOT_STEP`, the pod's node-camera step; Blubber
  replies 3) and 0x05 (pawno).
  **Answered (2026-12-12, P1-01):** 0x0E is the global
  `POD_NODE_REACHED` (P1-03's table); 0x05 is `pawno::messages::SOLD`.
- **Q-5c5-6** (to 5a-5): `D175C` is called with 2 (Blackeye, paying two
  doubloons) and −1 (Blubber, one doubloon). If `add_items` adds, the
  first call gives the player two doubloons where the dialog takes two.
  Planned as 5a-5 names it; 5a-5 confirms the sign (a name such as
  `change_item_count` or `take_items` would read right in both).
  **Answered (2026-12-12, P2-01):** one `add_items(item, delta)` with a
  signed delta; Blackeye's +2 is Blackeye handing the player two
  doubloons (both doubloon collectibles are marked collected and the
  latch holds them), not a payment (against this plan's reading: §10);
  the oracle run on Blackeye confirms it (§9).

## 12. Checks

- [x] every function has a row and an F id (22)
- [x] stop points named (O9 rows)
- [x] raw values and wraps named (`pitched`, bit 19 from −1)
- [x] no values of initialised data, no quoted C (float literals of code only)
- [x] declarations in the scratch crate (`src/npc/jrl_captains.rs`);
      `cargo check` passed
