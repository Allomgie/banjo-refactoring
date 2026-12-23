# Plan: `world::environments::isle_o_hags::{bottles_party, hfp_entrance_bridge, jingaling_story}` (from `ch/bottles/party.c`, `ch/lava/entrancebridge.c`, `ch/lava/entrancebridgeswitch.c`, `ch/kingjinjobits.c`; decomp `dd255b2`)

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

Group 5d-4; conventions in `jiggywiggy_temple.md` §0.

> **Plan check 5d-4 (2026-12-23):** tool 25 = plan 25, names in full; the
> callees are main's items (`jiggywiggy_temple.md` §0.5 has the group's map
> and the reach of each); rows C5, C10, C15, C21, C23, C25 corrected against
> the C. Record: `PC_5d-4.md`.

## 1. Summary

- **Bottles' party** (after the game's end, flag 0x3B, until 0x43): the
  guests (0x4F8) talk on approach or, once 0x67C is set, say one line
  (0x154F) to the player in a form of the mask 0x601 within 500 after a delay; variant
  0x32 swaps its model. The party lights (0x4F9) cycle a colour from a
  palette row by their variant on a random period.
- **HFP entrance bridge** (0x38E) and its switch (0x38F): the switch
  (flag 0x391) tells the bridge to extend (0x60) and shows it (pod shot
  5); the bridge's two mesh parts slide out with a loop sound, then a
  one-shot, a shake and a rumble.
