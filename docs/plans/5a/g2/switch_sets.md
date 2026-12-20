# Unit plan 5a-2 U2: the switch sets (`interactables::{drawbridge_switches, perspex_box, shock_pad_switch, flight_pad_switch, link_grills, wall_crusher, wall_crusher::switch}`) (from `ch/drawbridgeswites.c`, `ch/perspexbox.c`, `ch/perspexboxswit.c`, `ch/castleshockpadswit.c`, `ch/witchy/shockpadswitch.c`, `ch/factory/flypad.c`, `ch/factory/linkgrill.c`, `ch/factory/crusher.c`)

> **Decision round 5a (2026-12-19, provisional):** the decisions in the
> section "Decision round 5a" at the end of this plan override its text
> where the two differ (`claude-workspace/wave5/coord/plancheck/DECISIONS_5A_DRAFT.md`).

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

Decomp `dd255b2`, port snapshot `af49620`. Rust: `workers/p5/g5a2/src/switch_sets.rs`
(one file of submodules here; one file per module in the port).

## 1. Summary

Eight TUs (1,079 lines, 51 functions) of members of the switch library
(U1) and the actors they open. The switches are kinds whose first update
binds U1's `Switch` and whose message hook does something on
`SWITCH_PRESSED` (7) before or instead of U1's `on_message`. Five of them
are 5-0's N-3 shape (bind; on 7 send one message to one actor id, maybe
one camera shot; then the library): this unit plans them on U1's new
F22/F23 (`LinkedSwitch`, `bind_linked`, `on_message_linked`). The two
shock-pad switches are N-4 (R-param). The rest: the perspex box, the GI
flight pad placeholder, the GI breakable grille and grate, the wall
crusher pair (11 functions of its own) and its switch.

Planned 51 of 51: 43 as items of their own; merged 8 (the drawbridge
TU's two helpers into U1's F22/F23; the shock-pad pairs into one bind and
one message function each, with four thin hooks; the crusher's partner
lookup into stage F's `partner`); split 0; deferred 0; dropped 1 (the
flight pad placeholder's empty first update: its slot names 4a group 1's
empty hook).

## 2. Contract

