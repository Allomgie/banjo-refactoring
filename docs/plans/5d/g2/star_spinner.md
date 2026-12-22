# Plan: `bt_game_content::world::environments::witchyworld::star_spinner`, `bt_game_content::world::environments::witchyworld::star_spinner::slow_switch`, `bt_game_content::world::environments::witchyworld::star_spinner::planet`, `bt_game_content::world::environments::witchyworld::star_spinner::star` (from `ch/starspinner/ctrl.c`, `ch/starspinner/planet.c`, `ch/starspinner/star.c`, decomp `dd255b2`)

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

> **Plan check 5d-2 (2026-12-22):** tool 28 = plan 28, names in full; §2.1 gives main's items (the
> group's map is `power_huts.md` §0.4; where a row's word differs, they
> win); D1 uses the power huts' kernel `MeshKernel::ScaleRgb` (D-W5-100), D3 is on main;
> row C25 written out from the C; the unit moves the mapping row of
> `chstarspinnerctrl_entrypoint_1` (P2-34, as D-W5-90); after `power_huts`; record `claude-workspace/wave5/coord/plancheck/PC_5d-2.md`.

Group 5d-2; shared sections in `power_huts.md` §0.

## 1. Summary

The Star Spinner ride. Its **controller** (0x337) is a third member of
the power hut library (`power_huts.md`): Mumbo powers it, it swaps two
map parts, fades the ambient light and the map's vertex colours, and at a
time point of the charge sets the map flag that starts the spin. The
**stars** (0x336) are platforms that rise and spin while a player stands
on them, each with a point light the controller's state colours. The
**planet** (0x334) spawns its **ring** (0x335); both turn while the ride
spins. The **egg target** (0x338, `slow_switch`) slows the stars when
shot. 28 functions: controller 10, slow switch 5, planet 6, star 7.

## 2. Contract (ids C)

Controller: data block 0 `SpinnerController` (the `PowerHut` part, then
the blend at +0x18). Star: local block T3 `StarLocal`; its partner
(+0x3C) is the controller's marker; lifecycle bit 20 `kind_latch` ("a
player is on it", set by `STOOD_ON_TALK`, cleared every update); the timer
(+0x58); the target yaw (+0x54); the loop sound (+0x5F). Egg target:
`kind_latch` ("hit"). Planet and ring: local words 4 and 5 (speeds).

