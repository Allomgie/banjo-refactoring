# Plan 5a-4 U5: four small machines — `interactables::beanstalk_patch`, `interactables::coin_box`, `interactables::link_pipe_fan`, `interactables::ufo_power_generator` (from `ch/beanstalkseed.c` (the planting spot), `ch/fair/coinbox.c`, `ch/linkpipefan.c`, `ch/lagoon/ufoint.c` (the generators), decomp `dd255b2`)

> **Decision round 5a (2026-12-19, provisional):** the decisions in the
> section "Decision round 5a" at the end of this plan override its text
> where the two differ (`claude-workspace/wave5/coord/plancheck/DECISIONS_5A_DRAFT.md`).

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

## 1. Summary

- **Beanstalk patch** (0x480, 6 functions): Banjo-Kazooie with a bean
  (item 0x50) hands a seed over (the kit's item exchange); watered
  (message 0x4B) it grows in eight eased segments over six seconds under a
  pod shot; grown, it is a climbing pole (4c). Flags `0x323 + variant`
  (planted), `0x325 + variant` (grown). The seed kind of the same TU is
  not in this group.
- **Coin box** (0x165, 13 functions): Witchyworld's talking coin slots
  (variants 0x32 to 0x34). The talk asks for the van (interrupt 0x46,
  P2-169); the van pays (4d T1 calls entry points 0 and 1); the box sets
  its flags, starts the music and tells its attraction (0x340 or 0x307).
- **Link-pipe fan** (0x29C, 6 functions): spinning fans (variants 0x33
  to 0x39, flag `0x15C + variant` once broken) that hurt on touch; a hit
  slows or stops one; a shot breaks a stopped one; a skeleton exploder
  takes the pieces. The blades' vertex alpha follows the speed (a mesh
  visitor).
- **UFO power generators** (0x1C4, 8 functions): hit enough times
  (ROM, by variant), one powers up its light and its part of the map's
  mesh (glow and texture scroll, two mesh visitors) and tells the
  UFO interior's controller (5d-3).

33 functions, all planned.

## 2. Contract (ids C…)

Random draws: C14 (one `next_float_in` per quarter turn above half speed).

