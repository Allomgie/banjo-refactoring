# Plan: `actors::enemies::{shovel, nuts_and_bolts}` (from `ch/newshovel.c`, `ch/nutsnbolts.c`; decomp `dd255b2`)

> **Erratum (2026-12-19, wave-6 answers):** Bottles' revenge (6-3) is the only sender of messages 1, 2 and 0x97, so they are global `Message` constants (P1-01, Q-63-1, Q-63-3): `WOKEN` → `Message::POSSESSED` (1); `LEFT_BEHIND` → `Message::RELEASED` (2) (the message constants only; a state-change reason `WOKEN` stays). The provisional module constants are not declared; the first porter who needs one adds it to 4a's `impl Message` under the global name.

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

> **Plan check 5b-2 (2026-12-22):** aligned to main as checked out in worker w7 (the names below are main's) and to 5b-1's checked API; the changes (old → new), the items main lacks (M1…) and the open points (PC-5b2-…) are in `claude-workspace/wave5/coord/plancheck/PC_5b-2.md`.

Read `minjo.md` §0 first (the group's pattern, flag views, messages).

## 1. Summary

Two chasers that do not walk.

- The **shovel** hops. It notices the player, then hops after them in
  short parabolic hops. Within leap reach it makes one long hop, landing
  with dust and a thud. It hops back home when the player escapes. It has
  eyes (4a's expression in data block 1). When shot it falls apart as a
  skeleton.
- The **nuts and bolts** are three kinds with one set of hooks (actors
  0x43E to 0x440). A placed one wakes, chases along its route, gives up
  and rests. A launched one is fired out of a point by message 0x8E. It
  flies with gravity and bounces off walls. When it comes to rest it
  wakes and chases the main player off-route. When struck it is stunned
  for a few seconds (`kit::stun_fx`'s stun stars). When shot it fades and may
  drop a reward: a placed one by the level's draw, a launched one only
  when it is the last of the three kinds alive.

## 2. Contract (ids C…)

No stop, no wrap, no draw unless said. `s:` rows are the shovel's, `n:`
the nuts'. "Phase" is the shovel's hop phase (T3); "launched" the nuts'
flag (T2).

| Id | Original; callers | Reads / writes | Calls, in order | Stops, draws | Domain; adapter |
|---|---|---|---|---|---|
| C1 | `chnewshovel_entrypoint_0`, `chnutsnbolts_entrypoint_0`, `chnutsnbolts_entrypoint_1`, `chnutsnbolts_entrypoint_2` | – | – | – | the descriptors (§6.1) |
| C2 | s `func_8080000C`; first update | data | `SteerResult::reset()` (main's form takes no position); C9(STILL) | – | – |
| C3 | s `func_8080004C`; update | all | §6.2 | – | all 64 states |
| C4 | s `func_80800310`; on remove | expression | `release_expression(slot 1)` | – | – |
| C5 | s `func_80800330`; message | §6.3 | §6.3 | – | – |
| C6 | s `func_80800570`; C3 | the animation | the walk animation: `play_one_shot_at` (walk sound, its time); the landing animation: `play_one_shot_at_any` (its sound, its times), `has_passed(the thud time)` → C15, C16 | **Draw:** C15's | [D] the animation id is read without the actor argument |
| C7 | s `func_80800610`; C3, C8 | driven | driven: true; the first player outside the excluded transformation (`first_player_outside_transformations`) none: false; not `is_noticeable`: false; not `player_of_slot_in_territory`: false; else `may_chase` | – | – |
| C8 | s `func_808006B0`; C3, C5 | latch, anchor, phase | latch := 0; by state: IDLE: animation, C9(STILL); NOTICE: animation; HOP: animation, C9(SHORT); LEAP: the player's position (`player_position_of`) into the anchor, animation, C9(LONG); LAND: animation, C9(STILL); RETURN: `home_of` into the anchor, animation, C9(SHORT); other: animation | – | always "true" (O13: the result is dropped; no caller reads it) |
| C9 | s `func_808007F8`; C2, C8, C10 | `Motion`, phase | STILL: speed and `velocity.y` 0; SHORT, LONG: velocity := straight up at the hop's speed × scale, `vertical` := the gravity that lands it in the hop's time; LANDED: C16, C15, speed and `velocity.y` 0; then phase := the argument | **Draw:** C15's on LANDED | the four phases; the result is dropped (O13) |
| C10 | s `func_80800930`; C3 | phase, speed | SHORT, LONG: speed := the hop's curve at the animation's timer × its speed; C11; stopped and the result has `LANDED` → C9(LANDED); STILL, LANDED: nothing; returns the move result (none for STILL, LANDED) | – | – |
| C11 | s `func_80800A50`; C10 | target yaw, `Motion`, data | driven: the stick (both options), `turn_yaw`, `move_actor_scaled(DRIVEN_STEPS, strength)` united with `move_actor(FALL_STEPS)`; else target yaw := `yaw_towards(anchor)`, `steer` (**every frame**, no turn-frame test; no block copy), `turn_yaw`, `move_actor(HOP_STEPS)` united with `move_actor(FALL_STEPS)` | – | two moves per frame; the results are or-ed |
| C12 | s `func_80800B5C`; C3 | – | `home_of`: none → false; else the distance² to home below the home reach² | – | – |
| C13 | s `func_80800BC0`; C3, C14 | latch | not driven: false; button 0 or 1 or shoulder 0 pressed this frame (`button_frames`, `shoulder_frames` == 1) → latch := 1; returns the latch | – | – |
| C14 | s `func_80800C58`; C3 | – | driven: C13; else the distance² to the anchor within the leap reach² | – | – |
| C15 | s `func_80800CC4`; C6, C9 | – | one draw of a half chance picks one of two sound variants for the next one-shot (`SoundWorld::set_default_sound`, `func_800C4B7C`, D-W5-19); `play_one_shot` (thud) | **Draw:** one | – |
| C16 | s `func_80800D18`; C6, C9 | `drawn_this_frame` | drawn this frame: the floor colour under the actor (`bt_core`'s colour from the floor record), alpha full; three particles from the position to a point below it (the dust script, scale), the colour | – | – |
| C17 | s `func_80800DC8`; C5 | – | `set_pointer(Some(ReplyRef::IceChunks(ShovelData::ice_chunks)))`; reply 2 | – | – |
| C18 | n `func_80800024`; first update | data, speed | `SteerResult::reset()`; C21(IDLE); target speed and speed 0 | – | – |
| C19 | n `func_80800080`; update | all | §6.2 | **Draw:** CHASE's give-up chance; C22's | all 64 states |
| C20 | n `func_808005D0`; message | §6.3 | §6.3 | – | – |
| C21 | n `func_8080092C`; C18, C19, C20, C22 | §6.4 | §6.4 | **Draw:** CHASE's target speed, STUNNED's time | every state; 10 (from `RELEASED`) sets the animation only |
| C22 | n `func_80800A88`; C19 | driven, `timer`, launched | driven: C21(state), true; `timer` > 0: false; launched: C21(state), true; (forced, or a turn frame and a draw of the wake chance) and the player within the wake distance and in the territory: C21(state), true; else false | **Draw:** one when not forced on a turn frame | the state argument is an `f32 *` in the decomp ([D]: an `int`) |
| C23 | n `func_808008FC`; on remove | fx state | `stop_stun_fx` | – | – |
| C24 | n `func_80800B80`; WAKE | – | `play_one_shot_at_any` (step sound, its times); `play_one_shot_at` (wake sound, its time) | – | – |
| C25 | n `func_80800BD4`; CHASE, PAUSE | – | `play_one_shot_at` (step sound, the chase time) | – | – |
| C26 | n `func_80800C04`; GIVE_UP | – | `play_one_shot_at` (give-up sound); `play_one_shot_at_any` (step sound, its times) | – | – |

Exceptions: none of O6, O7, O9. O13 at C8, C9 (results dropped).

## 3. State

| Original | Class | Becomes |
|---|---|---|
| shovel data block 0 (0x14) | game state | `Shovel { steer, phase: HopPhase, jump_latch: bool }` |
| shovel data block 1 | game state | the expression (4a g1's slot) |
| nuts data block 0 (0x20) | game state | `NutsAndBolts { stun: StunFx, steer, steer_block, launched: bool, stun_timer, target_speed }` |
| territory bit 16 (nuts) | game state | cleared on the nuts' death and when left behind; no reader in the group; the private view `set_present(bool)` (P) over `TerritoryFlags::territory_bit_16`/`set_territory_bit_16`, which this unit adds to the core (D-W5-9 neutral form; D-W5-70; Q-5b2-10) |
| `D_80800FB4` (shovel), `D_80800E28`, `D_80800E70`, `D_80800EB8` (nuts), animation and respawn tables | initialised data | the descriptors' data |
| shovel `D_80800FFC`, `D_80801008`, `D_80801018`, `D_80801024`, `D_80801034`, `D_8080104C`, `D_80801064`, `D_80801074`, `D_808010B0` | initialised data | `ShovelData::{shot_sound, land_sound, land_times, walk_sound, short_curve, long_curve, thud_sound, dust_particle, ice_chunks: IceChunksRef}` |
| nuts `D_80800CC0`, `D_80800F00`, `D_80800F14`, `D_80800F2C`, `D_80800F3C`, `D_80800F48`, `D_80800F58`, `D_80800E04`, `D_80800E10` | initialised data | `NutsAndBoltsData::{step_sound, bounce_sound, speed_curve, wake_sound, wake_steps, give_up_sound, give_up_steps, ice_chunks: IceChunksRef, ice_chunks_large: IceChunksRef}` |

## 4. Types

Declarations: `workers/p5/g5b2/src/shovel.rs` (compiled).

- **T1 `Shovel`** (0x14): `steer: SteerResult` (+0), `phase: HopPhase`
  (+0xC, a halfword), `jump_latch: bool` (+0x10, O1: a halfword the code
  writes 0 or 1).
- **T2 `NutsAndBolts`** (0x20): `stun: StunFx` (+0, 8 bytes, main's
  `kit::stun_fx::StunFx`), `steer: SteerResult` (+8), `steer_block: SteerBlock`
  (+0x14), `launched: bool` (+0x16, O1), `stun_timer: f32` (+0x18),
  `target_speed: f32` (+0x1C).
- **T3 `HopPhase(u16)`** [O2]: `STILL 0`, `SHORT 1`, `LANDED 2`, `LONG 3`.
- **T4 states.** `shovel::state::{IDLE 1, NOTICE 2, HOP 3, LEAP 4, LAND
  5, RETURN 6}`; `nuts_and_bolts::state::{FLY 1, IDLE 2, WAKE 3, CHASE 4,
  PAUSE 5, GIVE_UP 6, STUNNED 7, DEAD 8, LEFT 10}`.
- **T5 data** (§3) and constants: shovel `{HOP_SPEED_SHORT,
  HOP_SPEED_LONG, HOP_TIME_SHORT, HOP_TIME_LONG, SHORT_SPEED, LONG_SPEED,
  LEAP_REACH_SQUARED, HOME_REACH_SQUARED, STEER_DISTANCE, STEER_OPTIONS,
  HOP_STEPS, FALL_STEPS, DRIVEN_STEPS, EXCLUDED_TRANSFORMATIONS,
  RETURN_DAMPING, THUD_TIME, THUD_VARIANTS, LOOK_LIMITS, HEAD_SHARES,
  EYES_MODEL}`; nuts `{GRAVITY, FLY_STEPS, REST_STEPS, BOUNCE_DAMPING,
  REST_SPEED, BOUNCE_PAUSE, WAKE_DISTANCE, WAKE_CHANCE, CHASE_STEPS,
  DRIVEN_STEPS, STEER_*, LAUNCH_SPEED_MIN/MAX, STUN_TIME_MIN/MAX,
  REST_TIME_MIN/MAX, TARGET_SPEED_MIN/MAX, NUT_KINDS (0x43E..=0x440),
  LARGE_KIND, REWARD_COUNT}`.

## 5. Functions (ids F…)

`<W>` is `ShovelWorld`, `NutsAndBoltsWorld` (K3). Hooks and helpers are
private. Fixed unless (p).

| Id | Original | Rust item | Kind | Row |
|---|---|---|---|---|
| F1 | `chnewshovel_entrypoint_0` | `shovel::info` (and `entry`) | ported | C1 |
| F2 | `func_8080000C_chnewshovel` | `shovel::first_update` | ported | C2 |
| F3 | `func_8080004C_chnewshovel` | `shovel::update` | ported | C3 |
| F4 | `func_80800310_chnewshovel` | `shovel::on_remove` | ported | C4 |
| F5 | `func_80800330_chnewshovel` | `shovel::on_message` | ported | C5 |
| F6 | `func_80800570_chnewshovel` | `shovel::animation_sounds` | ported | C6 |
| F7 | `func_80800610_chnewshovel` | `shovel::wants_to_chase -> bool` | ported | C7 |
| F8 | `func_808006B0_chnewshovel` | `shovel::enter_state` (no result) | ported | C8 |
| F9 | `func_808007F8_chnewshovel` | `shovel::set_phase<W>(world, actor, phase: HopPhase)` (no result) | ported | C9 |
| F10 | `func_80800930_chnewshovel` | `shovel::hop_tick -> MoveResult` | ported | C10 |
| F11 | `func_80800A50_chnewshovel` | `shovel::hop_move -> MoveResult` | ported | C11 |
| F12 | `func_80800B5C_chnewshovel` | `shovel::at_home -> bool` | ported | C12 |
| F13 | `func_80800BC0_chnewshovel` | `shovel::driver_jumps -> bool` | ported | C13 |
| F14 | `func_80800C58_chnewshovel` | `shovel::in_leap_reach -> bool` | ported | C14 |
| F15 | `func_80800CC4_chnewshovel` | `shovel::play_thud` | ported | C15 |
| F16 | `func_80800D18_chnewshovel` | `shovel::emit_dust` | ported | C16 |
| F17 | `func_80800DC8_chnewshovel` | `shovel::reply_ice_chunks -> i32` | ported | C17 |
| F18 | `chnutsnbolts_entrypoint_0`, `chnutsnbolts_entrypoint_1`, `chnutsnbolts_entrypoint_2` | `nuts_and_bolts::{nut_info, bolt_info, large_info}` (and `_entry`) (p: the names of the three kinds) | ported (3) | C1 |
| F19 | `func_80800024_chnutsnbolts` | `nuts_and_bolts::first_update` | ported | C18 |
| F20 | `func_80800080_chnutsnbolts` | `nuts_and_bolts::update` | ported | C19 |
| F21 | `func_808005D0_chnutsnbolts` | `nuts_and_bolts::on_message` | ported | C20 |
| F22 | `func_808008FC_chnutsnbolts` | `nuts_and_bolts::on_remove` | ported | C23 |
| F23 | `func_8080092C_chnutsnbolts` | `nuts_and_bolts::enter_state` | ported | C21 |
| F24 | `func_80800A88_chnutsnbolts` | `nuts_and_bolts::try_wake<W>(world, actor, forced: bool, state: AnimationIndex) -> bool` | ported | C22 |
| F25 | `func_80800B80_chnutsnbolts` | `nuts_and_bolts::wake_sounds` | ported | C24 |
| F26 | `func_80800BD4_chnutsnbolts` | `nuts_and_bolts::chase_sound` | ported | C25 |
| F27 | `func_80800C04_chnutsnbolts` | `nuts_and_bolts::give_up_sounds` | ported | C26 |
| F28 | – | `nuts_and_bolts::fly` (state FLY's body) | helper (cut) | C19 |
| F29 | – | `nuts_and_bolts::chase` (state CHASE's body) | helper (cut) | C19 |
| F30 | – | `nuts_and_bolts::drop_reward_on_death` (`SHOT`'s reward test) | helper (cut) | C20 |

29 originals (the three getters count one each): 29 ported, none
merged, split, deferred or dropped; three helpers cut from F20 and F21.

## 6. The cut

### 6.1 The descriptors

| Kind | update | alt. | draw | remove | handlers | first update | message | data |
|---|---|---|---|---|---|---|---|---|
| shovel | F3 | **empty hook** (`func_80102EC0`) | `draw_with_message_setup` | F4 | std | F2 | F5 | block 0 `Shovel`, block 1 expression |
| nuts (3) | F20 | std | `set_standard_draw` | F22 | std | F19 | F21 | block 0 `NutsAndBolts` |

The three nuts' descriptors differ in the actor id and the animation
table only. Each names the shared respawn table.

### 6.2 The updates

**Shovel** (F3). Nothing while suspended. Then `update_expression`, the
move result := F10, F6, then the states:

- IDLE: F7 → F8(NOTICE).
- NOTICE: stopped → F8(F7 ? HOP : IDLE).
- HOP: F13; F7: the player's position into the anchor and, landed, F8(F14 ?
  LEAP : HOP). Not F7: landed → F8(RETURN).
- LEAP: F7 → the player's position; the result has `LANDED` → speed 0;
  landed → F8(LAND).
- LAND: stopped → F8(F7 ? HOP : F12 ? IDLE : RETURN).
- RETURN: F7: landed → F8(HOP). Else at home: speed × the damping;
  landed → F8(F12 ? IDLE : RETURN).

"Landed" is phase `LANDED`. The player's position is read through
`player_position_of(first_player_outside_transformations(…))`. A none
slot is passed on as 4c gives it (see C7).

**Nuts** (F20). Nothing while suspended. The player's position into the
anchor. Not `in_cycle`, or `is_returning`:
`push_players_out_of_actor_sphere`. Then "ran out" := the timer's step
(`bt_core`'s variant that reports reaching zero).

- FLY (F28): `velocity.y` -= gravity × dt; `move_actor(FLY_STEPS)`. Outside
  the map (`in_map_bounds`): `mark_for_deletion`, **the frame ends**. On
  `HIT_WALL`: the velocity is reflected on `last_wall_normal` and damped
  per axis. Below the rest speed: `move_actor(REST_STEPS)`, F23(WAKE),
  the frame ends. Else, when the timer ran out: the bounce sound, and
  `timer` := the bounce pause.
- IDLE: F24(false, WAKE).
- WAKE: F25; stopped → F23(CHASE).
- CHASE (F29): driven: the stick, speed := target speed, `turn_yaw`,
  `move_actor_scaled(DRIVEN_STEPS, curve × strength)`. Not driven:
  - not launched: the steer block with `turn_after_step`;
  - launched: the target yaw to the anchor and `turn_yaw`, no route;
  - then the speed approached, `move_actor_scaled(CHASE_STEPS, curve)`;
  - give up: not launched, on a turn frame with the give-up draw and the
    player out of reach or territory → F23(GIVE_UP); launched with the
    main player not noticeable → F23(PAUSE).
  
  Then F26.
- PAUSE: F26; the main player noticeable and F24(true, CHASE) false →
  F23(GIVE_UP).
- GIVE_UP: F27; stopped → F23(IDLE), `timer` := `next_float_in` (rest
  time).
- STUNNED: not launched → `update_stun_fx`; the stun timer's step
  crosses zero → `stop_stun_fx`, and F24(true, CHASE) false →
  F23(GIVE_UP).
- DEAD: not launched → `update_stun_fx`.

### 6.3 The message hooks

| Message | Shovel (F5) | Nuts (F21) |
|---|---|---|
| `PRE_DRAW` | `standard_pre_draw`, part selector (3, 1) | – (0) |
| `ACTIVATED` | `acquire_expression(slot 1, the eyes' model)`, `set_look_limits`, `set_head_shares`; `acquire_route` | `acquire_route` |
| `TOUCHED` | – (0) | not driven and CHASE → F23(PAUSE) |
| `STRUCK` | – (0) | suspended → reply 0; not STUNNED → F23(STUNNED) |
| `SHOT` | `explode_skeleton_at_short(the argument's position)`, `set_collidable(false)`, `play_one_shot` (shot), `rumble`, `alert` cleared | F30, F23(DEAD); reply 1 |
| `SKELETON_EXPLODED` | `set_skeleton_section` on the skeleton (the message's pointer); `set_respawn_state(3)` else `mark_for_deletion` | – (0) |
| `RESPAWN_STATE` | argument 0 → F8(IDLE) | – (0) |
| `RELEASED` (0x02; sender: Bottles' revenge, §0.4 of `minjo.md`) | not refreshed → `set_respawn_state(1)` else fade-and-delete; refreshed → F8(RETURN) | not refreshed and `set_respawn_state(1)` refused → F23(LEFT), `start_fade_out_and_delete`, territory bit 16 (`set_present(false)`), `alert`, `blocks_routes` cleared |
| `ICE_CHUNKS` | F17 | the large kind: the second list, reply 2; else the first, reply 1 |
| `LOOK_ANGLES` | no expression → reply 0; else `look_angles` into a zeroed vector, `set_vector` | – (0) |
| `POSSESSED` (0x01; sender: Bottles' revenge, §0.4 of `minjo.md`) | reply 1, nothing done | – (0) |
| `nuts_and_bolts::messages::LAUNCHED` (0x8E; a module constant this unit declares, D-W5-70) | – (0) | the message's vector (`MessageReplies::vector`); velocity := from that point to the position, scaled to `next_float_in` (launch speed); F23(FLY); `reset_activity_radius(true)`; launched set; `timer` 0 |

**F30** (`SHOT`'s reward): the model centre. Not launched: `drops_reward`
→ `HitWorld::queue_reward_spawn([the first word, the centre's three
words, the yaw's word])` (main's method for `_chbaddiesetup_entrypoint_5` with `_10` as the hook, as 5b-1's
`walker_hit.md` F20 uses it; the first word is the plan's "reward count", which the hook reads as
`SpawnAt::actor_id`: PC-5b2-6). Launched: the cursor over the three kinds (`first_of_id`,
`next_of_id`). Another actor than this one in a state below DEAD means it
is not the last. The last pushes the same deferred call.

### 6.4 The nuts' `enter_state` (F23)

`play_animation(state)` first. FLY: `alert` cleared. IDLE: `alert` set.
CHASE: target speed := `next_float_in`, speed 0. STUNNED: the stun timer
:= `next_float_in`. DEAD:
- the territory group and volume := 0, territory bit 16 := 0 (`set_present`), `alert`
  and `blocks_routes` := 0;
- then `set_respawn_state(2)` refused → `set_collidable(false)`,
  `start_fade_out_and_delete`.

## 7. Idioms

- The shovel's expression is reached through 4a g1's `expression()`
  (slot 1); the C's getter call becomes that accessor.
- The deferred reward's words are the floats' bits (`deferred::float_word`), as
  5b-1 does.
- The nuts' C passes `state` as `f32 *` (K&R); it is the state number.
- The skeleton explosion's position comes through the message argument
  (D4, Q-5b2-5).

## 8. Names

| Original | Name |
|---|---|
| "new shovel" | **shovel** (the mapping's) |
| data +0xC, +0x10 (shovel) | **phase**, **jump latch** |
| data +0x16, +0x18, +0x1C (nuts) | **launched**, **stun timer**, **target speed** |
| `ShovelFlags::disabled`, `NutsBits::unk64_29`, `NutsAndBoltsFlags::local_0` | `player_driven` (bit 29) |
| `NutsFlags37::local_7`, `local_8` | `blocks_routes`, `alert` |
| the three nuts kinds | **nut**, **bolt**, **large** (p: what the three are is not visible in the C; the large one has the long ice list) |

## 9. For the specification and the adapter

- **State:** data blocks; `Motion` (both kinds use velocity and
  `vertical`); `timer`; the expression; lifecycle 29, 24, 31; territory
  group, volume, bit 16; presentation 2.
- **Cases:** every phase and state, driven and not, launched and not;
  F30 with zero, one and several living nuts; the fly's out-of-map exit
  and rest exit (both end the frame); `RELEASED`'s three outcomes.
- **Draws:** C15, C21, C22, the nuts' give-up draw.
- **Stubs:** `move_actor`'s results drive the hops and the fly; the
  stub must report `LANDED` and `HIT_WALL`.

## 10. Considered and rejected

- **A shared module for the two:** nothing in common beyond the group's
  pattern.
- **An enum for the hop phase:** it is a stored halfword that the code
  compares. A newtype with constants (O2) keeps the stored values.
- **Merging F25 to F27:** three different sound pairs and times; one-line
  functions.

## 11. Open questions

- **Q-5b2-9 (shovel, nuts): the C's two move calls per frame** (C11).
  `move_actor_scaled` and then `move_actor(FALL_STEPS)` are or-ed into one
  result. Planned as written: two calls, each with the `Motion` copied
  out and back. The porter keeps both.
  **Settled (2026-12-12, P3-12):** no decision asked; the two move calls
  are kept as planned.
- **Q-5b2-10. Territory bit 16** (L1): the nuts clear it on death and
  when left behind, together with `alert` and `blocks_routes`. 4a g2
  writes the same bits as `PRESENCE_BITS`, a private constant, with no
  view (Q-g2-8). Planned the same way: a private constant written
  through the word, until Q-g2-8 names the bit.
  **Answered (2026-12-12, P1-17):** stage F's neutral accessor of
  territory bit 16 in 4a's flag table (by position; wave-4 change, part
  A's work item); the nuts wrap it in the private view `set_present`
  (P); the private constant goes.
  **Answered (provisional, D-W5-70, 2026-12-22):** main has no such accessor (PC-5b2-4 of the plan check):
  this unit adds `TerritoryFlags::territory_bit_16`/`set_territory_bit_16` (D-W5-9 neutral form) to the core;
  the nuts keep the private view `set_present`.
- **PC-5b2-3 (plan check 5b-2). Message 0x8E.** The plan named it a global `LAUNCHED` "existing";
  main's catalogue lacks it, and its sender is not known.
  **Answered (provisional, D-W5-70, 2026-12-22):** `nuts_and_bolts::messages::LAUNCHED`, a module
  constant of the receiver (P1-03) until a sender is shown; this unit declares it.

## 12. Checks

- [x] All 29 functions read in full; each once in §5.
- [x] Draws C15, C19, C21, C22; no stops.
- [x] O1, O2, O13 cited.
- [x] F20 (142 lines) cut by state with F28, F29; F21 (88 lines) with
      F30.
- [x] Declarations compile (scratch crate).
- [ ] Not checked: C6's actor-less animation call and C22's argument
      type against the assembly.