- **Jingaling's story** (0x4EB): the scenes around King Jingaling by
  map: the Wooded Hollow greeting, the walk to the throne, the life-sap
  scene (the map's parts 1–3 switched, the mesh faded by a radius), the
  restoration, the castle gate; deleted where no scene applies.

## 2. Contract (ids C)

| Id | Original | Reads / writes | Calls, in order | Stops, raw | Domain | Adapter |
|---|---|---|---|---|---|---|
| C1 | `chbottlesparty_entrypoint_0` (F1) | – | – | – | – | descriptor: update F4, alternative update `follow_path`, standard draw, first update F3, message F5 |
| C2 | `chbottlesparty_entrypoint_1` (F2) | – | – | – | – | descriptor: update F10, first update F9, message F11 |
| C3 | `func_80800018_chbottlesparty` (F3) | – | 0x3B clear → `mark_for_deletion`; else `set_draw_layer(actor, 0)` [`func_8010A800`] | – | – | – |
| C4 | `func_8080005C_chbottlesparty` (F4) | state | F8 (nothing); state 1 → F7 | – | – | – |
| C5 | `func_8080009C_chbottlesparty` (F5) | local word 4 | `DIALOG_ENDED` → talk_delay := 6.0, `start_animation(1)`; `DIALOG_AIM_YOURSELF` → `set_shot_scaled(framing row, scale)` (the scale's bits in the integer register: o32 passes it so, no [D]); `ACTIVATED` → F6; others 0 | – | – | – |
| C6 | `func_80800138_chbottlesparty` (F6) | – | variant 0x32 → `set_model(actor, 0x653, 0)` | – | – | – |
| C7 | `func_80800170_chbottlesparty` (F7) | local word 4, state | 0x43 clear: 0x67C clear → `kit::talk::approach(actor, position, ApproachDialog row)`; else `has_transformation_in(main, 0x601)` and `player_within(position, 500)` [`func_8010CAC0`] and `step_timer_or_expire(talk_delay)` → `start_dialog(marker, 0x154F, 4, None, 15)`, `start_animation(2)` | – | each | – |
| C8 | `func_8080022C_chbottlesparty` (F8) | – | nothing | – | – | – |
| C9 | `func_80800234_chbottlesparty` (F9) | local words 4, 5; timer; `kind_value` | 0x3B clear or 0x43 set → `mark_for_deletion`; else period := `next_float_in(0.4, 0.6)`; timer := `next_float_in(0, period)`; `kind_value` := variant − 0x32 (≥ 5 → 0); light := `allocate_light`; `set_light_radii`: scale × 300, × 600; `set_light_position(position)` | – | variant rows 0..4 | – |
| C10 | `func_80800330_chbottlesparty` (F10) | timer | light ≠ 0 → b := `curve_lookup::evaluate(fraction_of_period(timer, period), curve row, 3)`; `model_centre` (unused); colour := `lerp_int_rgb(from the base colour, to the palette row by kind_value, b)`; `set_light_colour`; timer += dt. **Data:** `kind_value` reaches 4 (C9) and the palette table has rows 0 to 3; row 4 reads the three words behind it, which are the base colour, so the port's table has five rows, the last a copy | – | `kind_value` 0..4 | – |
| C11 | `func_808003E4_chbottlesparty` (F11) | – | reply 0 | – | – | – |
| C12 | `chlavaentrancebridge_entrypoint_0` (F12) | – | – | – | – | descriptor: update F15, alternative update `follow_path`, draw `func_8010A730` (4a), first update F13, message F14 |
| C13 | `func_80800000_chlavaentrancebridge` (F13) | timer | timer := −2750 | – | – | – |
| C14 | `func_80800010_chlavaentrancebridge` (F14) | state | `ACTIVATED` and 0x391 → `start_animation(EXTENDED)`; `BRIDGE_EXTEND` → `start_animation(EXTENDING)` | – | – | – |
| C15 | `func_8080008C_chlavaentrancebridge` (F15) | timer, state | parts := `find_map_controller(0x190)`, `(0x191)` [`_idworld_entrypoint_3`]; offset := −2750 in any state but these: EXTENDING: `update_loop_sound(on)`, timer += 450 × dt; ≥ 0 → 0, `start_animation(EXTENDED)`, one-shot, `start_shake(axis 0, 20, 0.85)`, `request_constant(0, 1.0, 0.4)` (rumble); offset := timer. EXTENDED: offset := 0. Each part present: `ControllerEffect::hold_offset(Axis::Z, offset)` [`func_800EDCEC`]; part 0x191's offset is held at ≥ −1350 | – | states; part absent | – |
| C16 | `chlavaentrancebridgeswitch_entrypoint_0` (F16) | – | – | – | – | descriptor: update `switch::update`, first update F18, message F17; the switch is a `LinkedSwitch` member `BRIDGE_SWITCH` (flag 0x391, no pressers, deactivates when pressed, target 0x38E, `on_pressed` `BRIDGE_EXTEND`, no release message, shot node 5 with flags 16, `library_on_press: false`; P1-16) |
| C17 | `func_80800000_chlavaentrancebridgeswitch` (F17) | – | `SWITCH_PRESSED` → `send_to_actor_id(0x38E, BRIDGE_EXTEND, 0)`, `pod::main_enter_pod_with_node_camera(marker, None, 5, 16)`, reply 1; else `switch::on_message` [D: one argument written; message and argument in their registers]: 5a-2's `on_message_linked` with `BRIDGE_SWITCH` (P1-16) | – | – | – |
| C18 | `func_8080005C_chlavaentrancebridgeswitch` (F18) | – | `switch::bind_flag(0x391)`, `deactivate_when_pressed` | – | – | – |
| C19 | `chkingjinjobits_entrypoint_0` (F19) | – | – | – | – | descriptor: update F21, alternative `follow_path`, draw `func_8010A730`, first update F20, message F22 |
| C20 | `func_8080000C_chkingjinjobits` (F20) | – | nothing | – | – | – |
| C21 | `func_80800014_chkingjinjobits` (F21, update) | state, timer, `kind_value`, latch, flag 19 | WOODED_HOLLOW 2: `PlayerSense::present()` ≠ 0 and `player_in_territory(actor)` → set 0x367, `start_dialog(marker, 0x1537, 0x44, None, 0x97)`, pod shot 9 / 0x10, state 1. WALK_TO_THRONE 3: flag 19 and latch → `set_control_lock(main, 0)`, `main_release_pod`, the director: `reset_cutscene_director`, `set_cutscene_map(0x18E)`, `set_cutscene_id(0x68)`, `suppress_theme_hold(true)`, `request_cutscene_map`. SAPPED_WAIT 4: 0x67A → `set_map_part(3, 1)`, set 0x360, state 5. SHRINK 5: `step_timer(timer)`; F25; expired → `set_map_part(3, 0)`, `mark_for_deletion`. RESTORED_WAIT 6: 0x67B → state 7, `set_map_part(3, 1)`; F25. GROW 7: as 5; expired → parts 1 on, 2 off, 3 off; clear 0x360, set 0x3B, clear 0x1A5; delete | – | each state | – |
| C22 | `func_8080029C_chkingjinjobits` (F22) | latch | `ACTIVATED` → F23; `DIALOG_ENDED` → F24(halves); `PLAYER_NOTICE` → latch, `set_control_lock(main, 1)`; `SHOT_END` → map 0x14F → `mark_for_deletion`; reply 3; others 0 | – | – | – |
| C23 | `func_80800354_chkingjinjobits` (F23) | state, timer, `kind_value` | by `current_map`: 0x142: `cutscene_runs(0x66)` → pod shot 0x4B with flags 0x900, or 0x2900 when `previous_map` is 0x143; `start_dialog(0x154D, 0x44, None, 0xAE)`; else not in a cutscene, 0x360 and 0x3B clear, entrance 1, `collected_state(jiggy 0x5A)` non-zero (−1 counts) → `props_of_id_and_selector(0x154, 0x32)` [`_subaddiemarker_entrypoint_1`], the main player's drone by slot (`reset_walk`, `set_pass_through(1)`, `set_on_arrival(forward_player_notice, marker)`, `walk_to(prop, WalkPace::Speed(200))`), `start_dialog(0x154C, 0x44, None, 0xAE)`, state 3, pod shot 0x4C / 0x2030; in every case parts 1 := !0x360, 2 := 0x360, 3 off. 0x145–0x14E: no jiggy, no cutscene, `replace_progress_flag(0x67D, true)` was clear → `start_dialog(0x1536, 0xE, None, 0xAE)`. 0x14F: keep while 0x367 clear; state 2; `assign_territory_here` [`_subaddieDll_entrypoint_1`]. 0x190 / 0x198: state 4 / 6, `kind_value` 0 / 1, timer 12, parts 1 off, 2 and 3 on. 0x160 with entrance 4: `main_enter_pod(marker, PodOwner(0x15), 0x2000)`, `main_set_pod_camera_kind(1)`, `place_at_player`, `main_set_dialog_shot(5, 1)`, `start_dialog(0x14D7, 0xC, None, 0x22)`, state 8. None kept → `mark_for_deletion` | – | each map | – |
| C24 | `func_80800744_chkingjinjobits` (F24) | flag 19 | 0x1536 → `start_cutscene(0x142, 0x66, actor)` [D: a third argument the callee ignores]; 0x154C → `kind_latch_2` := 1; 0x14D7 → `main_leave_pod(false)`, `mark_for_deletion` | – | – | – |
| C25 | `chkingjinjobits_entrypoint_1` (F25) | – | the alpha callback: radius := `remap_cosine_eased(timer, 0, 12, …)`: `kind_value` 1 from 10 (timer 0) to 3000 (timer 12), so it shrinks as the timer runs down and the mesh appears; 0 from 3000 to 10, so it grows and the mesh vanishes. Per vertex by its distance to the centre row: < radius → alpha 0; > radius + 200 → 255; else `remap_clamped(distance − radius, 0, 200, 0, 255)` → `u8` | – | `kind_value` 0, 1; the three bands | **merged** into the call sites as `MeshKernel::FadeOutsideRadius { centre, radius }` run by `run_mesh_kernel(map_layer_mesh_groups(0), 1, …)`; the radius is computed before (Q-5d4-3; PC-5d4-1) |

Exceptions: none of O6, O7, O9.

## 3. State

| Original | Class | Becomes |
|---|---|---|
| guest local word 4 | game state | T1 `GuestLocal.talk_delay` |
| light local words 4, 5; timer; `kind_value` | game state | T2 `PartyLightLocal`; `kind_value` the palette row |
| bridge timer (+0x58) | game state | the offset (T25 timer used as a distance: O3 view `extension`) |
| story timer, `kind_value` (0 shrink, 1 grow), latch, flag 19 | game state | stage F fields, neutral views |
| framing, approach row, palette, curve; centre and radii rows; sounds | ROM | `BottlesPartyData`, `BridgeData`, `StoryData` |

## 4. Types (ids T)

Declarations: `isle_o_hags.rs`. T1 `GuestLocal`, T2 `PartyLightLocal`
(`light: LightRef`), state modules of the bridge (`RETRACTED 1`,
`EXTENDING 2`, `EXTENDED 4`) and the story (`TALKED 1` … `CASTLE_GATE 8`).

## 5. Functions (ids F)

| Id | Original | Rust item | Kind | Row |
|---|---|---|---|---|
| F1, F2 | getters | `guest_info`, `light_info` | ported | C1, C2 |
| F3–F11 | party's | `guest_first_update`, `guest_update`, `guest_on_message`, `guest_activated`, `guest_waiting`, `guest_nothing`, `light_first_update`, `light_update`, `light_on_message` | ported | C3–C11 |
| F12–F15 | bridge's | `bridge_info`, `bridge_first_update`, `bridge_on_message`, `bridge_update` | ported | C12–C15 |
| F16–F18 | switch's | `switch_info`, `switch_on_message` (5a-2's `on_message_linked`), `switch_first_update` (5a-2's `bind_linked`) | ported (P1-16) | C16–C18 |
| F19–F24 | story's | `story_info`, `first_update`, `update`, `on_message`, `start_for_map`, `dialog_ended` | ported | C19–C24 |
| F25 | `chkingjinjobits_entrypoint_1` | `fade_mesh` (the kernel's run) | merged (Q-5d4-3) | C25 |

## 6. The cut

Three modules as the mapping; the bridge's switch lives in the bridge's
module (5a-1's rule: a door's switch in the door's module).

## 7. Idioms

K5; F23 deletes last (`keep` decided first); F21's director calls in
the C's order.

## 8. Names (ids N)

Flags 0x3B (`GAME_COMPLETED`, p), 0x43, 0x67C, 0x391, 0x367, 0x360, 0x67A,
0x67B, 0x67D, 0x1A5; maps 0x142, 0x143, 0x145–0x14F, 0x160, 0x18E, 0x190,
0x198; actors 0x38E, 0x38F, 0x4EB, 0x4F8, 0x4F9; message 0x60
`BRIDGE_EXTEND`.

## 9. For the specification and the adapter

The story's map table (C23) per map; the bridge's offset per frame; the
party light's colour per frame.

## 10. Considered and rejected

- Own message hooks for the bridge switch (Q-5d4-2 (b), planned until
  answered): P1-16 keeps it in the `LinkedSwitch` family with
  `library_on_press: false`.

## 11. Open questions

- **Q-5d4-2** (5a-2, joins Q-5a2-3; N-3): the HFP bridge switch's press
  arm replies 1 and does not call `switch::on_message` (as 5a-1's slab
  switch, C19), while 5a-2's `on_message_linked` (F23) always returns
  the library's result. Options: (a) `LinkedSwitch` gets a field
  `library_on_press: bool` (false for the slab and the bridge); (b) both
  keep own message hooks. Recommendation (a), provisional; planned as
  (b) until 5a-2 adds the field.
  **Answered (2026-12-12, P1-16):** (a): 5a-2's `LinkedSwitch` has
  `library_on_press` (false for the bridge switch); F16 to F18 use
  `bind_linked` and `on_message_linked` (C16, C17).

- **PC-5d4-1** (plan check 5d-4; also `jiggywiggy_temple.md` C35): the
  form of C25's kernel: see `PC_5d-4.md` §6.
  **Answered (provisional, D-W5-103, 2026-12-23):** the core variant
  `MeshKernel::FadeOutsideRadius { centre: Vec3, radius: f32 }`; the
  radius is computed by `fade_mesh`, which carries the callback's alias.
  Local hunk on main, made by this unit: `crates/bt-game-core/src/world/mesh_fx.rs`
  (the variant, its kernel function and tests).

## 12. Checks

`cargo check` clean. Not checked: the director's names against 4d L2's
final F list (cited by C ids).
