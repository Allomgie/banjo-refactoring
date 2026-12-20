# Unit plan 5a-2 U1: `interactables::switch` (the switch library) (from `ch/swit.c`)

> **Decision round 5a (2026-12-19, provisional):** the decisions in the
> section "Decision round 5a" at the end of this plan override its text
> where the two differ (`claude-workspace/wave5/coord/plancheck/DECISIONS_5A_DRAFT.md`).

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

> **Progress note (group 5a-2).** Cut into 8 units: U1 `switch.md` (this),
> U2 `switch_sets.md`, U3 `dino_switches.md`, U4 `superstash.md`, U5
> `mumbo_pad.md`, U6 `pads.md`, U7 `warps.md`, U8 `small_triggers.md`.
> Done: all 32 TU parts and `ch/jellycastle.c` read in full; callee table
> (330 callees) and the call sites of the shared entry points read; U1
> to U8 written with their declarations (U1 gained F22/F23 for 5-0 N-3;
> 0x32 is 4a group 3's `PLAYER_NOTICE`); `cargo check` clean (0 errors,
> 0 warnings, against the restored snapshot); the group report is the
> last section of this file. Group done.
> TUs read in full: swit.c, drawbridgeswites.c, perspexbox.c,
> perspexboxswit.c, castleshockpadswit.c, witchy/shockpadswitch.c,
> factory/flypad.c, factory/linkgrill.c, factory/crusher.c, dino/switches.c,
> fantasy/safe.c, fantasy/safeswitch.c, mumbo/pad.c, mumbo/padstatue.c,
> swampplatform.c, lifeforcespell.c, sunlightspell.c, shockjump.c,
> podiumbankaz.c, swappy.c, warppad.c (+ ch/warppad.h), silo.c,
> climbbase.c, signpost.c, footwear.c, deflect.c, crashmat.c, jellycastle.c,
> fantasy/bounce.c, bobpanel.c, waspstatue.c, electricfence.c (whole TU),
> area51gate.c (249 + 2 functions).
> Answers applied (2026-12-12): Q-5a2-1 to Q-5a2-10 (P2-14, P3-12,
> P1-16, P3-10, P1-03, P2-22, P2-15, P1-17, P2-31) and the entries that
> name this group's rows (P1-01, P1-02, P1-07, P2-16, P4-01); `cargo
> check` of `g5a2` after the changes: see `wave5/APPLY_A.md`. Open: none.

Decomp `dd255b2`, port snapshot `af49620`. Rust: `workers/p5/g5a2/src/switch.rs`.

## 1. Summary

`ch/swit.c` (21 functions, 450 lines) is the library of about 40 member
kinds (5-0 T6, F2; 41 TUs name it; this group's members are in U2 to U3,
5a-1's in its plans). A member keeps the library's four words in words 4
to 7 of its local block (`Switch`, embedded with `Embeds<Switch>`, R-embed);
words 0 to 3 stay the host's. Four switch shapes share the words:

- **flag switch** (`bind_flag`, `update`, `on_message`): a player of an
  allowed transformation stands on it (message `STOOD_ON_TALK` 0x91) and is
  walked onto it; or a press (0x32) holds it down for the hold time; then the
  flag is set, message 7 (`SWITCH_PRESSED`) goes to the actor itself (the
  member's message hook forwards it), and a released switch comes up again
  (8, `SWITCH_RELEASED`), clearing the flag (the press is 4a group 3's
  `PLAYER_NOTICE`);
- **pounded switch** (`bind_pounded`, `update_pounded`,
  `on_message_pounded`, `pound_handlers`): pressed by a touch attack or
  `STOOD_ON_TALK`; stays down;
- **timed switch** (`bind_timed`, `update_timed`, `toggle_handlers`):
  toggled by an attack or an egg, comes up after its timer;
- **released by a second flag** (`bind_flag_with_reset`,
  `update_released_by_flag`, `press_handlers`).

Planned 21 of 21; merged 0; split 0; deferred 0; dropped 0. Two items
without an original (F22, F23: 5-0 N-3's shared function) take U2's
merged helpers.

## 2. Contract

| Id | Original | Reads / writes | Calls | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `chswitch_entrypoint_0`, `_1`, `_2` | – | – | none | the three tables of five handler slots (touch, strike, shot, hit, accepts-hit): ep0 touch F4, shot F5, hit 4d's `apply_hit`; ep1 touch F7; ep2 touch F6 | – | – | the table addresses ↔ `HandlersRef` constants (Q-5-6 (a)) | – |
| C2 | `func_80800024` (touch of ep0) | r timer; w lifecycle bit 20 (toggled), timer, active | `of_marker`; 4c `PlayerWorld::main_player_attack_on(Some(own marker))` (`func_8008FCC8`) | none | attack kind 2 | – | any contact | contact = the touching marker | the second argument is not read |
| C3 | `func_808000B8` (shot of ep0) | as C2 | `of_marker` | none | – | – | any | as C2 | as C2 |
| C4 | `func_8080012C` (touch of ep2) | r state number; w presser (+0x28) | `main_player_attack_on(Some(own))`, the sound list 0, `play_animation(2)`, 4c `set_input_frozen_of(presser, true)` | none | attack kind 1, state 1 | – | contact: a player's marker | presser = the contact marker's actor slot (bits 15..5 of +0x1A) | – |
| C5 | `chswitch_entrypoint_3` | w flag (+0x34), target_yaw 0.75, active 0 | `progress_flag`, `align_to_floor` | none | – | – | the members' literal flags | – | the empty test on the actor |
| C6 | `chswitch_entrypoint_4` | r state, bit 20, target_yaw; w bit 20, target_yaw | `is_stopped`, `step_timer(target_yaw)`, `play_animation(3)`, `set_active`, `set_input_frozen_of(presser,false)`, `set_progress_flag`, `send_message(self, 7, 0)` | after the send (the member's hook) | state 2 | – | – | – | – |
| C7 | `func_808002B4` (touch of ep1) | w presser, active | 4c `PlayerWorld::main_player_touch_attack()` (`func_8008FCF4`), sound list 0, `play_animation(2)`, `set_collidable(false)`, `set_active`, `set_input_frozen_of` | none | touch attack 1 | – | as C4 | as C4 | K&R-style extra temporaries |
| C8 | `chswitch_entrypoint_5` | r state, flag; w presser, bit 20 | C17; as C7; F15's flag test | none | 0x29, 0x91, 0x95 | – | argument: a player slot (0x91) | – | – |
| C9 | `chswitch_entrypoint_6` | r/w state, bit 20, ids bits 8..0, target_pitch (word), target_yaw, timer | `is_stopped`, 4c `PartyWorld::slot_of_transformation` (`_plsu_entrypoint_1`), `step_timer`, `step_timer_or_expire`, sound list, `play_animation`, `set_active`, `set_input_frozen_of`, set/clear flag, `send_message(self, 7 / 8)` | after each send; the stores of bit 20 and `deactivates` come before | target_yaw 0.375, timer 0.15 | – | – | target_pitch's bits are the transformation (T26 `word_of`) | – |
| C10 | `chswitch_entrypoint_7` | w flag, target_yaw, presser mask (-1: all), target_pitch word 0, deactivates 0 | `progress_flag`, `play_animation(3 or 1)`, `align_to_floor` | none | 0.375 / 0 | – | members' literal flags; the dino switches' ROM rows (U3) | – | – |
| C11 | `chswitch_entrypoint_8` | w word 5 as the presser mask | – | none | – | – | literal masks (1, 2, 0x200, 0x400, 0x201, 0x601), a variant choice, U3's ROM rows: any mask | – | – |
| C12 | `chswitch_entrypoint_9` | w deactivates 1 | – | none | – | – | – | stored as the word 1 | – |
| C13 | `func_80800694` (0x95) | r flag, deactivates, ids bits 8..0; w active, bit 20, ids bits, target_pitch | 4c `PartyWorld::nearest_player` (`_plsu_entrypoint_0`), `transformation_of`, `play_animation(3)` | none | – | – | – | the nearest player's position is not used | the out position |
| C14 | `chswitch_entrypoint_10` | r state, presser mask, flag 0x9D4; w target_pitch, timer, target_yaw, ids bits 8..0 | C13, C17; `PartyWorld::floor_flags_of`, `has_transformation_in`, `main_player`, `PlayerWorld::is_present` (`func_800F6438`), `is_stable`, `standing_on`, `call_to_actor` (main: only the free function `state_machine::requests::call_to_actor`, no world method; plan check 5a-2 missing item), sound list, `play_animation(2)`, `set_active`, `set_input_frozen_of` | none | 0x29, 0x32, 0x91, 0x95; the floor bit 27 (hidden floor); slots 0..7 | – | argument: a player slot | – | – |
| C15 | `func_8080093C` (0x29) | r lifecycle bit 17, flag; w bit 20, ids bits | 4b `querier` (mode 1), `run_first_update`, `play_animation(3)`, `pose_vertices_now` | none | mode 1 | – | – | the querier's pair (4b F12, O6) | – |
| C16 | `chswitch_entrypoint_11` | r state, flag, word 5 as reset flag | set/clear flags, sound list, `play_animation`, `set_input_frozen_of`, `send_message(self, 7 / 8)` | after the sends | – | – | the one member (U-5a-1 arch grill switch) has a zeroed block | – | state 2 falls into state 1's return [D] |
| C17 | `chswitch_entrypoint_12` | w flag, word 5 as reset flag | `progress_flag`, `clear_progress_flag`, `play_animation`, `align_to_floor` | none | -1: no reset flag | – | no caller in the game | – | – |
| C18 | `chswitch_entrypoint_13` | r/w state, bit 20, timer, active | bt_core time `delta`, sound list, `play_animation`, `has_passed(0.5)`, `animation::playback::set_timer(0.5)` (`func_80101EE4`), `is_busy(main)`, flag set/clear, `send_message(self, 7 / 8)` | after the sends | 0.5 | – | – | – | – |
| C19 | `chswitch_entrypoint_14` | w flag, bit 20, active | `progress_flag`, `play_animation`, `animation::playback::set_timer(0.5)` | none | – | – | members' literal flags | – | – |

## 3. State

- **T1 `Switch`** (5-0 T6, owner here) [fixed]: the local block's words 4
  to 7. `presser: PlayerSlot` (+0x28), `word5: u32` (+0x2C, private: O3
  shared storage with the views `pressers() -> TransformationMask` (C10,
  C11, C14) and `reset_flag() -> GameFlag` (C16, C17)),
  `deactivates_when_pressed: bool` (+0x30; writers store only 0 and 1, the
  readers test for 0), `flag: GameFlag` (+0x34). `Default` is the zeroed
  block (the arch grill switch runs on it).
- **Actor fields the library uses (R-view, private views by meaning):**
  `target_pitch` (+0x50) holds the presser's transformation as bits
  (T26 `word_of`, Q-5-4): view `presser_transformation`; `target_yaw`
  (+0x54) the hold timer: view `hold_timer`; `timer` (+0x58, T25) the
  release timer of the flag switch and the cooldown of the toggles;
  lifecycle bit 20 (`LifecycleFlags::kind_latch`, PS-1's neutral accessor;
  main's `ambient_alternate` becomes the ambient kinds' private view; the
  behaviour and presentation words' own `kind_latch` is their bit 18;
  provisional, D-W5-8) view `pressed`; ids bits 8..0
  (P3-19 neutral accessor; not on main, `ActorIds` names only bits 31..21:
  plan check 5a-2 missing item) view `stood_on` (set by `STOOD_ON_TALK` from flag
  0x9D4 and by the activation, cleared at the end of every update);
  lifecycle bit 17 (`pending_delete`) read by C15.

## 4. Types

- **T2 `SwitchWorld`** [fixed]: the bundle (K3) of main's traits `ActorWorld +
  ProgressWorld + PlayerWorld + PartyWorld + StateMachineWorld +
  EngineWorld + SoundWorld + CollisionWorld` plus K0's block accessors
  (the scratch stand-ins `LocalsWorld`, `PlayerQueries`, `KitWorld`,
  `ContentCalls` do not exist on main; kit calls are free functions), blanket implementation. Not on main and added with K0c (K0 scope sheet): `SoundWorld::play_sound_list` (the sound list, `_gcaudiolist_entrypoint_0`; main has `bt_audio::sfx::sound_list::play` only), `CollisionWorld::querier` (C15; main has the free function `subsystems::collision::querier`), `FrameworkWorld::run_first_update` (C15; main has `manager::run_first_update`), the 4c method `call_to_actor` and the neutral accessor of ids bits 8..0.
- **T3** the presser mask's constant is this module's `ANY_PRESSER` (-1):
  main's `TransformationMask` has no `ALL` constant.
- Messages (P1-01, P1-03): 0x07 and 0x08 carry several meanings, so
  `SWITCH_PRESSED` (7) and `SWITCH_RELEASED` (8) are **module constants**
  `interactables::switch::messages::{SWITCH_PRESSED, SWITCH_RELEASED}`
  (every member imports them; 5a-1's doors have their own
  `door::messages::{OPEN, CLOSE}` for the same numbers); `Message::STOOD_ON_TALK` (0x91, one meaning; on main, plan check 5a-2: formerly PLAYER_ON); used: `PLAYER_NOTICE`
  (0x32, 4a group 3's name, Q-g3-21; the switch takes it as a press),
  `RESOURCES_ACQUIRED` (0x29), `ACTIVATED` (0x95).
- Flag constant: `GameFlag::SWITCHES_ACCEPT_PLAYERS` (0x9D4) [preferred; the
  decomp has no name; read only here].
- **T4 `LinkedSwitch`** (5-0 N-3, R-param) [preferred]: `flag: GameFlag`,
  `pressers: Option<TransformationMask>` (`set_pressers` when present),
  `deactivates_when_pressed: bool`, `target: ActorId`, `on_pressed:
  Message` (sent to `target` with argument 0 on `SWITCH_PRESSED`),
  `on_released: Option<Message>` (on `SWITCH_RELEASED`), `shot:
  Option<NodeShot>` (`CameraWorld::main_enter_pod_with_node_camera(own marker, none, shot, flags)`
  after the send), `library_on_press: bool` (P1-16: true for this unit's
  members; false for 5a-1's slab switch, 5d-4's HFP bridge switch and
  5d-1's trash compactor switch, whose press arm replies 1 without the
  library). Members name `const`s of their code's literals.

## 5. Functions

| Id | Original(s) | Rust item | Kind | Contract row | fixed/preferred |
|---|---|---|---|---|---|
| F1 | `chswitch_entrypoint_0` | `toggle_handlers<W: SwitchWorld>() -> MarkerHandlers<W>` | pub | C1 | fixed |
| F2 | `chswitch_entrypoint_1` | `pound_handlers<W>() -> MarkerHandlers<W>` | pub | C1 | fixed |
| F3 | `chswitch_entrypoint_2` | `press_handlers<W>() -> MarkerHandlers<W>` | pub | C1 | fixed |
| F4 | `func_80800024` | `toggle_on_attack(world, own: MarkerId, other: Option<MarkerId>) -> i32` | private hook | C2 | preferred |
| F5 | `func_808000B8` | `toggle_on_shot` (as F4) | private hook | C3 | preferred |
| F6 | `func_8080012C` | `press_on_contact` (as F4) | private hook | C4 | preferred |
| F7 | `func_808002B4` | `pound_on_contact` (as F4) | private hook | C7 | preferred |
| F8 | `chswitch_entrypoint_3` | `bind_pounded<W, S: Embeds<Switch> + Default>(world, actor, flag: GameFlag) -> bool` | pub | C5 | fixed |
| F9 | `chswitch_entrypoint_4` | `update_pounded<W, S>(world, actor)` | pub hook | C6 | fixed |
| F10 | `chswitch_entrypoint_5` | `on_message_pounded<W, S>(world, actor, message: Message, argument: i32) -> i32` | pub hook | C8 | fixed |
| F11 | `chswitch_entrypoint_6` | `update<W, S>(world, actor)` | pub hook (5-0 F2) | C9 | fixed |
| F12 | `chswitch_entrypoint_7` | `bind_flag<W, S>(world, actor, flag: GameFlag) -> bool` | pub (5-0 F2) | C10 | fixed |
| F13 | `chswitch_entrypoint_8` | `set_pressers<W, S>(world, actor, pressers: TransformationMask)` | pub (5-0 F2) | C11 | fixed |
| F14 | `chswitch_entrypoint_9` | `deactivate_when_pressed<W, S>(world, actor)` | pub (5-0 F2) | C12 | fixed |
| F15 | `func_80800694` | `on_activated<W, S>(world, actor)` | private | C13 | preferred |
| F16 | `chswitch_entrypoint_10` | `on_message<W, S>(world, actor, message, argument) -> i32` | pub hook (5-0 F2) | C14 | fixed |
| F17 | `func_8080093C` | `on_resources_acquired<W, S>(world, actor) -> i32` | private | C15 | preferred |
| F18 | `chswitch_entrypoint_11` | `update_released_by_flag<W, S>(world, actor)` | pub hook | C16 | fixed |
| F19 | `chswitch_entrypoint_12` | `bind_flag_with_reset<W, S>(world, actor, flag: GameFlag, reset_flag: Option<GameFlag>)` | pub | C17 | fixed |
| F20 | `chswitch_entrypoint_13` | `update_timed<W, S>(world, actor)` | pub hook | C18 | fixed |
| F21 | `chswitch_entrypoint_14` | `bind_timed<W, S>(world, actor, flag: GameFlag) -> bool` | pub | C19 | fixed |
| F22 | – (the members' bind helpers: U2's drawbridge, perspex and grill switches) | `bind_linked<W, S>(world, actor, link: &LinkedSwitch)` | pub (N-3) | C10, C11, C12 | preferred |
| F23 | – (the members' message hooks of the same statements) | `on_message_linked<W, S>(world, actor, message, argument, link: &LinkedSwitch) -> i32` | pub (N-3) | C14 | preferred |

The hooks are generic over the host state `S` (R-embed); a member without
own words names `update::<W, Switch>` directly (Q-5a1-7). The four handler
functions take the handler signature of 5b-1's `ContactHook<W>` (the
library's own marker, the other marker; `i32`, always 0: the C is `void`).
5a-1's working names (Q-5a1-6) are kept except none: `bind_timed`,
`update_timed`, `bind_pounded`, `update_pounded`, `on_message_pounded`,
`update_released_by_flag` stand as they were.

## 6. The cut

F22, F23 (N-3): `bind_linked` runs `bind_flag`, `set_pressers` (when
given), `deactivate_when_pressed`, in that order (the members' order);
`on_message_linked` sends `on_pressed` (7) or `on_released` (8) to the
target, starts the shot (7 only), then returns U1's `on_message` for every
message: the members' C returns nothing and leaves that result (U2 §9).
With `library_on_press` false (P1-16), the arm of `SWITCH_PRESSED` ends
after the shot and replies 1 without calling U1; every other message
still goes to U1's `on_message`. (5d-1's compactor switch's C leaves no
reply on that arm; the 1 is recorded in 5d-1's DEVIATIONS.)

One module `interactables::switch`, one file; the handlers' tables are
functions (Q-5-6 (a)), each with its `HandlersRef` constant in
`bt_game_content::handlers` (`SWITCH_TOGGLE`, `SWITCH_POUND`,
`SWITCH_PRESS`). F15 and F17 stay private (only F10, F16 call them).

## 7. Idioms

- **K5.** Each hook reads the part and the fields into locals, calls, writes
  back; after `send_message(self, 7/8)` (the member's hook runs and may
  delete or change the actor) nothing of the actor is read again except
  what C9 reads after its sends in the original (none: the sends are last
  in their arms but the end of F11 clears ids bits 8..0 after them: that
  store is re-looked-up by index, K5).
- **F11** (states): 2 stopped → animation 3; 3: the presser by its
  transformation; not pressed and a presser: the hold timer steps (C6's
  `step_timer`), at 0 the presser is freed, the flag set, bit 20 set, with
  `deactivates_when_pressed` the actor inactive, and message 7; else when
  nobody stands on it (ids bits clear, or no presser) the release timer
  steps (`step_timer_or_expire`): expired → sound, animation 4, bit 20
  clear, hold timer 0.375; standing on it resets the release timer to
  0.15; 4 stopped → inactive, animation 1, flag cleared, target_pitch word
  0, message 8. At the end the ids bits 8..0 are cleared.
- **F16** `STOOD_ON_TALK`: the floor's hidden bit, the 0x9D4 flag into ids bits
  8..0, the transformation into target_pitch; with state 1, an allowed
  transformation and flag 0x9D4 and the argument the main player: when no
  other present, stable player stands on this actor's marker (slots 0..7),
  `call_to_actor(arg, own marker, position)`. Returns 1. `PLAYER_NOTICE`: target
  transformation, timer 0.15, sound, hold 0.375, animation 2, active,
  presser frozen; 1.
- **F20** subtracts the frame delta from the timer itself (C18) rather than
  `step_timer`: kept (a different clamp; R-bodies).
- The sound list call `_gcaudiolist_entrypoint_0(0)` is
  `bt_audio::sfx::sound_list::play` (ported) through `SoundWorld`.

## 8. Names

N: `Switch`, `presser`, `pressers` (view), `reset_flag` (view),
`deactivates_when_pressed`, `flag`; views `pressed` (bit 20), `stood_on`
(ids bits 8..0), `hold_timer` (target_yaw), `presser_transformation`
(target_pitch). Entry points as F. Abbreviation: swit → switch.

## 9. For spec and adapter

- **Oracle trials**: a member with a zeroed block on `update_released_by_flag`
  (flag 0, reset flag 0); `bind_flag` then `STOOD_ON_TALK` from the main player
  then 0.375 s of updates (message 7 order: flag set before the send);
  `PRESS` with a transformation outside the mask; F20 across the 0.5 s mark.
- **Adapter**: block words 4..7 ↔ `Switch` (presser as the word, word 5 as
  stored, the bool as 0/1, the flag as its word); target_pitch's bits ↔
  `TransformationId` (T26).
- **Unit tests only**: the three tables' slots against the original's.

## 10. Considered and rejected

- Word 5 as two fields: the original stores one word that `set_pressers`
  and `bind_flag_with_reset` both write (O3).
- `presser_transformation` as an `f32`: the bits are an integer (Q-5-4).
- Merging F4 and F5 (they differ in the attack test only): two hooks of a
  table, kept (each is a slot value).

## 11. Open questions

- **Q-5a2-1 (dead entry points).** `chswitch_entrypoint_1` (and with it F7)
  and `chswitch_entrypoint_12` have no caller in the game. Options: (a) port
  them (a member could name them; 30 lines); (b) drop them. Recommendation
  (a), provisional.
  **Answered (2026-12-12, P2-14):** (a): F2, F7 and F19 are ported and
  tested against the compiled original.
- **Q-5a2-2 (against 5-0 §5.2, R-up).** 5-0's F2 row of
  `chswitch_entrypoint_8` leaves the parameter to the owner: it is
  `pressers: TransformationMask` (as 5a-1 assumed). No change to the row.
  **Settled (2026-12-12, P3-12):** no decision asked; F2's parameter
  confirms 5-0's row.

## 12. Checks

Read in full: swit.c; the 42 TUs that name the library (the call sites and
descriptors). L1: the bytes touched are all named (block words 4..7, the
five actor fields above). O3 (word 5), O1 (bit 20 as `bool` view), O4
(`reset_flag` `None` = -1 at F19's one test), O6 none, O7 none, O9 none,
O13 none. Compiled (`cargo check`).

## Group report (5a-2: switches, pads and warps)

**Status: done.** Eight unit plans in `claude-workspace/wave5/plans/5a-2/`,
declarations in `workers/p5/g5a2` (crate `plan_5a_2`); `cargo check`
clean (0 errors, 0 warnings) against the restored snapshot
`workers/p4a/port/crates` (af49620). 249 functions of the group plus the
jelly castle's 2 (5-0 N-6, Q-5-8 assumed): 251 planned. 10 open
questions, Q-5a2-1 to Q-5a2-10.

### Per unit

| Unit | Plan | Planned | Merged | Split | Deferred | Dropped | O6 / O7 exceptions | Questions | Compiled |
|---|---|---|---|---|---|---|---|---|---|
| U1 | `switch.md` | 21 (+2 NEW: F22 `bind_linked`, F23 `on_message_linked`, N-3) | 0 | 0 | 0 | 0 | none | Q-5a2-1, -2 | yes |
| U2 | `switch_sets.md` | 51 | 8 | 0 | 0 | 1 (the flight pad's empty first update) | O6: C1's undefined reply | Q-5a2-3, -4, -5, -6 | yes |
| U3 | `dino_switches.md` | 16 | 0 | 0 | 0 | 0 | O6: C6's result | (Q-5a2-4, -5) | yes |
| U4 | `superstash.md` | 9 | 0 | 0 | 0 | 0 | none (F2, F3 carry the mapping's `asm_review`) | (Q-5a2-5) | yes |
| U5 | `mumbo_pad.md` | 34 | 0 | 0 | 0 | 1 (the statue's empty first update) | O7 exception: `life_force::tint` returns `(IntRgb, bool)` (out-parameter) | Q-5a2-7, -8 | yes |
| U6 | `pads.md` | 26 | 2 | 0 | 0 | 0 | none | (Q-5a2-5) | yes |
| U7 | `warps.md` | 39 | 1 (the silo's copy of `hidden_map`) | 0 | 0 | 0 | none | Q-5a2-9 | yes |
| U8 | `small_triggers.md` | 53 + 2 (jelly castle) | 1 (the jelly castle's update, N-6) | 0 | 0 | 1 (signpost's empty cue handler) | none | Q-5a2-10 | yes |

One line per question (all answered 2026-12-12; the decision stands
under each question in its unit's §11: Q-5a2-1 P2-14, -2 P3-12, -3
P1-16, -4 P3-10, -5 P1-03, -6 P2-22, -7 P2-15, -8 P1-17, -9 P2-31, -10
P2-22):

- **Q-5a2-1** (U1): `chswitch_entrypoint_1` / F7 and `_12` have no caller; recommended: port them.
- **Q-5a2-2** (U1, against 5-0 F2): `set_pressers` takes `TransformationMask`; no change to the row.
- **Q-5a2-3** (U2, 5-0 N-3 against 5a-1's Q-5a1-6): 5a-1's N-3 members become one-line calls of `LinkedSwitch`; recommended (a).
- **Q-5a2-4** (U2, P2-168): descriptor word 15 is the flag word (a value), footwear's too; the spec does not call it.
- **Q-5a2-5** (U2): the working message names of U2 to U7 (the list in `switch_sets.md`), and 0x1F `PRE_DRAW` against 5a-5's `AMMO_HINT`.
- **Q-5a2-6** (U2): the drawbridge switches' names (`bridge_switch_a`, `_b`, `relay_switch`).
- **Q-5a2-7** (U5, P2-169): `spell_target(pad) -> i16` is the effect's sprite; keep the fixed name.
- **Q-5a2-8** (U5, L1 on stage F): neutral accessors for marker +0x28 bit 13, lifecycle bit 16, presentation bits 15..14, ids bits 31..21, activity bits 31..16.
- **Q-5a2-9** (U7): `hidden_map` is the same code as 4d L8 `chuffy::station_map`; recommended: one function in `world::transit`.
- **Q-5a2-10** (U8): footwear's five entries named by index; recommended: name them by the move of their row.

Not checked, per unit: the assembly checks each plan's §9 lists and the
oracle trials there (the spec author's work). U7: the silo's destination
rows are built by the adapter from the table's layout (§7), not checked
against the ROM (R-1.9).

### Per group

- **Shared types:** U1 `Switch` (embedded by `Embeds<Switch>` in every
  member), `LinkedSwitch`, `NodeShot`, `LinkedSwitchWorld`; U5
  `MumboPad` (5-0 T9) and `MumboPadWorld` (P2-169, blanket over
  `ContentWorld`); U7 `OptionCall`, `hidden_map`; U8 `FieldBox` (fence
  and gate). `Content.interactables` gains `dino_switches`, `superstash`,
  `mumbo_pad`, `warp_pad`, `warp_silo`, `footwear`, `climb_base` (K6;
  the coordinator merges them with 5a-1's fields).
- **Questions against the interface plan:** Q-5a2-2 (F2's parameter, no
  change), Q-5a2-3 (N-3), Q-5a2-4 (P2-168), Q-5a2-7 (P2-169), Q-5a2-8
  (L1 accessors); Q-5-8 assumed as recommended (the jelly castle moves to
  `interactables::crash_mat`).
- **The cut** (module: functions, C lines):

| Unit | Module | Functions | C lines |
|---|---|---|---|
| U1 | `interactables::switch` | 21 | 450 |
| U2 | `interactables::drawbridge_switches` | 11 | 146 |
| U2 | `interactables::perspex_box` | 5 | 121 |
| U2 | `interactables::shock_pad_switch` (N-4) | 6 | 186 |
| U2 | `interactables::flight_pad_switch` | 7 | 135 |
| U2 | `interactables::link_grills` | 8 | 150 |
| U2 | `interactables::wall_crusher` | 11 | 274 |
| U2 | `interactables::wall_crusher::switch` | 3 | 75 |
| U3 | `interactables::dino_switches` | 16 | 471 |
| U4 | `interactables::superstash` | 9 | 423 |
| U5 | `interactables::mumbo_pad` | 11 | 477 |
| U5 | `interactables::mumbo_pad::statue` | 3 | 72 |
| U5 | `interactables::mumbo_pad::spells::enlarge_platform` | 6 | 280 |
| U5 | `interactables::mumbo_pad::spells::life_force` | 6 | 161 |
| U5 | `interactables::mumbo_pad::spells::oxygenate` | 8 | 255 |
| U6 | `interactables::move_pads` | 7 | 150 |
| U6 | `interactables::split_up_pads` | 11 | 211 |
| U6 | `interactables::swappy` | 8 | 234 |
| U7 | `interactables::warp_pad` | 21 | 530 |
| U7 | `interactables::warp_silo` | 18 | 588 |
| U8 | `interactables::climb_base` | 6 | 155 |
| U8 | `interactables::signpost` | 7 | 143 |
| U8 | `interactables::footwear` | 12 | 364 |
| U8 | `interactables::deflector` | 3 | 52 |
| U8 | `interactables::crash_mat` (+ jelly castle, N-6) | 2 + 2 | 52 + 51 |
| U8 | `interactables::bounce` | 3 | 65 |
| U8 | `interactables::bob_panel` | 3 | 63 |
| U8 | `interactables::wasp_statue` | 8 | 252 |
| U8 | `interactables::electric_fence` | 4 of 6 (4d owns `_1`, `_2`) | 176 (whole TU) |
| U8 | `interactables::area51_gate` | 5 | 116 |

  Sum: 249 + 2 functions; 6,827 + 51 lines with the fence's whole TU
  (the brief's 6,778 counts the fence without 4d's two functions).

- **Documents read in full:** `planner_brief.md` (below its first
  `---`), `group_5a_2.md`, `group_b3_common.md`; stage F's record
  (`wave4/STAGE_F_RECORD.md`); the interface plan
  (`wave5/plans/INTERFACE.md`); `docs/ARCHITECTURE.md` (the families'
  patterns and the decision log), `docs/PORTING_GUIDE.md` §3, §6 to §8,
  `docs/VERIFICATION.md` §3, §4, `REVIEW_CRITERIA.md` §4, §5;
  `wave4/QUESTIONS_W4_W5.md`; 4a's `INTERFACE.md`; 5a-1's `door.md` and
  its scratch crate's stand-ins; 4d L8 `chuffy.md`; the mapping entries of
  every TU part (summary, evidence, rust_notes, open_questions,
  asm_review); all 32 TU parts of the group and `ch/jellycastle.c` in
  full, with `ch/warppad.h`; the call sites of the shared entry points
  (the switch library, `chshockjump_2`, `chswappy_0`, `chmumbopad_0`, the
  life force's 1 and 2).
- **Not done / to note:**
  - The dossiers were not opened separately (the mapping entries and the
    C were read instead); the RULES ids were taken as PORTING_GUIDE and
    ARCHITECTURE quote them, not looked up one by one; `types.toml` was
    not grepped (names were checked against the snapshot's crates and
    the wave-4/5 plans).
  - The crate first built against a `vendor/` copy of the snapshot (the
    snapshot's `bt-audio/src/engine/sndplayer.rs` was zero-filled then);
    it now builds against the restored snapshot. `workers/p5/g5a2/vendor`
    (about 4.5 MB) is unused and can be deleted by the coordinator.
  - The task message asked for `REPORT.md`; the tools refuse a separate
    report file (as the common part says), so the report is this section.

## Decision round 5a (2026-12-19, provisional)

Decided provisionally by the coordinator (the author's rule of 2026-12-19); rows in `claude-workspace/wave5/coord/plancheck/DECISIONS_5A_DRAFT.md`. Where this section and the text above differ, this section holds.

- **Order (D-W5-33).** Before this unit: K0c (it ports 7 of the 21 functions).
- **K0c's demand, changed (D-W5-9, D-W5-19).** The ids bits 8..0 accessor `ActorIds::kind_value` comes with PS-1 and the sound list `SoundWorld::play_sound_list` with PS-2; K0c keeps `CollisionWorld::querier`, `FrameworkWorld::run_first_update`, `call_to_actor`, `SWITCHES_ACCEPT_PLAYERS`, `switch::messages`, `LinkedSwitch`.
- **0x91 (D-W5-5, D-W5-11).** `STOOD_ON_TALK` stays; PS-1 corrects its doc to the sender's behaviour (sent every frame to the actor a stable player stands on; argument the slot).
- **Flag names (D-W5-8, D-W5-9).** PS-1 (a pre-step before the group units) adds the neutral accessors by storage: lifecycle bit 20 `LifecycleFlags::kind_latch`, bit 19 `kind_latch_2` (main's `ambient_alternate` and `loop_volume_raised` become the effects kinds' private views), bit 24 `lifecycle_bit_24`, bits 28..27 the setter `set_controller`; ids bits 8..0 `ActorIds::kind_value` (no longer K0c's); presentation bits 23..20 `PresentationFlags::kind_index`, bit 2 `presentation_bit_2`; behaviour bit 29 `BehaviourFlags::kind_behaviour_bit_29`; the marker word +0x28 bits 12 and 13 `marker_bit_12`, `marker_bit_13`; the marker +0x18 bits 20..17 `contact_kind` (each with its setter). Where this plan calls one of them "not on main", "missing", "W-3" or "K0c adds it", PS-1 holds; each kind wraps the accessor in its private view by meaning. Bits main names after a framework decider keep main's name (territory 17 `cutscene_only`, behaviour 30 `talk_latched`, lifecycle 16 `visible`); the kind's view wraps them.
- **Message 0x0B (D-W5-10).** `Message::SHOT_END`, added by PS-1 (with `pod.rs`'s literal and `heal.rs`'s local `CANCEL` pointed at it). Where this plan says it is not in the catalogue, PS-1 holds.
- **Shared up-calls (D-W5-19).** PS-2 adds to the owner traits, with the stubs of every implementor: `SoundWorld::{set_default_sound, set_default_volume, set_default_pitch, play_sound_list, play_sound_with_pitch_and_volume, play_packed_sound, play_packed_positional_sound, play_sound_script, play_positional_sound_muffled, play_positional_sound_muffled_underwater, set_source_position, set_source_audible_range, stop_source}`, `ModelRenderWorld::{set_extra_scale, set_fade_color}`, `ViewWorld::{current_view_rotation, current_view_sees_sphere}`, `SessionWorld::unlock_frontend_entry`, and 5d-1's `tannoy::announce` with `TannoyWorld` (D-W5-20). Where this plan calls one of them missing, plans an R-up for it in this unit, or names it as if it were on main, PS-2 holds and this unit uses PS-2's name.
