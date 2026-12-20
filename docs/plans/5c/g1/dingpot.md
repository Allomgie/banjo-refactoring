# Plan: `actors::npc::dingpot` (from `overlays/ch/dingpot.c`; decomp `dd255b2`)

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

Unit U8 of group 5c-1. Conventions, flag views, messages and demand:
`jamjars.md` §0.

## 1. Summary

Dingpot, the living cauldron: he bubbles (a pitched one-shot at listed
animation times), talks through the kit's form-dependent approach dialog,
and once flag 0x1AC is set he catches the player who stands on him in
the right form within reach, holds them, plays his launch animation,
refills seven egg and feather counters and throws the player out along
his facing.

Shape: one K2 module; the state number with constants; ROM time lists,
bubble notes, the dialog rules and texts, framing and sound rows as
`DingpotData` (K6); the loop-sound byte is 4a's field (+0x5F).

## 2. Contract

| Id | Original | Reads/writes | Calls | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C-D1 | `chdingpot_entrypoint_0` | – | – | – | the descriptor (ROM): update, 4a's alt update, standard draw, first update, constructor, message | – | – | `ActorInfo<W>` | – |
| C-D2 | `func_8080000C` (first update) | scale | 4a's scale setter (half the scale) | none | – | – | – | – | – |
| C-D3 | `func_80800040` (update) | state | 1: bubble (list A), C-D6 answers 0 → C-D7; 2: bubble (A); 3: bubble (list B), stopped → state 4; 4: at the first time a packed sound (`play_packed`), at the second: the point 400 along the yaw, `ControlMaskStack` pop (`func_800F4CC0`), `set_control_lock(main, 0)`, `throw_from(main, point, 1620, −4100)` (the `func_800F7844` form), `add_items` 9999 for items 0x40..0x44, 0x46, 0x47; stopped → state 1, `clear_activity_radius(actor, false)` (P2-25) | none | **[D]** the times, the yaw and the throw's floats travel as their bits in integer registers (the TU's prototypes say `int`): the callees read the floats | – | other states: nothing | – | – |
| C-D4 | `func_8080021C` (message) | – | 0x2E → `play_animation(1)`; 0x52 → `set_shot_scaled(row, scale)`; 0x0B → `set_input_frozen_of(main, false)`, reply 3 | none | answers 1 / 0 / 3 | – | – | – | – |
| C-D5 | `func_808002B4` (bubble) | 4a's loop-sound byte (+0x5F) | `first_passed(times)` → handle (none: acquire one, `_subaddieaudioquick_entrypoint_1`), `set_sound(handle, notes[random 0..1])`, position with the ROM row (`func_800C4350`), `play_source` | the random draw | – | – | – | – | the copied notes (a local) |
| C-D6 | `func_80800350` (talk) | – | `approach_by_form(actor, position, rules, texts, 5)` | none | **[D]** `int` without a return: the update reads the callee's reply in the register (Q-5c1-13 (a)) | – | – | `i32` | – |
| C-D7 | `func_80800388` (launch check) | state | flag 0x1AC; the player holding the marker (`player_holding`, plsu 3) is the main player and not none, has transformation in 0xB, within 100 (`distance_squared` < 10000): one-shot (row), `clear_activity_radius(actor, true)`, `play_animation(3)`, `set_control_lock(player, 2)`, `set_input_frozen_of(player, true)`, `main_enter_pod_with_node_camera(own marker, none, 2, 0x10)`, `ControlMaskStack` push 0x60 (`func_800F4CEC`), the audio queue's call (`func_800C9C04(0.5, 0x15, 22000)`) | none | – | – | – | – | the empty matching blocks |

## 3. State

State number; scale; 4a's loop-sound byte. Flag 0x1AC (read); items
0x40..0x47 but 0x45. Static: `DingpotData`.

## 4. Types

| Id | Rust | Notes |
|---|---|---|
| T-D1 | `dingpot::state` constants 1..4 | `IDLE`, `TALKING`, `CATCHING`, `LAUNCHING` (provisional) |
| T-D2 | `DingpotData { idle_times: Vec<f32>, catch_times: Vec<f32>, notes: [i16; 2], sound_row: SoundScriptRef, catch_sound: SoundScriptRef, framing: [f32; 4], dialog_rules: ApproachRules, dialog_texts: Vec<FormDialog> }` | ROM; the time lists without their end mark |

## 5. Functions

| Id | Original(s) | Rust item | Kind | Contract row | fixed/preferred |
|---|---|---|---|---|---|
| F-D1 | `chdingpot_entrypoint_0` | `dingpot_entry`, `dingpot_info` | K2 | C-D1 | fixed |
| F-D2 | `func_8080000C`, `func_80800040`, `func_8080021C` | `first_update`, `update`, `on_message` (hooks) | ported | C-D2 to C-D4 | fixed |
| F-D3 | `func_808002B4`, `func_80800350`, `func_80800388` | private `bubble`, `talk`, `try_launch` | ported | C-D5 to C-D7 | preferred |

7 functions.

## 6. The cut

One module `npc::dingpot`; no caller outside its TU.

## 7. Idioms

- The update's `match` keeps state 1's early return (C-D6 then C-D7).
- The seven `add_items` calls stay seven calls in the C's order.

## 8. Names

`LAUNCH_UNLOCKED` (0x1AC), `CATCH_FORMS` (0xB), `CATCH_REACH_SQUARED`
(10000), `REFILL` (9999), the item ids by 5a-5's names, the dialog count
5 as the length of the texts.

## 9. Spec & adapter

Equivalence on the state, scale, the loop-sound byte, the items, the
player's locks and the calls in order. Adapter: none beyond the ROM rows
(the float literals are values in the port).

## 10. Considered and rejected

- A loop over a refill item list: rejected for now (seven calls with
  literals; a list is a porter's choice with the same order, preferred).

## 11. Open questions

None new. `_subaddieDll_entrypoint_4` is `clear_activity_radius(actor,
clear)`, the one name P2-25 settles (Q-5a4-10's; U1 calls it too); Q-5c1-23
is unused.

- **Q-5c1-23** (listed as unused in `jamjars.md` §0.6).
  **Settled (2026-12-12, P3-01):** not a question; the id is unused.

## 12. Checks

- Each state; state 4 at both times and at the end.
- C-D7 per condition (flag, holder, form, the reach at 100 exactly).
- C-D5 with and without a handle; both notes.
- C-D4's three messages and another.
