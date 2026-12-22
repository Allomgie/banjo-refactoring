# Plan: `actors::enemies::ai::walker::{hit, input_control}` and the health core of `ai::walker::common` (from `su/coaster/hit.c`, `su/coaster/player.c`; decomp `dd255b2`)

> **Erratum (2026-12-19, wave-6 answers):** Bottles' revenge (6-3) is the only sender of messages 1, 2 and 0x97, so they are global `Message` constants (P1-01, Q-63-1, Q-63-3): `WOKEN` → `Message::POSSESSED` (1); `LEFT_BEHIND` → `Message::RELEASED` (2) (the message constants only; a state-change reason `WOKEN` stays). The provisional module constants are not declared; the first porter who needs one adds it to 4a's `impl Message` under the global name.

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

> **Plan check 5b-1 (2026-12-22):** the callees, messages, flag accessors and module paths are aligned with main (`main` at `3c78a01`); the record of every change, the items main lacks (M1–M7) and the open questions is `claude-workspace/wave5/coord/plancheck/PC_5b-1.md`. By the standing placement rule (author, 2026-12-19: shared code goes below a mapped kind, never into an unmapped module) `ai::common` is `ai::walker::common` and `enemies::burrowing` is `enemies::hillbilly::burrowing`; The author's provisional answers of 2026-12-22 (D-W5-55 to D-W5-61) are applied: one file per kind as the mapping has them, `HandlersRef` places 9 to 13, `impl KindState for Motion` and `BehaviourFlags::burning` in the core.

Read `walker.md` §0 first (the pattern, the flag views, the demand, the
group's questions) and its §4 and §8 (the part, the states, the reasons).

## 1. Summary

`hit`: the walker's four handlers of its marker (touched, struck, shot,
and the hit proper with health, knock back, sparks, reward and
reaction), the frame of the stunned state with its ring of particles and
its looped sound, and the stomp of an attack. `input_control`: the frame
of a walker a controller drives, and the walker's part of the two
activity messages. `common` gets the part of the hit handler that the
flyer's handler repeats statement for statement.

Shape: the handlers are free functions in the hook types of
`MarkerHandlers<W>`, generic over the host state; `on_hit` (147 lines in
the C) is cut into the shared health core, a knock back and a reaction;
the damage filter is a pure function. `input_control::update` is a
`match` on the state number with one function per state family.

## 2. Contract (ids C…)

Unless a row says otherwise: no stop, no wrap, no draw. `walker::Cn`
are rows of `walker.md`. A handler gets the walker's marker and the
other marker; the actor is `HitWorld::actor_of_marker`. "Player's marker": the
marker's kind is 0; its slot is the marker's `actor_slot` field (4a
group 3).

