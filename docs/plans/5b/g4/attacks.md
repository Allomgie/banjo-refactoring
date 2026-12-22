# Plan: `actors::bosses::hag1` — Grunty's attacks (from `ch/digger/boss.c`, decomp `dd255b2`; `hag1/attacks.rs`)

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

> **Plan check 5b-4 (2026-12-22):** the callees, messages, flag accessors, module paths and the group's services bounds are aligned with main (`main` at `3c78a01`) and with the checked 5b-1 plans; `hag1.md` §0.6 maps every callee of the six TUs to main's item. The record of every change, the items main lacks and the open questions is `claude-workspace/wave5/coord/plancheck/PC_5b-4.md`.

Read `hag1.md` §0 first.

## 1. Summary

Four acts of Grunty's script that attack, each a part of her block:

- the **spell round**: casts a spell (actor 0x4F2) at the target player
  a number of times from a ROM table, pausing between casts; egg hits
  (`SHOT`) take health down to the table's floor; at the floor she
  drops a reward and the round reports "won";
- the **shell volley**: the machine turns to the player and fires
  mortar shells (`shell.md`) from one or both sides;
- the **minion jump**: while fewer ground minions (5b-1's 0x131) than a
  limit are out, she throws one from her lap to the ground in an arc;
  later she makes them all `BEAT`;
- the **carried item** (actor 0x4F6): she takes it, holds it between
  her hands and throws it; an egg hit while she holds it ends the fight
  stage.

## 2. Contract (ids C…)

No stop, no wrap, no draw unless said. "The target" is `target_player`.

| Id | Original; callers | Reads / writes | Calls, in order | Stops, draws | Domain; adapter |
|---|---|---|---|---|---|
| C1 | `func_808066A0`; Grunty's update | `AttackRound`, health, the spell | §6.1 | **O9:** step 5's spell placement skips an absent spell, but `CAST` goes to it present or not: absent → panic (the C sends to NULL) | **steps 0 to 11 and one other**; results 0, 1, 2 |
| C2 | `func_80806A78`; Grunty's update, `dialog_ended` | the round | the table copied (16 bytes, O14: a copy); until-pause 3, timer 1.75, casts := the table's; `set_phase(phase, 8)`, `end_camera`; the main player is the Clockwork Kazooie (4c `transformation_of`) → step 1, `send_interrupt(main, 0x8E)`; else C3 | – | the nine tables; both transformations |
| C3 | `func_80806B38`; C1, C2 | step, timer | `hatch_round` or `goes_on` → step 3, timer 0.15; else step 3, timer 1.75, the target faces her (4c, the direction from its position), `send_interrupt_with_word(target, 0x61, 1)` | – | – |
| C4 | `func_80806C08`; C1 | step, timer | `hatch_round` → step 11, 0.15; else `send_interrupt(target, 0x63)`, `send_interrupt_with_word(target, 0x61, 2)`, `speaker_camera(5, 1)`, step 11, timer 1 | – | – |
| C5 | `func_80806CA4`; Grunty's `PLAYER_LEFT` | step | 1 → 2; 9 → 10 | – | other steps unchanged |
| C6 | `func_80806CF8`; Grunty's `AFTER_LOOP` 0 | spell, step, until-pause | spawn 0x4F2 at her (`spawn_at_actor`; none → panic "grunty: spell spawn failed", P1-11's guard as for Q-5b2-12, `digger/boss.c`:3877), its position := her bone 0x1E (`kit::skeleton`), spell := its marker, step 5, until-pause − 1 if > 0, `play_animation(7)` | – | **O5:** the C's second parameter is always 0 (dropped) |
| C7 | `func_80806D84`; C1 | – | the spell's actor or none | – | – |
| C8 | `func_80806DC4`; Grunty's `SHOT` | health, round's hit sound, step | the marker's kind: 0x26C → 1, 0x26D and 0x26E → 2, 0x26F → 3, other → return; health := the larger of health − damage and the floor (int); C10; at the floor → handlers off; `aim_point`, the hit's sparks (`func_8010963C`); steps 4, 7 and 5 with a spell: nothing; else `play_animation(9)`, step 7 | C10's | the four kinds and one other; health at and above the floor |
| C9 | `func_80806EE4`; Grunty, C1 | `goes_on` | – | – | – |
| C10 | `func_80806F10`; C8, C28 | the given sound | none → a new one (`kit::audio`); the pitch from one of two (`next_int_in(0, 2)`); play at her position | **Draw:** one | – |
| C11 | `func_80806F8C`; C1 | – | `aim_point`; the angle to the reward point (none → 0); the machine's side (yaw ± 90) nearer it; the bounce kit's yaw (with `next_float_in(-30, 30)`); the reward spawn (Q-5b4-11); sound | **Draw:** one | [D] the point's floats are passed as integer words (the bits, not the values) |
| C12 | `func_808070B0`; Grunty's update | `ShellVolley`; the machine's parts, animation | `aim_player_camera`; step 1: timer → 2. 2: `moves::turn_machine_to_player(true, 80)` reached → C15: both → parts 3 and 4 shown, `machine::play_animation(0x11)`; one → part 3, animation 15; step 3. 3: the turn; the machine `has_passed(0.14)` → `defer_message(1)`; both and `has_passed(0.28)` → `defer_message(2)`. 4: timer → 2. 5: no 0x4F3 and no 0x4F4 (`kit::find`) → step 0, `release_player_camera`, **true** | – | **steps 0 to 5 and one other** |
| C13 | `func_80807280`; Grunty's update, `dialog_ended` | the volley | the table copied; `end_camera`, `follow_with_camera`, `set_phase(phase, 1)`; timer 1.5, step 1, shells := the table's | – | the two tables |
| C14 | `func_80807304`; Grunty's `AFTER_LOOP` 1, 2 | the volley; the machine's part | §6.2 | **Draws:** both sides: three; one side: two | sides 1 and 2; the 1800 bound on both sides |
| C15 | `func_8080761C`; C12, C14 | `both_sides` | – | – | – |
| C16 | `func_80807B18`; Grunty's activation | the jump | step 0, minion none, below 0, beat delay 4 | – | – |
| C17 | `func_80807B4C`; Grunty's on-remove | – | – | – | **dropped**: empty |
| C18 | `func_80807B54`; Grunty's update | the jump; the minion | §6.3 | **O9:** an absent minion in steps 2 and 3 panics (the C reads NULL) | **steps 0 to 4 and one other** |
| C19 | `func_80807DC0`; Grunty, the machine | enabled, below | – | – | – |
| C20 | `func_80807DF4`; Grunty's update | enabled, step | enabled off; steps 1 to 3 kept, else 4 | – | each step |
| C21 | `func_80807E3C`; Grunty's `AFTER_LOOP` 4 | the jump | §6.3 | **Draws:** one or two (the side), one (the scale) | the arena centre's angle found and not |
| C22 | `func_80808258`; Grunty's update | `CarriedItem`; the item's scale | §6.4 | **O9:** step 5 sends `CAST` to the item present or not (panic when absent) | **steps 0 to 5 and one other** |
| C23 | `func_8080843C`; Grunty's on-remove | the **round's** hit sound (+0x78) | `kit::audio`'s release | – | **quirk, kept:** the C releases +0x78 again, never the carried item's sound (+0xD8) |
| C24 | `func_80808470`; Grunty's update, `dialog_ended` | carrying, the carried hit sound, step | carrying; sound 0; `set_phase(phase, 8)`; the target faces her; `has_said(11)` false → `speaker_camera(3, 1)`, `say`, step 1; else handlers on, step 1 | – | – |
| C25 | `func_80808560`; C22, `dialog_ended` | step, timer | the item's scale 0.8; `play_animation(0xB)`; `end_camera`; handlers on; step 4, timer 0.5 | – | [D] a result declared, none returned (unread); the item absent: panic (O9) |
| C26 | `func_808085E0`; Grunty's `AFTER_LOOP` 5 | item, step | spawn 0x4F6 at her (none → panic "grunty: item spawn failed", P1-11's guard as for Q-5b2-12, `digger/boss.c`:4605), item := its marker; C29; `say_once(11)` false → scale 0.1, animation 10, step 2; else scale 0.8, animation 11, step 4, timer 0.5 | – | – |
| C27 | `func_808086A8`; C22, C25, C29 | – | the item's actor or none | – | – |
| C28 | `func_808086E8`; Grunty's `SHOT` while carrying | the carried hit sound; phase; item; health | C10; an item and an egg kind (as C8) → handlers off, `set_phase(0x41, 0xD)`, `speaker_camera(3, 1)`, `say`, `send_interrupt(target, 0x63)`, `DROP_TO` to the item with her height + 200 (as `i32`, truncated; the integer height 5b-5 reads, P4-03), item none, step 0, health 0 | C10's | with and without an item; each kind |
| C29 | `func_808087F0`; C22, C26 | the item's position | an item and her bone 0x10 → bone 0x1E; the midpoint, 80 along her yaw + `look_yaw`, 80 up | – | – |

