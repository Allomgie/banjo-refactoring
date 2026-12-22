# Plan: `actors::npc::madame_grunty` (from `ch/madamegrunty.c`, decomp `dd255b2`)

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

> **Plan check 5c-5 (2026-12-22):** §2 names every original in full (tool check); names aligned to main at `29b3c97` (record `claude-workspace/wave5/coord/plancheck/PC_5c-5.md` §4): `Message::DIALOG_AIM_YOURSELF` (0x52), `Message::DIALOG_FRAME_SHOT` (0x57), `drawn_this_frame`, the flag views as 4a named them, and the other calls listed there; items missing on main are in its §5, open points in its §6 (not answered here).

Group 5c-5; shared sections in `jolly_roger.md` §0. The TU's tent door
(`chmadamegrunty_entrypoint_1`, `func_80800A30_chmadamegrunty`) is 5a-1's
`madame_grunty_tent_door` (`ice_key_vault_door.md` C26, F26); the two
parts share no variable and no table (5a-1 §1).

## 1. Summary

**Madame Grunty**, the fortune teller in her Witchyworld tent. When the
player stands in her territory she takes the player over as a drone, walks
the player to her and opens a dialog (one text for the forms she reads
for, another for the rest). The fortune is a weighted roll over eight
rows whose ability condition holds: a cheat effect with a jingle, items,
one health, or a bad fortune (a sound sequence of the crystal ball, one
health lost, the player thrown out). After each visit, with a chance of
a quarter, she closes the tent (message `CLOSE` to the door) for a while
and opens it again (`OPEN`). 15 functions; nothing merged, split or
dropped.

## 2. Contract (ids C)

