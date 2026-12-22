# Plan: world::environments::cloud_cuckooland::{lake, rainbow} (from ch/fantasy/lakebits.c, ch/rainbow.c, decomp FORK)

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

> **Plan check 5d-1 (2026-12-22):** §2 compared with the C and with main;
> rows C1, C2, C4, C5, C8, C11 to C20 corrected where they misread a
> callee, a caller or an order. §2 and §5 name the originals in full.
> Main's item and the reach (rule 19a) of every callee: `tannoy.md` §0.4;
> where a row's word differs, §0.4 wins. The bundles are the narrow
> `LakeServices` and `RainbowServices`. Q-PC5d1-1 is
> answered in §11 (D-W5-101). Record:
> `claude-workspace/wave5/coord/plancheck/PC_5d-1.md`.

Group sections: `tannoy.md` §0, §11.

## 1. Summary

**Lake** (0x415, flag 0x327): the lake whose plug (the **stopper**,
0x414) the player breaks with an attack; the water then drains in
stages (a mesh effect and a vertex kernel that lifts the water by the
lake's height offset), the player is moved along, a cutscene (0x112)
ends it; flag 0x9FC records the broken stopper. **Rainbow** (0x40E,
flag 0x1E1): Mumbo's rain dance from pad 12 starts rain, a camera
sequence, fades in a six-segment rainbow with bursts and sparkles
around its partner (the pad, 0x2B0), then stops the rain. Two modules;
two vertex kernels (`MeshKernel::YellowAtHeight` of the lake,
`MeshKernel::FadeAlphaAlongX` of the rainbow; group §0.2).

## 2. Contract (ids C…)

| Id | Original (callers) | Reads / writes | Calls (in order) | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `chfantasylakebits_entrypoint_0` kernel | vertices' colour and y | red and green full, blue 0; y + the lake's local word 3 (`MeshKernel::YellowAtHeight(i32)`) | none (integer add) | – | y stored as `i16` | offsets 0, −3200 | – | – |
| C2 | `func_8080007C_chfantasylakebits` lake update | state, timer, local words 4..7, `target_yaw` (scale), position | UNPLUGGED: no cutscene running → pod node shot 0x23 (the start of the drain); UNPLUGGED and DRAINING: the timer to 12 (`count_up_to_limit`), C3 with the remap of the timer to 0..−3200, `update_loop_sound`, DRAINING also particles below 6; EMPTYING: particles, word 7 `step_timer_or_expire`, the **position** by `lerp` between two ROM points, the scale by remap into `target_yaw`, `update_loop_sound`, `set_loop_pitch`, `move_to` the player to words 4..6; no state change here (EMPTY comes from C5) | **the height's conversions** (`s16` of the remap, in UNPLUGGED and in DRAINING) | – | none | timer at the remap's ends; word 7 at 0 | – | – |
| C3 | `func_80800300_chfantasylakebits` set height (C2) | – | `map_layer_mesh_groups(1)`, `find_map_wibble(1)` present → `set_wibble_height_offset(height)` | none | – | none | 0..−3200 | – | – |
| C4 | `func_80800344_chfantasylakebits` set state (C2, C5) | state, timer, local words 3..7, `target_yaw`, flags 0x327, 0x9FC, model, visible | FULL: `set_map_part(1, 1)`, word 3 := 0, `create_mesh_effect_as` 0x654 on layer 1, `run_mesh_kernel(groups, 1, …)` with C1 over it, on map 0x13A also 0x59B on layer 0; invisible, inactive; UNPLUGGED: `request_rejoin`, active, timer 0, `leave_cube_grid`, scale 1, `set_model(0x8DE)`; DRAINING: `set_draw_layer(2)`, the drain point := the player with `floor_height` as y; EMPTYING: `set_map_part(1, 0)`, visible, word 7 := 5, `stop_loop_sound`; EMPTY: `set_map_part(1, 0)`, word 3 := −3200, the kernel C1, 0x654, set 0x327, clear 0x9FC, invisible, `stop_loop_sound`, `mark_for_deletion`; last `start_animation(state)` | none | – | none | states 1..5; maps 0x13A and other | – | – |
| C5 | `func_80800570_chfantasylakebits` lake message | state, pod | `SHOT_END` 0x23 → release pod, EMPTY, `start_cutscene(0x112, 0x36)`, 4; other `SHOT_END` 3; `POD_SHOT_STEP` (0x0C, the lake's module constant (P), P1-03; not 5a-2's `DEFER_QUERY`) → UNPLUGGED → DRAINING, DRAINING → EMPTYING, 3; `START_DRAINING` → UNPLUGGED; `PRE_DRAW` → visible only: `standard_pre_draw`, the yaw towards the current view, `set_extra_scale`; 1; `ACTIVATED` → flag 0x327 → EMPTY else FULL | none | – | none | – | – | – |
| C6 | `chfantasylakebits_entrypoint_1` | – | lake descriptor | – | – | – | – | – | – |
| C7 | `func_808006F4_chfantasylakebits` stopper first update | the marker | 0x327 or 0x9FC set → `mark_marker_for_deletion`; else nothing | none | – | none | the flags' cases | – | [D] K&R `int` without a value |
| C8 | `func_8080073C_chfantasylakebits` stopper message | flag 0x9FC | `SHOT` with `main_player_attack_on` 20 → `spawn_air_bubbles` with `set_velocity_box` and ten more, two ROM scripts, `play_sound_script`, `START_DRAINING` to 0x415, `explode_skeleton_at`, set 0x9FC, 1; another attack 0; `PRE_DRAW` → `standard_pre_draw`, part selectors 1 and 2; `SKELETON_EXPLODED` (0x0F, 4d L5's; P1-03: the reply's pointer, `MessageReplies::pointer`, names the exploder; not 5a-2's grille `REMOVE`) → `set_skeleton_section` twice, `set_skeleton_sound_set` on it, `mark_marker_for_deletion`, 1 | none | – | none | attack 20 and others | – | – |
| C9 | `chfantasylakebits_entrypoint_2` | – | stopper descriptor | – | – | – | – | – | – |
| C10 | `func_80800000_chrainbow` first update | state | flag 0x1E1 → SHOWN else HIDDEN | none | – | none | – | – | [D] returns `int` without a value |
| C11 | `func_8080003C_chrainbow` update | state, timer, local word 7 (alpha level), lifecycle bit 20, block 0 | per state the timer thresholds (`count_up_to_limit`) → C12 to the next; HIDDEN with mesh groups → inactive; SPELL_CAST waits for flag 0x9DE; RAINING: level up; ASKED_SELF: level down, → SHOWN; states 7, 9, 10 and 11 do nothing; SHOWN: once (bit 20) the kernel C17; then in **every** state C16, and with mesh groups the kernel C17 | none | – | none | timer at each threshold ± ulp | – | – |
| C12 | `func_80800270_chrainbow` set state (C10, C11, C18, C19) | flags 0x9DF, 0x9DE, 0x580, 0x1E1, block 0, pod | HIDDEN: inactive, invisible, timer and level 0; SPELL_CAST: C13, clear 0x9DF; PAD_FREED: `MUMBO_PAD_FREE` (pad 12) to 0x2B0, pod shot 9, timer 0; RAINING: `ensure_rain`, `start_rain`, `glowbo::queue_reward`, set 0x580; SHOT_STARTING: visible, level 1, pod shot 12, `leave_cube_grid`; ASKED_SELF: timer 18.5, pod shot 90; SHOWN: `stop_rain`, clear 0x9DE, set 0x9DF and 0x1E1, the block freed (`resize_local_data` to 0), `leave_cube_grid`, `set_prop_flag`, timer 20.5, level 0, inactive; last `start_animation` | none | – | none | the listed states | – | – |
| C13 | `func_80800440_chrainbow` make segments (C12) | block 0 (made, 0xC0 bytes) | six segments: active, offset zero, timer 0, base along the arc from the rotation and the model's size | none | – | none | – | – | – |
| C14 | `func_808005E0_chrainbow` burst at (C15, C16) | – | particles at a segment's point (ROM script) | none | – | none | segments 0..5 | – | – |
| C15 | `func_8080063C_chrainbow` bursts (C16) | block 0 | per active segment `count` bursts (C14), each at its own **random** point within `spread` and the scaled model | none | – | none | – | – | – |
| C16 | `func_80800838_chrainbow` sparkles (C11, every frame) | – | PAD_FREED to state 6: the six segments placed on a ring about the partner, turning and rising with the timer, one C14 each; SHOT_STARTING: C15; no random of its own | none | – | none | partner present [A] | – | – |
| C17 | `chrainbow_entrypoint_0` kernel | vertices' alpha | alpha kept below the fade's start, faded to 0 between start and end, 0 beyond (`MeshKernel::FadeAlphaAlongX(start, end)`, by the source vertex's x); the two ends from the actor's **timer** (not the level), computed before the run | **the alpha's conversion** (`u32`) | – | none | x at the fade's ends; the timer at 13.5, 14, 18, 18.5 | – | – |
| C18 | `func_80800CD4_chrainbow` ask spell target (C19) | – | `actors_of_id(0x480, 3)`, from the last to the first `send_to_marker(MUMBO_SPELL)`; the first that answers → C12(ASKED_CLOUD 11), none → C12(ASKED_SELF 12) | none | – | none | reply yes / no | 0x480 as stub objects | – |
| C19 | `func_80800D88_chrainbow` message | state, partner | `SHOT_END`: `main_release_pod`; 9 → 0x1E1 set C18 else C12(SHOT_STARTING); 12 → C18; always 4; `MUMBO_SPELL` 12 → **C12(SPELL_CAST)**, `reset_activity_radius(true)`, active, 1, another argument 0; `SPELL_DONE` → **C18**, 1; `ACTIVATED` → partner := the first 0x2B0, 1; other 0 | none | – | none | – | – | – |
| C20 | `func_80800EB4_chrainbow` draw | local word 7 | `set_standard_draw`; not HIDDEN or SHOWN → a **full-screen** tint `tint_active_scissor(alpha, ROM colour)`, alpha := `scalar::lerp` of the level to 0..100 | **the alpha's conversion** (`s32`) | – | none | level 0, 1 | – | – |
| C21 | `chrainbow_entrypoint_1` | – | descriptor | – | – | – | – | – | – |

Exceptions: none of O6, O7.

## 3. State

| Original | What | Rust |
|---|---|---|
| lake local words 3..7 | height offset (integer), drain point, countdown | T1 `LakeLocal` |
| lake `target_yaw` | the drain's scale | the neutral view |
| rainbow block 0 (0xC0, made / freed by the code) | six segments | T3/T4 `RainbowSegment`, `RainbowBlock` |
| rainbow local word 7 | alpha level | T5 `RainbowLocal` |
| rainbow `partner`, lifecycle bit 20 | the pad; the kernel's first run | 5-0 `partner` (Q-5-5), `kind_latch` |
| initialised data | scripts, sounds, points | `LakeData`, `RainbowData` |

## 4. Types

Compiled in `cloud_cuckooland/{lake,rainbow}.rs`: `LakeLocal`
(`height_offset: i32` in word 3), `LakeData`, `lake_state {FULL 1,
UNPLUGGED 2, DRAINING 3, EMPTYING 4, EMPTY 5}`; `RainbowSegment {active:
bool [O1], timer, offset: Vec3, base: Vec3}`, `RainbowBlock {segments:
[_; 6]}`, `RainbowLocal`, `RainbowData`, `rainbow_state` (twelve states;
names preferred).

- The rainbow's two C views of a segment agree (offset at byte 8 in
  both; checked).
- `RainbowBlock` is made by C13 with its size and freed by C12 (size 0):
  main's `Actor::resize_local_data(slot, size)`, R-object.

## 5. Functions

| Id | Original | Rust item | Kind | Contract | fixed/preferred |
|---|---|---|---|---|---|
| F1 | `chfantasylakebits_entrypoint_0` | `fn lake_water_kernel(height_offset: i32) -> MeshKernel`: `MeshKernel::YellowAtHeight(height_offset)`; the alias stays here | private | C1 | preferred |
| F2 | `func_8080007C_chfantasylakebits` | `lake_update` | hook | C2 | fixed |
| F3 | `func_80800300_chfantasylakebits` | `fn set_height(world, actor, height: i16)` | private | C3 | preferred |
| F4 | `func_80800344_chfantasylakebits` | `fn enter_state(world, actor, state)` | private | C4 | fixed |
| F5 | `func_80800570_chfantasylakebits` | `lake_on_message` | message hook | C5 | fixed |
| F6 | `chfantasylakebits_entrypoint_1` | `lake_entry` / `_info` | pub | C6 | fixed |
| F7 | `func_808006F4_chfantasylakebits` | `stopper_first_update` | hook | C7 | fixed |
| F8 | `func_8080073C_chfantasylakebits` | `stopper_on_message` | message hook | C8 | fixed |
| F9 | `chfantasylakebits_entrypoint_2` | `stopper_entry` / `_info` | pub | C9 | fixed |
| F10 | `func_80800000_chrainbow` | `rainbow_first_update` | hook | C10 | fixed |
| F11 | `func_8080003C_chrainbow` | `rainbow_update` | hook | C11 | fixed |
| F12 | `func_80800270_chrainbow` | `fn enter_state(world, actor, state)` | private | C12 | fixed |
| F13 | `func_80800440_chrainbow` | `fn make_segments(world, actor)` | private | C13 | preferred |
| F14 | `func_808005E0_chrainbow` | `fn burst_at(world, position: &Vec3, segment: usize)` | private | C14 | preferred |
| F15 | `func_8080063C_chrainbow` | `fn bursts(world, actor, spread: f32, count: i32)` | private | C15 | preferred |
| F16 | `func_80800838_chrainbow` | `fn sparkles(world, actor)` | private | C16 | preferred |
| F17 | `chrainbow_entrypoint_0` | `fn fade_kernel(timer: f32) -> MeshKernel`: `MeshKernel::FadeAlphaAlongX(start, end)`; the alias stays here | private | C17 | preferred |
| F18 | `func_80800CD4_chrainbow` | `fn ask_spell_target(world, actor)` | private | C18 | preferred |
| F19 | `func_80800D88_chrainbow` | `rainbow_on_message` | message hook | C19 | fixed |
| F20 | `func_80800EB4_chrainbow` | `rainbow_draw` | draw hook | C20 | fixed |
| F21 | `chrainbow_entrypoint_1` | `rainbow_entry` / `_info` | pub | C21 | fixed |

21 functions. Services: `LakeServices`, `RainbowServices` (`tannoy.md`
§0.4); the exploder, the glowbo reward and the bubbles are on main and
called directly.

## 6. The cut

Two files under `world::environments::cloud_cuckooland` (a new
directory module). No function above about 70 lines; the arms stay
inline.

## 7. Idioms

- C2: the two `s16` conversions of the remap are stop points each
  (the same expression in two arms: one private `fn height_at(timer)
  -> i16` keeps the conversion in one place, O7: same order).
- C12/C13: the block made and freed by state (R-object).

## 8. Names

N1 `stopper` (the plug); N2 `drain_point`, `height_offset`; N3 `segment`,
`arc`; N4 `ask_spell_target` (the 0x480 query).

## 9. For the specification and the adapter

- C2: timer at the remap's ends; word 7 at 0.
- C5: `SHOT_END` 0x23 and another; `POD_SHOT_STEP` in each state.
- C8: attack 20 and 19.
- C18: the reply yes / no.
- Random: C15.

## 10. Considered and rejected

- **One `enter_state` helper across the lake and the rainbow**: two TUs,
  different states (copies that differ).
- **`height_offset: f32`**: the C stores and the kernel reads an integer.

## 11. Open questions

Uses Q-5d1-2 (`POD_SHOT_STEP`, was `DEFER_QUERY`; `START_DRAINING`),
answered in `tannoy.md` §11 (P1-03).

- **Q-PC5d1-1 (plan check).** The form and names of the lake's and the
  rainbow's vertex kernels (C1, C4, C11, C17).
  **Answered (provisional, D-W5-101, 2026-12-22):** core
  `MeshKernel::YellowAtHeight(i32)` and `MeshKernel::FadeAlphaAlongX(f32,
  f32)`, added by this unit; the values are computed by the caller before
  the run, the aliases stay on F1 and F17.

## 12. Checks

- [x] 21 functions, each once; stop points (C2, C17, C20) filled.
- [x] Declarations compile.
- [ ] Not checked: whether `lakebits` (the `fantasy` overlay) loads in
      Cloud Cuckooland only (the mapping's assignment; kept).
