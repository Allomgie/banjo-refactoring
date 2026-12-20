# Plan: world::environments::grunty_industries::{toxic_pools, trash_compactor} (from ch/factory/toxicpools.c, ch/trashcompactor.c, decomp FORK)

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

Group sections: `tannoy.md` §0, §11.

## 1. Summary

**Toxic pools**: the **drain switch** (0x3C4, flag 0x18E) lowers the
pool's water (a wibble on mesh layer 1) over 8 s; the **valve** (0x3C5,
flag 0x166, a timed switch) lowers its own water by a vertex kernel and
runs a cutscene; the **hazard** (0x432) knocks the player back to the
last safe point when he touches toxic water. **Trash compactor**: the
**press** (0x3B4, variants 0x32 / 0x33) slams down on a player of the
wrong form, with its **slab** (0x3B5, a partner that follows the press's
height); the **switch** (0x3B6) opens the **door** (0x3B7, a 5a-1 sliding
door). Two modules.

## 2. Contract (ids C…)

| Id | Original (callers) | Reads / writes | Calls (in order) | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `chfactorytoxicpools_entrypoint_0`..`_2` | – | drain switch, valve, hazard descriptors | – | – | – | – | – | – |
| C2 | `80800024` drain switch first update | – | `enable_fade`, prop flag, `switch::bind_flag(0x18E)` | none | – | none | – | – | – |
| C3 | `808000D0` update | block 1 | Waiting → `switch::update`; Draining → `step_timer`, level := remap of the timer to 900..0, done → Drained; C5 | **the level's conversion** (`s32` of the remap, stored `i16`) | – | the `i16` store [A: 0..900 fits] | timer 0, 8 and between | – | – |
| C4 | `80800190` message | block 1 | `SWITCH_PRESSED` (no library on press: an N-2 member with hooks of its own, P1-16) → `set_active`, collidable off, Draining, pod shot 0x10, sound, 1; `ACTIVATED` → `create_mesh_effect_as(layer 1, 0x659)`, C5, then **falls into** the library; other → `switch::on_message` | none | – | none | – | – | the fall-through kept |
| C5 | `80800270` apply level (C3, C4) | – | `find_wibble(layer 1)`, `set_wibble_height_offset(level)` | none | – | none | levels 0, 900 | – | [D] K&R `int` without a value |
| C6 | `808002B8` valve first update | – | `switch::bind_timed(0x166)`, fade | none | – | none | – | – | – |
| C7 | `80800338` valve update | state | WAITING → `switch::update_timed` | none | – | none | – | – | – |
| C8 | `808003DC` valve message | state, pod | `ACTIVATED` → flag 0x166 → C9; `SWITCH_PRESSED` → TURNED, `set_control_lock_at(2, position)`; `SHOT_END` → release pod, `start_cutscene(0x1A7, 0x2A)`, 4; other → library | none | – | none | – | – | – |
| C9 | `808004A4` (C8) | – | `run_leaf_kernel(OffsetField, −300)` (5b-4's variant, P4-08) on the valve's water | none | – | none | – | – | – |
| C10 | `chfactorytoxicpools_entrypoint_3` kernel | vertices' y | y + offset | none (float to float) | – | none | – | – | – |
| C11 | `8080057C` hazard first update | block 0, timer | `selected` := none; zone markers 0x154 (kit cursor) → zones with their safe points; timer 1.2 | none | – | none | 0..8 markers | markers as objects | – |
| C12 | `80800670` hazard update | block 0, state, timer | WATCHING: on toxic water and movement class not 12 / 14 and `lifecycle_ready` and `step_timer` → `send_interrupt_at_with_word(0x52, zones[selected].last, 1)`, KNOCKED_BACK, C13, timer 2.5; else per zone: `zone_contains` → last := the floor point (`floor_height` [O4]), `selected` := the zone; KNOCKED_BACK: timer done and health > 0 → WATCHING | none | – | none | `selected` none or 0..7 | – | [G] `selected` none at the knock-back reads before the block (C: index −1); the port panics; DEVIATIONS row |
| C13 | `80800898` puff (C12) | – | particles at the player | none | – | none | – | – | [D] returns nothing used |
| C14 | `chtrashcompactor_entrypoint_0`..`_3` | – | press, slab, switch, door descriptors | – | – | – | – | – | – |
| C15 | `80800030` press first update | local words 0..2, 4..7, `target_pitch` | home := position (twice), word 5 := 0, the caught mask by variant into `target_pitch` (an integer, T26), height 800, fade colour | none | – | none | variants 0x32, 0x33 | – | – |
| C16 | `808000BC` press update | state, timer, lifecycle bits 19, 20, local word 7, flag 0x1A0, `target_yaw` | first entry (0x1A0 clear, not form 0x10000, variant 0x33, player present and noticeable, inside the area) → bit 19, pod shot 8, `SET_POWER` 1 to 0x3A7, `announce`, `say(0x1334, options 0x44)`, set 0x1A0, CAUGHT_LATE, timer 8; the fading loop (`update_fading_loop` into `target_yaw`); states WAITING to RESTING (player under → lock 2, shots, SLAMMING 0.45; slam lerp, sounds, shake, `rumble_burst`, CRUSHING; without bit 20 interrupt 0x9A; height lerps into word 7; HELD's end: unlock, interrupt 0x5A, freeze; RETURNING: release pod; RESTING 3.5); the slab follows by word 7; `deflect_from_box` in WAITING and RESTING | none | – | none | the mask both variants; the area's edges | the slab as a partner object | – |
| C17 | `80800684` press message | partner, lifecycle bit 19 | `AFTER_LOOP` → `spawn_beside(0x3B5)`, `attach`, raise by word 7, partner; `ACTIVATED` → partner none, `defer_message(0)`, 0x1A0 clear → `SET_POWER` 0 to 0x3A7; `SHOT_END` 8 → bit 19 clear, 3; `PARTY_DEFEATED` (0x9F, P1-03) → release pod; else 1 | none | – | none | – | – | – |
| C18 | `808007A4` switch first update | – | `switch::bind_flag(0x9F5)`, `set_pressers(0x200)`, `deactivate_when_pressed` | none | – | none | – | – | [D] K&R `s32` without a value |
| C19 | `808007DC` switch message | – | a `LinkedSwitch` member with `library_on_press: false` (5a-2 F23, P1-16): `SWITCH_PRESSED` → `SWITCH_PRESSED` arg 0 to 0x3B7 (no library), reply 1; other → `switch::on_message`'s reply | none | – | none | – | – | [D] the C's press arm returns no value: the port's 1 is a DEVIATIONS row (§9) |
| C20 | `8080081C` door first update | – | `door::make_sliding(0, 90, 200, options 1, flag 0x9F5)` → `set_event(0, 0, 0x10)`, `use_sound_preset(0xC)`; fade colour | none | – | none | – | – | – |

Exceptions: none of O6, O7.

## 3. State

| Original | What | Rust |
|---|---|---|
| drain switch block 1 | level, phase, timer | T1 `DrainSwitchBlock`, `DrainPhase` [O2] |
| hazard block 0 (0xE4) | selected, count, 8 zones | T2/T3 `SafeZone`, `HazardBlock` (`selected: Option<u16>` [O4]) |
| press local words 0..7 | home, copy, height | T5 `PressLocal` |
| press `target_pitch` | caught mask (an integer) | view `caught_mask` (T26) |
| press `target_yaw` | the fading loop's level | the neutral view |
| press lifecycle bits 19, 20 | shot, latch | `kind_latch_2`, `kind_latch` |
| initialised data | sounds, scripts | `ToxicPoolsData`, `TrashCompactorData` |

## 4. Types

Compiled in `toxic_pools.rs`, `trash_compactor.rs`: `DrainSwitchBlock`,
`DrainPhase {Waiting, Draining, Drained}`, `SafeZone`, `HazardBlock`,
`ToxicPoolsData`, `valve_state`, `hazard_state`; `PressLocal`,
`TrashCompactorData`, `press_state {WAITING 1 … RESTING 8}`.

- `HazardBlock::selected`: −1 is the only negative the writers store:
  `None` [O4]; the C's two struct views agree (checked).
- `PressLocal::home_copy`: word 5 zeroed after the copy (C15); kept as
  stored.

## 5. Functions

| Id | Original | Rust item | Kind | Contract | fixed/preferred |
|---|---|---|---|---|---|
| F1 | `chfactorytoxicpools_entrypoint_0`..`_2` | `drain_switch_entry`, `valve_entry`, `hazard_entry` (+ `_info`) | pub | C1 | fixed |
| F2 | `80800024` | `drain_switch_first_update` | hook | C2 | fixed |
| F3 | `808000D0` | `drain_switch_update` | hook | C3 | fixed |
| F4 | `80800190` | `drain_switch_on_message` | message hook | C4 | fixed |
| F5 | `80800270` | `fn apply_level(world, level: i16)` | private | C5 | preferred |
| F6 | `808002B8` | `valve_first_update` | hook | C6 | fixed |
| F7 | `80800338` | `valve_update` | hook | C7 | fixed |
| F8 | `808003DC` | `valve_on_message` | message hook | C8 | fixed |
| F9 | `808004A4` | `fn lower_valve_water(world)` | private | C9 | preferred |
| F10 | `chfactorytoxicpools_entrypoint_3` | `pub fn valve_water_kernel(y: f32, offset: f32) -> f32` (`LeafKernel::OffsetField`, 5b-4's; P4-08) | pub | C10 | preferred |
| F11 | `8080057C` | `hazard_first_update` | hook | C11 | fixed |
| F12 | `80800670` | `hazard_update` | hook | C12 | fixed |
| F13 | `80800898` | `fn puff_at_player(world)` | private | C13 | preferred |
| F14 | `chtrashcompactor_entrypoint_0`..`_3` | `press_entry`, `slab_entry`, `switch_entry`, `door_entry` (+ `_info`) | pub | C14 | fixed |
| F15 | `80800030` | `press_first_update` | hook | C15 | fixed |
| F16 | `808000BC` | `press_update` | hook | C16 | fixed |
| F17 | `80800684` | `press_on_message` | message hook | C17 | fixed |
| F18 | `808007A4` | `switch_first_update`: 5a-2's `bind_linked` with `COMPACTOR_SWITCH: LinkedSwitch` (flag 0x9F5, pressers 0x200, deactivates when pressed, target 0x3B7, `on_pressed` `SWITCH_PRESSED`, no release message, no shot, `library_on_press: false`; P1-16) | hook | C18 | fixed |
| F19 | `808007DC` | `switch_on_message`: 5a-2's `on_message_linked` with `COMPACTOR_SWITCH` | message hook | C19 | fixed |
| F20 | `8080081C` | `door_first_update` | hook | C20 | fixed |
| F-v | – | `fn caught_mask(world, actor) -> TransformationMask`, `fn set_caught_mask(…)` | private views | C15, C16 | fixed (T26) |

25 functions (F1: 3, F14: 4). Services: switch library (5a-2), door
library (5a-1), `MeshFxWorld` (wibble, kernel), `PlayerWorld` (4c names
in §0), `PodWorld`, audio kit, `TalkWorld::say`, `tannoy::announce`,
`MiscWorld::rumble_burst`, the camera shake.

## 6. The cut

Two files. The press update (C16, about 140 lines) is a `match` over
the eight states with the first-entry test as a private
`fn catch_late_entry(world, actor) -> bool` and the slab's follow as
`fn move_slab(world, actor)` (new helpers, preferred).

## 7. Idioms

- C4's fall-through from `ACTIVATED` into the library's reply: the arm
  runs its part, then returns `switch::on_message`'s value.
- C16: the caught mask is an integer kept in the float slot (T26); the
  test is a mask `&` against the player's form.

## 8. Names

N1 `drain_switch`, `valve`, `hazard`; N2 `safe_position`,
`last_position`; N3 `press`, `slab` (the lid 0x3B5); N4 `caught_mask`.

## 9. For the specification and the adapter

- C3: timer at 0, 8 and the remap's middle.
- C12: `selected` none (only with the knock-back not reached; the [G]
  case is excluded), zones 1 and 8; movement classes 11, 12, 14.
- C16: both variants; the form 0x10000 and not; the area's edges.
- DEVIATIONS row (P1-16, Q-5d1-3): the trash compactor switch's press
  arm (C19) leaves no reply in the C (a register value); the port, a
  `LinkedSwitch` with `library_on_press: false`, replies 1.

## 10. Considered and rejected

- **`selected: i16`** with −1: one "none" test [O4].
- **Own hooks for the trash compactor switch** (Q-5d1-3 (b), planned
  until answered): P1-16 keeps it in the `LinkedSwitch` family with
  `library_on_press: false`.

## 11. Open questions

Uses Q-5d1-3 (the compactor switch, the drain switch as an N-2 member)
and Q-5d1-2 (`PARTY_DEFEATED`, was `SHOT_CANCELLED`; `SET_POWER`). No
others. Both answered in `tannoy.md` §11 (2026-12-12): P1-16, P1-03.

## 12. Checks

- [x] 25 functions, each once; stop points (C3) filled.
- [x] Declarations compile.
- [ ] Not checked: implicit float-to-int stores in the press update (the
      porter confirms against the assembly).
