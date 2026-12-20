# Plan: `subsystems::minigame::clinker` (from `ch/clinker.c`, decomp `dd255b2`)

> **Erratum (2026-12-19, 6-0 N15, Q-6-12):** session methods renamed by wave 6's interface plan; the porter uses the fixed names: `replay_active` → `in_replay_mode`.

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

Group 5c-9; the group's shared sections are §0 of `balloon_burst.md`.

## 1. Summary

Clinker's cavern's shooting game in three kinds. The **trigger** (actor
0x2C0) answers the cutscene step: at the map's entrance 1 it hands the player
to the first-person view (once, when ability 0x15 is learned and player
0 has transformation 1), at entrance 2 it shows a camera shot, and
after the closing cutscene it gives the jiggy. The **controller** (0x2BF)
spawns one **target** (0x2C1) per prop, runs the round (the targets left
on a counter, the round's seconds on timer 0; in a replay the time
counts up and is a record), keeps the pooled turn sounds of the two
targets nearest to the player, and says the dialogs. A target mounts on
the wall behind it, reports itself as near, bursts when shot and tells
the controller. 27 functions.

## 2. Contract (ids C)

The target's data block 0 (`TargetBlock`, T2): the controller's marker,
the shown part, the burst's step. The controller's data block 0
(`ClinkerGame`, T3): the targets left, the replay's time, the two
nearest targets with their squared distances and their count;
`placement_value` is the round's seconds (§0.3); `partner` the actor
spawned at the time-up; timer slot 0 the round's. The trigger has no
block; `timer` holds the reward's delay. `is_spawned` (P1-24) is 5a-5's
`func_800D0A9C`; this TU reads it as "given" (the targets stay only
while the jiggy is not given or in a replay), as zubbas' nest: supports
Q-5a5-1. No row has a stop point, a wrap or a random draw unless it says
so; the TU draws no random numbers.