| Id | Original | Reads / writes | Calls, in order | Stop points | Raw values | Argument domain |
|---|---|---|---|---|---|---|
| C1 | patch `func_80800328` [D] | – | `player_sense::player_in_territory(world, actor)` (`func_8010C500`; the caller's actor passes, asm checked); `PlayerWorld::item_count(main, 0x50)`; `has_transformation_in(main, 0x201)`; `PlayerWorld::in_first_person_family` (`func_800F6720`; was `player_test_6720`); `PlayerWorld::in_state_6f` (`func_800F66F0`; was `player_current_state`) | none | – | – |
| C2 | patch `func_808003D8` (update) | block 1, yaw, timer, `target_yaw` (growth), word 3, scale | by state (§7): item exchange; `first_of_id(0x481)`, `mark_marker_for_deletion`; C3; `physics::push_out::push_main_player_out_of_actor_sphere` (`func_8010C964`); the growth; `play_packed` (`func_800C3F48`, not on `SoundWorld` yet); `player_sense_position`, `within`, `kit::util::reset_activity_radius`, `PlayerWorld::offer_climb` (`func_800F7F50`; was `climb_pole`) | none (the packed pitch: `(u32)` of 511 to 1023) | the growth's float sums in the C's order (O9) | states 1 to 5 |
| C3 | patch `func_80800804` [D] | lifecycle bit 16, model, flags, timer, scale, `target_yaw` | 1: bit 16 := 0; 3: bit 16, `set_model(0x8CF, the marker's halfword +0x16)`, flag 0x323 + v; 4: `reset_activity_radius(…, true)`, `set_model(0x8DD, …)`, timer 0, scale 0.01, `CameraWorld::main_enter_pod_with_node_camera(Some(marker), None, 2v − 0x58, PodFlags(0x6810))`, growth 1, `play_packed`; 5: flag 0x325 + v, radius restored, scale 1, `set_prop_flag`; then `play_animation(state)` | none | the node `2v − 0x58` (variants 0x33, 0x34) | – |
| C4 | patch `func_80800950` [D] | – | 1, 2: nothing; 4: the standard draw, then (activity bit 12) the planted model at the position; else the standard draw | none | – | – |
| C5 | patch `func_80800A0C` (message hook) | top (words 4..6) | `SHOT_END` (0x0B, not in main's catalogue yet): `CameraWorld::main_release_pod(false)` (`capod_entrypoint_14`), `send_to_actor_id(0x40E, SPELL_DONE, 0)`, reply **4**; `MUMBO_SPELL` (0x4B; sender 5d-1's rainbow, P1-03) in state 3: C3(4), 1, else 0; `ACTIVATED`: top := position + (0, 2412 × scale × 0.8, 0); the flags pick 5, 3 or 1; 1 | none | the C's test `v >= 51 \|\| v < 53` is always true: no test | – |
| C6 | `chbeanstalkseed_entrypoint_1` | – | – | none | – | – |
| C7 | box `func_80800000` [D] | – | `rows[v − 0x32].talked` | **the C indexes a table through a code label: a variant outside 0x32..0x34 reads other bytes** | – | O5: panic |
| C8 | box `func_8080001C` | flag | `set_progress_flag(rows[v].paid)` | as C7 | – | as C7 |
| C9 | box `func_80800050` | flag | `progress_flag(paid)` → `set_progress_flag(powered)`; returns `powered` | as C7 | – | as C7 |
| C10 | box `func_808000A4` | state | `start_animation`; by the new state: 2: `PlayerWorld::main_player_send_interrupt_from(0x46, marker)` (`func_800904F4`); 3: `DialogWorld::set_dialog_camera(100, 0)` (`func_800C01A8`), C8, `set_main_player_control_lock(0)`, `MusicWorld::start_track(0x10)` (`func_800FC660`), v 0x32 → `send_to_actor_id(0x340, messages::PAID)`, 0x33 → `(0x307, PAID)` (0x0A) | none | – | 0x34: no message |
| C11 | box `func_8080016C` (on_remove) | – | – | none | – | – |
| C12 | box `func_80800174` [D, no result] | – | `set_prop_flag(actor)` (asm: the actor passes); C9 → C10(4) or C10(1) | none | – | – |
| C13 | box `func_808001C8` (update) | – | `PlayerWorld::main_player_push_out_of_cylinder(position, 120, 0, 92)` (`func_8008FB10`); state 1: C9 set → C10(3), else C15 | none | – | – |
| C14 | box `func_80800264` [D] | – | 0x10B4: `set_main_player_control_lock(0)`; 0x10B5 to 0x10B7: C10(2); 0x10B8: C10(3) | none | – | other texts: nothing |
| C15 | box `func_808002CC` [D] | the talk entry (a value) | C7 (asm: the actor passes); `progress_flag(talked)` → return; `kit::talk::approach(world, actor, &position, &ApproachDialog) -> Option<u32>` (`subaddiedialog_entrypoint_7`; was `talk_by_entry`); `Some` → `PlayerWorld::main_player_set_control_lock_at(1, position)` (`func_80090734`) | none | the C writes its global entry (the flag truncated to 16 bits, the text to 16); Rust builds a value each call | – |
| C16 | `chfaircoinbox_entrypoint_0` | – | `actor_of_marker(box)`; `(1, its position)` | **`None`: the C reads through the null marker** | – | P2-169; panic |
| C17 | `chfaircoinbox_entrypoint_1` [D] | – | the van's argument passes: `actor_of_marker`; `kit::talk::start_dialog(its marker, 0x10B8, 4, its position, 0x8C)` (`subaddiedialog_entrypoint_11`) | as C16 | – | – |
| C18 | box `func_808003C4` (message hook) | – | `DIALOG_ENDED` → C14(the text half); `DIALOG_AIM_YOURSELF` (0x52; was `DIALOG_CAMERA`) → `dialog::camera::set_shot_scaled(framing, scale)` (`gcdialogcamera_entrypoint_3`); 1, else 0 | none | the scale's bits passed in an integer register (the callee reads a float: the same bits) | – |
| C19 | `chfaircoinbox_entrypoint_2` | – | – | none | – | – |
| C20 | fan `func_80800000` (first update) | word 7 := 1.5 | variant outside 0x33..0x39 → `mark_marker_for_deletion` (and on); flag `0x15C + v` → the same | none | – | – |
| C21 | fan `func_80800080` (update) | word 3, word 7, speed (`target_yaw`), roll, timer, kind value | by state (§7); roll; quarter-turn whoosh (`next_float_in`, `play_sfx_at`: `func_800C4208`, `bt_audio`'s `play_positional`, not on `SoundWorld` yet); `update_loop_sound`, `set_loop_pitch`; cooldown −1; `MeshFx::groups_of` (`func_801065A4`; was `actor_mesh_groups`) → `visit_mesh(1, FanBladeAlpha)` (not on main, W-4: see §7); `set_collidable(state == 4)` | none | – | states 1 to 4 |
| C22 | fan `func_808003B4` | roll, flag, timer | 1: the roll folded, flag `0x15C + v`, `ParticleWorld::create_from_script` ×2 (`func_800BBCB8`; was `emit_particles`), one-shot, `exploder::skeleton::explode_skeleton_at` (`chskeletonexplode_entrypoint_7`) — **no state change**; 2: `start_animation`; 3: and timer 5; 4: timer 5, not yet 4: one-shot, `start_animation` | none | – | – |
| C23 | `chlinkpipefan_entrypoint_0` | the vertices | alpha `(u8)(u32)remap_cosine_eased(speed, 225, 450, 0, 255)` into each vertex's byte 15 | none (clamped to 0..255) | – | – |
| C24 | fan `func_80800638` (message hook) | cooldown, state | `TOUCHED`, `STRUCK`, `SHOT`, `PRE_DRAW`, `SKELETON_EXPLODED` (0xF) (§7) | **`STRUCK`: the argument's marker read without a test** | the contact kind from the marker word +0x18 bits 20..17 (no view on main) | – |
| C25 | `chlinkpipefan_entrypoint_1` | – | – | none | – | – |
| C26 | `chlagoonufoint_entrypoint_4` | – | – | none | – | – |
| C27 | gen `func_80800E80` [D] | flash, rate, power, hits, the state bits | 2: flash 3; 3: 5d-3's `generator_powered(partner, own marker)` (P2-23), rate 1/3; 4: power 1; 5: rate −1/3, hits 0; state := the number (no animation) | none | the C's float literal nearest to 1/3 | – |
| C28 | gen `func_80800F48` (first update) | partner, words 0..3, block 0 | 5c-3's `ufo_aliens::controller_marker` (P2-23); `LightServices::allocate_light`, `set_light_position`; flag 0x9F0 or the director's `ending_cutscene_runs` (`glcutDll_entrypoint_20`; was `cutscene_running`) → C27(4) | **no light slot: the C hands handle 0 on (C29); main's `allocate_light` always gives a light (the list grows), so this arm cannot occur in the port**; **no controller: a null read** | – | panic (Q-5a1-15) |
| C29 | gen `func_80800FD4` (update) | words 0..3, flash | scrolls (+640, +3200, +2560 × power × dt, wrap at 16384); `LightServices::set_light_radii`, `bt_core::math::color::lerp_int_rgb` (`func_800F3214`), `LightServices::set_light_colour`; by state (§7); `MapModel::layer_mesh_groups(0)` (`func_800BEA88`; no world trait on main yet); four `visit_mesh` (not on main, W-4) | none | – | states 1 to 5 |
| C30 | gen `func_808012A4` | hits (4 bits) | state 1 and not `progress_flag(0)`: hits + 1, `MusicWorld::start_track_at(0xE, 0x6D60)` (`func_800FC63C`; was `start_track_with`); hits = `hits_needed[v − 1]` → C27(3), else C27(2) | **`hits_needed[v − 1]` outside 1..4** | hits wrap at 16 | panic (O5) |
| C31 | gen `func_8080135C` [D] | – | `SHOT` → C30, 1; else 0 | none | – | – |
| C32 | `chlagoonufoint_entrypoint_5` | the vertices | power := 5d-3's `power_level(marker)` (P2-23); scale = power × 0.8 + 0.2; each colour byte `(u8)(u32)(c × scale)` | none | – | power from just below 0 to 1 |
| C33 | `chlagoonufoint_entrypoint_6` | the vertices | as C32; v += the scroll word number ((group − 1) mod 4) − 1, as float → i32 → i16 (16-bit wrap) | none | the group's index picks words 0..2 | groups `4v − 2` to `4v` |

## 3. State

- Patch: local `BeanstalkPatchState` (word 3 the previous growth, words
  4..6 the top); `target_yaw` the growth; `timer`; scale; lifecycle bit 16
  (planted, Q-5a2-8's list); activity bit 12 (drawn); data block 1 the
  kit's item exchange (0x14 bytes, T2) while state 2 runs; the activity
  radius (Q-5a4-10).
- Box: no local block; flags of its row; the talk entry is a value built
  per call (the C's global is rewritten before each use: no state).
- Fan: local `LinkPipeFanState` (word 3 the previous roll, word 7 the
  ramp: actor +0x34); `target_yaw` the speed; `timer`; roll (rotation z);
  ids bits 8..0 (`kind_value`, K0c: the hit sound's cooldown in frames).
- Generator: local `UfoGeneratorState` (words 0..2 scrolls, 3 power, 5
  rate); data block 0 the light; `partner` (+0x3C, Q-5-5) the
  controller's marker; ids bits 8..0 (flash frames); +0x79 bits 7..4 (hits:
  presentation bits 23..20, `kind_index`, W-3, not on main; Q-5a2-8's
  list); the state number written raw.
- ROM (K6): `BeanstalkPatchData` (the planted model's rotation),
  `CoinBoxData` (rows, the talk entry, the framing), `LinkPipeFanData`
  (sounds, two particle scripts), `UfoGeneratorData` (hits needed, two
  colours).

## 4. Types (ids T…)

Patch: T0 `BeanstalkPatchData`, T1 `BeanstalkPatchState`, T2
`kit::item_exchange::ItemExchange` (main's, `init`, `begin`, `update` =
`subaddieitem_entrypoint_0`, `_2`, `_3`; Q-5a4-13), T3 `states`, T4 `messages`
(P1-03: 0x0B `SHOT_END`, was `POD_SHOT_DONE`; 0x4B `MUMBO_SPELL`,
0x4C `SPELL_DONE`, 5a-2's names in stage F's `Message`; none of the
three is in main's catalogue yet, was `GROW`,
`STALK_SHOWN`: the beanstalk's 0x4B comes from 5d-1's rainbow, which
sends `MUMBO_SPELL` to the 0x480 actors).
Box: T1 `CoinBoxRow`, T2 `CoinBoxData`, T3 `states`, T4 `messages`
(`DIALOG_ENDED`, `DIALOG_AIM_YOURSELF` (0x52, main's catalogue; was
`DIALOG_CAMERA`); `PAID` (0x0A), the
box's module constant as the sender (P1-01 rule 2), which 5c-8's lobby
doors import), `kit::talk::ApproachDialog`
(main's; was the stand-in `TalkEntry`). Fan: T1 `LinkPipeFanData`, T2 `LinkPipeFanState`,
T3 `states`, T4 `messages` (P1-03: 0xF 4d L5's `SKELETON_EXPLODED`, was
`EXPLODER_READY`; 0x3F 4a group 3's `STRUCK`, was `HIT`). Generator:
T1 `UfoGeneratorData`, T2 `UfoGeneratorState`, T3 `GeneratorLight`, T4
`states` (raw `u8`). All fixed.

## 5. Functions (ids F…)

Declarations: `src/beanstalk_patch.rs`, `src/coin_box.rs`,
`src/link_pipe_fan.rs`, `src/ufo_power_generator.rs` (ids restart per
file; the group report counts C1–C33).

| C | Original | Rust item | Kind | fixed/preferred |
|---|---|---|---|---|
| C1–C6 | patch `_0328`, `_03D8`, `_0804`, `_0950`, `_0A0C`, `entrypoint_1` | `can_plant`, `update`, `enter_state`, `draw`, `on_message`, `beanstalk_patch_entry`/`_info` | fn, hooks, kind | fixed |
| C7–C9 | box `_0000`, `_001C`, `_0050` | `talked_flag`, `mark_paid`, `powered_flag` | fn | fixed |
| C10–C15 | `_00A4`, `_016C`, `_0174`, `_01C8`, `_0264`, `_02CC` | `enter_state`, `on_remove`, `first_update`, `update`, `on_dialog_ended`, `talk` | fn, hooks | fixed |
| C16, C17 | `entrypoint_0`, `_1` | `van_target`, `van_paid` (pub; the world's `CoinBoxWorld` impl calls them, P2-169) | pub fn | fixed |
| C18, C19 | `_03C4`, `entrypoint_2` | `on_message`, `coin_box_entry`/`_info` | hook, kind | fixed |
| C20–C25 | fan `_0000`, `_0080`, `_03B4`, `entrypoint_0`, `_0638`, `entrypoint_1` | `first_update`, `update`, `enter_state`, `blade_alpha`, `on_message`, `link_pipe_fan_entry`/`_info` | hooks, fn, visitor, kind | fixed |
| C26–C33 | gen `entrypoint_4`, `_0E80`, `_0F48`, `_0FD4`, `_12A4`, `_135C`, `entrypoint_5`, `_6` | `generator_entry`/`_info`, `enter_state`, `first_update`, `update`, `on_hit`, `on_message`, `glow_vertices`, `scroll_vertices` | kind, fn, hooks, visitors | fixed |

33 planned; none merged, split, deferred or dropped. O6: C12 returns
nothing (the C's missing result); C16 returns `(i32, Vec3)` as P2-169.
O7: the C's order.

## 6. The cut

Four files, one per module (about 170, 230, 200 and 210 lines). One
plan: four small kinds with nothing in common but their size; each has
one ROM table and one or two demands.

## 7. Idioms

- **Patch (C2):** 1 empty: C1 → block 1, the exchange set (0x481 within
  1000) and started, `start_animation(2)`. 2: the exchange steps; done:
  the seed actor's yaw taken and the seed removed, C3(3), block 1 freed.
  3 planted: the player pushed out. 4 growing: six seconds; growth =
  1e-5 + Σ over eight 0.75 s segments (a passed one 0.125, the running
  one `sin_degrees` of its eased quarter × 0.125); scale = time/6 ×
  growth; a sound per segment boundary before 5.8 s; end → C3(5). 5
  grown: the player inside the stalk's radius (150 × scale) between its
  base and top climbs (`PlayerWorld::offer_climb`, the push eased 100 →
  75); else the
  radius restored (each frame).
- **Box:** 1 waits and talks (the kit's talk by entry: the text by
  variant, the done flag by variant); the texts' end moves it: the three
  asks → 2 (the van is called: interrupt 0x46), the van's thanks → 3
  (paid: flags, music, the attraction). On a reload: paid → powered → 4.
- **Fan (C21):** 2 spins up to 450°/s over the ramp (1.5 s); 3 slowed:
  the ramp down to 0.75, then 5 s → 2; 4 stopped: the ramp down to 0,
  then 5 s → 2; 1 (broken): the roll eased to 0 (reached only if a fan
  starts in state 1: C22(1) does not change the state). Messages:
  `TOUCHED` hurts by the contact's kind (15 → hit 6, 1 → hit 3) unless
  stopped; `STRUCK` from actor 0x15C stops it, a contact of kind 1 slows it;
  the hit sound with an 8-frame cooldown; `SHOT` breaks a stopped fan
  slower than 45; `PRE_DRAW` the model's alpha falls with the speed,
  `ModelRenderWorld::set_part_selector(1, 1)`; `SKELETON_EXPLODED` the exploder named by the reply starts
  (parts 7, the alpha) and the fan is removed.
- **Generator (C29):** 2 flashes three frames → 1; 3 powers up over 3 s
  → 4; 4 powered until flag 0 is set → 5; 5 powers down → 1. The
  generators test `progress_flag(0)` as written (flag 0; the spec says
  whether it is ever set).
- **Mesh visitors:** the fan's blades and the generators' map groups go
  through 4d L6's `ModelRenderWorld::visit_mesh` with three new
  `MeshVisitor` variants, L6 adding the map-layer run (P1-21; wave-4
  change: work item W-4). **Not on main (plan check 2026-12-19):** main
  has neither `MeshVisitor` nor `visit_mesh`; it runs closed kernels
  (`ModelRenderWorld::run_mesh_kernel(groups, mesh, MeshKernel)` over
  `bt_render`'s `mesh_groups::for_each_run`, `glid_entrypoint_0`, and the
  map effects' `LeafKernel`), and the map layer's groups
  (`MapModel::layer_mesh_groups`) have no world trait. A missing item
  of the record. Entry point 5 of `ufoint.c` is the glow (C32,
  `UfoGeneratorGlow`), 6 the scroll (C33, `UfoPowerScroll`) (P4-08: the
  scratch's comments had them swapped). P4-08: `FanBladeAlpha` and
  5d-1's `ScaleAlpha` (a `LeafKernel`, the fans) may be one callback;
  the porter checks it and keeps one form, on G3's side by what it reads.

## 8. Names (ids N…)

- N1 private views: patch `planted` (lifecycle 16), `drawn` (activity
  12); fan `cooldown` (`kind_value`), `contact_kind` (marker +0x18 bits
  20..17, Q-5a4-11's list); generator `hits` (+0x79 bits 7..4),
  `flash_frames` (`kind_value`), `set_state_raw`.
- N2 the owners' names on main (plan check 2026-12-19; the plan's old
  placeholder in brackets): `PlayerWorld::in_first_person_family`
  (`player_test_6720`), `in_state_6f` (`player_current_state`),
  `offer_climb` (`climb_pole`), `main_player_push_out_of_cylinder`
  (`main_player_8fb10`), `main_player_send_interrupt_from`
  (`main_player_interrupt_with_marker`), `MusicWorld::start_track_at`
  (`start_track_with`); `kit::talk::approach` with `ApproachDialog`
  (`talk_by_entry`, `TalkEntry`), `kit::item_exchange::ItemExchange`
  (`item_exchange_*`); `exploder::skeleton::set_skeleton_section`,
  `set_skeleton_sound_set`, `set_skeleton_light_group`,
  `explode_skeleton_at` (`skeleton_explode_*`, W-12); the director's
  `ending_cutscene_runs` (`cutscene_running`). The UFO controller's two functions are their owners':
  5c-3's `ufo_aliens::controller_marker` and 5d-3's
  `generator_powered` (was `generator_destroyed`), with 5d-3's
  `power_level` (P2-23).
- N3 `coin_box::van_target`, `van_paid`: the world's `CoinBoxWorld`
  (4d T1's trait, P2-169) calls them.

## 9. For the specification and the adapter

- Spec: the patch's growth curve and the climbing; the box's talk and
  payment; the fan's speed states and its break; the generators' power
  and what they tell the controller.
- Adapter: the box's rows are read from the ROM through the C's three
  label-relative tables (the variant's offsets), the talk entry from
  `D_80800490`; the generator's hits from `D_80801940`.
- The lights: the generators free none (no on_remove): kept, as the
  battery's (U1).

## 10. Considered and rejected

- A shared "slot table" type for the box's three tables: one `CoinBoxRow`
  per variant is what the code means.
- The fan's state 1 as unreachable code removed: kept (a spawned state 1
  reaches it; not checked, §12).

## 11. Open questions

- **Q-5a4-13 (DEMAND on 4a group 3, `kit::talk` and `kit::item`).**
  `subaddiedialog_entrypoint_7` (a talk by a 0x19-byte entry; the text
  said or 0) and `subaddieitem_entrypoint_0`, `_2`, `_3` (an item handed
  over through a 0x14-byte block) have no plan; also 4d L5's
  `chskeletonexplode_entrypoint_3`, `_4`, `_5`, `_7` where L5 has no row.
  Placeholders as N2.
  **Answered (2026-12-12, P2-24):** the 4a part: the provisional names
  (`talk_by_entry`, `item_exchange_*`) go into 4a's blocks as (P), 4a's
  names win where its plans have them (wave-4 change: work item W-6).
  **Answered (2026-12-13, APPLY_ROUND2 D6):** the 4d L5 part as the
  editor recommended: the `skeleton_explode_*` placeholders go into L5's
  block as (P), L5's names win at its plan check (wave-4 change: work
  item W-12).
- **Q-5a4-14 (against 4d L6 G3, P2-07).** Three new `MeshVisitor`
  variants: `FanBladeAlpha(MarkerId)` (an actor's mesh groups) and
  `UfoGeneratorGlow(MarkerId)`, `UfoPowerScroll(MarkerId)` (the map
  layer's groups from `func_800BEA88(0)`, so `visit_mesh` must take a
  map's groups as well as an actor's). Recommend: L6 adds them.
  **Answered (2026-12-12, P1-21):** as planned: callbacks that read the
  world during the run are `MeshVisitor` variants in L6's closed enum;
  L6 adds the three and the map-layer run (`for_each_map_run`) (wave-4
  change: work item W-4).
- **Q-5a4-15 (DEMAND on 5d-3).** The generators call two functions of
  the interior's controller part of the same TU: `func_8080078C` (the
  controller's marker, read without a test) and `func_808004D8` (a
  generator done: the controller's count, its first-time talk). 5d-3
  should make both `pub` and name them; planned as `UfoInteriorWorld`.
  **Settled (2026-12-12, P3-06):** answered by Q-5d3-2 (P2-23):
  `func_8080078C` stays 5c-3's `ufo_aliens::controller_marker` (`pub`),
  `func_808004D8` is 5d-3's `pub fn generator_powered`, called directly;
  the power is 5d-3's `power_level`.
- (Q-5a4-10, Q-5a4-11, Q-5a4-12 from U4 cover the activity radius, the
  marker bits and the 4c placeholders here too.)

## 12. Checks

- [x] 33 functions; the K&R helpers' registers read in the assembly
  (C1, C12, C15, C17's caller-passed argument, the pod release C5).
- [x] No data values quoted (rows, colours, hit counts, scripts are T1).
- [x] Compiled: `cargo check` of `workers/p5/g5a4` (the four files), no errors.
- [x] The box's three label-relative reads resolved to the data table by
  address (no data value written here).
- [ ] Not checked: whether any fan is placed in state 1; whether flag 0
  is ever set; the beanstalk's model halfword +0x16 values.
- [x] `new_light` failing: main's `LightServices::allocate_light` always
  gives a light (the list grows), so C28's no-light arm cannot occur in
  the port (plan check 2026-12-19; the porter records it in DEVIATIONS
  if the original's list can be full).

## Decision round 5a (2026-12-19, provisional)

Decided provisionally by the coordinator (the author's rule of 2026-12-19); rows in `claude-workspace/wave5/coord/plancheck/DECISIONS_5A_DRAFT.md`. Where this section and the text above differ, this section holds.

- **Order (D-W5-33).** Before this unit: **moved (D-W5-29)**: after 5c-3 (`ufo_aliens::controller_marker`) and 5d-3 (`generator_powered`, `power_level`); also PS-1, PS-2, 5a-2 U5.
- **Place in the order (D-W5-29).** This unit is ported after 5c-3's and 5d-3's units, not in layer 5a; the generators call their functions directly (P2-23), no stand-in trait.
- **PC-5a4-1 (D-W5-27).** The mesh callbacks follow main's closed kernels: three variants (the fan blade's alpha, the generator's glow, the power scroll) in `MeshKernel`/`LeafKernel` and one `ModelRenderWorld` run over a map layer's groups (`MapModel::layer_mesh_groups`); this unit adds them as its first task. P1-21's `MeshVisitor` form is not made.
- **Fan blade kernel (D-W5-101, 2026-12-22).** The fan's kernel (C23, `chlinkpipefan_entrypoint_0`) is `MeshKernel::SetAlpha(u8)`, shared with 5d-1's factory fan (`lamps.md` C20) in place of a fan blade variant of its own; the first of the two units adds it.
- **Generator glow (D-W5-104, 2026-12-23).** The generator's glow is `MeshKernel::ScaleRgb(f32)`, shared with 5d-2's power_huts and 5d-3's ufo_interior, in place of a variant of its own; the first of the three units adds it, the later ones check that their callback rounds alike.
- **Messages (D-W5-10, D-W5-13).** `SHOT_END` (PS-1), `MUMBO_SPELL`, `SPELL_DONE` (5a-2 U5). The fan's positional whoosh (listener mode 1) is PS-2's `play_positional_sound_muffled`.
- **Flag names (D-W5-8, D-W5-9).** PS-1 (a pre-step before the group units) adds the neutral accessors by storage: lifecycle bit 20 `LifecycleFlags::kind_latch`, bit 19 `kind_latch_2` (main's `ambient_alternate` and `loop_volume_raised` become the effects kinds' private views), bit 24 `lifecycle_bit_24`, bits 28..27 the setter `set_controller`; ids bits 8..0 `ActorIds::kind_value` (no longer K0c's); presentation bits 23..20 `PresentationFlags::kind_index`, bit 2 `presentation_bit_2`; behaviour bit 29 `BehaviourFlags::kind_behaviour_bit_29`; the marker word +0x28 bits 12 and 13 `marker_bit_12`, `marker_bit_13`; the marker +0x18 bits 20..17 `contact_kind` (each with its setter). Where this plan calls one of them "not on main", "missing", "W-3" or "K0c adds it", PS-1 holds; each kind wraps the accessor in its private view by meaning. Bits main names after a framework decider keep main's name (territory 17 `cutscene_only`, behaviour 30 `talk_latched`, lifecycle 16 `visible`); the kind's view wraps them.
- **Message 0x0B (D-W5-10).** `Message::SHOT_END`, added by PS-1 (with `pod.rs`'s literal and `heal.rs`'s local `CANCEL` pointed at it). Where this plan says it is not in the catalogue, PS-1 holds.
- **Shared up-calls (D-W5-19).** PS-2 adds to the owner traits, with the stubs of every implementor: `SoundWorld::{set_default_sound, set_default_volume, set_default_pitch, play_sound_list, play_sound_with_pitch_and_volume, play_packed_sound, play_packed_positional_sound, play_sound_script, play_positional_sound_muffled, play_positional_sound_muffled_underwater, set_source_position, set_source_audible_range, stop_source}`, `ModelRenderWorld::{set_extra_scale, set_fade_color}`, `ViewWorld::{current_view_rotation, current_view_sees_sphere}`, `SessionWorld::unlock_frontend_entry`, and 5d-1's `tannoy::announce` with `TannoyWorld` (D-W5-20). Where this plan calls one of them missing, plans an R-up for it in this unit, or names it as if it were on main, PS-2 holds and this unit uses PS-2's name.