No local block, no data block. Views (`jolly_roger.md` §0.3): the state
(territory bits 15..10); `kind_latch` (lifecycle bit 20: "close the tent
after this visit"); `timer` (+0x58, T25); the roll's row index kept in
`target_pitch` (+0x50) as a word (T26: `word_of` / `float_of_word`). The
main player is `main_player()` (`func_800F54E4`). `start_dialog` is the
kit's `_subaddiedialog_entrypoint_11(marker, text, options, position,
camera)`; every call here passes no position (`None`) and camera 0x43. **Plan check 5c-5:** main's `kit::talk::start_dialog` takes `camera_target: &Vec3`, not an `Option`; the change to `Option<&Vec3>` is 5b-5 U5's first task (D-W5-67, PC_5b-5 M2), whichever of this unit and 5b-5 U5 lands first makes that change, the other uses it (PC-5c5-6, D-W5-82; `PC_5c-5.md` §5 M4). `chance` and `next_float_in` are `bt_core::math::rng::Rng`'s; `reset_activity_radius` is `kit::util`'s (`_subaddieDll_entrypoint_4`, was `clear_activity_radius`).

| Id | Original | Reads / writes | Calls, in order | Raw values | Domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|
| C1 | `chmadamegrunty_entrypoint_0` | – | – | descriptor: update C3, alternative update `follow_path`, draw `func_8010A730` (4a's draw hook that draws nothing, 5-0's table of hook values), first update C2, spawn hook `construct_from_argument`, message C4; no on-remove, no handlers | – | registry row | – |
| C2 | `func_80800018_chmadamegrunty` (first update) | state, `timer` | flag `TENT` (0xA02, 5a-1's tent flag) set → `start_animation(actor, 7)`, `timer` := 20 | declared `int` without a return [D]; the state is set without C12's arm for 7 (no activity radius, no dialog) | flag set or clear | – | the result |
| C3 | `func_8080005C_chmadamegrunty` (update) | state, `timer`, `kind_latch` | State 1: C5. 5: C14 false → `change_health(main, −1)` (4c), C7. 6: `step_timer(&timer)` (bt-core, true when it runs out this frame) → C12(`kind_latch` ? 7 : 1), `kind_latch` := false. 7: `step_timer_or_expire(&timer)` and `dialog_may_start()` and `start_dialog(marker, 0x10CB, 0, None, 0x43)` (each only if the one before held) → C12(1), `send_to_actor_id(MADAME_GRUNTY_TENT_DOOR, door::messages::OPEN, 0)`, `reset_activity_radius(actor, false)`. Others (2, 3, 4 and the rest): nothing | state 1 falls into state 4's empty arm (no effect) | states 1, 5, 6, 7, others | – | – |
| C4 | `func_80800198_chmadamegrunty` (message hook) | – | `DIALOG_ENDED` (0x2E) → C11(dialog: high half, answer: low half, both `i16`); `PLAYER_NOTICE` (0x32) → C8. Handled 1, others 0 | the argument as a union of a word and two halves | – | – | – |
| C5 | `func_80800200_chmadamegrunty` (invite the player) | state | p := main; `is_present(p)` and `is_noticeable(p)` and `player_in_territory(actor)` and not `has_transformation_in(p, 0x10000)` (each only if the ones before held) → `Drone::reset_walk(p)`, `Drone::set_on_arrival(p, forward_player_notice, marker)`, `walk_to(p, position, pace 170)` (4c's `_badrone_entrypoint_16` pace), C12(2), `main_enter_pod_with_node_camera(marker, None, 0xAE, 0x20)` | the actor as a word pointer (position at word 1) | the four tests | – | – |
| C6 | `func_808002BC_chmadamegrunty` (send the player out) | state, `kind_latch` | point := `set_xz_direction(yaw, 400)`, `add_assign(point, position)`; `set_control_lock(main, 0)`; `Drone::reset_walk(main)`; `Drone::set_on_arrival(main, forward_player_notice, marker)`; `walk_to(main, point, pace 170)`; C12(4); `kind_latch` := `chance(0.25)`; latch → `send_to_actor_id(MADAME_GRUNTY_TENT_DOOR, door::messages::CLOSE, 0)`; `main_release_pod(false)` | K&R | latch true or false | `chance` as a stub | – |
| C7 | `func_808003B0_chmadamegrunty` (throw the player out) | state, `timer`, `kind_latch` | `set_control_lock(main, 0)`; `send_interrupt_with_value(main, 0x44, yaw)` (4c); C12(6); `timer` := 1.5; `kind_latch` := `chance(0.25)`; latch → `send_to_actor_id(…, door::messages::CLOSE, 0)`; `main_release_pod(false)` | – | latch | `chance` as a stub | the interrupt's reply |
| C8 | `func_80800460_chmadamegrunty` (`PLAYER_NOTICE`: the player arrived) | state, `kind_latch` | State 2: `has_transformation_in(main, 0x201)` false → `start_dialog(marker, 0x10A0, 15, None, 0x43)`, C12(3); true → `start_dialog(marker, 0x109F, 15, …)`, C12(3); then `set_control_lock(main, 2)`. State 4: C12(`kind_latch` ? 7 : 1), `kind_latch` := false. Others nothing | K&R | states 2, 4, others; the form | – | `start_dialog`'s result |
| C9 | `func_80800564_chmadamegrunty` (roll the fortune) | `target_pitch` (word) | total := the weights of the rows whose ability is −1 or `ability_learned(ability)` (8 rows, in order); r := `next_float_in(0, total)`; again over the rows in order, with the same test (called again): sum += weight; r ≤ sum → `target_pitch` := `float_of_word(i)`, returns 0x10A1 + i. None → 0 | K&R; the row index stored as the bits of a float field (T26); `ability_learned` is called twice per row | no row eligible → 0 (then C11 starts dialog 0: outside the domain); the sums in the same order make r ≤ the last sum | `next_float_in` as a stub | – |
| C10 | `func_80800670_chmadamegrunty` (grant the fortune) | `target_pitch`, state, `timer` | i := `word_of(target_pitch)`. 0 → `unlock_cheat(Cheat(6))` (4b), `start_track(0xE)`, `start_dialog(marker, 0x10A9, 0xE, None, 0x43)`. 1..5 → `add_items(row i's reward, row i's count)` (5a-5), C6. 6 → `change_health(main, 1)`, C6. 7 → `start_animation(actor, 5)`, `timer` := 4. Others nothing | K&R; a point (position + the yaw's xz direction × 400) is computed and not used; the C casts the two halves to pointers for the call (no effect) | i 0..7 (written by C9 only) | – | the unused point (pure calls) |
| C11 | `func_80800784_chmadamegrunty` (dialog ended) | – | 0x109F → `start_dialog(marker, C9(), 0xE, None, 0x43)`. 0x10A9, 0x10A0 → C6. 0x10CA, 0x10CB → nothing. Others → C10 | K&R with the actor as a word pointer; **[D]** C9, C6 and C10 are called without arguments: the compiled original keeps the actor in the first argument register at each call (checked against the oracle ELF), so each gets the actor; the answer is not read; an empty `if` (no effect) | the dialogs | – | – |
| C12 | `func_8080082C_chmadamegrunty` (set the state) | state, `timer` | `start_animation(actor, state)`; state 7 → `reset_activity_radius(actor, true)`, `timer` := 60, `start_dialog(marker, 0x10CA, 4, None, 0x43)` | **[D]** `start_animation` is called without arguments: the registers still carry C12's own two parameters (checked against the oracle ELF) | 7 or not | – | `start_dialog`'s result |
| C13 | `func_80800898_chmadamegrunty` | – | returns `low <= value && value < high` | – | – | – | – |
| C14 | `func_808008D4_chmadamegrunty` (the crystal-ball sounds) | `timer` | prev := `timer`; ran_out := `step_timer(&timer)`; for the 9 rows in order: `C13(timer, prev, remap_clamped(row.time, 0, 1, 4, 0))` → C15(row.sound, row.pitch). Returns not ran_out | the four-second sequence as a time remapped onto the counting-down timer | per row: crossed this frame or not | – | – |
| C15 | `func_808009AC_chmadamegrunty` (play one ball sound) | – | s := `new_one_shot(actor, position)` (4a g1); `run_sound_script(s, position, ball script)`; `set_sound(s, sound)`; `set_pitch(s, next_float_in(−0.05, 0.05) + pitch)`; `play(s)` | the source as `u8` (4a's `SourceId(u8)`); the second parameter is a sound id (the decomp names it `pitch_id`) | – | stubs | the script call's result |

Exceptions to O6/O7: none (C10's unused point is pure and may be left
out, PORTING_GUIDE §6.7). O9: no stop points (no float-to-integer
conversion; C9's store is a bit copy).

## 3. State (ids T)

No state in `Content::npc`. Table (read-only): T1 `MadameGruntyData` with
the eight fortune rows, the nine ball sounds and the sound script.

## 4. Types (ids T)

```rust
/// T2. One fortune row (ROM): reward item, needed ability (−1: none),
/// count, an unread half, weight.
pub struct Fortune { pub reward: i16, pub ability: i16, pub count: i16, pub unread_06: i16, pub weight: f32 }
/// T3. One crystal-ball sound (ROM): sound id, time as a fraction, pitch.
pub struct BallSound { pub sound: i32, pub time: f32, pub pitch: f32 }
/// T1.
pub struct MadameGruntyData { pub fortunes: [Fortune; 8], pub ball_sounds: [BallSound; 9], pub ball_script: SoundScriptRef }
pub mod states { /* WAITING 1, CALLING_IN 2, READING 3, SENDING_OUT 4,
    BAD_FORTUNE 5, THROWN_OUT 6, CLOSED 7 */ }
