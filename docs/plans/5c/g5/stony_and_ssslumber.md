# Plan: `actors::npc::{stony, ssslumber}` (from `ch/friendlystonehead.c`, `ch/jadesnake.c`, decomp `dd255b2`)

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

> **Plan check 5c-5 (2026-12-22):** §2 names every original in full (tool check); names aligned to main at `29b3c97` (record `claude-workspace/wave5/coord/plancheck/PC_5c-5.md` §4): `Message::DIALOG_AIM_YOURSELF` (0x52), `Message::DIALOG_FRAME_SHOT` (0x57), `drawn_this_frame`, the flag views as 4a named them, and the other calls listed there; items missing on main are in its §5, open points in its §6 (not answered here).

Group 5c-5; shared sections in `jolly_roger.md` §0.

## 1. Summary

**Stony**, the friendly stone head of Mayahem Temple: wakes when the
player comes near (the marker's bit 13 picks the awake model part),
talks by its placement value, and on the two kickball maps (0xBB Mayahem,
0x12D Hailfire) hosts the kickball rounds and hands out their jiggies.
**Ssslumber**, the jade snake: holds jiggy 10 (category 1) at a model
point, rises when the player stands in front of him in the right pose,
talks once (flag 0x434), and hands the jiggy over by moving it from his
mouth (message 0x0D, seven frames). 23 functions: Stony 15, Ssslumber 8;
nothing merged.

## 2. Contract (ids C)

**Stony.** No local or data block. Views: the state; the placement value
(behaviour bits 15..7, 4a g2: the text row); the marker's word +0x28 bit
13 ("awake": 4a's neutral accessor `marker_bit_13()` / `set_marker_bit_13(bool)`,
which 5a-2's Q-5a2-8 asks for too, wrapped in Stony's private view
`awake`; P1-17).
State: the approach record `D_80800998` (T1; `D_8080099C`,
`D_8080099E`, `D_808009A4` are labels of its `first_dialog`,
`repeat_dialog`, `other_form_dialog`, 4a g3's offsets).

| Id | Original | Reads / writes | Calls, in order | Raw values | Domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|
| C1 | `chfriendlystonehead_entrypoint_0` | – | – | descriptor (a padding word after it): update C3, alternative update `follow_path`, draw C4, first update C2, spawn hook, message C5; no on-remove | – | registry row | – |
| C2 | `func_80800000_chfriendlystonehead` (first update) | state | `play_animation(1)` | K&R | – | – | – |
| C3 | `func_80800020_chfriendlystonehead` (update) | state, marker bit 13 | `push_players_out_of_actor_column(actor, 0xA0, 0x50)`. State 1: C6. 2: `play_one_shot_at(position, wake sound, 0.2)`; C7; C8; `is_stopped` → `play_animation(3)`. 3: C7; C8; C11. 4: C8. 5: `play_one_shot_at(position, sleep sound, 0.15)`; C6; `is_stopped` → `play_animation(1)`, marker bit 13 := false. 6: C8. Others nothing | the marker byte +0x2A's bit 5 is the word's bit 13 | states 1..6, others | the sounds are stubs | – |
| C4 | `func_80800160_chfriendlystonehead` (draw) | marker bit 13 | `set_part_selector(3, bit 13)`; `set_standard_draw(actor, list)` | – | – | – | – |
| C5 | `func_808001A8_chfriendlystonehead` (message hook) | state | `DIALOG_ENDED` → `play_animation(3)`. `DIALOG_STEP` → C13(dialog high, node low). `DIALOG_AIM_YOURSELF` → `set_shot_scaled(framing, scale)`. Handled 1, others 0 | – | – | – | – |
| C6 | `func_80800238_chfriendlystonehead` (wake) | state, marker bit 13 | `noticeable_player_within(position, 500)` → `play_animation(2)`, marker bit 13 := true | the C's repeated byte masks (no effect) | – | – | – |
| C7 | `func_80800284_chfriendlystonehead` (fall asleep) | state | not `noticeable_player_within(position, 500)` → `play_animation(5)` | declared `s32` without a return [D] | – | – | the result |
| C8 | `func_808002BC_chfriendlystonehead` (face the player) | `target_yaw` | `target_yaw` := `yaw_to_player`; `turn_yaw(0.1, 4.0, 120.0)` | – | – | – | – |
| C9 | `func_808002F8_chfriendlystonehead` (clear the round flags) | – | clear flags 0x425, 0x426, 0x427 | declared `int` without a return [D] | – | – | the result |
| C10a | `func_80800328_chfriendlystonehead` (Mayahem host) | state, marker bit 13 | finished := flags 0x9CB and 0x5F; finished and not `is_spawned(MAYAHEM_KICKBALL_JIGGY)` → C14(0xF20), `main_enter_pod_with_node_camera(marker, None, 1, 0x2010)`. Else `replace_progress_flag(0x9CA, false)` was set → C14(0xF22). Else `replace_progress_flag(0x9CB, false)` was set → C9; flag 0x5E clear → C14(0xF1E); else 0x5F clear → C14(0xF1F). Else `approach_by_form(actor, position, Mayahem rules, Mayahem texts)` | the C's casts through `&actor` (no effect); `is_spawned` is 5a-5's name (P1-24: the call reads "spawned") | the flags | – | the approach's result |
| C10b | `func_80800444_chfriendlystonehead` (Hailfire host) | as C10a | finished := flags 0xA17 and 0x369; finished and not `is_spawned(HAILFIRE_KICKBALL_JIGGY)` → C14(0x127E). Else `replace(0xA16, false)` was set → C14(0x1280). Else `replace(0xA17, false)` was set → 0x368 clear → C14(0x127C); else 0x369 clear → C14(0x127D). Else `approach_by_form(actor, position, Hailfire rules, Hailfire texts)` | K&R | the flags | – | – |
| C11 | `func_80800540_chfriendlystonehead` (talk) | **state** T1 | `current_map()`: 0xBB → C10a, 1; 0x12D → C10b, 1. Else row := placement value − 1; text := the row's own text; other := `has_transformation_in(main, 0x1000)` ? 0xF5A : the row's other text; text 0xF30 → `progress_counter(0x32B, 2) == 0` → `set_progress_counter(0x32B, next_int_in(0, 3) + 1, 2)`; text += counter − 1. Record: `first_dialog` := text, `other_form_dialog` := other, `repeat_dialog` := text (the C's order); returns `approach(actor, position, record)` (0 none) | the row index from the placement value (a value 0 reads before the table [port: panic]); the stores before the call that reads them | placement 1..4; maps | the record is state | – |
| C12 | `func_80800680_chfriendlystonehead` (start a round's shot) | – | `set_dialog_camera(0x6B, 0)`; `main_enter_pod_with_node_camera(marker, None, node, 0x2010)` | declared `int` without a return [D] | – | – | the result |
| C13 | `func_808006C4_chfriendlystonehead` (dialog step) | – | 0xF1E → set 0x5E, C12(8). 0xF1F → set 0x5F, C12(10). 0xF19 → set 0x576, C12(6). 0xF20 → `spawn_collectible(MAYAHEM_KICKBALL_JIGGY, None, 1, None)`. 0x127C → set 0x368, C12(2). 0x127D → set 0x369, C12(4). 0x1277 → set 0x577, C12(0). 0x127E → `spawn_collectible(HAILFIRE_KICKBALL_JIGGY, None, 1, None)`, `set_dialog_camera(0x64, 0)`, `main_enter_pod_with_node_camera(marker, None, 6, 0x2010)`. Others nothing | K&R; declared `int` without a return [D]; the node is not read | the dialogs | – | the result |
| C14 | `func_80800830_chfriendlystonehead` (say) | state, marker bit 13 | `start_dialog(marker, text, 0xE, position, 0x35)`; `play_animation(6)`; marker bit 13 := true | K&R: the text parameter is `s16` (all texts are below 0x8000) | – | – | – |

**Ssslumber.** Local T2 (`SsslumberLocal`): the rest point (+0x18,
model point 4) and the mouth (+0x28, model point 5), written by the draw.
Views: the state; `kind_latch` ("the first rise's shot was taken");
`kind_value` (ids bits 8..0: the jiggy's remaining travel frames);
`drawn_this_frame`; the draw mode (4a g3 behaviour bits 3..0). The jiggy's local
words 4..6: 5a-5's `JiggyLocal::travel_step: Vec3`, reached through
`local_mut` (P2-17, Q-5c5-9). `JIGGY` is
`CollectibleRef(10, 1)`; with 5a-5's names a := `collected_state(JIGGY) ≠ 0`
and b := `is_spawned(JIGGY)` (P1-24: a reads "collected", b
"spawned").

| Id | Original | Reads / writes | Calls, in order | Raw values | Domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|
| C15 | `chjadesnake_entrypoint_0` | – | – | descriptor (a padding word after it): update C18, alternative update `follow_path`, draw C20, handlers `damageable_handlers`, first update C16, spawn hook, message C21; no on-remove | – | registry row | – |
| C16 | `func_80800000_chjadesnake` (first update) | state | `set_draw_mode(2)`; ending cutscene → `play_animation(9)`, `set_draw_mode(1)` | – | – | – | – |
| C17 | `func_80800048_chjadesnake` (give the jiggy) | – | `spawn_collectible(JIGGY, Some(mouth), 3, Some(marker))`; `play_one_shot(mouth, give sound)` | – | – | stub | – |
| C17b | `func_8080009C_chjadesnake` (the player in the waking pose) | – | still, stable, floor, medium, noticeable := the main player's `stands_still`, `is_stable`, `on_floor_or_flag_26`, `medium_of == 0x10`, `is_noticeable` (all five called, in this order); not medium → false; else noticeable and (floor or (stable and not still)) | – | – | – | – |
| C18 | `func_80800150_chjadesnake` (update) | local, state, `kind_latch`, `kind_value`, the jiggy | a, b as above; p := the player's position (player sense). State 1: `drawn_this_frame` and not a and not b → `spawn_collectible(JIGGY, Some(rest point), 3, Some(marker))`; `first_passed(idle times)` → n → `set_default_sound(n odd ? 0x5C6 : 0x5C7)`, `play_one_shot(position, idle sound)`; not a and b and C17b → C19w. 2: a → `set_draw_mode(2)`, `play_animation(1)`, `set_main_player_control_lock(0)`; `has_passed(0.73)` → `despawn_collectible(JIGGY)`, `play_one_shot(position, gulp sound)`; `is_stopped` → flag 0x434 → `play_animation(3)`, `set_main_player_control_lock(0)`; else set 0x434, `start_dialog(marker, 0xF3C, 0xC, position, 0x46)`, `play_animation(5)`. 6: `main_release_pod(false)`, `set_main_player_control_lock(0)`, `play_animation(3)`. 3: t := `timer()`; p := player position; `medium_of(main) ≠ 0x10` and p.y < 1160 → `play_animation(4)`, `kind_latch` → `main_enter_pod_with_node_camera(marker, None, 0, 0x10)`; 0.13 < t < 0.64 → `update_loop_sound(position, true, hiss loop)`; `play_one_shot_at_any(position, hiss sound, hiss times)`. 4: `has_passed(0.18)` and not b → flag 0x435 → C17; else set 0x435, `start_dialog(marker, 0xF3D, 0xC, position, 0x46)`, `play_animation(7)`. `is_stopped` → 0x435 clear → `play_animation(7)`; else `set_draw_mode(2)`, `play_animation(1)`. Not a and b and C17b → C19w without the latch, then `set_timer(0.57)`. 7: not b → C17. 8: `is_stopped` → b → `set_draw_mode(2)`, `play_animation(1)`; else C17, `set_main_player_control_lock(0)`, `play_animation(4)`. Then: `kind_value ≠ 0` and `collectible_marker(JIGGY)` → jiggy := its actor; jiggy position += its step; `kind_value` −= 1; 2 → `play_one_shot(jiggy position, jiggy sound)`; 0 → jiggy position := rest point, `set_marker_fixed(jiggy, true)`, `sync_marker_rotation(jiggy)`. C19w (the rise): `play_one_shot(p, wake sound)`; `main_player_set_held(2, position)`; `set_draw_mode(1)`; `play_animation(2)`; in state 1 also: `replace_progress_flag(0x677, true)` was clear → `kind_latch` := true, `main_enter_pod_with_node_camera(marker, None, 2, 0x10)`; else `kind_latch` := false | `first_passed`'s value is the C's nonzero hit number (parity tested; 4a's `Option` index base to check, §9); the jiggy's position and its `travel_step` are the jiggy kind's fields (5a-5's `JiggyLocal`, P2-17) | states 1..4, 6..8, others; a, b | stubs | – |
| C19 | `func_80800728_chjadesnake` (dialog ended) | state | 0xF3C → `play_animation(6)`; 0xF3D → `play_animation(8)`; others nothing | K&R; the answer is not read | – | – | – |
| C20 | `func_80800770_chjadesnake` (draw) | local | `set_standard_draw(actor, list)` (called without arguments: the registers still carry them, the first statement [D]); `drawn_this_frame` → rest point := the shared points' point 4; mouth := point 5 | declared `int` without a return [D] | – | – | the result |
| C21 | `func_808007DC_chjadesnake` (message hook) | `kind_value`, the jiggy | `Message::RELEASE_HELD` (0x0D; the catalogue's name, sent by 5a-5's collectible registry: `jolly_roger.md` §0.4; plan check 5c-5, D-W5-35, D-W5-75; was `collectibles::messages::RELEASE_HELD` (P)): state ≠ 1 → jiggy := the sender's actor (`actor_of_marker` of the message's marker: the pointer register, main's `MessageReplies::pointer`, `func_80101080`); the jiggy's `travel_step` (P2-17) := (rest point − mouth) × (1/7); `kind_value` := 7; `set_marker_fixed(jiggy, false)`. `DIALOG_ENDED` → C19(dialog high, answer low). `DIALOG_AIM_YOURSELF` → `set_shot_scaled(framing, scale)`. Handled 1, others 0 | the C's empty `if` (no effect) | – | – | – |

Exceptions to O6/O7: none. O9: no stop points (no float-to-integer
conversion; `turn_yaw`'s are 4a's).

## 3. State (ids T)

T1 `StonyContent { approach: ApproachDialog }` in `Content::npc` (three
dialogs written by C11; initial values from ROM). Tables (read-only):
`StonyData` (the two hosts' rules and texts, the text rows, the two
sounds, the framing), `SsslumberData` (sounds, two times rows, the
framing).

## 4. Types (ids T)

```rust
/// T2. Ssslumber's local block (R-local).
pub struct SsslumberLocal { pub rest_point: Vec3, pub unread_24: u32, pub mouth: Vec3, pub unread_34: u32 }
pub mod stony::states { /* SLEEPING 1, WAKING 2, AWAKE 3, FACING 4, FALLING_ASLEEP 5, HOSTING 6 */ }
pub mod ssslumber::states { /* SLEEPING 1, RISING 2, AWAKE 3, SINKING 4, FIRST_TALK 5,
    AFTER_FIRST_TALK 6, GIFT_TALK 7, AFTER_GIFT 8, ENDING 9 */ }
```

## 5. Functions (ids F)

| Id | Original | Rust item | Kind | Row | |
|---|---|---|---|---|---|
| F1 | `80800000_chfriendlystonehead` | `stony::first_update` | ported | C2 | fixed |
| F2 | `80800020` | `stony::update` | ported | C3 | fixed |
| F3 | `80800160` | `stony::draw` | ported | C4 | fixed |
| F4 | `808001A8` | `stony::on_message` | ported | C5 | fixed |
| F5 | `80800238` | `wake_if_noticed` | ported | C6 | preferred |
| F6 | `80800284` | `sleep_if_alone` | ported | C7 | preferred |
| F7 | `808002BC` | `face_player` | ported | C8 | preferred |
| F8 | `808002F8` | `clear_round_flags` | ported | C9 | preferred |
| F9 | `80800328` | `host_mayahem_kickball` | ported | C10a | preferred |
| F10 | `80800444` | `host_hailfire_kickball` | ported | C10b | preferred |
| F11 | `80800540` | `talk -> u32` | ported | C11 | preferred |
| F12 | `80800680` | `start_round_shot(node)` | ported | C12 | preferred |
| F13 | `808006C4` | `dialog_step(dialog, node)` | ported | C13 | fixed |
| F14 | `80800830` | `say(text: i16)` | ported | C14 | preferred |
| F15 | `chfriendlystonehead_entrypoint_0` | `stony_info` | ported | C1 | fixed |
| F16 | `80800000_chjadesnake` | `ssslumber::first_update` | ported | C16 | fixed |
| F17 | `80800048` | `give_jiggy` | ported | C17 | preferred |
| F18 | `8080009C` | `player_in_waking_pose -> bool` | ported | C17b | preferred |
| F19 | `80800150` | `ssslumber::update` | ported | C18 | fixed |
| F20 | `80800728` | `dialog_ended` | ported | C19 | fixed |
| F21 | `80800770` | `ssslumber::draw` | ported | C20 | fixed |
| F22 | `808007DC` | `ssslumber::on_message` | ported | C21 | fixed |
| F23 | `chjadesnake_entrypoint_0` | `ssslumber_info` | ported | C15 | fixed |

23 originals, 23 items. C10a and C10b differ in flags, texts, the
jiggy and C9's call (only Mayahem clears the round flags); not merged.

## 6. The cut

`stony.rs` (F1 to F15), `ssslumber.rs` (F16 to F23): the mapping's two
targets.

## 7. Idioms

- C11: the three record stores, then the approach, as the C's order
  (the record is state; K6).
- C18: the rise (C19w) as a private helper `rise(world, actor,
  take_shot: bool)`; state 1 passes true, state 4 false and then sets the
  timer.
- C18's jiggy step: the other actor's block through 5a-5's
  `JiggyLocal` (`travel_step`, P2-17), read into a local, added, written
  back (K5).

## 8. Names (ids N)

N1 Stony flags (named by their use here; the kickball game that sets
the first two is another group's): `MAYAHEM_ROUND_LOST_TO_REPORT`
(0x9CA), `MAYAHEM_ROUND_WON_TO_REPORT` (0x9CB), `FIRST_ROUND_WON` (0x5E),
`SECOND_ROUND_WON` (0x5F) (as in `mayahem_hosts.md`), `ROUND_FLAGS`
0x425..0x427, `MAYAHEM_RULES_SHOWN` (0x576), `HAILFIRE_RULES_SHOWN`
(0x577), Hailfire's `HAILFIRE_ROUND_LOST_TO_REPORT` (0xA16),
`HAILFIRE_ROUND_WON_TO_REPORT` (0xA17), `HAILFIRE_FIRST_ROUND_WON`
(0x368), `HAILFIRE_SECOND_ROUND_WON` (0x369); counter `GREETING_VARIANT`
(0x32B, two bits). Ssslumber flags: `FIRST_RISE_SHOT` (0x677),
`FIRST_TALK` (0x434), `GIFT_TALK` (0x435). N2: `MAYAHEM_KICKBALL_JIGGY`
(`CollectibleRef(3, 1)`), `HAILFIRE_KICKBALL_JIGGY` (`CollectibleRef(0x44,
1)`), Ssslumber's `JIGGY` (`CollectibleRef(10, 1)`); maps
`MAYAHEM_KICKBALL` 0xBB, `HAILFIRE_KICKBALL` 0x12D. N3 texts as the rows
list them (0xF1E..0xF22, 0xF30, 0xF5A, 0x1277..0x1280; 0xF3C, 0xF3D).

## 9. For the specification and the adapter

- C11: placement value 1..4 (0 outside the domain).
- C18: `first_passed`'s value base (the C tests its parity; 4a returns
  an index): the porter takes 4a's definition and keeps the C's parity.
- C10a, C10b, C18: `is_spawned` / `collected_state` (P1-24).
- The sounds and `next_int_in` as stubs.

## 10. Considered and rejected

- Merging C10a and C10b with a parameter record: they differ in more
  than data (C9's call and the shot after 0xF20 only on Mayahem); two
  functions read more plainly than one with options (R-lib).
- Keeping the jiggy's step on Ssslumber's side: the C writes it into
  the jiggy's block, which a state comparison sees (Q-5c5-9).

## 11. Open questions

- **Q-5c5-9** (to 5a-5, `jiggy.md`): Ssslumber writes and reads the
  jiggy actor's local words 4..6 as a travel step (C18, C21); the jiggy
  kind does not read them. Recommendation: 5a-5's jiggy local type gets
  a field `travel_step: Vec3` at words 4..6 (beside word 7, the fall
  speed), which Ssslumber reaches through `local_mut`.
  **Answered (2026-12-12, P2-17):** as planned: 5a-5's jiggy local gains
  `travel_step: Vec3` at words 4..6 (`JiggyLocal`, `jiggy.md` T7), which
  Ssslumber writes and reads through `local_mut` (C18, C21).
- The marker's bit 13: 5a-2's Q-5a2-8 (no new question). Decided by
  P1-17: 4a's neutral accessor `marker_bit_13()`, Stony's private
  view `awake`.

## 12. Checks

- [x] every function has a row and an F id (23)
- [x] stop points: none
- [x] raw values named (bit 13 by byte, the record's labels, the hit number)
- [x] no values of initialised data, no quoted C
- [x] declarations in the scratch crate (`src/npc/stony.rs`, `src/npc/ssslumber.rs`); `cargo check` passed
