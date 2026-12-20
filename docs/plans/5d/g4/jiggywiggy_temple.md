# Plan: `world::environments::isle_o_hags::{jiggywiggy_temple::{disciple, door, opening_ritual, beam, post}, jiggywiggy_world_open_effect}` (from `ch/jiggy/temple.c`, `ch/jiggy/beam.c`, `ch/jiggy/post.c`, `ch/masterjiggy.c` (the glow's part); decomp `dd255b2`)

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

> **Progress note (group 5d-4).** Cut: six units (§0.1). Done: all six
> plans; declarations compiled (`workers/p5/g5d4`, `cargo check` clean);
> group report at the end of this file. Next: nothing (the coordinator's
> questions, §0.4). TUs read in full: the 18 of the group (`ch/dippy.c`,
> `ch/lakemonster.c`, `ch/masterjiggy.c` whole, the shared TUs).
> Answers applied (2026-12-12): Q-5d4-1 to Q-5d4-9 (P1-23, P1-16, P1-21,
> P1-17, P1-19, P1-09, P4-04, P2-05, P1-03), P1-02 (`MAP_LOADED`), P4-08
> (`OffsetField`), P2-25 (`clear_activity_radius`); `cargo check` of
> `g5d4`: see `wave5/APPLY_A.md`. Open: none.

## 0. Group sections (5d-4)

### 0.1 The cut

| Unit (plan) | Modules | TUs (C lines) | Functions |
|---|---|---|---|
| `jiggywiggy_temple.md` | `isle_o_hags::jiggywiggy_temple::{disciple, door, opening_ritual, beam, post}`, `isle_o_hags::jiggywiggy_world_open_effect` | `jiggy/temple.c` 361, `jiggy/beam.c` 61, `jiggy/post.c` 141, `masterjiggy.c` (glow, ~380 of 692) | 37 |
| `isle_o_hags.md` | `isle_o_hags::{bottles_party, hfp_entrance_bridge, jingaling_story}` | `bottles/party.c` 185, `lava/entrancebridge.c` 99, `lava/entrancebridgeswitch.c` 53, `kingjinjobits.c` 296 | 25 |
| `crushing_shed.md` | `glitter_gulch_mine::crushing_shed` | `crusher.c` 473, `crusherboulder.c` 558 | 36 |
| `mine_lights.md` | `glitter_gulch_mine::{power_hut_lights, prop_lights}` | `mine/light.c` 198, `mine/lightswitch.c` 63, `mine/proplight.c` 99 | 12 |
| `terry_eggs.md` | `terrydactyland::terry_eggs` | `terryegg.c` 690 | 27 |
| `terrydactyland.md` | `terrydactyland::{bonfire, dippy_pool, lake_rising_platform, wumba_wigwam}` | `bonfirecavern.c` 111, `dippy.c` (pool, ~250 of 692), `lakemonster.c` (platform, ~330 of 1,059), `wumbawigwam.c` 445 | 30 |

167 functions; every module path is under `world::environments::`.

### 0.2 Group conventions (as 5c-4 `chuffy.md` §0 and 5c-5 `jolly_roger.md` §0)