| Id | Original | Reads / writes | Calls, in order | Stop points | Raw values | Wraps | Domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `chstarspinnerctrl_entrypoint_0`, `chstarspinnerctrl_entrypoint_1` | – | – | – | – | descriptors: controller (update C3, `follow_path`, draw `power_huts::library::draw`, first update C2, spawn hook, message C4); egg target (update C12, draw C13, first update C11, handlers, message C14) | – | registry rows | – |
| C2 | `func_80800018_chstarspinnerctrl` (controller: first update) | – | `library::first_update(spinner row)` | none | K&R | none | – | – | its result |
| C3 | `func_8080003C_chstarspinnerctrl` (controller: update) | blend | `library::update(row)`; state `CHARGING`: phase `SWITCHING_ON` → `set_map_part(2, 0)`, `(1, 1)`; phase `FLICKERING` → blend := `remap_clamped(light, 0, 1, 0.3, 1)`, `set_directional_light(lerp_int_rgb(dark, bright, blend), 0)`, C6; `passed_this_frame(10.75, row)` → set `STARS_SPINNING`. Every state: C9 | none | – | none | states, phases | – | the result of `update` |
| C4 | `func_80800184_chstarspinnerctrl` (controller: message hook) | blend | `ACTIVATED`: powered := flag `SPINNER_POWERED` or ending; part 2 := not, 1 := powered; blend := remap of light; not powered → C6, `set_directional_light(dark, 0)`; powered → set `STARS_SPINNING`; `library::on_message(row)` (reply dropped), `set_active(true)`, 1. Others: the library's reply | none | – | none | messages | – | – |
| C5 | `chstarspinnerctrl_entrypoint_2` (vertex callback) | the controller's blend through the marker | per vertex `scale_rgb8(to, from, blend)` (every group) | none | – | none | – | – | – |
| C6 | `func_808002B4_chstarspinnerctrl` (recolour) | – | `run_mesh_kernel(map_layer_mesh_groups(MapLayer::Opaque), 1, MeshKernel::ScaleRgb(blend))` (C5) | none | K&R | none | – | – | – |
| C7 | `chstarspinnerctrl_entrypoint_3` (`make_star_light`) | – | not powered and no ending → 0; else `allocate_light`, radii, colour bright, `set_light_position(position)`, `set_light_flags(9)`, the handle | none | the first parameter is not read; the handle as `i32` (0: none) | none | the flags | – | – |
| C8 | `chstarspinnerctrl_entrypoint_4` (`update_star_light`) | star partner; controller state | powered := as C7; no partner → 0. Powered and light 0 → light := C7, present → colour dim. Light 0 → 0. `set_light_position`; controller state 1, 2 → `free_light`, 0; 3, 4, 5 → colour bright; the light | none | the handle in and out as `i32` (T26 in the star's local word 6) | none | controller states 1..5 | – | – |
| C9 | `func_8080069C_chstarspinnerctrl` (`tint_stars`) | controller blend, state | colour: states 1, 2 dim; 3 `lerp_int_rgb(dim, bright, blend)`; 4, 5 bright; every actor 0x336 (`first_of_id` / `next_of_id`) `set_tint(star, colour)` | none | another state leaves the colour unset: outside the domain (the kind has states 1..5) | none | states 1..5 | – | – |
| C10 | (none: the controller's draw is the library's) | – | – | – | – | – | – | – | – |
| C11 | `func_80800374_chstarspinnerctrl` (egg target: first update) | `kind_latch` | flag `STARS_SLOWED` → `set_collidable(false)` (`func_8010A570`), latch := true | none | the C sets the latch by a byte store (bit 4 of +0x65): the same bit | none | the flag | – | – |
| C12 | `func_808003B8_chstarspinnerctrl` (egg target: update) | latch | latch and `frame_masked(3) == 0` → point := position, 40 along the yaw (`add_assign_xz_direction`), y + 30; `create_from_script(point, point, 0.8, 1, smoke)` | none | – | none | – | – | – |
| C13 | `func_8080044C_chstarspinnerctrl` (egg target: draw) | latch | `set_part_selector(1, !latch)`, `(2, latch)`; `draw_with_hook(actor, list, standard_pre_draw)` | none | the C passes the hook where the list is (the list in the argument registers) [D] | none | – | – | – |
| C14 | `func_808004CC_chstarspinnerctrl` (egg target: message hook) | latch | `SHOT`: `set_collidable(false)`, latch := true, set `STARS_SLOWED`, C15, `start_track(14)` (`func_800FC660`), `start_dialog(own marker, EGG_TARGET_HIT, 4, position, 0x22)`, 1. Others 0 | none | declared `int` | none | messages | – | – |
| C15 | `func_80800554_chstarspinnerctrl` (hit effects) | – | `create_from_script(position, none, 1.0, 8, burst)`, `(…, 0xC, sparks)`; `play_sound_script(position, crack)`, `(position, chime)`; `start_shake_at(0, 10, 0.9, position)`; `request_constant(0, 2.0, 0.25)` | none | the floats passed as their bits in integer arguments [D] | none | – | – | – |
| C16 | `chstarspinnerplanet_entrypoint_0`, `chstarspinnerplanet_entrypoint_1` | – | – | – | – | descriptors: planet 0x334 (update C17, `follow_path`, standard draw, first update C18, spawn hook); ring 0x335 (C19, C20) | – | registry rows | – |
| C17 | `func_80800018_chstarspinnerplanet` (planet: update) | local words 4, 5; rotation | flag `STARS_SPINNING`: word 5 := `approach(word 5, 20, 0.5)`, word 4 := `approach(word 4, 40, 0.8)`; yaw := `normalize_degrees(yaw + word 5 × dt)`, pitch likewise with word 4. Always `update_loop_sound(position, flag, hum)` | none | – | none | the flag | – | – |
| C18 | `func_808000E4_chstarspinnerplanet` (planet: first update) | – | `SPINNER_POWERED` or ending → set `STARS_SPINNING`; `defer_spawn(RING, position, 0, 0x32)` (4a g2 C13); map ≠ `STAR_SPINNER` → `clear_prop_flag`; `set_tint_components(0xA0, 0xA0, 0xA0)` | none | K&R: the position pointer as a word | none | the map | – | the result (declared `int`) |
| C19 | `func_80800170_chstarspinnerplanet` (ring: update) | word 5; yaw | flag → word 5 := `approach(word 5, 25, 0.6)`; yaw := `normalize_degrees(yaw − word 5 × dt)` | none | – | none | – | – | – |
| C20 | `func_808001E8_chstarspinnerplanet` (ring: first update) | – | C18 without the spawn | none | – | none | – | – | – |
| C21 | `chstarspinnerstar_entrypoint_0` | – | – | – | – | descriptor 0x336: update C22, `follow_path`, draw `draw_with_message_setup`, first update C23, spawn hook, message C24 | – | registry row | – |
| C22 | `func_8080000C_chstarspinnerstar` (star: update) | local; timer; latch; rotation; loop sound | powered := `SPINNER_POWERED` or ending; light := C8(actor, C27, light). `REST`: powered and latch → `start_animation(RISING)`, timer 1.5. `RISING`: yaw speed := (`STARS_SLOWED` ? 30 : 80) × spin direction; yaw := `normalize_degrees(yaw + dt × speed)`; C25; not latch or not powered → timer −= dt; below 0 or not powered → vertical direction positive → negated; `start_animation(SINKING)`; else timer 1.5. `SINKING`: the same yaw; C25 true → y := start y, `start_animation(REST)`; latch and powered → `RISING`, timer 1.5. Then latch := false; active := powered and state ≥ 2; active or a loop sound → pitch := `remap_clamped(y − start y, 0, 1900, 0.8, 1.2)`, `set_default_pitch`, `update_loop_sound(position, active, hum)`, `set_loop_pitch(pitch)` | none | the state read as `i32`; the integer speed factor converted to float | none | states 1..3; timer at 0 (band) | – | – |
| C23 | `func_80800320_chstarspinnerstar` (star: first update) | partner, light, target yaw, local | partner := the marker of `nearest_to_point(position, CONTROLLER, −1, 0)`; light := C7(actor, C27); target yaw := yaw; start := position; spin direction := yaw == 1.0 ? −1 : 1; yaw := 0; vertical direction := 1; map ≠ `STAR_SPINNER` → `clear_prop_flag` | none | the placement's yaw as a parameter (exact compare, O1); no controller: outside the domain (the C reads through null) | none | yaw 1.0 and others | – | – |
| C24 | `func_808003F8_chstarspinnerstar` (star: message hook) | latch | `STOOD_ON_TALK` → latch := true; `PRE_DRAW` → C26(argument); 1. Others 0 | none | – | none | – | – | – |
| C25 | `func_80800454_chstarspinnerstar` (`move_vertically`) | y; vertical direction | target := direction < 0 ? start y : start y + 1900; step := (target − y) × 0.05; `|step|` < 4 → ±4 with the step's sign, else `|step|` > `|max|` → max (max := `direction × (STARS_SLOWED ? 400 : 1000) × dt`, signed); y += step; direction < 0 and y < start y, or not and y > start y + 1900 → direction negated, true; else false | none | – | none | the bands at 4 and at the maximum; exactly at the ends | – | – |
| C26 | `func_808005F8_chstarspinnerstar` (`pre_draw`) | – | `standard_pre_draw`; slot := `texture_slot_of(the marker's model id)` as `u8`; slot ≠ 0, not powered, no ending → `set_texture_frame(slot, 0, 0)` | none | the argument is not read; the marker's halfword +0x14 (`Marker::model`, D3) | none | – | – | – |
| C27 | `func_80800660_chstarspinnerstar` (`light_point`) | – | a copy of the position (the C writes it to an overlay static and returns its address) | none | the static (`B_80800710`) is the overlay's own BSS, read by nobody else: a returned `Vec3` (O6) | none | – | the static is not compared | the static |

Exceptions to O6: C27 (a value returned for a static). O7: none. O9: none.

### 2.1 Main items of the calls (plan check 5d-2, 2026-12-22)

Trait `StarSpinnerServices: PowerHutServices`. The rest is
`power_huts.md` §0.4.

| Plan word (rows) | Original | Main item | Reach |
|---|---|---|---|
| the library (C1 to C4) | `_chpowerhut_entrypoint_0` to `_4` | `power_huts::library::{first_update, update, draw, on_message, passed_this_frame}` | the trait's supertrait |
| `set_directional_light` (C3, C4) | `func_800C8F08` | `LightList::set_directional_light(color: Option<&IntVec3>, direction: Option<&Vec3>)`: no world method; the row's 0 is `None` | S |
| the map's colours (C5, C6) | `_glid_entrypoint_0`, `func_800BEA88` | `run_mesh_kernel` with `MeshKernel::ScaleRgb(blend)` on mesh 1 of `MapLayer::Opaque` | S |
| the stars' light (C7, C8, C22, C23) | `func_800C8A98`, `func_800C8D4C`, `func_800C8E84`, `func_800C8CB8`, `func_800C8F64`, `func_800C8B84` | `LightServices` methods | existing trait |
| the ring (C18) | `func_80108A30` | `spawn::defer_spawn(RING, position, 0.0, 0x32)` | S |
| the pitch (C22) | `func_800C4B64`, `_subaddieaudioloop_entrypoint_0` | `SoundWorld::set_default_pitch`, `kit::audio::set_loop_pitch` | S |
| the texture (C26) | `func_800D731C`, `func_800DBE60` | `ModelWorld::texture_slot_of(Marker::model) -> u8`; `AnimTextures::set_frame` as `FireTorchServices::set_texture_frame(slot, entry, frame)` | S |
| the target's message (C14) | `_subaddiedialog_entrypoint_11`, `func_800FC660` | `kit::talk::start_dialog`, `MusicWorld::start_track(14)` | S |

## 3. State (ids T)

ROM: `StarSpinnerData { spinner: PowerHutRow, dark, bright_ambient, dim,
bright, radii, smoke, burst, sparks, crack, chime, planet_hum, star_hum }`
(O14). No content state.

## 4. Types (ids T)

```rust
/// T1. The controller's data block 0 (R-block; R-embed of `PowerHut`).
pub struct SpinnerController { pub hut: PowerHut, pub blend: f32 }
/// T2. The planet's and the ring's local block (R-local): the speeds.
pub struct PlanetLocal { pub unread_18: [u32; 4], pub pitch_speed: f32, pub yaw_speed: f32, pub unread_30: [u32; 2] }
/// T3. The star's local block (R-local).
pub struct StarLocal { pub start: Vec3, pub unread_24: u32, pub spin_direction: f32,
    pub vertical_direction: f32, pub light: i32, pub yaw_speed: f32 }
pub mod star::states { /* REST 1, RISING 2, SINKING 3 */ }
```

The controller's states are `power_huts::states`.

## 5. Functions (ids F)

| Id | Original | Rust item | Kind | Row | |
|---|---|---|---|---|---|
| F1 | `chstarspinnerctrl_entrypoint_0` | `controller_info` | kind | C1 | fixed |
| F2 | `chstarspinnerctrl_entrypoint_1` | `slow_switch::slow_switch_info` | kind (the getter is mapped to `star_spinner`, the hooks to `slow_switch`: the item lives in the submodule; the mapping row moves, P2-34, P4-05) | C1 | fixed |
| F3 | `func_80800018_chstarspinnerctrl` | `controller_first_update` | hook | C2 | fixed |
| F4 | `func_8080003C_chstarspinnerctrl` | `controller_update` | hook | C3 | fixed |
| F5 | `func_80800184_chstarspinnerctrl` | `controller_on_message` | hook | C4 | fixed |
| F6 | `chstarspinnerctrl_entrypoint_2` | `mesh_kernel(blend) -> MeshKernel` | private | C5 | preferred |
| F7 | `func_808002B4_chstarspinnerctrl` | `recolour_map` | private | C6 | preferred |
| F8 | `chstarspinnerctrl_entrypoint_3` | `make_star_light(world, position) -> Option<LightId>` | pub(super) | C7 | preferred |
| F9 | `chstarspinnerctrl_entrypoint_4` | `update_star_light(world, star, position, light: Option<LightId>) -> Option<LightId>` | pub(super) | C8 | preferred |
| F10 | `func_8080069C_chstarspinnerctrl` | `tint_stars` | private | C9 | preferred |
| F11 | `func_80800374_chstarspinnerctrl` | `slow_switch::first_update` | hook | C11 | fixed |
| F12 | `func_808003B8_chstarspinnerctrl` | `slow_switch::update` | hook | C12 | fixed |
| F13 | `func_8080044C_chstarspinnerctrl` | `slow_switch::draw` | draw hook | C13 | fixed |
| F14 | `func_808004CC_chstarspinnerctrl` | `slow_switch::on_message` | hook | C14 | fixed |
| F15 | `func_80800554_chstarspinnerctrl` | `slow_switch::play_hit_effects` | private | C15 | preferred |
| F16 | `chstarspinnerplanet_entrypoint_0`, `chstarspinnerplanet_entrypoint_1` | `planet::planet_info`, `planet::ring_info` | kind | C16 | fixed |
| F17 | `func_80800018_chstarspinnerplanet` | `planet::planet_update` | hook | C17 | fixed |
| F18 | `func_808000E4_chstarspinnerplanet` | `planet::planet_first_update` | hook | C18 | fixed |
| F19 | `func_80800170_chstarspinnerplanet` | `planet::ring_update` | hook | C19 | fixed |
| F20 | `func_808001E8_chstarspinnerplanet` | `planet::ring_first_update` | hook | C20 | fixed |
| F21 | `chstarspinnerstar_entrypoint_0` | `star::star_info` | kind | C21 | fixed |
| F22 | `func_8080000C_chstarspinnerstar` | `star::update` | hook | C22 | fixed |
| F23 | `func_80800320_chstarspinnerstar` | `star::first_update` | hook | C23 | fixed |
| F24 | `func_808003F8_chstarspinnerstar` | `star::on_message` | hook | C24 | fixed |
| F25 | `func_80800454_chstarspinnerstar` | `star::move_vertically(world, actor, dt) -> bool` | private | C25 | preferred |
| F26 | `func_808005F8_chstarspinnerstar` | `star::pre_draw(world, actor)` | private | C26 | preferred |
| F27 | `func_80800660_chstarspinnerstar` | `star::light_point(world, actor) -> Vec3` | private | C27 | preferred |

28 originals, 27 items (F16 holds two; C10 is no function). The light
handle crosses as `Option<LightId>`; the star keeps it in its local word
6 as the C (`StarLocal::light`, 0 for none). Trait `StarSpinnerServices` =
`PowerHutServices` + 4a g3 find, 4a g1 presentation, 4b music, 4d L1 dialog.

**Demand:** D1 (`power_huts.md`); D3 is on main as the
field `Marker::model` (`u16`); `func_80108A30` is main's
`spawn::defer_spawn`.

## 6. The cut

`star_spinner.rs` (F1, F3 to F10) with `slow_switch.rs`, `planet.rs`,
`star.rs` as the mapping's modules. The star calls F8 and F9 across the
module (`pub(super)`).

## 7. Idioms

- C3, C4: the library's calls first, then the controller looks its
  block up again (K5).
- C8: the controller is the star's partner, read through `of_marker`.
- C22: the star's latch is consumed every frame (set by `STOOD_ON_TALK` in
  the message pass, cleared at the end of the update).

