# Plan: `actors::npc::{gold_horde_official, stadium_guard, kickball_coach}` (from `ch/amazongoldhordeofficial.c`, `ch/amazonstadiumguard.c`, `ch/stoneballcoa.c`, decomp `dd255b2`)

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

> **Plan check 5c-5 (2026-12-22):** §2 names every original in full (tool check); names aligned to main at `29b3c97` (record `claude-workspace/wave5/coord/plancheck/PC_5c-5.md` §4): `Message::DIALOG_AIM_YOURSELF` (0x52), `Message::DIALOG_FRAME_SHOT` (0x57), `drawn_this_frame`, the flag views as 4a named them, and the other calls listed there; items missing on main are in its §5, open points in its §6 (not answered here).

Group 5c-5; shared sections in `jolly_roger.md` §0.

## 1. Summary

The three hosts of Mayahem Temple. The **treasure-chamber official**
(gold horde) roams a rectangle and patrols marked points, takes the
golden relic (item and actor 0x1D9) from the player, hands out a jiggy
and opens the treasure chamber (flag 0x59C, cutscene 0xD in map 0xB8);
he talks through 5c-6's sub game. The **stadium guard** blocks the
kickball stadium and lets only a Stony through, stepping aside. The
**kickball coach** faces the player and, for a Stony, talks about the
next round by the won-round flags. 32 functions: 16, 10, 6; nothing
merged.

## 2. Contract (ids C)

