# Plan: `actors::player::input` with `buttons`, `stick`, `intents`, `rumble` (from `core2/bakey.c` (21), `core2/bastick.c` (23), `core2/bainput.c` (32), `overlays/ba/motor.c` (4); decomp `dd255b2`)

Read `lifecycle.md` §0 first (the group's cut, the questions Q-4c2-…).

## 1. Summary

What the player's controller means for the player. **Buttons** (+0x40):
the controller's history plus a lock per button (free, locked, locked for
one frame) that makes a locked button read as up. **Stick** (+0x128): the
stick's value, angle and distance after the locks, sorted into five zones
whose bounds the states set, push and pop. **Intents** (+0xA4): "the
player wants to barge, dive, enter the first person, …": a button and a
move check, with switches for six intents, two held intents with latches,
a dive cooldown. **Rumble**: the four requests of `bt_input`'s rumble on
the player's controller.

Shape: three blocks with methods; free functions for the updates and for
everything that asks other blocks or the world. `bt_input::mapping`'s
`ButtonHistory` is owned by `Buttons` (D-20; it was a heap object).

## 2. Contract (ids C…)

Stop points: B4 (a lock outside 0 to 2), K6 (the zone stack), none
elsewhere. Wraps: the stack count (u8, K6), none else. No random draw.

**Buttons (`bakey`)**

| Id | Original, callers | Reads / writes | Calls (in order) | Raw values, order | Domain, specials |
|---|---|---|---|---|---|
| B1 | `bakey_init` (the init step) | all; `fresh` 1 | `ButtonHistory::new(2)` (`func_800BD0DC`) | the history first, then the bytes (`fresh` 1, `clockwork_hold` 0, every lock `Free`) | – |
| B2 | `bakey_free` (the free step) | – | the history's free | consumes it | – |
| B3 | `bakey_getControllerIndex`, `bakey_setControllerIndex` (api, motor) | the history's controller | – | the index as it comes [O1] | – |
| B4 | `bakey_setState` (api ×3; `bykaz`) | `locks[b]`, the derived mask bit | – | `Locked` then `ForFrame` keeps `Locked` and returns the previous lock without a store; else stores; returns `previous_locks[b]` as `int` | **stop**: a lock outside 0 to 2 panics at the door (`ButtonLock::from_raw`; the callers pass 0, 1, 2: O5, the evidence is the caller list) |
| B5 | `bakey_func_80091C14` (api) | all locks | B4 for the 14 buttons in ascending order | – | – |
| B6 | `bakey_getBitfield` (api) | the mask | – | all 14 bits set | 13 locked, 14 locked |
| B7 | `bakey_func_80091964`, `bakey_func_80091C74` (api; `bykaz` ep13, ep14) | `clockwork_hold` | – | the byte as stored [O1] | – |
| B8 | `bakey_held`, `bakey_pressed`, `bakey_heldCount` (~200 callers) | `previous_locks[b]`, the history | the history | 0 / false while `previous_locks[b]` is not `Free` | each lock value |
| B9 | `bakey_released`, `bakey_newlyReleased`, `bakey_releaseCount` (no caller), `bakey_getStick` | the history | the history | ignore the locks | – |
| B10 | `bakey_func_80091940` (bainput ×2), `bakey_func_8009191C` (no caller) | the history | the history's frame count of a past state; `9191C` the history's "was pressed" with the answer dropped | **D**: both `void`; `91940` hands the callee's v0 through, the callers compare it signed (`< 9`, `< 7`); planned returning the count | – |
| B11 | `bakey_update` (the update step) | `fresh`, `locks`, `previous_locks` | the history's update; `ControlMaskStack::allows(0x40)` | when the mask disallows 0x40, `clockwork_hold` is set or `fresh` is set: `fresh` 0 and every button locked for a frame (B4 with 2); then, per button in ascending order, `previous_locks[b] := locks[b]` and a `ForFrame` lock released through B4 with 0 | each of the three conditions; a button locked |

**Stick (`bastick`)**

