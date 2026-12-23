# Plan 5d-3 U3: `bt_game_content::world::environments::jolly_rogers_lagoon::big_fish`, `bt_game_content::world::environments::jolly_rogers_lagoon::fish_school` (from `ch/toothyfish.c`, `ch/lagoon/fish.c`, decomp `dd255b2`)

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

> **Plan check 5d-3 (2026-12-23):** heading and originals named in full
> (tool 31 = plan 31); §2.1 (new) gives main's items, `ufo_interior.md`
> §0.4 the group's. Corrected against the original: C3 and C16 (the draw
> is a number of particles, not a kind), C8 (the party's mode, not a form;
> the radii are converted), C10 (the marker the egg hit, not its owner),
> C18 (bubbles in states 1 to 3 only), C21 and C24 (word 3 is a speed,
> the territory's volume, not a route). Record:
> `claude-workspace/wave5/coord/plancheck/PC_5d-3.md`.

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
actor drifts through the volumes of its territory, each fish steers to its own
target around it and flees a fast player, half the school per frame.

## 2. Contract (ids C…)

Random draws (number and order are behaviour): C3 and C16 (one
`next_int_in(0, 5)`: how many particles; the emitter draws its own), C8 (bubbles: `chance(0.03)`, in state 2 also
`chance(0.1)`), C15 (one per state 2 / 4), C18 (per state: `chance(0.2)`
for bubbles, last in states 1 and 2; in state 3 after two `chance(0.1)`
with draws; none in 4 and 5), C20 (per fish:
two angles, a distance, scale, model, three target words), C25's F26a (two
`next_unit() < 0.2`, a draw each), its F26b (per fish on its frame `next_unit() < 0.02` with
three draws), C28 (two draws). Float-to-int: C3 converts a height and two angles,
C16 a height (`truncate_to_i32`), after the emitter's script has run; C8
converts the two radii it passes to `player_within` (after the keep-out
in state 4).