## 8. Names (ids N)

N1 flags: `SPINNER_POWERED` 0xEA, `STARS_SPINNING` (flag 0, the map's
"ride runs" flag: a module name for `GameFlag::FLAG_0`, which the first
unit that needs it adds, D-W5-82), `STARS_SLOWED` 0x679. N2: `CONTROLLER` 0x337, `STAR`
0x336, `PLANET` 0x334, `RING` 0x335, `EGG_TARGET` 0x338; map
`STAR_SPINNER` 0xE6; text `EGG_TARGET_HIT` 0x10F4. N3 the slow switch is
the egg target (the mapping's module name kept).

## 9. For the specification and the adapter

- C25: the step bands (4, the maximum) and the ends; C22 the timer at 0.
- C23: the yaw parameter at 1.0 and other values.
- C27: the static's bytes are not compared.

## 10. Considered and rejected

- The light handle as an `i32` through the API (the C's word): kept only
  in the stored word; the functions pass `Option<LightId>`.
- A separate kind module for the controller (`controller.rs`): the
  mapping puts it at `star_spinner` itself.

## 11. Open questions

- **Q-5d2-4** (coordinator, mapping): the egg target's getter is mapped
  to `star_spinner`, its hooks to `star_spinner::slow_switch` (as
  Q-5c5-8). Recommendation: the getter to `slow_switch`; planned there.
  **Answered (2026-12-12, P2-34):** as recommended; the mapping row
  moves (P4-05, work item W-18).
- **Q-5d2-5** (4a g2): D3, the marker's model id. Recommendation: an
  accessor beside the marker's other fields.
  **Answered (2026-12-12, P1-17):** as recommended (§5, W-3).

- **Q-PC5d2-1** (plan check): the form and names of the new mesh kernels.
  **Answered (provisional, D-W5-100, 2026-12-22):** three closed variants of core's
  `MeshKernel`: `ScaleRgb(f32)`, `LerpRgb { from, t }`, `ScaleAlpha(f32)`;
  the callbacks' aliases stay on the content functions that choose them
  (here F6, `ScaleRgb`); `power_huts` adds them.

## 12. Checks

- [x] 28 functions, each with a row and an F id
- [x] no stop points; raw values named (K&R, float bits, the static)
- [x] no values of initialised data, no quoted C
- [x] declarations: `workers/p5/g5d2/src/witchyworld/star_spinner.rs`; compiled (group report)