| Id | Original | Reads / writes | Calls, in order | Raw values | Domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|
| C1 | `chclinker_entrypoint_0`, `_1`, `_2` | – | – | the descriptors: target (T1's animation table, update C3, `follow_path`, draw C7, handlers getter, first C2, spawn hook, message C5; no on-remove); controller (no animation table, update C14, `follow_path`, `set_standard_draw`, on-remove C15, first C10, spawn hook, message C20); trigger (update C23, `follow_path`, `set_standard_draw`, on-remove C21's empty, first C21's empty, spawn hook, message C24) | – | the registry's rows | – |
| C2 | `80800000` (target's first update) | block | C8; `replay_active`; `is_spawned(JIGGY)` (both called, in this order, before the test); replay or not given → shown := true; else shown := false, `set_collidable(false)`, `set_active(false)` | – | replay and given, each | – | – |
| C3 | `80800088` (target's update) | – | **1**: C12(owner, actor); **2**: C4; others nothing | declared `int` without a return [D] | states | – | – |
| C4 | `808000F4` (burst) | block, `timer` | not started: `play_script(position, burst sound)`; `create_from_script(position, None, 1.0, 1, flash)`; emitter := particles `run_script(None, position, None, 1.0, shards)`, `set_velocity_cone(−30, yaw − 45, 450, 30, yaw + 45, 600)`, `spawn(emitter, 8)`; emitter := `run_script(…, sparks)`, the cone with speeds 100 and 200, `spawn(emitter, 4)`; `timer` := 0.1; started := true. Started: `step_timer(timer)` → shown := false, `set_active(false)` | the cone's first yaw is truncated to `i32` then to `i16` (wrap), the second only to `i32` (the C's casts); K&R | started or not; timer at and above 0 | – | – |
| C5 | `808002B0` (target's message hook) | – | `SHOT` → `send_to_actor_id(CONTROLLER, messages::TARGET_HIT, 0)` (0x4F, P1-01), C6(2), 1; others 0 | – | – | – | – |
| C6 | `80800304` (target's state change) | block | state 2 → `set_collidable(false)`, `reset_activity_radius(actor, 1)`, started := false; then `start_animation(state)` | K&R | 2 and others | – | – |
| C7 | `80800368` (target's draw) | block | `set_part_selector(3, shown as i32)`; `set_standard_draw` | declared `s32` without a return: the standard draw's result passes through [D]; the port's draw has no result | – | – | – |
| C8 | `808003A8` (mount on the wall) | position | start := position + 100 along the yaw (`add_assign_xz_direction`); end := position − 200 along it; `map_segment_hit(start, end, normal, the actor's word +0x14)` → position := end (the hit), + 5 along the yaw; `sync_marker_rotation`; `refresh_environment_zone` | the C passes the yaw's and the lengths' bits as words (K&R; the callee reads them as floats: the same registers); +0x14 is passed as it is (the framework's word) | hit or not | – | – |
| C9 | `8080045C` (spawn the targets) | the new targets, block | owner := the controller's marker; props := `props_with_id(TARGET_PROP, 40)`; per prop: t := `spawn_at_short(TARGET, prop, the prop's 9-bit field (the yaw))`; t's `scale` := the prop's 23-bit field × 0.01 (stored, not `set_scale`); t's owner := owner; then the controller's targets := count; returns count ≠ 0 | **stop point**: each spawn converts the prop's position (O9); the C passes a pointer to the caller's actor and re-reads it after the spawns (4a g2 F7 [D]): the port keeps `actor`; the 23-bit field as `u32` → `f32`; no new actor: the C writes through null [panic] | 0, 1, 40 props | – | – |
| C10 | `80800574` (controller's first update) | – | `sub_game_hide_timer(0)` | K&R; declared `s32` without a return [D] | – | – | – |
| C11 | `80800598` | block | nearest count := 0 | – | – | – | – |
| C12 | `808005BC` (report as nearest) | the controller's block | d := `squared_distance_to_player(target)` (`i32`, the owner's stop at 2^31); slot := the last i < count with distance[i] < d as `f32`, plus 1 (0 for none); slot 0 → slot 1 := slot 0 (marker and distance), then as 1; slot 0 or 1 → nearest[slot] := the target's marker, distance[slot] := d, count += 1, ≥ 3 → 2; slot 2 → nothing | K&R; the shift copies a stale slot when the count is 0 (not read: the count says one) | counts 0..2; d equal to a distance (strict) | – | – |
| C13 | `808006A4` (the nearest's turn sounds) | block | per i < count: t := `Actors::of_marker(nearest[i])`; `has_passed(t, 0.25)` → pooled sound `play(sound_slots[i], 0, t's position, turn_sounds[0])`; `has_passed(t, 0.8)` → the same with `turn_sounds[1]`; count := 0 | a marker without an actor: the C reads through null [outside the domain] | counts 0..2 | – | – |
| C14 | `808007BC` (controller's update) | block | C13; **2**: `set_counter_value(TARGETS_COUNTER, targets, 0)`; `timer_expired(0)` → C16(3). **3**: the counter. **6**: time := `min_f32(time + delta, 999)`; the counter; `show_counter(TIME_COUNTER, time as i32, 0)`. 7, others: nothing | K&R; the time truncated (`trunc`) | states; time at 999 | – | – |
| C15 | `808008C0` (controller's on remove) | – | C16(5) | – | – | – | – |
| C16 | `808008E0` (controller's state change; 79 lines) | block, `partner` | only when the state differs from the current one: **2**: `unlock_replay_entry(0x6C)`; `show_counter(TARGETS_COUNTER, targets, 0)`; `start_timer(0, placement_value as f32, placement_value)`; `enable_timer(0, true)` (P4-01). **4**: `start_track_at(0x10, −1)`; C17(0x1372); `timer_running(0)` → `enable_timer(0, false)`; partner → `send_to_marker(partner, DISMISS, 0)`, partner := none. **5**: `hide_counter(TARGETS_COUNTER)`; replay → `hide_counter(TIME_COUNTER)`; else `timer_running(0)` → `enable_timer(0, false)`, then `hide_counter(TIME_COUNTER)`. **3**: `defer_message(actor, 0)`; C17(0x1371). **9**: p := `main_player`; `set_on_arrival(p, None, 0)`; `send_interrupt(p, 0x8F)`, `(p, 0x62)`; `send_interrupt_with_word(p, 0x61, 0)`; C17(`record(RECORD)` ≠ 0 ? 0x137C : 0xCEC); `set_input_frozen_of(main_player, true)`. **6**: time := 0; `show_counter(TARGETS_COUNTER, targets, 0)`; `show_counter(TIME_COUNTER, 0, 0)`. **7**: `submit_record(LOWER_IS_BETTER, RECORD, time as i32)`: beaten → 0x137D, equal → 0x137E, worse → 0x137F; `start_track_at(0x10, −1)`; C17(that dialog). **8**: C17(0xCEB). Then `start_animation(state)` | K&R; the C leaves the dialog unset for another result (none exists: `RecordResult` has three) | each state; the same state again | – | – |
| C17 | `80800BDC` (say) | – | options by the dialog: 0x1371, 0xCEC, 0x137C → 0x23; 0x1373 → 7; 0xCEB → 0x144; 0x1372 and every other → 0x22 and `set_input_frozen_of(main_player, true)`; `tannoy::announce` (bound `TannoyWorld`, P1-07); `say(marker, dialog, options, Some(position), 0xA3)` | returns 1, read by no caller (dropped, §7) | the six dialogs and another | – | – |
| C18 | `80800C9C` (dialog number) | block | 0x137C → `record(RECORD)` widened; 0x137D..0x137F → time truncated to `i32`; others 0 | 0x137C has no `return`: the record's value passes through [D] (checked in the compiled original: the call's result is the function's) | – | – | the block read with an extra argument |
| C19 | `80800D24` (dialog ended) | – | dialog := `current_dialog()` (the UI's; the argument is not read); 0x1372 → `start_cutscene(CUTSCENE_MAP, CUTSCENE)`; 0x137C → C17(0xCEC); 0xCEC → `set_input_frozen_of(main_player, false)`, C16(6); 0x137D..0x137F → C16(8); 0xCEB → answer > 0 ? `restart_replay_entry` : `leave_replay_entry`; 0x1371, others: nothing | – | each dialog; answers −1, 0, 1 | – | – |
| C20 | `80800E1C` (controller's message hook) | block, `partner` | `MAP_LOADED` (0x49, P1-02): C9 → C11; replay → C16(9); else not given(JIGGY) → C16(2). `messages::TARGET_HIT` (0x4F, a target hit; P1-01): targets −= 1; ≠ 0 → `start_track_at(0xE, −1)`; else C16(replay ? 7 : 4). `AFTER_LOOP`: partner := `spawn_at_actor(TIME_UP_ACTOR, actor)`'s marker. `DIALOG_CHOICE` → C18(high, low), its result. `DIALOG_ENDED` → C19(high, low). `PARTY_DEFEATED` → C16(5). `PLAYER_DIED`: not replay → 0; else C16(8). Handled 1, others 0 | `AFTER_LOOP`'s spawn: **stop point** (O9) and the caller's actor re-read (as C9); no new actor: the C reads through null [panic] | each message; targets 1 and 2 left | – | – |
| C21 | `80800FFC`, `80801004` (trigger's first update and on remove) | – | nothing | – | – | `Some` of an empty function (I19) | – |
| C22 | `8080100C` (trigger's cutscene step) | `timer` | `cutscene_runs(CUTSCENE)` → `start_node_camera(marker, None, 1, 0x900)`, `start_animation(3)`, `timer` := 0.15, return. By `map_entrance`: **1** → `ability_learned(0x15)` and `transformation_of(slot 0)` = 1 and not `replace_progress_flag(FIRST_AIM, true)` (in this order; the flag is set only when the first two hold) → `start_animation(2)`, `start_node_camera(marker, None, 5, 0x2020)`, `enter_first_person(main_player)`; **2** → `start_animation(4)`, `start_node_camera(marker, None, 3, 0x2000)`; others nothing | K&R: the second argument (the message's) is not read | cutscene or not; entrances 1, 2, others; each condition | – | – |
| C23 | `8080112C` (trigger's update) | `timer` | **3**: `step_timer(timer)` → `spawn_collectible(JIGGY, None, 1, None)`, `start_animation(1)`; others nothing | the C passes an extra argument to the timer step (not read) | – | – | – |
| C24 | `808011A8` (trigger's message hook) | – | `MAP_LOADED` (0x49, P1-02) → C22, 1. `SHOT_END`: state 4 → `set_input_frozen_of(main, false)`, `send_interrupt(main, 0x73)`, `start_animation(1)`, not given(JIGGY) → C17(actor, 0x1373); 3 in every state. `DIALOG_ENDED` → `set_input_frozen_of(main, false)`, 1. `FIRST_PERSON_RAISED`: state 2 → `send_interrupt(argument as a player slot, 0x73)`, `start_animation(1)`, `release_pod_camera`, `send_interrupt(main, 0x99)`, 1; other states 0. Others 0 | `main` read per call | each message and state | – | – |

Exceptions to O6/O7: none. O9: C9, C20.

## 3. State (ids T)

- **T1 `ClinkerData`** (`Content::minigames.clinker`, ROM): the target's
  animation table, the burst's sound and three particle records, the two
  turn sounds, the two pooled-sound slots (four bytes, two read). No
  variables.

## 4. Types (ids T)

```rust
pub struct TargetBlock { pub owner: Option<MarkerId>, pub shown: bool, pub burst_started: bool } // T2 [O1 ×2]
pub struct ClinkerGame {                                                                          // T3
    pub targets: i32, pub time: f32,
    pub nearest: [Option<MarkerId>; 2], pub distances: [f32; 2], pub nearest_count: i32,
}
// target_states: STANDING 1, BURSTING 2; states: WAITING 1, PLAYING 2, TIME_UP 3, CLEARED 4,
// CLOSED 5, REPLAY_PLAYING 6, REPLAY_DONE 7, LEAVING 8, REPLAY_INTRO 9;
// trigger_states: IDLE 1, AIMING 2, REWARD 3, WATCHING 4
```

The C views the controller's block +0x08 also as four markers (C13's
loop): only two are read (the count is at most 2), so
one array of two.

## 5. Functions (ids F)

| Id | Original | Rust item | Kind | Row | |
|---|---|---|---|---|---|
| F1 | `chclinker_entrypoint_0` | `target_info` (with `target_entry`) | ported | C1 | fixed |
| F2 | `80800000` | `target_first_update` | ported | C2 | fixed |
| F3 | `80800088` | `target_update` | ported | C3 | fixed |
| F4 | `808000F4` | `burst` | ported | C4 | preferred |
| F5 | `808002B0` | `target_on_message` | ported | C5 | fixed |
| F6 | `80800304` | `target_change_state` | ported | C6 | preferred |
| F7 | `80800368` | `target_draw` | ported | C7 | fixed |
| F8 | `808003A8` | `mount_on_wall` | ported | C8 | preferred |
| F9 | `chclinker_entrypoint_1` | `controller_info` | ported | C1 | fixed |
| F10 | `8080045C` | `spawn_targets(world, actor) -> bool` | ported | C9 | preferred |
| F11 | `80800574` | `controller_first_update` | ported | C10 | fixed |
| F12 | `80800598` | `clear_nearest` | ported | C11 | preferred |
| F13 | `808005BC` | `report_nearest(world, controller: Option<MarkerId>, target)` | ported | C12 | preferred |
| F14 | `808006A4` | `nearest_sounds` | ported | C13 | preferred |
| F15 | `808007BC` | `controller_update` | ported | C14 | fixed |
| F16 | `808008C0` | `controller_on_remove` | ported | C15 | fixed |
| F17 | `808008E0` | `change_state(world, actor, state)` | ported | C16 | fixed |
| F18 | `80800BDC` | `say(world, actor, dialog: TextId)` | ported | C17 | preferred |
| F19 | `80800C9C` | `dialog_number -> i32` | ported | C18 | fixed |
| F20 | `80800D24` | `dialog_ended` | ported | C19 | fixed |
| F21 | `80800E1C` | `controller_on_message` | ported | C20 | fixed |
| F22 | `chclinker_entrypoint_2` | `trigger_info` | ported | C1 | fixed |
| F23 | `80800FFC` | `trigger_first_update` (empty) | ported | C21 | fixed |
| F24 | `80801004` | `trigger_on_remove` (empty) | ported | C21 | fixed |
| F25 | `8080100C` | `trigger_cutscene_step(world, actor)` | ported | C22 | preferred |
| F26 | `8080112C` | `trigger_update` | ported | C23 | fixed |
| F27 | `808011A8` | `trigger_on_message` | ported | C24 | fixed |

27 originals, 27 entry points. Bundle `ClinkerWorld` over `ActorWorld`,
`LocalsWorld`, `ContentWorld`, `ProgressWorld`, `PlayerWorld`,
`TalkWorld`, `TimerWorld`, `SceneWorld`, `SessionWorld`,
`CollectiblesWorld`, `SoundWorld`, `RenderWorld`, `FrameworkWorld`,
`SpatialWorld`, `MinigameWorld`, `TannoyWorld` (`SoundWorld + CutsceneWorld`,
C17's `announce`; P1-07), the UI, the pods.

## 6. The cut

One file `clinker.rs`: the mapping's one target, three kinds in the
TU's order (target, controller, trigger). No helper: C16 is 79 lines.

## 7. Idioms

- C16: `if state != kind_state(actor) { match state { … } start_animation(…) }`.
- C17: the options by a `match` with the 0x1372/default arm last; the
  constant result is dropped (no caller reads it).
- C12: the slot search as a loop over the filled slots, as the C.
- C20: the argument's halves as `(i16, i16)` (high the dialog).

## 8. Names (ids N)

N1 `TARGET` (0x2C1), `CONTROLLER` (0x2BF), `TIME_UP_ACTOR` (0x178),
`TARGET_PROP` (0x2BA), `MOST_TARGETS` (40), `JIGGY`
(`CollectibleRef(0x35, 1)`), `RECORD` (0x94), `TARGETS_COUNTER` (0x103),
`TIME_COUNTER` (0xCC), `TIME_CAP` (999), `CUTSCENE` (0x87),
`CUTSCENE_MAP` (0x187), `AIM_ABILITY` (0x15), `REPLAY_ENTRY` (0x6C). N2
flag `FIRST_AIM` (0x6BA). N3 texts: time up 0x1371, cleared 0x1372, the
trigger's 0x1373, replay intro 0x137C, the replay results
0x137D..0x137F, `READY` 0xCEC, `PLAY_AGAIN` 0xCEB. N4 interrupts 0x61,
0x62, 0x73, 0x8F, 0x99 and tracks 0xE, 0x10 raw until 4c and bt-audio
name them.

## 9. For the specification and the adapter

- C9: the spawn's conversion (O9) and the scale's `u32` → `f32`.
- C12: the squared distance's stop at 2^31 (the owner's).
- C18: the record returned for 0x137C (the [D] pass-through).
- C22: the condition's order (the flag set only after the first two).

## 10. Considered and rejected

- `Option<f32>` for the distances: the C compares all filled slots; the
  count says which are filled, so plain floats.
- Splitting the TU into three modules (one per kind): the mapping has one
  target; the kinds are short.
- Keeping C17's result: always 1 and not read.

## 11. Open questions

- 0x4F (`DISMISS`) means "a target is hit" here (target to controller)
  and "go away" (controller to its partner): Q-5c9-2. Answered by
  P1-01 (`balloon_burst.md` §0.4): the hit is the module constant
  `clinker::messages::TARGET_HIT` (P), the "go away" stays `DISMISS`.
- `set_on_arrival` for a player slot with `None` (C16, 9) and
  `enter_first_person` (C22): 4c's `Drone` and 5a-1's demand; as there
  (no new question).
- 5a-5's Q-5a5-1: this TU's reading supports it (no new question).

## 12. Checks

- [x] every function has a row and an F id (27)
- [x] stop points: C9, C20 (O9); no random draws
- [x] raw values named (K&R calls, the missing returns, C18 checked in
      the compiled original, the cone's casts, the words passed as floats)
- [x] no values of initialised data, no quoted C
- [x] declarations in the scratch crate (`src/clinker.rs`); `cargo check`
      passed
