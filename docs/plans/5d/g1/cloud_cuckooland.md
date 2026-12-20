# Plan: world::environments::cloud_cuckooland::{lake, rainbow} (from ch/fantasy/lakebits.c, ch/rainbow.c, decomp FORK)

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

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
kernels `LeafKernel::SetYellowOffsetY` (lake) and `FadeAlongX`
(rainbow), group §0.2.

## 2. Contract (ids C…)

| Id | Original (callers) | Reads / writes | Calls (in order) | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `chfantasylakebits_entrypoint_0` kernel | vertices' colour and y | yellow colour; y + the lake's local word 3 | none (int to float) | – | none | offsets 0, −3200 | – | – |
| C2 | `8080007C` lake update | state, timer, local words 3..7, `target_yaw` (scale), model scale | UNPLUGGED / DRAINING: C3 with the remap of the timer to 0..−3200; EMPTYING: word 7 countdown, scale lerp into `target_yaw`, `move_to` the player toward words 4..6, the height; done → C4(EMPTY) | **the height's conversions** (`s16` of the remap, in each of the three states) | – | none | timer at the remap's ends; word 7 at 0 | – | – |
| C3 | `80800300` set height (C2) | local word 3 | height → word 3 (an integer) | none | – | none | 0..−3200 | – | – |
| C4 | `80800344` set state (C2, C5) | state, timer, flags 0x327, 0x9FC, model | per state: mesh effects (0x654; 0x59B on map 0x13A), the kernel (`run_leaf_kernel(SetYellowOffsetY)`), flags, `hold_for_cutscene`, `set_model(0x8DE)` at EMPTY; `start_animation` | none | – | none | states 1..5; maps 0x13A and other | – | – |
| C5 | `80800570` lake message | state, pod | `SHOT_END` 0x23 → release pod, EMPTY, `start_cutscene(0x112, 0x36)`, 4; other `SHOT_END` 3; `POD_SHOT_STEP` (0x0C, the lake's module constant (P), P1-03; not 5a-2's `DEFER_QUERY`) → UNPLUGGED → DRAINING, DRAINING → EMPTYING, 3; `START_DRAINING` → UNPLUGGED; `PRE_DRAW` → pre-draw, the viewer's yaw, model scale; `ACTIVATED` → flag 0x327 → EMPTY else FULL | none | – | none | – | – | – |
| C6 | `chfantasylakebits_entrypoint_1` | – | lake descriptor | – | – | – | – | – | – |
| C7 | `808006F4` stopper first update | the marker | 0x327 or 0x9FC set → `mark_marker_for_deletion`; else nothing | none | – | none | the flags' cases | – | [D] K&R `int` without a value |
| C8 | `8080073C` stopper message | flag 0x9FC | `SHOT` with attack 20 → `air_bubbles`, particles, sound, `START_DRAINING` to 0x415, explode, set 0x9FC; `PRE_DRAW` → model parts; `SKELETON_EXPLODED` (0x0F, 4d L5's; P1-03: the reply names the exploder, not 5a-2's grille `REMOVE`) → exploder settings, `mark_marker_for_deletion` | none | – | none | attack 20 and others | – | – |
| C9 | `chfantasylakebits_entrypoint_2` | – | stopper descriptor | – | – | – | – | – | – |
| C10 | `80800000_chrainbow` first update | state | flag 0x1E1 → SHOWN else HIDDEN | none | – | none | – | – | [D] returns `int` without a value |
| C11 | `8080003C` update | state, timer, local word 7 (alpha level), block 0 | per state the timer thresholds → C12 to the next; the arc states: alpha level up, C15, C16; SHOWN: the kernel on the frame flag (`run_leaf_kernel(FadeAlongX)`) | none | – | none | timer at each threshold ± ulp | – | – |
| C12 | `80800270` set state (C11, C17, C18) | flags 0x9DF, 0x9DE, 0x580, 0x1E1, block 0, pod | SPELL_CAST: clear 0x9DF; PAD_FREED: `MUMBO_PAD_FREE` (pad 12) to 0x2B0, pod shot; RAINING: `start_rain`, `queue_glowbo_reward`, set 0x580; SHOT_STARTING / ASKED_SELF: pod shots, C13 / block freed; SHOWN: `stop_rain`, clear 0x9DE, set 0x9DF and 0x1E1; `start_animation` | none | – | none | the listed states | – | – |
| C13 | `80800440` make segments (C12) | block 0 (made, 0xC0 bytes) | six segments: active, offset zero, timer 0, base along the arc from the rotation and the model's size | none | – | none | – | – | – |
| C14 | `808005E0` burst at (C15) | – | particles at a segment's point (ROM script) | none | – | none | segments 0..5 | – | – |
| C15 | `8080063C` bursts (C11) | block 0 | per active segment: **random** points within `spread`, `count` bursts (C14) | none | – | none | – | – | – |
| C16 | `80800838` sparkles (C11) | – | **random** points on a circle about the partner, sprites | none | – | none | partner present [A] | – | – |
| C17 | `chrainbow_entrypoint_0` kernel | vertices' alpha | alpha faded along x by the level | **the alpha's conversion** (`u32`) | – | none | x at the fade's ends; level 0, 1 | – | – |
| C18 | `80800CD4` ask spell target (C19) | – | `send_to_marker` `MUMBO_SPELL` to the 0x480 actors; their reply → C12(ASKED_CLOUD or ASKED_SELF) | none | – | none | reply yes / no | 0x480 as stub objects | – |
| C19 | `80800D88` message | state, partner | `SHOT_END` 9 / 12 → C12; `MUMBO_SPELL` 12 → C18; `SPELL_DONE` → C12; `ACTIVATED` → partner := the pad 0x2B0; other 0 | none | – | none | – | – | – |
| C20 | `80800EB4` draw | local word 7 | alpha := remap of the level to 0..100 → tint; `standard_draw` | **the alpha's conversion** (`s32`) | – | none | level 0, 1 | – | – |
| C21 | `chrainbow_entrypoint_1` | – | descriptor | – | – | – | – | – | – |

