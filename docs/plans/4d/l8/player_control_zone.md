# Plan: bt_game_core::world::triggers::player_control_zone (from overlays/ch/banjoctrl.c, decomp dd255b2)

Group L8, unit U8. Progress note and group-wide questions: `spline_follower.md`.

## 1. Summary

A leaf of 4b-1's `triggers` root (R-leaf): one actor kind (stage F's
`ActorInfo<W>`) placed in maps, whose **mode** (its state, set from the
spawn's yaw) decides what it does to the main player each frame:

| Mode | What |
|---|---|
| 1 | nothing |
| 2 | kill plane: in the zone and below the zone's height, the interrupt 0x91 |
| 3 | hot water: launches the player out of the pool at a clear angle (interrupt 0x52), with a splash or the pool's steam |
| 4, 5 | cooldown effects: while a condition holds (on the hot pool's floor; high above water) an effect (steam; a hit and a splash), at most every 3 seconds |
| 6 | a box: the player kept 1200 inside the map's bounds, and the kill plane's guard |
| 7 | a cube the player is thrown out of from its top (not Banjo-Kazooie; 4c `throw_from`) |
| 8 | a ceiling at the zone's height |
| 9 | sinks the player (interrupt 0x51) in medium 0x19 every 3 seconds |
| 10 | launches the player onto the middle of a ground span far out |
| 11 | music: track 0x4A and a duck faded by the player's height above the zone |
| 12 | pushes the player out of a sphere while `in_first_person_family` |

The kind's state is the actor's (stage F) and a local block (T3).

## 2. Contract (ids C)

Unless a row says otherwise: no wrap, nothing not observable, "the
player" is `main_player()` (4c), the zone's "height" its position's y,
"the player's position" the copy in the block (+0x18) taken by C5.

| Id | Original (callers) | Reads / writes | Calls | Stop points | Raw values | Argument domain | Adapter |
|---|---|---|---|---|---|---|---|
| C1 | `_chbanjoctrl_entrypoint_0` (the registry) | – | – (descriptor: update C5, alternative update 4a's `func_80105834`, draw 4a's `draw_nothing`, on remove C4, first update C2, spawn `construct_actor`; no message hook) | none | – | – | data words: ROM content by symbol (O14) |
| C2 | `func_8080000C_chbanjoctrl` (first update) | r the yaw (+0x48); w position x, z; lifecycle bit 20 (cleared in `HP_CHILLI_BILLI`, set elsewhere) | 4b-1 `current_map` [D: called with two arguments]; 4a `start_animation(mode)`; C3 | none | the yaw truncated to `int` (R1) | – | – |
| C3 | `func_80800098_chbanjoctrl` (C2) | w +0x70 bits 31..25 | 4a kit `_subaddieDll_entrypoint_1` (mode 2); C14 | none | – | – | – |
| C4 | `func_8080012C_chbanjoctrl` (on remove) | r the state | C29 | none | the halfword +0x72 shifted by 10 | – | – |
| C5 | `func_80800160_chbanjoctrl` (update) | w block +0x18 | 4c `main_player_present`, `player_position`; C6, C9, C16, C21, C22, C23, C24, C25, C28, C27 | none | – | states 1 to 12; others nothing | – |
| C6 | `func_8080025C_chbanjoctrl` (C5, C18) | r block y, the height | C17; 4c `send_interrupt(0x91)` | none | – | – | [D] the actor as an `int` |
| C7, C8 | `func_808002A4`, `func_80800360_chbanjoctrl` (C9) | – | bt_core `angle_difference_magnitude` | none | – | any angle | – |
| C9 | `func_808003F8_chbanjoctrl` (C5) | r block y, lifecycle bit 20 | 4a `player_within_cylinder(D_808012B8 point, 0xC1C, -140, -250)`, `yaw_to_player`; 4c `is_stable`, `is_noticeable`, `send_interrupt_at_with_word(0x52, point, 1)`; bt_core `set_xz_direction_keep_y`; C8; with bit 20 C11 (the splash), without (Chilli Billi) wave 5 `HotPoolWorld::steam_burst(actor, 1.0)` (P1-16) | none | the launch point (R2) | – | the point table: ROM content |
| C10 | `_chbanjoctrl_entrypoint_1` (C13: the effect of mode 4) | – | `send_interrupt(0x51)`; `steam_burst` | none | the reply compared with 2 | – | – |
| C11 | `func_80800544_chbanjoctrl` (C9, C12) | – | `transformation_of`; bt_audio sfx `play_script(position, script)`; 4c `func_800F7620` (the motor's rumble; `rumble`, no 4c name yet) | none | the rumble's floats passed as words [D] | – | the three sound scripts: ROM content |
| C12 | `_chbanjoctrl_entrypoint_2` (C13: the effect of mode 5) | – | 4c `hit(player, 0xD, 3)`; C11 | none | – | – | [D] `main_player` called with the actor |
| C13 | `func_80800638_chbanjoctrl` (C16) | r/w `ZoneLocal` | the rule's effect (C10, C12) | G1 | – | – | [D] the effect gets the actor through the register |
| C14 | `func_80800684_chbanjoctrl` (C3) | w `ZoneLocal` | – | none | – | the two rules (T2) | the two pointers as `CooldownRule` |
| C15 | `func_808006A8_chbanjoctrl` (C16) | r `ZoneLocal::rule` | 4c by-slot `in_class_12`, `in_class_13`, `has_transformation_in(VAN)`, the rule's condition (`stable_on_water_floor`, `high_above_water`) | **G1** | – | – | – |
| C16 | `func_80800728_chbanjoctrl` (C5: modes 4, 5) | r/w `ZoneLocal` | C15, C13; bt_core `step_timer` | G1 | the timer compared with 0.0 exactly | phases 1, 2; others nothing | – |
| C17 | `func_808007D8_chbanjoctrl` (C6) | r +0x70 bits 31..25, block | 4b-1 `territory_volume_at(block, zone - 1, 0)` [D: a fourth argument] | none | `!= -1` | – | – |
| C18 | `func_80800824_chbanjoctrl` (C21) | r block, the height | 4c velocity (`func_800F5D70`, `velocity_of`, no 4c name yet) [D: an extra argument], the by-slot `in_first_person_family` (`func_800F6720`); C6; `send_interrupt(0x18)` | none | – | – | – |
| C19 | `func_808008D8_chbanjoctrl` (C20) | – | bt_core `vec3::set` | none | – | – | O6: returns the vector |
| C20 | `func_8080091C_chbanjoctrl` (C21) | r/w block | 4c `bounds_points_of` (`func_800F586C`) [D: the two outputs travel in registers]; bt_core `is_nonzero`, `set_length`, `subtract`; `in_first_person_family`; 4c `push_from_point(player, 10, point)`, `move_to` | none | – | – | – |
| C21 | `func_80800ADC_chbanjoctrl` (C5) | – | C18, C20 | none | – | – | [D] no result |
| C22 | `func_80800B18_chbanjoctrl` (C5) | r the behaviour word's bits 15..7 (the radius), block, position | `transformation_of`; `request_hurt_sound(player, 0)`; bt_core `set`; 4c `throw_from` (`func_800F7814`, the strong form: a throw from a point) | none | the radius as a float; the cube's upper y bound is `top - 100` | – | – |
| C23 | `func_80800D04_chbanjoctrl` (C5) | r/w block y | `move_to` [D: a third argument] | none | – | – | – |
| C24 | `func_80800D50_chbanjoctrl` (C5) | r/w the word +0x58 (a timer) | bt_core `step_timer_or_expire`; 4c by-slot `func_800F56AC` (the medium, `medium_of`, no 4c name yet), `in_class_12`, `is_stable`, `send_interrupt(0x51)` | none | – | – | – |
| C25 | `func_80800DF8_chbanjoctrl` (C5) | r block | bt_core `FrameCounter::masked(4)`, `yaw_between_points`, `set_xz_direction`; 4c by-slot `shoes_worn`, `in_class_a`, `in_class_8`, `in_class_12`, `in_class_13`, `medium_of` (`func_800F56AC`), `in_climb_state`, `standing_on`, `is_noticeable`, `is_present`, `is_stable`; 4b `floor_height_between(point, 100, -100, 0)`; `send_interrupt_at_with_word(0x52, point, 1)` | none | the floor's height compared strictly with -3020 and -2980 | – | the fixed point (`D_808012F4`): ROM content |
| C26 | `func_8080102C_chbanjoctrl` (C28, C29) | r/w lifecycle bit 20 | bt_audio `remove_duck(3)`, `fade_track(0x4A, 0, 0x7D0)`, `stop_track_at_zero(0x4A)` | none | – | – | – |
| C27 | `func_80801088_chbanjoctrl` (C5) | r the radius, position | `in_first_person_family`; 4c `push_out_of_sphere(player, position, 0.0, radius)` | none | – | – | [D] no result |
| C28 | `func_808010FC_chbanjoctrl` (C5) | r/w lifecycle bit 20 | `player_position`; bt_audio `add_duck(3)`, `set_duck_scale`, `is_track_playing`, `start_track_if_free`, `fade_track`; bt_core `remap_clamped(dy, 0, 2000, 1, 0)`; C26 | none | the volume `(1 - blend) * 20000` truncated | – | – |
| C29 | `func_808011F4_chbanjoctrl` (C4) | – | C26 | none | – | – | [D] the actor through the register; no result |

**Exceptions.** O6: C19 returns the vector. O7: every mode keeps the
original's order of tests and calls (the busy tests of C25 in `||`
order). O8: none.

**G rows** (Q-4dL8-5):
- **G1** C13, C15: a zone in mode 4 or 5 whose rule was never set (the
  state changed to 4 or 5 after the first update): the original calls
  through the zeroed words +0x24 and +0x50. Reachability: no writer of
  the state in this TU after the first update; a glitch candidate.
  Domain (the case checks, Q-4dL8-5, P1-22): not reached as read.

**Reproduced (R rows):**
- **R1** C2: the mode is the yaw truncated to an `int` (the spawn's yaw
  carries it).
- **R2** C9: the launch point is built in a two-float local with a
  three-float store; the third float lands beside it and the interrupt
  reads it there. The port's `Vec3` holds the same three values.

## 3. State (ids T)

| Original | Class | Becomes |
|---|---|---|
| the actor's inline block +0x18 to +0x30 and the word +0x50 | the actor's (R-local) | `ZoneLocal` (T3); the rule in one field (Q-4dL8-23) |
| the word +0x58 (mode 9's timer) | the actor's | read and written through stage F's accessor |
| `D_80801270` (descriptor), `D_808012B8`, `D_808012F4` (points), `D_808012C4`, `D_808012D4`, `D_808012E4` (sound scripts) | initialised data | C1's descriptor; the points and scripts as ROM content (R-1.10), fields of a `ZoneTables` the triggers root holds (Q-4dL8-15 for 4b-1's triggers) |

## 4. Types (ids T)

As compiled in `workers/p4d/l8/src/player_control_zone.rs`:

- **T1 `ZoneMode(i32)`** [fixed newtype; names preferred, §1's table;
  mode 7 `CUBE_THROW`].
- **T2 `CooldownRule { HotWaterFloor, HighAboveWater }`** [fixed; O2:
  C14's one caller passes these two pairs only].
- **T3 `ZoneLocal { player_position, rule, timer, cooldown, phase }`** [preferred].
- **Named literals** [preferred; REVIEW_CRITERIA §4.1]: `HP_CHILLI_BILLI`
  (`MapId`, `maps.h`), `VAN` (4c's `TransformationMask`, the header's
  `ALLOW_VAN`).

## 5. Functions (ids F)

| Id | Original | Rust item | Kind | Contract | fixed/preferred |
|---|---|---|---|---|---|
| F1 | `_chbanjoctrl_entrypoint_0` | `zone_kind` | ported | C1 | fixed |
| F2 | `func_8080000C_chbanjoctrl` | `zone_first_update` | ported | C2 | fixed |
| F3 | `func_80800098_chbanjoctrl` | `enter_mode` | ported | C3 | fixed |
| F4 | `func_8080012C_chbanjoctrl` | `zone_removed` | ported | C4 | fixed |
| F5 | `func_80800160_chbanjoctrl` | `zone_update` | ported | C5 | fixed |
| F6 | `func_8080025C_chbanjoctrl` | `kill_plane` | ported | C6 | fixed |
| F7 | `func_808002A4_chbanjoctrl` | `angle_is_clear` | ported | C7 | fixed |
| F8 | `func_80800360_chbanjoctrl` | `nearest_clear_angle` | ported | C8 | fixed |
| F9 | `func_808003F8_chbanjoctrl` | `hot_water_launch` | ported | C9 | fixed |
| F10 | `_chbanjoctrl_entrypoint_1` | `hot_water_floor_effect` | ported | C10 | fixed |
| F11 | `func_80800544_chbanjoctrl` | `splash` | ported | C11 | fixed |
| F12 | `_chbanjoctrl_entrypoint_2` | `high_above_water_effect` | ported | C12 | fixed |
| F13 | `func_80800638_chbanjoctrl` | `set_phase` | ported | C13 | fixed |
| F14 | `func_80800684_chbanjoctrl` | `start_cooldown` | ported | C14 | fixed |
| F15 | `func_808006A8_chbanjoctrl` | `cooldown_condition` | ported | C15 | fixed |
| F16 | `func_80800728_chbanjoctrl` | `cooldown_step` | ported | C16 | fixed |
| F17 | `func_808007D8_chbanjoctrl` | `in_zone` | ported | C17 | fixed |
| F18 | `func_80800824_chbanjoctrl` | `floor_guard` | ported | C18 | fixed |
| F19 | `func_808008D8_chbanjoctrl` | `add_xz` | ported (O6) | C19 | fixed |
| F20 | `func_8080091C_chbanjoctrl` | `keep_in_bounds` | ported | C20 | fixed |
| F21 | `func_80800ADC_chbanjoctrl` | `bounded` | ported | C21 | fixed |
| F22 | `func_80800B18_chbanjoctrl` | `cube_throw` | ported | C22 | fixed |
| F23 | `func_80800D04_chbanjoctrl` | `ceiling` | ported | C23 | fixed |
| F24 | `func_80800D50_chbanjoctrl` | `sink` | ported | C24 | fixed |
| F25 | `func_80800DF8_chbanjoctrl` | `ledge_launch` | ported | C25 | fixed |
| F26 | `func_8080102C_chbanjoctrl` | `end_music` | ported | C26 | fixed |
| F27 | `func_80801088_chbanjoctrl` | `sphere_push` | ported | C27 | fixed |
| F28 | `func_808010FC_chbanjoctrl` | `music_by_height` | ported | C28 | fixed |
| F29 | `func_808011F4_chbanjoctrl` | `end_music_on_remove` | ported | C29 | fixed |

Counts: 29 originals; planned 29, merged 0, split 0, deferred 0,
dropped 0. No forwarders: the kind is reached through the registry only.

## 6. The cut

File `world/triggers/player_control_zone.rs`. No function over 80 lines
(F25, the longest, about 45).

## 7. Idioms

- **The cooldown (F13 to F16).** Phase 1: the condition (F15) moves to
  phase 2. Entering phase 2 runs the effect; if it acted, the timer is
  set to the cooldown. Phase 2: the timer steps down; at exactly 0.0 the
  condition moves to phase 2 again (the effect again), else back to 1.
- **Hot water (F2, F9).** F2 clears lifecycle bit 20 in `HP_CHILLI_BILLI`
  and sets it elsewhere; F9's launch then ends with the splash (F11)
  where the bit is set and with the hot pool's steam (wave 5) in
  Chilli Billi.
- **The class tests.** 4c's by-slot names (`in_class_12`, `in_class_13`,
  `in_class_a`, `in_class_8`, `in_climb_state`, `in_first_person_family`,
  `shoes_worn`); `func_800F6720` is the first-person family, not "in
  the air" (this plan's first form).
- **Clear angles (F7, F8).** An angle is clear when it is at least 6
  degrees from each of 0, 90, 180, 270 and at least 7 from each of 45,
  135, 225, 315 (strict `<` refuses). F8 tries `a + 1`, `a - 1`, `a + 3`,
  `a - 3`, … and returns the first clear one.
- **The box (F20).** Lower and upper bounds of the map for the player;
  x and z inset by 1200 on both sides, y only at the top. Above the top:
  clamped (moved). Per axis x then z: below the lower bound clamped with a
  push of +1 on that axis, else above the upper with −1. A non-zero push
  counts as moved; while `in_first_person_family`, the push scaled to 100 is subtracted from
  the position and the player is pushed from that point (kind 10). Moved:
  the next move leads to the clamped position.
- **The cube (F22).** The radius from the behaviour word; the player's
  position must lie in `[c - r, c + r)` on x and z and `[c - r, c + r - 100)`
  on y. The throw's point is at the cube's top over the player, moved to
  the nearer side as map_exits' square (U7's F1); 4c `throw_from` (the
  mapping's "push the camera" is this throw).
- **The ledge (F25).** Six distances 3200 to 3700 (steps of 100) on the
  line from the fixed point through the player, at height −3000; a floor
  found within 100 above and below whose height lies strictly between
  −3020 and −2980 counts; the first and the last counted distance; the
  launch to the point at their mean (both 0 when none counted).
- **The music (F28, F26).** Player above the zone: the duck 3 added once
  (bit 20), its scale `remap_clamped(dy, 0, 2000, 1, 0)`, track 0x4A
  started when it is not playing, faded to `(1 - scale) * 20000` over
  2000. Otherwise and on removal: the duck removed, the track faded out
  over 0x7D0 and stopped, the bit cleared.

## 8. Names (ids N)

| Id | Original | Name |
|---|---|---|
| N1 | the kind | `player_control_zone` (the mapping's), "zone" |
| N2 | the modes | `ZoneMode` constants [preferred] |
| N3 | the hooks at +0x24, +0x50 | `CooldownRule` |
| N4 | the functions | as §5 |

## 9. For the specification and the adapter

- **Cases:** each mode with its tests on both sides; F7 at 6 and 7
  degrees exactly, at 0 and 360; F16 with the timer stepping to 0.0
  exactly and past it; F20 on every bound and corner; F22 on the cube's
  faces; F25 with no, one and several counted distances; F28 at dy 0,
  2000 and beyond, the track playing or not; G1 as a unit test.
- **Stubs and allowed callees:** the player's queries and interrupts,
  the territory, the floor, the sense, the audio and the hot pool are
  stubs recording their arguments; bt_core's math and timers run.
- **ROM content:** the descriptor's data, the two points, the three
  sound scripts.

## 10. Considered and rejected

- **Storing two function pointers as the original:** the two pairs are
  fixed by the mode; an enum (T2) says the closed set (O2).
- **Deriving the rule from the mode at each frame:** the original keeps
  what F14 stored; the field keeps that (and G1).
- **An enum of modes with data:** the state is stage F's field; a
  newtype with constants keeps the raw value (O2).
- **The mapping's `rust_notes`: `enum PlayerControlMode` and the hooks as
  closures:** the mode is stage F's state word (any value; 1 to 12 act),
  so a newtype (T1, above); the two hook pairs are a closed set of two,
  so an enum without closures (T2), which also keeps G1 (a rule never
  set).

## 11. Open questions (ids Q)

- **Q-4dL8-23 (against 4a / stage F).** The zone keeps its condition in
  the actor's word +0x50 (stage F's target pitch) and a timer in the word
  +0x58. Planned: both in the zone's local state (T3) and the timer
  through stage F's accessor. 4a: does any framework path (the
  alternative update `func_80105834`, the rotation) write +0x50 of this
  kind? If so the original's hook would be overwritten and the port must
  keep the word.
  **Settled (2026-11-18, P3-19):** §E, Q-5c6-7 (a): the words +0x50 and +0x58 are 4a's neutral fields, each kind wrapping them in private views; the timer +0x58 goes through that accessor as planned; for +0x50 the rule's encoding in the neutral word is not applied (APPLY_C §3), so T3 keeps `rule` until it is.
  **Answered (2026-11-18, APPLY_DECISIONS #16):** T3 keeps `ZoneLocal::rule` (the kind's own view of +0x24 and +0x50; no framework write of +0x50 for this kind is known, the check is 4a's, see the unchecked item below). If 4a's plan check finds such a write, the rule's index (none, the first, the second rule of T2) goes into the neutral word through a private view.
- **Q-4dL8-16 (up-calls, continued).** (c) `_chhotwaterpoolbits_entrypoint_5`
  (`environments::hailfire_peaks::hot_pool`): `HotPoolWorld::steam_burst(
  &mut self, actor: ActorIndex, scale: f32)`, the name L5 uses too.
  **Answered (2026-11-18, P1-16):** `HotPoolWorld::steam_burst(actor, scale)` is the one name for `chhotwaterpoolbits_entrypoint_5` (R-up on the callee module's trait; `warps.md` §11).
- **Q-4dL8-15 (continued, for 4b-1's triggers root).** A `ZoneTables`
  field (the two points, the three sound scripts) filled by the loader.
  **Answered (2026-11-18, P4-04):** demand accepted; 4b-1 adds the leaves' state fields to its triggers root.
- **Q-4dL8-20 (continued; narrowed).** 4c's names now used:
  `in_class_12`, `in_class_13`, `in_class_a`, `in_class_8`,
  `in_climb_state`, `in_first_person_family`, `shoes_worn`,
  `bounds_points_of`, `throw_from`. Still without a 4c name:
  `func_800F56AC` (the medium), `func_800F5D70` (the velocity),
  `func_800F7620` (the rumble); the interrupts 0x18, 0x51, 0x52, 0x91.
  **Answered (2026-11-18, P4-08):** 4c adds the missing names under the proposed names (4c §5.1).
- **The mapping entry (`ch/banjoctrl.c`), answered here:** modes 8, 9
  and 12 are described (§1, §7: a ceiling, a sink in medium 0x19, a
  sphere push while `in_first_person_family`); mode 7 throws the player
  (not a camera push). The placement: the code is world-neutral but
  for the Chilli Billi test of mode 3, so it stays a leaf of
  `world::triggers` (the mapping's target); which maps place it is ROM
  data (§12).
- Shared: Q-4dL8-5 (G1).

## 12. Checks

- [x] The C of all 29 functions read in full; each appears once in §5.
- [x] Contract complete; G1, R1, R2 named.
- [x] Thresholds: angles, the timer, bounds, the ledge's window, the music's range in §9.
- [x] Pointers into tables: none (the hooks became T2).
- [x] Flags and closed sets: `ZoneMode`, `CooldownRule`.
- [x] No `&mut` output (F19 returns).
- [x] O9: no stop inside a store sequence.
- [x] No duplicate type (grepped `ZoneMode`, `ZoneLocal`, `CooldownRule`
      in `types.toml` and the crates); `MapId`, `TransformationMask` reused.
- [x] No function over 80 lines.
- [x] No placeholder name.
- [x] Initialised data: ROM content, no values.
- [x] No body, formula or quoted C.
- [x] Declarations compile (`src/player_control_zone.rs`, `ZoneCalls` in `src/iface4d.rs`).
- [ ] Not checked: Q-4dL8-23 (framework writes of +0x50); G1's reachability;
      the maps that place the kind (ROM data).
