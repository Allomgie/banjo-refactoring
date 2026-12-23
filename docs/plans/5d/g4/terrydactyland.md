# Plan: `world::environments::terrydactyland::{bonfire, dippy_pool, lake_rising_platform, wumba_wigwam}` (from `ch/bonfirecavern.c`, `ch/dippy.c` (the pool's part), `ch/lakemonster.c` (the platform's part), `ch/wumbawigwam.c`; decomp `dd255b2`)

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

Group 5d-4; conventions in `jiggywiggy_temple.md` §0.

> **Plan check 5d-4 (2026-12-23):** tool 30 = plan 30, names in full; the
> callees are main's items (`jiggywiggy_temple.md` §0.5 has the group's map
> and the reach of each); rows C3, C5, C6, C8 to C10, C12, C16, C18, C26 to
> C29 corrected against the C, C27's and C28's arms written out. Record:
> `PC_5d-4.md`.

## 0. The shared TUs

- **`ch/dippy.c`** (5c-4 `dippy.md`): the pool's seven functions
  (`chdippy_entrypoint_1`, `chdippy_entrypoint_2`, `chdippy_entrypoint_3`,
  `func_80800D84_chdippy`, `func_80800D9C_chdippy`,
  `func_80801110_chdippy`, `func_80801200_chdippy`) are this unit's. **Answer to Q-5c4-6
  (D-W5-103; before: as 5c-4 planned):** the splash and falling-water
  scripts lie in `DippyPoolData` beside the pool's own rows (mist, two
  sounds); 5c-4's Dippy reads them there (content to content, R-reach). The
  particle-end callback is `dippy_pool::particle_landed` (the name is
  this plan's, fixed), `pub`, a `fn(&mut W, &Vec3)` value both Dippy's
  spray and the pool's water pass to `set_last_bounce_callback` (R-hook;
  main's `BounceCallback` also gets the emitter's settings). **Order:** the
  pool lands before Dippy (D-W5-95) and needs nothing of Dippy's.
- **`ch/lakemonster.c`** (5b-3 `chompa.md`): the platform and its switch
  (`chlakemonster_entrypoint_1` to `chlakemonster_entrypoint_5`,
  `func_80801790_chlakemonster` to `func_80801EEC_chlakemonster`, 13
  functions) are this unit's. Read whole: 5b-3's statement holds — the
  two parts share no function and no state; the platform's rows of the
  data section (ripple and bubble scripts, the rise and loop sounds, two
  descriptors) are read by the platform only (`LakePlatformData`).

## 1. Summary