| Id | Original, callers | Reads / writes | Calls | Raw values, order | Domain, specials |
|---|---|---|---|---|---|
| K1 | `bastick_reset` (the init step) | all | – | value, angle, distance 0; `fresh` 1; zone `Dead`; count 0; then K5 | – |
| K2 | `bastick_update` (the update step) | `value`, `distance`, `angle`, `fresh`, the zone | `bakey_getStick`, `ControlMaskStack::allows(0x40)`, `sqrtf`, `func_80013B70` (the angle, only for a distance not 0), K4 | the value zeroed while frozen, held or fresh, or the mask disallows 0x40 (and `fresh` cleared); the distance clamped to 1.0 after the angle | distance 0, 1.0, above 1 |
| K3 | `bastick_getAngle`, `distance`, `getX`, `getY`, `getZone`, `getZonePosition`, `func_8009F1A4`, `func_8009EEF8` | the fields | – | – | – |
| K4 | `bastick_updateZone`, `bastick_calculateZonePosition` | `zones.zone`, `zones.position` | – | an if/else-if chain without an else: no match keeps the zone; the position as the original's formula | the distance at each bound and one ulp either side |
| K5 | `bastick_resetZones`, `bastick_setZoneMax`, `func_8009F258`, `func_8009F2A4` (states) | `zones.upper` | – | the bounds are code literals; `setZoneMax` indexes with any `int` | zone 0 to 4; **stop**: an index past 4 panics (the original writes beside the array into the block; no caller passes one) |
| K6 | `bastick_pushZone`, `bastick_popZone`, `__bastick_zoneCopy` (states) | `saved`, `saved_count` (`u8`, wrapping), `zones` | – | push copies `zones` to the place `count`, then `count += 1`; pop `count -= 1` (wrapping), then copies back | count 0 to 3; see the G row below |
| K7 | `bastick_func_8009F18C`, `_8009F198` (api; `bykaz`) | `frozen`, `clockwork_hold` | – | the argument's low byte [O1] | – |
| K8 | `bastick_getAngleRelativeToBanjo` (4c-4, 4d) | – | the position (`func_8009C128`, dropped value), the player's camera (`func_800A4C48`), the angle in the view (`func_800CAF00`) | – | – |

K6, category G and a stop: the third place (count 2) is `zones` itself,
so a third push copies the zones onto themselves and a pop at count 3
copies them back: reproduced (no change, the count moves). A fourth push
(count 3) writes past the block and a pop at count 0 reads past it (the
count wraps to 255): both panic with unique messages, DEVIATIONS rows,
glitch candidates (Q-4c2-9, P1-22). The rows state the case check's
traced domain: the 18 pushes and 18 pops sit in pairs in the enter and
exit hooks of the state groups, each guarded by a class test on the
previous or next state, so a visit pushes and pops once and the depth is
at most 1; not shown for transitions that skip a hook (C only, not walked;
`CASE_CHECKS_W4.md` Q-4c2-9).

**Intents (`bainput`)**

| Id | Original, callers | Reads / writes | Calls | Raw values, order | Domain, specials |
|---|---|---|---|---|---|
| I1 | `bainput_init` (the init step) | all | – | `enabled` and `armed` all bits set (-1), cooldown 0.0 | – |
| I2 | `bainput_update` (the update step) | `dive_cooldown`, `enabled` bit 6 | the frame's time, `bt_core::math::max` (`func_800F0E00`) | `max(cooldown - time, 0.0)` in this order; then bit 6 cleared | cooldown equal to the time |
| I3 | `bainput_isEnabled`, `bainput_enable`, `__bainput_isEnabled`, `__bainput_enable` (states) | `enabled`, `armed` | – | bit per id; ids 0 to 6 used | id 31; **stop**: an id ≥ 32 (the shift) panics; no caller passes one |
| I4 | `bainput_setDiveCooldown` (states) | `dive_cooldown` | – | the second argument unused | – |
| I5 | `__bainput_func_800979D8`, `bainput_should_rotate_camera_left`, `_right` | `armed` | `bakey_held` (C-left, C-right) | held: the intent switched off disarms it; returns the latch; not held: arms, false | held with the switch on and off; released |
| I6 | the 17 single intents (§5 F14) | `dive_cooldown` (dive) | `bakey_pressed` / `bakey_held` then the move check (conditions.md), in the original's order (`&&` short-circuits) | the talon torpedo: the inventory's take (`_suinv_entrypoint_0(&result, 0, 1, 0x46, 5)`, 4c-6) answers | each check true and false; the dive's cooldown 0.0 and -0.0 |
| I7 | `bainput_func_80097B28`, `_80097B4C` | – | `bakey_heldCount(R)` | `>= 7`, `>= 9` | 6, 7, 8, 9 |
| I8 | `bainput_func_80097C7C`, `_80097D28` (4c-5 `1E6B900` ×2 (one K&R), `ba/deathmatch`) | – | `is_noticeable`; bit 6 (on → false); `C7C` only: `input_frozen` (api `func_800F8004`), `ControlMaskStack::allows(0x40)`; then `bakey_newlyReleased(R)`, B10 with 1 | `< 9` / `< 7` signed | the count 6 to 9; bit 6 on (the first frame) |