| Id | Original | Reads / writes | Calls | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `func_80800000_chdrawbridgeswitches`, `func_80800030_…` | as U1 C10, C11, C14 | U1 `bind_flag`, `set_pressers`; `send_to_actor_id(0x49F, the member's message, 0)`, U1 `on_message` | none | messages 0x68 to 0x6B | – | – | – | **[D]** the C's helper is declared with three parameters and called with three others; the message hooks fall off their end: the reply is U1's (the last call's result register; §9) |
| C2 | `func_808000D0`, `_0F4`, `_128`, `_14C`, `_180`, `_1B0` (drawbridge) | as C1 | C1's two; `_180` also U1 `deactivate_when_pressed`; `_1B0`: `send_to_actor_id(0x395, 7, 0)` | none | flags, masks, ids of the code | – | – | – | `msg \| msg` |
| C3 | `func_80800000_chperspexbox` (message) | – | `run_emitter_script(slot 0, position, position, scale, ROM script)`, `play_one_shot` (ROM), `start_track_if_free(0x18)`, `mark_for_deletion` | none | – | – | 7 / other | – | – |
| C4 | `func_80800080_chperspexboxswitch` (first update), `func_80800000_…` (message) | as U1 | `bind_linked`; `probe_floor`; on 7: `send_to_actor_id(0x4C0, 7)`, `CameraWorld::main_enter_pod_with_node_camera(own marker, none, 0xE, 0x10)`, U1 | none | – | – | – | – | `msg \| 0` |
| C5 | `func_8080000C_chcastleshockpadswitch`, `…_chwitchyshockpadswitch` (first update) | w local words 0..3 (the pad's position and yaw) | `props_of_id_and_selector(0x4E8, 50)` (first), `mark_for_deletion` (none found), U1 `bind_flag` → `defer_message(0)` when already set, `deactivate_when_pressed` | none | – | – | a map with the prop: else deleted | the prop's record: position, the float at +0x10 (its yaw) | the record's other words |
| C6 | `func_80800094_…` (both, message) | r words 0..3 | 7: `defer_message(1)`, `CameraWorld::main_enter_pod_with_node_camera(own, none, shot, 0x10)`; `AFTER_LOOP`: `spawn_at_point(0x210, words 0..2, yaw)`, argument ≠ 0: `start_fade_in(pad)`, `appear_effect(pad, 0x22, 1, 1.0)`; else U1 | **the yaw's conversion to a whole number (truncation), before the spawn** (O9) | – | – | the spawn succeeds (a failed spawn is read through null: panic) | – | – |
| C7 | `func_80800018_chfactoryflypad`, `func_80800044_…` (the switch) | as U1 | `bind_flag(0x16B)`, `deactivate_when_pressed`; 7: `start_cutscene(0x100, 0x42)` → 1 (U1 not called); else U1 | none | – | – | – | – | **[D]** U1 gets two of its three arguments: the third is the register as received (§9) |
| C8 | `func_80800088_chfactoryflypad` (the pad's activation), `func_80800130_…` (message) | r variant | `cutscene_runs(0x42)` up to three times, `progress_flag(0x16B)`, `defer_message(0)`, `mark_for_deletion`; `AFTER_LOOP`: `spawn_at_actor(0x234)`, `appear_effect(…, 0x22, 2, 1.0)` while the cutscene runs, delete self; `MAP_LOADED` (0x49, P1-02): variant 0x32 and running → `CameraWorld::main_enter_pod_with_node_camera(own, nearest 0x42F's marker, 5, 0x900)` → 1, else 0; `DEFER_QUERY` (0x0C): `defer_message(0)` → 3; `ACTIVATED`: C8 → 1; others 0 | none | variant 0x32 | – | a 0x42F actor exists (else read through null) | – | – |
| C9 | `func_80800000_chfactorylinkgrill` (grille first update), `func_8080006C_…` (message) | w presentation bits 23..20 (the grille's index) | `count_props_with_id_below(1000, ids bits 31..21)`, `progress_flag(0x1C0 + index)` → delete; `SHOT` (0x40): `set_progress_flag`, `explode_skeleton_at(position)`, `play_one_shot` (ROM), `create_from_script` (ROM, 5, 1.0) → 1; `SKELETON_EXPLODED` (0x0F): delete → 1; else 0 | none | index 0..15 (four bits) | the count's low four bits (`as u8 & 0xF`) | – | – | – |
| C10 | `func_80800124_chfactorylinkgrill`, `func_80800150_…` (switch) | as U1 | `bind_linked` (0x1D9, deactivates; 7 → 0x3FA) | none | – | – | – | – | as C1 |
| C11 | `func_808001B0_chfactorylinkgrill` (grate first update) | the door block | 5a-1 `door::make_yaw(-90.0, options 0, flag 0x1D9)`, `set_move_time(1.5)`, `use_sound_preset(2)` | as 5a-1's C3, C7 | the angle and time are the code's float bits | – | – | – | – |
| C12 | `func_80800018_chfactorycrusher` (first update) | w local words 0..2, 4..6, timer, data block 0 (the box), prop flag | `add_assign_xz_direction(500)`, `set_prop_flag`, `metrics::scaled_model_bounds` (`func_80104004`; the plan's `vertex_bounds`), `rotate_y`, `min_f32`, `max_f32`; variant ≠ 0x32: `start_animation(6)`, `set_active(false)` | none | – | – | – | block 0 ↔ `CrusherBox` | the bounds' missing-model branch keeps block 0 as zeroed |
| C13 | `func_80800150_chfactorycrusher` (update, states 1..5) | r/w timer, local word 7 (blend), lifecycle bits 19 (camera running), 20 (player caught), block 0's `player_crushed`, position of both walls | flag 0x329, `step_timer_or_expire`, C16, `has_transformation_in(main, 0x10000)`, `health_of`, `CameraWorld::main_enter_pod_with_node_camera(own, none, 0x22 / 0x1E, 0)`, `set_input_frozen_of`, `send_to_actor_id(0x3EE, 0xB9)`, `clear_prop_flag` (both), `step_timer`, `remap_cosine_eased`, C19, C20; variant 50: `start_shake_at(2, 80, 0.85, closed position)`, `set_shake_range(2000, 8000)`, `player_sense::player_or_camera_position_in_play` (`func_8010D640`), `Rumble::request_constant(0, s, 0.35)` (`func_80018820`; `EngineWorld::rumble_mut`), `play_one_shot` (ROM); C17; C15 (both), `markers::replace_prop_flag(own, frame flag)` (both) | none | state numbers 1..5 | – | variant 50 slams with a sensed player (**[D]** 4a's `None` leaves the C's point unset) | – | – |
| C14 | `func_80800580_chfactorycrusher` (message) | w partner, block 0's word | `ACTIVATED`: `kit::find::nearest_to_actor(0x3BA)` (`subaddiefind_entrypoint_1`) → `partner`, crushed 0 → 1; `SHOT_END` with 0x1E / 0x22: bit 19 clear (both), `set_input_frozen_of(main, false)`, `send_to_actor_id(0x3EE, 0xBA)` → 3; others 0 | none | – | – | – | – | – |
| C15 | `func_808006CC_…` (players out), `func_8080067C_…` (draw) | r block 0, position | `push_out_of_box(main, min, max)`; `camera_position` z > 2500 → standard draw | none | – | – | – | – | – |
| C16 | `func_80800738_…` (corridor) | – | `is_noticeable(main)`, `player_position_of` | none | the corridor's four bounds of the code | – | – | out-parameter ↔ `Option<Vec3>` | – |
| C17 | `func_80800800_…` (crush) | r bit 20; w block 0's word | `health_of == 1` and not `0x10000` → `set_input_frozen_of(false)`, crushed; `send_interrupt(main, 0x5C)` | none | – | – | – | the result has no reader | – |
| C18 | `func_80800898_…` (partner) | r partner | `of_marker` | none | – | – | the partner exists (else null) | – | – |
| C19 | `func_808008B8_…` (place) | w position | `geometry::lerp(word 0..2, word 4..6, t)` | none | – | – | – | – | – |
| C20 | `func_808008F0_…` (keep the player between) **asm review** | – | `player_position_of`, `move_to` | none | – | – | – | – | – |
| C21 | `func_80800984_…`, `func_808009BC_…` (the crusher's switch) | as U1 | `bind_flag(0x329)`, `set_pressers(1)`, `deactivate_when_pressed`; 7: 5d-1 `announce`, `say(own marker, 0x1340, 4, position, 0xA3)` → 1; else U1 | none | – | – | – | – | **[D]** U1 gets one of three arguments: the others are the registers as received (§9) |
| C22 | the overlays' getters (13) | – | – | none | – | – | – | the descriptors ↔ `ActorInfo` (5-0 K2); the descriptor's word 15 of the grille: Q-5a2-4 | – |

## 3. State

- **T1 `ShockPadSwitch`** (local block): `pad_position: Vec3` (words 0..2),
  `pad_yaw: f32` (word 3), `switch: Switch` (words 4..7); `Embeds<Switch>`.
- **T2 `CrusherWalls`** (local block): `open_position: Vec3` (words 0..2),
  word 3 unused (zero), `closed_position: Vec3` (words 4..6), `blend: f32`
  (word 7). The type stays private to `wall_crusher` (P2-16): 5d-1's EMP
  controller reaches `blend` and the state number only through F29.
- **T3 `CrusherBox`** (data block 0, 28 bytes): `min_offset: Vec3`,
  `max_offset: Vec3`, `player_crushed: bool` (word 6; writers 0 and 1).
- **Actor fields (R-view):** `partner` (+0x3C, Q-5-5) of the crusher pair;
  lifecycle bits 19 and 20 of the crusher: views `camera_running`, `player_caught` over `LifecycleFlags::{kind_latch_2, kind_latch}` (bits 19, 20; PS-1's neutral accessors, provisional, D-W5-8); the grille's presentation bits 23..20: view `grille_index` (main's `PresentationFlags` names no accessor for bits 23..20: plan check 5a-2 missing item); ids bits 31..21: main's `ActorIds::placement()` / `set_placement()` (the L1 demand, formerly pad6C_21, is met on main; 4a group 2's placement order, read by `count_props_with_id_below`); activity bit 12 (main's `ActivityFlags::drawn_this_frame`) read by
  the crusher; `variant` (behaviour bits 15..7).

## 4. Types

- **U1 T4 `LinkedSwitch`** and its two functions are U1's (5-0 N-3); this
  unit's five members name `const` parameters of the code's literals.
- **T4 `ShockPadSwitchParams { flag: GameFlag, shot: i32 }`** (N-4), two
  `const`s `CASTLE`, `WITCHYWORLD`.
- Bundles (K3): `SwitchSetsWorld` = U1's `SwitchWorld` + main's `CameraWorld + CutsceneWorld + EffectsWorld + TalkWorld + SoundWorld + FrameworkWorld` + 5d-1's tannoy service (P1-07: the crusher's switch calls `announce`; not on main, no `TannoyWorld` yet); `CrusherWorld` = that + `PhysicsWorld` (the scratch stand-ins `EffectsDemand`, `ContentCalls`, `PlayerQueries` do not exist on main).
- Messages used (names of their owners): `AFTER_LOOP` (0x3D),
  `MAP_LOADED` (0x49, 4a group 2's; P1-02), `SHOT` (0x40), `SHOT_END` (0xB; not in main's catalogue: `subsystems/camera/pod.rs` sends a raw `Message(11)` and `heal.rs` has a local `CANCEL`; plan check 5a-2 missing item: one catalogue constant), `ACTIVATED`. **Added** (P1-01, P1-03): 0x0C carries other meanings elsewhere, so it is a **module constant** of its receiver: `flight_pad_switch::messages::DEFER_QUERY` (0x0C: the receiver defers its loop message and replies 3); 0x0F is main's `Message::SKELETON_EXPLODED` (the grille itself explodes a skeleton, whose explosion sends 0x0F to its source marker: one meaning; plan check 5a-2 replaced P1-03's module constant formerly named REMOVE, the author's confirmation is asked); 0xB9 / 0xBA
  `CRUSHER_CAUGHT` / `CRUSHER_RELEASED` (one sender, the crusher; sent to
  actor 0x3EE) go into stage F's `Message`.
- Message hooks of the members that call U1 last reply with U1's result.

## 5. Functions

| Id | Original(s) | Rust item | Kind | Contract row | fixed/preferred |
|---|---|---|---|---|---|
| F1 | `chdrawbridgeswitches_entrypoint_0`, `_1`, `_2` | `bridge_switch_a_entry`/`_info`, `bridge_switch_b_…`, `relay_switch_…` (kind!) | pub | C22 | fixed (names preferred, Q-5a2-6) |
| F2 | `func_80800000_chdrawbridgeswitches`, `func_80800030_…` | merged into U1 F22 `bind_linked`, F23 `on_message_linked` | – | C1 | preferred |
| F3 | `func_808000D0`, `_128`, `_180` | `first_update_a`, `_b`, `_relay` (one line each: `bind_linked(…, &BRIDGE_A)`) | private hooks | C2 | preferred |
| F4 | `func_808000F4`, `_14C`, `_1B0` | `on_message_a`, `_b`, `_relay` | private hooks | C2 | preferred |
| F5 | `func_80800000_chperspexbox`, `chperspexbox_entrypoint_0` | `perspex_box::on_message`; `box_entry`/`box_info` | hook; pub | C3, C22 | fixed |
| F6 | `func_80800080_chperspexboxswitch`, `func_80800000_…`, `_entrypoint_0` | `perspex_box::switch_first_update`, `switch_on_message`; `switch_entry`/`switch_info` | hooks; pub | C4, C22 | fixed |
| F7 | `func_8080000C` (both TUs) | `shock_pad_switch::bind(world, actor, params: &ShockPadSwitchParams)` with `first_update_castle`, `first_update_witchyworld` | pub fn + thin hooks | C5 | preferred |
| F8 | `func_80800094` (both TUs) | `shock_pad_switch::on_message(…, message, argument, params) -> i32` with `on_message_castle`, `on_message_witchyworld` | pub fn + thin hooks | C6 | preferred |
| F9 | `chcastleshockpadswitch_entrypoint_0`, `chwitchyshockpadswitch_entrypoint_0` | `castle_entry`/`_info`, `witchyworld_entry`/`_info` | pub | C22 | fixed |
| F10 | `chfactoryflypad_entrypoint_0`, `_1` | `switch_entry`/`_info`, `pad_entry`/`_info` | pub | C22 | fixed |
| F11 | `func_80800018_chfactoryflypad`, `func_80800044_…` | `switch_first_update`, `switch_on_message` | hooks | C7 | fixed |
| F12 | `func_80800080_chfactoryflypad` | dropped: the pad's info names 4a group 1's empty hook | – | – | preferred |
| F13 | `func_80800088_chfactoryflypad`, `func_80800130_…` | `pad_on_activated`, `pad_on_message` | private; hook | C8 | fixed |
| F14 | `func_80800000_chfactorylinkgrill`, `func_8080006C_…`, `_entrypoint_0` | `link_grills::grille_first_update`, `grille_on_message`; `grille_entry`/`_info` | hooks; pub | C9, C22 | fixed |
| F15 | `func_80800124`, `func_80800150`, `_entrypoint_1` | `switch_first_update`, `switch_on_message` (N-3); `switch_entry`/`_info` | hooks; pub | C10, C22 | fixed |
| F16 | `func_808001B0_chfactorylinkgrill`, `_entrypoint_2` | `grate_first_update`; `grate_entry`/`_info` (update and message: 5a-1's `door::update`, `door::on_message`) | hook; pub | C11, C22 | fixed |
| F17 | `chfactorycrusher_entrypoint_0`, `_1` | `wall_crusher::entry`/`info`; `wall_crusher::switch::entry`/`info` | pub | C22 | fixed |
| F18 | `func_80800018_chfactorycrusher` | `first_update` | hook | C12 | fixed |
| F19 | `func_80800150_…` | `update` | hook | C13 | fixed |
| F20 | `func_80800580_…` | `on_message` | hook | C14 | fixed |
| F21 | `func_8080067C_…` | `draw` | draw hook | C15 | fixed |
| F22 | `func_808006CC_…` | `push_player_out(world, actor)` | private | C15 | preferred |
| F23 | `func_80800738_…` | `player_in_corridor(world) -> Option<Vec3>` | private | C16 | preferred |
| F24 | `func_80800800_…` | `crush_player(world, actor)` | private | C17 | preferred |
| F25 | `func_80800898_…` | merged: stage F `of_marker(partner)` (`partner_of`, one line) | private | C18 | preferred |
| F26 | `func_808008B8_…` | `place(world, actor, blend: f32)` | private | C19 | preferred |
| F27 | `func_808008F0_…` | `keep_player_between(world, actor)` | private | C20 | preferred |
| F28 | `func_80800984_…`, `func_808009BC_…` | `switch::first_update`, `switch::on_message` | hooks | C21 | fixed |
| F29 | – (5d-1's EMP controller, P2-16) | `wall_crusher::crusher_blend(world, crusher: ActorIndex) -> f32`, `set_crusher_blend(world, crusher, blend: f32)` (local word 7), `set_crusher_state(world, crusher, state: AnimationIndex)` (the actor's state number, as the controller's C stores it) | pub (5d-1 U3) | C13's fields | fixed |

Counting: F1 3, F2 2, F3 3, F4 3, F5 2, F6 3, F7 2, F8 2, F9 2, F10 2,
F11 2, F12 1, F13 2, F14 3, F15 3, F16 2, F17 2, F18 to F27 10, F28 2: 51
(F29 has no original).

## 6. The cut

| Module (mapping) | Functions | C lines |
|---|---|---|
| `interactables::drawbridge_switches` | 11 | 146 |
| `interactables::perspex_box` (two TUs) | 5 | 121 |
| `interactables::shock_pad_switch` (two TUs, N-4) | 6 | 186 |
| `interactables::flight_pad_switch` | 7 | 135 |
| `interactables::link_grills` | 8 | 150 |
| `interactables::wall_crusher` | 11 | 274 |
| `interactables::wall_crusher::switch` | 3 | 75 |

## 7. Idioms

- **N-3 members** are thin: a `const LinkedSwitch` of the code's literals
  and two one-line hooks; U1 F23 runs send, shot, library in the C's order.
- **K5** in C13: the partner is looked up again (by `partner`) after
  every call that can delete (`send_to_actor_id`); the C keeps the pointer
  for the frame: the lookup gives the same actor while nothing deletes it.
- C13's eased curves are `bt_core::math::scalar::remap_cosine_eased`; the
  closed position's shake is 4b-3's `start_shake_at` with 4b's
  `set_shake_range` (demand, P2-163).
- C6's yaw conversion: `pad_yaw as i32` is not the C's truncation of NaN
  and of values past ±2³¹: the stop point (O9).

## 8. Names

`bridge_switch_a` / `_b` / `relay_switch` (by role; the decomp's comment
guesses the castle's drawbridge and a laser grid: Q-5a2-6), `perspex_box`,
`ShockPadSwitch`, `CrusherWalls` (`open_position`, `closed_position`,
`blend`), `CrusherBox` (`player_crushed`), views `camera_running`,
`player_caught`, `grille_index`. Abbreviations: swit → switch, flypad →
flight pad.

## 9. For spec and adapter

- **Assembly checks** (the C is not the reply's source): the drawbridge,
  perspex and grill hooks' reply (U1's result left in `v0`); C7's and
  C21's U1 call with registers as received (the message and argument
  reach U1 unchanged if `a1`, `a2` are not reused before the call); C20
  (status `asm_review`: read its assembly before porting).
- **Oracle trials**: the crusher's cycle with the player in the corridor
  (health 1 and 2), the release through `SHOT_END`; a shock-pad switch
  bound with its flag set (the spawn without the effect) and pressed.
- **Adapter**: block words ↔ `ShockPadSwitch`, `CrusherWalls`; data block
  0 ↔ `CrusherBox` (six floats, the word).

## 10. Considered and rejected

- **The perspex box switch and the crusher's switch on `LinkedSwitch`**:
  the crusher's does no send and does not call the library on 7; the
  perspex switch fits with its shot (U1 F23 has the optional shot) and
  its first update adds `probe_floor` (two lines of its own).
- **One flight pad module function for both kinds' activation**: the
  switch has none.
- **The crusher's `in_corridor` writing through `&mut Vec3`**: the
  position is read only when inside: `Option<Vec3>`.

## 11. Open questions

- **Q-5a2-3 (5-0 N-3, against 5a-1's Q-5a1-6).** U1 offers `LinkedSwitch`
  with `bind_linked` and `on_message_linked`; this unit's five N-3
  members use them. 5a-1 planned its thirteen switches as hooks of their
  own. Options: (a) 5a-1's N-3 members (the arch grill's three, the slab's,
  the stations' two) become one-line calls when ported; (b) they stay as
  planned. Recommendation (a), provisional: the coordinator checks each
  against F23's order (send, shot, library).
  **Answered (2026-12-12, P1-16):** (a), with U1 T4's field
  `library_on_press: bool` (false for 5a-1's slab switch, 5d-4's HFP
  bridge switch and 5d-1's trash compactor switch); switches that do
  more than N-3 (5d-3's five, 5d-1's two) keep own hooks that call U1's
  steps.
- **Q-5a2-4 (P2-168, the descriptor's word 15).** The grille's and the dino
  switch's descriptors hold a text symbol (`_bsbtrot_entrypoint_10`,
  `_8`) where others hold a word with the top bit set; footwear holds
  `func_80104410`. Recommendation: the word is the descriptor's flag word,
  a value: the adapter reads it as a word, the spec does not call it.
  **Settled (2026-12-12, P3-10):** covered by W4 P2-168: the descriptor
  owners decide the slot; the word stays the flag word, a value.
- **Q-5a2-5 (message names).** 0x0C, 0x0F, 0xB9, 0xBA (above) and the
  ones of U3 to U8 have no name in any plan; working names by the
  receiver's use. The whole list: 0x0C `DEFER_QUERY`, 0x0F `REMOVE`,
  0xB9 `CRUSHER_CAUGHT`, 0xBA `CRUSHER_RELEASED` (U2); 0x99
  `ANIMATION_TABLE_QUERY` (U3); 0x39 `ANIMATION_EVENT` (U4); 0x0A
  `MUMBO_CAST`, 0x4B `MUMBO_SPELL`, 0x4C `SPELL_DONE`, 0xBB
  `MUMBO_PAD_FREE` (U5); 0x90 `SHATTER`, 0x1A `ABILITY_LEARNED`, 0x16
  `PARTY_SPLIT`, 0x17 `PARTY_JOINED` (U6); 0x20 `OPTION_EVENT` (U7);
  and 0x1F `PRE_DRAW`, which 5a-5 calls `AMMO_HINT` (one name is needed:
  every kind here answers 0x1F with its pre-draw). Recommendation: the
  coordinator merges them with the other groups' lists.
  **Answered (2026-12-12, P1-03):** by P1-01's rule: global in stage F's
  `Message`: 0x99, 0x39, 0x4B, 0x4C, 0x1A, 0x16, 0x17, 0xB9, 0xBA (one
  meaning each); 0x1F is 4a group 1's `PRE_DRAW`, 0x20 4d L4's
  `OPTION_EVENT`, 0x90 4d L5's `EXPLODED` (the move pads and Area 51's
  gate read the reply marker as the exploder: the same meaning, so no
  `SHATTER`); module constants: `flight_pad_switch::messages::DEFER_QUERY`
  (0x0C), `link_grills::messages::REMOVE` (0x0F),
  `mumbo_pad::messages::{MUMBO_CAST, MUMBO_PAD_FREE}` (0x0A, 0xBB; 5d-2's
  power huts import `MUMBO_CAST`).
- **Q-5a2-6 (names the code does not give).** The three drawbridge
  switches: `bridge_switch_a`, `bridge_switch_b`, `relay_switch`; the
  author may know the objects.
  **Answered (2026-12-12, P2-22):** the provisional names stay; the
  author renames them at will.

## 12. Checks

Read in full: the eight TUs; U1; 5a-1's `door.md` (the builders this
unit's grate calls). L1: the bytes touched are named above (one demand:
ids bits 31..21). O3 none; O6: C1's undefined reply (§9); O7: F7, F8
(the N-4 pair: same order in both); O9: C6; O13 none. Compiled (`cargo
check`).

## Decision round 5a (2026-12-19, provisional)

Decided provisionally by the coordinator (the author's rule of 2026-12-19); rows in `claude-workspace/wave5/coord/plancheck/DECISIONS_5A_DRAFT.md`. Where this section and the text above differ, this section holds.

- **Order (D-W5-33).** Before this unit: U1, 5a-1 `door` (`make_yaw`), PS-1, PS-2.
- **A2 (D-W5-12).** 0x0F is `Message::SKELETON_EXPLODED` (the catalogue wins over P1-03's `REMOVE`).
- **A7 (D-W5-20).** The crusher switch calls `tannoy::announce` directly (PS-2 brings it from 5d-1); no service trait.
- **0x0B (D-W5-10).** `Message::SHOT_END` from PS-1; `CRUSHER_CAUGHT`, `CRUSHER_RELEASED` stay this unit's additions.
- **Flag names (D-W5-8, D-W5-9).** PS-1 (a pre-step before the group units) adds the neutral accessors by storage: lifecycle bit 20 `LifecycleFlags::kind_latch`, bit 19 `kind_latch_2` (main's `ambient_alternate` and `loop_volume_raised` become the effects kinds' private views), bit 24 `lifecycle_bit_24`, bits 28..27 the setter `set_controller`; ids bits 8..0 `ActorIds::kind_value` (no longer K0c's); presentation bits 23..20 `PresentationFlags::kind_index`, bit 2 `presentation_bit_2`; behaviour bit 29 `BehaviourFlags::kind_behaviour_bit_29`; the marker word +0x28 bits 12 and 13 `marker_bit_12`, `marker_bit_13`; the marker +0x18 bits 20..17 `contact_kind` (each with its setter). Where this plan calls one of them "not on main", "missing", "W-3" or "K0c adds it", PS-1 holds; each kind wraps the accessor in its private view by meaning. Bits main names after a framework decider keep main's name (territory 17 `cutscene_only`, behaviour 30 `talk_latched`, lifecycle 16 `visible`); the kind's view wraps them.
- **Message 0x0B (D-W5-10).** `Message::SHOT_END`, added by PS-1 (with `pod.rs`'s literal and `heal.rs`'s local `CANCEL` pointed at it). Where this plan says it is not in the catalogue, PS-1 holds.
- **Shared up-calls (D-W5-19).** PS-2 adds to the owner traits, with the stubs of every implementor: `SoundWorld::{set_default_sound, set_default_volume, set_default_pitch, play_sound_list, play_sound_with_pitch_and_volume, play_packed_sound, play_packed_positional_sound, play_sound_script, play_positional_sound_muffled, play_positional_sound_muffled_underwater, set_source_position, set_source_audible_range, stop_source}`, `ModelRenderWorld::{set_extra_scale, set_fade_color}`, `ViewWorld::{current_view_rotation, current_view_sees_sphere}`, `SessionWorld::unlock_frontend_entry`, and 5d-1's `tannoy::announce` with `TannoyWorld` (D-W5-20). Where this plan calls one of them missing, plans an R-up for it in this unit, or names it as if it were on main, PS-2 holds and this unit uses PS-2's name.
