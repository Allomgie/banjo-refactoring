# Plan: `subsystems::minigame::chris_p_bacon` (from `ch/fishshootgame.c`, decomp `dd255b2`)

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

Group 5c-10; the group's conventions, flag views, messages and questions
are in `chompas_belly.md` §0.

## 1. Summary

Chris P. Bacon's game: the pig surfaces in the lagoon, explains, and
for 60 seconds the player shoots the fish that swim at him; a fish that
reaches his mouth bites him and the round is lost; when the time runs
out unbitten he hands out the jiggy. Three kinds: the **host** (0x1BE,
Chris), his **double** (0x1D0: a second model that follows him and plays
his states; no functions of its own), the **fish** (0x1BF). 25
functions; the host uses the sub game (5c-6) but none of the shell's
helpers: its on-remove differs from F-H2 (§10).

## 2. Contract (ids C)

The host's data block 0 is `ChrisPBaconGame` (T2); its `timer` the spawn
period; `partner` the double's marker. The fish's `partner` is the
host's marker, `timer` its speed, `target_pitch` the water height, its
local words 0..2 the point it swims at (Chris's mouth). Progress flag 0
is the round's "fish flee" (`FISH_FLEE`, Q-5c10-11). No row has a stop
point, a wrap or a draw unless it says so.

| Id | Original | Reads / writes | Calls, in order | Raw values | Domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|
| C1 | `chfishshootgame_entrypoint_0` to `_2` | – | – | descriptors: host (update C11, on-remove C3, no first update: the set-up runs on `ACTIVATED`, message C14); fish (first C18, update C19, message C20, the framework's on-remove); double (only framework functions) | – | the registry's rows | – |
| C2 | `8080000C` (set-up; run by `ACTIVATED`) | block | `sub_game_hide_timer(0)`; jiggy `(0x21, 1)` collected and no ending cutscene → `mark_for_deletion`, return; home := position; spawn points from `props_of_id(0x1C0, 20)`, count, last := −1, each point by `prop_position_short` (`_gspropctrl_entrypoint_10`); the deep point by `first_prop_with_id_near(0x1C1, actor)` and `prop_position`; water := `ground_height_below(position)`; scale := `skeleton_scale(…)` of the model (`_dbskeleton_entrypoint_1` over two model getters); lowest := 32000; `defer_message(actor, 1)` (the double); `sub_game_start(game, NONE)`; `game.set_view(&view)` (5c-6's `SubGame::set_view`, `_susubgame_entrypoint_12`; the view a ROM record) | the points are `i16` triples | collected or not | the prop handles | – |
| C3 | `80800178` (on remove) | block | `sub_game_hide_timer(0)`; track 0x53 playing → fade it (0, 4000), stop it; open → `sub_game_close` | – | – | – | – |
| C4 | `808001F0` (splash) | – | point := position with y := water; `particles_at(point, 0, 1.0, 1, splash)`; emitter := `slot_emitter(1)`; `set_emitter_floor(emitter, y as i16)` (`func_800BA4D0`); `set_emitter_callback(emitter, splash_callback)` (`_fxsplash_entrypoint_0`); end := point − 200 y; `run_particle_script(emitter, point, end, 1.0, bubbles)`; quick sound | **stop point**: the float to `i16` conversion of the water height (O9) | – | the callback reference | – |
| C5 | `808002E8` (squeal) | – | `set_default_pitch(pitch)`; quick sound | – | – | – | – |
| C6 | `80800320` (hand out the jiggy) | – | `spawn_collectible((0x21, 1), position, 4, marker)`; `sub_game_run_shot(game, 0, 0x2090, None)` | the C computes a lowered copy of the position that nothing reads [D] | – | – | the copy |
| C7 | `808003B0` (set state; 120 lines) | state, block, `timer`, flag 0 | same state → return. **13**: `sub_game_close`, squeal 0.8, `mark_for_deletion`, `delete_marker(partner)`, return. **2** (not from 1): `frame_players(3, 1, 0)`, dialog 0xFEF. **10**: phase 0, rate 0.05, bitten := false, flag 0 := false. **12**: from 4 → `start_track_if_free(0x16)`, fade and stop 0x53, flag 0 := true, dialog 0x1024, `frame_players(3, 1, 0)`, `dialog_camera_point(mouth − 60 y)`; else dialog 0x1023, squeal 1.2, `frame_players(5, 1, 0)`. **11**: `sub_game_run_shot(0xB, 0x2090)`, flag 0 := true. **4**: `sub_game_close`; `timer` := 0; `start_timer(0, 60, 60)`; `enable_timer(0, true)`; `start_track_if_free(0x53)`. **5**: `enable_timer(0, false)`; quick sound; bitten := true; set flag 0 at the end. **7**: C4; set flag 0 at the end. **3**: squeal 1.0. **6**: rate 0.1; phase < 0.5 → phase := 1 − phase. **8**: dialog 0xFEE, `frame_players(3, 1, 0)`. **9**: phase 0.5; deep y := home y; home y += 900; rate 0.1; `sub_game_run_shot(4, 0x2090)`. Then `play_animation(actor, state)`, `play_animation(double, state)`; a dialog and no cutscene running → `say(marker, dialog, 0xA, position, 0x63)`; then flag 0 set (5, 7) | – | each state; from 1 and 4 or not; a cutscene or not | – | – |
| C8 | `8080076C` (dialog ended) | – | the dialog: 0xFEC → next 0x105E (options 0x4E); 0x105E → `set_flag(0x449)`, then as 0xFED: next answer 1 ? 0x1025 : 0x1026; 0xFEE → C6; 0xFEF → `frame_players(5, 1, 0)`, next 0x105F (0x4E); 0x105F → as 0xFED; 0xFF0 → state 9; 0x1023 → 4; 0x1024 → 11; 0x1025 → close an open sub game, state 3; 0x1026 → close an open sub game, state 1; 0x1060 → state 1. Then a state → C7; a next dialog → `say(next, options, position, 0x63)` | options otherwise 0xE | each dialog; answer 1 or not | – | – |
| C9 | `808009C0` (approach talk) | the approach record (T3) | flag 0x449 set → options \|= 0x42; else options &= !0x40; `talk_on_approach(actor, position, &approach)` | **alias store** (O8): the C writes the ROM-initialised record; the port's record is state (§0.2) | flag set or not | – | – |
| C10 | `80800A28`, `80800A90` (the mouth) | block | `mouth_offset` := scale × the y of bone 0x5D's pose (`bone_pose(skeleton, 0x5D)`); the point := position + (offset + 60) y | – | – | – | – |
| C11 | `80800D48` (host update; 72 lines) | state, block, `timer`, partner | C10; camera target := the mouth less 60 y; `keep_camera_near(point, 340, 0, 160)` (`func_8010C788`); target y += 340; `look_at_point(target, 2500, 0, 10)` (`func_8008FB10`). **1**: C9. **4**: `timer_expired(0)` → C7(12); else `timer` −= dt, below 0 → **random** loop: `random_int_in(0, count)` until it differs from last; last := it; `defer_message(actor, 0)`; `timer` := `(1 − timer_time(0) / 60) × −1.5 + 4`. **5**: animation passed 0.999 → `start_track_if_free(0x17)`, fade and stop 0x53, C7(6). **6, 11**: C13(7, 1.0). **9**: C13(13, 1.0), then as 8: `play_quick_at_times(position, sounds, times)`. **3**: passed 0.02 → C4; 0.8 → squeal 1.1; animation time in (0.2, 0.8) → C12; 0.999 → C7(10). **10**: C13(12, 0.5). **7**: time < 0.8 → C12; 0.9 → squeal 1.0; 0.999 → C7(bitten ? 2 : 8). Then partner → its actor's position := the host's | the draw loop ends only when two or more points exist (count 1: an endless loop [D]; the port's loop is the same) | states; counts 1, 2 | – | – |
| C12 | `80800C24` (the bubbling loop) | actor +0x5F | no source → source := `sfx_loop(0, 0, loop sound)`; `sfx_loop(source, 0, None)` | the source a byte | – | – | – |
| C13 | `80800C78` (bob) | block's phase and rate | phase += rate × dt; past the limit → phase := limit, C7(next); y := home y + (deep y − home y) × 2 × (the phase folded at 0.5); C12 | – | below or past the limit | – | – |
| C14 | `80801110` (host message hook) | block | `ACTIVATED` → C2, an ending cutscene → `play_animation(8)`; `AFTER_LOOP` 0 → C16, 1 → C15; `DIALOG_ENDED` → C8(high, low); `POD_NODE_REACHED` 0 → the jiggy's marker (`collectible_marker((0x21, 1))`) → its position with y := lowest := min(y, lowest), else the host's position; `main_pod_look_at(point)`; reply 3; other arguments: the mouth, `main_pod_look_at`, 3; `SHOT_END` 0 → `frame_players(3, 1, 0)`, `say(0xFF0, 0xE, position, 0x63)`, 4, else 3; `DIALOG_CAMERA` → `dialog_camera_frame(framing, scale)`; `DIALOG_SHOT` → `sub_game_show_intro(low, high)`, its result. Handled 1, others 0 | the halves | each message | – | – |
| C15 | `80800AF0` (spawn the double) | partner | `spawn_at_point(0x1D0, position, 0)`; partner := its marker | **stop point** (spawn) | – | – | – |
| C16 | `80800B30` (spawn a fish) | block | point := spawn point [last] as floats; y := host y + **random** `next_float_in(−200, 0)`, clamped to deep y below and home y above; `spawn_at_point(0x1BF, point)`; fish partner := host; fish `timer` := phase × 100 + 100; fish `target_pitch` := water | **stop point** (spawn) | below, inside, above | – | – |
| C17 | `80801358`, `808013B8` (aim, swim) | fish | target := the host's mouth (C10 on the partner's actor); `angles_to(position, target)` → pitch := −first, yaw := second; swim: local speed := `timer` × dt; `move_actor(0x100008)`; y above water − 40 → y := water − 40 | – | – | – | – |
| C18 | `80801424`, `80801568` (fish set state, first update) | fish | set state (same → return): **1** bubbles (`air_bubbles(position, 40, water, 4.0)` then a script) and a quick sound; **4** the same with 30 and another sound, collidable off after; **5** `start_fade_out_and_delete`, collidable off after; then `play_animation(state)`. First update: scale 0.3; `timer` < 100 → **random** `next_float_in(100, 200)`; aim; the state field := 0 (O2: the raw clear); set state 1 | – | states | – | – |
| C19 | `808015DC` (fish update) | fish | **1**: `start_animation(2)`; **2**: aim, swim; flag 0 → state 5; distance to the target < 100 → state 3; **4**: pitch × 0.75 while not 0; passed 0.999 → fade out and delete; **3**: passed 0.54 → the host's C7(5), a quick sound, collidable off; 0.999 → fade out and delete | – | – | – | – |
| C20 | `80801768` (fish message hook) | – | `SHOT` → set state 4, 1; others 0 | – | – | – | – |

Exceptions to O6/O7: none. O9: C4 (the water height outside `i16`),
C15, C16 (the spawn's conversion).

## 3. State (ids T)

- **T1 `ChrisPBaconData`** (`Content::minigames.chris_p_bacon`, ROM):
  the descriptors' animation tables, the sub game's framing, the sound
  and particle records, the timed sounds and their times.
- **T3 `ChrisPBaconContent`** (`Content::minigames.chris_p_bacon`, state):
  `approach: ApproachDialog` (written by C9 before each use; initial
  value from the ROM).

## 4. Types (ids T)

```rust
/// T2. The host's data block 0 (R-block, 0xC8 bytes).
pub struct ChrisPBaconGame {
    pub home: Vec3, pub deep: Vec3,        // +0x00, +0x0C (only the y of each is read later)
    pub phase: f32, pub rate: f32,         // +0x18, +0x1C
    pub water: f32, pub mouth_offset: f32, // +0x20, +0x24
    pub scale: f32, pub lowest: f32,       // +0x28, +0x2C
    pub bitten: bool,                      // +0x30 [O1: 0/1]
    pub last_point: i16, pub point_count: i16, // +0x32, +0x34
    pub points: [ShortVec3; 20],           // +0x36
    pub sub_game: SubGame,                 // +0xB0
}
/// T4. The host's states 1..13 (WAITING 1, RETRY 2, SURFACE 3, PLAYING 4, BITTEN 5,
/// SINK 6, SPLASH 7, WON 8, LEAVE 9, BOB 10, TIME_UP_SHOT 11, TIME_UP 12, GONE 13).
/// T5. The fish's local block: `target: Vec3`, `speed: f32` (local word 3).
/// T6. The fish's states: SPAWNED 1, SWIM 2, BITE 3, SHOT 4, FLEE 5.
```

Catalogue: `ChrisPBaconData`, `ChrisPBaconContent`, `ChrisPBaconGame`,
`FishLocal`, `states`, `fish::states`, `names`.

## 5. Functions (ids F)

| Id | Original | Rust item | Kind | Row | |
|---|---|---|---|---|---|
| F1 | `chfishshootgame_entrypoint_0` | `host_info` | ported | C1 | fixed |
| F2 | `chfishshootgame_entrypoint_1` | `fish_info` | ported | C1 | fixed |
| F3 | `chfishshootgame_entrypoint_2` | `double_info` | ported | C1 | fixed |
| F4 | `8080000C` | `set_up(world, actor)` | ported | C2 | fixed |
| F5 | `80800178` | `on_remove` | ported | C3 | fixed |
| F6 | `808001F0` | `splash(world, actor)` | ported | C4 | fixed |
| F7 | `808002E8` | `squeal(world, actor, pitch: f32)` | ported | C5 | fixed |
| F8 | `80800320` | `hand_out_jiggy(world, actor)` | ported | C6 | fixed |
| F9 | `808003B0` | `set_state(world, actor, state: AnimationIndex)`; helper `enter_state` (the arms) | ported, helper | C7 | fixed / preferred |
| F10 | `8080076C` | `dialog_ended(world, actor, dialog: i32, answer: i32)` | ported | C8 | fixed |
| F11 | `808009C0` | `talk_on_approach(world, actor)` | ported | C9 | fixed |
| F12 | `80800A28` | `update_mouth_offset(world, actor)` | ported | C10 | fixed |
| F13 | `80800A90` | `mouth_point(world, actor) -> Vec3` (O6) | ported | C10 | fixed |
| F14 | `80800AF0` | `spawn_double(world, actor)` | ported | C15 | fixed |
| F15 | `80800B30` | `spawn_fish(world, actor)` | ported | C16 | fixed |
| F16 | `80800C24` | `bubble(world, actor)` | ported | C12 | fixed |
| F17 | `80800C78` | `bob(world, actor, next: AnimationIndex, limit: f32)` | ported | C13 | fixed |
| F18 | `80800D48` | `update` | ported | C11 | fixed |
| F19 | `80801110` | `on_message` | ported | C14 | fixed |
| F20 | `80801358` | `fish::aim(world, fish)` | ported | C17 | fixed |
| F21 | `808013B8` | `fish::swim(world, fish)` | ported | C17 | fixed |
| F22 | `80801424` | `fish::set_state(world, fish, state)` | ported | C18 | fixed |
| F23 | `80801568` | `fish::first_update` | ported | C18 | fixed |
| F24 | `808015DC` | `fish::update` | ported | C19 | fixed |
| F25 | `80801768` | `fish::on_message` | ported | C20 | fixed |

The fish's functions are in a private `mod fish` of the same file (one
mapping target). Bundle `ChrisPBaconWorld`.

## 6. The cut

One file, about 620 lines of Rust expected; `mod fish` at its end. F9
(120 lines) keeps the state switch with the trailing stores in
`set_state` and moves the arms into `enter_state` returning the dialog
and the "set flag 0" bit (preferred; O7: the arms' calls stay before
`play_animation`).

## 7. Idioms

- C8: the C's fall-throughs (0x105E into 0xFED, 0x1026 into 0x1060) as
  shared arms; the state change before the next dialog.
- C11: the draw loop as `loop { let i = …; if i != last { break i } }`.
- C18: the state clear is a raw store into the state field: the port's
  `set_state_number(0)` (5-0's state view), not `play_animation`.

## 8. Names (ids N)

N1 `HOST` 0x1BE, `FISH` 0x1BF, `DOUBLE` 0x1D0, `SPAWN_POINT` 0x1C0,
`DEEP_POINT` 0x1C1, `JIGGY` `(0x21, 1)`. N2 flags `FISH_FLEE` (the local alias of `subsystems::progress::FLAG_0`, P1-06),
`RULES_HEARD` (0x449). N3 tracks `GAME_MUSIC` 0x53, `WIN_JINGLE` 0x16,
`LOSE_JINGLE` 0x17. N4 texts 0xFEC..0xFF0, 0x1023..0x1026,
0x105E..0x1060 (by their role: `GREETING`, `RULES`, `HAND_OUT`,
`RETRY`, `LEAVE`, `TIME_UP_LOST`, `TIME_UP_WON`, `READY`, `NOT_READY`,
`RULES_AGAIN`, `RETRY_RULES`, `GOODBYE`). N5 the voice 0x63, the
mouth bone 0x5D, the shot flags 0x2090.

## 9. For the specification and the adapter

- C2: collected with and without an ending cutscene; 0, 1, 20 points.
- C4: a water height outside `i16` (O9).
- C7: every state from its predecessors; state 2 from 1; 12 from 4 and
  from another state.
- C9: flag 0x449 set and clear (the record's options after the call).
- C11: the spawn draw with two points (the loop's retries), count 1
  excluded (the endless loop [D]).
- C14: `POD_NODE_REACHED` 0 with and without the jiggy's marker, its y above
  and below `lowest`.

## 10. Considered and rejected

- C3 as F-H2: it hides the timer slot 0 unconditionally and fades the
  music; a copy that differs (per kind, §0.5).
- The double as a field of the host: it is a kind with its own
  descriptor (stage F: one kind per getter).
- `ROUND_FLAG` as the shared name of progress flag 0 (Q-5c10-11's
  recommended (a)): P1-06 names it `FLAG_0`, the kinds keep aliases.

## 11. Open questions

- **Q-5c10-11 (against 5-0 / `subsystems::progress`; with 5c-5's
  Q-5c5-5).** Progress flag 0 is this game's "fish flee" and the
  mini-sub's "mines harmless"; 5c-9 uses it for its demonstrations.
  Options: (a) one shared name `ROUND_FLAG` (the flag a running
  minigame owns) in `subsystems::progress`; (b) each kind's own
  constant. Recommended (a).
  **Answered (2026-12-12, P1-06):** one neutral constant `FLAG_0` in
  `subsystems::progress` (its doc lists every reader; wave-4 change:
  work item W-9), each kind's local alias by its use (`FISH_FLEE` here,
  `ROUND_FLAG` in the mini-sub); against the planner in the name only
  (§10).

## 12. Checks

- [x] 25 functions, 25 F ids
- [x] stop points C4, C15, C16 (O9); draws C11, C16, C18
- [x] the alias store (C9) named; the dead copy (C6) noted
- [x] declarations in `src/chris_p_bacon.rs` (group report)