- **Neutral views** (P3-19, 5c-4/5c-5's names): lifecycle +0x64 bit 20
  `kind_latch` (here "drawn / glow on", "pod shot running"), bit 19
  `kind_latch_2` (P1-17's name; was `kind_flag_19`), bit 16 `visible`; ids +0x6C bits 8..0 `kind_value`;
  behaviour +0x74 bits 15..7 the variant (`placement_value`); activity
  +0x7C bit 12 `frame_flag`. New bits: Q-5d4-4.
- **State number** written without an animation: `set_state_number`
  (Q-5c4-3's answer); with: 4a g1 `start_animation` (`func_80101FDC`),
  `play_animation` (`func_80102424`).
- **Messages** (stage F's `Message`, names of 5a-1, 5a-2, 5c-5; P1-01,
  P1-03): 0x07/0x08 the module constants `door::messages::{OPEN, CLOSE}`
  (to doors and the platform), `switch::messages::{SWITCH_PRESSED,
  SWITCH_RELEASED}` (to switches); 0x0B `SHOT_END`
  (replies 3/4); 0x1F `PRE_DRAW`; 0x29 `RESOURCES_ACQUIRED`; 0x2E
  `DIALOG_ENDED`, 0x2F `DIALOG_STEP` (high half the dialog, low half the
  answer, as `i16`); 0x30 `DIALOG_CHOICE`; 0x31
  `jiggywiggy_world_open_effect::messages::DIALOG_CLOSED`, the glow's
  module constant (it sends 0x31 to Master Jiggywiggy, C32; P1-01 rule 2;
  5c-5's `master_jiggywiggy` imports it); 0x32 `PLAYER_NOTICE`; 0x3E `TOUCHED`; 0x3F
  `STRUCK`; 0x40 `SHOT`; 0x44 `TAXI_EVENT`; 0x49 `MAP_LOADED` (4a g2, P1-02); 0x4B
  `MUMBO_SPELL`; 0x52 `DIALOG_CAMERA`; 0x90 `EXPLODED` (4d L5's, the
  exploder's report to its source; the eggs receive it, APPLY_ROUND2 D2);
  0x92 `fire::IGNITED_BY` (the port's `effects::fire`; the bonfire sends
  it, APPLY_ROUND2 D3); 0x95 `ACTIVATED`. This group's
  names (Q-5d4-9, P1-03): global 0x60 `BRIDGE_EXTEND` and 0xA0
  `TALK_QUERY` (as named); module constants (P1-01 rule 2) 0x18
  `terry_eggs::messages::HATCH_STEP` (5a-5's eggs keep their own
  `HATCH`), 0xBB `wumba_wigwam::messages::WIGWAM_SPELL`
  (beside 5a-2's `mumbo_pad::messages::MUMBO_PAD_FREE`).
- **Callees** by their owners' names (cited in the rows): the pod as
  4d L1 (`pod::main_enter_pod_with_node_camera` ep13,
  `main_release_pod` ep14/15), the dialog camera as 4d L3
  (`set_shot_scaled` ep3, `set_shot_position` ep4, `place_at_player`
  ep8), the shakes as 4b-3 (`start_shake`, `start_shake_at`,
  `set_amplitude`, `stop`), the world table as 4d L4 (`opened_worlds`,
  `WorldTable::row(world).cost`, `play_opening_cutscene`,
  `jiggies_needed`, `enough_jiggies`), the Mumbo effect as 4d L5
  (`mumbo_magic`), the fire as 4d L5 (`fire`), the taxi pack as 4c g6,
  the palette as 4a g1, the particles as 5c-4's `dippy.md` names them
  (`new_emitter`, `emitter_preset`, `spawn`, `emit_between`,
  `set_velocity_cone`, `set_limit`, `on_particle_end`, `particles_at`).
  The rest are R-up demand with provisional names (`standin_5d4.rs`).
- **K&R calls** pass float bits as floats; a missing argument is the
  register's value [D] (5c-4 §0.2).
- **Tannoy**: no TU of this group calls `_chmrtannoy_entrypoint_0`.

### 0.3 Shared TUs (5-0 §7.2)

- `ch/masterjiggy.c`: Master Jiggywiggy (5c-5) and the world-open
  effect (this unit). The two parts share no state; the glow calls 5c-5's
  `master_jiggywiggy::say(world, actor, Line(6))` (5c-5 F5) with **its
  own** actor (the C passes the glow), and sends `DIALOG_CLOSED` to
  Master Jiggywiggy (actor 0x1E1) when it ends. The glow's bundle
  includes `MasterJiggywiggyWorld` (K3). Consistent with 5c-5's plan.
- `ch/dippy.c`, `ch/lakemonster.c`: `terrydactyland.md` §0.

### 0.4 Group questions

Q-5d4-1 to Q-5d4-9 (each in the unit that raises it; list in the group
report). Answers to other groups: Q-5c4-6 (`terrydactyland.md` §11).

## 1. Summary

Jiggywiggy's temple on Isle o' Hags and the world-opening effects.

- **Disciple** (0x1E6): talks on approach; shows the jiggy counters
  outside cutscenes; after a dialog picks a text by the jiggies needed,
  starts the temple's first-entry flow (flag 0x532, a pod shot, opens
  the door by message) and frames the dialog camera.
- **Temple door** (0x1E7): a door-library member (N-1) that slides up;
  closes itself on entry unless a world-opening cutscene runs.
- **Opening ritual** (0x4B2) and **world-open glow** (0x4B1): two
  copies that differ of one effect (local block alike): a blend over a
  duration drives glow and fade curves, an emitter, a camera shake by
  the glow, two loop sounds, a vertex-colour pass over the map mesh (the
  glow only), a screen fade, and at the end the world's opening cutscene
  (`play_opening_cutscene(opened − 1, …)`). The glow also waits, rumbles,
  plays a track, says Master Jiggywiggy's line 6 and tells him when done.
- **Beam** (0x4B3): a drawn model with no behaviour.
- **Post** (0x4AF): one per world (variant − 0x33); says the world's
  cost, sells the opening for jiggies (warp to the temple on yes).

## 2. Contract (ids C)

| Id | Original | Reads / writes | Calls, in order | Stops, raw | Domain | Adapter |
|---|---|---|---|---|---|---|
| C1 | `chjiggytemple_entrypoint_0` (F1) | – | – | – | – | registry row |
| C2 | `8080000C` (F2) | – | `kit::talk::talk_on_approach(actor, position, the module's row)` (`_subaddiedialog_entrypoint_7`) | – | – | – |
| C3 | `80800034` (F3, update) | – | `push_players_out_of_actor_scaled(actor, position)` [`func_8010C908`, D: 4b-2's own]; C2; `in_cutscene` false → `show_counter(0x10E, collected_count(1), 0)`, `show_counter(0x106, row(opened_worlds()).cost, 0)` | – | cutscene or not | – |
| C4 | `808000A8` (F4, on remove) | – | nothing | – | – | – |
| C5 | `808000B0` (F5, message) | – | `DIALOG_ENDED` (halves): 0x1505/0x1506 → text by `enough_jiggies`: `None` 0x1509; `Some(false)` → `jiggies_needed` 1 ? 0x154A : 0x1508; `Some(true)` 0x1507 → `say(marker, text, 0xF, position, 0x98)`; 0x1507 → 0x532 clear → set it, `main_release_pod`; else `dialog_camera_shot(0x6B, 0)` [`func_800C01A8`]. `DIALOG_CHOICE` → `jiggies_needed()` as the reply. `DIALOG_STEP` → 0x532 clear → `send_to_actor_id(0x1E7, OPEN, 0)`, `dialog_camera_shot`, pod shot 5 / 0x2020. `ACTIVATED` → `play_animation(2 or 1)` by the flag. `DIALOG_CAMERA` → framing from `1/scale` and `scaled_model_radius` (`func_80103EAC`) × 2.5; `set_shot_position(position)`, `set_shot_scaled(framing, scale)`. Others 0, else 1 | – | each message, each dialog, `None` | – |
| C6 | `chjiggytemple_entrypoint_1` (F6) | – | – | – | – | descriptor: update `door::update`, message `door::on_message` (F8 merged) |
| C7 | `80800320` (F7, first update) | state | 0x532 and (entrance 1 or `enough_jiggies` non-zero) → `start_animation(4)`; door: `make_sliding(0, 90, scaled_model_height, options 2, None)`, `set_move_time(1.0)`, `set_open_delay(0.5)`, `set_close_delay(0.5)`, `use_sound_preset(5)`, `set_event(1, 0x12, 0x10)`; 0x532 and `enough_jiggies` zero and `cutscene_id()` neither 0x67 nor 0x7A → `send_message(self, CLOSE, 0)` | – | the branches; `None` counts as non-zero (the C tests the word) | – |
| C8 | `80800438` (F8) | – | both arms `door::on_message` with the hook's own registers [D: K&R, one argument written, the message and the argument pass in their registers; the function returns nothing: the reply is the library's] | – | – | **merged**: the descriptor names `door::on_message` |
| C9 | `chjiggytemple_entrypoint_2` (F9) | – | – | – | – | descriptor (update F11, draw F12, on remove F13, message F14) |
| C10 | `8080047C` (F10) | local loop handle | `update_loop_sound(actor, position, on, loop A)`; handle := `update_loop(handle, position, on, loop B, 0)` | – | – | – |
| C11 | `808004D8` (F11, update) | local | H1 (blend); F34(Ritual); `cutscene_runs(0x67)` → shake: none → `start_shake(…)`, amplitude 10 (`set_amplitude`); state 1: `rumble_burst`, C10 while 0x67 runs; state 2: fade := curve(blend) (`curve_lookup`, `func_800F3780`), blend done → `main_release_pod`, `play_opening_cutscene(opened − 1, false)`; C10 | – | states 1, 2, other | – |
| C12 | `80800688` (F12, draw) | – | `standard_draw`; fade > 0 → `screen_fade((i32)(fade × 255), colour)`; the camera-angle fade `(i32)(glow × (1 − f) × 100)` | **Stop**: the two float→int conversions | – | – |
| C13 | `80800784` (F13, on remove) | local | H2 without the yaw | – | – | – |
| C14 | `808007F4` (F14, message) | local, state | `ACTIVATED`: neither 0x67 nor 0x7A runs → `mark_for_deletion`; else pod shot 20 / 0x2820. `SHOT_END` → `start_animation(2)`, blend 0, rate 2.0, reply 3. Others 0 | – | each | – |
| C15–C19 | beam: getter (F15); `8080000C` (F16) scale := 1; `8080001C` (F17) nothing; `80800024` (F18) `camera_rotation()` (unused), `standard_draw`; `80800058` (F19) reply 0 | – | – | – | – | – |
| C20 | `chjiggypost_entrypoint_0` (F20) | – | – | – | – | descriptor (update F23, alternative update the empty `func_80102EC0`, standard draw, first update F21, message F25) |
| C21 | `8080000C` (F21) | – | nothing | – | – | – |
| C22 | `80800014` (F22, say) | – | `say(marker, text, 0x4E for 0x1515 else 0xF, position, 0x97)`; `play_animation(2)` | – | – | – |
| C23 | `80800068` (F23, update) | state | `dialog_active` false → `show_counter(0x10E, collected_count(1), 0)`; world := variant − 0x33; world ≥ `opened_worlds` → missing := cost(world) − collected; > 0 → `show_counter(0x106, missing, 0)`. State 1: 0x4E8 clear → C22(0x1512), return; `player_in_range(position, 250, 60, 0)` [`_subaddiedialog_entrypoint_5`] → C22(world < opened: 0x1517; `cheat_active(11)`: 0x155A; cost 1: 0x1513; else 0x1514) | – | world below, at, above the opened count; cost 1 and not | – |
| C24 | `808001C4` (F24, dialog ended) | state | 0x1513/0x1514: 0x35B set → (enough and transformation 1 → C22(0x1515) else C22(0x152E)); not enough → C22(0x1516); 0x35B clear → `clear_dialog_choice`, `dialog_camera_shot(0x64, 0)`, state 1. 0x1512 → set 0x4E8, then as the state-1 arm. 0x1515 with answer 1 → `warp_to(0x151, 4)` | – | each text, answer 0/1 | – |
| C25 | `808002DC` (F25, message) | – | `DIALOG_ENDED` → C24 (falls into `ACTIVATED`'s break); `DIALOG_CHOICE` → the world's cost; `DIALOG_CAMERA` → `set_shot_scaled(PostData.framing, scale)`; else 0 | – | – | – |
| C26 | `chmasterjiggy_entrypoint_1` (F26) | – | – | – | – | descriptor (update F29, alternative update the empty `func_80102EC0`, draw F30, on remove F31, first update F27, message F33) |
| C27 | `8080095C` (F27) | scale | scale := 1 | – | – | – |
| C28 | `8080096C` (F28) | local | loops as C10, enabled while glow > 0 and the latch; the volume `lerp(glow, 5000, 13000)` [`func_800F1214`] | – | – | – |
| C29 | `80800A40` (F29, update) | local, state | H1; F34(Glow); F36; F37; F28; by state: 2 delay −= dt, ≤ 0 → F32(3); 3 glow := curve, done → F32(4); 4 glow := curve, `rumble`, done → `master_jiggywiggy::say(actor, Line(6))`; 5 fade := curve, done → `main_release_pod`, `play_opening_cutscene(opened − 1, true)`; 6 fade := curve, glow := fade | – | states 1..7 | – |
| C30 | `80800C08` (F30, draw) | yaw, alpha (+0x9B) | yaw := `camera_rotation().y`; alpha := `(u32)(glow × 255)`; latch → `standard_draw`; fade > 0 → `screen_fade`; glow > 0 and latch → the camera-angle fade × glow | **Stop**: the three conversions | – | – |
| C31 | `80800DDC` (F31, on remove) | local, target_yaw | H2; target_yaw := 0 | – | – | – |
| C32 | `80800E58` (F32, set state) | state, local, latch | `start_animation`; blend 0; rate := 1/d for the state's duration d > 0, else 0; 2: pod shot 9 / 0x6030, latch off, delay 7.5; 3: latch off, `rumble_burst` [`func_800189A8`], target_yaw 0; 4: latch on, `start_track(0x1C)`; 5: latch on; 6: pod shot 0x17 / 0x2030, latch on, `rumble_burst`, `set_track_volume(0x1C, 0, 0x1BC)`; 7: latch off, `send_to_actor_id(0x1E1, DIALOG_CLOSED, 0)`, `mark_for_deletion`, `stop_loop`, `stop_track(0x1C)` | – | states 2..7, other | – |
| C33 | `80801030` (F33, message) | – | `ACTIVATED` → F32(state 1 ? 2 : 6); `DIALOG_ENDED` → F32(5); `SHOT_END` 0x17 → `main_release_pod`, F32(7), reply 4; other shots 3; others 0; else 1 | – | – | – |
| C34 | `808010E4` (F34, shared) | local emitter | none and (Glow: glow > 0 and latch; Ritual: always) → point := position + the offset row (`vec3::add`); `new_emitter(0x32)`; `emitter_alive`; `emitter_preset(point, script)`; then `spawn(emitter, 4)` | – | – | – |
| C35 | `chmasterjiggy_entrypoint_2` (F35) | – | the vertex-colour callback: per vertex each channel := the source's **first** channel + glow × (255 − channel) [D: channel 0 is the base of all three]; `u32` conversions | – | – | **merged** into F36 as `LeafKernel::BrightenFromRed { glow }` (Q-5d4-3) |
| C36 | `80801448` (F36) | – | `run_leaf_kernel(map_layer_groups(0), 1, BrightenFromRed { glow })` | – | – | the kernel's value |
| C37 | `80801488` (F37) | local shake | glow > 0: none → `start_shake`; `set_amplitude(shake, glow × 10)`; glow 0 and a shake → `stop`, none | – | – | – |
| H1 | – (the blend step both updates repeat) | local | blend < 1 → += dt × rate, clamp at 1 → "done" | – | – | helper (O7: same order) |
| H2 | – (both on-removes) | local | emitter → `free_emitter`; shake → `stop`; loop → `stop_loop` | – | – | helper |

Exceptions: O9 at C12, C30 (the conversions: a NaN or out-of-range glow
stops, §6). None of O6, O7.

## 3. State

| Original | Class | Becomes |
|---|---|---|
| local block of 0x4B1 and 0x4B2 | game state | T1 `OpenEffectLocal` (R-local; both kinds) |
| lifecycle 20 | game state | `kind_latch` (glow on / drawn) |
| alpha +0x9B, target_yaw | game state | stage F's fields |
| curves, durations, emitter offset and script, loops, colours (two copies, one per overlay) | ROM | T2 `OpenEffectData` twice in `Content::environments` |
| disciple's approach row; post framing | ROM | `DiscipleData`, `PostData` |

## 4. Types (ids T)

Declarations: `workers/p5/g5d4/src/environments/isle_o_hags.rs`.

- **T1 `OpenEffectLocal`** { glow, fade, blend: f32; loop_handle:
  `LoopHandle`; unused_25: [u8; 3]; blend_rate: f32; emitter:
  `Option<EmitterRef>` (O4: 0 none); shake: `Option<ShakeRef>` (the C
  keeps handle + 1); delay: f32 }.
- **T2 `OpenEffectData`** (the rows); **T3** `state::{IDLE 1, WAITING 2,
  RISING 3, SHINING 4, OPENING 5, CLOSING 6, ENDED 7}` (glow); the
  ritual's states 1 and 2 as numbers of its own `state` module.
- `Copy_ { Glow, Ritual }`: the differences of F34 (R-param).

## 5. Functions (ids F)

| Id | Original | Rust item | Kind | Row |
|---|---|---|---|---|
| F1–F5 | disciple's five | `disciple::{disciple_info, talk_on_approach, update, on_remove, on_message}` | ported | C1–C5 |
| F6, F7 | `chjiggytemple_entrypoint_1`, `80800320` | `door::{door_info, first_update}` | ported | C6, C7 |
| F8 | `80800438` | – | merged into `door::on_message` | C8 |
| F9–F14 | ritual's six | `opening_ritual::{ritual_info, update_loops, update, draw, on_remove, on_message}` | ported | C9–C14 |
| F15–F19 | beam's five | `beam::{beam_info, first_update, update, draw, on_message}` | ported | C15–C19 |
| F20–F25 | post's six | `post::{post_info, first_update, say, update, dialog_ended, on_message}` | ported | C20–C25 |
| F26–F33 | glow's | `jiggywiggy_world_open_effect::{world_open_effect_info, first_update, update_loops, update, draw, on_remove, set_state, on_message}` | ported | C26–C33 |
| F34 | `808010E4` | `ensure_emitter(world, actor, Copy_)` (pub, the ritual's copy is inline in its update) | ported (shared) | C34 |
| F35 | `chmasterjiggy_entrypoint_2` | – | merged into F36 (Q-5d4-3) | C35 |
| F36, F37 | `80801448`, `80801488` | `brighten_mesh`, `update_shake` | ported | C36, C37 |
| H1, H2 | – | `step_blend`, `release_effects` | helpers | – |

All fixed except the helper names (preferred).

## 6. The cut

Six modules (K2). The glow's module holds the shared type and helpers;
the ritual calls them (content to content, R-reach). The ritual's
update copies the emitter block (always on): F34 with `Copy_::Ritual`.
The temple door is an N-1 member with its own first update only.

## 7. Idioms

- K5 in every hook; the glow's update re-reads the actor after `say`
  (5c-5's module may start a dialog) and after F32(7) (deleted: no
  further access).
- Conversions: `(i32)`/`(u32)` of floats through `truncate_to_i32` with
  the stop of §2.

## 8. Names (ids N)

N1 flags 0x532 (`TEMPLE_ENTERED`, p), 0x4E8, 0x35B; N2 texts 0x1505–0x1517,
0x152E, 0x155A, 0x1512; N3 actors 0x1E1 (Master Jiggywiggy), 0x1E6, 0x1E7,
0x4AF, 0x4B1, 0x4B2, 0x4B3; N4 cutscenes 0x67, 0x7A; track 0x1C; HUD items
0x10E, 0x106 (as 5c-5).

## 9. For the specification and the adapter

- The glow's and the ritual's call order per frame (C11, C29) and the
  kernel's value (C36).
- The adapter compares `OpenEffectLocal`'s bytes 0x25..0x27 only if the
  original writes them (it does not: O10 not needed).

## 10. Considered and rejected

- 5c-5's `dialog_shot` for the disciple and the post: they have no
  phase; `set_shot_scaled` / `set_shot_position` directly (as 5c-5's
  `DIALOG_CAMERA` rows).
- One module for glow and ritual: the mapping gives them two targets.

## 11. Open questions

- **Q-5d4-1** (5a-1, N-1; [D]): the temple door's message hook
  (`80800438`) calls `door::on_message` in both arms with its own
  registers and returns nothing, so the reply is the library's. Planned
  merged: the descriptor names `door::on_message` directly (no hook of
  its own). Needs 5a-1's agreement that `door::on_message` is usable as
  a descriptor hook unchanged; the porter checks the assembly (no
  register is changed before the jump).
  **Answered (2026-12-12, P1-23):** as planned: the descriptor names
  `door::on_message` directly, 5a-1 agreeing (its `door.md` §11), if the
  assembly shows no register change before the jump.
- **Q-5d4-7** (coordinator; demand R-up): this group needs services no
  wave-4 plan names yet, declared provisionally in
  `workers/p5/g5d4/src/standin_5d4.rs`: the particle emitter calls
  beyond 5c-4's (`set_floor_height`, `set_sphere_radius_range`,
  `set_flags`), the sound sources (`start_source`, `move_source`,
  `set_source_volume`, `set_source_pitch`, `finish_source`), the mesh
  offset and fade (`hold_mesh_offset` F192, `set_mesh_fade` F193 by
  4b-4's ids), the map lights (`new_light`, `light_position`,
  `set_light_color`, `light_color_or_black`, `set_light_radii`,
  `light_layer`) and the `MiscWorld` items (`frame_parity`,
  `rumble_burst`, `rumble_fading`, `screen_fade`, `set_track_volume`,
  `nearest_static_prop`, `zone_group_at`, …). Recommendation: the
  owners' names win at port time; the porter renames.
  **Answered (2026-12-12, P4-04):** as recommended: the coordinator
  names the owner of each stand-in service; the owner's name wins at
  port time (work item W-20).
- **Q-5d4-3** (4d L6 / bt_render, joins Q-5b4-7): the three vertex
  callbacks of the group (`chmasterjiggy_entrypoint_2`,
  `chkingjinjobits_entrypoint_1`, `chdippy_entrypoint_3`) as
  `LeafKernel` variants with the owner's values read before the call:
  `BrightenFromRed { glow }`, `FadeOutsideRadius { centre, radius }`,
  `OffsetField { amount: i16 }` (5b-4's variant, was `OffsetY`; P4-08)
  (= Q-5b4-7 (a)). Alternative: 4d L6's
  `MeshVisitor` (the kernel reads the owner through the world).
  Recommendation: the variants (nothing runs between the read and the
  callback in the original).
  **Answered (2026-12-12, P1-21):** as planned: `LeafKernel` variants
  (G3: only values read before the call); the dippy pool's is 5b-4's
  `OffsetField` (P4-08). Wave-4 change: work item W-4.

## 12. Checks

`cargo check` of `workers/p5/g5d4` clean. Not checked: the assembly of
C8's K&R pass-through (the coordinator's case check).

## Group report (5d-4)

**Done.** All 167 functions of the group's 18 TUs (about 4,825 C lines)
are planned in six units; the declarations compiled.

### Units

| Plan | Functions | Ported | Merged | Split | Deferred | Dropped | O6 / O7 | Open questions |
|---|---|---|---|---|---|---|---|---|
| `5d-4/jiggywiggy_temple.md` | 37 | 35 | 2 (C8 → `door::on_message`; C35 → kernel) | 0 | 0 | 0 | none (O9 at C12, C30) | Q-5d4-1, -3, -7 |
| `5d-4/isle_o_hags.md` | 25 | 24 | 1 (C25 → kernel) | 0 | 0 | 0 | none | Q-5d4-2 |
| `5d-4/crushing_shed.md` | 36 | 36 | 0 | 0 (F27 cut by state into helpers) | 0 | 0 | none (O9 at C4) | Q-5d4-4, -6 |
| `5d-4/mine_lights.md` | 12 | 12 | 0 | 0 | 0 | 0 | none (O9 at C3) | Q-5d4-5 |
| `5d-4/terry_eggs.md` | 27 | 27 | 0 | 0 | 0 | 0 | none (O9 at C7) | – |
| `5d-4/terrydactyland.md` | 30 | 29 | 1 (C11 → kernel) | 0 | 0 | 0 | none (O9 at C8, C16, C18, C26) | Q-5d4-8, -9 |

Declarations: `workers/p5/g5d4/src/environments/{mod, isle_o_hags,
glitter_gulch_mine, terrydactyland}.rs` with the stand-ins in
`src/standin_5d4.rs`; `cargo check` clean. Not checked: the assembly
behind the [D] rows (C8 here, C17 of `isle_o_hags.md`, C30 of
`crushing_shed.md`, C6/C15 of `terrydactyland.md`); F27 of the crushing
shed and the wigwam's arms 5..9 are planned by arm, not row by row.

### Documents read

In full: the three briefs; the 18 TUs (the shared `ch/dippy.c`,
`ch/lakemonster.c`, `ch/masterjiggy.c` whole); 5c-4 `dippy.md`, 5c-5
`master_jiggywiggy.md`, 5a-2 `switch.md`, `switch_sets.md`, 5a-1
`door.md`, `arch_grill.md`. The parts naming this group: 5a-5
`glowbo.md`, 5b-3 `chompa.md`, `anemone.md`, 5c-4 `chuffy.md`, 5c-5
`jolly_roger.md`. 5-0 `INTERFACE.md` K1–K6, N-1 to N-3, T5, T6, T9,
T25, T26 and §5.2; the wave-4 plans cited in §0.2 by their F lists.

### Shared types and the interface plan

- Uses T9 `MumboPad` (crusher boulder, wigwam: `spell_target`), T25
  `Actor::timer`, T26 `word_of`, N-1 (temple door), N-2 (the light
  switch, the HFP bridge switch, the lake switch as own hooks), 5a-5's
  `queue_glowbo_reward`, 4d L5's `MagicEffect` and `fire`.
- New content state under `Content::environments`: the wigwam's ghost
  ring (Q-5d4-8). Two copies of `OpenEffectData` (glow and ritual).
- Against the interface plan: Q-5d4-2 (N-3's F23 order does not fit the
  slab-type switches), Q-5d4-8 (K6 state for `.bss`).

### Answers to other groups

- **Q-5c4-6**: agreed as 5c-4 planned (`terrydactyland.md` §0).
- **`ch/lakemonster.c`**: 5b-3's split holds; no shared function or
  state, only the data section (`terrydactyland.md` §0).
- **`ch/masterjiggy.c`**: consistent with 5c-5; the glow calls `say`
  with its own actor (the C passes the glow) and sends `DIALOG_CLOSED`
  (0x31, provisional per Q-5c5-4) to 0x1E1 (§0.3).
- **Tannoy**: none of the group's TUs calls `_chmrtannoy_entrypoint_0`;
  nothing depends on 5d-1.

### Open questions (all; all answered 2026-12-12, each unit's §11)

Q-5d4-1 temple door hook = `door::on_message` (5a-1); Q-5d4-2 slab-type
switches vs `on_message_linked` (5a-2); Q-5d4-3 vertex callbacks as
`LeafKernel` variants (4d L6, joins Q-5b4-7); Q-5d4-4 unnamed actor bits
(stage F); Q-5d4-5 raw state-number writes (stage F, joins Q-5c4-3);
Q-5d4-6 boulder loop handle's junk bytes (adapter); Q-5d4-7 demand names
(coordinator); Q-5d4-8 wigwam ghost ring as content state (5-0 K6);
Q-5d4-9 new message names (stage F).

### Not done

Nothing of the scope. The assembly checks above are left to the porter
and the coordinator's case check.
