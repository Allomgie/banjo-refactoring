# Unit plan 5a-2 U4: `interactables::superstash` (CCL's safe and its four switches)

Decomp `dd255b2`, port snapshot `af49620`. Rust: `workers/p5/g5a2/src/superstash.rs`.

## 1. Summary

`ch/fantasy/safe.c` (314 lines, 5 functions) and `ch/fantasy/safeswitch.c`
(107 lines, 4 functions). Four numbered switches (variants 0x32..0x35)
each count when shot with a clear line to the safe; the press plays the
switch's cutscene (0x51..0x54 of map 0x13A), whose step message turns the
safe's dial. With the fourth switch the handle turns and the door swings
open (flag 0x38D). A cutscene of the whole sequence (4d's
`ending_cutscene_runs`) drives the safe from a ROM key table instead.
A third kind (the safe's `entrypoint_1`) only pushes players out (4a
group 3's update; no function of its own).

Planned 9 of 9; merged 0; split 0; deferred 0; dropped 0.

## 2. Contract

| Id | Original | Reads / writes | Calls | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `func_80800000_chfantasysafe` (first update) | w position, yaw, target_pitch (dial), target_yaw (handle), timer, local words 3, 4, 7, presentation bits 23..20 | `ending_cutscene_runs` → zeroes, yaw 228, `start_animation(6)`; `progress_flag(0x38D)` → yaw 360, handle 110, `start_animation(5)`; else the dial from `dial_angles[count of 0x389..0x38C]`, yaw 228 | none | – | – | – | – | the C's chained float stores |
| C2 | `func_808001A0_chfantasysafe` (update, states 1..6) **asm review** | r/w as C1; ids bits 8..0 (the switch last counted) | 1: `approach_by_form` (ROM rules and texts, 5); 2: `step_timer_or_expire` → count ≥ 3: timer 1, `start_animation(3)`, `say(own, 0x13DD, 0, position, 0)`, track 0x10; else `start_animation(1)`, track 0xE; then `set_progress_flag(0x389 + index)`, `stop_loop_sound`, `start_track_if_free`, dial = word 3; running: `update_loop_sound` (ROM), dial = `remap_clamped(timer, 2, 0, word 7, word 3)`; 3: handle eases to 110, then timer 3, `start_animation(4)`, one-shot (ROM); 4: expiry → `start_animation(5)`, `set_progress_flag(0x38D)`, `stop_loop_sound`, one-shot; else loop sound; yaw from 228 to 360; 5: `set_active(false)`; 6: `count_up(timer)`, the next key past → word 4 += 1, `play_packed` (two codes when the key's blend is 0, else one), presentation bits = the key's mask; the blend `remap_cosine_eased` between the two keys; yaw, handle, dial `lerp`s; loop sound; every state: `bone_overrides_of(marker, 2)` → `override_bone(0x2A, 1.0, (0, 0, handle))`, `(0x2B, …, dial)` | none | the count is taken before the switch's own flag is set (O7) | – | state 6 ends before the table's last key (key + 1 is read) | keys ↔ `SafeKey` | the unused slot of the C's frame |
| C3 | `func_80800630_chfantasysafe` (message) **asm review** | w timer, ids bits 8..0, dial, words 3, 7 | `MAP_LOADED` (0x49, P1-02) with cutscene 0x51..0x54: timer 2, `start_animation(2)`, index, the dial's start and end `dial_angles[index]`, `[index + 1]`; `in_cutscene` → options 0x100 \| 0x810, else 0x810; count ≥ 3 → `start_node_camera(own, none, 0, options)`, else shot 2 → 1; outside the four: 0; `PRE_DRAW`: `standard_pre_draw`, `set_model_part(1..4, …)` from the presentation bits (during the cutscene) or the four flags → 1; others 0 | none | the argument minus 0x51 | – | – | – | the C reuses `msg` as a temporary |
| C4 | `chfantasysafe_entrypoint_0`, `_1` | – | – | none | – | – | – | descriptors; `_1`'s update is 4a group 3's `push_players_out` | – |
| C5 | `func_80800000_chfantasysafeswitch` (first update) | w lifecycle bit 20 (clear), active | `set_active(false)` | none | – | – | – | the C clears bit 4 of the byte at +0x65 (lifecycle bit 20) | – |
| C6 | `func_8080002C_…` (update) | r state | state 2 and `is_stopped` → `play_animation(3)` | none | – | – | – | – | – |
| C7 | `func_80800070_…` (message) | r variant; w lifecycle bit 20, local words 4..6 (the ray's normal) | `SHOT` in state 1: `first_of_id(0x2B2)` → `cast_ray(safe, own + 40 up, normal into words 4..6, 0)` blocked → 0; else `play_animation(2)`, `set_active(true)`, bit 20 → 1 (also in other states); `ANIMATION_EVENT` (0x39) with bit 20: map 0x13A → `send_to_actor_id(0x417, MAP_LOADED, variant + 0x1F)`, else `start_cutscene(0x13A, variant + 0x1F)`; bit 20 clear, `play_animation(3)` → 1, without: 0; `ACTIVATED`: `progress_flag(0x357 + variant)` → animation 3, else 1 → 1; `PRE_DRAW`: `standard_pre_draw`, `set_model_part(1, variant - 0x31)` → 1; others 0 | none | – | – | variants 0x32..0x35 | – | – |
| C8 | `chfantasysafeswitch_entrypoint_0` | – | – | none | – | – | – | descriptor | – |

## 3. State

- **T1 `Safe`** (local block): word 3 `dial_target: f32`, word 4
  `key: u32` (the cutscene's key index), word 7 `dial_start: f32`; words
  0..2, 5, 6 unused.
- **Actor fields (R-view):** `target_pitch` view `dial`, `target_yaw` view
  `handle`, `timer`, `rotation.y` (the door's yaw); ids bits 8..0 (P3-19)
  view `last_switch`; presentation bits 23..20 (P3-19) view
  `shown_switches` (a four-bit mask).
- **T2 `SafeSwitch`** (local block): words 4..6 `ray_normal: Vec3` (C7's
  out-parameter lands there and nothing reads it: kept, it is state);
  words 0..3 unused. Lifecycle bit 20 view `hit_pending`.
- **ROM (K6):** `Content.interactables.superstash: SuperstashData {
  dial_angles: Vec<f32>` (five), `keys: Vec<SafeKey>` (twelve), the
  approach rules and texts (4a's `ApproachRules`, `FormDialog`), the four
  sound descriptors (O14 places) `}`.

## 4. Types

- **T3 `SafeKey { time: f32, blend: f32, switch_mask: u8 }`** (12 bytes).
- **T4 `SuperstashWorld`**: `ActorWorld + LocalsWorld + ProgressWorld +
  KitWorld + CutsceneWorld + CameraWorld + SoundWorld + RenderWorld +
  TalkWorld + ManagerWorld + ContentWorld`.
- Flags 0x389..0x38C (the switches' order: 1, 9, 8, 4 by the decomp's
  names), 0x38D (open), 0x357 + variant: code literals.
- Messages: `MAP_LOADED` (0x49, 4a group 2's, P1-02; its argument is
  the cutscene: the switch's number), `SHOT`, `ACTIVATED`, 0x1F
  `PRE_DRAW` (4a group 1's; P1-03: not `AMMO_HINT`); **added** to stage
  F's `Message` 0x39 `ANIMATION_EVENT` (the animation table's event).

## 5. Functions

| Id | Original(s) | Rust item | Kind | Contract row | fixed/preferred |
|---|---|---|---|---|---|
| F1 | `func_80800000_chfantasysafe` | `safe_first_update` | hook | C1 | fixed |
| F2 | `func_808001A0_chfantasysafe` | `safe_update` | hook | C2 | fixed |
| F3 | `func_80800630_chfantasysafe` | `safe_on_message` | hook | C3 | fixed |
| F4 | `chfantasysafe_entrypoint_0`, `_1` | `safe_entry`/`_info`, `safe_blocker_entry`/`_info` | pub | C4 | fixed |
| F5 | `func_80800000_chfantasysafeswitch` | `switch_first_update` | hook | C5 | fixed |
| F6 | `func_8080002C_chfantasysafeswitch` | `switch_update` | hook | C6 | fixed |
| F7 | `func_80800070_chfantasysafeswitch` | `switch_on_message` | hook | C7 | fixed |
| F8 | `chfantasysafeswitch_entrypoint_0` | `switch_entry`/`_info` | pub | C8 | fixed |

(9 originals: F4 is two.) Private helper: `flags_counted(world) -> u32`
(C1, C2, C3 count the same four flags in the same order: O7).

## 6. The cut

One module `interactables::superstash` (two TUs, 9 functions, 423 lines),
one file.

## 7. Idioms

- **R-rows:** the keys, the dial angles, the sounds and the approach data
  are `SuperstashData`'s; F2 indexes `keys[key]` and `keys[key + 1]`.
- **K5:** F2 reads the block and the fields into locals, writes them back
  before the bone overrides (which read the marker only).
- C2's arms are one `match` on the state number (K2).

## 8. Names

`Safe` (`dial_target`, `dial_start`, `key`), views `dial`, `handle`,
`last_switch`, `shown_switches`, `hit_pending`; `SafeKey`, `SafeSwitch`
(`ray_normal`); kinds `safe`, `safe_blocker`, `switch`.

## 9. For spec and adapter

- **Assembly review** (status `asm_review` in the decomp): F2 and F3:
  read their assembly before porting; the C's chained stores and reused
  temporaries are the doubtful spots.
- **Oracle trials:** the four switches in both orders of the last two
  (count before the flag); the safe's cutscene through all keys.
- **Adapter:** words 3, 4, 7 ↔ `Safe`; words 4..6 ↔ `SafeSwitch`; the
  ROM tables ↔ `SuperstashData`.

## 10. Considered and rejected

- **The ray's normal as a local:** the C writes it into the block; the
  block is state the adapter compares.
- **The four flags as an array constant:** code literals in a fixed order
  of calls; the helper keeps the order.

## 11. Open questions

- Q-5a2-5 (0x1F, 0x39): in `switch_sets.md`.
  **Answered (2026-12-12, P1-03):** 0x1F is 4a group 1's `PRE_DRAW`;
  0x39 `ANIMATION_EVENT` goes into stage F's `Message`.

## 12. Checks

Read in full: both TUs. L1: named (words 3, 4, 7; words 4..6 of the
switch; ids bits 8..0; presentation bits 23..20; lifecycle bit 20; the
three angle fields). O6: none. O7: the count helper. O9: none. O13: none.
Compiled (`cargo check`).
