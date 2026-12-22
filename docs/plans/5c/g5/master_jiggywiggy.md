# Plan: `actors::npc::master_jiggywiggy` (from `ch/masterjiggy.c`, decomp `dd255b2`)

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

> **Plan check 5c-5 (2026-12-22):** §2 names every original in full (tool check); names aligned to main at `29b3c97` (record `claude-workspace/wave5/coord/plancheck/PC_5c-5.md` §4): `Message::DIALOG_AIM_YOURSELF` (0x52), `Message::DIALOG_FRAME_SHOT` (0x57), `drawn_this_frame`, the flag views as 4a named them, and the other calls listed there; items missing on main are in its §5, open points in its §6 (not answered here).

Group 5c-5; shared sections in `jolly_roger.md` §0. The TU's glow (12
functions, `chmasterjiggy_entrypoint_1`, `_2` and their helpers) is
5d-4's; the glow calls this module's `say` (C4) with line 6.

## 1. Summary

**Master Jiggywiggy** in his temple on Isle o' Hags: the first-meeting
walk, the podium where the player asks for a world to open, the
challenge's start and result (the challenge itself is 5c-11's), the HUD
counters (jiggies collected, jiggies needed) and the world-opening flow
(a deferred spawn of the opening effect 0x4B1). 14 functions.

## 2. Contract (ids C)