| Id | Original | Reads / writes | Calls, in order | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `func_80800000_chtoothyfish` (first update) | block 0: `tooth_gone` from flags, damage 0, wobble 0, the word at +0x2C 0, `swim_factor` 1; `kind_value` the section | per tooth: flag 0x4F6 + i, damage, wobble; none left → C2(MOUTH_OPEN); `section_of` | none | flag answers as stored | none | – | +0x2C (O10) | – |
| C2 | `func_808000E8_chtoothyfish` (K&R; `play_animation` called without arguments: category D, actor and state passed) | state | only for another state: `play_animation(state)`; 2: one-shot, `start_track(0xE)`; 3: one-shot, `start_track(0x10)`; others nothing more | none | – | none | 1 to 6; C6 passes two extra arguments (dropped) | – | – |
| C3 | `func_80800188_chtoothyfish` | – | `next_int_in(0, 5)` particles: `add_emitter(count)`, `run_particle_script` at the point, `set_emitter_max_y(point y + offset)`, the size ranges × scale, `VelocityCone` (yaw ± 75), `spawn_particles(emitter, count)` | `truncate_to_i32` ×3 (max y, the two yaws) after the script ran | – | none | positions finite | – | the emitter |
| C4 | `func_808002DC_chtoothyfish` | activity bit 12 | drawn: `drawn_point(own, 0xA)`, two `play_one_shot_at_any` with their time tables | none | no point: the C plays at an unset stack value ([D]) | none | – | – | sounds |
| C5 | `func_80800350_chtoothyfish` | damage, wobble; behaviour bit 29 | damage ≥ 30: `defer_message(tooth)`, bit 29; else sound, wobble 1 | none | – | none | tooth 0..4 | – | – |
| C6 | `func_808003D4_chtoothyfish` (extra arguments at C2) | `teeth_left` | count; changed: C2(HURT) or C2(LAST_TOOTH_OUT); stored | none | the count as u8 | none | – | – | – |
| C7 | `func_80800470_chtoothyfish` (on remove) | – | state 6 → C2(SWALLOWED) | none | – | none | – | – | – |
| C8 | `func_808004A4_chtoothyfish` (update and alternative update) | block 0, local word 3, lifecycle bits 19, 20, rotation, state | F8a (prop flag off with bit 19, else on and the swim factor + 0.3 × dt below 1; the speed = factor × 200, `set_path_speed`, `follow_path`; pitch 0, yaw a tenth of the way); F8b (`bone_overrides_of(own, 5)`: the wobble × −0.9 while above 0.005, `add_bone_override(90 − i)`); bit 29 → C6; states 2 → 1 (`has_passed` 0.999), 3 → 4 (0.25), 4 (F8c: `keep_out_of_sphere`, `player_within` and `Party::mode()` not 3 → camera pose stored, `warp_with_camera_at_player_height(0xF8, 1, yaw + 180)`, bit 20, `main_player_drone_walk_sequence(position, 4.0, 0, 0)`, SWALLOWED), 5 (the player outside the wider sphere → MOUTH_OPEN), 6 (factor 0); C4; drawn: `chance(0.03)` or (state 2 and `chance(0.1)`) → C3 at `drawn_point(own, 6)` | `truncate_to_i32` of the radius (state 4 after the keep-out; state 5); C3's | – | none | – | – | the map change |
| C9 | `func_80800908_chtoothyfish` | – | – | none | – | none | the surface's flags word (any) | – | – |
| C10 | `func_8080096C_chtoothyfish` | damage, wobble | drawn and an egg (`EggHit::of`) and `egg_hit_marker(egg)` is the own marker: the tooth of `egg_surface(egg)`; its points; grenade: each neighbour whose tooth is not out (+10, wobble 0.5, at 30 `defer_message`); this tooth not out → C5 | none | – | **damage `wrapping_add`** (u8 field; 30 points on a tooth at 250 would wrap: the field is read with `>= 30` only after) | egg kinds 0x26C..0x26F; others no score | the egg marker → actor id | – |
| C11 | `func_80800B68_chtoothyfish` (message) | lifecycle bits 19, 20, `kind_index`, timer | `MAP_LOADED` (0x49, P1-02) after a swallow (bit 20): F11a (`place_and_orient(0.73)`, `sync_marker_rotation`; the main player: `lifecycle::place` and `set_rotation` 150 × scale before the mouth, `force_state(5)`, `reset_walk`, `retarget_walk`, `set_pass_through(1)`, `set_rest_on_arrival(1)`, `set_on_arrival(notice hook, own)`, `walk_to(350 × scale before, WalkPace::Duration(2.0))`; factor 0, `kind_index` 15, bit 20 off, bit 19 on, timer 5; `main_enter_pod_with_node_camera(own, None, 0x2E, 0xA4C)`), 1 in all cases; `PLAYER_NOTICE` → bit 19 clear, 1; `TOUCHED` → C10, 1; `AFTER_LOOP` → C17, 1; `PRE_DRAW` → standard pre-draw, parts 3..7 by `tooth_gone`, 1; else 0 | none | – | none | – | – | – |
| C12 | `chtoothyfish_entrypoint_0` | – | – | none | – | none | – | – | – |
| C13 | `func_80800E04_chtoothyfish` (tooth first update) | position, scale, rotation, block | the fish (partner); `drawn_point(partner, tooth + 4)` as position; one-shot; the fish's scale, roll and pitch; the velocity 3000 away from the fish, up 200, gravity −1000; `set_model(0x73A + tooth, the marker's animation)` | none | – | none | tooth 0..4 | partner → actor | – |
| C14 | `func_80800EDC_chtoothyfish` (tooth on remove) | – | – | none | – | none | – | – | – |
| C15 | `func_80800EE4_chtoothyfish` | state | `start_animation`; 2, 4: a random pitch target | none | – | none | 1..5 | – | – |
| C16 | `func_80800F6C_chtoothyfish` | – | as C3 without the cone, smaller sizes | `truncate_to_i32` of the max y after the script ran | – | none | – | – | – |
| C17 | `func_80801588_chtoothyfish` | flag, `tooth_gone` | `spawn_at_actor(0x310, own)`; set 0x4F6 + tooth; `tooth_gone`; the tooth's partner and `kind_value` | none | – | none | tooth 0..4 | – | – |
| C18 | `func_8080106C_chtoothyfish` (tooth update, 100 lines) | position, rotation, block | 1: F18a, spin, C16 by `chance(0.2)`, to FALLING when falling faster than 50 (before the spin); 2: the step added (F18a), then F18b(20 × scale: the step's y added a second time, or SETTLING 4), no floor → DRIFTING at the pitch, else pitch by 4; C16 by chance; 3: F18a without adding the step: x and z by the raw velocity, F18b(50 × scale), no floor: y by the step; pitch and yaw by 3, two random targets, C16 by chance; 4: to within 10 × scale over the floor, up by 4 below it, pitch by 8, then STILL 5; 5: the same with 5 × scale, then `set_active(false)` | none | – | none | – | – | – |
| C19 | `chtoothyfish_entrypoint_1` | – | – | none | – | none | – | – | – |
| C20 | `func_80800000_chlagoonfish` | block 0 (made), each fish | `resize_local_data(0, count × 0x30)`; per fish: random direction and distance, scale, `next_int_in(0, 3)` as model, target, speed 400 | none | – | none | count 0..n | the block's size | – |
| C21 | `func_808001A0_chlagoonfish` (first update) | `kind_value` (the count), `Motion::{speed, vertical}` | placement value < 0x33 → delete; else count = value − 0x32; C20; C28(1); speed 600 × scale; the section (`section_of`) as a float in `vertical` | none | – | none | – | – | – |
| C22 | `func_80800240_chlagoonfish`, wrapper `func_80800264_chlagoonfish` | block 0 | `resize_local_data(0, 0)` | none | – | none | – | – | – |
| C23 | `func_80800284_chlagoonfish` | – | pitch and yaw by 2; `move_actor(motion, MoveSteps(0x500106))`; its answer & 0x24 and not RETURNING → C28(2) | none | – | none | – | – | – |
| C24 | `func_808002F8_chlagoonfish` | `territory_volume` | the point 200 ahead (pitch, yaw): `territory_volume_at(point, group, the present volume)`; found: stored, true | none | −1 none; main's accessor does the + 1 | none | – | – | – |
| C25 | `func_8080038C_chlagoonfish` (update, 100 lines) | `Motion::speed`, the target angles, each fish | block missing → C20; F26a (state 1: C23, C24 or C28(2), speed down to 600 × scale; two random changes; state 2: the angles to the point, C23, within 200 and C24 → C28(1), else speed down); parity (`frame_masked(1)`); `main_player_velocity` (sum of the magnitudes); per fish F26b: all move, on its frame steer | none | – | none | – | – | – |
| C26 | `func_80800908_chlagoonfish` (draw) | – | the three models by `cached_asset(the marker's model + i)`; per fish with a model: `set_render_mode(1)`, `draw_model` at its pose (rotation: pitch, yaw, turn) | none | – | none | – | – | the draw |
| C27 | `func_808009FC_chlagoonfish` | local words 0..2 | `territory_volume(group, volume)`'s point into the anchor | none | – | none | – | – | – |
| C28 | `func_80800A44_chlagoonfish` | state | `start_animation(state)`; 1: random target angles; 2: C27 | none | – | none | 1, 2 | – | – |
| C29 | `func_80800AE0_chlagoonfish` (message) | model | `ACTIVATED`: `current_level()` 0x15 → `set_model(0x698, the marker's animation)`; 1; else 0 | none | – | none | – | – | – |
| C30 | `chlagoonfish_entrypoint_0` | – | – | none | – | none | – | – | – |

(C-ids for `fish_school` follow the F-ids F20..F30; C22 covers two
originals.)

### 2.1 Main items of the calls (plan check 5d-3, 2026-12-23)

Trait `BigFishServices: ActorWorld` for `big_fish`, `FishSchoolServices:
ActorWorld` for `fish_school`. The rest is `ufo_interior.md` §0.4.

| Plan word (rows) | Original | Main item | Reach |
|---|---|---|---|
| the egg (C10) | `_sueggmove_entrypoint_1`, `_2` | `eggs::motion::{egg_hit_marker(egg: MarkerId) -> Option<MarkerId>, egg_surface(egg) -> i32}` | S |
| the warp (C8) | `_gcgoto_entrypoint_5` | `world::transit::goto::warp_with_camera_at_player_height(MapId, exit: i32, yaw: f32)` | S |
| the push (C8) | `func_80090358` | `api::main_player::main_player_drone_walk_sequence` | S |
| not form 3 (C8) | `func_800F8B88` | `Party::mode() -> PartyMode` | S |
| `player_within` (C8) | `func_8010CAC0` | `PlayerSense::player_within(&Vec3, radius: u32)` | D |
| the keep-out (C8) | `_sudeflect_entrypoint_0` | `physics::deflect::keep_out_of_sphere(centre, y_offset, radius, KeepOutMask(4))` | S |
| the player put before the mouth (C11) | `func_800F8294`, `_F832C`, `_F608C`, `_F497C`, `_F4A2C`, `_F49A8`, `_F4A00`, `_F49D4`, `_F4A8C` | `lifecycle::place`, `Player::set_rotation`, `requests::force_state`, `Drone::reset_walk`, `Player::retarget_walk`, `Drone::{set_pass_through, set_rest_on_arrival, set_on_arrival}`, `drone::walk_to` | S |
| the bubbles (C3, C16) | `func_800B53A4`, `func_800BABB8`, `func_800BA568`, `func_800BA7C4`, `_7FC`, `_994`, `func_800BA22C` | `ParticleWorld::{add_emitter, run_particle_script, configure_emitter, spawn_particles}`; `EmitterSetting::{StartSizeRange, EndSizeRange, VelocityCone}`; `set_emitter_max_y(emitter, i16)` (name as `WaterServices`; no `EmitterSetting` variant) | S |
| the volumes (C24, C27) | `func_800CC338`, `func_800CC63C` | `ZoneBounds::{territory_volume_at(position, group, first_try) -> i32, territory_volume(group, volume) -> ZoneVolume}` (this answers Q-5d3-12's names) | S |
| the move (C23) | `func_8010B990` | `physics::steps::move_actor(actor, &mut Motion, MoveSteps) -> MoveResult` | S |
| the level (C29) | `D_8012762C` | `ManagerWorld::current_level() -> LevelId` | S |
| the floor under the tooth (C18) | `_subaddie3d_entrypoint_0` | `kit::probe::height_between(point, above, below, ProbeFilter) -> Option<f32>` | S |

## 3. State

Big fish: data block 0 (T1), local word 3 (T2), lifecycle bits 19
(`kind_latch_2`; view `player_passing`), 20 (`kind_latch`; swallowed),
behaviour bit 29 (`kind_behaviour_bit_29`; view `counting`),
activity bit 12 (`drawn_this_frame`), `PresentationFlags::kind_index`,
`ActorIds::kind_value` (the section). Tooth: local block (T5), partner
(the fish), `kind_value` (the tooth), activity bit 14 (`active`).
School: data block 0 (T8), local block (T9), `kind_value` (the count),
`TerritoryFlags::territory_volume` (the volume it swims in).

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
  block's size is the count); **T9** `FishSchoolLocal { motion: Motion }`
  (4b's block for `move_actor`: `anchor` the volume's point, `speed`,
  `vertical` the section as a float); **T10** `states` 1, 2.

## 5. Functions (ids F…)

Declarations: `src/jolly_rogers_lagoon/big_fish.rs`, `fish_school.rs`.

| Id | Original | Rust item | Kind | C | fixed/preferred |
|---|---|---|---|---|---|
| F1 | `func_80800000_chtoothyfish` | `first_update` | hook | C1 | fixed |
| F2 | `func_808000E8_chtoothyfish` | `enter_state` | fn | C2 | fixed |
| F3 | `func_80800188_chtoothyfish` | `bubbles` | fn | C3 | fixed |
| F4 | `func_808002DC_chtoothyfish` | `mouth_sounds` | fn | C4 | fixed |
| F5 | `func_80800350_chtoothyfish` | `tooth_hit` | fn | C5 | fixed |
| F6 | `func_808003D4_chtoothyfish` | `count_teeth` | fn | C6 | fixed |
| F7 | `func_80800470_chtoothyfish` | `on_remove` | hook | C7 | fixed |
| F8 | `func_808004A4_chtoothyfish` | `update` with `swim`, `wobble_teeth`, `swallow_check` | hook | C8 | fixed |
| F9 | `func_80800908_chtoothyfish` | `tooth_of_surface(flags) -> Option<usize>` [O5: −1 is none] | fn | C9 | fixed |
| F10 | `func_8080096C_chtoothyfish` | `score_egg(world, actor, egg)` | fn | C10 | fixed |
| F11 | `func_80800B68_chtoothyfish` | `on_message` with `spit_out` | hook | C11 | fixed |
| F12 | `chtoothyfish_entrypoint_0` | `fish_info` / `fish_entry` | pub fn | C12 | fixed |
| F13 | `func_80800E04_chtoothyfish` | `tooth_first_update` | hook | C13 | fixed |
| F14 | `func_80800EDC_chtoothyfish` | `tooth_on_remove` (empty, kept: the descriptor names it) | hook | C14 | fixed |
| F15 | `func_80800EE4_chtoothyfish` | `tooth_enter_state` | fn | C15 | fixed |
| F16 | `func_80800F6C_chtoothyfish` | `tooth_bubbles` | fn | C16 | fixed |
| F17 | `func_80801588_chtoothyfish` | `knock_out` | fn | C17 | fixed |
| F18 | `func_8080106C_chtoothyfish` | `tooth_update` with `tooth_drag`, `tooth_floor_step` | hook | C18 | fixed |
| F19 | `chtoothyfish_entrypoint_1` | `tooth_info` / `tooth_entry` | pub fn | C19 | fixed |
| F20 | `func_80800000_chlagoonfish` | `make_school` | fn | C20 | fixed |
| F21 | `func_808001A0_chlagoonfish` | `first_update` | hook | C21 | fixed |
| F22 | `func_80800240_chlagoonfish`, `func_80800264_chlagoonfish` | `free_school` (the wrapper merged, §6.7) | hook | C22 | fixed |
| F23 | `func_80800284_chlagoonfish` | `steer` | fn | C23 | fixed |
| F24 | `func_808002F8_chlagoonfish` | `find_volume -> bool` | fn | C24 | fixed |
| F25 | `func_8080038C_chlagoonfish` | `update` with `move_school`, `move_fish` | hook | C25 | fixed |
| F26 | `func_80800908_chlagoonfish` | `draw` | hook | C26 | fixed |
| F27 | `func_808009FC_chlagoonfish` | `take_volume_point` | fn | C27 | fixed |
| F28 | `func_80800A44_chlagoonfish` | `enter_state` | fn | C28 | fixed |
| F29 | `func_80800AE0_chlagoonfish` | `on_message` | hook | C29 | fixed |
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
- **The count and the tooth live in `ActorIds::kind_value`**, where the
  kinds with a section keep it; the fish writes its section there, the
  school its count, the tooth its index.
- **The marker the egg hit** (`egg_hit_marker`) must be this fish's: an
  egg that hit another actor scores nothing.

## 8. Names (ids N…)

- **N6** `swim_factor`, `tooth_gone`, `damage`, `wobble`, `teeth_left`,
  `counting`, `player_passing`, `EggHit`, `knock_out`, `score_egg`,
  `spit_out`, `swallow_check`; `SchoolFish`, `move_fish`,
  `find_volume`, `take_volume_point`.

## 9. For the specification and the adapter

- C10: each egg kind and a non-egg; the egg's hit marker another actor; the
  surface flags of each tooth and none; grenade at tooth 0 and 4 (one
  neighbour) and 1..3; a neighbour already out; damage 29 / 30.
- C8 F8c: `player_within` true with the party's mode 3 (no swallow) and
  another.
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
