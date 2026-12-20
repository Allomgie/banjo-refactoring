# Plan: `world::environments::witchyworld::saucer_delivery` (from `ch/flysaucercrate.c`, `ch/flysaucerdoor.c`, decomp `dd255b2`)

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

Group 5d-2; shared sections in `power_huts.md` §0.

## 1. Summary

The crate that brings the Saucer of Peril to Witchyworld (kind 0x2A3),
with the door it waits at (0x30C, 5a-1's sliding door) and that door's
switch (0x30D, 5a-2's timed switch). In the start map (0xCA) the crate
talks to the player, is lifted (flag 0x80), rises, slides to the door,
waits there until the switch opened it (flag 0xB3) and flies on; in
Witchyworld (0xD6) it arrives, descends, opens and fades out, spawning
the saucer (0x2A2, not this group's). Ten states; a wobble while flying,
a settle on landing, an engine loop sound whose pitch follows the
height. 14 functions: crate 9, door and switch 5.

## 2. Contract (ids C)

Crate views: the state (`state_field`, 4a g1, the six bits at +0x72);
behaviour bit 30 (`talking`, D8); the timer; scale word +0x38; target
pitch +0x50, target yaw +0x54, roll (`rotation.z`); loop sound +0x5F;
lifecycle bit 16 (`visible`, 4a g3). No local block.

| Id | Original | Reads / writes | Calls, in order | Stop points | Raw values | Wraps | Domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `chflysaucercrate_entrypoint_0`, `chflysaucerdoor_entrypoint_0`, `_1` | – | – | – | – | descriptors: crate (animation table, update C4, `follow_path`, standard draw, first update C9, spawn hook, message C3); door (`door::update`, C10, `door::on_message`); switch (`switch::update_timed`, handlers `switch::HANDLERS`, C12 first update, C11 message) | – | registry rows | – |
| C2 | `8080000C` (`enter_state`) | state; targets | `play_animation(actor, state)` (K&R passthrough of both registers); then by the new state: `AT_DOOR` → `clear_activity_radius(false)`; `TO_DOOR` → set `CRATE_LIFTED_ON` 0x91; `FLYING_ON` → set `CRATE_FLYING` 0x93, `main_enter_pod_with_node_camera(own, None, 4, 0x2810)`; `DESCENDING` → targets 0; `OPENING` → `play_one_shot(position, open)`, set `CRATE_ARRIVED` 0x94, `defer_message(actor, 0)` | none | K&R: the callee receives the caller's registers [D] | none | states 1..10 | – | – |
| C3 | `808000E4` (message hook) | talking | `SHOT_END` with the pod's step: 6 → `progress_flag(CRATE_LIFTED)` → `main_release_pod(false)`, C2(`RISING`), `clear_activity_radius(true)`, `DOOR_OPENED` → `start_cutscene(START_MAP, 0x17)`, pod (node 2, 0x2810) else pod (node 0, 0x2010), reply 4; not lifted → 3. Step 12 → `cutscene_runs(0x23)` → `end_cutscene`; C2(`FADING`); 3. Step 4 → `end_cutscene`; 3. Step 2 → `start_cutscene(WITCHYWORLD, 0x23)`; 3. Others 3. `DIALOG_ENDED` → talking := false. `AFTER_LOOP` → argument 1 → `mark_for_deletion`; `spawn_at_actor(SAUCER, actor)`. `DIALOG_CAMERA` → `set_shot_scaled(framing, scale word)`. 1; others 0 | none | the pod replies 3 / 4 (raw, 4a pod contract); the scale word passed as a float [D] | none | steps 0..12 | – | – |
| C4 | `80800348` (update) | state; position; timer | state < `OPENING` → `main_player_push_out_of_centred_box(position, (115, 175, 115))`, `keep_out_of_cylinder(position, 170, 0, 160, mask 4)`. `WAITING`: C8 talk check (`CRATE_LIFTED` clear; first text 0xF92 with flag 0x90, repeat 0xFA5); `play_one_shot_at_any(position, idle, times)`. `RISING`: C6; y < 525 → y += 250 × dt, else C2(`TO_DOOR`); C7(`remap_clamped(y, 478, 525, 0.1, 0.3)`). `TO_DOOR`: C6; x < 4750 → x += 375 × dt, else C2(`DOOR_OPENED` ? `FLYING_ON` : `AT_DOOR`); C7 as before. `AT_DOOR`: C6; talk check (no lift test; 0xF94 with 0x92, repeat 0xFA6); C7. `FLYING_ON`: C6; x < 6300 → +375 × dt; C7. `ARRIVING`: y := `remap_clamped(z, −4000, −3500, 1600, 1800)`; C7(0.3); C6; z < −2900 → z += 375 × dt (stays), else C2(`DESCENDING`). `DESCENDING`: C5; y > 1700 → y −= 250 × dt, else y := 1700, C2(`OPENING`); C7(`remap_clamped(y, 1700, 1800, 0.1, 0.3)`). `OPENING`: C5, `play_one_shot_at_any(position, opening, times)`, C5 again; `has_passed(0.999)` → C2(`FADING`). `FADING`: C5; timer += dt; > 1.5 → `start_fade_out`. `GONE`: `mark_for_deletion` | none | the talk check: not talking, `noticeable_player_within(position, 350)`, `main_player_can_talk(0x4001, 0)`; first text when `replace_progress_flag(flag, true)` was clear, else the repeat when `hold_frames(0, 1) ≠ 0` | none | states 1..10; the bands | dt as a stub | – |
| C5 | `80800A2C` (`settle`) | rotation | `turn_yaw_by(4)`, `turn_pitch_by(4)`; roll ≠ 0 → roll × 0.8 | none | K&R | none | – | – | – |
| C6 | `80800904` (`wobble`) | targets; roll | `next_unit() < 0.2` → target pitch := `next_float_in(−10, 10)`; `turn_pitch_by(1)`; again for the target yaw, `turn_yaw_by(1)`; roll < 10 → += `next_float_in(0, 2)`; roll > −10 → += `next_float_in(−2, 0)` | none | K&R | none | the RNG draws in this order | RNG stub | – |
| C7 | `808002D8` (`engine_sound`) | loop sound | none → loop sound := `run_script(none, position, engine)`; else `set_pitch(sound, pitch)`, `run_script(sound, position, None)` | none | the handle as `u8` | none | – | sound stub | – |
| C8 | `8080028C` (`talk`) | talking | flags \| 4; `start_dialog(own, dialog, flags, position, 0x41)`; talking := true | none | the record's first two words read as marker and position (the actor) | none | – | – | – |
| C9 | `80800A88` (first update) | scale word; position; visible | scale word := 1.25. `START_MAP`: `CRATE_FLYING` → `mark_for_deletion`; else `CRATE_LIFTED_ON` → x 4750, y 525, C2(`DOOR_OPENED` ? `FLYING_ON` : `AT_DOOR`). `WITCHYWORLD`: `CRATE_ARRIVED` → `mark_for_deletion`, visible := false; `cutscene_runs(0x23)` or `CRATE_FLYING` → position (−7800, 1600, −4500), `clear_activity_radius(true)`, C2(`ARRIVING`), pod (node 0xC, cutscene running ? 0x2810 : 0x2010); else `mark_for_deletion`. Other maps: nothing | none | the visible bit by a byte write of +0x65 | none | maps; flags | – | – |
| C10 | `80800018_chflysaucerdoor` (door: first update) | – | `make_sliding(own yaw, 90, 300, options 0x45, flag 8)`; `set_move_time(3.5)`; `use_sound_preset(0x10)` (each on the result being true is **not** tested: unconditional) | none | the floats passed as their words (K&R); the yaw read as a word [D] | none | – | – | the results |
| C11 | `8080006C_chflysaucerdoor` (switch: message hook) | – | `PRESSED` → `replace_progress_flag(DOOR_OPENED, true)` was clear → `start_cutscene(WITCHYWORLD, 0x25)`, pod (node 3, 0x830), `clear_activity_radius(true)`; then the reply of `send_to_actor_id(DOOR, message, argument)`. `SHOT_END` → `end_cutscene`; `CRATE_LIFTED_ON` → `start_cutscene(START_MAP, 0x16)`, 3; else `main_release_pod(false)`, 4. Others 0 (no fall-through to `switch::on_message`) | none | the pod replies; the forwarded reply | none | first press or not | – | – |
| C12 | `80800140_chflysaucerdoor` (switch: first update) | switch part | `bind_timed(flag 8)` | none | – | none | – | – | the result |

O6, O7, O9: none.

## 3. State (ids T)

ROM: `SaucerDeliveryData { sounds (open, idle, opening rows and their
times), framing: [f32; 4], engine: SoundScriptRef }` (O14). No content
state, no local block.

## 4. Types (ids T)

```rust
pub mod crate_states { /* WAITING 1, RISING 2, TO_DOOR 3, AT_DOOR 4, FLYING_ON 5,
    ARRIVING 6, DESCENDING 7, OPENING 8, FADING 9, GONE 10 */ }
```

The switch embeds 5a-2's `Switch` (its default kind state).

## 5. Functions (ids F)

| Id | Original | Rust item | Kind | Row | |
|---|---|---|---|---|---|
| F1 | `chflysaucercrate_entrypoint_0` | `saucer_crate_info` | kind | C1 | fixed |
| F2 | `chflysaucerdoor_entrypoint_0`, `_1` | `crate_door_info`, `crate_door_switch_info` | kind | C1 | fixed |
| F3 | `8080000C` | `enter_state(world, actor, state)` | private | C2 | preferred |
| F4 | `808000E4` | `crate_on_message` | hook | C3 | fixed |
| F5 | `80800348` | `crate_update` | hook | C4 | fixed |
| F6 | `80800A2C` | `settle` | private | C5 | preferred |
| F7 | `80800904` | `wobble` | private | C6 | preferred |
| F8 | `808002D8` | `engine_sound(world, actor, pitch)` | private | C7 | preferred |
| F9 | `8080028C` | `talk(world, actor, dialog, flags)` | private | C8 | preferred |
| F10 | `80800A88` | `crate_first_update` | hook | C9 | fixed |
| F11 | `80800018_chflysaucerdoor` | `door_first_update` | hook | C10 | fixed |
| F12 | `8080006C_chflysaucerdoor` | `switch_on_message` | hook | C11 | fixed |
| F13 | `80800140_chflysaucerdoor` | `switch_first_update` | hook | C12 | fixed |

14 originals, 13 items (F2 two entries). Bundle `SaucerDeliveryWorld`:
4a g1 (animation, body turns, presentation fade), 4a g2 (spawn, defer,
delete), 4a g3 (player sense, talk), 4b progress, sound, 4c main player
(box push, can talk), 4d L2 director, L9 `keep_out_of_cylinder`, pod,
input (`hold_frames`), 5a-1 door, 5a-2 switch.

**Demand:** D8 behaviour bit 30: 4a's neutral accessor (P1-17: one
accessor for 5c-5 D3, 5c-10 and this bit), wrapped by the kind as the
private view `talking` (Q-5d2-6; wave-4 change: work item W-3).

## 6. The cut

One file `saucer_delivery.rs` with `mod crate_kind` and `mod door`.

## 7. Idioms

- C3 and C11 answer the pod's steps (3 keep, 4 done).
- The switch's message hook replaces `switch::on_message` entirely.

## 8. Names (ids N)

N1 flags `CRATE_LIFTED` 0x80, `CRATE_LIFTED_ON` 0x91, `CRATE_FLYING`
0x93, `CRATE_ARRIVED` 0x94, `DOOR_OPENED` 0xB3, talk flags 0x90, 0x92,
the switch flag 8. N2 maps `START_MAP` 0xCA (provisional: the map's
name is not in the written plans), `WITCHYWORLD` 0xD6. N3 kinds `SAUCER`
0x2A2, `DOOR` 0x30C. N4 texts 0xF92, 0xFA5, 0xF94, 0xFA6.

## 9. For the specification and the adapter

- C4: the state machine with dt; the bands (x 4750, 6300; z −2900; y
  525, 1700); C6 the RNG order.

## 10. Considered and rejected

- The door's first update via `door_first_update` of `food_stands`:
  the stands' version tests the result and the map; not shared.

## 11. Open questions

- D8 joins Q-5d2-6 (named views). Answered (2026-12-12, P1-17): §5.

## 12. Checks

- [x] 14 functions; no stop points; no data values; no quoted C
- [x] declarations: `workers/p5/g5d2/src/witchyworld/saucer_delivery.rs`; compiled (group report)
