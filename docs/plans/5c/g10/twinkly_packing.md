# Plan: `bt_game_content::subsystems::minigame::twinkly_packing` (from `ch/factory/twinklies.c`, decomp `dd255b2`)

> **Erratum (2026-12-19, wave-6 answers):** Lifecycle bit 24 means "may be possessed"; its only reader is Bottles' revenge (Q-63-4). 6-3's porter renames `lifecycle_bit_24` / `set_lifecycle_bit_24` to `possessable` / `set_possessable` at every call site; until then the live name is used.

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

> **Plan check 5c-10 (2026-12-22):** aligned to main `ecbb66a` and to the
> checked 5c-6 API (PC_5c-6 §8, D-W5-83). `chompas_belly.md` §0.8 maps every
> callee to its main item and its reach (rule 19a); where a row here says
> another word, §0.8 wins. The bound is one narrow
> `TwinklyPackingServices: ActorWorld + ContentWorld + SubGameServices +
> RoundServices + MinigameWorld + ScorePopupServices + LightServices +
> TannoyWorld` plus a method per S row it reaches. C24 is 5c-6 U1's (F-M34,
> F-M35; D-W5-86 moves the two mapping rows), after which this unit ports 34
> of the TU's 36. `ResultDialog` holds a `DialogId` (D-W5-84); it
> lives in core `subsystems::minigame::round`, beside `RoundLine` (D-W5-98,
> Q-PC10-1). Missing items and questions:
> `claude-workspace/wave5/coord/plancheck/PC_5c-10.md` §5, §6.

Group 5c-10; the group's conventions, flag views, messages and questions
are in `chompas_belly.md` §0.

## 1. Summary

Twinkly packing in the Grunty Industries packing room: twinklies of
three colours rise out of tubes and run about; the player picks them up
by touch and drops them into the box of their colour (standing on its
floor) for 3, 2 or 1 points each; 60 seconds. Six kinds: the
single-player **controller** (0x442; tannoy, intro, result over
`finish_round`), the multiplayer **controller** (0x44D; its own ranking
copy), the **packing box** (0x446; one per colour by its placement
value), three **twinklies** (0x443..0x445). 36 functions; two are shell
helpers (F-H4, F-H5; `chompas_belly.md` §0.5).

## 2. Contract (ids C)

