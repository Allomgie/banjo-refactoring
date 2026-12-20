# Plan: `world::environments::glitter_gulch_mine::{power_hut_lights, prop_lights}` (from `ch/mine/light.c`, `ch/mine/lightswitch.c`, `ch/mine/proplight.c`; decomp `dd255b2`)

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

Group 5d-4; conventions in `jiggywiggy_temple.md` §0.

## 1. Summary

- **Power hut lights** (0x303): the nine lights of the GGM power hut's
  basement and its mesh part 0x1AA follow the switch flag 0x9E0: turning
  on (state 2) the brightness rises by 0.025 every fourth frame with a
  flicker and crackles, turning off (4) it falls by 0.02; two lights a
  frame get their base colour × brightness. In cutscene 0x15 the pod
  shows the lights.
- **Light switch** (0x302): a switch on 0x9E0 (N-2: it does more than
  N-3's form): pressed or released, the first time plays cutscene 0x15
  in map 0xCF (released also sets 0x673).
- **Prop lights** (0x24C): a lamp actor replaces the nearest static
  prop: takes its position, rotation, model and scale; drawn by the
  map's light layer (normal, nothing, or two glow models).

## 2. Contract (ids C)

| Id | Original | Reads / writes | Calls, in order | Stops, raw | Domain | Adapter |
|---|---|---|---|---|---|---|
| C1 | `chminelight_entrypoint_0` (F1) | – | – | – | – | descriptor: update F3, alternative `follow_path`, draw `func_8010A730`, on remove F4, first update F5, message F2 |
| C2 | `80800000` (F2) | latch | `ACTIVATED`: part := `mesh_effect(0x1AA)`; some → `create_mesh_effect_as(layer 0 and 1 when present, 0x69, 0x1AA, 1)`, `set_mesh_fade(part, brightness ×4)`; `cutscene_runs(0x15)` → pod shot 0 (0x9E0) or 2, flags 0x6910; latch on. Others 0 | – | – | – |
| C3 | `8080011C` (F3, update) | state (raw), brightness, target_yaw, `kind_value`, local 0..2 | TURNING_ON 2: ≤ 0.975 → `frame_parity(3)` → += 0.025; else state := ON (raw write, no animation). TURNING_OFF 4: ≥ 0.02 → −= 0.02 (parity); else OFF (raw). Brightness ≠ target_yaw → s := brightness; s < 0.9 and `random() < 0.8` → s × `random_in(0.25, 0.5)`; local 0..2 := `light_position(light[kind_value])`; on 2: `random < 0.3` → crackle one-shot; else `random < 0.15` → the other; twice: colour := base[kind_value] × s → `set_light_color`; cursor 8 → 0 and target_yaw := brightness, else + 1. Last the part's fade as C2 | **Stop**: the colour conversions (float → `i32`) | states 1..4; the cursor's wrap | – |
| C4 | `808004CC` (F4) | – | nothing | – | – | – |
| C5 | `808004D4` (F5) | block 0, state (raw), target_yaw, brightness | block 0 := the nine lights' colours (`light_color_or_black`); 0x9E0 set and state ≠ 3 → state 2 (raw: byte +0x72 bits 7..2), target_yaw −1, brightness := 0x15 runs ? 0 : 1; clear and state ≠ 1 → state 4, −1, brightness := 0x15 runs ? 1 : 0; F3 | – | – | – |
| C6 | `chminelightswitch_entrypoint_0` (F6) | – | – | – | – | descriptor: update `switch::update`, first update F8, message F7 |
| C7 | `80800000` (F7) | – | `SWITCH_PRESSED`: 0x673 clear → `start_cutscene(0xCF, 0x15)`; `SWITCH_RELEASED`: 0x673 clear → set it, `start_cutscene(0xCF, 0x15)`; reply 1; else `switch::on_message` | – | – | – |
| C8 | `80800094` (F8) | – | `switch::bind_flag(0x9E0)` | – | – | – |
| C9 | `chmineproplight_entrypoint_0` (F9) | – | – | – | – | descriptor: update F12, alternative `follow_path`, draw F11, first update F10 |
| C10 | `8080000C` (F10) | position, rotation, scale; the prop's +8 bits 5, 4 | prop := `nearest_static_prop(…, 2, 500)` [`_gccubesearch_entrypoint_16`]; found → bit 5 := 1, bit 4 := 0 (the prop's flags: replaced, not drawn); position := the prop's; yaw, pitch := bytes 2, 3 × 2 through `normalize_degrees`; `set_model(prop_model(prop) & 0xFFFF)`; scale := byte 10 × 0.01; `sync_marker_rotation`; `func_80108944(actor, actor)` (4a, as named there); `set_target_classes(actor, 5)`. None → `mark_for_deletion` | – | found or not | – |
| C11 | `80800168` (F11, draw) | – | `light_layer()`: 0 → `standard_draw`; 2 → glow models 0x695 and 0x696 (`set_render_mode`, `draw`, `set_env_alpha(model_alpha(0x696) & 0xFF)`); 1 → nothing | – | layers 0..2 | – |
| C12 | `80800228` (F12) | – | nothing | – | – | – |

Exceptions: O9 at C3. None of O6, O7.

## 3. State

| Original | Class | Becomes |
|---|---|---|
| local words 0..2 (the last light's position, written only), word 6 (brightness) | game state | T1 `LightLocal` |
| target_yaw (+0x54): the brightness last applied (−1 forces) | game state | O3 view `applied_brightness` |
| `kind_value`: the light cursor 0..8 | game state | neutral view |
| data block 0 (27 bytes): the base colours | game state (read from the lights at first update) | T2 `BaseColours` in slot 0 |
| the nine light ids, sounds | ROM | `PowerHutLightsData` |
| the static prop's flag bits | game state (4b's props) | 4b's prop accessors (`set_replaced`, `set_drawn`, R-up) |

## 4. Types (ids T)

`glitter_gulch_mine.rs`: T1 `LightLocal`, T2 `BaseColours([[u8; 3]; 9])`,
`state::{OFF 1, TURNING_ON 2, ON 3, TURNING_OFF 4}`.

## 5. Functions (ids F)

F1–F5 `light_info`, `light_on_message`, `light_update`,
`light_on_remove`, `light_first_update`; F6–F8 `switch_info`,
`switch_on_message`, `switch_first_update`; F9–F12 `prop_light_info`,
`first_update`, `draw`, `update`. 12, all ported.

## 6. The cut

Two modules as the mapping; the switch beside its lights.

## 7. Idioms

The raw state writes (C3, C5) through `set_state_number` (Q-5d4-5).

## 8. Names (ids N)

Flags 0x9E0 (`POWER_HUT_LIGHTS_ON`, p), 0x673; cutscene 0x15 in map 0xCF;
mesh 0x1AA; models 0x695, 0x696; actors 0x24C, 0x302, 0x303.

## 9. For the specification and the adapter

The random draws in C3's order; the two lights per frame.

## 10. Considered and rejected

- The light switch as an N-3 member: its press plays a cutscene once
  under a flag and its release does too (N-2).

## 11. Open questions

- **Q-5d4-5** (stage F, joins Q-5c4-3): the power hut light writes its
  state number without an animation in two forms (the 6-bit field,
  and byte +0x72's bits 7..2). Recommendation: both through
  `set_state_number` (one accessor; the byte write is the same field).
  **Answered (2026-12-12, P1-19):** as recommended: both through
  `set_state_number`, the setter P1-17 lists (wave-4 change: work item
  W-3).

## 12. Checks

`cargo check` clean. Not checked: `func_80108944`'s name in 4a's final
F list (cited by address).