Exceptions: O9 at C1, C18, C22, C25 (absent actors panic where the C
reads NULL); O5 at C6. No O6 or O7 exception.

## 3. State

| Original | Class | Becomes |
|---|---|---|
| Grunty +0x5C .. +0x78 | game state | `AttackRound` (T1) with `RoundTable` (T2) |
| Grunty +0x7C .. +0x97 | game state | `ShellVolley` (T4) with `VolleyTable` (T5); `both_sides` written by `machine::play_animation` (R-other) |
| Grunty +0xA4 .. +0xCB | game state | `MinionJump` (T6) |
| Grunty +0xCC .. +0xD8 | game state | `CarriedItem` (T7) |
| `D_80809C60` … `D_80809CE0` | initialised data | `AttacksData::rounds: [RoundTable; 9]` |
| `D_80809CF0`, `D_80809D00` | initialised data | `AttacksData::volleys: [VolleyTable; 2]` |
| `D_8080A104`, `D_8080A11C`, `D_8080A120` … `D_8080A154` | initialised data | `AttacksData`'s sounds, the reward point, the landing colour |

## 4. Types

Declarations: `workers/p5/g5b4/src/hag1/attacks.rs` (compiled).

- **T1 `AttackRound`**: `step: RoundStep` +0x5C, `casts_left` +0x5D,
  `until_pause` +0x5E, `goes_on: bool` +0x5F, `timer` +0x60, `spell:
  Option<MarkerId>` +0x64, `table: RoundTable` +0x68, `hit_sound` +0x78.