Both controllers' data block 0 is `TwinklyGame` (T2). The box's locals:
the floor mask (word 4) and the colour (word 5); its `partner` the
controller. A twinkly's `partner` is the controller (the box for a
delivered one); local words: speed (3), tube time (4), colour (5),
cruise speed (6); data block 0 the kit's steering record, then the
delivery's two points (T6); `target_pitch` holds its point light (a
handle, T26: `word_of`); marker +0x28 bit 13 "demonstration twinkly"
(a view over 4a's `marker_bit_13`, Q-5c10-3, P1-17). The controllers'
bundle names `TannoyWorld` for `announce` (Q-5c10-13, P1-07). No row has a stop point, a wrap or a draw unless it says
so.

| Id | Original | Reads / writes | Calls, in order | Raw values | Domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|
| C1 | `chfactorytwinklies_entrypoint_0`, `chfactorytwinklies_entrypoint_1`, `chfactorytwinklies_entrypoint_2`, `chfactorytwinklies_entrypoint_3`, `chfactorytwinklies_entrypoint_4`, `chfactorytwinklies_entrypoint_5` | – | – | descriptors: two controllers (on-remove C5 both), box, three twinklies (first C20, update C21, on-remove C22, message C23) | – | registry rows | – |
| C2 | `func_80800048_chfactorytwinklies` (controller first update) | block | clear the block; `EggSelection::set_mode(main, EggMode(1))`; `sub_game::start(game, NONE)`; `sub_game::hide_timer(0)`; `HealthDisplay::hold(1)`; the counter icon by the main player's transformation: `set_style(0xEF, 0x57..0x5B)` | – | each transformation | – | – |
| C3 | `func_808001A0_chfactorytwinklies` (controller update) | state, block, `timer` | **3**: counters 0xEF (score), 0xF0..0xF2 (carried by colour); C12; `timer_expired(0)` → result := C11, `StateTimers::set(main, PlayerStateTimerId(3), 0.0)`, `set_control_lock_at(main, 2)`, state 4, return; else `count_down_repeating(timer,` **random** `next_float_in(1.0, 1.199996948))` → **random** roll: < 0.1666 → colour 0, < 0.5 → 1, else 2; `defer_message(colour)`; falls into 1. **4**: players ready → `sub_game::frame_players`, `start_dialog(result.dialog, result.options, …, 0xA3)`, state 5. **7**: `collected_state((0x3B, 1))` → lock 2, result := (0xCEB, 0x46), state 4 | – | states | – | – |
| C4 | `func_8080040C_chfactorytwinklies` (controller message hook) | state | `DIALOG_ENDED` → C7; `DIALOG_CHOICE` → C8; `AFTER_LOOP` → C9(colour); `SHOT_END` 0x15 → lock 0, state 7, `sub_game::close`, reply 4, else 3; `MAP_LOADED`: `sub_game::place_player_at_start(1, 800, GameFlag(0x1C8))` → `sub_game::run_shot(0, 0x20)`, `show_map_intro_text(…)`; else **`announce(world)`** (tannoy, 5-0 §5.2), `sub_game::frame_players`, `start_dialog(0xCEC, 7, position)`, lock 2; `DIALOG_FRAME_SHOT` → `sub_game::show_intro`; `PLAYER_NOTICE` → **`announce`**, `start_dialog(replay ? 0x1385 : 0x1344, 0x46)`, lock 2. Handled 1, others 0 | the halves | each message | – | – |
| C5 | `func_8080064C_chfactorytwinklies` (on-remove, both controllers) | block | `HealthDisplay::hold(0)`; `timer_running(0)` → `enable_timer(0, false)`; open → `sub_game::close`; `set_theme_phase(0)` | – | – | – | – |
| C6 | `func_808006C0_chfactorytwinklies` (start the round) | state, `timer` | `release_players`; state 3; `start_timer(0, 60, 60)`; `enable_timer(0, true)`; `timer` 0.01; flag 0x6A7 → `fix_cameras(0x17)`; `set_theme_phase(12)` | – | flag set or not | – | – |
| C7 | `func_80800748_chfactorytwinklies` (dialog ended) | state | 0x1344, 0x1385 → (answers) C6 or the rules 0x1345; 0x1345 → C6 path; 0xCEB: replay or answer → `warp_to(0x10A, 1)`, else fade the 0x21A actor and close; 0xCEC → C6; 0x1346 → `sub_game::run_shot(0x15, 0x10)`, `spawn_collectible((0x3B, 1))`; 0x1347, 0x1374..0x1376 → `start_dialog(0xCEB, 0x46)`. Voice 0xA3 | – | each dialog | – | – |
| C8 | `func_808009EC_chfactorytwinklies` (dialog number) | block | the score and the record by dialog | – | – | – | – |
| C9 | `func_80800A84_chfactorytwinklies` (spawn a twinkly) | the new twinkly | colours 0..2: the controller's position when open, else a **random** group point; y := 0 rule of the C; **random** yaw `next_int_in(0, 359)`; `spawn_at_point(0x443 + colour)`; partner; colour; marker bit 13 := game open | **stop point** (spawn) | colours | – | – |
| C10 | `func_80800B80_chfactorytwinklies` (round result) | – | score := scores[`main_player()`]; `finish_round(&ROUND, score)` (jiggy `(0x3B, 1)`, record 0x83, target 40); lines: Jiggy 0x1346, Record 0x1347, EqualsRecord 0x1376, BelowRecord 0x1375, TargetMissed 0x1374, Replay 0xCEB | the options through a pointer: returned (O6, `ResultDialog`) | – | – | – |
| C12 | `func_80800D00_chfactorytwinklies` (sizes) | – | each player: `physics::set_scale(i, remap(carried total, 0, 10, 1, 0.6))` (`func_800F849C`) | – | – | – | – |
| C13 | `func_80800DE0_chfactorytwinklies` (multiplayer first update) | block | `HealthDisplay::hold(1)`; each player: score 0, carried 0, `EggSelection::set_mode(player, EggMode(1))`, `set_style(0xC3 + i, 0x5B + i)`; `place_players_at_props(10)` | – | – | – | – |
| C14 | `func_80800E9C_chfactorytwinklies` (multiplayer update) | state, `timer` | **1**: no screen effect and flag 0x6AD clear → **`announce`**, `start_dialog(0xCEC, 7)`, state 2. **3**: C17(false); C12; expired → C16; else twinklies < 4 → `count_down_repeating(timer,` **random** `next_float_in(1.0, 1.199997) / player_count)` → **random** roll: < 0.25 → 0, < 0.6 → 1, else 2 → `defer_message(colour)`. **5, 6**: C17(true) | – | states | – | – |
| C15 | `func_8080105C_chfactorytwinklies`, `func_80801108_chfactorytwinklies`, `func_80801174_chfactorytwinklies` (multiplayer message, dialog ended, number) | – | `DIALOG_ENDED`, `DIALOG_CHOICE`, `AFTER_LOOP` → C9, `ACTIVATED`; the dialogs 0xCEC → C6, 0x1348/0x1349 → `leave_replay_entry`; the number: winner + 1 | – | – | – | – |
| C16 | `func_808011B0_chfactorytwinklies` (multiplayer results) | block | each player: copy, best, `set_tournament_score`; winners flagged (equal to the best); insertion sort descending; `start_track_if_free(0x16)`; first ≠ second → winner := the first index with the best, 0x1348; else 0x1349; `lock_players_with(0, 0)`; `start_animation(5)`; `start_dialog(dialog, 6, None, 0xA3)` | a copy of F-H3's idea over its own array (no scoreboard) | ties | – | – |
| C17 | `func_808013BC_chfactorytwinklies` (counters) | – | each player `set_counter(0xC3 + i, score)`; with `show_winner` and the flag → `flash_counter` | – | – | – | – |
| C18 | `func_8080145C_chfactorytwinklies` (box first update) | box | colour := `placement_value` − 0x32; the floor mask by colour (three bits) | colours outside 0..2 leave the mask [A] | colours | – | – |
| C19 | `func_808014B0_chfactorytwinklies`, `func_80801608_chfactorytwinklies` (box update, message) | the controller's block | update: timer 0 running and not expired → each player `is_stable` and `floor_flags & mask` → carried of the colour n > 0 → points := (3 − colour) × n; score += points; carried := 0; `anchor_position(i, 5)`; `score_popup::queue(points, i, point, 1)`; `defer_message(player)`. Message: `AFTER_LOOP` (player) → spawn the colour's twinkly at the player's anchor 5 with a **random** yaw, its delivery points (box, player), `start_animation(5)`, `set_scale(0.2)`; `ACTIVATED` → partner := `first_of_id(map 0x17D ? 0x44D : 0x442)`'s marker. Handled 1, others 0 | **stop point** (spawn) | players; colours | – | – |
| C20 | `func_8080171C_chfactorytwinklies` (twinkly first update) | twinkly | `set_collision_scale(0.3)`; state 1: y −= 250; tube time 0.6; cruise := C25 (**random**); `timer` := C27 (**random**); `assign_territory_here`; route reset; `acquire_route`; steer word 0; light := `allocate_light()`, range (500, 800), colour of the colour; demonstration → lifecycle bit 24 := 0, `timer` 5.5; pooled sound 4. Else (delivered): pooled sound 4 (another), collidable off, `timer` 1.2, bit 24 := 0 | – | state 1 or not | the light handle in `target_pitch` | – |
| C21 | `func_808018A0_chfactorytwinklies` (twinkly update; 110 lines) | twinkly | not state 4, expired, not a demonstration → light fade (0.65, 2), collidable off, `start_animation(4)`, fade out and delete. **1**: F-H4 → `start_animation(2)`. **2**: speed curve := `curve_lookup::evaluate(animation time, table, 5)`; passed 0.25 → pooled sound 2; player-driven (bit 29) → `stick_strength_or_yaw`, speed := C26 × 1.4, `turn_yaw(0.2, 8, 600)`, `move_actor_scaled(0x201025, joy × curve)`; else `is_turn_frame` → `steer`, block word; `turn_randomly_unless_blocked`; `turn_after_step`; speed := `approach(speed, cruise, dt × 800)`; not a demonstration → `move_actor_scaled(0x1325, curve)`; `step_timer(timer)` → light fade (1.0, 2), `start_animation(3)`, tube time 0.6, bit 24 := 0. **3**: not `kind_latch_2` and remap > 0.3 → behaviour bit 20 := 0, pooled sound 5, `kind_latch_2` := true; F-H5 → `mark_for_deletion`. **5** (delivered): `step_timer`; blend := `remap(timer, 0, 1.2, 1, 0)`; pitch += dt × 100; yaw += dt × 60; scale := `approach(scale, 1, 2 dt)`; position := `lerp(player point, box point, blend)` + 80 × `sin_degrees(blend × 180)` y; done → `mark_for_deletion`. Then a light → `set_light_position(light, model point + 100 y)` | – | states; bit 29 | – | – |
| C22 | `func_80801D58_chfactorytwinklies` (twinkly on-remove) | light | a light → light fade (1.0, 2) | – | – | – | – |
| C23 | `func_80801D94_chfactorytwinklies`, `func_80801DD8_chfactorytwinklies` (twinkly message; picked up) | the controller's block | `TOUCHED` → player := the toucher's marker's player field (+0x1A bits 15..5); emitter 12 at the model point, a script, the colour's sprite, spawn; carried[player][colour] += 1; pooled sound 1; `mark_for_deletion`; 1. Others 0 | the player field's bits | – | – | – |
| C24 | F-H4, F-H5, ported by 5c-6 U1 (F-M34, F-M35; the mapping rows move there, D-W5-86); `func_80802020_chfactorytwinklies`, `func_8080207C_chfactorytwinklies` | twinkly | F-H4, F-H5 (§0.5) | – | – | – | – |
| C25 | `func_80801ED0_chfactorytwinklies` (cruise by colour) | – | **random** `next_float_in` of the colour's band (0, 1, other) | – | colours | – | – |
| C26 | `func_80801F5C_chfactorytwinklies` (top speed by colour) | – | the colour's literal | – | colours | – | – |
| C27 | `func_80801FAC_chfactorytwinklies` (lifetime by colour) | – | **random** `next_float_in` of a band equal for every colour (a draw that always answers the same value; still a draw) | – | – | – | – |

(C11 is not used.) Exceptions to O6/O7: none. O9: C9, C19.

## 3. State (ids T)

- **T1 `TwinklyPackingData`** (`Content::minigames.twinkly_packing`,
  ROM): the twinklies' light colours, sprites, sounds, the speed curve,
  the descriptors' tables.

## 4. Types (ids T)

```rust
/// T2. Both controllers' data block 0 (R-block).
pub struct TwinklyGame {
    pub scores: [i32; 8], pub winners: [bool; 8],   // +0x00, +0x20 [O1]
    pub carried: [[i32; 3]; 4],                     // +0x40
    pub winner: i32, pub result: ResultDialog,      // +0xA0, +0xA4 (core `subsystems::minigame::round`, D-W5-98)
    pub sub_game: SubGame,                          // +0xAC
}
/// T3. A twinkly's colour [O2: 0..2 with default arms]; constants by points: `THREE_POINTS` 0, `TWO_POINTS` 1, `ONE_POINT` 2 (Q-5c10-7).
pub struct TwinklyColour(pub i32);
/// T4. The box's locals: floor mask (word 4), colour (word 5).
/// T5. The twinkly's locals: speed, tube time, colour, cruise (words 3..6).
/// T6. The twinkly's data block 0: the steering record, the two delivery points (+0x10, +0x1C).
```

States: controllers `WAITING 1`, `INTRO 2`, `PLAYING 3`, `TIME_UP 4`,
`RESULT 5`, `DONE 6`, `JIGGY_SHOT 7`; twinkly `RISING 1`, `RUNNING 2`,
`SINKING 3`, `FADING 4`, `DELIVERED 5`.

## 5. Functions (ids F)

| Id | Original | Rust item | Kind | Row | |
|---|---|---|---|---|---|
| F1–F6 | `chfactorytwinklies_entrypoint_0`, `chfactorytwinklies_entrypoint_1`, `chfactorytwinklies_entrypoint_2`, `chfactorytwinklies_entrypoint_3`, `chfactorytwinklies_entrypoint_4`, `chfactorytwinklies_entrypoint_5` | `single_player_info`, `multiplayer_info`, `box_info`, `twinkly_0_info`, `_1_info`, `_2_info` | ported | C1 | fixed |
| F7 | `func_80800048_chfactorytwinklies` | `first_update` | ported | C2 | fixed |
| F8 | `func_808001A0_chfactorytwinklies` | `update` | ported | C3 | fixed |
| F9 | `func_8080040C_chfactorytwinklies` | `on_message` | ported | C4 | fixed |
| F10 | `func_8080064C_chfactorytwinklies` | `on_remove` | ported (differs from F-H2) | C5 | fixed |
| F11 | `func_808006C0_chfactorytwinklies` | `start_round` | ported | C6 | fixed |
| F12 | `func_80800748_chfactorytwinklies` | `dialog_ended` | ported | C7 | fixed |
| F13 | `func_808009EC_chfactorytwinklies` | `dialog_number` | ported | C8 | fixed |
| F14 | `func_80800A84_chfactorytwinklies` | `spawn_twinkly(world, controller, colour)` | ported | C9 | fixed |
| F15 | `func_80800B80_chfactorytwinklies` | `round_result -> ResultDialog` | ported (over `finish_round`) | C10 | fixed |
| F16 | `func_80800D00_chfactorytwinklies` | `scale_players` | ported | C12 | fixed |
| F17 | `func_80800DE0_chfactorytwinklies` | `multiplayer_first_update` | ported | C13 | fixed |
| F18 | `func_80800E9C_chfactorytwinklies` | `multiplayer_update` | ported | C14 | fixed |
| F19 | `func_8080105C_chfactorytwinklies` | `multiplayer_on_message` | ported | C15 | fixed |
| F20 | `func_80801108_chfactorytwinklies` | `multiplayer_dialog_ended` | ported | C15 | fixed |
| F21 | `func_80801174_chfactorytwinklies` | `multiplayer_dialog_number` | ported | C15 | fixed |
| F22 | `func_808011B0_chfactorytwinklies` | `multiplayer_results` | ported (copy) | C16 | fixed |
| F23 | `func_808013BC_chfactorytwinklies` | `update_counters(world, actor, show_winner: bool)` | ported | C17 | fixed |
| F24 | `func_8080145C_chfactorytwinklies` | `box_first_update` | ported | C18 | fixed |
| F25 | `func_808014B0_chfactorytwinklies` | `box_update` | ported | C19 | fixed |
| F26 | `func_80801608_chfactorytwinklies` | `box_on_message` | ported | C19 | fixed |
| F27 | `func_8080171C_chfactorytwinklies` | `twinkly::first_update` | ported | C20 | fixed |
| F28 | `func_808018A0_chfactorytwinklies` | `twinkly::update`; helpers `run`, `fly_to_box` | ported, helpers | C21 | fixed / preferred |
| F29 | `func_80801D58_chfactorytwinklies` | `twinkly::on_remove` | ported | C22 | fixed |
| F30 | `func_80801D94_chfactorytwinklies` | `twinkly::on_message` | ported | C23 | fixed |
| F31 | `func_80801DD8_chfactorytwinklies` | `twinkly::picked_up(world, twinkly, player)` | ported | C23 | fixed |
| F32 | `func_80801ED0_chfactorytwinklies` | `twinkly::cruise_of(world, colour) -> f32` | ported | C25 | fixed |
| F33 | `func_80801F5C_chfactorytwinklies` | `twinkly::top_speed_of(colour) -> f32` | ported | C26 | fixed |
| F34 | `func_80801FAC_chfactorytwinklies` | `twinkly::lifetime_of(world, colour) -> f32` | ported | C27 | fixed |
| F35 | `func_80802020_chfactorytwinklies` | `minigame::rise_from_tube` (F-H4) | merged | C24 | fixed |
| F36 | `func_8080207C_chfactorytwinklies` | `minigame::sink_into_tube` (F-H5) | merged | C24 | fixed |

## 6. The cut

One file (one mapping target), about 850 lines of Rust expected; the
twinkly in a private `mod twinkly`. F28 (110 lines) moves state 2 into
`run` and state 5 into `fly_to_box` (preferred).

## 7. Idioms

- C3: state 3 falls into 1 when the time is not up.
- C21: state 3 falls into 4 (nothing).
- C16: the insertion sort as the C's loops (not `sort_by`: the order of
  equal scores is observable through the winner search only, but the
  loops are kept for the review).

