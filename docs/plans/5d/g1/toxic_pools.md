# Plan: world::environments::grunty_industries::{toxic_pools, trash_compactor} (from ch/factory/toxicpools.c, ch/trashcompactor.c, decomp FORK)

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

> **Plan check 5d-1 (2026-12-22):** §2 compared with the C and with main;
> rows C2 to C4, C6 to C12, C15 to C18, C20 corrected where they misread a
> callee, a caller or an order. The mask in the press's `target_pitch` is a
> **floor** mask (`SurfaceFlags`), not a form mask: the view is
> `trigger_floor`. §2 and §5 name the originals in full. Main's item and
> the reach (rule 19a) of every callee: `tannoy.md` §0.4; where a row's
> word differs, §0.4 wins. The bundles are the narrow `ToxicPoolsServices`
> and `TrashCompactorServices`. Record:
> `claude-workspace/wave5/coord/plancheck/PC_5d-1.md`.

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
| C1 | `chfactorytoxicpools_entrypoint_0`, `chfactorytoxicpools_entrypoint_1`, `chfactorytoxicpools_entrypoint_2` | – | drain switch, valve, hazard descriptors | – | – | – | – | – | – |
| C2 | `func_80800024_chfactorytoxicpools` drain switch first update | block 1 | `switch::bind_flag(0x18E)` answered true → `set_active(false)`; timer 8; flag set → level 900, Drained, `set_collidable`; else level 0, Waiting | none | – | none | – | – | [D] `set_active` gets a third argument, `set_collidable` no second one: the porter takes the value from the assembly |
| C3 | `func_808000D0_chfactorytoxicpools` update | block 1 | Waiting → `switch::update`; Draining → `step_timer`, level := `remap_cosine_eased` of the timer to 900..0, done → `set_active(false)`, Drained; C5 | **the level's conversion** (`s32` of the remap, stored `i16`) | – | the `i16` store [A: 0..900 fits] | timer 0, 8 and between | – | – |
| C4 | `func_80800190_chfactorytoxicpools` message | block 1 | `SWITCH_PRESSED` (no library on press: an N-2 member with hooks of its own, P1-16) → `set_active(true)`, `set_collidable(false)`, Draining, pod shot 0x10, `play_sound_script`, 1; `ACTIVATED` → `create_mesh_effect_as(layer 1, 0x659)`, C5, then **falls into** the library; other → `switch::on_message` | none | – | none | – | – | the fall-through kept |
| C5 | `func_80800270_chfactorytoxicpools` apply level (C3, C4) | – | `find_wibble(layer 1)`, `set_wibble_height_offset(level)` (`MeshFxWorld::find_map_wibble`) | none | – | none | levels 0, 900 | – | [D] K&R `int` without a value |
| C6 | `func_808002B8_chfactorytoxicpools` valve first update | block 1 | `switch::bind_timed(0x166)`; timer 1; phase TURNED's end or WAITING by the flag; flag set → `set_collidable`; `probe_floor_ahead` | none | – | none | – | – | [D] `set_collidable` without a second argument, as C2 |
| C7 | `func_80800338_chfactorytoxicpools` valve update | block 1 (phase, timer) | WAITING → `switch::update_timed`; TURNED: `step_timer` done → `set_active(false)`, the phase done, `set_control_lock(main_player, 0)`, pod node shot 0x12 | none | – | none | – | – | – |
| C8 | `func_808003DC_chfactorytoxicpools` valve message | block 1, pod | `ACTIVATED` → C9, 1 (no flag test here; C9's kernel reads the flag); `SWITCH_PRESSED` → `set_active(true)`, `set_collidable`, TURNED, `set_control_lock_at(2, position)`, 1; every `SHOT_END` → `main_release_pod`, `start_cutscene(0x1A7, 0x2A)`, 4; other → **0** (not the library's reply) | none | – | none | – | – | – |
| C9 | `func_808004A4_chfactorytoxicpools` (C8) | – | `map_layer_mesh_groups`, `create_mesh_effect_as` on the valve's water, then the kernel C10 over it | none | – | none | – | – | – |
| C10 | `chfactorytoxicpools_entrypoint_3` kernel | vertices' y | flag 0x166 set → y + the offset −300 (integer); else y | none (integer add) | – | none | the flag both ways | – | – |
| C11 | `func_8080057C_chfactorytoxicpools` hazard first update | block 0, timer | `selected` := none; up to 8 props `props_with_id(0x154, 8)` → zones (`territory_group_at`) with their safe points; timer 1.2 | none | – | none | 0..8 markers | props as stub props | – |
| C12 | `func_80800670_chfactorytoxicpools` hazard update | block 0, state, timer | WATCHING: `swimming_at_surface` → (`movement_class` not 12 / 14, `medium_class` not 0 and `step_timer` done → `send_interrupt_at_with_word(0x52, zones[selected].last, 1)`, KNOCKED_BACK, C13, timer 2.5), and nothing else this frame; not at the surface: per zone the player's point, its y the floor's (`floor_height`, the "no floor" sentinel [O4]: then the zone's last y); `territory_volume_at` finds the point in the zone's group → last := the point (without a floor: the safe point), `selected` := the zone; then timer 1.2; KNOCKED_BACK: `step_timer` done and `health` > 0 → WATCHING, timer 1.2 | none | – | none | `selected` none or 0..7 | – | [G] `selected` none at the knock-back reads before the block (C: index −1); the port panics; DEVIATIONS row |
| C13 | `func_80800898_chfactorytoxicpools` puff (C12) | – | particles at the player | none | – | none | – | – | [D] returns nothing used |
| C14 | `chtrashcompactor_entrypoint_0`, `chtrashcompactor_entrypoint_1`, `chtrashcompactor_entrypoint_2`, `chtrashcompactor_entrypoint_3` | – | press, slab, switch, door descriptors | – | – | – | – | – | – |
| C15 | `func_80800030_chtrashcompactor` press first update | local words 0..2, 4..7, `target_pitch` | home := position (twice), word 5 := 0, the trigger floor by variant into `target_pitch` (an integer, T26; a `SurfaceFlags` mask), height 800, `fade::set_tint(map_secondary_color)` | none | – | none | variants 0x32, 0x33 | – | – |
| C16 | `func_808000BC_chtrashcompactor` press update | state, timer, lifecycle bits 19, 20, local word 7, flag 0x1A0, `target_yaw` | first entry (0x1A0 clear, not form 0x10000, variant 0x33, player `is_present` and `is_noticeable`, inside the area) → bit 19, pod shot 8, `SET_POWER` 1 to 0x3A7, `announce`, `start_dialog(0x1334, options 0x44)`, set 0x1A0, CAUGHT_LATE, timer 8; the fading loop (`fade_in_loop_sound` into `target_yaw`); states WAITING to RESTING (`main_player_stable`, `main_player_noticeable` and `main_player_floor_flags` & the mask → `set_main_player_control_lock(2)`, shots, SLAMMING 0.45; slam lerp, sounds, `start_shake`, the rumble (`request`, `func_800187B4`), CRUSHING; without bit 20 `main_player_send_interrupt(0x9A)`; height lerps into word 7; HELD's end: unlock, interrupt 0x5A, `set_input_frozen`; RETURNING: release pod; RESTING 3.5); the slab follows by word 7; `keep_out_of_box` with `scaled_model_bounds` in WAITING and RESTING | none | – | none | the mask both variants; the area's edges | the slab as a partner object | – |
| C17 | `func_80800684_chtrashcompactor` press message | partner, lifecycle bit 19 | `AFTER_LOOP` → `spawn_at_actor(0x3B5)` present → `copy_lighting_options`, raise by word 7, partner (no attach), 1; `ACTIVATED` → partner none, `defer_message(0)`, 0x1A0 clear → `SET_POWER` 0 to 0x3A7, 1; `SHOT_END`: 8 → bit 19 clear; 3; `PARTY_DEFEATED` (0x9F, P1-03): bit 19 set → `main_release_pod`, bit 19 clear; 1; **other 0** | none | – | none | – | – | – |
| C18 | `func_808007A4_chtrashcompactor` switch first update | – | `switch::bind_flag(0x9F5)`, `set_pressers(0x200)`, `deactivate_when_pressed` | none | – | none | – | – | [D] K&R `s32` without a value |
| C19 | `func_808007DC_chtrashcompactor` switch message | – | a `LinkedSwitch` member with `library_on_press: false` (5a-2 F23, P1-16): `SWITCH_PRESSED` → `SWITCH_PRESSED` arg 0 to 0x3B7 (no library), reply 1; other → `switch::on_message`'s reply | none | – | none | – | – | [D] the C's press arm returns no value: the port's 1 is a DEVIATIONS row (§9) |
| C20 | `func_8080081C_chtrashcompactor` door first update | – | `door::make_sliding(0, 90, 200, options 1, flag 0x9F5)` → `set_event(0, 0, 0x10)`, `use_sound_preset(0xC)`; `fade::set_tint(map_secondary_color)` | none | – | none | – | – | – |

Exceptions: none of O6, O7.

## 3. State

| Original | What | Rust |
|---|---|---|
| drain switch block 1 | level, phase, timer | T1 `DrainSwitchBlock`, `DrainPhase` [O2] |
| hazard block 0 (0xE4) | selected, count, 8 zones | T2/T3 `SafeZone`, `HazardBlock` (`selected: Option<u16>` [O4]) |
| press local words 0..7 | home, copy, height | T5 `PressLocal` |
| press `target_pitch` | the floor that triggers the press (an integer) | view `trigger_floor: SurfaceFlags` (T26) |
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
| F1 | `chfactorytoxicpools_entrypoint_0`, `chfactorytoxicpools_entrypoint_1`, `chfactorytoxicpools_entrypoint_2` | `drain_switch_entry`, `valve_entry`, `hazard_entry` (+ `_info`) | pub | C1 | fixed |
| F2 | `func_80800024_chfactorytoxicpools` | `drain_switch_first_update` | hook | C2 | fixed |
| F3 | `func_808000D0_chfactorytoxicpools` | `drain_switch_update` | hook | C3 | fixed |
| F4 | `func_80800190_chfactorytoxicpools` | `drain_switch_on_message` | message hook | C4 | fixed |
| F5 | `func_80800270_chfactorytoxicpools` | `fn apply_level(world, level: i16)` | private | C5 | preferred |
| F6 | `func_808002B8_chfactorytoxicpools` | `valve_first_update` | hook | C6 | fixed |
| F7 | `func_80800338_chfactorytoxicpools` | `valve_update` | hook | C7 | fixed |
| F8 | `func_808003DC_chfactorytoxicpools` | `valve_on_message` | message hook | C8 | fixed |
| F9 | `func_808004A4_chfactorytoxicpools` | `fn lower_valve_water(world)` | private | C9 | preferred |
| F10 | `chfactorytoxicpools_entrypoint_3` | `MeshKernel::AddPositionY(i16)` (5b-4's, D-W5-72; P4-08), the alias on it; the flag test stays in F9 | pub | C10 | preferred |
| F11 | `func_8080057C_chfactorytoxicpools` | `hazard_first_update` | hook | C11 | fixed |
| F12 | `func_80800670_chfactorytoxicpools` | `hazard_update` | hook | C12 | fixed |
| F13 | `func_80800898_chfactorytoxicpools` | `fn puff_at_player(world)` | private | C13 | preferred |
| F14 | `chtrashcompactor_entrypoint_0`, `chtrashcompactor_entrypoint_1`, `chtrashcompactor_entrypoint_2`, `chtrashcompactor_entrypoint_3` | `press_entry`, `slab_entry`, `switch_entry`, `door_entry` (+ `_info`) | pub | C14 | fixed |
| F15 | `func_80800030_chtrashcompactor` | `press_first_update` | hook | C15 | fixed |
| F16 | `func_808000BC_chtrashcompactor` | `press_update` | hook | C16 | fixed |
| F17 | `func_80800684_chtrashcompactor` | `press_on_message` | message hook | C17 | fixed |
| F18 | `func_808007A4_chtrashcompactor` | `switch_first_update`: 5a-2's `bind_linked` with `COMPACTOR_SWITCH: LinkedSwitch` (flag 0x9F5, pressers 0x200, deactivates when pressed, target 0x3B7, `on_pressed` `SWITCH_PRESSED`, no release message, no shot, `library_on_press: false`; P1-16) | hook | C18 | fixed |
| F19 | `func_808007DC_chtrashcompactor` | `switch_on_message`: 5a-2's `on_message_linked` with `COMPACTOR_SWITCH` | message hook | C19 | fixed |
| F20 | `func_8080081C_chtrashcompactor` | `door_first_update` | hook | C20 | fixed |
| F-v | – | `fn trigger_floor(world, actor) -> SurfaceFlags`, `fn set_trigger_floor(…)` | private views | C15, C16 | fixed (T26) |

25 functions (F1: 3, F14: 4). Services: `ToxicPoolsServices`,
`TrashCompactorServices` (`tannoy.md` §0.4); the switch library (5a-2),
the door library (5a-1) and `TannoyWorld` are on main and called
directly.

## 6. The cut

Two files. The press update (C16, about 140 lines) is a `match` over
the eight states with the first-entry test as a private
`fn catch_late_entry(world, actor) -> bool` and the slab's follow as
`fn move_slab(world, actor)` (new helpers, preferred).

## 7. Idioms

- C4's fall-through from `ACTIVATED` into the library's reply: the arm
  runs its part, then returns `switch::on_message`'s value.
- C16: the trigger floor is an integer kept in the float slot (T26); the
  test is a mask `&` against `main_player_floor_flags`.

## 8. Names

N1 `drain_switch`, `valve`, `hazard`; N2 `safe_position`,
`last_position`; N3 `press`, `slab` (the lid 0x3B5); N4 `trigger_floor` (was `caught_mask`).

## 9. For the specification and the adapter

- C3: timer at 0, 8 and the remap's middle.
- C12: `selected` none (only with the knock-back not reached; the [G]
  case is excluded), zones 1 and 8; movement classes 11, 12, 14.
- C16: both variants; the form 0x10000 and not, the floor flags with and without the mask; the area's edges.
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
