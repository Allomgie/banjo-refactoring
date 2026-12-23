# Plan 5d-3 U7: `bt_game_content::world::environments::hailfire_peaks::volcano` (from `ch/volcanobits.c`, decomp `dd255b2`)

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

> **Plan check 5d-3 (2026-12-23):** heading and originals named in full
> (tool 23 = plan 23); §2.1 (new) gives main's items, `ufo_interior.md`
> §0.4 the group's. Corrected: the row numbers the rows of §2 name (C8,
> C15, C16, C19), what `EXPLODED` fades (C10: the exploder, not the rock),
> who moves the rock (§12), a loop sound without a position (C3), the
> kernel instead of a visitor (C18, C20; D-W5-104). Record:
> `claude-workspace/wave5/coord/plancheck/PC_5d-3.md`.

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
and moves its map mesh with it (a mesh kernel).

## 2. Contract (ids C…)

Random draws (order is behaviour): C5 (one per lava point), C7 (from a
point: countdown, three velocity words, scale, two signs each with a
draw, `chance(0.6)` for the fuse, the fuse time; the cutscene's rock:
scale, two signs with draws), C11 (the brightness per frame). Stop
points: C17 converts the remapped volume (`truncate_to_i32`) after the
loop sound has started; C18 converts each vertex sum before its store
(in the kernel).
Wraps: none (C15's frame count runs 2 → 0 and the actor goes inactive at
0; C18's sums stay in `s16`, §9).

| Id | Original | Reads / writes | Calls, in order | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `chvolcanobits_entrypoint_0`, `chvolcanobits_entrypoint_1`, `chvolcanobits_entrypoint_2`, `chvolcanobits_entrypoint_3` | – | – | none | – | none | – | – | – |
| C2 | `func_80800030_chvolcanobits` (eruption first update) | block 0 | `props_with_id(0x154, 8)`; per cube: its position (`short_to_float`), `territory_group_at(position)` → a group (not −1): height, countdown draw, group; the cutscene countdown 6.4 | none | – | none | 0..8 cubes | the block | – |
| C3 | `func_80800170_chvolcanobits` (update) | block 0 | per point: countdown out → `defer_message(FromPoint(i))`; `update_loop_sound(None, on)` (always on); map 0x129: `cutscene_runs(0x70)` and its countdown out → `defer_message(Cutscene)`; 0x133: nothing | none | i as i16 | none | – | – | – |
| C4 | `func_8080027C_chvolcanobits` (message) | block 0; lifecycle bit 20 | `AFTER_LOOP` → C5, 1; `ACTIVATED`: in 0x133 `enter_water(kind 5)`, bit 20; 1 on every map; else 0 | none | the argument's halves | none | kinds 0, 1; others nothing | – | – |
| C5 | F7a (part of `func_8080027C`) | the point's countdown; the new rock | from a point: `random_point_in_territory(group)` with the point's height, countdown, `spawn_at_point(0x425, position, 0)`, velocity, scale, spins, fuse; cutscene: the fixed point, upward velocity, scale, spins, fuse on, bit 19 (sound B), fuse 2 | none | – | none | – | – | – |
| C6 | `func_8080061C_chvolcanobits` (on remove) | bit 20 | set → `leave_water` (K&R: the C passes the actor, dropped), clear | none | – | none | – | – | – |
| C7 | `func_8080065C_chvolcanobits` (rock first update) | – | – | none | – | none | – | – | – |
| C8 | `func_80800664_chvolcanobits` (rock update) | rotation, word 5, word 0 | spin by +0x54 / +0x50; flying: not `in_map_bounds` and falling → delete, end; gravity; C11; `move_actor(steps 0x400007)` & 0x20 or fuse out → F10a (light radii, colour, `fade_out_light(1.8, 2)` → the light word, `create_from_script(explosion_script())`, sound by bit 19, `explode(point lowered by 10 × scale, 0x1C)`, `start_animation(ROCK_EXPLODED)`); then `frame_masked(1)` = 0 → smoke (`move_slot_emitter(0x18)`, `run_particle_script`) | none | – | none | – | – | – |
| C9 | `func_8080086C_chvolcanobits` (rock on remove) | word 0 | a light → free, 0 | none | the handle (O3) | none | – | the word's bits | – |
| C10 | `func_808008A4_chvolcanobits` (rock message) | word 0 | `EXPLODED`: the exploder (`destroyed_exploder`): `set_exploder_speed(1200, 1400)`, `start_fade_out_and_delete` of the exploder; 1; `ACTIVATED`: word 0 := 0, 1; else 0 | none | – | none | – | – | – |
| C11 | `func_80800914_chvolcanobits` (K&R) | word 0 | no light → new light, radii 200 / 800; position; colour × random 0.8..1.0 | none | – | none | – | – | – |
| C12 | `func_808009A8_chvolcanobits` (switch first update) | partner | the row; `target_instance(0x42A, placement_value)`; `bind_flag(row flag)`; `deactivate_when_pressed` | none | – | none | values 0x32..0x37 | – | – |
| C13 | `func_80800A04_chvolcanobits` (switch message) | – | `SWITCH_PRESSED`: variant 0x37 → `spawn_collectible(jiggy 0x3E, no position, 1, None)`; `RISE` to the partner (`send_to_marker`); 1 (the switch's own handler not called); `PRE_DRAW`: `standard_pre_draw`, `set_part_selector(1..6)` (its own on), 1; else the switch's | none | – | none | – | – | – |
| C14 | `func_80800AEC_chvolcanobits` (platform first update) | data block 0 | the position as the sound's point | none | – | none | – | – | – |
| C15 | `func_80800B20_chvolcanobits` (platform update) | state, timer, position, partner, +0x79 bits 7..4, +0x5F | 1, 3: frames − 1, 0 → inactive; 2: countdown, `remap_cosine_eased` move start → top, the partner's y; done → row flag, frames 2, `start_animation(PLATFORM_UP)`, the loop's source finished and cleared; else C17; then C20 in every state | none | – | none (frames bounded) | – | – | – |
| C16 | `func_80800C5C_chvolcanobits` (platform message) | timer | `RISE`: the row; `acquire_shake(axis 0)`, `set_defaults`, `set_amplitude(5.0)`, `ramp(−5.0, 0.95 × seconds)`; rumble `request(0, 3.0, 1.0, 0.95 × seconds)`; `start_animation(RISING)`; active; timer; node ≠ −1 → `main_enter_pod_with_node_camera(own, None, node, 0x10)`; 1; `ACTIVATED` → C19, 1; else 0 | none | – | none | – | – | – |
| C17 | `func_80800D6C_chvolcanobits` (K&R) | – | `update_loop_sound` at block 0's point; started → `set_loop_volume(remap_cosine_eased(…))` | `truncate_to_i32` (after the loop) | – | none | – | – | sound |
| C18 | `chvolcanobits_entrypoint_4` (vertex callback) | – | each vertex's x, y, z + the platform's position (float sum, truncated, low 16 bits): `MeshKernel::AddPosition(position)` | the kernel's conversion per component, no store before the first (§7) | – | none | – | the C is called back with the marker, the port reads the position first | – |
| C19 | `func_80800EF0_chvolcanobits` (K&R) | partner, position, top, start, +0x54, +0x79, +0x5F | the row; `target_instance(0x429, value + 1)`; clear position, top, start; start y − drop; the rider's offset; flag set → at top, `start_animation(PLATFORM_UP)`, delete; else at start, `start_animation(PLATFORM_DOWN)`, active, frames 2; the rider placed; loop handle 0; C20 | none | – | none | – | – | – |
| C20 | `func_80801040_chvolcanobits` (K&R) | – | groups of map layer 0 → `run_mesh_kernel(groups, value − 0x31, C18)` | none | – | none | values 0x32..0x37 | – | – |
| C21 | `func_8080108C_chvolcanobits` (K&R) | – | the row (value − 0x32) | none | – | none | 0..5 | the row | – |

(C5 is F7's helper; 23 originals in C1 (four), C2..C4, C6..C21.)

### 2.1 Main items of the calls (plan check 5d-3, 2026-12-23)

Trait `VolcanoServices: ActorWorld + ContentWorld + LightServices`; the
switch's hooks add `SwitchWorld`. The rest is `ufo_interior.md` §0.4.

| Plan word (rows) | Original | Main item | Reach |
|---|---|---|---|
| the lava points (C2, C5) | `_gccubesearch_entrypoint_9`, `func_800CBC3C`, `func_800CD08C` | `prop_search::props_with_id(id, &mut found, max) -> i32`; `ZoneBounds::territory_group_at(&Vec3) -> i32`; `zones::random_point_in_territory(group) -> Vec3` | S |
| the eruption's sound (C3) | `_subaddieaudioloop_entrypoint_4` with a null position | `kit::audio::update_loop_sound` with `None`; it takes `Option<&Vec3>` once this unit or `stone_pillars` has landed (D-W5-104, §6; main has `&Vec3`) | S |
| the heat (C4, C6) | `func_800CF2D4`, `func_800CF494` | `vitals::air::{enter_water(WaterType), leave_water()}` | S |
| the rock's flight (C8) | `func_800BFA1C`, `func_8010B990` | `map_query::in_map_bounds(&Vec3) -> bool`; `physics::steps::move_actor(actor, &mut Motion, MoveSteps) -> MoveResult` (the block's velocity words are `Motion::velocity`) | S |
| the light (C8, C9, C11) | `func_800C8A98`, `func_800C8B84`, `func_800C8CB8`, `func_800C8E54`, `func_800C8E84`, `_chlightfader_entrypoint_1` | `LightServices::{allocate_light, free_light, set_light_position, set_light_radii(light, [f32; 2]), set_light_colour(light, &IntRgb)}`; `fader::fade_out_light(light, duration, flags) -> i32` | S |
| the impact (C8, C10) | `_fxgenlist_entrypoint_2`, `_chexploder_entrypoint_3`, `_6`, `func_80101080` | `generic_presets::explosion_script`; `exploder::api::{explode, set_exploder_speed}`; `breakables::destroyed_exploder` | S |
| the smoke (C8) | `func_800B5BE4` | `SharedEmitterCache::move_slot_emitter(index)`; no world method on main: a services method of that name | S |
| `link_partner` (C12, C19) | `_subaddiefind_entrypoint_10` | `kit::find::target_instance(framework, actor, id, instance) -> bool` | D |
| the shake, the rumble (C16) | `func_800E1540`, `func_800E1378`, `func_800E13F0`, `func_800E1410`, `func_800187B4` | `shakes::{acquire_shake(ShakeAxis), set_defaults, set_amplitude, ramp}`; `RumbleChannels::request_fading(channel, start, end, duration)` | S |
| the map mesh (C18, C20) | `func_800BEA88`, `_glid_entrypoint_0` | `SceneWorld::map_layer_mesh_groups(MapLayer::Opaque)`, `ModelRenderWorld::run_mesh_kernel(groups, mesh, MeshKernel::AddPosition(Vec3))`; this unit adds the variant (D-W5-104, §6; `AddPositionY(i16)` rounds the height before the sum) | S |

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
- **T4** `LavaRockState { light: Option<LightId> [O3, O4], velocity }`.
- **T5** `VolcanoSwitchState { switch }`.
- **T6** `PlatformState { top, start }`, `PlatformSoundPoint { point }`.
- **T7** `states` (rock 1, 2; platform 1, 2, 3), `literals`, `messages`.

## 5. Functions (ids F…)

Declarations: `src/hailfire_peaks/volcano.rs`.

| Id | Original | Rust item | Kind | C | fixed/preferred |
|---|---|---|---|---|---|
| F1–F4 | `chvolcanobits_entrypoint_0`, `chvolcanobits_entrypoint_1`, `chvolcanobits_entrypoint_2`, `chvolcanobits_entrypoint_3` | `eruption_info`, `lava_rock_info`, `switch_info`, `platform_info` | pub fn | C1 | fixed |
| F5 | `func_80800030_chvolcanobits` | `eruption_first_update` | hook | C2 | fixed |
| F6 | `func_80800170_chvolcanobits` | `eruption_update` | hook | C3 | fixed |
| F7 | `func_8080027C_chvolcanobits` | `eruption_on_message` with `throw_rock` | hook | C4, C5 | fixed |
| F8 | `func_8080061C_chvolcanobits` | `eruption_on_remove` | hook | C6 | fixed |
| F9 | `func_8080065C_chvolcanobits` | `rock_first_update` (empty) | hook | C7 | fixed |
| F10 | `func_80800664_chvolcanobits` | `rock_update` with `rock_impact` | hook | C8 | fixed |
| F11 | `func_8080086C_chvolcanobits` | `rock_on_remove` | hook | C9 | fixed |
| F12 | `func_808008A4_chvolcanobits` | `rock_on_message` | hook | C10 | fixed |
| F13 | `func_80800914_chvolcanobits` | `rock_glow` | fn | C11 | fixed |
| F14 | `func_808009A8_chvolcanobits` | `switch_first_update` | hook | C12 | fixed |
| F15 | `func_80800A04_chvolcanobits` | `switch_on_message` | hook | C13 | fixed |
| F16 | `func_80800AEC_chvolcanobits` | `platform_first_update` (the undeclared return dropped, O6) | hook | C14 | fixed |
| F17 | `func_80800B20_chvolcanobits` | `platform_update` | hook | C15 | fixed |
| F18 | `func_80800C5C_chvolcanobits` | `platform_on_message` | hook | C16 | fixed |
| F19 | `func_80800D6C_chvolcanobits` | `platform_sound` | fn | C17 | fixed |
| F20 | `chvolcanobits_entrypoint_4` | `platform_kernel(position: &Vec3) -> MeshKernel` | fn | C18 | preferred (Q-5d3-1; D-W5-27, -104) |
| F21 | `func_80800EF0_chvolcanobits` | `platform_place` | fn | C19 | fixed |
| F22 | `func_80801040_chvolcanobits` | `move_platform_mesh` (the undeclared `int` dropped, O6) | fn | C20 | fixed |
| F23 | `func_8080108C_chvolcanobits` | `platform_row -> PlatformRow` | fn | C21 | fixed |

## 6. The cut

One file, four kinds (N1: `<kind>_info`). F7's two throws share
`throw_rock` (O7: spawn, velocity, scale, spins, fuse in this order for
both; the fuse differs). F10's impact is `rock_impact`.

Local hunks on main, by this unit (D-W5-104):

- `world/mesh_fx.rs`: `MeshKernel::AddPosition(Vec3)`, its kernel function
  in `bt_render::model::mesh_kernels`. The callback's alias is on
  `platform_kernel`.
- `kit/audio.rs`: `update_loop_sound` (and `update_source`, to which it
  passes the position) takes `Option<&Vec3>`. The first of this unit and
  5d-2's `stone_pillars` does it and changes main's callers in the same
  commit: 13 files of `bt-game-content/src/interactables` call it
  directly; `kit/stun_fx.rs` and `world_entry_doors/opening.rs` call
  `update_source`.

## 7. Idioms

- **The platform's map mesh is offset by the platform's position**: the
  platform's position is relative (cleared at set-up, the start below by
  the row's drop). The kernel adds the float position to each `s16`
  vertex and stores the sum as `s16` (a float-to-int conversion per
  component: `truncate_to_i32` then the low 16 bits — the vertex sum is
  in range; the specification keeps positions within ±32767, §9).
- **The switch carries its platform, the platform its rider**: both
  partners are found by `placement_value` (the next switch has value + 1).
- **`SWITCH_PRESSED` does not reach the switch's own handler** (C13
  returns 1 itself).

## 8. Names (ids N…)

- **N10** `eruption`, `lava_rock`, `LavaPoint`, `EruptionShot`,
  `throw_rock`, `rock_impact`, `rock_glow`, `platform`, `PlatformRow`,
  `RISE`, `rider`, `platform_place`, `platform_kernel`.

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
- **Q-PC5d3-2** (plan check): the platform's kernel, which no variant covers.
  **Answered (provisional, D-W5-104, 2026-12-23):**
  `MeshKernel::AddPosition(Vec3)` in core, added by this unit (§6).
- **Q-PC5d3-4** (plan check): the eruption's loop sound has no position (C3).
  **Answered (provisional, D-W5-104, 2026-12-23):** `update_loop_sound`
  takes `Option<&Vec3>` (form of D-W5-67); the first lander of this unit
  and `stone_pillars` widens it with main's callers (§6). Units in flight
  are adapted at their integration.

## 12. Checks

- [x] All 23 functions read; each once.
- [x] Contract complete; C17's stop point; C18's conversion named.
- [x] Declarations compile.
- [x] The rock's movement: C8 itself calls main's `move_actor` with the
      steps 0x400007 (plan check); no standard update moves it.
