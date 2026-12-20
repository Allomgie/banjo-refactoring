# Plan: `subsystems::minigame::hoop_hurry` (from `ch/hoopswoop.c`, decomp `dd255b2`)

> **Erratum (2026-12-19, 6-0 N15, Q-6-12):** session methods renamed by wave 6's interface plan; the porter uses the fixed names: `multiplayer_active` → `in_multiplayer`.

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

Group 5c-9; the group's shared sections are §0 of `balloon_burst.md`
(conventions §0.2, flag views §0.3, messages §0.4, the shell helpers
F-H1 to F-H3 §0.5, demand §0.6).

## 1. Summary

Hoop Hurry: the **single-player controller** explains the game (with a
demonstration on request), runs a timed round in which hoops of three
tiers appear at the map's hoop places and score when the player passes
through them, then says the result; the **multiplayer controller** runs
the round with a scoreboard; the **hoop** spins, tests every player's
pass and fades out. Three kinds in one module (ARCHITECTURE §4.14, the
mapping's one target). 31 functions; two are the shell helpers F-H1 and
F-H2 (§0.5 of `balloon_burst.md`), the others are copies that differ
from balloon burst's.

## 2. Contract (ids C)

Data block 0 of both controllers is `HoopHurryGame` (0x9FC bytes, T3):
the places (up to 100 props 0x154) with a yaw, a used bit, a position
and a re-use timer. `kind_value` is the round's timer slot (0, 5),
`placement_value` the seconds and the target shown, `timer` the spawn
period; flags 0 to 3 the demonstration's (as balloon burst). The hoop:
local word 5 its place (−1 none, O4), data block 0 `HoopPasses` (T5),
`kind_latch` "passed or timed out", `kind_value` the controller's timer
slot, `partner` the controller, `target_pitch` the spin, `timer` its
life. No row has a stop point, a wrap or a random draw unless it says so.

| Id | Original | Reads / writes | Calls, in order | Raw values | Domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|
| C1 | `chhoopswoop_entrypoint_0`, `_1`, `_2` | – | – | the descriptors: single player (update C4, `follow_path`, standard draw, on-remove C7, first C2, spawn hook, message C5); multiplayer (C15, `follow_path`, draw C16, on-remove C7, first C14, spawn hook, message C17); hoop (C23, `follow_path`, draw C25, first C22, spawn hook, message C24) | – | the registry's rows | – |
| C2 | `80800024` (first update) | flags, `kind_value` | `EggSelection::set_mode(main player's, 1)` (4c g6 F19; `Players::get`); clear flags 0, 3, 2, 1; `kind_value` := 0; C3; `sub_game_hide_timer(0)` | declared `int` without a return [D: a hook] | – | – | – |
| C3 | `80800094` (collect the places) | block | `props_with_id(0x154, 100)` → count; per prop: `copy_short(position)`, yaw := word 3 bits 31..23, timer 0, used false | the prop's word as it is | 0 to 100 props | – | – |
| C4 | `8080016C` (update) | state, block, `timer` | **3**: `set_counter_value(0xC2, score, 0)`; per place `step_timer_or_expire(timer)`; `count_down_repeating(timer, next_float_in(0.5, 1.0))` → `defer_message(actor, −1)`; `timer_expired(kind_value)` → result := C10, `set_state_timer(main, 3, 0.0)`, `set_control_lock_at(main, 2, None)`, delay := 3.0, state 4. **4**: players ready or `step_timer(delay)` → `frame_players(5, 1, 0)`, state 5, `say(result)`. Others nothing | **random**: one draw per frame in state 3 | states, the delay running out | – | – |
| C5 | `80800320` (message hook) | block | `DIALOG_ENDED` → C11; `DIALOG_STEP` → F-H1; `DIALOG_CHOICE` → C12, its result; `AFTER_LOOP` → C13(argument); `PLAYER_NOTICE` → `say(marker, replay ? 0x1119 : 0x10C1, 0x46, position, 0x22)`, `set_control_lock(main, 2)`; `DIALOG_SHOT` → `sub_game_show_intro(game, low, high unsigned)`, its result; `ACTIVATED` → C6. Handled 1, others 0 | halves as balloon burst's C4 | each message | – | – |
| C6 | `808004BC` (activated) | state, block | `set_map_part(1, 0)`, `(2, 1)`; replay → `func_800A16BC(1)` (4d's `UiWorld` stand-in); state 1: `sub_game_place_player(actor, 1, 0x320, flag 0x1AD)` → `spawn_intro_text(1)`, `run_shot(game, 0, 0x20, None)`; else `frame_players(5, 1, 0)`, `say(0xCEC, 7, position)`, `set_control_lock(main, 2)`; state 2. Other states: `set_control_lock_at(main, 2, None)`, `frame_players`, `say(0xCEB, 0x46)` | – | state 1, others; replay | – | – |
| C7 | `80800620` (on remove) | block | F-H2 with the block's `sub_game` (thin hook, no alias) | – | – | – | – |
| C8 | `808006A0` (start the round) | state, block | `release_players` (an extra argument, not read [D]); every place: timer 0, used false; state 3; `reset_counter(0xC2, 0)`; `start_timer(kind_value, placement_value as f32, placement_value)`; `enable_timer(kind_value, true)` (P4-01); clear flag 0; `set_music(12)` | the seconds via `f32` then truncated back for the display (exact for 9 bits) | – | – | – |
| C10 | `808007A4` (round result) | score | `finish_round(&ROUND, score)` (jiggy `(0x15, 1)`, record 0x81, target 30); dialogs: `Jiggy` 0x10D1, `Record` 0x10C3, `EqualsRecord` 0x10F7, `BelowRecord` 0x10F6, `TargetMissed` 0x10F5, `Replay` 0xCEB; options from the line | out-param returned (O6) | each line | – | – |
| C11 | `80800910` (dialog ended) | block, state | 0x10C1 / 0x1119: answer > 0 → set flag 0, `run_shot(game, 7, 0x20, None)`, `say(0x10C2, 0x44)`, `defer_message(actor, 0)`; else `snap_player_camera`, `frame_players`, `say(0xCEC, 7)`; then set flag 0x1AD, `unlock_replay_entry(0x67)`. 0x10C2: `snap_player_camera`, `frame_players`, `say(0xCEC, 7)`. 0x10C3, 0x10F5, 0x10F6, 0x10F7: `say(0xCEB, 0x46)`. 0xCEB: `set_control_lock(main, 0)`, state 6; replay → `func_800A16BC(0)`, answer > 0 restart else leave; else answer > 0 → `go_to(0xE5, 1)`; else `first_of_id(0x21A)` found → `start_fade_out_and_delete`, `set_collidable(false)`; `sub_game_close`. 0xCEC: `sub_game_close`, C8. 0x10D1: `sub_game_close`, `set_control_lock(main, 0)`, `start_cutscene(0xE1, 0x21)` | – | the dialogs listed, others; answers; replay | – | – |
| C12 | `80800C04` (dialog number) | `placement_value` | 0x10C1: answer 0 → `placement_value`, else 30; 0x10C3, 0x10F6 → `record(0x81)`; 0x1119: answer 0 → `placement_value`, else the record; others 0 | sign extension as balloon burst's C6 | – | – | – |
| C13 | `80800D28` (spawn a hoop; 99 lines) | block, partner, the new hoop | flag 0 read; **random** start place `random_int_in(0, count)` (drawn always); flag 0 → point (1400, 260, −1400), place −1; else from the start round the ring the first place with timer 0 and not used (helper `free_slot`), none → return; point := the place's position. `spawn_at_point(HOOP, point, yaw)` with the place's yaw (helper `slot_yaw`: place −1 reads the 15 bits at +0x08, the winner word's high half, as the C's entry −1 [D]); `start_fade_in`; **random** tier roll (< 0.1666 → 0, < 0.5 → 1, else 2); argument ≠ −1 → that tier; points less one := 2 − tier; by tier (helper `dress_hoop`): model (multiplayer or single-player set), `set_model(hoop, model, the controller marker's animation field)` (a fourth argument, the place, not read [D]), `play_animation(4, 3, 2)`, height 100, 150, 200, `timer` 10; not flag 0 → y := height + 80; partner := the controller; place stored; `kind_value` := the controller's; place ≠ −1 → used := true. Flag 0: `timer` := 60; the controller's partner → `send_message(partner, DISMISS, 1)`; partner := the new hoop | **stop point**: the spawn's conversion (O9). Tier outside 0..2: the height is uninitialised in the C [port: outside the domain] | flag 0 or not; counts 0 (the random range empty: 4c's `random_int_in(0, 0)`), 1, 100; all places busy | – | – |
| C14 | `80801130` (multiplayer first update) | block | `kind_value` := 5; C3; `place_players_at_props(0xA)`; `scoreboard_set_up(board)`; `scoreboard_add_card(board, HOOPS, 0, 1)`; per player `EggSelection::set_mode(1)` | – | – | – | – |
| C15 | `808011DC` (multiplayer update) | block, state | `scoreboard_update`; **1**: no screen effect and flag 0x6AD clear → `say(0xCEC, 7)`, state 2; **3**: every place's timer step; `count_of_id(HOOP)` < 5 → **random** `next_float_in(0.5, 1.0)`, `count_down_repeating(timer, it / player_count)` → `defer_message(actor, −1)`; `timer_expired` → C21; **4**: as C4's state 4 | **random** only below five hoops | states; counts 4, 5 | – | – |
| C16 | `808013C4` (multiplayer draw) | block | `scoreboard_draw(board, list, 1)` | `s32` without a return [D] | – | – | – |
| C17 | `808013F8` (multiplayer message hook) | – | `DIALOG_ENDED` → C18; `DIALOG_CHOICE` → C19, its result; `AFTER_LOOP` → C13(−1); `ACTIVATED` → C20. Handled 1, others 0 | – | – | – | – |
| C18 | `80801494` (multiplayer dialog ended) | state | 0xCEC → C8 (called without arguments: the actor passes through in the first register, checked in the compiled original; the port passes it); 0x10CD, 0x10CE → `release_players`, state 6, `leave_replay_entry` | declared `int` without a return [D] | – | – | – |
| C19 | `80801500` (multiplayer dialog number) | winner | 0x10CD → winner + 1; others 0 | – | – | – | – |
| C20 | `8080153C` (multiplayer activated) | state | `set_map_part(1, 0)`, `(2, 1)`; `set_mesh_effects_enabled_except(0, 0, 0)`; state 1 → `lock_players_with(0, 0)` | `int` without a return [D] | – | – | – |
| C21 | `808015A4` (multiplayer results) | block, state | F-H3(board, `HOOPS`) → winner and 0x10CD, or 0x10CE; `lock_players_with(0, 0)`; result := (dialog, 6); delay := 3.0; state 4 | as F-H3 | as F-H3 | – | – |
| C22 | `808017C4` (hoop's first update) | `target_pitch` | **random** `chance(0.5)` → sign; **random** `next_float_in(50, 100) × sign`; C30 | – | – | – | – |
| C23 | `80801838` (hoop's update) | state, latch, `timer`, rotation | `set_target_class(alpha = 255 ? 1 : 0)`; done := `step_timer_or_expire(timer)`; not flag 0 and `timer_expired(kind_value)` → latch := true; state 4, 3, 2: flag 3, 2, 1 read; 5: alpha 0 → C31, `mark_for_deletion`, return. Not flag 0 → C28. Roll := `normalize_degrees(roll + spin × dt)`. Not fading and (not flag 0 and (done or latch), or flag 0 and its flag) → C24-body(`DISMISS`, done and not flag 0) | flag 0 read once | states; done, latch | – | – |
| C24 | `80801A10` (hoop's message hook; also C23's call) | state | `DISMISS`: state ≠ 5 → argument ≠ 0 → `play_pooled_sound(5, positional_sounds, position, fade sound)`; `start_fade_out`; state 5; reply 1. Others 0 | K&R | state 5 or not | – | – |
| C25 | `80801A94` (hoop's draw) | – | `standard_draw` (called without arguments: the hook's actor and list pass through [D], the port passes them) | – | – | – | – |
| C28 | `80801AB4` (the pass test) | the controller's block, the hoop's block, latch | the controller's block (via partner); radius := `sphere_centre(hoop, None)`; latch → false. Per player (count read per pass) present (`is_present`): point := `player_position_of(p)` + 50 up − the hoop's position; seen and `length_squared(point)` < radius² → axis (0, 0, 1) `rotate_y` by the hoop's yaw; side := `dot ≥ 0 ? 1 : −1`; side = −sides[p] → points := points less one + 1; multiplayer (`multiplayer_active`) → `board.add_score(p, HOOPS, points)`, else score += points, C29(0x9E2, 10); latch := true; `show_score(points, p, position, 1)`; true. Then seen[p] := true, sides[p] := side; false | **Q-5c9-6**: when the player is not seen or out of the radius the C stores a side it did not compute in this pass (the last pass's, else a stale stack word; read in the compiled original) | players 1..4, present or not; in, on, out of the radius; side change or not | sides stored outside the radius: Q-5c9-6 | – |
| C29 | `80801D20` (the pass sparkle) | – | `new_emitter(count)`; `func_800BABB8(emitter, position, position, 1.0, pass sparkle)`; `set_sprite(sprite)` (`func_800BA3FC`); `spawn(emitter, count)` | the scale passed as the bits of 1.0 | – | – | – |
| C30 | `80801D8C` (the loop sound) | – | `play_pooled_sound(4, positional_sounds, position, loop sound)` | `int` without a return [D] | – | – | – |
| C31 | `80801DCC` (free the place) | the controller's block | place ≠ −1 → used := false, timer := 5.0 | `int` without a return [D] | place −1 or not | – | – |

Exceptions to O6/O7: none. O9: C13. The ids C9, C26 and C27 are not
used (the rows follow the C's order of the hooks).

## 3. State (ids T)

- **T1 `HoopHurryData`** (`Content::minigames.hoop_hurry`, ROM): the
  hoop's two pooled-sound records (fade, loop), the pass's emitter
  settings. No variables.

## 4. Types (ids T)

```rust
pub const SLOT_CAPACITY: usize = 100;
/// T2. One hoop place (12 bytes).
pub struct HoopSlot { pub yaw: u16, pub used: bool, pub position: [i16; 3], pub timer: f32 }
/// T3. Data block 0 of both controllers (R-block).
pub struct HoopHurryGame {
    pub slot_count: i32, pub score: i32, pub winner: i32,
    pub result: ResultDialog,            // +0x0C (shell T-H1)
    pub slots: [HoopSlot; SLOT_CAPACITY],// +0x14
    pub sub_game: SubGame,               // +0x4C4
    pub board: Scoreboard,               // +0x4DC
    pub result_delay: f32,               // +0x9F8
}
/// T4. The hoop's local block: word 5 its place [O4].
pub struct HoopLocal { pub unread: [u32; 5], pub slot: Option<u8> }
/// T5. The hoop's data block 0.
pub struct HoopPasses { pub sides: [i32; 8], pub seen: [bool; 8], pub points_less_one: i32 }
pub const NO_SIDE: i32 = 0; // Q-5c9-6
// states: WAITING 1, INTRO 2, PLAYING 3, TIME_UP 4, RESULT 5, DONE 6;
// hoop_states: ONE_POINT 2, TWO_POINTS 3, THREE_POINTS 4, FADING 5
```

## 5. Functions (ids F)

| Id | Original | Rust item | Kind | Row | |
|---|---|---|---|---|---|
| F1 | `chhoopswoop_entrypoint_0` | `single_player_info` | ported | C1 | fixed |
| F2 | `chhoopswoop_entrypoint_1` | `multiplayer_info` | ported | C1 | fixed |
| F3 | `chhoopswoop_entrypoint_2` | `hoop_info` | ported | C1 | fixed |
| F4 | `80800024` | `first_update` | ported | C2 | fixed |
| F5 | `80800094` | `collect_slots` | ported | C3 | preferred |
| F6 | `8080016C` | `update` | ported | C4 | fixed |
| F7 | `80800320` | `on_message` | ported | C5 | fixed |
| F8 | `808004BC` | `activated` | ported | C6 | fixed |
| F9 | `80800620` | `minigame::end_round_on_remove` (F-H2); hook `on_remove` | merged (§0.5) | C7 | fixed |
| F10 | `808006A0` | `start_round` | ported | C8 | fixed |
| F11 | `808007A4` | `round_result -> ResultDialog` | ported | C10 | fixed |
| F12 | `80800910` | `dialog_ended` | ported | C11 | fixed |
| F13 | `80800C04` | `dialog_number -> u32` | ported | C12 | fixed |
| F14 | `80800C9C` | `minigame::demonstration_step` (F-H1) | merged (§0.5) | F-H1 | fixed |
| F15 | `80800D28` | `spawn_hoop(world, actor, tier: i32)`; helpers `free_slot(game, start) -> Option<usize>`, `slot_yaw(game, slot) -> u16`, `dress_hoop(world, actor, hoop, tier, slot) -> f32` | ported, helpers (99 lines) | C13 | fixed / preferred |
| F16 | `80801130` | `multiplayer_first_update` | ported | C14 | fixed |
| F17 | `808011DC` | `multiplayer_update` | ported | C15 | fixed |
| F18 | `808013C4` | `multiplayer_draw` | ported | C16 | fixed |
| F19 | `808013F8` | `multiplayer_on_message` | ported | C17 | fixed |
| F20 | `80801494` | `multiplayer_dialog_ended` | ported | C18 | fixed |
| F21 | `80801500` | `multiplayer_dialog_number -> i32` | ported | C19 | fixed |
| F22 | `8080153C` | `multiplayer_activated` | ported | C20 | fixed |
| F23 | `808015A4` | `multiplayer_results` (over F-H3) | ported | C21 | fixed |
| F24 | `808017C4` | `hoop_first_update` | ported | C22 | fixed |
| F25 | `80801838` | `hoop_update` | ported | C23 | fixed |
| F26 | `80801A10` | `hoop_on_message` (the update calls it with `DISMISS`) | ported | C24 | fixed |
| F27 | `80801A94` | `hoop_draw` | ported | C25 | fixed |
| F28 | `80801AB4` | `hoop_passed -> bool` | ported | C28 | preferred |
| F29 | `80801D20` | `pass_sparkle(world, actor, sprite: i32, count: i32)` | ported | C29 | preferred |
| F30 | `80801D8C` | `start_loop_sound` | ported | C30 | preferred |
| F31 | `80801DCC` | `free_hoop_slot` | ported | C31 | preferred |

31 originals, 31 entry points (F9 and F14 on the shell's helpers).
Bundle `HoopHurryWorld` (as balloon burst's, plus `SpatialWorld` and
`CutsceneWorld`).

## 6. The cut

One file `hoop_hurry.rs` (the mapping's one target; the three kinds as
sections). F15 (99 lines) is cut into the place search, the yaw and the
tier's dress (O7: the random start is drawn before the search, the tier
roll after the spawn, as the C).

## 7. Idioms

- C13: `let start = random_int_in(0, count)` before the demonstration
  test (drawn in both branches).
- C23: the call of C24 with `DISMISS` is a direct call of the message
  hook's function (the C calls it, not the framework).
- C28: the side as a Rust local carried over the player loop (the C's
  register), initial `NO_SIDE` (Q-5c9-6).

## 8. Names (ids N)

N1 `HOOP` (0x356), `HOOP_PLACE` (prop 0x154), `FADED_ON_LEAVING`
(0x21A, by use), `JIGGY` (`CollectibleRef(0x15, 1)`), `RECORD` (0x81),
`TARGET` (30), `ROUND`. N2 flags `FIRST_VISIT` (0x1AD), `RULES_SEEN`
(0x6AD), the demonstration's 0 to 3. N3 the exit (map 0xE5, entrance
1), the cutscene (0xE1, 0x21), replay entry 0x67. N4 texts: `INTRO`
0x10C1, `INTRO_REPLAY` 0x1119, `DEMONSTRATION` 0x10C2, `READY` 0xCEC,
`PLAY_AGAIN` 0xCEB, `JIGGY_WON` 0x10D1, `NEW_RECORD` 0x10C3, `MISSED`
0x10F5, `BELOW_RECORD` 0x10F6, `EQUALS_RECORD` 0x10F7, `WINNER` 0x10CD,
`DRAW` 0x10CE. N5 the counter 0xC2, `MULTIPLAYER_HOOPS` (5), the hoop
models (single player and multiplayer sets of three), `RANDOM_TIER`
(−1), `NO_SIDE`.

## 9. For the specification and the adapter

- `HoopHurryGame` as a `[[state]]` block (0x9FC bytes; the place's
  bit field: yaw bits 15..1, used bit 0 of the first halfword).
- C13: the random start and the tier roll; the place −1 yaw read from
  +0x08 (the spec seeds the winner word).
- C28 (Q-5c9-6): `sides[p]` written while the player is outside the
  radius is not compared; the pass on the first frame inside the
  radius from the side the stale word names is outside the comparison.
- DEVIATIONS row (Q-5c9-6, P1-09): C28 stores `NO_SIDE` where the
  original keeps the word its stack slot held (stack content in normal
  play, not derivable from the state); the frames that read it are
  excluded from the comparison.
- C13: tiers outside 0..2 outside the domain.

## 10. Considered and rejected

- Three modules (one per kind): the mapping has one target; §4.14
  allows kinds as sections of one module.
- `Option<i8>` for the sides: the C stores ±1 and compares with the
  negation; `NO_SIDE` keeps the comparison's form (Q-5c9-6).
- Merging C12 with balloon burst's dialog number over a record of
  literals: copies that differ (5-0 N-14); the gain is two arms.

## 11. Open questions

- **Q-5c9-6 (stale side).** C28 stores into `sides[p]` the side of the
  last player tested in range during this call, or, with none, the
  word its stack slot held (the function stores it back at its end;
  other code may overwrite the slot between calls). The value cannot be
  derived from the state. Options: (a) store `NO_SIDE` (0, matches no
  side) and exclude those frames from the comparison; (b) keep the last
  computed side in module state (matches the original while the stack
  slot is not overwritten); (c) treat a pass on entering the radius as
  outside the domain. Recommended (a).
  **Answered (2026-12-12, P1-09):** (a) `NO_SIDE` is stored, those
  frames are excluded from the comparison, and a DEVIATIONS row records
  it (§9).
- Q-5c9-1 (F-H1, F-H2, F-H3) as in `balloon_burst.md`.

## 12. Checks

- [x] every function has a row and an F id (31)
- [x] stop points: C13 (O9)
- [x] random draws named in order (C4, C13, C15, C22)
- [x] raw values named (the place −1, the unread fourth argument, the
      calls without arguments checked in the compiled original, the
      missing returns)
- [x] no values of initialised data, no quoted C
- [x] declarations in the scratch crate (`src/hoop_hurry.rs`); `cargo
      check` passed
