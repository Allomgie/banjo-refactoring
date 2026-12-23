# Plan 5d-3 U8: `bt_game_content::world::environments::hailfire_peaks::hot_pool`, `bt_game_content::world::environments::hailfire_peaks::icy_wind`, `bt_game_content::world::environments::hailfire_peaks::boggy_fish` (from `ch/hot/waterpoolbits.c`, `ch/hot/watersteam.c`, `ch/icywind.c`, `ch/boggy/fish.c`, decomp `dd255b2`)

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

> **Plan check 5d-3 (2026-12-23):** heading and originals named in full
> (31 = 31: 16 + 7 + 4 + 4); §2.1 (new) gives main's items,
> `ufo_interior.md` §0.4 the group's. Corrected: entry point 5 is main's
> `steam_burst(actor, scale)`: it rumbles the main player's controller
> (always 1.0 → 0.5 over 0.4 s) and scales only the particles, it does not
> bounce or hurt (C12, F15); the surface's alpha is a float (T3) that C10
> converts with the offset once before the loop; the wind asks whether the
> jinjo is collected (C21, C22); the surface uses a kernel, not a visitor
> (`TintSurface`, D-W5-104). Record:
> `claude-workspace/wave5/coord/plancheck/PC_5d-3.md`.

Group conventions and group-wide questions: `ufo_interior.md` §0, §11.

## 1. Summary

`hot_pool`: the hot pool on the fire side. Its drain switch (0x427, flag
`DRAINED` 0x167) says "too hot" until the water is cooled (0x31B);
pressed then, it tells the drain door (0x428) and the surface (0x439) and
is spent. The door (5a-1 sliding door) opens with its shot, whose end
starts the drain cutscene and removes it. The surface (0x439) is the
state a mesh kernel shows: hot colour; cooling (4 s, colour blend); cooled;
draining (10 s, sinking 800 and fading); drained (gone). The hot water
(0x43A) burns a player standing in it who is not a fire-proof form
(interrupt 0x52 and `steam_burst`, which the player's control and the
fire effects also call, Q-5d3-7) and keeps the last safe point. The steam vents (0x46F) puff
while in view (variant 0x33 only while hot). `icy_wind` (0x3AF): a cold
wind pushing the player back, from 1000 units until 1800, until its jinjo
is collected. `boggy_fish` (0x4BA): the fish item for Boggy, taken by touch.

## 2. Contract (ids C…)

Random draws: C18 (`random 0.3..0.4` per puff), C22 (`random 0.15..0.2`
per gust). Stop points (float-to-int, `truncate_to_i32`): C7 (the colour
blend in state 2; the countdown's store, and at its end the state's, lie
before it, O9: no stopping input, the remaps are finite), C10 (alpha and
offset, once each before the loop; no store before them), C26 (the
texture frame; no store before). Wraps: none.

