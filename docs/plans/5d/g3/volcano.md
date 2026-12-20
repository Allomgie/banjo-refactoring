# Plan 5d-3 U7: `world::environments::hailfire_peaks::volcano` (from `ch/volcanobits.c`, decomp `dd255b2`)

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

Group conventions and group-wide questions: `ufo_interior.md` §0, §11.

## 1. Summary

Four kinds of the volcano. The eruption (0x424) finds the area's lava
points (cubes 0x154, at most 8) and throws a lava rock from each when its
countdown runs out (deferred to `AFTER_LOOP` with the point packed in the
argument); in the fire-side station (map 0x129) it also throws the
cutscene's rock during cutscene 0x70; inside the volcano (map 0x133) its
`ACTIVATED` starts 4c's heat (`enter_water(5)`, ended on remove). The
lava rock (0x425) spins, falls, glows (a point light) and explodes on
touch or on its fuse. The six volcano switches (0x429) each raise their
platform (`RISE`); variant 0x37 also gives the jiggy 0x3E. The platform
(0x42A) rises over the row's seconds with a camera shake, a rumble and
its shot, carries the next switch on it, sets its row's flag at the top
and moves its map mesh with it (visitor ep4).

## 2. Contract (ids C…)

Random draws (order is behaviour): C5 (one per lava point), C7 (from a
point: countdown, three velocity words, scale, two signs each with a
draw, `chance(0.6)` for the fuse, the fuse time; the cutscene's rock:
scale, two signs with draws), C11 (the brightness per frame). Stop
points: C17 converts the remapped volume (`truncate_to_i32`) after the
loop sound has started; C18 converts each vertex sum before its store.
Wraps: none (C15's frame count runs 2 → 0 and the actor goes inactive at
0; C18's sums stay in `s16`, §9).

| Id | Original | Reads / writes | Calls, in order | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `chvolcanobits_entrypoint_0`..`_3` | – | – | none | – | none | – | – | – |
| C2 | `func_80800030` (eruption first update) | block 0 | `find_cubes(0x154, 8)`; per cube: its position, `territory_point_at` → a point (countdown draw, height); the cutscene countdown | none | – | none | 0..8 cubes | the block | – |
| C3 | `func_80800170` (update) | block 0 | per point: countdown out → `defer_message(FromPoint(i))`; loop sound; map 0x129: cutscene 0x70 runs and its countdown out → `defer_message(Cutscene)`; 0x133: nothing | none | i as i16 | none | – | – | – |
| C4 | `func_8080027C` (message) | block 0; lifecycle bit 20 | `AFTER_LOOP` → F7a; `ACTIVATED` in 0x133 → `enter_water(5)`, bit 20; else 0 | none | the argument's halves | none | kinds 0, 1; others nothing | – | – |
| C5 | F7a (part of `func_8080027C`) | the point's countdown; the new rock | from a point: its position and height, countdown, spawn 0x425 (spawner this), velocity, scale, spins, fuse; cutscene: the fixed point, upward velocity, scale, spins, fuse on with sound B, fuse 2 | none | – | none | – | – | – |
| C6 | `func_8080061C` (on remove) | bit 20 | set → `leave_water` (K&R: the C passes the actor, dropped), clear | none | – | none | – | – | – |
| C7 | `func_8080065C` (rock first update) | – | – | none | – | none | – | – | – |
| C8 | `func_80800664` (rock update) | rotation, word 5, word 0 | spin by +0x54 / +0x50; flying: outside the map and falling → delete; gravity; C13; touch & 0x20 or fuse out → F10a (light radii, colour, `fade_light`, particles, sound by bit 19, `explode_at(point lowered, 0x1C)`, `start_animation(ROCK_EXPLODED)`); even frame → smoke | none | – | none | – | – | – |
| C9 | `func_8080086C` (rock on remove) | word 0 | a light → free, 0 | none | the handle (O3) | none | – | the word's bits | – |
| C10 | `func_808008A4` (rock message) | word 0 | `EXPLODED`: `destroyed_exploder`, speeds 1200..1400, fade; `ACTIVATED`: word 0 := 0; else 0 | none | – | none | – | – | – |
| C11 | `func_80800914` (K&R) | word 0 | no light → new light, radii 200 / 800; position; colour × random 0.8..1.0 | none | – | none | – | – | – |
| C12 | `func_808009A8` (switch first update) | partner | `link_partner(0x42A, kind value)`; `bind_flag(row flag)`; `deactivate_when_pressed` | none | – | none | values 0x32..0x37 | – | – |
| C13 | `func_80800A04` (switch message) | – | `SWITCH_PRESSED`: variant 0x37 → jiggy 0x3E; `RISE` to the partner; 1 (the switch's own handler not called); `PRE_DRAW`: standard pre-draw, parts 1..6 (its own on); else the switch's | none | – | none | – | – | – |
| C14 | `func_80800AEC` (platform first update) | data block 0 | the position as the sound's point | none | – | none | – | – | – |
| C15 | `func_80800B20` (platform update) | state, timer, position, partner, +0x79 bits 7..4, +0x5F | 1, 3: frames − 1, 0 → inactive; 2: countdown, eased move start → top, the partner's y; done → row flag, frames 2, `start_animation(PLATFORM_UP)`, loop stopped; else C19; then C22 | none | – | none (frames bounded) | – | – | – |
| C16 | `func_80800C5C` (platform message) | timer | `RISE`: row; shake (5.0, −5.0, 0.95 × seconds); rumble; `start_animation(RISING)`; active; timer; shot ≠ −1 → `frame_marker` shot; `ACTIVATED` → C21; else 0 | none | – | none | – | – | – |
| C17 | `func_80800D6C` (K&R) | – | loop sound at block 0's point; started → volume remap | `truncate_to_i32` (after the loop) | – | none | – | – | sound |
| C18 | `chvolcanobits_entrypoint_4` (visitor) | – | each vertex + the platform's position | `truncate_to_i32` per component, no store before the first (§7) | – | none | – | the marker → actor | – |
| C19 | `func_80800EF0` (K&R) | partner, position, top, start, +0x54, +0x79, +0x5F | link the rider (0x429, value + 1); clear position, top, start; start y − drop; the rider's offset; flag set → at top, `PLATFORM_UP`, delete; else at start, `PLATFORM_DOWN`, active, frames 2; the rider placed; loop handle 0; C22 | none | – | none | – | – | – |
| C20 | `func_80801040` (K&R) | – | layer 0 groups → `visit_mesh(value − 0x31, VolcanoPlatform(own))` | none | – | none | values 0x32..0x37 | – | – |
| C21 | `func_8080108C` (K&R) | – | the row (value − 0x32) | none | – | none | 0..5 | the row | – |

(C5 is F7's helper; 23 originals in C1 (four), C2..C4, C6..C21.)

## 3. State

Eruption: data block 0 (T2), lifecycle bit 20 (the heat). Rock: local
block (T4), the actor's spin floats +0x50 / +0x54, timer (fuse),
lifecycle bits 20 (fuse on), 19 (the cutscene's rock: other sound).
Switch: 5a-2's `Switch`, the partner (its platform). Platform: data block
0 (T6's sound point), local block (top, start), partner (the rider),
+0x54 (the rider's height offset), timer, presentation +0x79 bits 7..4.

## 4. Types (ids T…)

- **T1** `VolcanoData { platforms: Vec<PlatformRow>, rock_light_colour }`,
  `PlatformRow { seconds, drop, flag, shot: Option<i16> [O4: −1] }` (K6).
- **T2** `EruptionState { points: [LavaPoint; 8], count: u32, cutscene_countdown }`,
  `LavaPoint { point, countdown, height }`.
- **T3** `EruptionShot { FromPoint(i16), Cutscene }` with `pack` /
  `unpack -> Option` [O2: kinds 0 and 1; R-packed: two i16 in the
  argument].
- **T4** `LavaRockState { light: Option<LightRef> [O3, O4], velocity }`.
- **T5** `VolcanoSwitchState { switch }`.
- **T6** `PlatformState { top, start }`, `PlatformSoundPoint { point }`.
- **T7** `states` (rock 1, 2; platform 1, 2, 3), `literals`, `messages`.

## 5. Functions (ids F…)

Declarations: `src/hailfire_peaks/volcano.rs`.

| Id | Original | Rust item | Kind | C | fixed/preferred |
|---|---|---|---|---|---|
| F1–F4 | `chvolcanobits_entrypoint_0`..`_3` | `eruption_info`, `lava_rock_info`, `switch_info`, `platform_info` | pub fn | C1 | fixed |
| F5 | `func_80800030` | `eruption_first_update` | hook | C2 | fixed |
| F6 | `func_80800170` | `eruption_update` | hook | C3 | fixed |
| F7 | `func_8080027C` | `eruption_on_message` with `throw_rock` | hook | C4, C5 | fixed |
| F8 | `func_8080061C` | `eruption_on_remove` | hook | C6 | fixed |
| F9 | `func_8080065C` | `rock_first_update` (empty) | hook | C7 | fixed |
| F10 | `func_80800664` | `rock_update` with `rock_impact` | hook | C8 | fixed |
| F11 | `func_8080086C` | `rock_on_remove` | hook | C9 | fixed |
| F12 | `func_808008A4` | `rock_on_message` | hook | C10 | fixed |
| F13 | `func_80800914` | `rock_glow` | fn | C11 | fixed |
| F14 | `func_808009A8` | `switch_first_update` | hook | C12 | fixed |
| F15 | `func_80800A04` | `switch_on_message` | hook | C13 | fixed |
| F16 | `func_80800AEC` | `platform_first_update` (the undeclared return dropped, O6) | hook | C14 | fixed |
| F17 | `func_80800B20` | `platform_update` | hook | C15 | fixed |
| F18 | `func_80800C5C` | `platform_on_message` | hook | C16 | fixed |
| F19 | `func_80800D6C` | `platform_sound` | fn | C17 | fixed |
| F20 | `chvolcanobits_entrypoint_4` | `move_vertices(position, source, target)` (`MeshVisitor::VolcanoPlatform`) | pub fn | C18 | preferred (Q-5d3-1) |
| F21 | `func_80800EF0` | `platform_place` | fn | C19 | fixed |
| F22 | `func_80801040` | `platform_visit_mesh` (the undeclared `int` dropped, O6) | fn | C20 | fixed |
| F23 | `func_8080108C` | `platform_row -> PlatformRow` | fn | C21 | fixed |

## 6. The cut

One file, four kinds (N1: `<kind>_info`). F7's two throws share
`throw_rock` (O7: spawn, velocity, scale, spins, fuse in this order for
both; the fuse differs). F10's impact is `rock_impact`.

## 7. Idioms

- **The platform's map mesh is offset by the platform's position**: the
  platform's position is relative (cleared at set-up, the start below by
  the row's drop). The visitor adds the float position to each `s16`
  vertex and stores the sum as `s16` (a float-to-int conversion per
  component: `truncate_to_i32` then the low 16 bits — the vertex sum is
  in range; the specification keeps positions within ±32767, §9).
- **The switch carries its platform, the platform its rider**: both
  partners are found by kind value (the next switch has value + 1).
- **`SWITCH_PRESSED` does not reach the switch's own handler** (C13
  returns 1 itself).

## 8. Names (ids N…)

- **N10** `eruption`, `lava_rock`, `LavaPoint`, `EruptionShot`,
  `throw_rock`, `rock_impact`, `rock_glow`, `platform`, `PlatformRow`,
  `RISE`, `rider`, `platform_place`, `move_vertices`.

## 9. For the specification and the adapter

- C3: countdowns at their band; map 0x129 with / without the cutscene.
- C4: argument kinds 0, 1 and another; `ACTIVATED` in 0x133 / elsewhere.
- C8: the touch answer with / without 0x20; fuse on / off at the timer's
  band; outside the map rising / falling.
- C15 / C19: flag set / clear; the rider present / absent.
- C18: positions keep each vertex sum within `s16` (a sum outside is a
  conversion the C wraps through the low 16 bits; not reached).
- The adapter maps the rock's light word and the platform's two blocks.

## 10. Considered and rejected

- One `volcano` kind with a variant per role: four kinds with separate
  descriptors.
- `EruptionShot` as a plain `i32`: the C packs two halves.

## 11. Open questions (ids Q-5d3-…)

- Q-5d3-1 (U1): `MeshVisitor::VolcanoPlatform`. Q-5d3-8 (U1): the rock's
  light word. Q-5d3-10 (U1): the switch's steps. All answered in U1
  (P1-21, P2-08, P1-16).
- **Q-5d3-16 (against 4c, `enter_water` / `leave_water`).** The volcano
  uses 4c's air meter with kind 5 for its heat; `leave_water` is called
  with an extra argument (K&R). Planned with 4c's signatures, the extra
  argument dropped. Recommended: so.
  **Answered (2026-12-12, P2-28):** as planned: 4c's signatures, the
  extra K&R argument dropped [D].

## 12. Checks

- [x] All 23 functions read; each once.
- [x] Contract complete; C17's stop point; C18's conversion named.
- [x] Declarations compile.
- [ ] Not checked: the rock's movement (the standard update `func_80105834`
      moves it by its velocity; 4a's row).