**Rumble (`ba/motor`)**

| Id | Original, callers | Reads / writes | Calls | Raw values, order | Domain, specials |
|---|---|---|---|---|---|
| M1 | `_bamotor_entrypoint_0` … `_3` (firstp, egg proximity; hit reaction, buster, fly, die, api; T-rex; drill) | – | the controller index (B3), then `bt_input`'s `request_constant`, `request`, `force`, `schedule_envelope` (`func_80018820`, `187B4`, `187E8`, `18854`) on that channel | the parameters are declared `s32` and carry the floats' bits (the callers pass float literals in the integer registers); planned as `f32` | – |

Exceptions: none to O6 (`stick()` returns the pair). O7: B11's order
(locks, latch, release) is the original's.

## 3. State (ids T…)

| Original | Class | Becomes |
|---|---|---|
| block +0x40 (`BaKey`, 0x24 bytes) | game state; +0x00 a heap object | `Buttons` (T1) owning a `ButtonHistory` |
| +0x04 of `BaKey` (the mask of locked buttons) | derived from the locks (B4 keeps it in step) | no field (preferred, Q-4c2-13): `all_locked` computes it |
| block +0x128 (`BaStick`, 0x68 bytes) | game state | `Stick` (T3) |
| block +0xA4 (`BaInput`, 0xC bytes) | game state | `ActionInput` (T5) |

## 4. Types (ids T…)

Declarations: `workers/p4c/g2/src/g2/input.rs`, `traits.rs`.

- **T1 [fixed]** `Buttons { history, fresh: bool, clockwork_hold: u8,
  locks: [ButtonLock; 14], previous_locks: [ButtonLock; 14] }`. `fresh`
  [O1 does not apply: the init stores 1, the update 0]; `clockwork_hold`
  [O1: the setter stores its argument].
- **T2 [fixed]** `ButtonLock` enum `Free`, `Locked`, `ForFrame` [O2:
  closed; the callers pass literals]; `from_raw(i32)` at the door (B4).
- **T3 [fixed]** `Stick` with `saved: [StickZones; 2]`, `zones`, `value`,
  `angle`, `distance`, `frozen: u8`, `clockwork_hold: u8`, `saved_count:
  u8`, `fresh: bool`; `StickZones { position, zone, upper: [f32; 5] }`.
- **T4 [fixed]** `StickZone` enum 0 to 4 [O2: closed, literals].
- **T5 [fixed]** `ActionInput { enabled: u32, armed: u32, dive_cooldown:
  f32 }` [O3: bit sets indexed by `PlayerIntentId`, T14].
- **T14 [fixed]** `PlayerIntentId` constants (`types.rs`).
- **T6 [fixed]** `Intent` (interface, completed with the 19 intents) and
  `MoveCheck` (`traits.rs`).
- **T7 [preferred]** `RTap { Nine, Seven }`; `RumbleRequest` (four
  variants, `f32` fields; Q-4c2-2).
- **T8 [preferred]** `IntentBounds`.

## 5. Functions (ids F…)

