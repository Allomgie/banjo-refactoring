# Plan: `world::environments::glitter_gulch_mine::{power_hut_lights, prop_lights}` (from `ch/mine/light.c`, `ch/mine/lightswitch.c`, `ch/mine/proplight.c`; decomp `dd255b2`)

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

Group 5d-4; conventions in `jiggywiggy_temple.md` §0.

> **Plan check 5d-4 (2026-12-23):** tool 12 = plan 12, names in full; the
> callees are main's items (`jiggywiggy_temple.md` §0.5 has the group's map
> and the reach of each); rows C2, C3, C10, C11 corrected against the C.
> Record: `PC_5d-4.md`.

## 1. Summary

- **Power hut lights** (0x303): the nine lights of the GGM power hut's
  basement and its mesh part 0x1AA follow the switch flag 0x9E0: turning
  on (state 2) the brightness rises by 0.025 in three of every four frames
  with a flicker and crackles, turning off (4) it falls by 0.02; two lights a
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
| C1 | `chminelight_entrypoint_0` (F1) | – | – | – | – | descriptor: update F3, alternative `follow_path`, draw `draw::draw_nothing` [`func_8010A730`], on remove F4, first update F5, message F2 |
| C2 | `func_80800000_chminelight` (F2) | latch | `ACTIVATED`: part := `find_map_controller(0x1AA)`, looked up **before** the effects are made; some → `create_mesh_effect_as(groups, 0x69, 0x1AA, host 1)` for `map_layer_mesh_groups` 0 and 1, each when present, then `ControllerEffect::start_fade(brightness ×4, the same, 0.0, scale_colors true)` [`func_800EDDDC`]. `cutscene_runs(0x15)` → pod shot 0 (0x9E0) or 2, flags 0x6910, and only then the latch on. Reply 1. Others 0 | – | – | – |
| C3 | `func_8080011C_chminelight` (F3, update) | state (raw), brightness, target_yaw, `kind_value`, local 0..2 | TURNING_ON 2: ≤ 0.975 → `frame_masked(3)` ≠ 0 (three of every four frames) → += 0.025; else state := ON (raw write, no animation). TURNING_OFF 4: ≥ 0.02 → −= 0.02 (same test); else OFF (raw). Brightness ≠ target_yaw → s := brightness; s < 0.9 and `next_unit() < 0.8` → s × `next_float_in(0.25, 0.5)`, local 0..2 := `light_position(light[kind_value])`, then in state 2 `next_unit() < 0.3` → crackle one-shot, in any other state `next_unit() < 0.15` → the other; twice: colour := base[kind_value] × s → `set_light_colour`; cursor ≥ 8 → 0 and target_yaw := brightness, else + 1. Last the part's `start_fade` as C2 | **Stop**: the colour conversions (float → `i32`) | states 1..4; the cursor's wrap | – |
| C4 | `func_808004CC_chminelight` (F4) | – | nothing | – | – | – |
| C5 | `func_808004D4_chminelight` (F5) | block 0, state (raw), target_yaw, brightness | block 0 := the nine lights' colours (`LightServices::light_colour`); 0x9E0 set and state ≠ 3 → state 2 (raw: byte +0x72 bits 7..2), target_yaw −1, brightness := 0x15 runs ? 0 : 1; clear and state ≠ 1 → state 4, −1, brightness := 0x15 runs ? 1 : 0; F3 | – | – | – |
| C6 | `chminelightswitch_entrypoint_0` (F6) | – | – | – | – | descriptor: update `switch::update`, first update F8, message F7 |
| C7 | `func_80800000_chminelightswitch` (F7) | – | `SWITCH_PRESSED`: 0x673 clear → `start_cutscene(0xCF, 0x15)`; `SWITCH_RELEASED`: 0x673 clear → set it, `start_cutscene(0xCF, 0x15)`; reply 1; else `switch::on_message` | – | – | – |
| C8 | `func_80800094_chminelightswitch` (F8) | – | `switch::bind_flag(0x9E0)` | – | – | – |
| C9 | `chmineproplight_entrypoint_0` (F9) | – | – | – | – | descriptor: update F12, alternative `follow_path`, draw F11, first update F10 |
| C10 | `func_8080000C_chmineproplight` (F10) | position, rotation, scale; the prop's +8 bits 5, 4 | prop := `nearest_prop(whole position, SearchKind(2), 500)` [`_gccubesearch_entrypoint_16`]; found → `CubePropFlags::set_replaced(true)` (bit 5), `set_enabled(false)` (bit 4); position := the prop's; yaw, pitch := bytes 2, 3 × 2 through `normalize_degrees`; `set_model(prop_model(prop) & 0xFFFF, animation 0)`; scale := byte 10 × 0.01; `sync_marker_rotation`; `spawn::copy_lighting_options(actor, actor)` [`func_80108944`]; `set_target_classes(actor, 5)` [`func_8010A828`]. None → `mark_for_deletion` | – | found or not | – |
| C11 | `func_80800168_chmineproplight` (F11, draw) | – | `current_draw_layer()`: 0 → `set_standard_draw`; 2 → twice `set_render_mode(1)` and `draw_model`: with `cached_asset(0x695)`, then `set_anim_texture_slot(texture_slot_of(0x696) & 0xFF)` [`func_800DF7E8`; not an env alpha], then with `cached_asset(0x696)`; any other layer → nothing | – | layers 0..2 | – |
| C12 | `func_80800228_chmineproplight` (F12) | – | nothing | – | – | – |

Exceptions: O9 at C3. None of O6, O7.

## 3. State

| Original | Class | Becomes |
|---|---|---|
| local words 0..2 (the last light's position, written only), word 6 (brightness) | game state | T1 `LightLocal` |
| target_yaw (+0x54): the brightness last applied (−1 forces) | game state | O3 view `applied_brightness` |
| `kind_value`: the light cursor 0..8 | game state | neutral view |
| data block 0 (27 bytes): the base colours | game state (read from the lights at first update) | T2 `BaseColours` in slot 0 |
| the nine light ids, sounds | ROM | `PowerHutLightsData` |
| the static prop's flag bits | game state (4b's props) | `CubePropFlags::{set_replaced, set_enabled}` (main) |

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

The raw state writes (C3, C5) through main's `TerritoryFlags::set_kind_state`
(Q-5d4-5; the answer's `set_state_number`).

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

`cargo check` clean. `func_80108944` is main's
`spawn::copy_lighting_options` (plan check 5d-4).
