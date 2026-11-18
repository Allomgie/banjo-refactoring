# Plan: `player::states::first_person` (from `overlays/bs/firstp.c`, decomp `dd255b2`)

> **PROGRESS NOTE (group S5; keep current; a resumed run starts here)**
>
> - **State: finished 2026-11-17.** All six units planned (this file is
>   unit 1 and holds the group's decisions, questions and demands);
>   declarations in `workers/p4d/s5/src/first_person/` (`cargo check`
>   clean); alias check: 306 originals, each exactly once as a literal
>   `#[doc(alias)]`.
> - **Cut:** the core (this file), `aim.md`, `camera.md`, `combat.md`,
>   `movement.md`, `viewmodel.md` (the mapping's six modules, confirmed
>   after the full read of the C).
> - **Read:** the four briefs; 4d INTERFACE in full (§4.4, §4.5 and
>   §5.2.1 F4 to F17 added after the coordinator's follow-up); stage F's
>   decision record in full (§0 to §11; §0 to §2 and §5 to §7 added
>   after the follow-up);
>   QUESTIONS_W4_W5 E and E2; the mapping entry of `bs/firstp.c` (all six
>   targets and the asm review); the C of all 306 functions; ARCHITECTURE
>   §4.1, §4.2, §4.13 and the decision log; PORTING_GUIDE §3, §6 to §8 and
>   the cited RULES; VERIFICATION §3, §4; REVIEW_CRITERIA §4, §5; the
>   written 4c plans and 4d plans S5 calls (L1 `first_person.md`, S1
>   `state_hook.md`, `drone.md`, `rest.md`; 4c-1 `duo`, `api_by_slot`;
>   4c-6 `first_person.md`, `eggs.md`); `types.toml` and the crates grepped.
> - **Resumed once** (2026-11-17, usage limit). After the resume: the
>   dying updates `_4238` and `_4394` were un-merged (their last two calls
>   run in opposite orders, O7), `playback` became `PlaybackType`.
> - **Follow-up (2026-11-17):** after reading the rest of both documents:
>   D-5 withdrawn (4a group 2's `DeferredCalls::push`), D-6 moved to 4b
>   `world::spatial` (stage F Q-F4), the sends named as stage F's
>   functions with `Message`, Q-4dS5-13 (message names) and Q-4dS5-14
>   (the fuse's names, §4.5) added; `cargo check` and the alias check
>   rerun.
> - **T2 alignment (2026-11-17, T2 finished):** T2's fuse names, the
>   Q-4dT2-1 renames and T2's session names taken into C15, C16 and the
>   crate's interface copies (`blocks.rs`, `traits.rs`, `pattern.rs`);
>   Q-4dS5-14 answered; Q-4dS5-1 noted; 0xA1 renamed
>   `FIRST_PERSON_DETONATE` (T2 gives `CLOCKWORK_DETONATE` to 0x94).
> - **Next:** nothing; the handback is sent.
> - **Answers applied (2026-11-18):** Q-4dS5-1 (P2-120: `clockwork_child`,
>   `clockwork_owner`, E28 `link_clockwork`), -2 (P2-121), -3 and -4 (P1-04),
>   -5 (P1-03), -6, -8, -11, -12 (P2-01: each [D] site read in `oracle_build/us`),
>   -7 (P2-80; Q-4d-7's evidence in §3), -9 (P2-150), -10 (P2-151), -13 (P2-18:
>   the six message names (P) in stage F's `Message`), -14 (P3-04); D-6 by
>   P2-36 (`GridWorld::send_message_around`). Open: none.
> - **Round 2 (2026-11-18):** APPLY_DECISIONS #1 (E10, E12: DEVIATIONS
>   rows and panics, §3, §9, `combat.md` C4, C5) and #2 (E14's row dropped
>   on the porter's confirmation); the crate's interface copies brought
>   to the interface's new forms. Open: none.

## 1. Summary

The first person: Banjo-Kazooie's egg-shooting view (twenty states of
class 5). The core holds the family's memory (0x2A8 bytes behind +0x188,
T5), the per-character ROM tables (T9), the session that every state's
enter, exit and update open and close (`previous_is` / `next_is` class
5), the twenty states' hooks and getters, the family's interrupt answer
(E26), the drone's arrival hook (E18) and the clockwork link (E28). The
five other units serve it: `aim` (cursor, trends, pitch, yaw, automatic
pitch), `camera` (the view, the field of view), `combat` (firing, hits,
dying, knockback), `movement` (the four movement modes, E27, the walk
zones), `viewmodel` (the arms, the tint and fade, the bob and sway). 122
functions, 1728 lines of C.

**The group's cut** (one Rust module `actors::player::states::first_person`
with five submodules):

| Unit | Rust | Functions | Lines of C | Plan |
|---|---|---|---|---|
| 1 core | `first_person/mod.rs` | 122 | 1728 | `first_person.md` |
| 2 aim | `first_person/aim.rs` | 48 | 717 by the index, about 840 | `aim.md` |
| 3 camera | `first_person/camera.rs` | 15 | 198 | `camera.md` |
| 4 combat | `first_person/combat.rs` | 35 | 664 | `combat.md` |
| 5 movement | `first_person/movement.rs` | 30 | 599 | `movement.md` |
| 6 viewmodel | `first_person/viewmodel.rs` | 56 | 855 | `viewmodel.md` |
| **Group** | | **306** | **about 4880** | |

The brief counts 302: the fn index misses four `aim` functions defined
in K&R form with indented heads (`_1FD0`, `_23A0`, `_2438`, `_4848`).

## 2. Contract (ids C) [fixed]

`bs_setState(0)` is "no change" (4c-3's form). Every hook takes
`(world, player)`; "the session" is C2.

| Id | Original | Reads / writes | Calls | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `_0000`, `_0040`, `_2458`, `_2484`, `_25C8`, `_261C`, `_2670`, `_2A40`, E6, E7 | the memory block; ROM rows | `allocate_state_memory(0x2A8)` then zeroed; `release_state_memory`; the character (`func_800A3280`); `_2A40`: the reaction row, `enabled` 0 → false, else `func_8009DF18(animation, duration, enabled)`, true; E6: the profile's three words, the first × 0.67 outside multiplayer; E7: two words | none | – | none | character 1..6 (0: G-2) | O14: rows by reference; O6: E6 and E7 return tuples (store order first, second, third, then the scaling) | `_0040` and the table getters call without the player [D] |
| C2 | `_7AF8`, `_7BB8`, `_7C8C`, `_7D48`, `_7D70`, `_7F5C`, `_8E78`, `_8EF0`, `_9C90`, `_9CB4` | w `character`, `applied_cursor_aim`, `control_scheme` 0, `auto_pitch_enabled` 1, the link (+0x68) | enter, unless `previous_is(5)`: allocate, init (character: multiplayer with option 0x4000 → wave 5 `player_character`, multiplayer without → `set_player_status(slot, 1)` and 1; single → 1; `set_first_person_character`; stop movement; `set_modes`; input 3 off), `func_800947EC(8, 1)`, then cursor, movement, look-ahead, pitch, turn, spheres, trends, `set_up_nothing`, fire, blaster component on, `set_first_person(1)`, `reset_view_model_motion`, `init_tint` in that order; leave, unless `next_is(5)`: the link's interrupt 0x4F to +0x68 and −1, then `restore_player_model`, `leave_cursor`, `reset_physics`, input 3 on, `func_800947EC(8, 0)`, component off, spheres, `close_look`, `disable_tint`, free; update: `update_nothing`, `update_tint`; `_7D70`: script stop, automatic pitch on, pitch reset, cursor request 1, fire reset, `func_800A34E4(0)`, vitals N2; `_7F5C`: byte (1), `switch_view_model`, `force_look`, 0xCA; `_8E78`: trends, `update_camera`, cursor, aim mode, automatic pitch, pitch, yaw, view-model motion, `call_out`, fire; `call_out`: key 8 pressed → the player's position, `send_message_around(position, Message::CALL_OUT, slot)` (`func_801013A8`, 4b-1 `world::spatial`'s `SpatialWorld`, D-6, P2-36) | none | – | none | – | – | `_7D70` is `int` without `return` (callers ignore it) |
| C3 | the twenty getters E8, E9, E11, E15 to E17, E19 to E24, E29 to E36 | – | – | none | – | none | script 0..3 (4c-3) | the C's tables of hook pointers become a `match` (4d §4.1) | – |
| C4 | `plain_exit` (7), `knockback_exit` (3) | – | session leave; `end_knockback` first | none | – | none | – | `end_knockback` called without the player [D] | – |
| C5 | heavy fire 0xD6 (`_3134`, `_31D0`, `_3204`) | w word 0, `fire_state` | enter: session [D: no argument], aim mode, word 0 ← 0, the pair `HeavyFire`, `play_view_model_animation` and `play_once_smooth`, `defer_spawn_hook(fire_egg)`, `fire_state` 3, `func_800A0D94(1)`; exit: 0, `(0)`, session; update: session, frame, walk targets 1.0; word 0 = 0 and the arms at 0.6 → `clear_fire_state`, word 1; word 1 and `view_model_animation_held` → 0xCA | none | – | none | – | – | – |
| C6 | fire 0xD8 (`_32C0`, `_3340`) | r `walk_zone` | enter: session, aim mode, `fire_animation`, view model, `defer_spawn_hook`; update: session, frame, walk targets 1.0; `take_fire_request` `Some` → the fire animation again, `defer_spawn_hook`; `next_walk_zone` 0 (`play_idle_loop`, zone 0) / 1 / 2 with zone change and `pace_walk` (C6 of `movement.md`); `view_model_animation_held` → `state_from_walk_zone` | none | – | none | zone 0..2 | – | – |
| C7 | frozen 0xD9 (`_36F0`, `_3760`, `_3784`, `_37E4`, `_3828`) | rw `freeze_marker` | enter: session [D], bytes 0x54 (0, 1), movement mode plain, playback `Stopped` on the player's controller, `hold_view_model_animation` [D: without the player], `DeferredCalls::push(freeze_hit, &[slot])` (4a group 2, `_chbaddiesetup_1`); `refreeze`: timer 0 ← 5; exit: marker `Some` → `send_to_marker(marker, Message::FREEZE_RELEASE, slot)` (stage F, P2-18), `None`; bytes (1, 1); session; update: timer 0 runs out → 0xCA; interrupt 0x0F → marker `None` (reply not set), else E26 | none | – | none | – | – | – |
| C8 | hurt 0xDA (`_3E84`, `_3F94`) | rw `phase` | enter: [D: the controller fetched without the player before the session], session, the pair `Hurt`, subrange 0..0.43, reaction 10 else step cycle 1.0, `blink(3, 1, 1, 0.5)`, `start_knockback`, `phase` 0, invulnerability 1.25; update: session, trends, view, cursor, `call_out`, fire, knockback; phase 0: `about_to_land(0x5A)` → subrange 0..1, playback `Once`, 1; 1: stable → 2, `set_input_frozen_of(slot, false)`; 2: automatic pitch, pitch, yaw, `state_from_walk_zone` (0xCA only once the arms stop); `set_state` every frame | none | – | none | phase 0..2 | – | – |
| C9 | die 0xDB, die heavy 0xDC (`_41D0`, `_432C`, `_4238`, `_4394`, `_58F0`) | rw word 0 | enter: session (0xDC: [D]), the pair, `start_dying` (combat F16); update (`step_dying`): word 0 = 0, arms stopped → timer 0 ← 3, bytes (0, 1), 1; 1, timer out → multiplayer: `send_to_actor_id(0x2C4, Message::PLAYER_DIED, slot)` (stage F, P2-18), single: `set_death_trigger`; 2; then `update_knockback`, and 0xDB: session update, death camera; 0xDC: death camera, session update (O7); interrupt `_58F0`: 0x83 (revive) → 0xCA, invulnerability 1.5, `reset_view_state`, `force_look`, `set_shown_in_own_view(0)`, secondary shown, `set_shown(1)`, reply 2 | none | – | none | – | – | – |
| C10 | E18 | w word 0 | `Players::get(slot)` [D: K&R], `set_state(0xC8)`, word 0 ← 1 | none | – | none | `slot` from three wave-5 actors | 4c's arrival hook `fn(&mut W, i32, PlayerSlot)`; the actor word is unread | the actor word |
| C11 | raise 0xC8, raised 0xCB, begin 0xCC, lower 0xC9 (`_4A34` to `_4FD4`) | rw word 0 | raise enter: session [D], `func_800A3410(9)`, `switch_view_model`, secondary shown off, once smooth 0x30C (2 s), view model 0x310 (2 s), `hold_nothing(1)`, word 0 ← 0; raise update: session, automatic pitch; no view request: secondary shown at 0.1081, voice 0x442E at 0.25, `open_and_apply` at 0.4 when word 0 is 0, sounds 0x4639 and 0x463A at 0.5 and 0.61, word 0 = 1: stopped → `announce_raised` (stage F's `broadcast(Message::FIRST_PERSON_RAISED, slot)`, P2-18; the C passes the player as a third argument, which `broadcast` does not take), word 2; and `update_camera`; view request: `update_camera`, `step_fade` false → 0xCA and announce; raise interrupt: 0x62 without a view request → `enter_view_by_interrupt`, `start_fade(state is 0xC8)`, reply 2; else E26; raised: `switch_view_model`, loop 0x30D at 0.5036, arms 0x311, `open_and_apply`; update as the raise's view-request branch; begin: view request or cutscene → session and `enter_view_and_idle`, else session, `switch_view_model`, loop and arms; update: map option 8 → 0xCB else 0xC9; lower: once smooth 0x30C from 0.375, both controllers' direction 0, `hold_nothing(0)`, mode plain; update: sound 0x45A5 at 0.3, stopped → `func_800A3410(1)`, state 1 | none | `_4BA4`, `_4FD4`: the volume words pass as float bits [D] | none | word 0 0..2 | `_4B10`, `_4D18`, `_4F28` call the session without the player [D] | `_4D18`'s empty test |
| C12 | drone 0xCD, drone lowered 0xCE (`_5058` to `_51C4`) | – | `_bsdrone_0` / `_1` / `_2` around the session; lowered enter: view request → `leave_view_by_interrupt`, loop 0x30E, `set_animation_timer(0.5)`, view model 0x312, `set_view_model_timer(0.5)` | none | the loop's duration and transition as float words [D] | none | – | `_bsdrone_0`, `_1`, `_2` without the player (except `_511C`'s) [D]; the merged exit and update keep the drone call first | – |
| C13 | E26 | r the interrupt's code, words, value, marker, position | default → `answer_interrupt`, return; 0x99 `reapply_camera`; 0x4C `split_off_in_first_person(position)`, 0xD7; 0x4F reply 2; 0x61 by word 0: 0 → 0xCC, 1 → byte (0) and 0xC8, 2 → 0xC9, `become_transformation(slot, 9)`; 0x73 `enter_view_by_interrupt`, `force_look`; 0x62 without a view request → `enter_view_by_interrupt`; 0x63 with one → `leave_view_by_interrupt` (reply 2 only when acted); 0x72 in 0xD2 → `end_dash_blocked`; 0x5F `set_unlimited_ammo(value)`; 0x47 the egg's impact and `egg_hit_kind`: kind 3 freeze (0xD9; in 0xD9 `refreeze`), 4, 5 → (0xDA, 0xDC), 6 → mode 0 then as 4, else (0xDA, 0xDB); `take_hit`; kind 6 hurt → `change_ammo(6, 1)`, `egg_sparkle`; 0x6D, 0x4E, 0x20, 0x51, 0x21, 0x24: `take_hit` with the code's source and (0xDA, 0xDB or 0xDC); 0x45: either outcome → 0xDB; then the reply and `set_state` | none | – | none | egg kind 0..6 | `answer_view_request`, `answer_egg_hit`, `answer_damage` (no alias) | – |
| C14 | E28 (`link_clockwork`) | w this player's `clockwork_child` (+0x64), the other's `clockwork_owner` (+0x68) | – | none | – | none | two players with a block | writes the other player's memory (Q-4dS5-7, P2-80: 4c-1's duo split runs after E28, as the C) | – |
| C15 | clockwork wait 0xD7 (`_6C58` to `_6D90`) | rw the link (+0x64), `applied_cursor_aim` | enter: session, secondary off, own view on, stop movement, cursor request 2, mode plain, `ui hold(1)`; exit: link ≥ 0 → 0x4F, −1; `snap_fov`, secondary on, own view off, request 3, `applied_cursor_aim` −1, aim mode, session, `hold(0)`, `stop_clockwork_fuse_music` (T2, Q-4dT2-1); update: walk targets, view; interrupt 0x4F → link −1, 0xCA, reply 2; else E26 | none | – | none | – | – | – |
| C16 | clockwork 0x139, detonate 0xA1 (`_6E0C` to `_7264`) | w `character` 0, `phase`, `walk_zone` 0xFF | enter: session [D], bytes, draw mode 3, mode held, walk animation, T2's `enter_clockwork_session`, `open_and_apply`; update: T2's `update_clockwork_session`, tint, multiplayer → `send_to_actor_id(0x2C4, Message::CLOCKWORK_STATUS, whole_seconds_left << 16 \| link & 0xFFFF)` (stage F, P2-18); the fuse's `detonation()` non-zero → 0xA1, return; phase 0: `view_reached_head` → shown, aim mode, 1; 1: trends, cursor, pitch, yaw, walk targets, `call_out`, key 9 → `request_clockwork_detonation`; view, walk animation; interrupt: 0x1F, 0x21, 0x24, 0x47, 0x4E → `request_clockwork_detonation`, reply 2; 0x4F also timer 0 ← 0; 0x8E → word 1 ← 0 (T2's `explosion_hurts`, as T2's C12), 0xA1, reply 2, timer 0; 0x7D and 0x5F in multiplayer: the owner (+0x68) gets the item's ammo or the unlimited flag; else `answer_interrupt`; detonate: exit [D: `pop` without the player], `leave_clockwork_session`, session; enter: `enter_clockwork_session`, `explode_clockwork_kazooie`, `stop_clockwork_fuse_music` (T2, Q-4dT2-1), `push(0x20)`, timer 0.5; update: timer, zero → `hand_back(slot, fuse.launcher())` | none | – | the message word `whole_seconds_left << 16 \| (link & 0xFFFF)` (i32) | phase 0, 1 | `_6E9C`'s `_bsbabykaz_3()` without the player [D] | – |
| C17 | rest 0xCF (`_72C8` to `_762C`), locked 0xD0 (`_77AC` to `_7864`) | rw word 0 | rest enter: view request → word 0 2 in a cutscene else 0; else previous 0xC8 → 3, else 1; mode plain; 2, 0: rest start, session, loop 0x272; 2: secondary off, own view on; 1: rest start, session; 3: nothing; update by word 0 (0, 2: shown, `update_rest_view`; 1; 3: arms, then loop 0x30D, transitions 0.75, rest start, 4; 4); `_bsrest_20` true → `enter_view_and_idle` (4: `enter_view_by_interrupt` first); interrupt 0x62, 0x63 as E26's; 0x64: view request in single player → `leave_view_by_interrupt`, loop, arms, reply 2; `dialog_shot_matches(word 0)` → word 0 ← 1, reply 2; else E26; locked: request 2, session, rest start, loop smooth 0x272 or loop 0x30D and arms; update: no control lock → word 0 ← 1; 0: rest frame, `yaw_update`, rest view; 1: `enter_view_and_idle` | none | – | none | word 0 0..4 | `_72C8`, `_7504` call `func_800A3404` and `_7864` `ControlLocks::top` without the player [D] | – |
| C18 | dash 0xD2 (`_8630` to `_88D0`), idle 0xCA (`_8A24` to `_8B24`), walk 0xD1 (`_9334` to `_94F4`) | rw word 0, word 1; `applied_cursor_aim` −1 | `dash_requested`: ability 0x1A and key 9; `set_dash_phase`: 1: speed × 0.3, reaction 8, the pair `Dash`; 2: speed 1000, sphere 2 radius (profile word 2), mode 3, anchor `hit_sphere_anchor`, flag 0x3B, reaction 9; 3: walk targets 0.3, no negative speed, mode 2, radius 0, flag clear; word 0 ← phase; dash update: frame; 1 at 0.285 → 2; 2: target yaw ← yaw, at 0.8 → 3; 3 stopped → 0xCA; `set_lean(remap(timer, 0.285, 0.8))` every frame; idle: `idle_next_state` (fire request, dash, zone) else the idle loop; walk: `walk_forced_state`, else zone 0 → 0xCA, zone change, `pace_walk` | none | – | none | phase 1..3 | `_8678`'s second argument unread | – |

## 3. State

- **Memory** (T5, declared field by field with offsets in `mod.rs`): the
  core writes `character`, `phase`, `applied_cursor_aim`,
  `control_scheme`, `auto_pitch_enabled`, `clockwork_child` (+0x64),
  `clockwork_owner` (+0x68; Q-4dS5-1, P2-120), `walk_zone` (0xFF in the
  clockwork); the other
  fields belong to the units that name them. S5 names the block's fields
  (interface §4.5); `unknown_014` stays a placeholder because no S5
  function reads or writes +0x14 (the zeroing at allocation only).
- **Scratch** (4c-3's `StateScratch`): word 0 (+0x15C) is the phase of
  heavy fire, dying, raise, rest, locked and dash; word 1 (+0x160) is
  cleared by idle's enter and the clockwork's 0x8E. Views
  `script_phase_mut` / `script_index_mut` in `viewmodel.rs`; the core
  adds no other view.
- **Timers**: `StepTimers` 0 (frozen 5 s, dying 3 s, detonate 0.5 s).
- **Q-4d-7 evidence: the readers of the memory** (2026-11-18; scripts
  `workers/apply/D/memreaders.py`, `reach.py`, `s5_outside.sh`). The
  block is allocated by the session's enter (`func_80807AF8`,
  `overlays/bs/firstp.c:4405`, through `func_80800000_bsfirstp` :563) and
  freed by its leave. About seventy functions of the TU touch it; the
  state hooks reach them only after C2's enter and before its leave, so
  they run inside the session. The entry points other modules call:
  - E0 (:581, a direct reader; `core2/1E6B900.c:1416`) and E1 (:597,
    through `func_80800864` :822; `core2/1E6B900.c:1375`, `:1384`,
    `:1413`): the appearance's view-model draw, guarded by the draw mode
    and view model the session sets [A].
  - E2 (:1168, through `set_fov_target` `func_80801668` :1120;
    `overlays/pl/camera.c:40`, 4b-3's `player_camera`): not shown to run
    inside the session: a **glitch candidate** (P2-80) [D].
  - E10 (:2126) and E12 (:2229), direct readers: not called by name
    elsewhere; they run as deferred hooks (4a's `DeferredCalls`) pushed by
    the fire states (C5, C6) and the frozen enter (C7). Not shown that the
    session is still open when the queue runs: **glitch candidates** [D]
    (a finding of this check, not in P2-80). Decided (APPLY_DECISIONS #1):
    a DEVIATIONS row each, as P2-80's, with a unique panic if the memory
    is not the first person's (`combat.md` C4, C5). 4a's queue runs at the
    end of the frame it was filled in, after the draw (`4a/g2/
    spawn_respawn.md`, P4-01); the porter checks whether a state change in
    that frame can close the session before the queue runs, which may show
    them inside the session (then the rows say so).
  - E27 (:3495, direct; `core2/baphysics.c:351`, `:356`): physics types
    0x10/0x11 are set only inside the session [A].
  - E28 (:3890, direct; `overlays/ba/duo.c:229`, 4c-1's duo split): writes
    this player's and the other player's block; both are S5's own layout
    by C14's domain (two players with a block); the split runs after E28
    (P2-80).
  - E14 (:2325, `core2/1E67DA0.c:220`, the collision), E37 (:5476,
    `core2/1E72180.c:153`), E3 to E7, E13, E18, E25: reach no function
    that touches the block (the hit spheres, the tables and the arrival
    hook only). E14's glitch-candidate row of P2-80 has nothing to guard
    by this check; the porter confirms in the assembly and drops the row
    if `oracle_build/us` confirms (APPLY_DECISIONS #2).
  - E26 (the interrupt answer; also `core2/1E72EA0.c:821`, 4c-3's
    `mount_state`): its definition is not parsed by the script; C13 names
    no field of the block.
  - The getters (E8 to E36's tables, `core2/1E76360.c`) read no memory.

  No reader of another family's memory in S5 (the block's only layout is
  `StateMemory::FirstPerson`; the other families' accessors are in their
  own TUs).

## 4. Types (ids T)

- **T1 `FirstPersonBounds`** [fixed, 4d §4.1]: the bound bundle with a
  blanket impl; the stand-ins (`stand_ins.rs`) mark what the interface
  leaves to S1 and wave 5.
- **T2 `FirstPersonCharacter`** [preferred, O2 newtype], `NONE`.
- **T3 `StickTrend`**, **T4 `MovementMode`** [preferred].
- **T5 `FirstPersonMemory`** [fixed layout as the interface's T14, with
  the names of Q-4dS5-1: `clockwork_child`, `clockwork_owner` (P2-120)],
  **T6 `AutoPitch`** (its block).
- **T7 `AnimationEntry`** (animation, duration), **T8 `AnimationPairs`**
  (the five pair tables) [preferred].
- **T9 `FirstPersonTables`** [fixed: ROM content, D-11]: profiles, view
  data, pairs, reactions, and the units' tables; a field of S1's
  `StateTables` (D-1; Q-4dS5-5, P1-03: the one block owned by the root
  `actors::player::states`, read through `StateTablesWorld`).

## 5. Functions (ids F)

| Id | Original | Rust item | Kind | Row | f/p |
|---|---|---|---|---|---|
| F1 | `func_80800000`, `_0040` | `allocate_memory`, `free_memory` | ported | C1 | preferred |
| F2 | `func_80802458`, `_2484` | `FirstPersonTables::profile`, `view_data` | ported (O14) | C1 | preferred |
| F3 | `func_808025C8`, `_261C` (+ combat's three) | `FirstPersonTables::animation_pair(which, character)` | merged (5 → 1) | C1 | preferred |
| F4 | `func_80802670` | `FirstPersonTables::fire_animation` | ported | C1 | preferred |
| F5 | `func_80802A40`, E6, E7 | `play_reaction -> bool`, `first_person_profile_values`, `first_person_aim_values` | ported, O6 | C1 | fixed (interface) |
| F6 | `func_80802BD8`, `_2BE0`, `_4A34` | `set_up_nothing`, `update_nothing`, `hold_nothing` | ported (empty) | C2 | preferred |
| F7 | `func_80807AF8` .. `_7F5C`, `_8E78`, `_8EF0` | `init_memory`, `enter_first_person_session`, `leave_first_person_session`, `update_first_person_session`, `reset_view_state`, `enter_view_and_idle`, `update_first_person_frame`, `call_out` | ported | C2 | preferred |
| F8 | `func_80809C90`, `_9CB4` | `set_blaster_component(on)` | merged (2 → 1) | C2 | preferred |
| F9 | 7 exits | `plain_exit` | merged (7 → 1) | C4 | preferred |
| F10 | `_3F6C`, `_4210`, `_436C` | `knockback_exit` | merged (3 → 1) | C4 | preferred |
| F11 | E8, `_3134`, `_31D0`, `_3204` | `heavy_fire_hook`, `_enter`, `_exit`, `_update` | ported | C5 | preferred |
| F12 | E9, `_32C0`, `_3340` | `fire_hook`, `_enter`, `_update` | ported | C6 | preferred |
| F13 | E11, `_36F0` .. `_3828` | `frozen_hook`, `_enter`, `refreeze`, `_exit`, `_update`, `_interrupt` | ported | C7 | preferred |
| F14 | E15, `_3E84`, `_3F94` | `hurt_hook`, `_enter`, `_update` | ported | C8 | preferred |
| F15 | E16, E17, `_41D0`, `_432C`, `_4238`, `_4394`, `_58F0` | `die_hook`, `die_heavy_hook`, `die_enter`, `die_heavy_enter`, `die_update`, `die_heavy_update` (+ private `step_dying`), `dying_interrupt` | ported | C9 | preferred |
| F16 | E18 | `raise_from_actor` | ported (4c hook) | C10 | fixed |
| F17 | E19 to E22, `_4A3C` .. `_4FD4` | the raise, raised, begin and lower hooks and getters, `announce_raised`, `raise_interrupt` | ported | C11 | preferred |
| F18 | E23, E24, `_5058`, `_511C`; `_50B0`+`_519C`; `_50D8`+`_51C4` | `drone_hook`, `drone_lowered_hook`, `drone_enter`, `drone_lowered_enter`, `drone_exit`, `drone_update` | ported; 2 merges (2 → 1 each) | C12 | preferred |
| F19 | E26 | `answer_first_person_interrupt` (+ three private helpers) | ported, split | C13 | fixed (interface) |
| F20 | E28 | `link_clockwork` (P2-120) | ported | C14 | fixed (interface) |
| F21 | E29, `_6C58` .. `_6D90` | the clockwork wait's hooks and getter | ported | C15 | preferred |
| F22 | E30, E31, `_6E0C` .. `_7264` | the clockwork's and the detonation's hooks and getters | ported | C16 | preferred |
| F23 | E32, E33, `_72C8` .. `_7864` | `show_view_model_unless_cutscene`, `update_rest_view`, the rest and locked hooks and getters | ported | C17 | preferred |
| F24 | E34 to E36, `_8630` .. `_94F4` | `dash_requested`, `end_dash_blocked`, `set_dash_phase`, `idle_next_state`, `walk_forced_state`, `state_from_walk_zone`, the dash, idle and walk hooks and getters | ported | C18 | preferred |

122 originals: 122 planned; merged 2 into F3 (with combat's three), 2
into 1 (F8), 7 into 1 (F9), 3 into 1 (F10), 2 × 2 into 2 (F18); split 1
(E26, F19); deferred 0; dropped 0.

## 6. The cut

`mod.rs` with the types, the tables, the session and the states;
`stand_ins.rs` only in the scratch crate. E26 (251 lines) is split into
the code switch and three helpers (`answer_view_request`,
`answer_egg_hit`, `answer_damage`), each under 80 lines; the order of
`take_hit` and the egg-6 ammo stays inside `answer_egg_hit`. Next longest:
`_4A64` (75), `_7024` (53), `_3340` (46).

## 7. Idioms

- **Session guard** (4d §4.1): enter and leave test `previous_is` /
  `next_is(FIRST_PERSON_CLASS)` themselves; the hooks call them
  unconditionally, as in the C.
- **Getters**: `<state>_hook(script) -> Option<StateHook<W>>` as a
  `match`; scripts without a hook are `None`.
- **Interrupt answers**: a state's interrupt hook handles its own codes
  and passes the rest to E26, which passes the rest to 4c-3's
  `answer_interrupt`; the reply is set once at the end (1 or 2).
- **Argumentless calls**: where the C calls without the player and the
  callee reads it, the port passes the player (Q-4dS5-11 lists the
  sites) [D per site].
- **Messages** (stage F A6): S5's sends go through stage F's
  `send_to_marker`, `send_to_actor_id` and `broadcast` (directly through
  `ActorWorld`, 4c INTERFACE's framework row) and 4b's area send; S5
  never reads a reply or the reply mailbox.
- **The other player**: E28, the clockwork's 0x7D and 0x5F, and the
  session's 0x4F reach another slot through `Players::get`; the borrow
  ends before this player's memory is touched again.

## 8. Names (ids N)

- **N1 states** (proposed for 4c-3's block, Q-4dS5-3): 0xC8
  `FIRST_PERSON_RAISE`, 0xC9 `_LOWER`, 0xCA `_IDLE`, 0xCB `_RAISED`, 0xCC
  `_BEGIN`, 0xCD `_DRONE`, 0xCE `_DRONE_LOWERED`, 0xCF `_REST`, 0xD0
  `_LOCKED`, 0xD1 `_WALK`, 0xD2 `_DASH`, 0xD6 `_HEAVY_FIRE`, 0xD7
  `_CLOCKWORK_WAIT`, 0xD8 `_FIRE`, 0xD9 `_FROZEN`, 0xDA `_HURT`, 0xDB
  `_DIE`, 0xDC `_DIE_HEAVY`, 0x139 `FIRST_PERSON_CLOCKWORK`, 0xA1
  `FIRST_PERSON_DETONATE` (P; renamed from `CLOCKWORK_DETONATE`, which T2
  gives its own state 0x94).
- **N2 interrupts** (proposed, Q-4dS5-4): 0x4F `LINK_ENDED`, 0x64
  `CODE_64` (rest look or dialog shot), 0x6D `TOUCHED_BY_PLAYER`, 0x72
  `DASH_BLOCKED`, 0x73 `FORCE_FIRST_PERSON_VIEW`, 0x83 `REVIVE`, 0x8E
  `CLOCKWORK_LAUNCH`, 0x99 `REAPPLY_FIRST_PERSON_CAMERA`.
- **N3** session; **N4** link (the clockwork owner and child: `clockwork_owner`,
  `clockwork_child`, `link_clockwork`, P2-120); **N5**
  view request (`func_800A3404`, the look held open).

## 9. For the specification and the adapter

- Level 2: one test per state through its getter (enter, a frame, exit)
  against the original under the adapter; E26 per code group; E28 on two
  players; the session's enter and leave under `previous` / `next` of
  another class and of class 5.
- [D] items for the porter (`oracle_build/us` only): the argumentless
  calls (Q-4dS5-11), the float words (Q-4dS5-8), the missing returns
  (Q-4dS5-12), the knockback variant (Q-4dS5-6). P2-01: the porter reads
  each site and ports what the assembly shows: a register that passes
  through becomes an explicit parameter with the caller's value, a
  missing return returns the callee's result, float bits become `f32`, a
  field stored only in the assembly is stored; a register no caller
  defines panics (§E's rule).
- **Glitch candidates of the other player's memory** (Q-4dS5-7, P2-80):
  4b-3's `player_camera` (E2) and the collision's read (E14) are not
  shown to run inside the session [D]: the porter's family-view panic
  (`StateMemory::first_person`) with a DEVIATIONS row marked as a glitch
  candidate each (the list in §3). The deferred hooks E10 and E12 get the
  same, each with its own message (APPLY_DECISIONS #1; `combat.md` C4,
  C5: "first_person: egg shot queued past the session", "first_person:
  freeze hit queued past the session"); the porter checks 4a's queue
  timing first (P4-01: the end of the same frame). E14's row is dropped
  if the porter's read of `oracle_build/us` confirms that it reaches no
  access to the block (APPLY_DECISIONS #2).
- The tables come from the developer's ROM (R-1.10); nothing of them is
  in the code.

## 10. Considered and rejected

- **One `dying_update` for `_4238` and `_4394`** (the plan's first
  form): their last two calls (session update, death camera) run in
  opposite orders; rejected by O7. The shared phase step is a private
  helper.
- **`bt_game::actors::framework::kit::AnimationEntry`**: provisional,
  and a different row (the actors' table: duration, asset, flags); S5's rows are an
  animation id and a duration. Rejected; T7 stays the family's own.
- **The hook pointer tables as ROM data**: they are code addresses; the
  4d §4.1 `match` replaces them (ARCHITECTURE decision log).
- **Keeping the interface's `opponent` / `opponent_of` and
  `link_first_person_opponents`** (the plan's first form, as T14 had
  them): rejected by P2-120 (Q-4dS5-1: `clockwork_child`,
  `clockwork_owner`, `link_clockwork`).
- **E26 in one function**: 251 lines; split by code group (§6).

## 11. Open questions

Questions against the interface (§3a; planned as the interface says):

- **Q-4dS5-1** (interface T14, E28). +0x64 / +0x68 link a player to its
  clockwork Kazooie (the child) and back (the owner), not opponents: the
  clockwork's enter, the 0x4F link end, the wait state's exit, the
  multiplayer ammo to the owner. Options: (a) rename the fields to
  `clockwork_child` / `clockwork_owner` and E28 to `link_clockwork`;
  (b) keep. Recommendation (a), provisional. T2's plan does not mention
  +0x64 / +0x68 or E28, so it neither confirms nor contradicts this; its
  fuse byte `launcher` (the slot the detonation hands back to) and its
  session's "launcher gone" test fit the owner-and-child reading.
  **Answered (2026-11-18, P2-120):** (a): `clockwork_child` (+0x64), `clockwork_owner` (+0x68) and `link_clockwork` for E28 (T5, C14, F20; the old names in §10).
- **Q-4dS5-2** (interface). E25 has no row in the interface; 4c-3 calls
  it `move_first_person`, 4c-4 Q-4c4-14 / Q-4c4-17 and 4c-5 §0.3 name it
  otherwise. Options: (a) `PlayerStatesWorld::pace_first_person_animation(player, speed)`;
  (b) 4c-3's name. Recommendation (a), provisional; the others yield.
  **Answered (2026-11-18, P2-121):** (a): the interface adds `PlayerStatesWorld::pace_first_person_animation(player, speed)` (D-8); Q-4c4-14's and Q-4c4-17's entries are other functions and stay.

Group questions:

- **Q-4dS5-3** (4c-3, answers Q-4dS1-13): the state names N1.
  **Answered (2026-11-18, P1-04):** N1 accepted as (P); into 4c-3's block with the group's first ported unit.
- **Q-4dS5-4** (4c-3): the interrupt names N2.
  **Answered (2026-11-18, P1-04):** N2 accepted as (P); into 4c-3's `InterruptId` block with the group's first ported unit.
- **Q-4dS5-5** (S1, Q-4dS1-9 (a)): `FirstPersonTables` as the field
  `first_person` of `StateTables` (D-1).
  **Answered (2026-11-18, P1-03):** `first_person: FirstPersonTables` is S5's field of the one `StateTables` block owned by the root `actors::player::states`, read through `StateTablesWorld`.
- **Q-4dS5-6** (combat): `knockback_variant` (+0x104) is read by `_9198`
  but no C stores it; check `func_80808F38` in `oracle_build/us` for a
  store at +0x104 [D]. Planned: the field stays, `start_knockback` stores
  its variant if the assembly shows it.
  **Answered (2026-11-18, P2-01):** the porter reads `func_80808F38` in `oracle_build/us`; a store at +0x104 found there is ported (the field stays).
- **Q-4dS5-7** (4c-1 duo, Q-4d-7): E28 and the clockwork's interrupt
  write the other player's memory, so the split's order against the
  clockwork's entry matters. Evidence that each outside reader of the
  memory runs inside the session: E27 (physics types 0x10/0x11 are set
  only inside the session) [A]; E0, E1, E37 (the draw mode and the view
  model) [A]; E2 (4b-3 `player_camera`) and E14 (collision) not shown
  [D, glitch candidates]; E6, E7 read tables only. Recommendation: the
  split runs after E28 (as the C).
  **Answered (2026-11-18, P2-80):** the split runs after E28, as the C; E2 and E14 are glitch candidates [D] (§9); the readers are listed in §3 (Q-4d-7 evidence).
  **Answered (2026-11-18, APPLY_DECISIONS #1, #2):** the deferred hooks E10 and E12 are glitch candidates too, a DEVIATIONS row and a unique panic each (§9, `combat.md` C4, C5); E14's row is dropped if the porter's `oracle_build/us` read confirms it reaches no access.
- **Q-4dS5-8**: float words passed as integer words (o32): E2's near
  word, `_0290`'s duration, `_7DD4`'s scale, the sound volumes of C11,
  the drone's loop words, the clip range words [D per site].
  **Answered (2026-11-18, P2-01):** the porter reads each site in `oracle_build/us`; float bits become `f32`.
- **Q-4dS5-9** (aim): `control_scheme` only 0 is stored; the branches for
  1 stay (defined code).
  **Answered (2026-11-18, P2-150):** the branches for scheme 1 are kept (defined code).
- **Q-4dS5-10** (viewmodel): +0x18 to +0x24 have two writers; one field.
  **Answered (2026-11-18, P2-151):** one field (`view_offset`, O3).
- **Q-4dS5-11**: the argumentless calls pass the player in `$a0`: the
  session in `_3134`, `_36F0`, `_432C`, `_4B10`, `_4D18`, `_4F28`,
  `_6E0C`; `_090D8` in C4; `_5F68` → `func_8009B4FC`; `_6774`;
  `_9A10` / `_9A7C`; `_7F9C` → `_7FBC`; `_9CD8` → `_9CF8`; `_0040`;
  `_175C`'s `func_800A4C68`; `_01FC` / `_0228`'s secondary; the table
  getters' character; `_3E84`'s controller; the drone's entry points;
  `_6E9C`, `_72C8`, `_7504`, `_71D8`, `_7864`; E10 / E12's player [D per
  site].
  **Answered (2026-11-18, P2-01):** per site in `oracle_build/us`: a register that passes through becomes an explicit parameter with the caller's value; a register no caller defines panics.
- **Q-4dS5-12**: missing returns (`_69FC`, `_2D14`): the callee's result
  passes through [D].
  **Answered (2026-11-18, P2-01):** a missing return returns the callee's result, confirmed per site in `oracle_build/us`.
- **Q-4dS5-13** (stage F A6; the receivers' owners, wave 5): S5 sends
  the messages 4 (to the freeze egg's marker), 0x6F (`call_out`), 0x70
  (`take_hit`), 0x71 (a death), 0x75 (the clockwork's seconds and link),
  0x77 (`announce_raised`) as raw `Message(n)`. Stage F wants named
  constants. Options: (a) S5 proposes `FREEZE_RELEASE`, `CALL_OUT`,
  `PLAYER_HIT`, `PLAYER_DIED`, `CLOCKWORK_STATUS`, `FIRST_PERSON_RAISED`
  (P) and the receivers rename; (b) the receivers name them first.
  Recommendation (a), provisional; the plan uses `Message(n)` until then.
  **Answered (2026-11-18, P2-18):** (a): the six names go into stage F's `Message` as (P) and the wave-5 receivers use them; the C rows send them by name.
- **Q-4dS5-14** (interface §4.5, to T2): **answered by T2**
  (`t2/clockwork_kazooie.md` T1, N2): the fuse's bytes are `launcher`
  (+0x00) and `detonation` (+0x01), with `launcher()`, `detonation()`,
  `set_launcher`, `set_detonation`; S5 uses them. Also taken from T2:
  Q-4dT2-1's names `explode_clockwork_kazooie` and
  `stop_clockwork_fuse_music`. Q-4dT2-17 (`launcher_slot` takes no
  argument) does not touch S5: S5 does not call `_bababykaz_entrypoint_5`.
  **Settled (2026-11-18, P3-04):** settled by T2: `launcher` and `detonation` with their accessors; S5 also uses Q-4dT2-1's names (P1-10).

**Demands** (on other groups):

| Id | On | Demand |
|---|---|---|
| D-1 | S1 | the field `first_person: FirstPersonTables` in `StateTables` |
| D-2 | 4c-3 | the names N1 and N2 in its block |
| D-3 | 4c-4 | physics block field access at +0x04, +0x10, +0x28 for `orbit_step`; names for the physics types 0x10 / 0x11 |
| D-4 | 4c-6 | a name for `func_800947EC` (the session's abilities call) |
| D-5 | – | withdrawn: `_chbaddiesetup_1` is 4a group 2's `DeferredCalls::push` (F60), with 4a's `DeferredHook<W>` |
| D-6 | 4b-1 `world::spatial` (R-up) | `func_801013A8`, the message to the actors around a point (stage F Q-F4 deferred it to 4b): T3's `GridWorld::send_message_around(position, message, argument) -> i32` (P2-36) |
| D-7 | wave 5 | `MultiplayerStatusWorld` (gcstatus 3, 13, 14, 15, 20) |
| D-8 | the interface | the row for E25: `PlayerStatesWorld::pace_first_person_animation(player, speed)` (Q-4dS5-2, P2-121) |

No demand on L1: S5 calls exactly its five functions (`begin_view`,
`set_smooth`, `set_head_position`, `set_head_angles`, `state`) through
`CameraWorld`. T2's plan is a skeleton; the interface's names are used.

**Glitch candidates** (G): G-2 character 0 (the clockwork's `character`
0) reads before the tables (panic); G-3 E3's missing default; G-4
`_222C`'s unset step; G-6 `_2D50`'s unset out value.

## 12. Checks

- [x] Every original planned once (script: 306 aliases, each once).
- [x] Merges keep the order (the dying updates un-merged, §10).
- [x] Declarations compile (`cargo check`).
- [ ] Not checked: every [D] item (no disassembly done); T2's names;
  wave 5's callers of E18 beyond their argument kinds.