| Id | Original(s) | Rust item | Kind | Contract row | |
|---|---|---|---|---|---|
| F1 | `bakey_init` | `Buttons::new` | ported | B1 | fixed |
| F2 | `bakey_free` | `Buttons::free(self)` | ported | B2 | fixed |
| F3 | `bakey_getControllerIndex`, `bakey_setControllerIndex` | `Buttons::{controller, set_controller}` | ported | B3 | fixed |
| F4 | `bakey_setState`, `bakey_func_80091C14`, `bakey_getBitfield` | `Buttons::{set_lock, lock_all, all_locked}` | ported | B4–B6 | fixed |
| F5 | `bakey_func_80091964`, `bakey_func_80091C74` | `Buttons::{clockwork_hold, set_clockwork_hold}` | ported | B7 | fixed |
| F6 | `bakey_held`, `pressed`, `heldCount`, `released`, `newlyReleased`, `releaseCount`, `getStick` | `Buttons::{held, pressed, held_frames, released, just_released, released_frames, stick}` | ported | B8, B9 | fixed |
| F7 | `bakey_func_80091940`, `bakey_func_8009191C` | `Buttons::{state_frames, was_pressed}` | ported | B10 | fixed |
| F8 | `bakey_update` | `update_buttons(world, player)` | ported | B11 | fixed |
| F9 | `bakey_getStructSize`, `bakey_defrag`, `bastick_getStructSize`, `bainput_getStructSize` | – | dropped (D-20) | – | fixed |
| F10 | `bastick_reset`, `bastick_update` | `Stick::reset`, `update_stick(world, player)` | ported | K1, K2 | fixed |
| F11 | `bastick_getAngle`, `distance`, `getX`, `getY`, `getZone`, `getZonePosition`, `func_8009F1A4`, `func_8009EEF8` | `Stick::{angle, distance, x, y, zone, zone_position, is_frozen, clockwork_hold}` | ported | K3 | fixed |
| F12 | `bastick_updateZone`, `bastick_calculateZonePosition` | `Stick::update_zone` (private), `zone_position(distance, lower, upper)` | ported | K4 | fixed |
| F13 | `bastick_resetZones`, `setZoneMax`, `func_8009F258`, `func_8009F2A4`, `pushZone`, `popZone`, `__bastick_zoneCopy`, `func_8009F18C`, `func_8009F198` | `Stick::{reset_zones, set_zone_max, set_three_zones, set_three_zones_wide, push_zones, pop_zones, set_frozen, set_clockwork_hold}`; the copy is a `Copy` assignment (merged) | ported | K5–K7 | fixed |
| F13a | `bastick_getAngleRelativeToBanjo` | `stick_angle_in_view(world, player) -> f32` | ported | K8 | fixed |
| F14 | `bainput_should_beak_barge`, `_beak_bust`, `_enter_first_person`, `_exit_first_person`, `_poop_egg`, `_shoot_egg`, `_feathery_flap`, `_flap_flip`, `_dive`, `_trot`, `_wonderwing`, `_rotate_camera_left`, `_rotate_camera_right`, `bainput_func_80097DF4`, `97E74`, `97EC8`, `97F08`, `97FB8`, `8009803C` | `wants(world, player, intent: Intent) -> bool`; one private function per intent (preferred) | merged into one entry (interface) | I5, I6 | fixed |
| F15 | `__bainput_func_800979D8` | `held_intent` (private) | ported | I5 | fixed |
| F16 | `bainput_init`, `bainput_update`, `isEnabled`, `enable`, `__isEnabled`, `__enable`, `setDiveCooldown` | `ActionInput::{new, is_enabled, enable, is_armed, arm, set_dive_cooldown}`, `update_intents` | ported | I1–I4 | fixed |
| F17 | `bainput_func_80097B28`, `_80097B4C` | `holds_r(world, player, frames: u32)` (the trait's `holds_r` is 9) | ported | I7 | fixed |
| F18 | `bainput_func_80097C7C`, `_80097D28` | `tapped_r(world, player, tap: RTap)` (the trait's door maps 9 and 7, Q-4c2-1) | ported | I8 | fixed |
| F19 | `_bamotor_entrypoint_0` … `_3` | `rumble(world, player, RumbleRequest)`, one variant per motor entry: ep0 `Constant`, ep1 `Fading { start, end, duration }` (its three floats are `bt_input`'s `func_800187B4`'s: confirmed, P1-09), ep2 `Forced`, ep3 `Envelope`; `PlayerInputWorld::rumble(player, request)` is the one door, every caller (4c-4, 4c-5, 4d, wave 5) passes the request (P1-09) | merged | M1 | fixed |

Counts: bakey 21 (19 ported, 2 dropped), bastick 23 (22, 1), bainput 32
(31, 1), motor 4 = 80.

## 6. The cut

Files `input.rs` (the bounds, `PlayerInputWorld`'s items),
`input/buttons.rs`, `input/stick.rs`, `input/intents.rs`,
`input/rumble.rs`, `input/conditions.rs` (conditions.md). No function is
long; F14's 19 intents are one small private function each and a match.

## 7. Idioms

- B8: the queries read `previous_locks`, not `locks`: a lock set this
  frame takes effect after the next update. Do not "fix".
- B4: the mask is kept in step by every store; derived here (T1).
- K4: the zone chain has no else; a distance that matches no bound keeps
  the old zone.
- I8: `tapped_r` is false while bit 6 **is** on (the init sets it, every
  update clears it: the first frame of a new player).
- M1: the floats travel in integer registers; they are floats.

## 8. Names (ids N…)

- **N1** `clockwork_hold` (`BaKey` +0x09 and `BaStick` +0x65; the
  interface's `byte_09`, `byte_65`): `ba/bykaz` sets both with the flag
  0x34 during the clockwork Kazooie's launch.
- **N2** `fresh` (+0x08, +0x67), `frozen` (+0x64), `saved`,
  `saved_count`.
- **N3** `ButtonLock::{Free, Locked, ForFrame}`; `StickZone::{Dead,
  First, Second, Third, Fourth}`.
- **N4** `set_three_zones`, `set_three_zones_wide` (`9F258`, `9F2A4`: the
  three-zone layouts of the states) (P).
- **N5** `PlayerIntentId::R_TAP_BLOCKED` (6), `FIRST_PERSON_3` (3, no
  reader) (P).
- **N6** `Intent` variants named by the moves (`AirFlap` `97DF4`, `Glide`
  `97E74`, `PackWhack` `97EC8`, `RatATatRap` `97F08`, `WingWhack` `97FB8`,
  `TalonTorpedo` `8009803C`).

## 9. For the specification and the adapter

- B4: every pair (old, new) of 0 to 2; B11 with each condition; B8 with
  each lock.
- K2: the distance 0, 1.0 and above; frozen, held, fresh; K4 each bound
  ±1 ulp; K6 counts 0 to 3 (the panics as `should_panic` unit tests).
- I2: cooldown equal to the frame time and below.
- I5: held/released with the switch on and off over two frames.
- I7: 6 to 9 frames; I8: 6 to 9, bit 6 on and off, each refusal.
- Adapter: `Buttons::history` maps to the heap object (the adapter
  derives the pointer); the mask +0x04 is derived from the locks.
- The rumble stubs log the four floats as the original's bits (o32).

## 10. Considered and rejected

- A mask field kept beside the locks (two representations of one fact).
- `wants` as 19 trait methods: the interface fixes the enum.
- `RumbleRequest` as four free functions, or the interface's two doors
  `rumble` and `rumble_fading` (with `fade: i32`): one request type and one
  door (P1-09).

## 11. Open questions (ids Q…)

Q-4c2-1, -2, -9, -13 (§0.4), Q-4c2-12 (names).

## 12. Checks

- [x] C read in full; the 80 functions appear once.
- [x] Stop points (B4, K5, K6, I3), wraps (K6) filled.
- [x] Specials in §9.
- [x] O1, O2, O3, O5 cited.
- [x] No duplicate type (`ButtonHistory`, `ControllerButton` are
  `bt_input`'s).
- [x] Declarations compile.
- [ ] Not checked: `bt_input`'s `ButtonHistory` method names for B8–B10
  (the porter maps them).
