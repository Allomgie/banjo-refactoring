# Plan: `actors::enemies::{flower_baddie, flower_baddie::plant_baddies, seaweed_baddy}` (from `ch/flowerbaddie.c`, `ch/seaweedbaddy.c`; decomp `dd255b2`)

> **Erratum (2026-12-19, wave-6 answers):** Bottles' revenge (6-3) is the only sender of messages 1, 2 and 0x97, so they are global `Message` constants (P1-01, Q-63-1, Q-63-3): `LEFT_BEHIND` → `Message::RELEASED` (2); `OFFSET_QUERY` → `Message::ATTACH_POINT` (0x97). The provisional module constants are not declared; the first porter who needs one adds it to 4a's `impl Message` under the global name.

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

> **Plan check 5b-2 (2026-12-22):** aligned to main as checked out in worker w7 (the names below are main's) and to 5b-1's checked API; the changes (old → new), the items main lacks (M1…) and the open points (PC-5b2-…) are in `claude-workspace/wave5/coord/plancheck/PC_5b-2.md`.

Read `minjo.md` §0 first (the group's pattern, flag views, messages).

## 1. Summary

Two plants that wait in the ground, come up when the player is the
nearest chaser's target inside a cylinder around them, chase along their
route and go back down when the player escapes.

- The **flower baddie** rises, chases and sinks. Its "up" latch selects
  its model parts. It recoils when struck and bursts into model parts
  (exploder, three particle bursts) when beaten.
- The **seaweed baddy** spins while it is out (a turn speed that eases
  to a target per state, with a swish sound past two angles). It moves
  on its own heading, not its yaw. At spawn it may swap places with
  another seaweed. Its second descriptor is a **still seaweed** that
  only keeps players out of its cylinder.

The two TUs are **copies that differ** (5-0 §6). The "notices the
player" test and the "loses the player" test are the same statements in
both. Each becomes one function in the common module
`enemies::flower_baddie::plant_baddies` (below the mapped kind `flower_baddie`: the standing placement rule of
2026-12-19; Q-5b2-7, D-W5-69: P2-34's mapping fragment points the two seaweed functions there) with both aliases.

## 2. Contract (ids C…)

No stop, no wrap, no draw unless said. `f:` rows are the flower's, `s:`
the seaweed's, `p:` shared. "Up" is the flower's private view over
`kind_latch` (T4).

| Id | Original; callers | Reads / writes | Calls, in order | Stops, draws | Domain; adapter |
|---|---|---|---|---|---|
| C1 | `chflowerbaddie_entrypoint_0`, `chseaweedbaddy_entrypoint_0`, `chseaweedbaddy_entrypoint_1` | – | – | – | the descriptors (§6.1) |
| C2 | f `func_8080000C`; first update | data, speed, up | `SteerResult::reset()` (main's form takes no position); speed := the rise speed; up cleared (the byte write clears bit 20 only) | – | – |
| C3 | f `func_8080005C`; update | all | §6.2 | as C9's | all 64 states |
| C4 | f `func_80800380`; message | §6.3 | §6.3 | – | the bone list is built in the code: a constant slice (T5) |
| C5 | f `func_80800610`; draw | up | part selectors 3, 4 by up; 5, 6 fixed; `set_standard_draw` | – | [D] no return value from an `s32` function |
| C6 | f `func_808006A0`; C4 (`EXPLODED`) | up | `model_centre`; three emitters (one, two, four particles), each with the common burst script and its own, at the actor's scale; emit; up cleared | – | – |
| C7 | p `func_808007F0_chflowerbaddie`, `func_8080082C_chseaweedbaddy` | `timer`, driven | `timer` > 0: false; driven: true; `in_cycle`: false; not a turn frame: false; the player not noticeable in the cylinder (radius, height, offset): false; not `player_in_territory_between`: false; else `nearest_chaser() == own marker` | – | identical bodies (compared statement by statement) |
| C8 | p `func_808008D4_chflowerbaddie`, `func_80800910_chseaweedbaddy` | driven | driven: false; not a turn frame: false; not in the cylinder: true; not in territory: true; else `nearest_chaser() != own marker` | – | identical bodies |
| C9 | f `func_80800980`; C3 | `loop_sound` | `first_passed`: none → `new_one_shot` at the position, the sound script; play | – | [D] the callers pass a sound the function does not read: it always plays `FlowerBaddieData::rise_loop` |
| C10 | f `func_808009F0`; C3 | target yaw, `Motion`, data | driven: the stick (`stick_strength_or_yaw`, both options), `turn_yaw_by(dt × turn rate)`, `move_actor_scaled(DRIVEN_STEPS, strength × speed)`; else on a turn frame target yaw := `yaw_towards(anchor)`, `steer` (the steer distance, `STEER_OPTIONS`), the block copy; `turn_yaw_by`; `move_actor_scaled(CHASE_STEPS, speed)`. Then C8 → `stop_loop_sound`, `play_animation(SINK)`, false; else true | – | the block copy is written and never read in the flower (kept: state) |
| C11 | s `func_80800018`; update | all | §6.2 | – | all 64 states. **[D] asm-only in the mapping:** the decomp's `RF(3)` is a register it does not set; planned as the heading of block 1 (Q-5b2-8) |
| C12 | s `func_8080043C`; the still seaweed's update | – | `keep_out_of_cylinder(position, scale × the height factor, scale × the second factor, 0, the mask)` in 4d's parameter order | – | the mask is `KeepOutMask` |
| C13 | s `func_80800498`; first update | block 1, scale, spin | a draw of the swap chance → C20; `kit::util::assign_territory_here`; `record_home`; `SteerResult::reset`; block copy cleared; home := position; `set_scale(scale × the size factor)`; spin 0; `set_timer(next_unit)` (the animation's phase; `Rng::next_unit`) | **Draw:** one, C20's, one | – |
| C14 | s `func_80800554`; message | §6.3 | §6.3 | – | – |
| C15 | s `func_8080065C`; the still seaweed's first update | scale | `set_scale(scale × the size factor)`, `set_timer(next_unit)` | **Draw:** one | – |
| C16 | s `func_808006A8`; draw (both kinds) | – | part selectors 1 to 5 fixed; `set_standard_draw` | – | [D] as C5 |
| C17 | s `func_80800710`; C11, C14, C18 | block 1, anchor, `timer` | HIDDEN: `reset_activity_radius(false)`; EMERGE: `(true)`; CHASE: the player's position into the anchor, heading := `yaw_to_player`; RETURN: anchor := home, `timer` := the pause; RETRACT: `timer` := the pause; then `play_animation(state)` (**after** the state's work, unlike the other kinds) | – | [D] the sense call gets a second argument it does not read |
| C18 | s `func_808007E4`; C14 (`STRUCK`) | `suspended`, state | not suspended and not STRUCK → C17(STRUCK) | – | [D] the decomp types the actor as another kind's struct; the bits are presentation 2 and the state |
| C19 | s `func_808009BC`; C13 | positions, yaws, variants | `actors_of_id_within(own id, up to 8, the swap distance)`; drop those more than the height limit above or below (swap-remove); none: nothing; else one `next_int_in(0, n)`: swap position, yaw and `placement_value` with it; `sync_marker_rotation(other)` | **Draw:** one | the list can hold the seaweed itself (a swap with itself changes nothing); the variant is swapped through an `f32` temporary (exact for nine bits) |
| C20 | s `func_80800BCC`; C14 (`EXPLODED`) | the exploder | the exploder (the message's pointer); sections 1 to 5; `keep_exploder_bones` (the ROM list); speed range; max bounces; `model_centre`; particles there (four, at the scale); `play_one_shot`; `set_respawn_state(3)` else `mark_for_deletion` | – | [D] the speed range and the particle scale pass as float bits through integer parameters |
| C21 | s `func_80800CE0`; C11 | spin | one of the two swish angles crossed between the old and new yaw (both wrapped) and spin above the swish threshold → `SoundWorld::set_default_pitch(remap(spin, …))` (`func_800C4B64`, D-W5-19), `play_one_shot` (swish) | – | the angles: `SeaweedBaddyData::swish_angles` |

Exceptions: none of O6, O7, O9 (no conversion stored in place; the yaw
wrap is `bt_core`'s).

## 3. State

| Original | Class | Becomes |
|---|---|---|
| flower data block 0 (0x10) | game state | `FlowerBaddie { steer, steer_block }` |
| seaweed data block 1 (0x20; block 0 empty) | game state | `SeaweedBaddy { home: Vec3, heading: f32, steer_block, steer }` |
| actor +0x50 (seaweed) | game state | the spin: an O3 view `spin` over the actor's `target_pitch` |
| lifecycle bit 20 (flower) | game state | the private view `up` over `kind_latch` |
| `D_80800C14`, `D_80800EB4`, `D_80800EFC`, the animation and respawn tables | initialised data | the descriptors' data |
| flower sounds and scripts (`D_80800C5C`, `D_80800C80`, `D_80800C94`, `D_80800CC0`, `D_80800D28`, `D_80800CCC`, `D_80800CF0`, `D_80800D04`, `D_80800D18`), curves `D_80800C68`, `D_80800CA8`, ice `D_80800BCC` | initialised data | `FlowerBaddieData::{rise_sound, rise_loop_requested, chase_loop_requested, shot_sound, rise_loop, burst_common, burst_small, burst_medium, burst_large, rise_curve, chase_curve, ice_chunks: IceChunksRef}` |
| seaweed `D_80800F44`, `D_80800F50`, `D_80800F5C`, `D_80800F90`, `D_80800F9C`, `D_80800FAC`, `D_80800FB4` | initialised data | `SeaweedBaddyData::{emerge_sound, recover_sound, burst_particle, burst_sound, kept_bones, swish_angles, swish_sound}` |

## 4. Types

Declarations: `workers/p5/g5b2/src/plants.rs` (compiled).

- **T1 `FlowerBaddie`** (0x10): `steer: SteerResult`, `steer_block:
  SteerBlock`.
- **T2 `SeaweedBaddy`** (0x20): `home: Vec3` (+0), `heading: f32` (+0xC),
  `steer_block: SteerBlock` (+0x10), `steer: SteerResult` (+0x14).
- **T3 states.** `flower_baddie::state::{HIDDEN 1, RISE 2, CHASE 3, SINK
  4, STRUCK 5}`; `seaweed_baddy::state::{HIDDEN 1, EMERGE 2, CHASE 3,
  STRUCK 4, RECOVER 5, RETURN 6, RETRACT 7}`.
- **T4 private views:** flower `up()`/`set_up(bool)` over `kind_latch`;
  seaweed `spin()`/`set_spin(f32)` over `target_pitch`.
- **T5 data and constants.** `FlowerBaddieData`, `SeaweedBaddyData` (§3).
  Flower: `KEPT_BONES: &[i16]` (the code's list: a range and two more, ended
  by −1), `RISE_SPEED`, `TURN_RATE`, `STEER_DISTANCE`, `STEER_OPTIONS`,
  `CHASE_STEPS`, `DRIVEN_STEPS`, the latch times, the sound times.
  Seaweed: `SPIN_FAST`, `SPIN_SLOW`, `SPIN_ACCELERATION`, `MOVE_SPEED`,
  `HEADING_TURN`, `STEER_DISTANCE`, `STEER_OPTIONS`, `CHASE_STEPS`,
  `DRIVEN_STEPS`, `HOME_REACH_SQUARED`, `PAUSE`, `SWAP_CHANCE`,
  `SWAP_DISTANCE`, `SWAP_HEIGHT`, `SIZE_FACTOR`, the swish numbers.
  `flower_baddie::plant_baddies::{SIGHT_RADIUS, SIGHT_HEIGHT, SIGHT_OFFSET,
  TERRITORY_HIGH, TERRITORY_LOW}`.

## 5. Functions (ids F…)

`<W>` is `FlowerBaddieWorld`, `SeaweedBaddyWorld`, `PlantBaddiesWorld`
(K3; the seaweed's adds 4d's `keep_out_of_cylinder`). Hooks and helpers
are private; F7 and F8 are `pub(crate)`. Fixed unless (p).

| Id | Original | Rust item | Kind | Row |
|---|---|---|---|---|
| F1 | `chflowerbaddie_entrypoint_0` | `flower_baddie::info` (and `entry`) | ported | C1 |
| F2 | `func_8080000C_chflowerbaddie` | `flower_baddie::first_update` | ported | C2 |
| F3 | `func_8080005C_chflowerbaddie` | `flower_baddie::update` | ported | C3 |
| F4 | `func_80800380_chflowerbaddie` | `flower_baddie::on_message` | ported | C4 |
| F5 | `func_80800610_chflowerbaddie` | `flower_baddie::draw` | ported | C5 |
| F6 | `func_808006A0_chflowerbaddie` | `flower_baddie::emit_burst` | ported | C6 |
| F7 | `func_808007F0_chflowerbaddie`, `func_8080082C_chseaweedbaddy` | `flower_baddie::plant_baddies::notices_player<W>(world, actor) -> bool` | merged (two aliases) | C7 |
| F8 | `func_808008D4_chflowerbaddie`, `func_80800910_chseaweedbaddy` | `flower_baddie::plant_baddies::loses_player<W>(world, actor) -> bool` | merged (two aliases) | C8 |
| F9 | `func_80800980_chflowerbaddie` | `flower_baddie::play_rise_loop` (no sound parameter: [D] C9) | ported | C9 |
| F10 | `func_808009F0_chflowerbaddie` | `flower_baddie::chase_step<W>(world, actor, speed: f32) -> bool` | ported | C10 |
| F11 | `chseaweedbaddy_entrypoint_0` | `seaweed_baddy::info` (and `entry`) | ported | C1 |
| F12 | `chseaweedbaddy_entrypoint_1` | `seaweed_baddy::still_info` (and `still_entry`) | ported | C1 |
| F13 | `func_80800018_chseaweedbaddy` | `seaweed_baddy::update` | ported (from the assembly where [D]) | C11 |
| F14 | `func_8080043C_chseaweedbaddy` | `seaweed_baddy::still_update` | ported | C12 |
| F15 | `func_80800498_chseaweedbaddy` | `seaweed_baddy::first_update` | ported | C13 |
| F16 | `func_80800554_chseaweedbaddy` | `seaweed_baddy::on_message` | ported | C14 |
| F17 | `func_8080065C_chseaweedbaddy` | `seaweed_baddy::still_first_update` | ported | C15 |
| F18 | `func_808006A8_chseaweedbaddy` | `seaweed_baddy::draw` | ported | C16 |
| F19 | `func_80800710_chseaweedbaddy` | `seaweed_baddy::enter_state` | ported | C17 |
| F20 | `func_808007E4_chseaweedbaddy` | `seaweed_baddy::on_struck` | ported | C18 |
| F21 | `func_808009BC_chseaweedbaddy` | `seaweed_baddy::swap_with_neighbour` | ported | C19 |
| F22 | `func_80800BCC_chseaweedbaddy` | `seaweed_baddy::shatter` | ported | C20 |
| F23 | `func_80800CE0_chseaweedbaddy` | `seaweed_baddy::swish<W>(world, actor, old_yaw: f32)` | ported | C21 |
| F24 | – | `seaweed_baddy::steer_to_anchor` (the steer block of CHASE and RETURN) | helper (cut) | C11 |

25 originals: 21 ported, 4 merged into two items (F7, F8); one helper
(F24) cut from F13.

## 6. The cut

### 6.1 The descriptors

| Kind | update | alt. | draw | remove | handlers | first update | message | data |
|---|---|---|---|---|---|---|---|---|
| flower | F3 | std | F5 | – | std | F2 | F4 | block 0 `FlowerBaddie` |
| seaweed | F13 | std | F18 | – | std | F15 | F16 | block 1 `SeaweedBaddy` |
| still seaweed | F14 | std | F18 | – | – | F17 | – | – |

The standard spawn; the flower and the seaweed name a respawn table.

### 6.2 The updates

**Flower** (F3). Nothing while suspended. The player's position into
the anchor; step `timer`.

- HIDDEN: F7 → `play_animation(RISE)`.
- RISE: up := the animation past the up time; F9; `play_one_shot_at`
  (rise sound). Past half the animation: F10 at the rise curve's speed,
  and on false **the frame ends**. Before that: the target yaw from the
  stick (driven) or the anchor, `turn_yaw_by`. Stopped →
  `play_animation(CHASE)`.
- CHASE: F9; the timer run out → F10 at the chase curve's speed.
- SINK: `play_one_shot_at` (rise sound, the sink time); up := the
  animation not past the down time; stopped → HIDDEN.
- STRUCK: stopped → F7 ? (up ? CHASE : RISE) : (up ? SINK : HIDDEN).

**Seaweed** (F13). Nothing while suspended. Step `timer`; the target spin
is 0 unless a state sets it.

- HIDDEN: F7 → F19(EMERGE).
- EMERGE (fast spin): `play_one_shot_at` (emerge sound); stopped →
  F19(CHASE).
- CHASE (fast spin): the player's position into the anchor. Driven:
  heading := the stick's yaw (`stick_strength_or_yaw`, both options),
  the velocity from the heading at strength × the move speed,
  `move_actor(DRIVEN_STEPS)`. Not driven: F24. Then F8 → F19(RETURN).
- STRUCK: stopped → F19(RECOVER).
- RECOVER: `play_one_shot_at` (recover sound); stopped → F19(RETURN).
- RETURN (slow spin): F24; the anchor (home) within the home reach →
  F19(RETRACT); else F7 → F19(CHASE).
- RETRACT: stopped → F19(HIDDEN).

After the `match`: the old yaw; spin approached to the target at the
spin acceleration × dt; yaw := wrap(yaw + spin × dt); F23(old yaw).

**F24:** on a turn frame the target yaw := `yaw_towards(anchor)`,
`steer(heading, target, …)`, the block copy; every frame the heading
eased to the target yaw (`bt_core::math::angle::turn_towards_damped`, `func_800F1FF0`, with
the rate × dt); the velocity from the
heading at the move speed; `move_actor(CHASE_STEPS)`. The heading is
block 1's field (Q-5b2-8). The seaweed never calls `turn_after_step`:
the block copy is written only.

### 6.3 The message hooks

| Message | Flower (F4) | Seaweed (F16) |
|---|---|---|
| `TOUCHED` | `timer` := the pause | – (0) |
| `STRUCK` | not STRUCK and not suspended: `stop_loop_sound`, `play_animation(STRUCK)`, `timer` := the pause | F20 |
| `SHOT` | `explode_at(the argument's position, 4)`; `stop_loop_sound`; `play_one_shot` (shot sound) | `explode(actor, Some(position), 4)` |
| `EXPLODED` | the exploder (the message's pointer): sections, `keep_exploder_bones(KEPT_BONES)`, speed, gravity, spin ranges; F6; `set_respawn_state(3)` else `mark_for_deletion` | F22 |
| `ACTIVATED` | `acquire_route` | `acquire_route` |
| `ICE_CHUNKS` | `set_pointer(Some(ReplyRef::IceChunks(FlowerBaddieData::ice_chunks)))`; reply its count | – (0) |
| `ATTACH_POINT` (0x97, global, 6-3's name; not in main's catalogue yet: added by the first integrated unit of 5b-2 or 5b-3, D-W5-70) | `set_vector` (straight up by the offset height) | – (0) |
| `RESPAWN_STATE` | – (0) | argument 0 → F19(HIDDEN); reply 1 |
| `RELEASED` (0x02; sender: Bottles' revenge, §0.4 of `minjo.md`) | not refreshed → `set_respawn_state(1)` (result unread), up cleared | not refreshed → `set_respawn_state(1)` else `start_fade_out_and_delete`; refreshed → F19(RETURN) |

## 7. Idioms

- The flower's message argument for `SHOT` is the other actor (the C
  reads the first entry of an actor list: D4, Q-5b2-5).
- The seaweed's state number is read through the decomp's own 6-bit view
  of +0x72; it is the territory word's state field (5-0).
- The heading of the seaweed is game state (block 1), not a local.

## 8. Names

| Original | Name |
|---|---|
| `unk64_20` (flower) | **up** (out of the ground; selects the parts) |
| actor +0x50 (seaweed) | **spin** |
| block 1 +0xC | **heading** (where it moves; the yaw spins) |
| the second seaweed descriptor | **still seaweed** (no handlers, no message hook, no data) |
| `PlantActorFlags::joy_control`, `flag_64_29`, `WeedC::f` | `player_driven` |
| `FlowerDisabled241::disabled`, `WeedB::b2` | `suspended` (private view over `presentation_bit_2`) |

## 9. For the specification and the adapter

- **State:** data blocks; `Motion`; `timer`; `loop_sound`; the spin; up;
  presentation 2.
- **Cases:** every state driven and not; F10 false in RISE (the frame
  ends before the stopped test); the swap with none, one and the seaweed
  itself; the swish at both angles and at the wrap; `RESPAWN_STATE` with
  0 and not 0.
- **Draws:** C13 (three), C15, C19.
- **Assembly:** F13 is ported from `func_80800018`'s assembly where the
  decomp has `RF(3)` (Q-5b2-8).

## 10. Considered and rejected

- **One module for both plants:** the states, the move (velocity and
  heading against a yaw step), the spin and the exploders differ; 5-0's
  rule for copies that differ. Only F7 and F8 are word for word the same.
- **The still seaweed as a module of its own:** it shares the draw and
  the kind's data; it is a second kind of the same module (5-0 K2).

## 11. Open questions

- **Q-5b2-7. The new mapping target `enemies::plant_baddies`** for F7
  and F8 (like Q-5b1-10): the mapping gives each function to its TU's
  module.
  **Answered (2026-12-12, P2-34):** accepted: F7 and F8 move to
  `enemies::plant_baddies` in the mapping, in the coordinator's one
  fragment at the porting (P4-05).
  **Answered (provisional, D-W5-69, 2026-12-22):** the shared pair stays at
  `enemies::flower_baddie::plant_baddies` (the standing placement rule), and P2-34's one mapping fragment
  points the two seaweed functions there (PC-5b2-1 of the plan check; the author confirms the fragment against
  D-W5-58).
- **Q-5b2-8. The seaweed's heading register.** The decomp's `RF(3)` in
  `func_80800018` is read before it is set. Planned as block 1's heading
  (+0xC, set by CHASE's entry). The porter confirms it against the
  assembly; if the register is something else, F24 follows the assembly.
  **Answered (2026-12-12, P2-10):** as planned [D]: the porter reads the
  assembly in `oracle_build/us` and ports what it shows.

- **PC-5b2-2 (plan check 5b-2). Who adds `Message::ATTACH_POINT` (0x97).** Main's catalogue
  lacks it; the erratum of 2026-12-19 names it global; 5b-3's users need it too.
  **Answered (provisional, D-W5-70, 2026-12-22):** the first integrated unit of 5b-2 or 5b-3 adds it
  (numeric order in the catalogue); the others import it. If this unit is the first, it adds the constant.

## 12. Checks

- [x] All 25 functions read in full; each once in §5.
- [x] Draws C13, C15, C19; no stops; the rest "none".
- [x] F7 and F8 compared statement by statement (identical); the two
      draws differ (not merged).
- [x] No function over 80 lines needs more than §6.2's cut (F13: 96
      lines with F24 cut out).
- [x] Declarations compile (scratch crate).
- [ ] Not checked: F13 against the assembly (Q-5b2-8); C9's unread
      parameter, C5 and C16's missing return values.