| Id | Original | Reads / writes | Calls, in order | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `chhotwaterpoolbits_entrypoint_0`, `chhotwaterpoolbits_entrypoint_1`, `chhotwaterpoolbits_entrypoint_2`, `chhotwaterpoolbits_entrypoint_3` | – | – | none | – | none | – | – | – |
| C2 | `func_80800030_chhotwaterpoolbits` (switch first update) | the switch | `bind_flag(0x167)`; `set_pressers(0x200)`; bound and pressed → `deactivate_when_pressed` | none | – | none | – | – | – |
| C3 | `func_80800078_chhotwaterpoolbits` (switch message) | – | `SWITCH_PRESSED`: not cooled → `start_dialog(own, 0x12B0, 15, position, 0)`; else `send_to_actor_id(0x428, door::messages::OPEN, 0)`, `send_to_actor_id(0x439, CHANGE, 0x427)`, inactive, `deactivate_when_pressed`; 1; other messages the switch's | none | – | none | – | – | – |
| C4 | `func_80800124_chhotwaterpoolbits` (door first update) | the door | `make_sliding(0, 90, 300, 0x60, Some(0x167))` exists → move time 2, open delay 0.15, `set_event(0, 0xD, 0x10)`, sound preset 0xD | none | – | none | – | – | – |
| C5 | `func_808001A8_chhotwaterpoolbits` (door message) | – | `SHOT_END` 0xD → `main_release_pod(false)`, `start_cutscene(0x1A7, 0x29)`, delete, reply 4; else the door's | none | – | none | – | – | – |
| C6 | `func_80800204_chhotwaterpoolbits` (surface first update) | colour, offset, alpha | hot colour (ROM); 0; 127 | none | – | none | – | – | – |
| C7 | `func_8080024C_chhotwaterpoolbits` (surface update) | state, timer, block | 2: countdown out → COOLED, inactive; colour blend hot → cooled, offset 0; 3: cooled colour, offset 0, alpha 100; 4: countdown out → COOLED, inactive (**state 3, not 5**: as written; nothing in the file enters 5); offset and alpha by `remap_cosine_eased` (−800..0, 100..127), cooled colour; 5: cooled, 100, −800, delete; then C9 in every state | `truncate_to_i32` (the blend, state 2) after the countdown's and the state's store | – | none | – | – | – |
| C8 | `func_808003E0_chhotwaterpoolbits` (surface message) | state, timer, block | `CHANGE` 0x3E7 → COOLING, active, 4 s; other `CHANGE` → `play_one_shot`, DRAINING, active, 10 s; 1 without C9; `ACTIVATED`: 0x167 → final values, delete; else 0x31B → COOLED values and state; then C9, 1; else 0 | none | – | none | 0x3E7 and the switch's 0x427 | – | – |
| C9 | `func_80800528_chhotwaterpoolbits` | – | groups of map layer 1 (`Translucent`) → `run_mesh_kernel(groups, 0xA, C10)` | none | – | none | – | – | – |
| C10 | `chhotwaterpoolbits_entrypoint_4` (vertex callback) | – | `MeshKernel::TintSurface` from the block: per vertex each colour byte × word >> 8 (low byte), alpha byte, y + offset (`i16`) | alpha to a byte and offset to `i16`, once, before any store | colour bytes | none | – | the C is called back with the marker, the port reads the block first | – |
| C11 | `func_808006BC_chhotwaterpoolbits` (hot water first update) | words 0..2 | variant 0x33 and cooled → delete; else the position | none | – | none | – | – | – |
| C12 | `chhotwaterpoolbits_entrypoint_5` (`steam_burst`; callers: banjoctrl 1.0, fire/fx 0.75) | – | main player: `rumble(1.0, 0.5, 0.4)`; the player's position; direction = position + the ROM vector; `run_particle_script` (no emitter, position, direction, scale); `play_one_shot(actor, position)` | none | – | none | scale 0.75, 1.0 (it scales the particles only) | – | sound |
| C13 | `func_80800718_chhotwaterpoolbits` (hot water update) | state, timer, words 0..2 | 1: `swimming_at_surface(main)`: `movement_class` not 0xC, 0xE and (`medium_class` not 0 or `has_transformation_in(mask 2)`) and timer out → `send_interrupt_at_with_word(0x52, safe point, 1)`, `start_animation(BURNT)`, C12(own, 1.0), timer 1; not swimming: the player's position with `floor_height` as y is the safe point if `floor_flags` has 0x08000000; timer 0.04; 2: timer out and health > 0 → WATCHING, timer 0.04 | none | – | none | – | – | – |
| C14 | `chhotwatersteam_entrypoint_0` | – | – | none | – | none | – | – | – |
| C15 | `func_8080000C_chhotwatersteam` (steam first update) | – | C20 false → `mark_marker_for_deletion` | none | – | none | – | – | – |
| C16 | `func_8080003C_chhotwatersteam` (steam update) | state, timer | C20 false → marker deleted; 1 → C17; 2: timer out → WAITING | none | – | none | – | – | – |
| C17 | `func_808000C4_chhotwatersteam` (steam message) | – | 0 | none | – | none | – | – | – |
| C18 | `func_808000D8_chhotwatersteam` | state, timer | `random_point_in_territory(territory_group − 1)` with the own y; C19 → PUFFING, random timer | none | – | none | – | – | – |
| C19 | `func_8080014C_chhotwatersteam` | – | `current_view_sees_sphere(point, 500)` → `create_from_script` from 20 below to 400 below, 1; else 0 | none | – | none | – | – | – |
| C20 | `func_808001E8_chhotwatersteam` | – | variant 0x33 → !cooled; else true | none | – | none | – | – | – |
| C21 | `func_8080000C_chicywind` | – | `collected_state(jinjo 0x21)` not 0 → delete | none | – | none | – | – | – |
| C22 | `func_80800044_chicywind` (update) | state, timer | state 2 or a loop sound → `update_loop_sound(position, state 2)`; the jinjo's `collected_state` not 0 → delete, end; 1: `noticeable_player_within(1000)` → BLOWING, timer; 2: timer out → gust particles (own yaw, −200), timer; C23; not within 1800 → CALM | none | – | none | – | – | sound |
| C23 | `func_808001AC_chicywind` | – | resistance by the transformation (default 0.85; 11, 17: 0.65; 2: `health` remapped 1..`max_health` → 0.6..1.0); strength = distance remapped (1000..1800 → 1200..300) × 1 / resistance; `set_xz_direction` along the yaw from the wind to the player; `advance_by_velocity(main, push)` | none (the division by a resistance never 0) | – | none | forms; health | – | – |
| C24 | `chicywind_entrypoint_0` | – | – | none | – | none | – | – | – |
| C25 | `func_80800000_chboggyfish` | – | toucher kind 0 (a player): `item_word(main, 0x4BA)` (result unused), `add_items(0x51, 1)`, `start_track_if_free(0xE)`, set 0x438, `mark_marker_for_deletion` | none | – | none | toucher markers | – | – |
| C26 | `func_80800064_chboggyfish` (message) | words 4, 5 | `TOUCHED` → C25, 1; `PRE_DRAW` → `standard_pre_draw`; `texture_slot_of(the marker's model)` not 0 → `set_texture_frame(slot, 0..3, frame of word 4)`; 1; `ACTIVATED`: 0x438 and not `ending_cutscene_runs` → delete, reply 0; else word 4 := 0, word 5 := 0.5, 1; else 0 | `truncate_to_i32` of the frame | – | none | – | – | – |
| C27 | `func_8080018C_chboggyfish` (update) | words 4, 5 | the frame's ping-pong 0..4 | none | – | none | – | – | – |
| C28 | `chboggyfish_entrypoint_0` | – | – | none | – | none | – | – | – |

