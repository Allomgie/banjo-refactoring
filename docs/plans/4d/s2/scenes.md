# Plan: rides, talking, waiting and the split-up — `actors::player::states::{ride, talk, silo_wait, jiggy_dance, timeout, split_up}` (S2 unit 6; from `bs/ride.c`, `bs/talk.c`, `bs/silowait.c`, `bs/jig.c`, `bs/timeout.c`, `bs/splitup.c`; decomp dd255b2)

The group's progress note, cut and questions are in `crouch_cluster.md`
(U1). Byte views and handles: Q-4dS2-1 (P1-02: 4c-3's
`StateScratch::byte` / `set_byte`), Q-4dS2-2 (a) (P2-146); ROM tables'
types: Q-4dS2-9 (U3, P2-147); interrupt codes: Q-4dS2-7 (U2, P1-04); flag
names: Q-4dS2-12 (U4, P1-05). All answered 2026-11-18.

## 1. Summary

Six TUs, one module each (the mapping's), fifteen states that hand the
player to something else: four rides on a vehicle actor (0x7C the
generic ride whose animation follows the vehicle's speed, 0x12A the ride
whose animation interrupts choose from a ROM table, 0xB7 the hand cart,
0x12B the flying saucer with its first-person aiming); talking (0x3C);
the silo wait (0x42); the two jiggy dances (0x44 with the jigsaw actor,
0x34 the dance after it); the two time-out states (0x53, 0x0D, which
warp back to the stored return map); the split-up (0xB9 Banjo, 0xBA
Kazooie, 0xB8 the hand-over) and its two recoils (0x69, 0x6A). No family
memory; the up-calls into wave 5 (the hand cart, the flying saucer, the
jigsaw dance) and the collectibles are §11 of U1.

## 2. Contract (ids C)

Common to every row: the hooks take `(world, player)`; one `set_state`
per update (C3, C10, C14 and C24's interrupts set it themselves, as the
original: one call per path); **no stop point**, **no random draw**, no
wrap. "[D]" marks a K&R call whose missing player the port passes
(category D: the register still holds it).

| Id | Original(s) (callers) | Reads / writes | Calls | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `func_80800000_bsride` (the four ride enters, each [D]) | r the handover word; w word 0 (the vehicle's marker) | vehicle := kit `first_of_id(word_7c, no cursor)`; **none → panic** (the original reads the first word through NULL: category D); word 0 := its marker; target speed 0; `set_casts_shadow(0)`; collision mode 8; `set_modes(1, 1, 3, 7)`; `EggSelection::set_option(NO_CYCLE, true)` | none | – | none | word_7c: an actor id | – | – |
| C2 | `func_8080008C_bsride` (C4, C5 [D], C9, C17 exits), `func_808000F0_bsride` (C3) | w word 0 := 0 | `_8C`: word 0 := 0; `set_option(NO_CYCLE, false)`; `set_casts_shadow(1)`; collision mode 1; `Roll::set_ideal(0)`; `Pitch::set_ideal(0)`. `_F0`: `PlayerHandover::set_word_7c(0)`, then `_8C` | none | – | none | – | – | `int` results without `return`: none (no caller reads them) |
| C3 | `func_8080011C_bsride`, `func_8080066C_bsride` (0x7C's and 0xB7's interrupt; C9's fallback) | r interrupt id | 0x28 → C2 `_F0`, `set_reply(2)`; else `answer_interrupt` | none | – | none | any id | – | – |
| C4 | `func_8080018C_bsride`, `func_808001CC_bsride` (row 0x7C `RIDE`) | w the scratch floats 0 to 2 (the vehicle's previous position, as the player's) | enter: C1 [D]; `play_loop_smooth(0x256, 0.9)` [D: the duration as float bits]; floats 0..2 := position [D: `Position::get` into the scratch]. Update: delta := position − previous; previous := position; duration := `remap_clamped(length(delta) / frame delta, 0, 2000, 0.9, 0.22)`; controller duration; word 0 = 0 → FALL (0x2F) | none | – | none | a frame delta of 0 gives an infinite speed (the remap clamps: 0.22), as the original | – | – |
| C5 | `func_8080016C_bsride`, `func_808005B8_bsride` (0x7C's and 0xB7's exit) | – | C2 `_8C` [D: without the player] | none | – | none | – | – | – |
| C6 | `func_808004D8_bsride`, `func_80800524_bsride`, `func_808004AC_bsride` (row 0x12A `RIDE_SCRIPTED`) | r, w word 1 (the pose) | enter: C1 [D]; `play_loop_smooth(0x281, 0.7)` [D: float bits]; `set_scale(1.35)`; word 1 := 0. Update: word 1 = 1 and stopped → the same loop, word 1 := 0; word 0 = 0 → FALL. Exit: `set_scale(1.0)`, C2 `_8C` | none | – | none | – | – | `int` result: none |
| C7 | `func_808002A0_bsride` (0x12A's interrupt) | r interrupt id, T1 (ROM), the controller, word 1; w the controller, word 1 | the first row whose id equals the interrupt (rows up to the id 0): same := the controller's animation is the row's; `rearm` := row pose 1 and word 1 = 0; `follow` := row pose 1 and word 1 = 1 and (the row waits and the trigger time < the controller's timer); `plain` := row pose 0 and word 1 = 0. `rearm` or (`plain` and not same) or `follow` → reset, index, duration, loops → playback 2, else playback 1 and subrange 0..end; start; pose 1 → `play_step_cycle(1.0)`; word 1 := row pose. Then `set_reply(2)` (matched, whether or not it played). No row → C3 | none | – | none | each row of T1; an id outside T1; word 1 = 0, 1 | the table ROM | – |
| C8 | `func_808005D8_bsride`, `func_8080060C_bsride` (row 0xB7 `RIDE_HAND_CART`) | r word 0 | enter: C1 [D]; `play_loop_smooth(0x83, 1.8)` [D: float bits]. Update: word 0 not 0 → controller `set_animation_timer(hand_cart_pump_time(vehicle))` (R-up, wave 5), else FALL | none | – | none | – | – | – |
| C9 | `func_808006D0_bsride` (C10, C11) | w word 1 (the saucer's aiming mode) **first** | word 1 := mode; 1: `set_first_person(OFF)`, by slot `set_shown_in_own_view(slot, 1)` (4c-1's wrapper); 2: `FirstPerson::set_follows_body(0)`, `set_options(0xF, true)`, `set_first_person(ACTIVE)`, flag 0x24 set; 0: `set_first_person(OFF)`, `set_options(0xF, false)`, flag 0x2E clear; others: nothing | none | – | none | 0, 1, 2 (callers' literals) | – | `int` result: none |
| C10 | `func_80800798_bsride` (0x12B's interrupt) | r interrupt id, word 1 | 0x28 → C2 `_F0`, `set_reply(2)`; 0x4B → word 1 = 2 ? C9(1) : C9(2), `set_reply(2)`; else `answer_interrupt` | none | – | none | – | – | – |
| C11 | `func_80800878_bsride`, `func_80800904_bsride`, `func_8080084C_bsride` (row 0x12B `RIDE_FLYING_SAUCER`) | r word 0, 1 | enter: C1 [D]; `play_loop_smooth(0x481, 0.83)` [D: float bits]; `set_modes(1, 1, 3, 7)`; target 0; `set_casts_shadow(0)`; collision mode 6; word 1 := 0; C9(1). Update: word 1 = 2 → flag 0x2E set; word 0 not 0 → `steer_flying_saucer(vehicle, the controller's timer)` (R-up), else FALL. Exit: C9(0), C2 `_8C` | none | – | none | – | – | – |
| C12 | `bstalk_entrypoint_0`, `_1`, `_2`, `_4` (row 0x3C `TALK`) | r, w word 0 (the dialog continues) | enter: reset, `apply_look_animation` [D: the controller without the player], playback 2, start; yaw := `yaw_towards_point(position, talk_target)`, `None` → 0.0 (the original stores 0.0) [D: the yaw through an `s32` local: bits]; yaw ideal; animation update mode 1; yaw update mode 1; turn mode 3; physics mode 2; target 0; word 0 := 1. Update: next := word 0 = 0 ? 1 : 0; word 0 := 0. Exit: nothing. Interrupt: 8 → word 0 := 1, `set_reply(2)`; else `answer_interrupt` | none | – | none | – | – | – |
| C13 | `func_8080003C_bssilowait`, `func_80800120_bssilowait`, `func_80800000_bssilowait` (row 0x42 `SILO_WAIT` enter, update, exit) | – | enter: `play_loop(0x6F, 5.5)`; `set_modes(1, 1, 3, 6)`; target 0; `set_velocity(None)`; gravity 0; terminal 0; `ControlMaskStack::push(0x33)`; `set_shadow_enabled(0)`. Update: nothing. Exit: `set_shadow_enabled(1)`; `pop`; `reset_gravity`; `reset_terminal_velocity` | none | – | none | – | – | `int` results: none |
| C14 | `func_808000D0_bssilowait` (0x42's interrupt) | r interrupt id | 0x90 → `set_state(1)`, `set_reply(2)`; else `answer_interrupt_later` | none | – | none | – | – | – |
| C15 | `bsjig_entrypoint_1`, `_3` (row 0x44 `JIGGY_DANCE_HELD` enter, update) | w words 0 (the beats), 1 (another jiggy of the world collected) | enter: reset, smooth off, 0x2E, 4.3, playback 1, start; yaw ideal := `yaw_to_view`; `set_modes(1, 1, 3, 2)`; target 0; word 1 := `collected_in_world(1, current_level)` ≠ 0 (R-up); `start_track_at(5)` [D: a second argument the callee does not take: dropped]; `set_state_camera(9)`; `Letterbox::start_opening(player_pane, 2)`; expression 1; `play_voice(0x422, 1.0)`; flags 7, 0x0F clear; `disable_marker_collision`; `signal_jiggy_dance(of_marker(dance_jiggy), 1)` (none → panic: category D); word 0 := 0. Update: yaw ideal := `yaw_to_view`; at 0.6502 `play_squawk`; at 0.835 word 0 += 1, `play_voice(0x434, 1.3)`; at 0.94 `play_voice(0x3EA, 1.0)`; stopped → word 1 ? 0x34 : 1; `defer_call(C16, slot)`; set state | none | – | none | `dance_jiggy` none or some | – | – |
| C16 | `bsjig_entrypoint_2` (C15's deferred call) | – | player := `Players::get(slot)` [D: the slot arrives in the register; the port takes it as the argument]; `dance_jiggy` some → `signal_jiggy_dance(of_marker(it), 4)` | none | – | none | – | – | – |
| C17 | `bsjig_entrypoint_4` = `PlayerStatesWorld::jiggy_dance_cancel` (4c-3's `func_800A046C`; C18) | r, w `dance_jiggy` | `dance_jiggy` [D] some → `signal_jiggy_dance(of_marker(it), 5)`, `set_dance_jiggy(0)` | none | – | none | – | – | – |
| C18 | `bsjig_entrypoint_5` (0x44's exit) | – | C17 [D]; expression 0; `clear_forced_camera`; `Letterbox::start_closing(player_pane, 2)`; `enable_marker_collision`; `ControlLocks::announce_again` | none | – | none | – | – | `int` result: none |
| C19 | `bsjig_entrypoint_9`, `_10`, `_8` (row 0x34 `JIGGY_DANCE` enter, update, exit) | w word 2 (entered from 0x44) | enter: word 2 := previous state = 0x44; flag 0x1A clear; reset, 0x282, 3.6, playback 1, start; yaw ideal := `yaw_to_view`; `set_modes(1, 1, 3, 2)`; target 0; `start_track_at(0x1B)`; `set_state_camera(9)`; `start_opening(player_pane, 2)`; expression 1; `play_voice(0x422, 1.0)`; `disable_marker_collision`. Update: at 0.59 or 0.84 [D: float bits] → `play_voice_with_volume(0x3EA, 1.0, 30000)`; stopped → 1. Exit: `enable_marker_collision`; expression 0; `clear_forced_camera`; `start_closing(player_pane, 2)`; `announce_again` (C18 without C17, in another order) | none | – | none | – | – | `_10`'s result (`set_state`'s): none; word 2 is read by no function of the game (kept: the scratch persists, §5.3) |
| C20 | `bsjig_entrypoint_7` (both dances' interrupt) | r interrupt id | 0x26 → `answer_interrupt`; else `answer_interrupt_later` | none | – | none | – | – | – |
| C21 | `bsjig_entrypoint_0` (no caller in the game) | – | state = 0x44 | none | – | none | any state | – | – |
| C22 | `bstimeout_entrypoint_0`, `_1`, `_2` (row 0x53 `TIMEOUT`) | – | enter: `play_once_smooth(0x77, 3.2)`; `set_modes(1, 1, 3, 2)`; target 0; `force_camera(10)`; yaw ideal := `yaw_to_view` + 35; `set_death_camera_height(dynamic_camera_of, 80)`; `start_track_if_free(0x17)`; expression 1; `disable_marker_collision`. Update: at 0.0625 `close_eyes`; at 0.18 `play_voice_with_volume(0x3EB, 1.0, 18000)`; at 0.8421 `EyeBlink::open(0, 0.3)`, `open(1, 0.3)`; at 0.84 `return_to_map` (4b-1). Exit: `open_eyes` [D]; `clear_forced_camera` | none | – | none | – | – | – |
| C23 | `bstimeout_entrypoint_4`, `_5`, `_6` (row 0x0D `TIMEOUT_WAIT`) | – | enter: reset, `apply_look_animation` [D], playback 2, start; `set_modes(1, 1, 3, 7)`; target 0; `force_camera(10)`; yaw `yaw_to_view` + 35; death camera height 80; `start_track_if_free(0x17)`; `disable_marker_collision`; step timer 0 := 2.9 [D: float bits]. Update: `count_down(0)` reaches zero → `return_to_map`. Exit: expression 0; `clear_forced_camera`; `Music::stop_all_tracks` | none | – | none | – | – | `int` results: none |
| C24 | `bssplitup_entrypoint_0`, `_1`, `_2` (row 0xB9 `SPLIT_UP_BANJO`) | – | enter: `set_transformation(0xA)`; `set_backpack_pose(3)`; `play_once_smooth(0xA2, 2.2)`; `set_modes(1, 1, 3, 2)`; `set_target_velocity(None)`; `set_velocity(None)`. Update: stopped [D] → 1, and `Players::main` ≠ the slot → `set_control_lock(2)`. Exit: `set_duo_state(3)`; next ≠ 0x5A → `show_first_time_text(0x4F5, 0xC)` (L3, interface §5.2.1) | none | – | none | main and not main | – | `int` result: none |
| C25 | `func_8080012C_bssplitup` (C26) | w word 0 := phase **first** | 1: `play_once_smooth(0xA3, 2.2)`, `set_modes(1, 1, 3, 2)`, target velocity none, velocity none, `play_voice_with_volume(0x4592, 1.0, 28000)`; 2: point := position; kit `actors_of_id_within(0x156, 2, point, 800, distance_squared)`; point := the first's position (**none → panic**: the original reads an unset local, category D); `GotoMove::reset`, `set_destination(point)`, `set_duration((0.51 − the animation timer) × 2.2)`, `start_goto`; `leave_at(0xB, point)`; 3: physics mode 2; others: nothing | none | – | none | phase 1 to 3 | – | the kit's second find writes the next stack word (the porter reads which local from the assembly) |
| C26 | `bssplitup_entrypoint_4`, `_5`, `_6` (row 0xBA `SPLIT_UP_KAZOOIE`) | r word 0 | enter: `set_transformation(0xB)`; `set_bytes_54(0, 0)`; `reload_model`; `Stick::set_three_zones`; word 0 := 0; C25(1). Update: 1: at 0.05 [D: bits] → C25(2); 2: at 0.51 [D: bits] → C25(3); 3, others: nothing; stopped → 0xBB, and not main → `set_control_lock(2)`. Exit: `set_duo_state(3)`; `park_member(slot)` | none | – | none | – | – | – |
| C27 | `bssplitup_entrypoint_8`, `_9`, `_10` (row 0xB8 `SPLIT_UP_HANDOVER`) | – | enter: `play_loop_smooth(0x6F, 5.5)` [D: bits]; `set_modes(1, 1, 3, 2)`; target velocity none; velocity none; step timer 0 := 0.1 [D: bits]. Update: `count_down(0)` reaches zero → `split_up` (4c-1), next 0xB9. Exit: nothing | none | – | none | – | – | – |
| C28 | `bssplitup_entrypoint_12`, `_16` (rows 0x6A, 0x69 enter), `_13`, `_17` (updates), `_14`, `_18` (exits) | – | enter: `play_once(animation, 0.8)` (back 0x296, forward 0x292); `set_modes(1, 1, 3, 2)`; target velocity none; `set_horizontal_velocity(yaw', 800)` with yaw' := `normalize_degrees(yaw + 180)` (back) or yaw (forward); expression 1; `play_voice_with_volume(0x3EA, 1.0, 28000)`. Update: stopped [D in `_17`] → 1. Exit: expression 0 | none | – | none | – | – | – |
| C29 | getters: `bsride_entrypoint_0` to `_3`, `bstalk_entrypoint_3`, `bssilowait_entrypoint_0`, `bsjig_entrypoint_6`, `_11`, `bstimeout_entrypoint_3`, `_7`, `bssplitup_entrypoint_3`, `_7`, `_11`, `_15`, `_19` | – | – | none | interrupt entries: rides C3, C7, C3, C10; talk C12; silo C14; dances C20; time-outs, split-ups `func_80099AA8`; recoils `func_80099B94` | none | script 0..3 | `Call::address_of` | – |

Bugs and quirks (category D unless said): the K&R calls listed in the
rows (C1's four callers, C5, C12, C16 to C18, C22 to C24, C28); the
float bits (C4, C6, C8, C11, C19, C23, C26, C27); C15's extra argument to
`start_track_at` (bt_audio's wrapper takes the track only); C1 and C15
read through a null actor or marker (panics); C25's find writes up to
two results into one local (the porter confirms from the assembly that
the second lands in the unused first word of the point array; then
unobservable). C7: a matched row replies 2 even when nothing plays.

Exceptions: O6: none. O7: C9 and C25 write the word first (the
original's order). O8, O9: none.

## 3. State (ids T)

| TU | Original | Becomes |
|---|---|---|
| ride | +0x15C word 0 (the vehicle's marker), +0x160 word 1 (0x12A: the pose; 0x12B: the aiming mode), +0x16C to +0x174 floats 0..2 (0x7C: the previous position) | `ride_vehicle(scratch) -> Option<MarkerId>`, `set_ride_vehicle` (Q-4dS2-2 (a): `MarkerId`+1, 0 none); `ride_pose(_mut)`, `saucer_mode(_mut)` (two views of word 1); `ride_previous_position`, `set_ride_previous_position` (Vec3 over floats 0..2) |
| talk | +0x15C word 0 | `talk_continues(_mut)` |
| silowait | none | – |
| jig | +0x15C word 0 (beats), +0x160 word 1 (to 0x34), +0x164 word 2 (from 0x44) | `dance_beats`, `dance_goes_on`, `dance_after_held` (+ `_mut`) |
| timeout | none (step timer 0) | – |
| splitup | +0x15C word 0 (Kazooie's phase) | `split_phase(_mut)` |

**T1 [fixed]** `RIDE_ANIMATIONS: [RideAnimation; 8]` (`D_808009D0_bsride`,
ROM, read at start as U3's tables, Q-4dS2-9): `RideAnimation { interrupt:
i16, animation: i16, duration: f32, loops: u8, waits: u8, pose: u8, pad:
u8, subrange_end: f32, trigger_time: f32 }` (the decomp's `Mass47Ride`,
fields named by use; the last row's id 0 ends the search).

## 4. Types (ids T)

T1 above. No other new type: `MarkerId`, `ActorIndex`, `CameraRef`,
`GameFlag`, `TransformationId`, `DuoState`, `ControlLock`,
`ControlMask`, `FirstPersonMode`, `EggOptions`, `CollisionMode` are their
owners'.

## 5. Functions (ids F)

| Id | Original(s) | Rust item | Kind | Contract | |
|---|---|---|---|---|---|
| F1 | `func_80800000_bsride` | `fn attach_to_vehicle<W>(world, player)` | ported (K&R definition) | C1 | preferred |
| F2 | `func_8080008C_bsride` | `fn detach_from_vehicle<W>(world, player)` | ported | C2 | preferred |
| F3 | `func_808000F0_bsride` | `fn leave_vehicle<W>(world, player)` | ported | C2 | preferred |
| F4 | `func_8080011C_bsride`, `func_8080066C_bsride` | `ride_interrupt` (both aliases) | merged: duplicates | C3 | fixed |
| F5 | `func_8080016C_bsride`, `func_808005B8_bsride` | `ride_exit` (both aliases) | merged: duplicates | C5 | fixed |
| F6 | `func_8080018C_bsride`, `func_808001CC_bsride` | `ride_enter`, `ride_update` | ported | C4 | fixed |
| F7 | `bsride_entrypoint_0` | `ride_hook` | ported (getter) | C29 | fixed |
| F8 | `func_808002A0_bsride` | `ride_scripted_interrupt` | ported | C7 | fixed |
| F9 | `func_808004AC_bsride`, `func_808004D8_bsride`, `func_80800524_bsride` | `ride_scripted_exit`, `_enter`, `_update` | ported | C6 | fixed |
| F10 | `bsride_entrypoint_1` | `ride_scripted_hook` | ported (getter) | C29 | fixed |
| F11 | `func_808005D8_bsride`, `func_8080060C_bsride` | `ride_hand_cart_enter`, `_update` | ported | C8 | fixed |
| F12 | `bsride_entrypoint_2` | `ride_hand_cart_hook` | ported (getter) | C29 | fixed |
| F13 | `func_808006D0_bsride` | `fn set_saucer_mode<W>(world, player, mode: u32)` | ported | C9 | preferred |
| F14 | `func_80800798_bsride` | `ride_flying_saucer_interrupt` | ported | C10 | fixed |
| F15 | `func_8080084C_bsride`, `func_80800878_bsride`, `func_80800904_bsride` | `ride_flying_saucer_exit`, `_enter`, `_update` | ported | C11 | fixed |
| F16 | `bsride_entrypoint_3` | `ride_flying_saucer_hook` | ported (getter) | C29 | fixed |
| F17 | `bstalk_entrypoint_0`, `_1`, `_2`, `_4` | `talk_enter`, `talk_update`, `talk_exit`, `talk_interrupt` | ported | C12 | fixed |
| F18 | `bstalk_entrypoint_3` | `talk_hook` | ported (getter) | C29 | fixed |
| F19 | `func_80800000_bssilowait`, `func_8080003C_bssilowait`, `func_808000D0_bssilowait`, `func_80800120_bssilowait` | `silo_wait_exit`, `_enter`, `_interrupt`, `_update` | ported | C13, C14 | fixed |
| F20 | `bssilowait_entrypoint_0` | `silo_wait_hook` | ported (getter) | C29 | fixed |
| F21 | `bsjig_entrypoint_0` | `pub fn is_jiggy_dance_held(state: PlayerStateId) -> bool` | ported (no caller in the game; the overlay exports it) | C21 | preferred |
| F22 | `bsjig_entrypoint_1`, `_3` | `jiggy_dance_held_enter`, `_update` | ported | C15 | fixed |
| F23 | `bsjig_entrypoint_2` | `fn follow_jiggy_dance<W>(world, slot: i32)` (the deferred call's `fn(&mut W, i32)`) | ported [D] | C16 | preferred |
| F24 | `bsjig_entrypoint_4` | `pub fn cancel_jiggy_dance<W>(world, player)` (what `PlayerStatesWorld::jiggy_dance_cancel` forwards to) | ported (K&R definition) | C17 | fixed |
| F25 | `bsjig_entrypoint_5` | `jiggy_dance_held_exit` | ported | C18 | fixed |
| F26 | `bsjig_entrypoint_6` | `jiggy_dance_held_hook` | ported (getter) | C29 | fixed |
| F27 | `bsjig_entrypoint_7` | `jiggy_dance_interrupt` | ported | C20 | fixed |
| F28 | `bsjig_entrypoint_8`, `_9`, `_10` | `jiggy_dance_exit`, `_enter`, `_update` | ported | C19 | fixed |
| F29 | `bsjig_entrypoint_11` | `jiggy_dance_hook` | ported (getter) | C29 | fixed |
| F30 | `bstimeout_entrypoint_0`, `_1`, `_2` | `timeout_enter`, `_update`, `_exit` | ported | C22 | fixed |
| F31 | `bstimeout_entrypoint_3` | `timeout_hook` | ported (getter) | C29 | fixed |
| F32 | `bstimeout_entrypoint_4`, `_5`, `_6` | `timeout_wait_enter`, `_update`, `_exit` | ported | C23 | fixed |
| F33 | `bstimeout_entrypoint_7` | `timeout_wait_hook` | ported (getter) | C29 | fixed |
| F34 | `bssplitup_entrypoint_0`, `_1`, `_2` | `split_up_banjo_enter`, `_update`, `_exit` | ported | C24 | fixed |
| F35 | `bssplitup_entrypoint_3` | `split_up_banjo_hook` | ported (getter) | C29 | fixed |
| F36 | `func_8080012C_bssplitup` | `fn set_split_phase<W>(world, player, phase: u32)` | ported (K&R definition) | C25 | preferred |
| F37 | `bssplitup_entrypoint_4`, `_5`, `_6` | `split_up_kazooie_enter`, `_update`, `_exit` | ported | C26 | fixed |
| F38 | `bssplitup_entrypoint_7` | `split_up_kazooie_hook` | ported (getter) | C29 | fixed |
| F39 | `bssplitup_entrypoint_8`, `_9`, `_10` | `split_up_handover_enter`, `_update`, `_exit` | ported | C27 | fixed |
| F40 | `bssplitup_entrypoint_11` | `split_up_handover_hook` | ported (getter) | C29 | fixed |
| F41 | `bssplitup_entrypoint_12`, `_16` | `recoil_back_enter`, `recoil_forward_enter` over `fn start_recoil<W>(world, player, animation: i32, backwards: bool)` | ported: two entries over one helper (copies that differ: the animation, the direction) | C28 | fixed |
| F42 | `bssplitup_entrypoint_13`, `_17` | `recoil_update` (both aliases) | merged: duplicates (`_17`'s [D] call is the same) | C28 | fixed |
| F43 | `bssplitup_entrypoint_14`, `_18` | `recoil_exit` (both aliases) | merged: duplicates | C28 | fixed |
| F44 | `bssplitup_entrypoint_15`, `_19` | `recoil_back_hook`, `recoil_forward_hook` | ported (getters) | C29 | fixed |

75 functions: 67 ported, 8 merged into 4 (F4, F5, F42, F43); none split,
deferred or dropped. Planned helper without an original: `start_recoil`.
No caller in the game: `bsjig_entrypoint_0` (F21, ported: an exported
entry). The two dances' exits (F25, F28's `_8`) are copies in another
order (and F25 cancels first): two hooks (O7). The two time-out enters
(F30, F32) differ in six calls: two hooks.

Thin hooks: `timeout_interrupt`, `timeout_wait_interrupt`,
`split_up_banjo_interrupt`, `split_up_kazooie_interrupt`,
`split_up_handover_interrupt` (`func_80099AA8`: `answer_interrupt_later`),
`recoil_interrupt` (`func_80099B94`).

World: one bundle per module: `PlayersState` + `StateMachineWorld` +
`PlayerInputWorld` + `PlayerStatesWorld` (S2's `jiggy_dance_cancel`) +
4c's movement (collision mode, physics, roll, pitch, goto), appearance
(face, eyes, model scale, shadow, backpack pose, look animation),
effects (voices, step cycle), common state (`casts_shadow`,
`talk_target`, `dance_jiggy`, `bytes_54`), handover, abilities (egg
options, first person), control (`ControlMaskStack`, `ControlLocks`),
party (4c-1: `Players::main`, `get`, `set_transformation`, `reload_model`,
`set_duo_state`, `split_up`, `park_member`, `leave_at`, by-slot
`set_shown_in_own_view`) + `CameraWorld` (4b-3's `set_state_camera`,
`force_camera`, `clear_forced_camera`, `player_pane`,
`dynamic_camera_of`; L1's `set_death_camera_height`) + `DialogWorld`
(L3's `show_first_time_text`) + `TransitWorld` (4b-1's `return_to_map`) +
`LevelWorld` (`current_level`) + the kit (4a-3's `first_of_id`,
`actors_of_id_within`) + the framework (`of_marker`) + `MinigameWorldS2`,
`CollectiblesWorldS2` (R-up, U1 §11) + R-lower: bt_audio `Music`
(`start_track_at`, `start_track_if_free`, `stop_all_tracks`), bt_render
`Letterbox`, `AnimationController::set_animation_timer`, bt_core vectors
and `remap_clamped`, `normalize_degrees`.

## 6. The cut

Six files: `states/ride.rs` (F1 to F16), `talk.rs` (F17, F18),
`silo_wait.rs` (F19, F20), `jiggy_dance.rs` (F21 to F29), `timeout.rs`
(F30 to F33), `split_up.rs` (F34 to F44). Longest: C7 (42 lines of C):
a `find` over T1 and one `if`; C9 (24) a `match`.

## 7. Idioms

- C7: `RIDE_ANIMATIONS.iter().take_while(|row| row.interrupt != 0).find(...)`;
  the three conditions as named `bool`s.
- The vehicle's handle: `Option<MarkerId>` in the word (0 none); C4, C6,
  C8 and C11 test `is_none()` for FALL.
- C15's deferred call: `defer_call(world, player, follow_jiggy_dance::<W>,
  i32::from(slot))`.
- `yaw_towards_point(..).unwrap_or(0.0)` (C12).

## 8. Names (ids N)

| Original | Name | |
|---|---|---|
| N1 the TUs | the mapping's modules | fixed |
| N2 the states | U1 §8 N6: `RIDE` 0x7C, `RIDE_SCRIPTED` 0x12A, `RIDE_HAND_CART` 0xB7, `RIDE_FLYING_SAUCER` 0x12B, `TALK` 0x3C, `SILO_WAIT` 0x42, `JIGGY_DANCE_HELD` 0x44, `JIGGY_DANCE` 0x34, `TIMEOUT` 0x53, `TIMEOUT_WAIT` 0x0D, `SPLIT_UP_BANJO` 0xB9, `SPLIT_UP_KAZOOIE` 0xBA, `SPLIT_UP_HANDOVER` 0xB8, `SPLIT_UP_RECOIL_FORWARD` 0x69, `SPLIT_UP_RECOIL_BACK` 0x6A | preferred |
| N3 T1's fields | `loops`, `waits`, `pose` (the decomp's `unk_8`, `unk_9`, `unk_A`) | preferred |
| N4 interrupt codes 8, 0x26, 0x28, 0x4B, 0x90, T1's 0x74 to 0x7A | 4c-3's `InterruptId` (Q-4dS2-7) | preferred |
| N5 flags 0x07, 0x0F, 0x1A, 0x24, 0x2E | 4c-2's `PlayerFlagId`, declared by 4c-2 with S2's (P) names (Q-4dS2-12, P1-05) | preferred |

## 9. For the specification and the adapter

- Stubs: the kit's finds, the vehicle's up-calls (`hand_cart_pump_time`
  returns a chosen time), `collected_in_world`, `signal_jiggy_dance`
  (records the signals), the camera and dialog services, `return_to_map`,
  `split_up`, `leave_at`, `park_member`.
- Special values: the vehicle present and gone; every T1 row with word 1
  0 and 1, with the animation the row's and another, before and after
  the trigger time; an interrupt not in T1; the saucer modes 0, 1, 2 and
  0x4B from each; `dance_jiggy` none (C16, C17: no signal) and some;
  `collected_in_world` 0 and 1; the main player and another (C24, C26);
  next 0x5A and another (C24's exit); split phases 1 to 3; a frame delta
  of 0 (C4).
- Threshold bands: each animation mark; C22's 0.84 and 0.8421 in one
  frame; the step timers' last frame.
- Getters: `Call::address_of`. T1 from ROM (Q-4dS2-9).

## 10. Considered and rejected

- **One ride state with a mode parameter:** four rows of the table with
  their own getters; the shared code is already in C1, C2, C3, C5.
- **Merging the dances' exits:** another order and C17 first (O7).
- **Merging the recoils' enters as duplicates:** they differ in the
  animation and the direction; one helper with two entries.

## 11. Open questions

None new. This unit's demands (each also in U1 §11):

- **On wave 5 (R-up, U1 §11):** `MinigameWorld::hand_cart_pump_time`,
  `steer_flying_saucer`; `CollectiblesWorld::signal_jiggy_dance`,
  `collected_in_world` (`func_800D0018`: L4 calls it too and names
  nothing; S2's name stands until the collectibles' owner names it).
- **On the 4d interface (F1):** `jiggy_dance_cancel` (F24's body).
- **On the 4a kit:** `first_of_id`, `actors_of_id_within` as 4a-3 F3, F6
  name them (nothing new).
- **On 4c-1:** the by-slot wrapper `func_800F817C`'s name
  (`set_shown_in_own_view`, after 4c-5's `func_8009337C`): 4c-1's open
  demand on 4c-5, answered by 4c-5's model plan F2.
- **On 4c-3:** the interrupt codes (Q-4dS2-7); on 4c-2 the flags
  (Q-4dS2-12).
- **On L1, L3:** `set_death_camera_height` (interface §5.2.1 → L1),
  `show_first_time_text` (→ L3): as declared; nothing new.

## 12. Checks

- [x] All 75 functions read in full; each in one §5 row.
- [x] The fifteen getters' states from the state table (`core2/1E76360.c`).
- [x] Callee names from their owners' plans (4a-3, 4b-1, 4b-3, 4c-1 to
      4c-6, interface §5.2.1) and the lower crates' aliases.
- [x] No random draw, no stop point, no wrap.
- [x] No quoted C, no values of initialised data (T1 by type only), no
      ROM bytes.
- [x] Declarations compile (`workers/p4d/s2/src/scenes.rs`).
- [ ] Not checked: C25's second find result's stack slot; C15's dropped
      argument (the porter's assembly review).
