# Plan: `world::environments::terrydactyland::{bonfire, dippy_pool, lake_rising_platform, wumba_wigwam}` (from `ch/bonfirecavern.c`, `ch/dippy.c` (the pool's part), `ch/lakemonster.c` (the platform's part), `ch/wumbawigwam.c`; decomp `dd255b2`)

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

Group 5d-4; conventions in `jiggywiggy_temple.md` §0.

## 0. The shared TUs

- **`ch/dippy.c`** (5c-4 `dippy.md`): the pool's seven functions
  (`chdippy_entrypoint_1`, `_2`, `_3`, `80800D84`, `80800D9C`,
  `80801110`, `80801200`) are this unit's. **Answer to Q-5c4-6: agreed
  as 5c-4 planned.** The splash and falling-water scripts stay in 5c-4's
  `DippyData`; the pool reads them there (content to content, R-reach);
  the pool's own rows (mist, two sounds) are `DippyPoolData`. The
  particle-end callback is `dippy_pool::particle_landed` (the name is
  this plan's, fixed), `pub`, a `fn(&mut W, &Vec3)` value both Dippy's
  spray and the pool's water pass to `on_particle_end` (R-hook).
- **`ch/lakemonster.c`** (5b-3 `chompa.md`): the platform and its switch
  (`chlakemonster_entrypoint_1` to `_5`, `80801790` to `80801EEC`, 13
  functions) are this unit's. Read whole: 5b-3's statement holds — the
  two parts share no function and no state; the platform's rows of the
  data section (ripple and bubble scripts, the rise and loop sounds, two
  descriptors) are read by the platform only (`LakePlatformData`).

## 1. Summary

- **Bonfire** (0x3A9, a member of 4d L5's `fire`): burns; a shot or a
  strike from a marker with bit 0 of its +0x18 word set sends that marker
  `fire::IGNITED_BY` (APPLY_ROUND2 D3);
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
| C2 | `8080000C` (F2) | scale | `fire::init_fire(scale, variant as f32, 30, 5)`; `set_fire_sound_range(500, 4000)`; `set_scale(1.0)` | – | – | – |
| C3 | `80800080` (F3) | state, local word 3 | `SHOT`/`STRUCK`: the sender marker's +0x18 bit 0 → `send_to_marker(sender, fire::IGNITED_BY, 0)`; `SHOT` → state 2; `STRUCK`: in state 2 a hiss and smoke particles; state 1, `set_collidable(false)`, relight := 6.0. Else `fire::fire_on_message` | – | – | – |
| C4 | `80800190` (F4) | local word 3, state | `step_timer(relight)`; `fire::update_fire`; expired and state 1 → state 2, collidable | – | – | – |
| C5 | `chdippy_entrypoint_1` (F5) | – | – | – | – | descriptor: update F8, alternative `follow_path`, draw `func_801018A4`, first update F7, message F9 |
| C6 | `chdippy_entrypoint_2` (F6) | – | `particles_at(position, None, 1.2, 1, DippyData.splash)` [D: K&R, the position the second register] | – | – | the callback's identity (R-hook) |
| C7 | `80800D84` (F7) | lifecycle +0x65 bit 0 (16), local word 1 | `visible` off; home_y := y | – | – | – |
| C8 | `80800D9C` (F8, update) | state, local, alpha, timer, `kind_presentation` +0x79 high nibble | FILLING 2: `step_timer(timer)`; level := `remap(timer, 0, 6, 0, −2000)`; y := home_y + level; timer > 1 → `particles_at(position, position, 1, 2, mist)`; else alpha := `(i32) remap_clamped(timer, 1, 0, 255, 0)`; `visible` on; `step_timer_or_expire(pour_time)` → off, `start_animation(FULL)`; else `step_timer_or_expire(sound_delay)` → `random_in(0.2, 0.5)`, `play_on_channel(9, −1, position, fill sound)`; count by pour_time (< 15: `random() < remap_clamped(…)` → 1 or 0; else `(i32) remap_clamped(pour_time, 30, 0, 3, 1)`); count → `new_emitter(count)`, from 6000 above, `set_flags(0x200)`, `set_sphere_radius_range(500, 500)`, `emitter_preset(…, DippyData.falling_water)`, `set_limit(1500)`, `on_particle_end(particle_landed)`, `spawn(count)`. EMPTY 1 / FULL 3: `run_leaf_kernel(layer 1, meshes 1 and 2, OffsetField { level })`; the nibble counter −1, was 0 → delete. Then `find_wibble(layer 1, 1)` → `set_wibble_height_offset((i16)(i32) level)`; `run_leaf_kernel(layer 1, 2, OffsetField)` | **Stop**: the alpha's and the counts' conversions; `level` → `i16` | states | F3 merged (Q-5d4-3) |
| C9 | `80801110` (F9) | rotation y | `ACTIVATED` → F10, 1. `PRE_DRAW` → visible: `standard_pre_draw`, yaw := `yaw_to(position, camera_position())`, `set_model_extra_scale((1, timer < 3 ? remap_clamped(timer, 3, 0, 5, 0.001) : 5, 1))`; 1. Else 0 | – | – | – |
| C10 | `80801200` (F10) | state, local, nibble | the ending cutscene → nibble 2, level 0, FULL; cutscene 0x36 → timer 6, FILLING, `visible`, pour_time 30, sound_delay := `random_in(0.2, 0.5)`; else 0x327 clear → nibble 2, level −2000, EMPTY, **return**; else nibble 2, level 0, FULL. Then `create_mesh_effect_as(layer 1, 0x659, 1, 1)`; FILLING → `play_script_at(local, a sound)` | – | the four arms | – |
| C11 | `chdippy_entrypoint_3` (F11) | – | per vertex y := source y + `(i16)` the owner's level | – | – | **merged** into C8's kernel `OffsetField` (Q-5b4-7 (a), Q-5d4-3) |
| C12 | `80801790` (F12, set state) | state, y, +0x7E bit 6, local word 7, target_pitch | `start_animation(new)`; then by the state read back: SUNK → y := −1000; RISEN → +0x7E bit 6 off, y := 0; RISING → pod shot 0 / 0x10, volume := 0, target_pitch (the speed) := 50 | – | – | – |
| C13 | `80801834` (F13) | local 0..2, position | home := position; position := (0, 0, 0); 0x187 → F12(RISEN) else F12(SUNK) | – | – | – |
| C14 | `808018AC` (F14) | – | nothing | – | – | – |
| C15 | `chlakemonster_entrypoint_1` (F15) | – | `ripple_at(water 0, …)` [`_fxripple_entrypoint_0`; D: one argument written, the position passes in its register] | – | – | the callback's identity |
| C16 | `chlakemonster_entrypoint_2` (F16) | the caller's two points | `new_emitter(6)`; `set_floor_height((i16) floor)`; `on_particle_end(F15)`; `chance(0.5)` → both x −100 else +100; `emitter_preset(to, ripples)`; `emit_between(from, to, 6)` | **Stop**: floor → `i16` | – | – |
| C17 | `chlakemonster_entrypoint_3` (F17) | the caller's points | `new_emitter(3)`; both y += 200; `emitter_preset(to, bubbles)`; `emit_between(from, to, 3)` | – | – | – |
| C18 | `80801A60` (F18, update) | y, target_pitch, target_yaw, timer, +0x5F, local word 7 | RISING: y ≥ 0 → F12(RISEN), return; y += dt × speed; speed += 5; `frame_parity(1)` → one of three segments by `random_int_in(0, 3)` at y − 3050 → F16, F17 (−3050 as the floor); timer ≤ 0 → one-shot at the segment's end, timer := `random_in(1, 2)` × 0.15; else −= dt. Source none → `start_source(position, loop)`, return; y < −750 → volume := `remap_clamped(y, −1000, −850, 0, 32000)`; pitch := `remap_clamped(y, −1000, 0, 0.05, 1)`; `set_source_volume((i32) volume)`, `set_source_pitch`, `move_source(home)`. RISEN: source: volume > 500 → × 0.7, pitch > 0.05 → × 0.7, apply; else `finish_source`, none | **Stop**: the volume's conversion | states; `random_int_in` 0..2 (3 never drawn) | – |
| C19 | `80801E60` (F19) | – | `OPEN` → F12(RISING), 1; else 0 | – | – | – |
| C20 | `chlakemonster_entrypoint_4` (F20) | – | – | – | – | descriptor: update F18, alternative `follow_path`, standard draw, on remove F14, first update F13, message F19 |
| C21 | `80801EA8` (F21) | – | `switch::bind_timed(0x187)`; flag set → `set_collidable(false)` | – | – | – |
| C22 | `80801EE4` (F22) | – | nothing | – | – | – |
| C23 | `80801EEC` (F23) | – | `SWITCH_PRESSED` → `send_to_actor_id(0x301, OPEN, 0)`, `set_collidable(false)`, 1; else 0 | – | – | – |
| C24 | `chlakemonster_entrypoint_5` (F24) | – | – | – | – | descriptor: update `switch::update_timed`, handlers `switch::toggle_handlers`, on remove F22, first update F21, message F23 |
| C25 | `chwumbawigwam_entrypoint_0` (F25) | – | – | – | – | descriptor: update F27, alternative `follow_path`, draw F29, first update F26, message F30 |
| C26 | `80800000` (F26) | scale, state, local 4..6 | map 0x112: scale by 0x18A; the player inside the cylinder (`noticeable_player_within_cylinder(position, (i32)(radius × (form 0x40000 ? 1 : 0.6)), (i32) height, 0)`) → state 2 else 3; local 4..6 := 1 | **Stop**: the two conversions | – | – |
| C27 | `80800158` (F27, update) | state, local, scale, behaviour 29 | 1: `set_active(false)`; 2, 3: the cylinder tests (`point_in_cylinder`, `func_800F00A4`); 3 entering → `set_prop_flag` [`func_8010A624`], `warp_with_camera_at_player_height(0x122 or 0x11E, 1, yaw + 180)`; 4: 0x9DE → F28(5); 5..9: the Mumbo effect (`update_magic_column`, `update_magic_effect`, `fade_in_magic_effect`, `magic_time_left`, `magic_is_finished`) and the grow or shrink with the sine/cosine wobble writing local 4..6 and the scale; growing: particles and once (behaviour 29) `play_packed_at`; 10 → 3 | – | states 1..10 | – |
| C28 | `80800B9C` (F28, set state) | latch, flag 19, behaviour 29, flags | 4: `clear_activity_radius(true)` (P2-25; was `kit::util::enable`), latch, flag 19, bit 29 off, `set_target_class(2)`; 5: `create_magic_effect(… spell_target(MumboPad(9)))`, `send_to_actor_id(0x2B0, WIGWAM_SPELL, 9)`, pod shot 0xE / 0x210, set 0x57D; 7 / 8: set / clear 0x18A; 9: scale, `queue_glowbo_reward`; 10: `free_magic_effect`, set 0x9DF, `enable(false)`; then `start_animation` | – | each | – |
| C29 | `80800E04` (F29, draw) | the ghost ring (content state) | the ring of four earlier scales copied along, the actor drawn at each with the alpha steps, then `standard_draw` | – | – | Q-5d4-8 |
| C30 | `80800FEC` (F30) | – | `MUMBO_SPELL` spell 9 and state < 5 → F28(4), 1; else 0. `DIALOG_ENDED` → 1. `SHOT_END` → clear 0x9DE, 3 | – | – | – |

Exceptions: O9 at C8, C16, C18, C26. None of O6, O7.

## 3. State

| Original | Class | Becomes |
|---|---|---|
| bonfire local word 3; block 0 (4d L5's fire) | game state | T1 `BonfireLocal`; L5's |
| pool local words 0..3; timer; +0x79 high nibble (a frame counter) | game state | T2 `PoolLocal`; neutral view `presentation_counter` (Q-5d4-4) |
| platform local 0..2 (home), word 7 (volume); target_pitch (speed); target_yaw (pitch); timer; +0x5F (the source) | game state | T3 `PlatformLocal`; O3 views `rise_speed`, `source_pitch`; `Option<SourceRef>` (Q-5d4-4) |
| wigwam local 4..6; data block 1 (4d L5 `MagicEffect`); behaviour 29 | game state | T4 `WigwamLocal`; L5's |
| `B_808011C0`, `B_808011F0` (the ghost ring, 48 + 16 bytes) | content state (`.bss`, the code writes it) | T5 `GhostRing` in `Content::environments` (Q-5d4-8) |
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
0x92 `fire::IGNITED_BY` (the port's `effects::fire`, APPLY_ROUND2 D3),
0xBB `wumba_wigwam::messages::WIGWAM_SPELL` (a module constant, P1-03). The
dippy pool's kernel is 5b-4's `LeafKernel::OffsetField` (P4-08).

## 9. For the specification and the adapter

The callbacks' identities (C6, C15); the random draws in order (C8, C16,
C18); the source's volume per frame.

## 10. Considered and rejected

- Module constants for 0x90 (`terry_eggs::messages::HATCHLING_BURST`)
  and 0x92 (`bonfire::messages::FIRE_DOUSED`), round 1's reading: the
  meanings do not differ (APPLY_ROUND2 D2, D3).
- The pool's scripts in this unit's data (Q-5c4-6's alternative): the
  spray is the first reader; agreed with 5c-4.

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

## 12. Checks

`cargo check` clean. Not checked: the wigwam's state arms 5..9 row by
row (the porter reads them per arm from the C).