### 2.1 Main items of the calls (plan check 5d-3, 2026-12-23)

Traits `HotPoolServices`, `IcyWindServices`, `BoggyFishServices`, each
`: ActorWorld` (the pool's also `ContentWorld`); the switch's hooks add
`SwitchWorld`, the door's `DoorWorld`. The rest is `ufo_interior.md` §0.4.

| Plan word (rows) | Original | Main item | Reach |
|---|---|---|---|
| `end_shot` (C5) | `_capod_entrypoint_14` | `camera::pod::main_release_pod(keep_view: bool) -> i32` with `false` | S |
| `hurt_bounce` (C12) | `func_800F7620` | `actors::player::input::rumble::rumble(player, RumbleRequest::Fading { start, end, duration })` | S |
| `burn` (C12, C13) | `_chhotwaterpoolbits_entrypoint_5` | the callers on main name it `ControlZoneServices::steam_burst` and `FireServices::steam_burst(actor: ActorIndex, scale: f32)`, both `not_ported!` in `bt-game/src/world/forward/{world_triggers, subsystems_effects}.rs`: this unit provides `steam_burst` and `bt_game` connects both. P2-28's `HotWaterWorld::burn` does not exist on main | this unit |
| `in_hot_water`, `can_burn`, `on_ground_kind` (C13) | `func_800F6A38`, `func_800F5D18`, `func_800F64A4` | `api::state::swimming_at_surface(player)`; `lifecycle::queries::medium_class(player) -> MediumClass`; `api::queries::has_transformation_in(player, TransformationMask)` | S |
| the form (C13, C23) | `func_800F5C94`, `func_800F5410` | `movement_class(player) -> MovementClass`; `CommonState::transformation() -> TransformationId` | S |
| the interrupt (C13) | `func_800F7D90` | `requests::send_interrupt_at_with_word(player, InterruptId, &Vec3, i32) -> InterruptReply` | S |
| `push_player` (C23) | `func_800F48BC` | `api::actions::advance_by_velocity(player, &Vec3)` | S |
| the steam (C18, C19) | `func_800CD08C`, `func_800E3E8C`, `func_800BBCB8` | `random_point_in_territory(group)`, `current_view_sees_sphere(centre, radius)`, `create_from_script` | S |
| `pick_up`, `add_item` (C25) | `func_800F6388`, `func_800D1844` | `abilities::item_word(player, item) -> i32`; `inventory::add_items(item, 1)` | S |
| the fish's texture (C26) | `func_800D731C`, `func_800DBE60` | `ModelWorld::texture_slot_of(id) -> u8`; `set_texture_frame(slot, entry, frame)` | S |
| the map mesh (C9, C10) | `func_800BEA88`, `_glid_entrypoint_0` | `run_mesh_kernel(map_layer_mesh_groups(MapLayer::Translucent), 0xA, MeshKernel::TintSurface { rgb: IntRgb, alpha: u8, offset_y: i16 })`; this unit adds the variant (D-W5-104, §6) | S |

## 3. State

Switch: 5a-2's `Switch`. Door: 5a-1's. Surface: local block (T3), state,
timer. Hot water: local block (T4), state, timer. Steam: state, timer.
Wind: state, timer, the loop handle. Boggy fish: local words 4, 5. Flags
0x167, 0x31B, 0x438; jinjo 0x21; item 0x51.

## 4. Types (ids T…)

- **T1** `HotPoolData { hot_colour, cooled_colour, burn_direction }` (K6);
  `literals`, `messages::{SWITCH_PRESSED, CHANGE, SHOT_END, ACTIVATED}`.
- **T2** `DrainSwitchState { switch }`.
- **T3** `SurfaceState { alpha: f32, offset: f32, colour: IntRgb }` (the
  C stores the alpha as a float); `surface_states` 1..5.
- **T4** `HotWaterState { safe_point }`; `hot_water_states` 1, 2.
- **T5** `steam_states` 1, 2; `icy_wind::{WIND_JINJO, NEAR, FAR, states}`;
  `BoggyFishState { frame, step }`, `TAKEN`, `FISH_ITEM`.

## 5. Functions (ids F…)

Declarations: `src/hailfire_peaks/hot_pool.rs`, `icy_wind.rs`, `boggy_fish.rs`.

| Id | Original | Rust item | Kind | C | fixed/preferred |
|---|---|---|---|---|---|
| F1–F4 | `chhotwaterpoolbits_entrypoint_0`, `chhotwaterpoolbits_entrypoint_1`, `chhotwaterpoolbits_entrypoint_2`, `chhotwaterpoolbits_entrypoint_3` | `switch_info`, `door_info`, `surface_info`, `hot_water_info` | pub fn | C1 | fixed |
| F5 | `func_80800030_chhotwaterpoolbits` | `switch_first_update` (the undeclared return dropped, O6) | hook | C2 | fixed |
| F6 | `func_80800078_chhotwaterpoolbits` | `switch_on_message` | hook | C3 | fixed |
| F7 | `func_80800124_chhotwaterpoolbits` | `door_first_update` | hook | C4 | fixed |
| F8 | `func_808001A8_chhotwaterpoolbits` | `door_on_message` | hook | C5 | fixed |
| F9 | `func_80800204_chhotwaterpoolbits` | `surface_first_update` | hook | C6 | fixed |
| F10 | `func_8080024C_chhotwaterpoolbits` | `surface_update` | hook | C7 | fixed |
| F11 | `func_808003E0_chhotwaterpoolbits` | `surface_on_message` | hook | C8 | fixed |
| F12 | `func_80800528_chhotwaterpoolbits` | `tint_surface` | fn | C9 | fixed |
| F13 | `chhotwaterpoolbits_entrypoint_4` | `surface_kernel(state: &SurfaceState) -> MeshKernel` | fn | C10 | preferred (Q-5d3-1; D-W5-27, -104) |
| F14 | `func_808006BC_chhotwaterpoolbits` | `hot_water_first_update` | hook | C11 | fixed |
| F15 | `chhotwaterpoolbits_entrypoint_5` | `pub fn steam_burst(world, actor, scale)` | pub fn | C12 | preferred (Q-5d3-7; main's name in both callers' traits) |
| F16 | `func_80800718_chhotwaterpoolbits` | `hot_water_update` | hook | C13 | fixed |
| F17 | `chhotwatersteam_entrypoint_0` | `steam_info` | pub fn | C14 | fixed |
| F18 | `func_8080000C_chhotwatersteam` | `steam_first_update` | hook | C15 | fixed |
| F19 | `func_8080003C_chhotwatersteam` | `steam_update` | hook | C16 | fixed |
| F20 | `func_808000C4_chhotwatersteam` | `steam_on_message` | hook | C17 | fixed |
| F21 | `func_808000D8_chhotwatersteam` | `steam_try_puff` | fn | C18 | fixed |
| F22 | `func_8080014C_chhotwatersteam` | `steam_puff -> bool` | fn | C19 | fixed |
| F23 | `func_808001E8_chhotwatersteam` | `steam_wanted -> bool` | fn | C20 | fixed |
| F24–F27 | `func_8080000C_chicywind`, `func_80800044_chicywind`, `func_808001AC_chicywind`, `chicywind_entrypoint_0` | `icy_wind::{first_update, update, push (with resistance), info}` | hook / fn | C21–C24 | fixed |
| F28–F31 | `func_80800000_chboggyfish`, `func_80800064_chboggyfish`, `func_8080018C_chboggyfish`, `chboggyfish_entrypoint_0` | `boggy_fish::{on_touch, on_message, update, info}` | fn / hook | C25–C28 | fixed |

## 6. The cut

Three files; `hot_pool.rs` holds both hot-pool TUs (the mapping's one
module). The scald's test in C13 and the export F15 stay separate
(C13 calls F15 with 1.0). The wind's resistance is a helper of F26 (O2 on
the forms: the default for all others).

