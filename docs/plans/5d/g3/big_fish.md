# Plan 5d-3 U3: `world::environments::jolly_rogers_lagoon::{big_fish, fish_school}` (from `ch/toothyfish.c`, `ch/lagoon/fish.c`, decomp `dd255b2`)

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

Group conventions and group-wide questions: `ufo_interior.md` §0, §11.

## 1. Summary

`big_fish`: the big fish of the lagoon (kind 0x30F) swims its path with
five teeth. Eggs that touch it while it is drawn score points on the tooth
their surface names (grenades also on the neighbours); at 30 a tooth is
knocked out (deferred to `AFTER_LOOP`: the loose tooth 0x310, flag
0x4F6 + n). Without teeth the mouth stays open: it keeps the player out
of the mouth sphere and swallows the one inside into the map inside the
fish; coming back, the player is placed before the mouth and walks off.
The loose tooth tumbles, spins and settles on the floor. `fish_school`
(0x31F): one actor owning a school of small fish in its data block; the
actor drifts along the territory's routes, each fish steers to its own
target around it and flees a fast player, half the school per frame.

## 2. Contract (ids C…)

Random draws (number and order are behaviour): C3 and C16 (the emitter
kind, then its parameters), C8 (bubbles: `chance(0.03)`, in state 2 also
`chance(0.1)`), C15 (one per state 2 / 4), C18 (per state: `chance(0.2)`
for bubbles; state 3 two more `chance(0.1)` with draws), C20 (per fish:
two angles, a distance, scale, model, three target words), C26a (two
`chance(0.2)` with draws), C26b (per fish on its frame `chance(0.02)` with
three draws), C29 (two draws). Float-to-int: C3 and C16 convert heights
and angles (`truncate_to_i32`) after the emitter is taken; C27 passes the
model id from the kind's table (no conversion).