| Id | Original; callers | Reads / writes | Calls, in order | Stops, wraps, draws | Domain; adapter |
|---|---|---|---|---|---|
| C1 | `sucoasterhit_entrypoint_0`; the descriptors of 9 members | – | – | – | the table: touched, struck, shot, hit, none; the adapter compares the five slots with `D_80800CB0` |
| C2 | `func_8080000C_sucoasterhit`; slot 0, C6 | `suspended`, `burning`, state, `player_driven`; writes `ids.notice_delay` | nothing while suspended or burning; `seconds_to_frames` (2 s); unless in IDLE, ATTACK, LEAVE or driven: `request_state(STROLL, TOUCHED)`; accepted and the other is a player's marker: `turn_randomly_unless_blocked(block byte, 0, 1.0, 70, 120)` | the kit's draw | the other marker of kind 0 and not; [D] no result declared: 0 |
| C3 | `func_80800114_sucoasterhit`; slot 1, C6 | `suspended`, state; writes `stun_renewed` | by the other's kind: `STUNNING_KIND`: `request_state(STUNNED, STRUCK)` unless already stunned, then the flag (after the request: the part is read again); else `has_animation_entry(FLINCH)` and `request_state(FLINCH, STRUCK)` | – | – |
| C4 | `func_808001C8_sucoasterhit`; slot 2, C6 | `suspended` | `request_state(DIE, BEATEN)` | – | – |
| C5 | `func_80800208_sucoasterhit`; C6 | – | `max_i32(1, damage)` only for counter 0 with a damage other than 0 or a player's marker | – | pure: (kind, damage, counter) → (treatment, damage). `STUNNING_KIND`: `STUN` and twice the damage (**wrap:** `wrapping_mul`). Counter 0, damage 0, not a player: damage 0. [D] the original's third parameter (the knock back) is not read |
| C6 | `func_80800294_sucoasterhit` [asm_review]; slot 3 | health, state, `Motion`, yaw, target yaw; part: `stomp_cancelled`; the marker's `contact_shape` | §6.1 | **Wrap:** the health counter is stored as a byte after `max_i32(0, …)` (a negative damage raises it past 255). **Draw:** one in the knock back (C11). No stop: the division is behind the test for damage 0 | counters 0, 1, 2 with health 0, 1, 100; damage 0, 1, 2, 100, -1; the three kinds of attacker; reward 0 and not; §9 |
| C7 | `func_80800870_sucoasterhit`; C8 | row: the cue; `loop_sound` | nothing for a cue without a sound. On: without a source `run_sound_script(None, Some(position), Some(dizzy_sound))` (`SoundWorld`) gives it, then one `next_float_in(-0.05, 0.05)`, `set_sound`, `set_volume`, `set_pitch` (the draw plus the row's pitch, in this order); with a source: `run_sound_script(Some(source), Some(position), None)`, `play`. Off: `finish` and the source is cleared | **Draw:** one when the source is made | a `run_script` that hands out no source: nothing more this frame |
| C8 | `sucoasterhit_entrypoint_1`; `walker::C4` (STUNNED), C13 | `stun_renewed` (read, then cleared), timer, position | renewed: the timer starts again. C7 (`Dizzy`, on while renewed or the timer is above 0). Over: `freeze_animation(false)`, `request_state(STROLL, RECOVERED)`, `true`. Else: x and z each moved by the stun's jitter with the sign from `FrameCounter::masked(1)` (read twice; opposite signs), `walker::C26`, C9, `false` | – | timer at 0 and just above |
| C9 | `func_80800AEC_sucoasterhit`; C8 | part: `stun_cursor` (in and out) | `surface_points` (the slice's length is the original's fourth argument, `per_volume` its third; against group 1's C43); with points: `sphere_centre`, `move_slot_emitter(STUN_RING_SLOT)`, `run_script` once for the emitter and once per point (from the point towards the centre) | **Wrap:** the cursor into a byte. The kit's draws | count -1 (not drawn), 0, 5; result `count >= 0` |
| C10 | `sucoasterhit_entrypoint_2`; `walker::C4` (ATTACK), C13 | row: `options.stomps()` | `start_shake_at` (4b-3, P2-163), `Rumble::request_constant` (direct, `EngineWorld::rumble_mut`), `joy::rumble`, `send_message(actor, STOMPED, 0)` | – | the option set and clear |
| C11 | – (helper of C6) | yaw, target yaw | `is_egg`: `eggs::common::previous_position`, `eggs::common::last_move` (P2-161) of the egg's actor; a player's marker: `first_hit_sphere`, `velocity_of`, and below the speed bound `yaw_of`, `set_xz_direction`; else `marker_position` (`HitWorld`) and a zero velocity. `yaw_between_points`, `yaw_of_xz_vector` (the position's yaw when the velocity has none), one `next_float_in(-30, 30)`, `normalize_degrees`, `set_bounce_yaw`, `set_bounce_angle` (P2-09), `start_bounce(row: strength + 15, actor)` (`HitWorld::start_bounce(row: usize, actor)`); the target yaw and then the yaw become the opposite heading | **Draw:** one | [D, asm] the decompilation passes the heading to both bounce setters; the mapping's note says the angle part is garbled: the porter reads the assembly of this block and reports |
| C12 | `sucoasterplayer_entrypoint_0`; `walker::C3` | state; part: scale, target speed, `stomp_cancelled`; `lifecycle` | §6.2 | – | all 64 states; the speed comparisons of §9 |
| C13 | `sucoasterplayer_entrypoint_1`; `walker::C25` (messages 1 and 2) | `player_driven`, state, territory group and volume, `collision_filter`; writes target yaw | AI: nothing in DIE or without a group or a volume; `refresh_territory_volume`: in IDLE one `chance(0.5)` and `request_state(IDLE or STROLL, WOKEN)`; else when `set_respawn_state(RELOCATING)` fails: `start_fade_out_and_delete`, `enter_state(LEAVE)`; then `AI_DRIVEN` set. Driven: `AI_DRIVEN` cleared; from NOTICE, TURN_BACK, ALERT, FLEE: `request_state(IDLE, DRIVEN)`; from WALK: STROLL. Both: the target yaw becomes the yaw | **Draw:** one, only on its path | [D] `refresh_territory_volume` is called without arguments in the C (the actor passes through) |
| C14 | `sucoasterplayer_entrypoint_2`; C12 | `Motion`; part: target speed; yaw, target yaw | `delay_factor`, `approach`, `walker::play_footsteps`, `angle_difference_magnitude`, `turn_yaw(DRIVEN_TURN)`, and below the angle bound `move_actor(DRIVEN_STEPS)` | – | the bound on both sides; result always 1 (the adapter's) |
| C15 | `sucoasterplayer_entrypoint_3`; C12 | writes target yaw (through the kit), target speed | `joy::stick_strength_or_yaw(actor, &mut yaw, 1)`, `walker::set_target_speed(run speed × stick)` | `walker::C9`'s stop | **O8:** the kit writes through a pointer to the actor's `target_yaw`: the port copies the field out, passes the local and stores it back at once |
| C16 | `func_8080076C_sucoasterplayer`; C12 | row: attack range; `lifecycle.controller()` | only with an attack range: `Input::hold_frames(controller, button 1) == 1` (direct), then `request_state(ATTACK, DRIVEN)` | – | hold 0, 1, 2 |

Exceptions: **O6, C9** (the cursor is the part's field, in and out
through the kit's `&mut i32`: read into a local, stored back as a byte).
**O8, C15** as its row. No exception by stop point.

## 3. State

| Original | Class | Becomes |
|---|---|---|
| `D_80800CB0_sucoasterhit` (five function pointers) | a table of functions | `hit_handlers::<W, S>()` (R-hook: the association is the code's) |
| `D_80800CC4`, `D_80800CDC` (sound scripts), `D_80800CE8`, `D_80800D14` (particle scripts) | initialised data | `WalkerHitData { hit_sound, dizzy_sound, stun_ring_emitter, stun_ring_particle }` in `Content::enemies.walker_hit` |

No variables. `input_control` has no data.

## 4. Types

Declarations: `workers/p5/g5b1/src/ai/{hit,input_control,common}.rs`.

- **T1 `HitTreatment(u32)`** [O1, O2: three bits the handler tests
  singly; the filter produces 0 or all three]: `PLAIN_LOSS` (1),
  `NO_SHOW` (2), `NO_KNOCK_BACK` (4), `STUN` (7), `has`.
- **T2 `WalkerHitData`**: four typed references to scripts (group 1's
  `SoundScriptRef`, the particles' script type of `bt_render`).
- **T3 `common::HitFacts { reward, damage, counter: i32 }`**: what both
  handlers read first; the counter stays `i32` [O5: it indexes
  `health` as it comes; the port panics above 2, where the original
  writes beside the field].
- **Constants** (literals of the code): `hit::STUNNING_KIND`,
  `STUN_RING_SLOT`, `STUN_RING_POINTS`, `STUN_SECONDS`, the jitter, the
  knock back's bounds; `common::FIRE_EGG_KIND`, `ICE_EGG_KIND`,
  `REFILLED_COUNTER`; `input_control::DRIVEN_STEPS`, `DRIVEN_TURN`, the
  angle bound, the action button (`bt_input::controller::Button`'s
  variant with the original's number 1; Q-g3-33).

## 5. Functions (ids F…)

`<W, S>` as in `walker.md`. All fixed unless (p).

| Id | Original | Rust item | Kind | Row |
|---|---|---|---|---|
| F1 | `sucoasterhit_entrypoint_0` | `hit::hit_handlers::<W, S>() -> MarkerHandlers<W>` | ported | C1 |
| F2 | `func_8080000C_sucoasterhit` | `hit::on_touched::<W, S>(world, marker: MarkerId, other: Option<MarkerId>) -> i32` | ported | C2 |
| F3 | `func_80800114_sucoasterhit` | `hit::on_struck::<W, S>(…) -> i32` | ported | C3 |
| F4 | `func_808001C8_sucoasterhit` | `hit::on_shot::<W, S>(…) -> i32` | ported | C4 |
| F5 | `func_80800208_sucoasterhit` | `hit::filter_damage(attacker_kind: u32, damage: i32, counter: i32) -> (HitTreatment, i32)` | ported (O6: both results returned) | C5 |
| F6 | `func_80800294_sucoasterhit` | `hit::on_hit::<W, S>(world, marker, attacker: Option<MarkerId>, hit: HitMatch)` | split (§6.1) | C6 |
| F7 | `func_80800870_sucoasterhit` | `hit::update_cue_loop::<W, S>(world, actor, cue: WalkerCue, on: bool)` (private) | ported | C7 |
| F8 | `sucoasterhit_entrypoint_1` | `hit::update_stunned::<W, S>(world, actor) -> bool` | ported | C8 |
| F9 | `func_80800AEC_sucoasterhit` | `hit::emit_stun_ring::<W, S>(world, actor) -> bool` (private) | ported | C9 |
| F10 | `sucoasterhit_entrypoint_2` | `hit::stomp::<W, S>(world, actor)` | ported | C10 |
| F11 | `sucoasterplayer_entrypoint_0` | `input_control::update::<W, S>(world, actor)` | split (§6.2) | C12 |
| F12 | `sucoasterplayer_entrypoint_1` | `input_control::on_activity_message::<W, S>(world, actor)` | ported | C13 |
| F13 | `sucoasterplayer_entrypoint_2` | `input_control::step::<W, S>(world, actor, acceleration: f32)` | ported | C14 |
| F14 | `sucoasterplayer_entrypoint_3` | `input_control::read_stick::<W, S>(world, actor) -> bool` | ported | C15 |
| F15 | `func_8080076C_sucoasterplayer` | `input_control::attack_on_button::<W, S>(world, actor) -> bool` (private) | ported | C16 |

15 originals: 13 ported, 2 split. Helpers:

| Id | Rust item | Contract | |
|---|---|---|---|
| F16 | `common::hit_counts<W>(world, attacker: MarkerId, hit: HitMatch) -> bool` | an actor's hit counts; a player's when `can_attack(slot)` and `attack_counts(slot)` both hold (the second is asked only after the first; 4c names the two), or else when `hit_player_damage` (P2-116) is 0 | fixed (shared with the flyer) |
| F17 | `common::lower_health<W>(world, actor, counter: i32, loss: i32)` | `health[counter] = max_i32(0, health − loss)` as a byte | fixed |
| F18 | `common::settle_counters<W>(world, actor, counter: i32) -> Option<i32>` | `None` when counter 0 still holds. Else: a counter that still holds gives the one below; that counter, unless it is 2, is set to `REFILLED_COUNTER`; the reaction's counter is returned | fixed |
| F19 | `common::show_hit<W>(world, actor, attacker: MarkerId, counter: i32)` | counter 2: `spawn_hit_sparks`, and `set_on_fire` for the fire egg's kind; counter 1: the sparks, and for the ice egg's kind `marker_short_position` and `freeze_actor` (both `HitWorld`); counter 0: nothing | fixed |
| F20 | `common::drop_reward<W>(world, actor, marker: MarkerId, reward: i32)` | `main_player`, `yaw_of`, `set_prop_filter`, `marker_radius(marker)`, `queue_reward_spawn(words: [u32; 5])` (`HitWorld`: the deferred push with the bouncing hook; the words [reward + 2, x, y + radius, z, yaw], the floats as their bits), `clear_prop_filter` | fixed |
| F21 | `common::play_hit_sound<W>(world, actor, sound: SoundScriptRef)` | `HitWorld::play_in_channel(category 1, pan mode by territory bit 0, the position, sound)` and `joy::rumble(actor, 1.0, 0.25)` (`HitWorld::rumble`) | fixed |
| F22 | `hit::knock_back<W>(world, actor, attacker: MarkerId, strength: i32)` (private) | C11 | (p) |
| F23 | `hit::react<W, S>(world, marker, attacker, counter: i32)` (private) | C2, C3 or C4 by the counter; nothing for another | (p) |
| F24 | `input_control::drive_idle`, `drive_stroll`, `drive_run`, `drive_attack`, `drive_alert`, `scaled_speed<W, S>(world: &W, actor, speed: i32) -> f32` | §6.2 | (p) |

## 6. The cut

### 6.1 `on_hit`

In this order (each step is the original's; the calls of the hit table
come first and all four are made before any test):

1. `hit_reward`, `hit_knock_back`, `hit_damage`, `hit_health_counter`;
   F16 (the handler ends when it is false).
2. F5 with the attacker's kind; nothing more for a damage of 0.
3. The loss (the damage itself under `PLAIN_LOSS`, else 100 over it),
   F17. A hit that leaves health, is not a plain loss and has a damage
   of 2 or more halves the knock back. "Beaten": counter 2 at 0.
   `NO_KNOCK_BACK` without "beaten" clears the knock back.
4. F22 when the knock back is not 0.
5. "Shows": not `NO_SHOW`, or beaten. Then F19.
6. In ATTACK with a marker of contact shape 1:
   `spawn_custom_hit_sparks`, `stomp_cancelled` set.
7. F18; with a reaction: counter 2, a reward and `drops_reward`: F20;
   then F23.
8. Shows: F21 with `WalkerHitData::hit_sound`.

O7: F17 to F21 hold stores and calls in the original's order at both
call sites (this handler and the flyer's); where the flyer's guards
differ (its sparks are behind "damage other than 0", its sound behind
"beaten"), the guard is at the call site, not in the helper.

### 6.2 `input_control::update`

`match`: IDLE → `drive_idle`; STROLL → `drive_stroll`; CHASE →
`drive_run`; ATTACK → `drive_attack`; FLINCH (inline: the `Cry` cue on
time, back to STROLL when the animation stopped; no step); DIE, DEAD,
BURNING → `alert` cleared; STUNNED → `hit::update_stunned`; ALERT →
`drive_alert`; `_ => {}`. Every `drive_*` but the last ends with
`step`. IDLE, STROLL and CHASE compare the kind's speed times the
part's scale with the target speed: `scaled_speed` is that product
(five uses); the comparisons differ in strictness and stay at their
sites.

## 7. Idioms

- F18 replaces a pointer that walks down the health bytes with an index.
- F6's "empty block" and copy tricks of the matching C have no meaning.
- C8's two `stunned` copies are one `bool`.
- F1 is a struct literal of five `Option<fn>`; no array.
- C13's territory test is `has_territory()` and the volume view
  (`territory_volume() != -1`).

## 8. Names

| Original | Name |
|---|---|
| hit type 0, 1, 2 | the **health counter** (4d's word); the reactions **touched**, **struck**, **shot** (4a group 3's slots) |
| flags 1, 2, 4 of the filter | the hit's **treatment** |
| actor 0x27D | the **stunning** marker kind (Q-5b1-7) |
| the dizzy state | **stunned**; its ring of particles |
| `sucoasterhit_entrypoint_2` | the **stomp** |
| "player" (`su/coaster/player.c`) | **input control**; a walker is **driven** |
| messages 1, 2 | the **activity messages** (the catalogue's `Message::POSSESSED`, `Message::RELEASED`; sender: Bottles' revenge (`ch/evilspirit.c`, wave 6, 6-3); names settled with 6-3 (P4-09)) |

## 9. For the specification and the adapter

- **State:** as `walker.md` §9, plus the other marker (an actor's with
  its kind, a player's with its slot, an egg's), `health`, `loop_sound`,
  the hit table's stub values.
- **C6's cases** must hit: each counter spent and not; the halving (a
  damage of 1 and 2, health left and not); `STUN` (plain loss, no show
  unless beaten); the knock back by each kind of attacker, with a
  velocity that has a ground direction and one that has none, and the
  player's speed on both sides of its bound; the reward with
  `drops_reward` true and false; ATTACK with contact shape 1 and 0.
- **Thresholds:** C8's timer at 0; C14's angle bound; C12's three speed
  comparisons (target speed exactly the scaled speed: IDLE takes `<=`,
  STROLL `<` in both directions, CHASE `<=`); C16's hold of exactly 1.
- **Stubs:** `hit_reward`, `hit_knock_back`, `hit_damage`,
  `hit_health_counter` drawn values; `hit_player_damage` (P2-116) as it is;
  `drops_reward`, `is_egg`, `has_animation_entry`,
  `refresh_territory_volume`, `set_respawn_state`: `"random_bool"`; the
  requests are callback stubs (replies -1, 0, 1).
- **Adapter derives:** the handlers' table (C1); the 0 of the three
  contact handlers; the 1 of C14; the script addresses from
  `WalkerHitData`.
- **Unit tests:** `filter_damage` over a table of inputs (pure);
  `settle_counters` for the six combinations of counter and health.

## 10. Considered and rejected

- **One `apply_hit` for walker and flyer** (the mapping's note): the two
  differ in the filter, the knock back, the guards of sparks and sound
  and the order around the reward; the shared steps are F16 to F21.
- **`enum HitTreatment`:** two values exist, but the handler tests the
  bits singly (O2's second form).
- **`health` access through a `HealthCounter` enum:** the counter comes
  from a stub as an integer and is decremented.
- **`Option<SourceId>` logic folded into the kit's `update_loop_sound`:**
  the original's sequence (make, set three values, restart) is not the
  kit's and the oracle logs each call.

## 11. Open questions

- **Q-5b1-13. C11's two bounce setters** get the same value in the
  decompilation (a heading as the bounce's speed). Planned as the C
  reads; the porter confirms from the assembly ([D, asm]) and reports.
  **Answered (provisional, 2026-12-22):** as planned; the porter reports.
- **Q-5b1-14. A handler without an other marker** (`None`): the
  original reads through the pointer. Planned: the port panics
  (`expect`), as 4a's plans do for a NULL read; the specification gives
  every case an other marker.
  **Answered (2026-11-16, W4 §E2):** the panic. No sender in the C reaches
  it: the only null path is `func_80109C20` (no C caller found), and on
  the console a read through a null marker faults (the game maps nothing
  at virtual address 0). The DEVIATIONS row names `func_80109C20` as the
  only null path.

## 12. Checks

- [x] All 15 functions read in full; each once in §5.
- [x] Stops: none (checked: the division of C6 is guarded; the
      conversions are `seconds_to_frames`' own and `walker::C9`'s);
      wraps C5, C6, C9; draws C2 (kit), C7, C11, C13.
- [x] Thresholds in §9. Tables: scripts by typed reference (O14).
- [x] O1, O2, O5, O6, O8 cited; no stop-point exception.
- [x] `on_hit` and `update` cut; the repeated block of the two handlers
      is F16 to F21 with O7 checked against both sites.
- [x] Declarations compile (scratch crate).
- [ ] Not checked: the assembly of C6 and C11; the dispatcher's use of a
      contact handler's result (4a group 3's C2); `surface_points`'
      argument order (C9); 4c's names of the two tests in F16.
