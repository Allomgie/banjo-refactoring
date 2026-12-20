# Plan: `actors::npc::humba_wumba` (from `overlays/ch/humba.c`; decomp `dd255b2`)

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

Unit U6 of group 5c-1. Conventions, flag views, messages and demand:
`jamjars.md` §0 (the dialog shot: §0.4, the humba row; Q-5c1-1).

## 1. Summary

Humba Wumba in her wigwam (one kind for the ten wigwam maps; the map
picks the wigwam index, the transformation, the greeting dialog and the
visited flag). She greets the player, asks for a Glowbo (a Mega Glowbo on
the Isle, where she turns Kazooie into a dragon), takes it into her pool
(the paid Glowbo of 5a-5), and when the player steps into the pool she
transforms them (or turns them back); after the first payment a reward
Glowbo is queued (5a-5's `chglowbo_entrypoint_4`, deferred). She keeps
the player out of the pillars and the door, drifts the player in the
pool during the change, and sparkles the pool once paid. The TU also
holds a second, tiny kind: its only hook is a first update that sets
the scale by map (2.0 on map 0x122).

Shape: one K2 module with a second K2 pair for the small kind; the
state setter with exit and entry actions (C-H8); the dialog callback
(C-H12); the shot functions per §0.4 over `ShotPhase` in behaviour 15..7
(Q-5c1-4); the per-wigwam answers as code `match`es on the map plus ROM
rows (`HumbaData`, K6); the local block as `HumbaLocal` (R-local).

## 2. Contract

| Id | Original | Reads/writes | Calls | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C-H1 | `func_80800000`, `func_80800028`, `func_808000D4`, `func_8080015C`, `func_808001E4` (the shot) | r/w shot phase (behaviour 15..7) | enter `main_enter_pod(own marker, owner 9, flags)`; frame: camera kind 1, phase 2, `aim_at`, `place_at_player`, `main_set_dialog_side(0)`, `main_set_dialog_shot`; fixed: phase 3, `main_start_fixed_camera(track, node, flags)`; node: phase 1, `main_start_node_camera`; end: only with flag 0x9C7, phase ≠ 0 → `main_leave_pod(false)`, phase 0 | none | **[D]** enter: `int` without a return; the phases fall through | – | – | – | the return register |
| C-H2 | `func_80800238` (pool centre) | r scale | a point at the origin lowered by a scaled depth (`func_800EFA4C`) | none | – | – | – | `Vec3` result | – |
| C-H3 | `func_80800294` (hold the player) | – | flag 0x9C8: interrupt 0x8D (hold); not map 0x122: hold → `main_player_set_control_lock_at(1, position)`, release with 0x9C8 → `set_main_player_control_lock(0)`; map 0x122 with 0x9C8: `set_input_frozen(hold)` | none | **[D]** `int` without a return | – | – | – | – |
| C-H4 | `func_80800338` (say) | w behaviour 30 | `start_dialog(own marker, dialog, options | 4, position, 0x40)` | none | – | – | – | – | – |
| C-H5 | `func_80800384`, `func_808003CC`, `func_80800414`, `func_8080071C` (per wigwam) | r ids 8..0 | `current_map`: map 0x122 has its own answers; else the ROM rows by wigwam index (transformation, dialog), flag 0x346 + index; the index by map (code) | none | – | – | index 1..9 (0 off a wigwam map: never spawned there) | – | – |
| C-H6 | `func_808007EC`, `func_808007F8`, `func_80800878` (price, pay, paid) | w lifecycle 20 | price 1; pay: `set_progress_flag(0xD5 + index)`, `add_items(0x54 or 0x48, −price)` by the Isle bit; paid: `progress_flag(0xD5 + index)` | none | – | – | – | – | – |
| C-H7 | `func_808008A0`, `func_80800934`, `func_80800A50`, `func_80800C20` (tests) | r partner, scale, position | Glowbo in pool (below a scaled depth and within reach of the centre); talk area (scaled x/z box, `main_player_can_talk_on_button(mask, 6)`, `main_player_take_talk_button`, the controller test `func_80016B30`, else `take_talk_button(main player)`); player in pool (`noticeable_player_within_cylinder` with scaled converted bounds, `func_800F71D4(main player)`, map 0x120's height test); player in front (bearing within 5 degrees of 0) | the scaled floats to `i32` (O9) | answers 0/1 | – | – | bool | – |
| C-H8 | `func_80800E44` (set state) | r/w state, timer (+0x58), partner, behaviour 29 | exit: 3 → C-H3(false); 5, 6 → splash (`fxsplash_1`, `fxsplash25d_0`), input free, sound, C-H6 pay, `start_track_at(0xE)`, say 0x11B4. `start_animation(state)`. Entry: 2 walk to the pool; 3 frame(3, 1) + hold; 18 in front → walk out, else recursion to 4; 4 freeze; 5 `hand_over_to(centre)`, partner := held item, C-H15 release, fixed shot(0xE, 9, partner); 6 fixed shot; 8 freeze, node shot(2, 0x60); 9 timer 4.0, `start_track_if_free(0xC)`, dragon on the Isle (`set_dragon_kazooie`, `main_player_transform(current)`) else `main_player_transform(wigwam's)`; 11 first visit (`replace_progress_flag`) → say the wigwam's dialog (Isle: lock 2, options 3; else 0xB), else hint or end shot + 12; 13 freeze, node shot(5, 0x60); 14 the reverse of 9; 16 flag 0x1D1 first → say 0x11B6, else end shot + 7; 17 flag 0x505 first → walk to the pool | the `main_player_transform` argument (the form as `i32`) | – | – | **[D]** the K&R definition; the entry `match` keeps the C's `return`s and the one `break` (11) | – | – |
| C-H9 | `func_80800B40`, `func_80800BA8`, `func_80800C6C`, `func_80800CC8` (walks, pushes) | r local `pool_point` | node shot(0, 0x60); drone walk (reset, bytes 04 and 05, arrival hook, `main_player_walk_to(pool_point, 200)`); a point away from the origin along the player's bearing (clamped), the player's height; walk out (`walk_to(point, 300)`; **[D]** the pace as float bits, no return); `main_player_push_out_of_cylinder(door point, scaled)` | none | – | – | – | – | – |
| C-H10 | `func_80800D2C`, `func_80800D74`, `func_80801260`, `func_8080138C`, `func_8080144C` | – | hint (flag 0xE2 first → say 0x11B5); sparkle (chance 0.1: an emitter of kind 1..3, random point, particle row); drift (main player's position and rotation eased 5 % to the scaled ROM point and (0, 180, 0): `main_player_move_to`, `main_player_set_rotation`); pool check (C-H7, not busy → 8 or 13 by form, dragon, Isle); pillars (four scaled pillar rows: within reach → `func_800F7F50(main player, bottom, top, radius, 2, 1)`) | the random draws in order | – | – | the pillar loop ends at the next symbol (four rows) | – | – |
| C-H11 | `func_808015DC` (update) | local `dialog_hold`; timer; lifecycle 20, 19 | expression; pillars; the hold; paid → sparkle, else run out → show the Glowbo count; push out (scaled); transformation 0x10000 → return; states 1 (talk face to face 350/50, the talk area; map 0x120's height), 3 (count vs price → 0x11BE/0x11BF or 0x11B0/0x11B3), 18 (retarget walk, door push), 4 (map 0x120: `defer_message(self, 0)`; else `offers_item(position, 2500, 0x523 or 0x29F, own marker)`, held, ready → 5), 5/6 (Glowbo in pool → 7), 7, 12 (talk → 0x11B8 / 0x11B9, else pool check), 8 → 9, 9 and 14 (timer; 9: reward due below 1.5 → `defer(chglowbo_entrypoint_4)`; done: `main_player_throw_default(pool_point)` → `main_player_send_interrupt_from(0x89, own marker)`, next; drift), 13 → 14, 17 and 19 (talk → dialog; else once: player in pool → lifecycle 19, dialog) | the yaw to `i32` (O9) | – | – | state 20 and others: nothing | – | – |
| C-H12 | `func_80801DB0` (dialog ended) | w behaviour 30 := 0; local `left_at` | by dialog: the greeting set (0x11A5..0x11AE, 0x11B7) → hint or `clear_dialog_choice` + end + 12, 0x11B7 also lock 0; 0x11B0/0x11BE by answer; 0x11B1 (in front → end; fixed shot(0xE, 0x40); 18); 0x11B2 (end, left_at := position, 1); 0x11B3/0x11BF; 0x11B4; 0x11B5; 0x11B6; 0x11A4/0x11BD → 3; 0x11AF → end | none | – | – | – | – | – |
| C-H13 | `func_80801F74` (set-up, on `Message::MAP_LOADED`, 0x49; P1-02), `func_808021F4` (on remove) | ids 8..0, behaviour 15..7, 29; local `pool_point` | `first_prop_with_id_near(0x226, position)`: none → delete; the prop's point (`gspropctrl_entrypoint_11`); index; expression (1, 0x40), look limits; `set_map_part` on maps 0x135, 0x120; Isle bit on 0x157; not 0x135: `spawn_at_point(0x381, ROM point, 0)`; cutscene → 20; by form mask: 0x1000 → 17, 0x200/0x400 → 19, 0x10000 → nothing; else first visit flags 0x55 / 0x8F → 2, paid → 7 or 12, else 1. Remove: `release_expression(1)` | none | – | – | – | – | – |
| C-H14 | `func_80800450` (message) | state, partner | 0x49 `MAP_LOADED` → C-H13; 0xA1 (10 → 11, 15 → 16); 0x3D: `spawn_at_actor(0x29F, self)`, its target := pool centre, position := player sense position, released, partner := it, 6; 0x2E → C-H12; 0x2F answer 1 → locks 0 then 1; 0x52 `set_shot_scaled(row, scale)`; 0x57 = F-S5 (merged; its `frame` closure is C-H1's frame); 0x32 by state (17, 18, else interrupt 0x8D and 0x11BD / 0x11A4); 0x1F: standard pre-draw, `vertices_with(model_of(marker))` then `set_dirty(true)` on the vertex list (P2-25, Q-5c1-19), parts 3 and 5 off | none | 0x57: 2 / 1; others 1 / 0 | – | – | – | – |
| C-H15 | C-H8 entry 5, C-H14 0x3D | the paid Glowbo's target and `released` | D10 (`release_to_host`, Q-5c1-16); 0x3D writes the target and `released` only | none | – | – | – | – | – |
| C-H16 | `chhumba_entrypoint_0`, `func_80802234`, `chhumba_entrypoint_1` | scale | descriptors; the small kind's first update (2.0 on 0x122, else 1.0) | – | the descriptors (ROM) | – | – | `ActorInfo<W>` × 2 | – |

## 3. State

State number; behaviour 30 (`talking`), 29 (`on_isle`, D3), 15..7
(`shot_phase`, Q-5c1-4); ids 8..0 (`wigwam`, `kind_value`); lifecycle
20 (`reward_due`), 19 (`hinted`); `timer` (T25: the change's time);
`partner` (the paid Glowbo); scale. Local block: `left_at` (words 0..2,
written only), `dialog_hold` (word 3), `pool_point` (words 4..6). Data
block 1: the expression. Progress flags as listed; items 0x48, 0x54.

## 4. Types

| Id | Rust | Notes |
|---|---|---|
| T-H1 | `humba_wumba::state` constants 1..20 | `WAITING`, `FIRST_WALK_IN`, `GREETING`, `WANTS_GLOWBO`, `GLOWBO_HANDED`, `GLOWBO_THROWN`, `READY`, `STEPPING_IN`, `TRANSFORMING`, `TRANSFORMED`, `WIGWAM_ENTERED`, `READY_AGAIN`, `STEPPING_BACK`, `TURNING_BACK`, `TURNED_BACK`, `BACK_ENTERED`, `MUMBO_VISIT`, `WALK_OUT`, `OTHER_VISIT`, `IN_CUTSCENE` (provisional) |
| T-H2 | `HumbaLocal { left_at: Vec3, dialog_hold: f32, pool_point: Vec3 }` | R-local; words 7.. not touched (L1) |
| T-H3 | `WigwamIndex(u16)` [O2] | 1..9 |
| T-H4 | `HumbaData { transformations: [i32; 10], greetings: [i16; 10], splash_sound: SoundScriptRef, framing: [f32; 4], door_point: Vec3, sparkle_row: ParticleScriptRef, drift_target: Vec3, pillars: [Vec3; 4], prop_point: Vec3 }` | ROM; the two tables overlap in the original (Q-5c1-20) |

## 5. Functions

| Id | Original(s) | Rust item | Kind | Contract row | fixed/preferred |
|---|---|---|---|---|---|
| F-H1 | `func_80800000`, `028`, `0D4`, `15C`, `1E4` | private `enter_pod`, `frame_for_dialog`, `fixed_shot`, `node_shot`, `end_shot` | ported (each differs from 5c-5's, §0.4) | C-H1 | fixed |
| F-H2 | `func_80800238`, `func_80800294`, `func_80800338` | private `pool_centre`, `hold_player`, `say` | ported | C-H2 to C-H4 | preferred |
| F-H3 | `func_80800384`, `3CC`, `414`, `71C` | private `wigwam_transformation`, `wigwam_greeting`, `visited_flag`, `wigwam_of_map` | ported | C-H5 | preferred |
| F-H4 | `func_808007EC`, `7F8`, `878` | private `price`, `pay`, `paid` | ported | C-H6 | preferred |
| F-H5 | `func_808008A0`, `934`, `A50`, `C20` | private `glowbo_in_pool`, `player_in_talk_area`, `player_in_pool`, `player_in_front` | ported | C-H7 | preferred |
| F-H6 | `func_80800E44` | private `set_state` (+ `exit_action`, `entry_action`) | ported | C-H8 | fixed |
| F-H7 | `func_80800B40`, `BA8`, `C6C`, `CC8` | private `walk_to_pool`, `point_away`, `walk_out`, `push_out_of_door` | ported | C-H9 | preferred |
| F-H8 | `func_80800D2C`, `D74`, `80801260`, `138C`, `144C` | private `glowbo_hint`, `sparkle`, `drift_player`, `pool_check`, `push_out_of_pillars` | ported | C-H10 | preferred |
| F-H9 | `func_808015DC` | `update` (hook) | ported | C-H11 | fixed |
| F-H10 | `func_80801DB0` | private `dialog_ended` | ported | C-H12 | fixed |
| F-H11 | `func_80801F74`, `func_808021F4` | private `set_up`; `on_remove` (hook) | ported | C-H13 | fixed |
| F-H12 | `func_80800450` | `on_message` (hook; 0x57 arm calls `dialog_shot::answer_dialog_shot`) | ported | C-H14 | fixed |
| F-H13 | `chhumba_entrypoint_0`, `func_80802234`, `chhumba_entrypoint_1` | `humba_entry`/`humba_info`; `wigwam_extra::first_update`, `wigwam_extra_entry`/`_info` | K2 | C-H16 | fixed (names preferred) |

5 + 3 + 4 + 3 + 4 + 1 + 4 + 5 + 1 + 1 + 2 + 1 + 3 = 37 functions. The
talk face-to-face arms of states 1, 7, 12, 17, 19 differ in the classes
and the dialog: one private `talk_offered(world, actor, classes) -> bool`
for the shared test only.

## 6. The cut

One module `npc::humba_wumba` with a nested `wigwam_extra` for the
second kind (its own descriptor in the same TU). The reward Glowbo is
5a-5's (deferred call); the paid Glowbo's release is D10.

## 7. Idioms

- `set_state` as U1's: exit `match`, `start_animation`, entry `match`;
  the recursion of entry 18 stays a call (depth one).
- The per-wigwam answers: a `match` on the map with the 0x122 arm first,
  the ROM rows for the rest (`wigwam_greeting` reads `greetings`).
- Scaled bounds: `scale` read once per function as the C does.

## 8. Names

Dialogs by role (`GREETING`, `ASK_GLOWBO`, `ASK_MEGA_GLOWBO`, `NO_GLOWBO`,
`PAID`, `STEP_IN`, `HINT`, …), flags (`SHOTS_ON` 0x9C7, `HOLD_ON` 0x9C8,
`FIRST_HINT` 0xE2, `ISLE_MET` 0x55, `MET` 0x8F, `FIRST_TURN_BACK`
0x1D1, `MUMBO_MET` 0x505, `PAID_BASE` 0xD5, `VISITED_BASE` 0x346), the
actor ids 0x29F, 0x523, 0x381, the prop 0x226, the maps by
`bt_game_core`'s map constants.

## 9. Spec & adapter

Equivalence on the state, the views, the local block, timer, partner,
scale, the progress flags and item counts, and the calls in order (pod,
camera, player, music, particles). The adapter reads the shot phase
from behaviour 15..7 and the dialog argument's halves (high = dialog,
low = answer); callees without a name in their owners' plans are reached
by their aliases (`func_800F71D4`, `func_800F7F50`, `func_80016B30`).

## 10. Considered and rejected

- Merging F-H1's frame and end with 5c-5's: rejected (§0.4).
- A table per wigwam with all five answers: rejected; the map 0x122 arms
  are code and the index arm is code (literals), only two answers are
  ROM rows.

## 11. Open questions

- **Q-5c1-18** (C-H14, against 5c-5 §0.4): message 0x49 is 4a g2's
  `Message::MAP_LOADED` (N47: sent after the automatic spawns); 5c-5
  names it `CUTSCENE_STEP`. Humba runs her set-up on it (she has no
  first update). Options: (a) 4a's name; (b) 5c-5's. Recommendation (a),
  4a is the sender's plan; the plan assumes (a) and §0.3's row changes
  when the coordinator settles it.
  **Answered (2026-12-12, P1-02):** (a): `Message::MAP_LOADED` (4a g2 N47);
  `jamjars.md` §0.3 and 5c-5's rows use it.
- **Q-5c1-19** (C-H14, demand D11 on 4a g1 / `bt_render`): on 0x1F
  Humba sets the low bit of the count word of her vertex copy (the
  morph's dirty flag, `bt_render::model::morph`), reached by 4a's
  `vertices_with(model_of(marker))`. No setter exists. Options: (a) a
  method on the vertex list (`set_dirty(true)`) reached through
  `vertices_with`; (b) a 4a free function `mark_vertices_dirty(actor)`.
  Recommendation (a); the plan assumes (a).
  **Answered (2026-12-12, P2-25):** (a): a `set_dirty` method on the vertex
  list, reached through `vertices_with` (wave-4 change: part A's work
  item).
- **Q-5c1-20** (T-H4, like Q-5c1-14): the greeting table starts 0x26
  bytes into the transformation table's object (a linker alias), so
  greeting 0 shares its half-word with transformation 9. Options: (a) two
  ROM tables extracted at their offsets (index 0 is never read for a
  greeting: no wigwam has index 0); (b) one byte object read by offset.
  Recommendation (a); the plan assumes (a).
  **Answered (2026-12-12, P2-07):** (a): two tables extracted from the
  address ranges the code reads, typed by their rows, with a module-doc
  note; the decomp's symbols are aliases only.

## 12. Checks

- Every state's exit and entry; entry 18's recursion; entry 11 first and
  later visits, on the Isle and elsewhere.
- The shot functions from every phase (fall-through order); end without
  flag 0x9C7.
- C-H5 on map 0x122 and each index; C-H7's bounds at the scaled edges
  (scales 1.0 and 2.0) and map 0x120.
- C-H11 per state; state 4 on map 0x120 (deferred message); 9 and 14
  across the 1.5 mark with and without `reward_due`.
- C-H14: 0x3D, 0x57 taken / not and phase 2, 0x32 per state, 0x1F.