## 8. Names (ids N)

N1 `SINGLE_PLAYER` 0x442, `MULTIPLAYER` 0x44D, `BOX` 0x446, `TWINKLY`
0x443 + colour, `ROBOT` 0x21A. N2 `JIGGY` `(0x3B, 1)`, `RECORD` 0x83,
`TARGET` 40, `ROUND`. N3 texts 0x1344..0x1349, 0x1374..0x1376, 0x1385,
0xCEB, 0xCEC; the voice 0xA3; the exit map 0x10A; the map 0x17D; flags
0x6A7, 0x6AD; counters 0xEF..0xF2, 0xC3.

## 9. For the specification and the adapter

- C3, C14: the draws; the roll bands.
- C10: `finish_round`'s lines (5c-6 C18 covers the order; the leading
  `main_player` call is this kind's).
- C16: ties; the sort with equal scores.
- C19: each colour; a player not stable; carried 0.
- C21: every state; bit 29; the demonstration bit.
- C23: each player field.

## 10. Considered and rejected

- One twinkly kind with a colour field: three descriptors (stage F).
- The twinkly as a copy of Chompa's ulcer (5-0 N-14 "near copies"):
  the run step differs in the branch that holds the route calls, the
  speed curve and the light; only rise and sink are shared (§0.5).

## 11. Open questions

- **Q-5c10-13 (against 5-0 §5.2, owner 5d-1).** The tannoy's
  `announce(world)` (5-0's bound `SoundWorld + TimerWorld`; on main, `TannoyWorld`) is called three times
  here (C4 twice, C14). Its owner's plan is not written; this plan uses
  5-0's signature as fixed. Recommended: none; recorded so that 5d-1
  keeps the signature.
  **Answered (2026-12-12, P1-07):** the bound is the bundle `TannoyWorld`
  (`SoundWorld + CutsceneWorld`, 4b-4's `play_sound_later`); the call
  `announce(world)` and its path stay; this unit's bundle names
  `TannoyWorld`; 5-0 §5.2 changes (part A).
- **Q-PC10-1 (plan check 5c-10; text in `chompas_belly.md` §11).** The home
  of `ResultDialog`.
  **Answered (provisional, D-W5-98, 2026-12-22):** core `subsystems::minigame::round`,
  with `dialog: DialogId`; 5c-6 U1 adds it, else its first user.

## 12. Checks

- [x] 36 functions, 36 F ids
- [x] stop points C9, C19; draws C3, C9, C14, C19, C20, C25, C27
- [x] declarations in `src/twinkly_packing.rs` (group report)