- **T2 `RoundTable`** (16 bytes): `casts: u8`, `health_floor: u8`,
  `spell_right: i16`, `spell_wrong: i16`, (pad), `cast_pause: f32`,
  `long_pause: f32`. `spell_right` and `spell_wrong` are the spell's
  speed for `CAST`'s low half (P4-03's check against 5b-5's reading,
  §6.1).
- **T3 `RoundStep(u8)`** (O2: 0 to 11; the porter names the twelve
  values from §6.1: IDLE, FACING, …; p).
- **T4 `ShellVolley`**: `step: i16` +0x7C, `shells_left: i16` +0x7E,
  `both_sides: bool` +0x80 (`i16`), `timer` +0x84, `table` +0x88.
- **T5 `VolleyTable`** (16 bytes): `shells`, (pad), `near`, `far`
  (`i16`), (pad), `reload: f32`, `slow`, `fast` (`i16`). The C reads
  the halfwords as floats where used (conversion, not a view).
- **T6 `MinionJump`**, **T7 `CarriedItem`** (fields in the code).
- **T8 `AttacksData`**. Constants (p): `SPELL_ID` (0x4F2),
  `CARRIED_ITEM_ID` (0x4F6), the egg kinds 0x26C to 0x26F
  (`EGG_KIND_…`, 4a's names if any), the interrupts 0x8E, 0x63, 0x61
  (4c's names), the bones 0x10, 0x1E, the texts, the arc's height 500,
  the throw's distance 600, the volley's bound 1800.

## 5. Functions (ids F…)

| Id | Original | Rust item | Kind | Row |
|---|---|---|---|---|
| F1 | `func_808066A0` | `attacks::round_step(world, actor) -> i32` | ported | C1 |
| F2 | `func_80806A78` | `attacks::start_round(world, actor, Phase, round: usize)` | ported | C2 |
| F3 | `func_80806B38` | `attacks::face_player` | ported | C3 |
| F4 | `func_80806C08` | `attacks::end_round` | ported | C4 |
| F5 | `func_80806CA4` | `attacks::player_left` | ported | C5 |
| F6 | `func_80806CF8` | `attacks::cast_spell` | ported | C6 |
| F7 | `func_80806D84` | `attacks::spell(world, actor) -> Option<ActorIndex>` | ported | C7 |
| F8 | `func_80806DC4` | `attacks::shot(world, actor, by: MarkerId)` | ported | C8 |
| F9 | `func_80806EE4` | `attacks::set_goes_on(world, actor, on)` | ported | C9 |
| F10 | `func_80806F10` | `attacks::play_hit_sound(world, actor, LoopSound) -> LoopSound` | ported | C10 |
| F11 | `func_80806F8C` | `attacks::drop_reward` | ported | C11 |
| F12 | `func_808070B0` | `attacks::volley_step(world, actor) -> bool` | ported | C12 |
| F13 | `func_80807280` | `attacks::start_volley(world, actor, Phase, volley: usize)` | ported | C13 |
| F14 | `func_80807304` | `attacks::launch_shell(world, actor, side)` | ported | C14 |
| F15 | `func_8080761C` | `attacks::both_sides(world, actor) -> bool` | ported | C15 |
| F16 | `func_80807B18` | `attacks::reset_jump` | ported | C16 |
| F17 | `func_80807B4C` | an empty `fn` with its alias | **dropped**: empty, called from the on-remove (the alias rule of 2026-12-20: an empty `fn` carries `#[doc(alias)]`) | C17 |
| F18 | `func_80807B54` | `attacks::jump_step` | ported | C18 |
| F19 | `func_80807DC0` | `attacks::allow_jumps(world, actor, below)` | ported | C19 |
| F20 | `func_80807DF4` | `attacks::stop_jumps` | ported | C20 |
| F21 | `func_80807E3C` | `attacks::launch_minion` | ported | C21 |
| F22 | `func_80808258` | `attacks::carry_step` | ported | C22 |
| F23 | `func_8080843C` | `attacks::release_hit_sound_again` | ported | C23 |
| F24 | `func_80808470` | `attacks::start_carry(world, actor, Phase)` | ported | C24 |
| F25 | `func_80808560` | `attacks::ready_throw` | ported | C25 |
| F26 | `func_808085E0` | `attacks::take_item` | ported | C26 |
| F27 | `func_808086A8` | `attacks::item(world, actor) -> Option<ActorIndex>` | ported | C27 |
| F28 | `func_808086E8` | `attacks::shot_while_carrying(world, actor, by)` | ported | C28 |
| F29 | `func_808087F0` | `attacks::hold_item` | ported | C29 |

29 originals: 28 ported, 1 dropped. The tables are passed by index
(`round`, `volley`) into `AttacksData` (O14: the C passes the ROM
address; the copy is what the block holds).

## 6. The cut

### 6.1 The round (C1, 142 lines; one function, p)

HUD item 0x10A (health). Steps: 2 → C3, the machine's hull off
(`lamps::hold_uncollidable`). 3 → the same hold; the timer → handlers on,
4. 4 → `defer_message(0)`. 5 → place the spell at her bone 0x1E moved
80 along yaw + `look_yaw` (when present); `has_passed(0.33)` →
`hag1::messages::CAST` (the target's slot in the high half, the speed
`spell_right` or `spell_wrong` by `quiz.answered_right` in the low half;
P4-03: checked against 5b-5's reading, `grunty_fireball.md` Q-5b5-18,
the layouts agree), spell none; `is_stopped` → `until_pause` 0:
casts − 1, at 0 → 8 (timer 1), else animation 8, 6, until-pause 3,
timer `long_pause`; otherwise animation 8, 6, timer `cast_pause`. 6 →
health at the floor → 8; the timer → 4. 7 → stopped: at the floor → 8;
until-pause 0 and casts 0 → 8; else 4. 8 → the spell still exists
(`kit::find`) → wait; the timer → handlers off; `goes_on` and not at
the floor → 0, **1**; the Clockwork Kazooie's slot (4c) → 9,
`send_interrupt(slot, 0x8E)`; else C4, **0**. 10 → hold, C4. 11 → hold;
the timer → 0; at the floor → C11, `goes_on` off, **2**; else **1**. The
porter may cut steps 5 and 8 into helpers (p).

### 6.2 The shell (C14)

The destination: both sides → the target's predicted position (4a
`predicted_position(slot, 0)`) moved by a random distance (near..far)
at the yaw to the target ± 90 (side 2: −90) plus a random −80..80;
one side → the predicted position. Its height 0; beyond 1800 → scaled
to 1800; the height := hers. Side 1: machine part 3 hidden, the
machine's bone 11, spawn 0x4F3 there (`spawn_at_point`; none → panic "grunty: first-side shell spawn failed", P1-11's guard as for Q-5b2-12, `digger/boss.c`:4090), its anchor :=
the destination, scale 0.25, its `target_yaw` 0, its speed random
(slow..fast), the sound, shells − 1 when > 0. Side 2: part 4, bone 10,
`target_yaw` 45, no count (none → panic "grunty: second-side shell
spawn failed", :4104). Then: one side or side 2 → shells 0 → step
5; else step 4, timer `reload`.

### 6.3 The minion jump (C18, C21)

C21: the angle from her to the arena's centre; none → the yaw to the
target ± 45 (`chance(0.5)`); start := her position + 500 up; landing :=
600 along the yaw; spawn 0x131 at the start (none → panic "grunty: jump minion spawn
failed", P1-11's guard as for Q-5b2-12, `digger/boss.c`:4392), its behaviour byte +0x75
bit 1 cleared (`set_in_snapshot(false)`), its yaw, scale random 1.2..1.6, minion := its marker,
timer 1, step 2, sound. C18: step 0 → enabled and fewer 0x131 than
`below` (`kit::find`'s count) → 1, `defer_message(4)`. 2 → `step_timer`;
the minion's position from the arc (the remap, lerp, sine × 500);
the main player kept out (`push_out_of_sphere`, `func_800F4F34`, by the minion's scale);
done → dust, sound 0x419, the minion's `landed` (5b-1's view,
`pub(in crate::actors::bosses::hag1)`, P2-18; Q-5b4-4), 3. 3 →
`ai::walker::lift_sight_limit::<W, Walker>(minion)` (5b-1 U1; `Hag1World` adds `WalkerWorld`); enabled → 0,
else 4; minion none. 4 → the beat delay down; at 0 every 0x131 gets
`BEAT`, step 0.

### 6.4 The carried item (C22)

HUD 0x10A; C29. 1 → `defer_message(5)`. 2 → the item's scale by the
animation's time (0.1..0.8); stopped → `throw_now` → C25 and return;
else animation 0xB, 3. 3 → `throw_now` → C25. 4 → timer → animation
0xC, 5. 5 → `has_passed(0.33)` → the number register 800
(`MessageReplies::set_value`: the float the receiver reads through
`value()`), `hag1::messages::CAST` to the item (the target's slot in the
high half, a constant speed in the low half; P4-03: checked against 5b-5's
reading, the layouts agree), item none; stopped → animation 8, 1, timer
0.5.

## 7. Idioms

- C23 releases the round's sound, not the carried item's: the C's
  struct view names +0x78 (kept; the carried sound leaks as in the C).
- `throw_now` (+0xCD) is read but never written in the TU (kept, O1:
  always false unless the specification sets it).
- `spawn_at_point`'s yaw is the float yaw converted to `i32` (C21).

## 8. Names

| Original | Name |
|---|---|
| actor 0x4F2, 0x4F6 | Grunty's **spell**, the **carried item** |
| +0x5D, +0x5E, +0x5F | **casts left**, **until pause**, **goes on** |
| +0x69 of the round's table | the **health floor** |
| +0x80 | **both sides** (the volley) |
| +0xA6, +0xA7 | the jump's **below** limit, the **beat delay** |

## 9. For the specification and the adapter

- **State:** the four parts by offset; health; the machine's parts;
  the spell, item and minion actors.
- **Cases:** every step of the four machines; `SHOT` with each kind in
  each round step; health at the floor and above; the two volleys with
  both sides and one; the 1800 bound; the jump with fewer and as many
  minions as `below`; `PLAYER_LEFT` in steps 1 and 9.
- **Random:** C10, C11, C14, C21: fix the draws for both branches.
- **Panics (O9):** C1 step 5 and C22 step 5 without the actor (the
  specification keeps them present); C18 without a minion.

- **DEVIATIONS rows (P1-11 as for Q-5b2-12):** C6 "grunty: spell spawn failed" (`digger/boss.c`:3877), C14 "grunty: first-side shell spawn failed" (:4090) and "grunty: second-side shell spawn failed" (:4104), C21 "grunty: jump minion spawn failed" (:4392), C26 "grunty: item spawn failed" (:4605): the C writes through each spawn's result without a test; the spawn returns null only for a kind without the standard constructor (`P1-11_CHECKS.md` §1). Guards never hit.

## 10. Considered and rejected

- **The tables by reference** (as the C's address): the block holds a
  copy, and the oracle compares the copy (O14).
- **Releasing the carried sound in C23:** not the C (quirk kept).

## 11. Open questions

- **Q-5b4-11 (against the owners of `ch/bounce.c` and
  `ch/baddiesetup.c`, wave 5).** The reward drop calls the bounce kit's
  yaw setter (`_chbounce_entrypoint_3`) and the baddie set-up's spawner
  with its own spawn hook (`_chbaddiesetup_entrypoint_5` with
  `_entrypoint_10`, item 0x21, the point's float bits as words).
  Neither has a planned item the group could find. Recommendation: their
  owners name `bounce::set_next_yaw` and `baddie_setup::spawn_with(hook,
  kind, point)`; planned as stand-ins.
  **Answered (2026-12-12, P4-04):** provisional names waiting for an
  owner: the coordinator names the owners of `ch/bounce.c` and
  `ch/baddiesetup.c`, and the owners' names win at port time (the porter
  renames); `set_next_yaw` and `spawn_with` stay (P) until then.
  **Plan check 5b-4 (2026-12-22):** main has both, as 5b-1 uses them:
  `HitWorld::set_bounce_yaw(yaw)` (`_chbounce_entrypoint_3`) and
  `HitWorld::queue_reward_spawn(words: [u32; 5])` (`_chbaddiesetup_entrypoint_5`
  with `_entrypoint_10`); the services methods take these names.

## 12. Checks

- [x] All 29 functions read in full; each once in §5.
- [x] Draws C10, C11, C14, C21; stops (panics) C1, C18, C22, C25.
- [x] No function over 150 lines; C1 is one `match` of short arms (§6.1).
- [x] Declarations compile.
- [ ] Not checked: 4c's names of the interrupts and of `func_800F4F34`,
      `func_800F8444`; the egg kinds' names.