| Id | Original | Reads / writes | Calls, in order | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `func_80800000_chtoothyfish` (first update) | block 0: `tooth_gone` from flags, damage 0, wobble 0, +0x2C, `swim_factor` 1; ids bits 31..21 the section | flags 0x4F6..; none left → C2(MOUTH_OPEN); `section_of` | none | flag answers as stored | none | – | +0x2C (O10) | – |
| C2 | `func_808000E8` (K&R; `play_animation` called without arguments: category D, actor and state passed) | state | another state: `play_animation(state)`; 2: sound, `start_track(0xE)`; 3: sound, `start_track(0x10)` (3 falls into 4: nothing) | none | – | none | 1 to 6; C6 passes two extra arguments (dropped) | – | – |
| C3 | `func_80800188` | – | random emitter kind 0..5, its run at a point, height, speeds, angles, `run_emitter` | `truncate_to_i32` ×3 after the emitter is taken | – | none | positions finite | – | the emitter |
| C4 | `func_808002DC` | activity bit 12 | drawn: bone 0xA's point, two timed sound tables | none | – | none | – | – | sounds |
| C5 | `func_80800350` | damage, wobble; behaviour bit 29 | damage ≥ 30: `defer_message(tooth)`, bit 29; else sound, wobble 1 | none | – | none | tooth 0..4 | – | – |
| C6 | `func_808003D4` (extra arguments at C2) | `teeth_left` | count; changed: C2(HURT) or C2(LAST_TOOTH_OUT); stored | none | the count as u8 | none | – | – | – |
| C7 | `func_80800470` (on remove) | – | state 6 → C2(SWALLOWED) | none | – | none | – | – | – |
| C8 | `func_808004A4` (update and alternative update) | block 0, local word 3, lifecycle bits 19, 20, rotation, state | F8a (prop flag by bit 19; swim factor ramp; speed; path; turn); F8b (bones 90 − i of the model part 5, the decaying wobble); bit 29 → C6; states 2, 3 (`has_passed`), 4 (F8c: deflect, `player_within` and not form 3 → camera pose stored, `go_to_map(0xF8, 1, yaw + 180)`, bit 20, push, SWALLOWED), 5 (far → MOUTH_OPEN), 6 (factor 0); C4; drawn: bubbles by chance at bone 6 | none (C3's) | – | none | – | – | the map change |
| C9 | `func_80800908` | – | – | none | – | none | the surface's flags word (any) | – | – |
| C10 | `func_8080096C` | damage, wobble | drawn and an egg (`EggHit::of`), the egg's owner is this actor: the tooth of its surface; points; grenade: neighbours whose tooth is not out (+10, wobble 0.5, at 30 deferred); tooth not out → C5 | none | – | **damage `wrapping_add`** (u8 field; 30 points on a tooth at 250 would wrap: the field is read with `>= 30` only after) | egg kinds 0x26C..0x26F; others no score | the egg marker → actor id | – |
| C11 | `func_80800B68` (message) | lifecycle bits 19, 20, presentation +0x79, timer | `MAP_LOADED` (0x49, P1-02) after a swallow (bit 20): F11a (the player placed, the walk with `NotifyMarker`, the shot); `PLAYER_NOTICE` → bit 19 clear; `TOUCHED` → C10, 1; `AFTER_LOOP` → C17, 1; `PRE_DRAW` → standard pre-draw, parts 3..7 by `tooth_gone`, 1 | none | – | none | – | – | – |
| C12 | `chtoothyfish_entrypoint_0` | – | – | none | – | none | – | – | – |
| C13 | `func_80800E04` (tooth first update) | position, scale, rotation, block | the fish (partner); bone of the tooth; sound; the fish's scale and angles; thrown 3000 from the fish; speeds; model 0x73A + tooth | none | – | none | tooth 0..4 | partner → actor | – |
| C14 | `func_80800EDC` (tooth on remove) | – | – | none | – | none | – | – | – |
| C15 | `func_80800EE4` | state | `start_animation`; 2, 4: a random pitch target | none | – | none | 1..5 | – | – |
| C16 | `func_80800F6C` | – | as C3 without angles | `truncate_to_i32` after the emitter | – | none | – | – | – |
| C17 | `func_80801588` | flag, `tooth_gone` | spawn 0x310 with the fish as spawner; set 0x4F6 + tooth; partner and tooth index on the tooth | none | – | none | tooth 0..4 | – | – |
| C18 | `func_8080106C` (tooth update, 100 lines) | position, rotation, block | 1: F18a, spin, to FALLING below −50; 2: F18a, F18b(20) / turn / move; 3: F18a, drift, F18b(50), turns, random targets; 4, 5: settle; all: bubbles by chance | none | – | none | – | – | – |
| C19 | `chtoothyfish_entrypoint_1` | – | – | none | – | none | – | – | – |
| C20 | `func_80800000_chlagoonfish` | block 0 (made), each fish | per fish: random direction and distance, scale, model 0..2, target | none | – | none | count 0..n | the block's size | – |
| C21 | `func_808001A0` (first update) | ids bits 31..21, local words 3, 7 | variant < 0x33 → delete; count; C20; C29(1); radius; section (as a float) | none | – | none | – | – | – |
| C22 | `func_80800240`, wrapper `func_80800264` | block 0 | free | none | – | none | – | – | – |
| C23 | `func_80800284` | – | turn and move (4a); touch mask & 0x24 and not RETURNING → C29(2) | none | – | none | – | – | – |
| C24 | `func_808002F8` | territory bits 9..4 | the route 200 ahead (two tests) | none | route + 1 as 6 bits | none | – | – | – |
| C25 | `func_8080038C` (update, 100 lines) | as C26a, C26b | block missing → C20; F26a; parity; player velocity; per fish F26b | none | – | none | – | – | – |
| C26 | `func_80800908` (draw) | – | per fish: its model at its pose (rotation: pitch, yaw, turn) | none | – | none | – | – | the draw |
| C27 | `func_808009FC` | local words 0..2 | the route's point | none | – | none | – | – | – |
| C28 | `func_80800A44` | state | 1: random target angles; 2: C27; `start_animation` | none | – | none | 1, 2 | – | – |
| C29 | `func_80800AE0` (message) | model | `ACTIVATED`: level 0x15 → `set_model(0x698)` | none | – | none | – | – | – |
| C30 | `chlagoonfish_entrypoint_0` | – | – | none | – | none | – | – | – |

(C-ids for `fish_school` follow the F-ids F20..F31; C22 covers two
originals.)

## 3. State

Big fish: data block 0 (T1), local word 3 (T2), lifecycle bits 19
(`player_passing`), 20 (swallowed), behaviour bit 29 (`counting`),
activity bit 12 (4a's `frame_flag`: drawn), presentation +0x79 bits 7..4.
Tooth: local block (T5), partner (the fish), ids bits 31..21 (the tooth).
School: data block 0 (T8), local block (T9), ids bits 31..21 (the count),
territory bits 9..4 (the route).

## 4. Types (ids T…)

- **T1** `BigFishState { camera_position, camera_rotation, wobble: [f32;5],
  swim_factor, tooth_gone: [bool;5] [O1], damage: [u8;5] [wraps], teeth_left }`.
- **T2** `BigFishLocal { swim_speed }`. **T3** `states` 1..6.
- **T4** `EggHit { Plain, Fire, Ice, Grenade }` with `of(ActorId) ->
  Option<EggHit>` and `points()` [O2: the closed set of the switch; every
  other kind scores 0].
- **T5** `LooseToothState { floor, velocity, gravity }`; **T6** `tooth_states` 1..5.
- **T7** `SchoolFish { position, pitch, yaw, turn, target, scale, speed,
  model }`; **T8** `FishSchool { fish: Vec<SchoolFish> }` (R-block: the
  block's size is the count); **T9** `FishSchoolLocal { route_point,
  radius, section: f32 }`; **T10** `states` 1, 2.

## 5. Functions (ids F…)

Declarations: `src/jolly_rogers_lagoon/big_fish.rs`, `fish_school.rs`.

| Id | Original | Rust item | Kind | C | fixed/preferred |
|---|---|---|---|---|---|
| F1 | `func_80800000_chtoothyfish` | `first_update` | hook | C1 | fixed |
| F2 | `func_808000E8` | `enter_state` | fn | C2 | fixed |
| F3 | `func_80800188` | `bubbles` | fn | C3 | fixed |
| F4 | `func_808002DC` | `mouth_sounds` | fn | C4 | fixed |
| F5 | `func_80800350` | `tooth_hit` | fn | C5 | fixed |
| F6 | `func_808003D4` | `count_teeth` | fn | C6 | fixed |
| F7 | `func_80800470` | `on_remove` | hook | C7 | fixed |
| F8 | `func_808004A4` | `update` with `swim`, `wobble_teeth`, `swallow_check` | hook | C8 | fixed |
| F9 | `func_80800908` | `tooth_of_surface(flags) -> Option<usize>` [O5: −1 is none] | fn | C9 | fixed |
| F10 | `func_8080096C` | `score_egg(world, actor, egg)` | fn | C10 | fixed |
| F11 | `func_80800B68` | `on_message` with `spit_out` | hook | C11 | fixed |
| F12 | `chtoothyfish_entrypoint_0` | `fish_info` / `fish_entry` | pub fn | C12 | fixed |
| F13 | `func_80800E04` | `tooth_first_update` | hook | C13 | fixed |
| F14 | `func_80800EDC` | `tooth_on_remove` (empty, kept: the descriptor names it) | hook | C14 | fixed |
| F15 | `func_80800EE4` | `tooth_enter_state` | fn | C15 | fixed |
| F16 | `func_80800F6C` | `tooth_bubbles` | fn | C16 | fixed |
| F17 | `func_80801588` | `knock_out` | fn | C17 | fixed |
| F18 | `func_8080106C` | `tooth_update` with `tooth_drag`, `tooth_floor_step` | hook | C18 | fixed |
| F19 | `chtoothyfish_entrypoint_1` | `tooth_info` / `tooth_entry` | pub fn | C19 | fixed |
| F20 | `func_80800000_chlagoonfish` | `make_school` | fn | C20 | fixed |
| F21 | `func_808001A0` | `first_update` | hook | C21 | fixed |
| F22 | `func_80800240`, `func_80800264` | `free_school` (the wrapper merged, §6.7) | hook | C22 | fixed |
| F23 | `func_80800284` | `steer` | fn | C23 | fixed |
| F24 | `func_808002F8` | `find_route -> bool` | fn | C24 | fixed |
| F25 | `func_8080038C` | `update` with `move_school`, `move_fish` | hook | C25 | fixed |
| F26 | `func_80800908` | `draw` | hook | C26 | fixed |
| F27 | `func_808009FC` | `take_route_point` | fn | C27 | fixed |
| F28 | `func_80800A44` | `enter_state` | fn | C28 | fixed |
| F29 | `func_80800AE0` | `on_message` | hook | C29 | fixed |
| F30 | `chlagoonfish_entrypoint_0` | `info` / `entry` | pub fn | C30 | fixed |

(30 rows, 31 originals: F22 holds two.)

## 6. The cut

Two files. F8 (81 lines): `swim`, `wobble_teeth`, `swallow_check` (O7:
prop flag, swim, wobble, count, state, sounds, bubbles in the C's order).
F18 (100 lines): `tooth_drag` (the shared drag and gravity step of states
1 to 3: first in each arm, O7 checked) and `tooth_floor_step` (the floor
test with the margin 20 or 50 × scale; O7: the same two branches).
F25 (100 lines): `move_school` (states 1, 2) and `move_fish` (one fish;
seven parameters at most: world, actor, index, delta, player speed,
player point, parity).

## 7. Idioms

- **The yaw's turn speed is the model's roll.** F26 reads pitch, yaw and
  turn speed as the rotation vector; kept.
- **The count and the tooth live in the ids' high field** that the kit
  uses for the section (bits 31..21); the fish writes its section there,
  the school its count, the tooth its index.
- **The egg's owner** (`_sueggmove_entrypoint_1`) must be this fish's
  marker: an egg aimed at another actor scores nothing.

## 8. Names (ids N…)

- **N6** `swim_factor`, `tooth_gone`, `damage`, `wobble`, `teeth_left`,
  `counting`, `player_passing`, `EggHit`, `knock_out`, `score_egg`,
  `spit_out`, `swallow_check`; `SchoolFish`, `route_point`, `radius`,
  `move_fish`, `find_route`.

## 9. For the specification and the adapter

- C10: each egg kind and a non-egg; the egg's owner another actor; the
  surface flags of each tooth and none; grenade at tooth 0 and 4 (one
  neighbour) and 1..3; a neighbour already out; damage 29 / 30.
- C8 F8c: `player_within` true with the form 3 (no swallow) and another.
- C18: the floor found above / below the margin; no floor.
- C25: odd / even frames, the player fast / slow; speed at 400 × scale.
- The adapter derives `FishSchool` from the block (count × 0x30 bytes,
  the three padding bytes per fish, O10) and +0x2C of the big fish.

## 10. Considered and rejected

- `[Option<u8>; 5]` for damage and gone: the C keeps both arrays and
  tests them separately.
- One `enter_state` for fish and tooth: different kinds, different set-ups.

## 11. Open questions (ids Q-5d3-…)

- **Q-5d3-12 (against 4b-2 / 4a, R-up).** The school's routes
  (`func_800CC338`, `func_800CC63C`), the level byte `D_8012762C` and the
  touch answer `func_8010B990` are demand rows in `FishSchoolCalls`; the
  big fish's map change `_gcgoto_entrypoint_5` and push `func_80090358` in
  `BigFishCalls`. Recommended: the owners name them (R-up).
  **Answered (2026-12-12, P2-26):** as planned: the names go into 4b's
  blocks as (P), the fish school's demand rows (R-up) (wave-4 change:
  work item W-8).
- **Q-5d3-13.** The big fish stores the camera's pose in its block before
  the swallow; no reader in the group. Kept as fields (O10 for the
  adapter); recommended: whoever reads it (the map inside the fish, 5c-5)
  says so.
  **Answered (2026-12-12, P2-06):** as planned: the fields stay until a
  reader says so.

## 12. Checks

- [x] All 31 functions read; each once in §5.
- [x] Contract complete; stop points (C3, C16) and the damage wrap named.
- [x] Long functions have helpers (F8, F18, F25); O7 checked.
- [x] Declarations compile.
- [ ] Not checked: the assembly of the K&R calls (C2's register pass-through
      is the decompiler's reading).