- **Bonfire** (0x3A9, a member of 4d L5's `fire`): burns; a shot or a
  strike from a marker that has an actor (`Marker::has_actor`) sends that
  marker `Message::IGNITED_BY` (APPLY_ROUND2 D3);
  struck in the burning state it hisses and smokes, goes out (state 1,
  not collidable) and relights after 6 seconds.
- **Dippy's pool** (0x441): in cutscene 0x36 the water level rises over
  six seconds (the map mesh's vertices offset), mist, falling water from
  above with splashes, a sound now and then; empty (−2000) before flag
  0x327, full after; in the credits full.
- **Lake platform** (0x301) and its switch (0x370): the timed switch on
  flag 0x187 opens the platform: it rises from −1000 with speed growing
  by 5 a frame, bubbles and ripples on alternate frames along three
  segments, a rising sound source whose volume and pitch follow the
  height, then fades.
- **Wumba's wigwam** (0x28D): grows when Mumbo's spell (pad 9) hits it:
  the Mumbo effect, a wobble of its scale with ghost copies, a sound,
  the glowbo reward; the player enters (warp to 0x122 or 0x11E) when the
  wigwam is grown (0x18A).

## 2. Contract (ids C)

| Id | Original | Reads / writes | Calls, in order | Stops, raw | Domain | Adapter |
|---|---|---|---|---|---|---|
| C1 | `chbonfirecavern_entrypoint_0` (F1) | – | – | – | – | descriptor: update F4, alternative `follow_path`, draw `fire::draw_fire`, handlers `func_80108ED0`, first update F2, message F3 |
| C2 | `func_8080000C_chbonfirecavern` (F2) | scale | `fire::init_fire(scale, variant as f32, 30, 5)`; `set_fire_sound_range(500, 4000)`; `set_scale(1.0)` | – | – | – |
| C3 | `func_80800080_chbonfirecavern` (F3) | state, local word 3 | `SHOT`/`STRUCK`: the sender's `Marker::has_actor` (+0x18 bit 0, D-W5-96) → `send_to_marker(sender, Message::IGNITED_BY, 0)`; `SHOT` → `start_animation(2)`, the collision stays as it is [D]; `STRUCK`: in state 2 a one-shot (hiss) and smoke by a script on a new emitter (`func_800BABB8` with emitter 0: position, no point, scale 1.0); then `start_animation(1)`, `set_collidable(false)`, relight := 6.0. Else `fire::fire_on_message` | – | – | – |
| C4 | `func_80800190_chbonfirecavern` (F4) | local word 3, state | `step_timer(relight)`; `fire::update_fire`; expired and state 1 → state 2, collidable | – | – | – |
| C5 | `chdippy_entrypoint_1` (F5) | – | – | – | – | descriptor: update F8, alternative `follow_path`, draw `draw_with_message_setup` [`func_801018A4`], first update F7, message F9 |
| C6 | `chdippy_entrypoint_2` (F6) | – | `create_from_script(position, None, 1.2, 1, DippyPoolData.splash)` [D: K&R, the position the second register] | – | – | the callback's identity (R-hook) |
| C7 | `func_80800D84_chdippy` (F7) | lifecycle +0x65 bit 0 (16), local word 1 | `visible` off; home_y := y | – | – | – |
| C8 | `func_80800D9C_chdippy` (F8, update) | state, local, alpha, timer, `kind_index` (+0x79 high nibble) | FILLING 2: `step_timer(timer)`; level := `remap_cosine_eased(timer, 0, 6, 0, −2000)`; y := home_y + level; timer > 1 → `create_from_script(position, position, 1, 2, mist)`; else alpha := `(i32) remap_clamped(timer, 1, 0, 255, 0)`; `visible` on; `step_timer_or_expire(pour_time)` → off, `start_animation(FULL)`; else `step_timer_or_expire(sound_delay)` → `next_float_in(0.2, 0.5)`, the channel pool's `play(9, −1, position, fill sound)`; count by pour_time (< 15: `next_unit() < remap_clamped(pour_time, 15, 0, 1, 0)` → 1 or 0; else `(i32) remap_clamped(pour_time, 30, 0, 3, 1)`); count ≠ 0 → `add_emitter(count)`, from 6000 above, flags 0x200, `set_sphere_radius_range(500, 500)`, `run_particle_script(…, DippyPoolData.falling_water)`, `set_min_y(1500)`, `set_last_bounce_callback(particle_landed)`, `spawn_particles(count)`. EMPTY 1 / FULL 3: `run_mesh_kernel(map_layer_mesh_groups(1), 1 and then 2, MeshKernel::AddPositionY(level))`; the nibble counter −1, was 0 → delete. Then in **every** state `find_map_wibble(layer 1, 1)` → `set_wibble_height_offset((i16)(i32) level)`, and the kernel on mesh 2 (so twice on mesh 2 in EMPTY and FULL) | **Stop**: the alpha's and the counts' conversions; `level` → `i16` | states | F11 merged (Q-5d4-3) |
| C9 | `func_80801110_chdippy` (F9) | rotation y | `ACTIVATED` → F10, 1. `PRE_DRAW` → visible: `standard_pre_draw`, rotation y := `yaw_between_points(position, camera_position())`, `set_extra_scale((1, timer < 3 ? remap_clamped(timer, 3, 0, 5, 0.001) : 5, 1))`; 1. Else 0 | – | – | – |
| C10 | `func_80801200_chdippy` (F10) | state, local, nibble | `ending_cutscene_runs()` → nibble 2, level 0, FULL; `cutscene_runs(0x36)` → timer 6, FILLING, `visible`, pour_time 30, sound_delay := `next_float_in(0.2, 0.5)`; else 0x327 clear → nibble 2, level −2000, EMPTY, **return**; else nibble 2, level 0, FULL. Then `create_mesh_effect_as(layer 1, 0x659, 1, host 1)`; FILLING → `play_sound_script(position, a sound)`, where the position is the local block's first three words (level, home_y, pour_time) [D] | – | the four arms | – |
| C11 | `chdippy_entrypoint_3` (F11) | – | per vertex y := source y + `(i16)` the owner's level | – | – | **merged** into C8's kernel `MeshKernel::AddPositionY` (D-W5-72; was `OffsetField`; Q-5b4-7 (a), Q-5d4-3) |
| C12 | `func_80801790_chlakemonster` (F12, set state) | state, y, activity 14, local word 7, target_pitch | `start_animation(new)`; then by the state read back: SUNK → y := −1000; RISEN → `Actor::set_active(false)` (+0x7E bit 6 is activity bit 14), y := 0; RISING → pod shot 0 / 0x10, volume := 0, target_pitch (the speed) := 50 | – | – | – |
| C13 | `func_80801834_chlakemonster` (F13) | local 0..2, position | home := position; position := (0, 0, 0); 0x187 → F12(RISEN) else F12(SUNK) | – | – | – |
| C14 | `func_808018AC_chlakemonster` (F14) | – | nothing | – | – | – |
| C15 | `chlakemonster_entrypoint_1` (F15) | – | `ripple::spawn_ripple(RippleSize 0, position)` [`_fxripple_entrypoint_0`; D: one argument written, the position passes in its register] | – | – | the callback's identity |
| C16 | `chlakemonster_entrypoint_2` (F16) | the caller's two points | `add_emitter(6)`; `set_max_y((i16) floor)` [`func_800BA568`]; `set_last_bounce_callback(F15)`; `chance(0.5)` → both x −100 else +100; `run_particle_script(emitter, to, None, 1.0, ripples)`; `spawn_in_box(from, to, 6)` | **Stop**: floor → `i16` | – | – |
| C17 | `chlakemonster_entrypoint_3` (F17) | the caller's points | `add_emitter(3)`; both y += 200; `run_particle_script(emitter, to, None, 1.0, bubbles)`; `spawn_in_box(from, to, 3)` | – | – | – |
| C18 | `func_80801A60_chlakemonster` (F18, update) | y, target_pitch, target_yaw, timer, `loop_sound` (+0x5F), local word 7 | SUNK: nothing. RISING: y ≥ 0 → F12(RISEN), return; y += dt × speed; speed += 5; `frame_masked(1)` ≠ 0 (every other frame) → one of three segments by `next_int_in(0, 3)` at y − 3050 → F16, F17 (−3050 as the floor); then, still inside this test, timer ≤ 0 → one-shot at the segment's end as F16 and F17 moved it, timer := `next_float_in(1, 2)` × 0.15; else −= dt. Source none → `run_sound_script(None, position, loop)`, return; y < −750 → volume := `remap_clamped(y, −1000, −850, 0, 32000)`; pitch := `remap_clamped(y, −1000, 0, 0.05, 1)`; `set_source_volume((i32) volume)`, `set_source_pitch`, `run_sound_script(source, home, None)`. RISEN: source none → nothing; volume > 500 → × 0.7, pitch > 0.05 → × 0.7, the same three calls; else `finish_source`, none | **Stop**: the volume's conversion | states; `next_int_in` 0..2 (3 never drawn) | – |
| C19 | `func_80801E60_chlakemonster` (F19) | – | `OPEN` → F12(RISING), 1; else 0 | – | – | – |
| C20 | `chlakemonster_entrypoint_4` (F20) | – | – | – | – | descriptor: update F18, alternative `follow_path`, standard draw, on remove F14, first update F13, message F19 |
| C21 | `func_80801EA8_chlakemonster` (F21) | – | `switch::bind_timed(0x187)`; flag set → `set_collidable(false)` | – | – | – |
| C22 | `func_80801EE4_chlakemonster` (F22) | – | nothing | – | – | – |
| C23 | `func_80801EEC_chlakemonster` (F23) | – | `SWITCH_PRESSED` → `send_to_actor_id(0x301, OPEN, 0)`, `set_collidable(false)`, 1; else 0 | – | – | – |
| C24 | `chlakemonster_entrypoint_5` (F24) | – | – | – | – | descriptor: update `switch::update_timed`, handlers `switch::toggle_handlers`, on remove F22, first update F21, message F23 |
| C25 | `chwumbawigwam_entrypoint_0` (F25) | – | – | – | – | descriptor: update F27, alternative `follow_path`, draw F29, first update F26, message F30 |
| C26 | `func_80800000_chwumbawigwam` (F26) | scale, state, local 4..6 | only in map 0x112: scale := 2.8 with 0x18A set, else 1.0; the player inside the cylinder (`noticeable_player_within_cylinder(position, (i32)(scaled_model_radius × (transformation mask 0x40000 ? 1 : 0.6)), (i32)(mask ? 40 : scale × 280), 0)`) → F28(2) else F28(3); local 4..6 := 1. Any other map: nothing | **Stop**: the two conversions | in and out of map 0x112 | – |
| C27 | `func_80800158_chwumbawigwam` (F27, update) | state, local, scale, behaviour 29 | see "C27's arms" below | – | states 1..10 | – |
| C28 | `func_80800B9C_chwumbawigwam` (F28, set state) | latch, flag 19, behaviour 29, flags | the arms below, then `start_animation(state)` | – | each | – |
| C29 | `func_80800E04_chwumbawigwam` (F29, draw) | the ghost ring (content state), the draw's `render_mode` | block 1 present → `apply_magic_tint` first. In states 7 and 8 only: for i = 4 down to 1: ring[i] := ring[i − 1]; all three components non-zero → `set_extra_scale(ring[i])`, `set_alpha_and_stop_fade(160 − 30 × i)`, `render_mode` := 2, `set_standard_draw`; then ring[0] := local 4..6, `set_extra_scale` of it when non-zero, `render_mode` := 1. Always: `set_alpha_and_stop_fade(255)`, `set_standard_draw`; block 1 present → `draw_magic_effect` | – | – | the ring is **five** `Vec3` (60 of the two symbols' 64 bytes; the last 4 are not read); Q-5d4-8 |
| C30 | `func_80800FEC_chwumbawigwam` (F30) | – | `MUMBO_SPELL` spell 9 and state < 5 → F28(4), 1; else 0. `DIALOG_ENDED` → 1. `SHOT_END` → clear 0x9DE, 3 | – | – | – |

**C27's arms.** Column(h, r) is `update_magic_column(effect, h, r, 0, 0x28,
position, none, none)` then `update_magic_effect`; H the scaled model height
[`func_80103EF4`], R = scale × `vertex_radius` (+0x62); t is the effect's
`time_left` [`_sumumbofx_entrypoint_21`]; "finished" is `is_finished`.

| State | What it does |
|---|---|
| 1 | `set_active(false)` |
| 2, 3 | the cylinder test on the main player's position (`is_point_in_cylinder`, radius and height as C26). 2: outside → F28(3). 3: inside → `clear_prop_flag` [`func_8010A624`], `warp_with_camera_at_player_height(0x122 when 0x18A is set in map 0x112, else 0x11E; 1; yaw_to_player + 180)`; the state stays |
| 4 | 0x9DE set → F28(5) |
| 5 | Column(H, R); finished → F28(6) |
| 6 | Column(H, R); `fade_in_magic_effect(3.0)`; finished → F28(8) with 0x18A set, else F28(7) |
| 7 (grow) | t > 2.5: once (`kind_latch_2`) a one-shot; local 4..6 := `remap_cosine_eased(t, 4, 2.5, 1, 2)`. Else p := `remap_clamped(t, 2.5, 0, 1, 0)`; once (`kind_latch`) the second one-shot; local 4 and 6 := cos(p × 3 turns) × p + 1, local 5 := cos(p × 5 turns) × p + 1; scale := `remap_cosine_eased(t, 2.5, 0, 1, 2.8)`. Then Column(H × local 5, R × `max_f32(local 4, local 6)`); finished → F28(9); t ≤ 2.0 and behaviour 29 clear → `create_from_script(point, point, 1, 15, script)`, `play_packed_positional_sound`, behaviour 29 on |
| 8 (shrink) | p := `remap_clamped(t, 4, 0, 1, 0)`; once (`kind_latch`) a one-shot; local 4 and 6 := sin(p × 6 turns) × p / 2 + 1, local 5 := sin(p × 7 turns) × p / 2 + 1; scale := `remap_cosine_eased(t, 4, 2.5, 2.8, 1)`; the Column of 7; finished → F28(9) |
| 9 | Column(H, R); finished → F28(10) |
| 10 | F28(3) |

**C28's arms.**

| State | What it does |
|---|---|
| 4 | `reset_activity_radius(true)` (was `clear_activity_radius`), latch, flag 19, behaviour 29 off, `set_draw_layer(2)` |
| 5 | `create_magic_effect(1, 0x28, spell_target(MumboPad(9)))`, `reset_magic_effect`, `set_tint(0x7D, black)`, a read of 0x18A that nothing uses, `set_scale(1.5)`, `begin_fade_in(3)`, `send_to_actor_id(MUMBO_PAD (0x2B0), mumbo_pad::messages::MUMBO_PAD_FREE, 9)`, pod shot 0xE / 0x210, set 0x57D |
| 6 | `begin_held(3)` |
| 7, 8 | `begin_steady(4)`; set (7) or clear (8) 0x18A |
| 9 | `begin_fade_out(3)`; scale := 2.8 with 0x18A set, else 1; local 4..6 := 1; `glowbo::queue_reward` |
| 10 | `free_magic_effect(1)`, `set_draw_layer(0)`, set 0x9DF, `reset_activity_radius(false)` |


Exceptions: O9 at C8, C16, C18, C26. None of O6, O7.

## 3. State

| Original | Class | Becomes |
|---|---|---|
| bonfire local word 3; block 0 (4d L5's fire) | game state | T1 `BonfireLocal`; L5's |
| pool local words 0..3; timer; +0x79 high nibble (a frame counter) | game state | T2 `PoolLocal`; private view over `kind_index` (Q-5d4-4) |
| platform local 0..2 (home), word 7 (volume); target_pitch (speed); target_yaw (pitch); timer; +0x5F (the source) | game state | T3 `PlatformLocal`; O3 views `rise_speed`, `source_pitch`; main's `Actor::loop_sound: Option<SourceId>` (Q-5d4-4) |
| wigwam local 4..6; data block 1 (4d L5 `MagicEffect`); behaviour 29 | game state | T4 `WigwamLocal`; L5's |
| `B_808011C0`, `B_808011F0` (the ghost ring, 48 + 16 bytes) | content state (`.bss`, the code writes it) | T5 `GhostRing([Vec3; 5])` in `Content::environments` (Q-5d4-8) |
| scripts, sounds, segments' points, radii | ROM | `DippyPoolData`, `LakePlatformData`, `WigwamData` |

## 4. Types (ids T)

`terrydactyland.rs`: T1–T5; state modules of the pool (`EMPTY 1,
FILLING 2, FULL 3`), the platform (`SUNK 1, RISING 2, RISEN 3`), the
wigwam (`INACTIVE 1 … DONE 10`).

## 5. Functions (ids F)

| Id | Original | Rust item | Kind |
|---|---|---|---|
| F1–F4 | bonfire's | `bonfire_info`, `first_update`, `on_message`, `update` | ported |
| F5–F10 | pool's six | `pool_info`, `particle_landed` (pub), `first_update`, `update`, `on_message`, `activated` | ported |
| F11 | `chdippy_entrypoint_3` | – | merged into F8 (Q-5d4-3) |
| F12–F24 | platform's 13 | `set_state`, `platform_first_update`, `platform_on_remove`, `ripple_on_landing`, `emit_ripples`, `emit_bubbles`, `platform_update`, `platform_on_message`, `platform_info`, `switch_first_update`, `switch_on_remove`, `switch_on_message`, `switch_info` | ported |
| F25–F30 | wigwam's six | `wigwam_info`, `first_update`, `update`, `set_state`, `draw`, `on_message` | ported |

30 functions: 29 ported, 1 merged.

## 6. The cut

Four modules as the mapping. The lake switch is not an N-3 member of
5a-2's form: it sends `OPEN` and turns off its collision, reply 1,
without the library; it keeps its own hooks (as Q-5d4-2).

## 7. Idioms

K5; F16, F17 write the caller's points (`&mut Vec3`); F8's emitter calls
in the C's order.

## 8. Names (ids N)

Flags 0x327 (`DIPPY_POOL_FILLED`, p), 0x187 (`LAKE_PLATFORM_RAISED`, p),
0x18A, 0x57D, 0x9DE, 0x9DF; cutscene 0x36; maps 0x112, 0x11E, 0x122;
actors 0x28D, 0x2B0, 0x301, 0x370, 0x3A9, 0x441; mesh 0x659; messages
0x92 `Message::IGNITED_BY` (APPLY_ROUND2 D3),
0xBB 5a-2's `mumbo_pad::messages::MUMBO_PAD_FREE` (D-W5-103). The
dippy pool's kernel is 5b-4's `MeshKernel::AddPositionY` (D-W5-72; was P4-08's
`LeafKernel::OffsetField`).

## 9. For the specification and the adapter

The callbacks' identities (C6, C15); the random draws in order (C8, C16,
C18); the source's volume per frame.

## 10. Considered and rejected

- Module constants for 0x90 (`terry_eggs::messages::HATCHLING_BURST`)
  and 0x92 (`bonfire::messages::FIRE_DOUSED`), round 1's reading: the
  meanings do not differ (APPLY_ROUND2 D2, D3).
- The two shared scripts in 5c-4's `DippyData` (Q-5c4-6 as first planned):
  Dippy lands later and already needs the pool's callback, so that was a
  cycle (D-W5-103).

## 11. Open questions

- **Q-5d4-8** (5-0 K6): the wigwam's ghost ring lives in `.bss` (shared
  by every wigwam; one is loaded at a time) and the draw writes it.
  Recommendation: content state `Content::environments.wigwam_ghosts`
  (zero initial value), as K6's state the code writes.
  **Answered (2026-12-12, P2-05):** as planned: content state (K6),
  zeroed at load.
- **Q-5d4-9** (stage F, the message names): 0x18 `HATCH_STEP`, 0x60
  `BRIDGE_EXTEND`, 0x90 `HATCHLING_BURST`, 0x92 `FIRE_DOUSED`, 0xA0
  `TALK_QUERY`, 0xBB `WIGWAM_SPELL` are this group's working names
  (none in another plan found). Recommendation: as named.
  **Answered (2026-12-12, P1-03):** 0x60 `BRIDGE_EXTEND` and 0xA0
  `TALK_QUERY` as named; 0x18 and 0xBB module constants (another plan
  has its own meaning: 5a-5's `HATCH`, 5a-2's `MUMBO_PAD_FREE`); 0x90
  and 0x92 module constants because the meaning differs from 4d L5's
  `EXPLODED` and 4c g6's `DROP_LIGHT` (`jiggywiggy_temple.md` §0.2).
  **Round 2 (2026-12-13, APPLY_ROUND2 D2, D3):** 0x90 has one sender,
  the exploder, so the eggs use 4d L5's global `EXPLODED`
  (`HATCHLING_BURST` goes); 0x92 is the fire's `IGNITED_BY` (the port's
  `effects::fire`; 4c g6's `DROP_LIGHT` is the eggs' flag bit, not the
  message), so `FIRE_DOUSED` goes (§10).

- **PC-5d4-3** (plan check 5d-4): 0xBB as 5a's
  `mumbo_pad::messages::MUMBO_PAD_FREE` instead of `WIGWAM_SPELL` (C28):
  see `PC_5d-4.md` §6.
  **Answered (provisional, D-W5-103, 2026-12-23):** `MUMBO_PAD_FREE`; `WIGWAM_SPELL`
  goes. The catalogue's second name `CUTSCENE_PROP_STATE` is a separate
  clean-up, not this unit's. For the author: changes P1-03.
- **PC-5d4-5** (plan check 5d-4): the home of the splash and
  falling-water scripts, as the pool lands before Dippy (C6, C8): see
  `PC_5d-4.md` §6.
  **Answered (provisional, D-W5-103, 2026-12-23):** both in `DippyPoolData` (this
  unit); Dippy reads them there (`dippy.md` T1). For the author: changes
  P3-04.

## 12. Checks

`cargo check` clean. The wigwam's arms are written out since the plan
check 5d-4 (C27, C28).