Local block (T1): the podium point (+0x18), the entrance point (+0x28),
the opening delay (word 7, +0x34). `timer` (+0x58) the challenge's
start delay. The dialog lines are the TU's table (index → text and
options). The world counts are 4d L4's `world_unlocks`
(`opened_worlds`, `WorldTable::row(world).cost`, `enough_jiggies`); the
challenge's entry points 8, 13, 14 and 21 of `su/jiggy.c` are 5c-11's
module `subsystems::minigame::jiggywiggy_challenge`: free functions
called directly, no trait (P2-35, P3-14; D5 dropped): `start_challenge`,
`challenge_result_pending`, `finish_challenge -> ChallengeOutcome`
(5c-11's T2: `LOST` 0, `WON` 1, `WON_ALL_OPEN` 2, `LOST_ALL_OPEN` 3),
`all_worlds_opened`. **Plan check 5c-5:** the four are not on main (`sujiggy` entry points 8, 13, 14, 21 have no port item), so this unit waits for 5c-11's `jiggywiggy_challenge` unit (D-W5-29; `PC_5c-5.md` §5 M7); the counters, `opened_worlds`, `enough_jiggies` and `WorldTable::row(world).cost` are on main (`progress::world_unlocks`). The glow's `DIALOG_CLOSED` and this module's `say` make a cycle with 5d-4's glow: the first of the two units adds `jiggywiggy_world_open_effect` with only `pub mod messages { DIALOG_CLOSED }`, the other imports it or fills the module (PC-5c5-9, D-W5-82).

| Id | Original | Reads / writes | Calls, in order | Raw values | Domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|
| C1 | `chmasterjiggy_entrypoint_0` | – | – | descriptor: update C11, alternative update the empty hook, standard draw, on-remove C2', first update C2, spawn hook, message C14 | – | registry row | – |
| C2 | `func_8080000C_chmasterjiggy` (first update) | local, state | podium := prop 3's position (`first_prop_with_id_near_actor`, `prop_position`) or (1650, 200, 0); entrance := prop 4's or (0, 150, 0). `ending_cutscene_runs` or `in_special_sequence` → C5(9). Else `challenge_result_pending` → `finish_challenge`: `LOST` (0) → C4(3); `WON` (1) → C5(5); `WON_ALL_OPEN` (2) → C4(9); `LOST_ALL_OPEN` (3) → C5(1); others nothing. Else flag 0x35B clear → C5(2). Else `enough_jiggies` is `Some(false)` → C5(8). Last `set_theme_suspended(false)` | K&R; `enough_jiggies` −1 (`None`) counts as true (the C tests non-zero) | the branches; results 0..3, others | – | – |
| C2' | `func_808001A8_chmasterjiggy` (on remove) | – | nothing | – | – | – | – |
| C3 | `func_808001B0_chmasterjiggy` | – | `start_challenge` | declared `int` without a return [D] | – | – | the result |
| C4 | `func_808001D0_chmasterjiggy` (say) | – | `start_dialog(marker, line's text, line's options, position, 0x97)`; returns `start_dialog`'s result | K&R with the actor as words; declared `int` without a return: the result is the callee's, left in the return register [D] (C9 reads it) | lines 0..9 | the table as ROM | – |
| C5 | `func_80800220_chmasterjiggy` (set state) | state, `timer`, local | `play_animation(state)` (called without arguments: the registers carry the actor and the state [D]). 2: `main_player_reset_drone_walk`, `set_drone_byte_04(1)`, `set_drone_on_arrival(forward_player_notice, marker)`, `F938(1)`, `main_player_walk_to(entrance, 500)`; `main_enter_pod_with_node_camera(marker, None, 0x11, 0x60)`. 3: `current_dialog()` (result unused), reset, on-arrival, `walk_to` (`F9F8`) the podium at 300, `F938(0)`, `set_input_frozen(true)`. 4: `map_layer_mesh_groups()`'s point 4 → `main_player_set_held(4, point)`; `timer` := 1.0. 5: `defer_spawn(0x4B1, point, 0.0, 0x32)` with the point described below; delay := 1.0. 9: `set_timer(0.8)` | K&R: the floats passed as bits (the callees read the floats); `map_layer_mesh_groups` called without its layer [D] | states 2..5, 9, others (only the animation) | – | – |
| C6 | `func_80800374_chmasterjiggy` (player at the podium) | – | `player_position().x ≥ 1576` and `main_player_transformation() == 1` | – | x below, at, above | – | – |
| C7 | `func_808003D4_chmasterjiggy` (talk pressed) | – | `main_player_take_talk_button()` and `hold_frames(0, 1) == 1` | – | – | – | – |
| C8 | `func_80800414_chmasterjiggy` (podium check) | flag 0x533 | C6 → flag 0x533 clear → C4(3) ≠ 0 → set 0x533; C7 → C5(3) | – | – | – | – |
| C9 | `func_8080047C_chmasterjiggy` (counters) | – | `Conversation::active()` false, flag 0xD4E clear, no ending cutscene → `show_counter(0x10E, collected_count(1), 0)`, `show_counter(0x106, row(opened_worlds()).cost, 0)` | – | – | – | – |
| C11 | `func_808004FC_chmasterjiggy` (update) | state, `timer`, delay | `main_player_push_out_of_cylinder(position, 200, 0, 100)`. 1: `talk_button_face_to_face(position, yaw as i32, 400, 60, 6)` → C4(`all_worlds_opened` ? 8 : 1); else C8; C9. 2, 3: C9. 4: `Conversation::active()` false and `step_timer(timer)` → C3; C9. 5: `step_timer_or_expire(delay)` → C5(6). 6: stopped → C5(7). 8: C6 and C7 → C4(5); else the talk button → C4(2); C9. 9, 10: stopped → C5(state + 1) | **stop point**: the yaw's conversion to `i32` (O9), before the talk call | states 1..10, others | – | – |
| C12 | `func_80800704_chmasterjiggy` (dialog step) | – | `main_release_pod`; `main_enter_pod_with_node_camera(marker, None, the step's low half, 0x2030)` | the C's redundant zero assignments [no effect] | – | – | – |
| C13 | `func_80800744_chmasterjiggy` (dialog ended) | flag | 0x14F6 → `main_release_pod`, set 0x35B, C5(1); 0x14FC, 0x155B..0x155E → C5(1); 0x1511 → C5(8); others nothing | – | the dialogs | – | – |
| C14 | `func_808007F0_chmasterjiggy` (message hook) | – | `DIALOG_ENDED` → C13(high half, low half); `DIALOG_STEP` → C12; `SHOT_END` → 3; `PLAYER_NOTICE` → state 3 ? C5(4) : C4(0); `jiggywiggy_world_open_effect::messages::DIALOG_CLOSED` (0x31; the glow's module constant, declared by its sender, 5d-4, and imported here, P1-01, P1-03) → C5(8), then `all_worlds_opened` → C4(7), reply 1; else C4(`enough_jiggies` non-zero ? 4 : 5); `DIALOG_CHOICE` → `opened_worlds() + 1` (the C's empty tests of five dialogs have no effect); `ACTIVATED` → 1; handled 1, others 0 | – | messages | – | – |

C5's point for the deferred spawn: the C passes the address of the TU's
only `.bss` word (`B_808017F0`), which nothing writes, as a `Vec3`; the
spawn queue copies three words at once (4a g2 C13). The point is
therefore (0, 0, 0) if the two words after it are the overlay's zeroed
`.bss`: the adapter checks this against the overlay's `.bss` size
(VERIFICATION: the compiled original), the port passes `Vec3::ZERO`
[D: noted for the deviations list if the check finds other words].

Exceptions to O6/O7: none. O9: C11.

## 3. State (ids T)

No written ROM variable (the `.bss` word is never written; C5's note).
Table (`MasterJiggywiggyData`, read-only): the dialog lines (text,
options) by index.

## 4. Types (ids T)

```rust
/// T1. The local block (R-local).
pub struct MasterJiggywiggyLocal { pub podium: Vec3, pub unread_24: u32, pub entrance: Vec3, pub opening_delay: f32 }
/// A line of the table [O5: 0..9 are used].
pub struct Line(pub usize);
pub mod states { /* AT_PODIUM 1, MEETING_WALK 2, PODIUM_WALK 3, CHALLENGE_DUE 4,
                    OPENING 5, OPENING_SHOWN 6, OPENED 7, IDLE 8, CUTSCENE 9, CUTSCENE_2 10 */ }
// No trait (P2-35): 5c-11's free functions of
// `subsystems::minigame::jiggywiggy_challenge` are called directly:
// `start_challenge` (sujiggy_entrypoint_8), `challenge_result_pending`
// (_13), `finish_challenge -> ChallengeOutcome` (_14), `all_worlds_opened` (_21).
```

## 5. Functions (ids F)

| Id | Original | Rust item | Kind | Row | |
|---|---|---|---|---|---|
| F1 | `chmasterjiggy_entrypoint_0` | `master_jiggywiggy_info` | ported | C1 | fixed |
| F2 | `8080000C` | `first_update` | ported | C2 | fixed |
| F3 | `808001A8` | `on_remove` (empty) | ported | C2' | fixed |
| F4 | `808001B0` | `start_challenge` | ported | C3 | preferred |
| F5 | `808001D0` | `say(world, actor, line: Line) -> u32` (pub: the glow calls it) | ported | C4 | fixed |
| F6 | `80800220` | `set_state(world, actor, state: AnimationIndex)` | ported | C5 | preferred |
| F7 | `80800374` | `player_at_podium(world) -> bool` | ported | C6 | preferred |
| F8 | `808003D4` | `talk_pressed(world) -> bool` | ported | C7 | preferred |
| F9 | `80800414` | `check_podium` | ported | C8 | preferred |
| F10 | `8080047C` | `show_counters` | ported | C9 | preferred |
| F11 | `808004FC` | `update` | ported | C11 | fixed |
| F12 | `80800704` | `dialog_step(world, actor, dialog, node)` | ported | C12 | preferred |
| F13 | `80800744` | `dialog_ended(world, actor, dialog, answer)` | ported | C13 | fixed |
| F14 | `808007F0` | `on_message` | ported | C14 | fixed |

14 originals, 14 entry points. Bundle `MasterJiggywiggyWorld` over
`ActorWorld`, `ContentWorld`, `ProgressWorld`, `PlayerWorld` (4c's drone
and talk button), `CollectiblesWorld`, `CutsceneWorld`, `SpatialWorld`,
`WorldUnlockWorld` (4d L4), the bounds of 5c-11's challenge functions (P2-35), `UiWorld`
(4b `show_counter`), `DialogWorld`, `PodWorld`, `MusicWorld`,
`InputWorld` (`hold_frames`), `EngineWorld`.

## 6. The cut

One module `master_jiggywiggy.rs` (the mapping's target for these 14).
`say` is `pub` for 5d-4's glow.

## 7. Idioms

- C5 as `play_animation` then a `match` on the state (the C's switch);
  the drone calls through 4c's methods in the C's order.
- C2's `finish_challenge` result as a `match` over `ChallengeOutcome`'s
  four constants with a do-nothing arm.

## 8. Names (ids N)

N1 flags `MET_JIGGYWIGGY` (0x35B), `PODIUM_HINT_GIVEN` (0x533),
`CHALLENGE_RUNNING` (0xD4E). N2 HUD items 0x10E (jiggies) and 0x106
(jiggies needed) as 4b's `HudItem`. N3 `OPENING_EFFECT` (actor 0x4B1).
N4 texts `FIRST_MEETING` 0x14F6, `WORLD_OPENED` 0x14FC (and
0x155B..0x155E), `NOT_ENOUGH` 0x1511.

## 9. For the specification and the adapter

- C4: the result is the callee's (assembly check, [D]).
- C5: the `.bss` point (see the note) and the floats passed as bits.
- C11: the yaw's conversion (O9).
- 5c-11's challenge functions as stubs (their names and
  `ChallengeOutcome` confirmed by 5c-11, P3-14).

## 10. Considered and rejected

- A `Line` enum with ten names: the table's rows are ROM content; the
  code uses indices; a newtype with named constants for the indices the
  code uses (`GREETING` 0, …) is the porter's choice under O5.
- Reading `B_808017F0` as `Content` state: nothing writes it; a constant
  point plus the adapter's check is enough.
- The trait `JiggywiggyChallengeWorld` (D5) with `finish_challenge ->
  i32`: dropped for 5c-11's free functions and `ChallengeOutcome`
  (P2-35).

## 11. Open questions

- **Q-5c5-7** (to 5c-11, demand D5): names and types of `su/jiggy.c`'s
  entry points 8, 13, 14 and 21 (provisional `start_challenge`,
  `challenge_result_pending`, `finish_challenge -> i32` with 0..3,
  `all_worlds_opened`). Entry point 2 is 4d L4's `WorldTable::row(world)
  .cost` (no demand).
  **Settled (2026-12-12, P3-14):** answered by 5c-11 (Q-5c11-1, P2-35):
  the four names are confirmed, entry 14 returns `ChallengeOutcome`, and
  they are free functions of `jiggywiggy_challenge` that this kind calls
  directly (D5's trait dropped).

## 12. Checks

- [x] every function has a row and an F id (14)
- [x] stop points: C11
- [x] raw values named (K&R calls, the `.bss` point, `enough_jiggies`' −1)
- [x] no values of initialised data, no quoted C
- [x] declarations in the scratch crate (`src/npc/master_jiggywiggy.rs`); `cargo check` passed