Local hunk on main, by this unit (D-W5-104): `world/mesh_fx.rs` gets
`MeshKernel::TintSurface { rgb: IntRgb, alpha: u8, offset_y: i16 }`, its
kernel function in `bt_render::model::mesh_kernels`. The callback's alias
is on `surface_kernel`.

## 7. Idioms

- **The surface's change argument**: 0x3E7 cools, anything else (the
  switch passes 0x427) drains.
- **The steam vents delete their marker**, not the actor, when unwanted
  (they never come back this visit).

## 8. Names (ids N…)

- **N11** `DRAINED`, `COOLED`, `CHANGE`, `tint_surface`, `surface_kernel`, `steam_burst`,
  `safe_point`, `steam_wanted`, `steam_puff`; `push`, `resistance`;
  `on_touch`, `TAKEN`.

## 9. For the specification and the adapter

- C3: cooled / not. C7: each state at the countdown's band. C8: 0x3E7
  and another; `ACTIVATED` with each flag combination.
- C13: in the water with each form class; timer at its band; the floor
  flag set / clear; health 0.
- C22, C23: distances around 1000 and 1800; forms 2, 11, 17 and another.
- C26: taken in / out of the ending.

## 10. Considered and rejected

- The surface as an `enum` carrying its colour: the state is the actor's
  field; the block is what the kernel is built from.

## 11. Open questions (ids Q-5d3-…)

- Q-5d3-1 (U1): `HotPoolSurface`. Q-5d3-4 (U1): 0x167's names. Q-5d3-7
  (U1): `burn`'s callers in 4c. Q-5d3-10 (U1): the switch's steps. All
  answered in U1 (P1-21; P2-27: `DRAINED` re-exports the T8 constant;
  P2-28: `HotWaterWorld::burn`, R-up; P1-16).
- **Q-PC5d3-2** (plan check): the surface's kernel, which no variant covers.
  **Answered (provisional, D-W5-104, 2026-12-23):**
  `MeshKernel::TintSurface { rgb: IntRgb, alpha: u8, offset_y: i16 }` in
  core, added by this unit (§6).

## 12. Checks

- [x] All 31 functions read; each once.
- [x] Contract complete; the stop points named (C7, C10, C26).
- [x] Declarations compile.
- [x] `func_800F7620` is the rumble request (main: `rumble`, `Fading`), not
      a bounce; interrupt 0x52 goes through `send_interrupt_at_with_word`
      (plan check).