**Gold horde official.** Local block: 4b g2's `Motion` (anchor :=
the prop 0x127's position, speed written by C11 and read by the moves).
Data block 0 T1 (`GoldHordeOfficialBlock`, 5c-6's `SubGame` at +0x6C). **Plan check 5c-5:** `steps::Motion` is on main but its `impl KindState for Motion` is not (D-W5-60, D-W5-78: the first unit that lands adds it); 5c-6's `SubGame` (`subsystems::minigame::sub_game`) is not on main, so this kind waits for 5c-6's sub-game unit (D-W5-29; `PC_5c-5.md` §5 M5, M6).
Data block 1 the expression. Views: the state; `kind_latch_2` (D1, "walk
started" in state 10); `drawn_this_frame`; `actor_id()` and `placement()`
(ids bits 20..9, 31..21: the own prop's search); yaw (+0x48). His
`DIALOG_FRAME_SHOT` answer shifts logically (the C casts).

| Id | Original | Reads / writes | Calls, in order | Raw values | Domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|
| C1 | `chamazongoldhordeofficial_entrypoint_0` | – | – | descriptor: update C3, alternative update `follow_path`, standard draw, on-remove C4, first update C2, spawn hook, message C6 | – | registry row | – |
| C2 | `func_8080000C_chamazongoldhordeofficial` (first update) | block 0, local | `set_collision_scale(0.65)` (4a g3); roam := `GroundRect::between_props(0x125)`; target x := −999; direction := 1; count := `props_with_id(0x122, found, 15)`; per prop: patrol x, z := its position's x, z; radius byte := `NodeShape::radius()` (nine bits into a byte); half yaw := `NodeParameter::high() >> 1`; C11(−1); anchor := the position of `first_prop_with_id_near(0x127, position)` (`_gspropctrl_entrypoint_11`); `sub_game::start(game, NONE)`; `game.set_view(framing)` | the radius truncated to eight bits (written, not read); the C passes the actor to `start` (5c-6 drops it); no prop 0x127: a null prop to the position call [port: panic] | counts 0..15 | – | the radius bytes |
| C3 | `func_80800150_chamazongoldhordeofficial` (update) | block 0, local, state, `kind_latch_2` | `update_expression(None)`; `keep_out_of_sphere(position, 150, 150, 10)`. State 1: C13; target x −999 → target := `roam.random_point`; C15(target) → C12; C9. 2: C13; C15(patrol point) → `play_animation(3)`; C9. 3: C13; `set_target_yaw(half yaw × 2)`; `turn_yaw_by(frame_delta × 180)`; `facing_target(10)` → `play_animation(4)`; C9. 4: `play_one_shot_at_any` twice (look sounds a, b); C7; `is_stopped` → `play_animation(5)`; C9. 5: C13; `set_target_yaw(half yaw × 2 + direction × 120)`; `turn_yaw_by(frame_delta × 630)`; `facing_target(10)` → direction := (1 → −1, else 1), `play_animation(1)`; C9. 6: C9; C14. 7, 9: `turn_yaw_to_player_or_camera`. 10: `turn_yaw_to_player_or_camera`; not `kind_latch_2` and `surface_height_of(main)` < 10 and `medium_of(main) ≠ 0x12` and `has_transformation_in(main, 1)` → point := position + the xz direction (`yaw_to_player`, 400); `main_player_reset_drone_walk`; `set_drone_on_arrival(forward_player_notice, marker)`; `set_drone_byte_04(1)`; `main_player_walk_to(point, 300)`; `sub_game::run_shot(game, actor, 0x12, 0x60, None)`; `play_animation(7)`; `kind_latch_2` := true. 11: `turn_yaw_to_player_or_camera`; C14; `offers_item(position, 500, RELIC, marker)`; `held_item() == RELIC` and `held_item_ready` → point := position + xz direction (`yaw_to_player`, 200), `hand_over_to(point)`, set flag 0x5A, `start_dialog(marker, 0xF2D, 0xE, position, 0x31)`, `play_animation(6)`. Others nothing | the C passes the address of its actor variable to `offers_item` (the callee may rewrite it) [port: the marker; the index is stable]; the result of `offers_item` is not read | states 1..7, 9..11, others | the draws are stubs | – |
| C4 | `func_80800630_chamazongoldhordeofficial` (on remove) | block 0 | `release_expression(1)`; `game.step()` ≠ closed → `sub_game::close(game)` | declared `int` without a return [D] | – | – | the result |
| C5 | `func_80800690_chamazongoldhordeofficial` (stand at the own prop) | position, yaw | prop := `prop_with_id_and_value_nearby(actor_id(), placement(), position)` (the actor passed beside, not read by 4d L7's signature); position := its position; yaw := `prop_yaw(prop)` as `f32` | none found: a null prop to the position call [port: panic] | – | – | – |
| C6 | `func_808006F8_chamazongoldhordeofficial` (message hook) | block 0, state, position, yaw | `AFTER_LOOP` → C16. `DIALOG_ENDED` → C10(dialog high, answer low). `SHOT_END`: argument 4 → `main_release_pod(false)`, `start_cutscene(0x119, 0x34)`, reply 4; else 3. `DIALOG_AIM_YOURSELF` → focus := (0, `yaw_to_player`, 0), `set_shot_scaled(framing, scale)`, `set_shot_direction(focus)`. `DIALOG_FRAME_SHOT` → `sub_game::show_intro(game, actor, low, high logical)`. `ACTIVATED` → `acquire_expression(1, 0x31)`, `set_look_limits(100, 10)`; then: flag 0x5A or the ending cutscene → `play_animation(6)`, no ending → `defer_message(actor, 0)`, flag 0x59C clear and no ending → `sub_game::frame_players(game, actor, 3, 1, 0x2000)`, `start_dialog(marker, 0xF59, 0xE, position, 0x31)`. Else C8 and `main_player_transformation() == 1` → C5, `play_animation(10)`. Else `map_entrance() == 1` and flag 0x59C clear and transformation 1 → C5; point := position + xz direction (yaw, 300); the drone walk as state 10's to the point at 300; `sub_game::run_shot(game, actor, 0xF, 0x60, None)`; `play_animation(9)`. Else C12. `PLAYER_NOTICE` → `main_player_send_interrupt(0x8D)`; state 9 → `start_dialog(marker, 0xF0D, 0xE, position, 0x31)`, else `play_animation(11)`. Handled 1, others 0 | K&R: the scale and the look limits passed as the floats' bits (the callees read the floats) | messages; flags; entrance | – | – |
| C7 | `func_80800A84_chamazongoldhordeofficial` (raise dust) | – | `drawn_this_frame` → for i in 0..6: `has_passed(dust time i)` → point := `drawn_point(marker, dust bone i)`; yaw a := `normalize_degrees(yaw + 135)`; yaw b := `normalize_degrees(yaw a + 90)`; per asset of the list (to −1): emitter := `run_particle_script(none, point, None, 1.0, dust script)`; `set_velocity_cone(emitter, 0x118, yaw a, 0x258, 0x140, yaw b, 0x320)`; `set_asset(emitter, asset)`; `spawn(emitter, 2)`; then return | **stop points**: yaw a to `i16`, yaw b to `i32` (the callee's integer parameters; O9), per asset; the inner loop reuses the outer counter (no effect: it returns after) [D]; no drawn point: the C uses an unset point [port: panic] | the six times | stub | – |
| C8 | `func_80800C18_chamazongoldhordeofficial` (the player holds the relic) | – | `item_word(main, RELIC) ≠ 0` or `held_item() == RELIC` | – | – | – | – |
| C9 | `func_80800C60_chamazongoldhordeofficial` (approach) | – | `medium_of(main) == 0x12` → 0; flag 0x5A → `approach(position, after record)`; else the before record | K&R; the result is the dialog | – | – | the result (no caller reads it) |
| C10 | `func_80800CD8_chamazongoldhordeofficial` (dialog ended) | block 0, state | 0xF2D → `close(game)`, `spawn_collectible(JIGGY, None, 1, None)`, `main_enter_pod_with_node_camera(marker, None, 4, 0x2830)`. 0xF0D, 0xF59 → `close(game)`, set flag 0x59C, `start_cutscene(0xB8, 0xD)`. 0xF2E → nothing. Others → C12 | K&R; the answer is not read | dialogs | – | – |
| C11 | `func_80800DB4_chamazongoldhordeofficial` (pick a patrol point) | block 0, local | repeat: index := `next_int_in(0, count − 1)` while index == previous; speed := 700 | the byte compared with the `i32` previous (−1 never equal) | count ≥ 2 when previous is a valid index (count 1: the loop never ends; count 0: outside) | the props of the map | – |
| C12 | `func_80800E18_chamazongoldhordeofficial` (back to patrol) | block 0, state | C11(index); `play_animation(2)`; target x := −999 | K&R | – | – | – |
| C13 | `func_80800E64_chamazongoldhordeofficial` (step sounds) | – | `play_one_shot_at_any(position, step sound, step times)` | – | – | stub | the result |
| C14 | `func_80800E94_chamazongoldhordeofficial` (talk sounds) | block 0 | `play_one_shot_at_any(position, step sound, talk times)`; `has_passed(0.5)` → cycles += 1 (byte, wraps); limit := ending ? 1 : 5; cycles > limit → `play_one_shot(position, talk sound b)`, cycles := 0 | the wrap of the byte (unreachable before the reset) | – | stub | the result |
| C15 | `func_80800F40_chamazongoldhordeofficial` (walk to) | local `Motion` | target := (x, own y, z); turn := frame_delta × (within 200 ? 630 : 180); `set_target_yaw(yaw_towards(target))`; `turn_yaw_by(turn)`; reached := within 80; not reached → `move_actor(0x201005)`; returns `facing_target(10)` and reached | the integers widened to floats | – | – | – |
| C16 | `func_80801060_chamazongoldhordeofficial` (spawn the relic) | – | point := position + xz direction (yaw, 200); relic := `spawn_at_point(RELIC, point, 0)` (the C passes its actor variable's address; 4a merges the re-read) ; relic's yaw := `signed_angle_difference(yaw, 180)` | the spawn's position conversion is the callee's stop point; a failed spawn: the C writes through null [port: panic] | – | – | – |

**Stadium guard.** Local T2 (`StadiumGuardLocal`): the post at +0x28
(the spawn position). Data block 1 the expression. Views: the state,
`drawn_this_frame`.

| Id | Original | Reads / writes | Calls, in order | Raw values | Domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|
| C17 | `chamazonstadiumguard_entrypoint_0` | – | – | descriptor (split by the decomp into a word and the rest; one record): update C19, alternative update `follow_path`, standard draw, on-remove C20, first update C18, spawn hook, message C21 | – | registry row | – |
| C18 | `func_8080000C_chamazonstadiumguard` (first update) | local | post := position | the C indexes the actor as a float array (words 10..12 := 1..3) [raw] | – | – | – |
| C19 | `func_80800028_chamazonstadiumguard` (update) | local, state, position | block 1 present → `update_expression(None)`. State 1: solid; C23; C26. 2: solid; `is_stopped` → `play_animation(3)`. 3: solid; `player_within(position, 500)` false → `set_transition_duration(0.5)`, `play_animation(1)`; else C24. 4: solid. 5: `is_stopped` → `drawn_point(marker, 4)` → position x, z := its x, z, else := the aside point; `sync_marker_rotation`; `set_smooth_transition(false)`; `play_animation(6)`. 6: C25; C26; not `in_cutscene` and not `player_within(position, 3000)` and not `drawn_this_frame` → position := post, `sync_marker_rotation`, `play_animation(1)`. 7, 8: C26. Then `drawn_this_frame` → scale := state ≥ 5 ? 0.8 : 1.0; `place_shadow_at_bone(actor, 3, 2.5)` → point → `keep_out_of_cylinder(point, 350, 0, scale × 160, 10)` has bit 2 → `push_caught_players(9, position)`. Solid → `keep_out_of_turned_box(post, rotation, box min, box max, 2)` | the state compared as `i32` | states 1..8, others | stub draws | – |
| C20 | `func_808002F4_chamazonstadiumguard` (on remove) | – | block 1 present → `release_expression(1)` | – | – | – | – |
| C21 | `func_80800328_chamazonstadiumguard` (message hook) | state, position | `DIALOG_ENDED` → C22(dialog high, answer low). `DIALOG_AIM_YOURSELF` → `set_shot_scaled(framing, scale)`. `ACTIVATED`: ending → `play_animation(8)`; else `map_entrance() == 4` → position x, z := the aside point, `sync_marker_rotation`, `set_smooth_transition(false)`, `play_animation(6)`. `RESOURCES_ACQUIRED` → `acquire_expression(1, 0x30)`, `set_look_limits(65, 15)`. `RESOURCES_RELEASED` → block 1 present → `release_expression(1)`. Handled 1, others 0 | K&R: the scale passed as its bits | – | – | – |
| C22 | `func_80800488_chamazonstadiumguard` (dialog ended) | state | 0xF0A → `set_dialog_camera(0x64, 0)`, `main_enter_pod_with_node_camera(marker, None, 0x24, 0x2010)`, `play_animation(5)`. 0xF0C → `play_animation(6)`. 0xF09, 0xF0B → `play_animation(3)`. Others nothing | K&R; the actor passed as an extra third argument to `set_dialog_camera`, not read [D]; the empty labelled block before 0xF0B has no effect | dialogs | – | – |
| C23 | `func_80800530_chamazonstadiumguard` (check the visitor) | state | `player_within(position, 500)` → `movement_class()` 5 or 10 → nothing; `transformation() == 8` (Stony) → `play_animation(flag 0x59 ? 5 : 2)`; else `play_animation(2)` | K&R | – | – | – |
| C24 | `func_808005CC_chamazonstadiumguard` | – | Stony → `approach(position, Stony record)`, else the other record | K&R | – | – | the result |
| C25 | `func_80800620_chamazonstadiumguard` | – | `approach(position, aside record)` | declared `int` without a return [D] | – | – | the result |
| C26 | `func_80800648_chamazonstadiumguard` (step sounds) | – | `play_one_shot_at_any(position, step sound, step times)` | K&R | – | stub | the result |

**Kickball coach.** Views: the state (a raw store in C27 and a byte store
in C28), behaviour bit 30 (D3 `talk_latched`, set when he speaks),
`placement_value()` (behaviour bits 15..7, 4a g2: his dialog offset),
`target_yaw` (+0x54).

| Id | Original | Reads / writes | Calls, in order | Raw values | Domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|
| C27 | `func_80800000_chstoneballcoach` (message hook) | state | `DIALOG_AIM_YOURSELF` → `set_shot_scaled(framing, scale)`. `DIALOG_ENDED` → the state field := 1 (a store, no animation call). `PRE_DRAW` → `standard_pre_draw`, `set_part_selector(3, 1)`. Handled 1, others 0 | – | – | – | – |
| C28 | `func_80800090_chstoneballcoach` (say) | state, behaviour bit 30 | dialog ≠ 0 → `start_dialog_without_choice(dialog, options, position, marker, None, None, 0x34)`; the state field := 2 (the C rewrites byte +0x72 keeping its two low bits: the territory word's bits 9..8); behaviour bit 30 := true (byte +0x74 or 0x40) | the byte stores [raw: the views' setters write the same bits] | dialog 0 or not | – | – |
| C29 | `func_80800100_chstoneballcoach` (face the player) | `target_yaw`, yaw | `target_yaw` := `yaw_to_player` (called without the actor: the first register still holds it [D]); `facing_target(1)` false → `turn_yaw_by(1)` | – | – | – | – |
| C30 | `func_80800140_chstoneballcoach` (update) | state | `main_player_present()` → `push_players_out_of_actor_column(actor, 0x8C, 30)`, C29. State 1: `main_player_has_transformation_in(0x80)` → `player_within(first words point, 150)` → `replace_progress_flag(0x428, true)` was clear → C28(0xF23, 6); else `player_within(position, 200)` and `main_player_can_talk(0x80, 0)` → options 6, dialog 0; `replace_progress_flag(placement_value + 0x3F3, true)` was clear → dialog := placement_value + (flag 0x5F ? 0xEF8 : 0x5E ? 0xEF5 : 0xEF2), options 0xE; else `main_player_take_talk_button()` and `hold_frames(0, 1)` → dialog := placement_value + (0x5F ? 0xF18 : 0x5E ? 0xF15 : 0xF12), options 0xE; C28(dialog, options). Not a Stony: `talk_button_face_to_face(position, yaw as i32, 150, 70, 6)` → C28(placement_value + 0xF21, 0xE) | **stop point**: `yaw as i32` (O9) | states 1, others; flags; the placement value | – | – |
| C31 | `func_8080035C_chstoneballcoach` (first update) | – | `set_timer(random_unit())` | K&R | – | the draw is a stub | – |
| C32 | `chstoneballcoach_entrypoint_0` | – | – | descriptor (a padding word after it): update C30, alternative update `follow_path`, draw `draw_with_message_setup`, first update C31, spawn hook, message C27; no on-remove | – | registry row | – |

Exceptions to O6/O7: none. O9: C7, C30 (C16's and C11's stops are the
callees' or domain limits).

## 3. State (ids T)

No written ROM variables. Tables (read-only): `GoldHordeOfficialData`
(framing, sound rows and times, the dust bones, times, assets and script,
the two approach records), `StadiumGuardData` (the aside point, the box,
the framing, three approach records, the step sound), `KickballCoachData`
(framing, the first-words point).

## 4. Types (ids T)

```rust
/// T1. The official's data block 0 (R-block; 5c-6's SubGame at +0x6C).
pub struct GoldHordeOfficialBlock {
    pub roam: GroundRect, pub target: [i16; 2],
    pub patrol_x: [i16; 15], pub patrol_z: [i16; 15], pub patrol_count: u8,
    pub patrol_radius: [u8; 15], pub patrol_half_yaw: [u8; 15],
    pub patrol_index: u8, pub talk_cycles: u8, pub direction: i16, pub game: SubGame,
}
/// T2. The guard's local block (R-local).
pub struct StadiumGuardLocal { pub unread_18: [u32; 4], pub post: Vec3, pub unread_34: u32 }
pub mod gold_horde_official::states { /* ROAMING 1, TO_PATROL_POINT 2, TURNING 3, LOOKING 4,
    TURNING_BACK 5, TALKING 6, WALKING_PLAYER_IN 7, AT_RELIC_INTRO 9, AWAITING_RELIC 10, TAKING_RELIC 11 */ }
pub mod stadium_guard::states { /* GUARDING 1, ALERTED 2, TALKING 3, HOLDING 4,
    STEPPING_ASIDE 5, ASIDE 6, ASIDE_IDLE 7, ENDING 8 */ }
pub mod kickball_coach::states { /* IDLE 1, TALKING 2 */ }
```

## 5. Functions (ids F)

| Id | Original | Rust item | Kind | Row | |
|---|---|---|---|---|---|
| F1 | `chamazongoldhordeofficial_entrypoint_0` | `gold_horde_official_info` | ported | C1 | fixed |
| F2 | `8080000C` | `first_update` | ported | C2 | fixed |
| F3 | `80800150` | `update` | ported | C3 | fixed |
| F4 | `80800630` | `on_remove` | ported | C4 | fixed |
| F5 | `80800690` | `stand_at_own_prop` | ported | C5 | preferred |
| F6 | `808006F8` | `on_message` | ported | C6 | fixed |
| F7 | `80800A84` | `raise_dust` | ported | C7 | preferred |
| F8 | `80800C18` | `player_holds_relic -> bool` | ported | C8 | preferred |
| F9 | `80800C60` | `approach -> Option<u32>` | ported | C9 | preferred |
| F10 | `80800CD8` | `dialog_ended` | ported | C10 | fixed |
| F11 | `80800DB4` | `pick_patrol_point(previous: i32)` | ported | C11 | preferred |
| F12 | `80800E18` | `back_to_patrol` | ported | C12 | preferred |
| F13 | `80800E64` | `play_step_sounds` | ported | C13 | preferred |
| F14 | `80800E94` | `play_talk_sounds` | ported | C14 | preferred |
| F15 | `80800F40` | `walk_to(x, z) -> bool` | ported | C15 | preferred |
| F16 | `80801060` | `spawn_relic` | ported | C16 | preferred |
| F17 | `chamazonstadiumguard_entrypoint_0` | `stadium_guard_info` | ported | C17 | fixed |
| F18 | `8080000C` | `first_update` | ported | C18 | fixed |
| F19 | `80800028` | `update` | ported | C19 | fixed |
| F20 | `808002F4` | `on_remove` | ported | C20 | fixed |
| F21 | `80800328` | `on_message` | ported | C21 | fixed |
| F22 | `80800488` | `dialog_ended` | ported | C22 | fixed |
| F23 | `80800530` | `check_visitor` | ported | C23 | preferred |
| F24 | `808005CC` | `approach_at_post` | ported | C24 | preferred |
| F25 | `80800620` | `approach_aside` | ported | C25 | preferred |
| F26 | `80800648` | `play_step_sounds` | ported | C26 | preferred |
| F27 | `80800000` | `kickball_coach::on_message` | ported | C27 | fixed |
| F28 | `80800090` | `say(dialog, options)` | ported | C28 | preferred |
| F29 | `80800100` | `face_player` | ported | C29 | preferred |
| F30 | `80800140` | `update` | ported | C30 | fixed |
| F31 | `8080035C` | `first_update` | ported | C31 | fixed |
| F32 | `chstoneballcoach_entrypoint_0` | `kickball_coach_info` | ported | C32 | fixed |

32 originals, 32 items. Bundles per module over the traits the rows name
(4a g1 animation, body, presentation, expression; 4a g3 talk kit, player
sense, kit util, marker options; 4b g2 physics steps; 4b g4 dialog; 4c
main player and drone; 4d L1 pod, L2 director, L3 dialog camera, L7 prop
search, L9 deflect; 5a-5 collectibles; 5c-6 sub game; bt-render
particles).

## 6. The cut

`gold_horde_official.rs` (F1 to F16), `stadium_guard.rs` (F17 to F26),
`kickball_coach.rs` (F27 to F32): the mapping's three targets.

## 7. Idioms

- C3 state 10 and C6's third arm walk the player the same way (four
  drone calls and a shot): one private helper `walk_player_to(world,
  actor, point, shot)`.
- C11 as a `loop` with the draw and the comparison, as the C's `do while`.
- C28: the state and bit 30 through the views' setters (the byte stores
  write the same bits; the two low bits of the byte are kept by both).
- C3's `offers_item` and C16's spawn: the C re-reads the actor through a
  pointer the callee may rewrite; the port's index needs no re-read.

## 8. Names (ids N)

N1 flags: `STONY_PASSED_GUARD` (0x59, by its use), `RELIC_RETURNED`
(0x5A), `TREASURE_CHAMBER_OPEN` (0x59C), `FIRST_ROUND_WON` (0x5E),
`SECOND_ROUND_WON` (0x5F) (by the order of the coach's tests), `COACH_FIRST_WORDS` (0x428),
`COACH_MET` (0x3F3, plus the placement value). N2: `RELIC` (0x1D9, the
held item's id and the spawned actor's), `JIGGY` (`CollectibleRef(5, 1)`),
props `ROAM_PROP` 0x125, `PATROL_PROP` 0x122, `ANCHOR_PROP` 0x127;
transformation `STONY` (8; mask 0x80); medium 0x12 (`medium_of`; kept
as the literal). N3 texts: the official's 0xF2D,
0xF2E, 0xF0D, 0xF59; the guard's 0xF09..0xF0C; the coach's bases 0xEF2,
0xEF5, 0xEF8, 0xF12, 0xF15, 0xF18, 0xF21 and 0xF23.

## 9. For the specification and the adapter

- C11: one patrol prop with a valid previous index never ends (outside
  the domain); the specification states count ≥ 2.
- C2, C5, C16: a missing prop or a failed spawn: outside the domain.
- C7: the yaws converted to integers (O9) in the generator's float range.
- C30: `yaw as i32` (O9).
- C6: `DIALOG_FRAME_SHOT` arguments with bit 31 (logical shift).
- The draws (`chance`, `next_int_in`, `random_unit`, `random_point`) as
  stubs.

## 10. Considered and rejected

- Merging C13 and C26 (two step-sound calls of one line in two TUs):
  different rows and different modules; one call each, nothing to share.
- Porting C28's byte stores literally: the views' setters write the same
  bits (R-bit).

## 11. Open questions

None new. (`set_look_limits` and `set_shot_scaled` take the floats; the
C's bit-passing is a K&R artefact. `medium_of`'s 0x12 stays a literal
until 4d names it.)

## 12. Checks

- [x] every function has a row and an F id (32)
- [x] stop points: C7, C30 (O9)
- [x] raw values named (bit-passed floats, byte stores, the shift)
- [x] no values of initialised data, no quoted C
- [x] declarations in the scratch crate (`src/npc/gold_horde_official.rs`, `stadium_guard.rs`, `kickball_coach.rs`); `cargo check` passed