Exceptions: none of O6, O7.

## 3. State

| Original | What | Rust |
|---|---|---|
| lake local words 3..7 | height offset (integer), drain point, countdown | T1 `LakeLocal` |
| lake `target_yaw` | the drain's scale | the neutral view |
| rainbow block 0 (0xC0, made / freed by the code) | six segments | T3/T4 `RainbowSegment`, `RainbowBlock` |
| rainbow local word 7 | alpha level | T5 `RainbowLocal` |
| rainbow `partner` | the pad | 5-0 `partner` (Q-5-5) |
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
  the 4a block calls (`create_block` / `free_block`), R-object.

## 5. Functions

| Id | Original | Rust item | Kind | Contract | fixed/preferred |
|---|---|---|---|---|---|
| F1 | `chfantasylakebits_entrypoint_0` | `pub fn lake_water_kernel(y: f32, offset: i32) -> f32` (`SetYellowOffsetY`) | pub | C1 | preferred |
| F2 | `8080007C` | `lake_update` | hook | C2 | fixed |
| F3 | `80800300` | `fn set_height(world, actor, height: i16)` | private | C3 | preferred |
| F4 | `80800344` | `fn enter_state(world, actor, state)` | private | C4 | fixed |
| F5 | `80800570` | `lake_on_message` | message hook | C5 | fixed |
| F6 | `chfantasylakebits_entrypoint_1` | `lake_entry` / `_info` | pub | C6 | fixed |
| F7 | `808006F4` | `stopper_first_update` | hook | C7 | fixed |
| F8 | `8080073C` | `stopper_on_message` | message hook | C8 | fixed |
| F9 | `chfantasylakebits_entrypoint_2` | `stopper_entry` / `_info` | pub | C9 | fixed |
| F10 | `80800000_chrainbow` | `rainbow_first_update` | hook | C10 | fixed |
| F11 | `8080003C` | `rainbow_update` | hook | C11 | fixed |
| F12 | `80800270` | `fn enter_state(world, actor, state)` | private | C12 | fixed |
| F13 | `80800440` | `fn make_segments(world, actor)` | private | C13 | preferred |
| F14 | `808005E0` | `fn burst_at(world, position: &Vec3, segment: usize)` | private | C14 | preferred |
| F15 | `8080063C` | `fn bursts(world, actor, spread: f32, count: i32)` | private | C15 | preferred |
| F16 | `80800838` | `fn sparkles(world, actor)` | private | C16 | preferred |
| F17 | `chrainbow_entrypoint_0` | `pub fn fade_along_x_kernel(alpha: u8, x: f32, level: f32) -> u8` (`FadeAlongX`) | pub | C17 | preferred |
| F18 | `80800CD4` | `fn ask_spell_target(world, actor)` | private | C18 | preferred |
| F19 | `80800D88` | `rainbow_on_message` | message hook | C19 | fixed |
| F20 | `80800EB4` | `rainbow_draw` | draw hook | C20 | fixed |
| F21 | `chrainbow_entrypoint_1` | `rainbow_entry` / `_info` | pub | C21 | fixed |

21 functions. Services: `MeshFxWorld` (effects, kernels), `PlayerWorld3`
(`move_to`, `hold_for_cutscene`), `KitWorld` (`start_rain`, `stop_rain`,
`air_bubbles`, `send_to_marker`), `PodWorld`, `MumboPadWorld`,
`GlowboWorld`, exploder (4a), particles.

## 6. The cut

Two files under `world::environments::cloud_cuckooland` (a new
directory module). No function above about 70 lines; the arms stay
inline.

## 7. Idioms

- C2: the three `s16` conversions of the remap are stop points each
  (the same expression in three arms: one private `fn height_at(timer)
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
- Random: C15, C16.

## 10. Considered and rejected

- **One `enter_state` helper across the lake and the rainbow**: two TUs,
  different states (copies that differ).
- **`height_offset: f32`**: the C stores and the kernel reads an integer.

## 11. Open questions

None of its own; uses Q-5d1-2 (`POD_SHOT_STEP`, was `DEFER_QUERY`;
`START_DRAINING`), answered in `tannoy.md` §11 (P1-03).

## 12. Checks

- [x] 21 functions, each once; stop points (C2, C17, C20) filled.
- [x] Declarations compile.
- [ ] Not checked: whether `lakebits` (the `fantasy` overlay) loads in
      Cloud Cuckooland only (the mapping's assignment; kept).
