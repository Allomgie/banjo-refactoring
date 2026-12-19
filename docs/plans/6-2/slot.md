# Plan: bt_game::session::game_select::slot (from overlays/ch/gameselect.c, block C; decomp dd255b2)

Shared questions and the group report: `controller.md`.

## 1. Summary

The slot objects (entry point 2, 0x4A8): eight models, one per slot of
the main menu (slot = the 4-bit kind field). Each reports its model's
centre to the cursor once, plays its animation's sounds at the
animation's marks, highlights (animations 3 and 4) when the cursor is on
it, fades in or out on `SET_SLOT_SHOWN`, and in its pre-draw poses its
skeleton, sets its render settings, writes its model's centre and radius
into its marker, and picks model parts (the files' numbers lit or not,
the controllers plugged in). Shape: two hooks and four helpers.

## 2. Contract (ids C-L…)

No stop points. Wraps: the packed sound word (C-L2) is built in `u32`
with the C's masks (no overflow beyond them). "shown" is flag 19
(`kind_latch_2`).

| C | Original → callers | r / w | Calls (in order) | Raw / domain | Adapter / not observable |
|---|---|---|---|---|---|
| C-L1 | ep2 → registry | – | – | – | update C-L3, message C-L4 |
| C-L2 | `8080179C` `play_slot_sounds` | – | slot 4: at the marks of its list (`first_passed`) a sound with a random pitch in [0.7, 0.8]; slot 6: past 0.77 (`has_passed`) one with pitch [0.9, 1.1]; any slot: at the marks of its row of the sound table a sound from its row (id, volume) with pitch [0.9, 1.1] — `next_float_in` per sound, `play_packed` | **random**: one draw per sound, in order; the three fields (id 11 bits, volume 10 bits, pitch 11 bits) as the C packs them (O3) | the mark lists and the sound rows are ROM tables (`SlotData`, O14); the general sound follows the switch, so slots 4 and 6 play both (checked) |
| C-L3 | `80801AC4` update | w flag 20, alpha | not reported (flag 20 clear): `vertices_of(actor)` → centre and radius, the reply vector := centre, `REGISTER_SLOT` to the cursor's id with the slot: answered → flag 20 := 1; alpha < 100 → `set_alpha_and_stop_fade(100)`; state 4 and `is_stopped` → `play_animation(2)`; C-L2 | alpha band at 100 | **[D]** `vertices_of` is called without the actor (4a's K&R function, as 4a's plan notes) |
| C-L4 | `80801BA8` message | – | `ACTIVATED`: `set_model_keeping_animation(SLOT_MODELS[slot])`, pose the skeleton (`of_actor`, `evaluate`, `section_offset` of `model_of`, `build_bone_matrices_with_overrides`, `animation`), `play_animation(2)`; slot 5 when group 3 is locked, slot 7 when story replays are locked: alpha 100. `SLOT_HIGHLIGHTED`(s): C-L6(s = slot); for its own slot the row's camera node ≥ 0 → U6 `move_camera(node, Swing)`. `PRE_DRAW`(model) → C-L5. `SET_SLOT_SHOWN`: own slot → C-L7(shown). Answers 1 for these four, else 0 | – | the models and camera nodes per slot: ROM rows (`SLOT_MODELS`, O14) |
| C-L5 | `80801D74` `slot_pre_draw(model)` | w the marker's centre (three halfwords) and radius, `unk7C_12` := 1 | hold the model; with a controller and not yet drawn: `evaluate`; a skeleton: bone matrices (`section_offset`, `build_bone_matrices_with_overrides`, `animation`), `set_bone_matrices(bone_matrices_of(skeleton))`; alpha < 255 → `set_env_alpha(alpha)`; `set_render_mode(kind's top)`; `set_point_buffer(point_buffer_of(actor))`; not yet drawn: `center_and_radius(unchecked_section_offset(model))` scaled into the marker; the animated-texture slot → `set_anim_texture_slot`; release the hold; then by slot: files 0..2 `set_part_selector(slot + 1, shown ? 2 : 1)`; slot 5 `set_part_selector_mask(3, the pads that respond)` | the scaled centre to `i16` (O3, truncation); the radius to `u32` | **[D]** `section_offset` gets the model and the controller through registers: the porter reads the asm; `func_800AE080` is 4a's "not a call" (bone matrices of the skeleton, 4a `model_draw.md`); the marker fields: Q-62-7 |
| C-L6 | `80802070` `set_slot_highlight(on)` | r state | on and state ≠ 3 → `play_animation(3)`; off and state 3 → `play_animation(4)` | – | – |
| C-L7 | `808020CC` `set_slot_shown(shown)` | w flag 19 | changed: shown → `resume_fade_in` (subaddiefade ep4), else `start_fade_out` (ep5); store | – | the C's per-slot cases are all equal (one arm) |
| C-L8 | `8080218C` `send_slot_shown(slot, shown)` → U1, U7 | – | `SET_SLOT_SHOWN` to the slot objects' id, (slot, shown as 0/1) packed | the packing (two bytes of the argument) as C-L4 reads it | 6-0 §5.9: ep4 = `resume_fade_in`, ep5 = `start_fade_out` (live) |

## 3. State

No local block of its own (the C uses none). Actor: the slot field,
flags 19 and 20 ("shown", "reported"), alpha, state, `unk7C_12` ("drawn
once", Q-62-7). ROM: `SlotData { models, camera_nodes, sound_marks,
sounds }` (K6), the two mark lists for slots 4 and 6.

## 4. Types

`SlotData` and its rows (ROM, typed by the porter from the read ranges,
P2-07); no state type.

## 5. Functions

| F | Original | Rust item | C |
|---|---|---|---|
| F-L1 | ep2 | `slot_info` | C-L1 |
| F-L2 | `8080179C`, `80801AC4`, `80801BA8`, `80801D74` | `play_slot_sounds`, `slot_update`, `slot_on_message`, `slot_pre_draw` | C-L2–L5 |
| F-L3 | `80802070`, `808020CC`, `8080218C` | `set_slot_highlight`, `set_slot_shown`, `send_slot_shown` | C-L6–L8 |

## 6. The cut

One file; C-L5 (58 lines) gets `pose_skeleton` (shared with C-L4's
`ACTIVATED` arm: the same four calls; O7 checked) and
`store_marker_bounds`.

## 7. Idioms

- C-L4's message argument for `SET_SLOT_SHOWN` is read as two halves
  (slot, shown); one helper `slot_shown_argument` packs and unpacks.

## 8. Names

`SLOT_MODELS`, `SlotData`, `shown` (flag 19), `reported` (flag 20),
`set_slot_highlight`.

## 9. For the specification and the adapter

- C-L2 per slot with marks reached and not (random draws stubbed in
  order).
- C-L3 with the cursor answering and not; alpha 99, 100.
- C-L5 with and without controller, skeleton, alpha 255; slots 0..2 with
  shown both ways; slot 5 with pads 0..4 responding.
- Adapter: the marker's centre and radius fields.

## 10. Considered and rejected

- Computing the sound word from typed fields of bt_audio: the C builds
  the word from table bits; the port keeps the C's packing in one helper
  and hands `play_packed` the word (bt_audio's input).

## 11. Open questions

- **Q-62-7 (against 4a).** The pre-draw writes the marker's three
  halfwords at +0x1E..+0x22 and its word at +0x24 (the model's centre
  and radius) and tests the actor's bit `unk7C_12`. Options: (a) 4a's
  names if its marker and actor plans have them; (b) 6-2 names them
  (`model_centre`, `model_radius`, `drawn_once`) as placeholders
  replaced (L1). Recommendation (b) unless 4a's live code has names
  (the porter greps first); meanwhile (b).
  **Answered (2026-12-19):** (b) unless 4a's live code has names (the porter greps first).

## 12. Checks

- [x] 8 functions read, each once.
- [x] Random draws in order; O3 at C-L2 and C-L5.
- [x] [D] cases noted (C-L3, C-L5).
- [x] Declarations compiled.
- [x] C-L2's and C-L4's case ends checked against the C.
- Not checked: the sound rows' exact bit widths against bt_audio's
  `play_packed` documentation (porter).