```

The state names are by use (C3, C8, C12).

## 5. Functions (ids F)

| Id | Original | Rust item | Kind | Row | |
|---|---|---|---|---|---|
| F1 | `chmadamegrunty_entrypoint_0` | `madame_grunty_info` | ported | C1 | fixed |
| F2 | `80800018` | `first_update` | ported | C2 | fixed |
| F3 | `8080005C` | `update` | ported | C3 | fixed |
| F4 | `80800198` | `on_message` | ported | C4 | fixed |
| F5 | `80800200` | `invite_player` | ported | C5 | preferred |
| F6 | `808002BC` | `send_player_out` | ported | C6 | preferred |
| F7 | `808003B0` | `throw_player_out` | ported | C7 | preferred |
| F8 | `80800460` | `player_arrived` | ported | C8 | preferred |
| F9 | `80800564` | `roll_fortune -> i32` | ported | C9 | preferred |
| F10 | `80800670` | `grant_fortune` | ported | C10 | preferred |
| F11 | `80800784` | `dialog_ended(dialog, answer)` | ported | C11 | fixed |
| F12 | `8080082C` | `set_state(state)` | ported | C12 | preferred |
| F13 | `80800898` | `in_range(low, high, value) -> bool` | ported | C13 | preferred |
| F14 | `808008D4` | `run_ball_sounds -> bool` | ported | C14 | preferred |
| F15 | `808009AC` | `play_ball_sound(sound, pitch)` | ported | C15 | preferred |

15 originals, 15 items. Not merged: C6 and C7 share the latch roll and
the release (three statements); a helper for them is the porter's choice
inside the module, not a merge of originals.

## 6. The cut

`madame_grunty.rs` (F1 to F15), the mapping's target. The tent door is
5a-1's `madame_grunty_tent_door`.

## 7. Idioms

- C3 state 7 and C5: the C's `&&` chains as Rust `&&` (the later calls
  only when the earlier hold).
- C9: two passes over the rows as the C has them (the ability test is
  called in both); the index through `float_of_word` into `target_pitch`
  and back with `word_of` in C10 (T26).
- C11, C12: the calls without arguments get the actor (and C12's state)
  as explicit arguments.

## 8. Names (ids N)

N1 flags: `TENT` (0xA02; 5a-1's "the tent's" flag, unnamed in the
header; one constant of `GameFlag`, shared with 5a-1). N2 actor id:
`MADAME_GRUNTY_TENT_DOOR` (0x3D4, 5a-1's). N3 messages: `door::messages::OPEN`,
`door::messages::CLOSE` (0x07, 0x08, 5a-1). N4 texts: `OFFER` 0x109F, `REFUSE`
0x10A0, `FORTUNE_BASE` 0x10A1 (+ the row), `CHEAT_FORTUNE` 0x10A9,
`CLOSING` 0x10CA, `REOPENING` 0x10CB. N5 transformation masks (4c T3, bit `id − 1`):
`CLOCKWORK` (0x10000, not invited) and `BK | BANJO` (0x201, the forms
she reads for). By use: interrupt `THROWN_OUT`
(0x44, 4c's `InterruptId`, no name there); `Cheat(6)`; track 0xE; pod
node 0xAE with flags 0x20; control-lock modes 0 and 2 (4c's).

## 9. For the specification and the adapter

- C9: at least one row eligible (else dialog 0 starts).
- C10: the index is 0..7 (only C9 writes it; dialog 0x10A1 + i ends
  only after C9).
- `chance`, `next_float_in`, the sound calls as stubs.
- `func_800F4924`: 4c's `change_health(player, delta)`; 4b g4's stand-in
  calls it `set_player_health` (the owner's name is taken).

## 10. Considered and rejected

- Folding C2's start into C12(7): C2 sets the state without C12's arm
  (no dialog, no activity radius, timer 20 not 60); a call to C12 would
  add observable calls.
- Dropping C9's second ability test (using the first pass's result): the
  calls are the C's; kept.

## 11. Open questions

None new. The door messages and the tent's flag and actor id are
5a-1's (shared TU, 5-0 §7.2).

## 12. Checks

- [x] every function has a row and an F id (15)
- [x] stop points: none
- [x] raw values named (the word in `target_pitch`, the calls without arguments, the `u8` source)
- [x] no values of initialised data, no quoted C or assembly
- [x] declarations in the scratch crate (`src/npc/madame_grunty.rs`); `cargo check` passed
