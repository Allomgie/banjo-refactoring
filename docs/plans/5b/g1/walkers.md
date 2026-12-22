# Plan: `actors::enemies::{bigfoot, pirate, warrior, goblin, fairground_worker, tdl_dinosaur}` (from `ch/bigfoot.c`, `ch/lagoon/pirate.c`, `ch/warriorbaddy.c`, `ch/factory/goblin.c`, `ch/fair/groundworker.c`, `ch/dino/coaster.c`; decomp `dd255b2`)

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

> **Plan check 5b-1 (2026-12-22):** the callees, messages, flag accessors and module paths are aligned with main (`main` at `3c78a01`); the record of every change, the items main lacks (M1–M7) and the open questions is `claude-workspace/wave5/coord/plancheck/PC_5b-1.md`. By the standing placement rule (author, 2026-12-19: shared code goes below a mapped kind, never into an unmapped module) `ai::common` is `ai::walker::common` and `enemies::burrowing` is `enemies::hillbilly::burrowing`; The author's provisional answers of 2026-12-22 (D-W5-55 to D-W5-61) are applied: one file per kind as the mapping has them, `HandlersRef` places 9 to 13, `impl KindState for Motion` and `BehaviourFlags::burning` in the core.

Read `walker.md` §0 first (the pattern, the flag views, the demand, the
questions), and its §5 for the library's functions.

## 1. Summary

Six member kinds of the walker (nine descriptors: the fairground worker
has four). Bigfoot, the pirate and the warrior are a first update that
starts the walker and sets a scale; each has a file of its own,
`actors::enemies::{bigfoot, pirate, warrior}`, as the mapping has them
(D-W5-58; 5-0's N-8 had one shared file). The goblin and the
fairground worker add a ring of particles on the stomp message, the
worker also a blob shadow. The Terrydactyland dinosaur adds two states
around a dialog, a lunge in its attack, the tilt to the ground's slope,
and the T-Rex roar it teaches.

Shape: each kind is an entry, a descriptor function and one private
function per hook of its own (5-0 K2); none has state of its own (the
host state is `Walker`), so the library's hooks stand in the descriptors
as `walker::update::<W, Walker>`. The three rings (with the ground
minion's of `flyers_minions.md`) are one parameterised helper,
`ai::walker::common::emit_ground_ring` (R-param).

## 2. Contract (ids C…)

No stop, no wrap, no draw unless said. `S` is `Walker` everywhere.

| Id | Original; callers | Reads / writes | Calls, in order | Stops, draws | Domain; adapter |
|---|---|---|---|---|---|
| C1 | `chbigfoot_entrypoint_0`, `chlagoonpirate_entrypoint_0`, `chwarriorbaddy_entrypoint_0`, `chfactorygoblin_entrypoint_0`, `chfairgroundworker_entrypoint_0`, `chfairgroundworker_entrypoint_1`, `chfairgroundworker_entrypoint_2`, `chfairgroundworker_entrypoint_3`, `chdinocoaster_entrypoint_0`; the registry | – | – | – | the descriptor's hooks (§6.1); a unit test per kind compares the slots (5-0 §9) |
| C2 | `func_8080000C_chbigfoot`; first update | – | `walker::start` | `walker::C1`'s | – |
| C3 | `func_8080000C_chlagoonpirate` | scale, collision scale | `walker::start`, `Actor::set_scale(scale × the pirate's factor)`, `set_collision_scale` | as C2; **stop** in `set_collision_scale`'s conversion is not reachable with the literal | – |
| C4 | `func_8080000C_chwarriorbaddy` | as C3; `presentation.leash_from_placement` | `walker::start`; when it answers true: the two setters, and without the bit `walker::enter_state(IDLE)` | as C2; `enter_state`'s | the bit set and clear |
| C5 | `func_8080000C_chfactorygoblin` | collision scale | `walker::start`, `set_collision_scale` | as C2 | – |
| C6 | `func_8080003C_chfactorygoblin`; message hook | – | `STOMPED`: C7; then always `walker::on_message` | – | [D] the C falls off its end: the result is the walker's (the register passes through; the porter confirms from the assembly) |
| C7 | `func_8080007C_chfactorygoblin`; C6 | position, yaw, scale | one `next_int_in` for the count, then C16 with `GOBLIN_RING`, the particle scale half the actor's scale | **Draw:** one, before everything else | count at both bounds |
| C8 | `func_80800030_chfairgroundworker` | scale, collision scale, `components` | `walker::start`, `set_scale`, `set_collision_scale`, `set_shadow_at_spawn(true)` | as C2 | – |
| C9 | `func_80800098_chfairgroundworker`; update hook | `activity.drawn_this_frame` | `walker::update`; drawn this frame: `shadow::place_shadow_by_state(owner, position, the shadow's bone, scale × its factor, bone_states)` | – | flag set and clear |
| C10 | `func_808000FC_chfairgroundworker` | – | as C6 with C11 | – | [D] as C6 |
| C11 | `func_8080013C_chfairgroundworker` | position, yaw, scale | C16 with a count of five, `WORKER_RING`, particle scale 1 | – | – |
| C12 | `func_8080000C_chdinocoaster` | scale, `target_pitch`, the target roll | `walker::start`, `set_scale`, then the two stores | as C2 | – |
| C13 | `func_80800064_chdinocoaster`; update hook | state, yaw, target yaw, `Motion::speed`, the resume yaw | FACE_PLAYER: `yaw_to_player` into the target yaw, `turn_yaw`, `walker::keep_players_out`. TURN_AWAY: `delta`, `turn_towards_damped` into the yaw, at the tolerance `walker::enter_state(STROLL)`, `keep_players_out`. ATTACK: `has_passed` (the lunge's time): the speed becomes the lunge's; `walker::update`. Else: `talk::approach(actor, position, dialog)`: none: `walker::update`; some: the resume yaw becomes the yaw, `set_collidable(false)`. Then always C15 | the walker's | all 64 states; the tolerance on both sides |
| C14 | `func_808001C8_chdinocoaster`; message hook | – | `DIALOG_ENDED` (0x2E): `start_animation(TURN_AWAY)`, `set_collidable(true)`, and for the roar's text (the argument's upper halfword) `main_player_learn_ability`; 1. `ICE_CHUNKS`: the pointer reply, the list's count. `DIALOG_AIM_YOURSELF` (0x52, catalogue): a rotation of the yaw to the player alone, `set_shot_scaled(framing, scale)`, `set_shot_direction`; 1. `ACTIVATED`: `slope_taken` cleared, then as any other: `walker::on_message` | – | the text id equal and not; [A] nothing in the TU enters FACE_PLAYER: the approach dialog's data does (group 3's `talk`) |
| C15 | `func_808002CC_chdinocoaster`; C13 | pitch, roll, `target_pitch`, the target roll, `slope_taken` | `floor_normal` (straight up without a record), `slope_pitch_and_roll(angles, normal, yaw, 1.0)`: the two targets, or 0 for both; first time (`slope_taken` clear): set it, pitch and roll jump to the targets; later: `delta`, `turn_towards` for each | – | with and without a floor record; the first and a later frame |
| C16 | – (`common::emit_ground_ring`) | position, yaw, scale | `add_assign_xz_direction` (the centre in front), the target below the centre, `EmitterManager::add(count)`, per point `set_xz_direction` (the ring's angle is the index times 360 over the count), `add_assign`, `run_script(emitter, point, target, particle_scale, script)` | – | O7 below |

Exceptions: none by stop point. **O7, C16:** the helper replaces three
functions that are the same statements up to five literals (distance,
drop, radius, count, particle scale). Checked: the goblin draws its
count before the first vector operation (the draw stays in C7); the
worker has no lowered target (a drop of 0.0 gives the same bits for
every height, as `x − 0.0` is `x`); the worker and the minion write
their angle step as a literal that is exactly 360 over their count, so
the helper's quotient gives the same bits; the order of the calls is the
same in all three.

## 3. State

| Original | Class | Becomes |
|---|---|---|
| the nine descriptors (`D_808000C8_chbigfoot`, …) and their animation tables | initialised data | `KindData` and the animation tables from the ROM (5-0 §3.3); the hooks are code |
| `D_808002E0_chfactorygoblin`, `D_80800430_chfairgroundworker` (particle scripts) | initialised data | `GoblinData::stomp_particle`, `FairgroundWorkerData::stomp_particle` |
| `D_80800428_chfairgroundworker` | initialised data | `FairgroundWorkerData::shadow_bone_states` |
| `D_80800468_chdinocoaster` (ice chunks), `D_80800528` (the approach dialog), `D_80800544` (the dialog camera's framing) | initialised data | `DinosaurData { ice_chunks, approach_dialog, dialog_framing }` with the row types of `combat::freeze`, `kit::talk` (`ApproachDialog`) and `dialog::camera` |
| the dinosaur's floats at local +0x28 and +0x2C | game state in storage shared with `Motion::velocity` | views (T2) |

No kind of this unit has a data block of its own or variables.

**Block types by actor id (round 2's D7, 2026-12-13):** the warrior,
actor 0x112 (`ch/warriorbaddy.c`, `chwarriorbaddy_entrypoint_0`; the
id read from its descriptor in the fork), keeps block 0 as
`ai::walker::Walker` (T21); callers name it so: 5b-8's Targitzan calls
`walker::lift_sight_limit::<W, Walker>` on the minions he spawns
(`targitzan.md` C31; P4-04, Q-5b8-11).

## 4. Types

Declarations: `workers/p5/g5b1/src/members.rs` (`walkers`, compiled).

- **T1 `GroundRing { distance, drop, radius: f32 }`** (in `ai::walker::common`)
  and the constants `GOBLIN_RING`, `WORKER_RING` (and the minion's): the
  literals of the three rings.
- **T2 The dinosaur's views of `Motion`** [O3]: `target_roll(&Motion)`,
  `set_target_roll`, `resume_yaw(&Motion)`, `set_resume_yaw`: the first
  two floats of `velocity`. The walker's moves do not integrate the
  velocity (their steps move by speed and yaw), so the dinosaur keeps
  its values there, as the original; the storage stays `Motion`'s.
  Private view over `lifecycle.kind_latch`: `slope_taken`.
- **T3 `tdl_dinosaur::{FACE_PLAYER, TURN_AWAY}`**: states 19 and 20.
- **T4 the data structs** of §3; **constants**: the scale factors and
  collision scales of the five first updates, the worker's shadow bone
  and factor, the dinosaur's turn numbers, lunge time and speed,
  `ROAR_TEXT` (a dialog id: 4b's dialog type if it has one, else a
  literal of this module), `ROAR_ABILITY` (4c's `AbilityId` constant),
  `actor_ids::FAIRGROUND_WORKER_*` are not needed here (the walker's
  `ice_chunks_of` names the four ids: declared there in
  `bt_game_content::actor_ids`).

## 5. Functions (ids F…)

Every kind: `<kind>_entry<W>() -> KindEntry<W>` (not an original) and
the items below. `<W>` is the kind's bundle: `WalkerWorld` for all but
the dinosaur (`DinosaurWorld: WalkerWorld + DialogCameraWorld` and
`kit::talk`'s `ApproachWorld`). Hooks are private. Fixed unless (p).
Read with the erratum (rule 19a; plan check 2026-12-22): the bound is
`WalkerWorld` for the five plain kinds and a narrow `DinosaurServices:
WalkerServices` for the dinosaur, whose methods are main's
`set_shot_scaled(&[f32; 4], scale)` and `set_shot_direction(&Vec3)`
(free functions of `subsystems::dialog::camera` over
`DialogCameraBounds`; `SignpostServices` has the first under that name),
`PlayerWorld::main_player_learn_ability(AbilityId)` and what
`kit::talk::approach` (over `ApproachWorld`) needs.

| Id | Original | Rust item | Kind | Row |
|---|---|---|---|---|
| F1 | `chbigfoot_entrypoint_0` | `bigfoot::info<W>() -> ActorInfo<W>` | ported | C1 |
| F2 | `func_8080000C_chbigfoot` | `bigfoot::first_update<W>(world, actor)` | ported | C2 |
| F3 | `chlagoonpirate_entrypoint_0` | `pirate::info` | ported | C1 |
| F4 | `func_8080000C_chlagoonpirate` | `pirate::first_update` | ported | C3 |
| F5 | `chwarriorbaddy_entrypoint_0` | `warrior::info` | ported | C1 |
| F6 | `func_8080000C_chwarriorbaddy` | `warrior::first_update` | ported | C4 |
| F7 | `chfactorygoblin_entrypoint_0` | `goblin::info` | ported | C1 |
| F8 | `func_8080000C_chfactorygoblin` | `goblin::first_update` | ported | C5 |
| F9 | `func_8080003C_chfactorygoblin` | `goblin::on_message<W>(world, actor, message: Message, argument: i32) -> i32` | ported | C6 |
| F10 | `func_8080007C_chfactorygoblin` | `goblin::emit_stomp_ring<W>(world, actor)` | ported over C16 | C7 |
| F11 | `chfairgroundworker_entrypoint_0`, `_1`, `_2`, `_3` | `fairground_worker::info<W>() -> ActorInfo<W>` with four aliases, and `entries<W>() -> [KindEntry<W>; 4]` (four places of data, one set of hooks) | merged (the four getters hand out four descriptors with the same hooks) | C1 |
| F12 | `func_80800030_chfairgroundworker` | `fairground_worker::first_update` | ported | C8 |
| F13 | `func_80800098_chfairgroundworker` | `fairground_worker::update` | ported | C9 |
| F14 | `func_808000FC_chfairgroundworker` | `fairground_worker::on_message` | ported | C10 |
| F15 | `func_8080013C_chfairgroundworker` | `fairground_worker::emit_stomp_ring` | ported over C16 | C11 |
| F16 | `chdinocoaster_entrypoint_0` | `tdl_dinosaur::info` | ported | C1 |
| F17 | `func_8080000C_chdinocoaster` | `tdl_dinosaur::first_update` | ported | C12 |
| F18 | `func_80800064_chdinocoaster` | `tdl_dinosaur::update` | ported | C13 |
| F19 | `func_808001C8_chdinocoaster` | `tdl_dinosaur::on_message` | ported | C14 |
| F20 | `func_808002CC_chdinocoaster` | `tdl_dinosaur::align_to_slope` | ported | C15 |
| F21 | – | `ai::walker::common::emit_ground_ring<W>(world, actor, count: i32, ring: &GroundRing, particle_scale: f32, script: ParticleScriptRef)` | helper (R-param) | C16 |

23 originals: 19 ported, 4 merged into one item (F11), none dropped. In the scratch crate the items of the four modules are in one
file with the kind's name as a prefix; in the port each kind is a module
of its own (D-W5-58), so the prefix is the module.

## 6. The cut

### 6.1 The descriptors

| Kind | update | draw | remove | handlers | first update | message |
|---|---|---|---|---|---|---|
| Bigfoot, pirate, warrior | `walker::update::<W, Walker>` | `common::draw` | `common::on_remove` | `walker::hit::hit_handlers::<W, Walker>` at `handlers::WALKER_HIT` (9) | own | `walker::on_message::<W, Walker>` |
| goblin | as above | as above | as above | as above | own | own |
| fairground worker (four) | own | as above | as above | as above | own | own |
| dinosaur | own | as above | as above | as above | own | own |

Alternative update and spawn are the standard values (5-0 §3.3) in all
nine.

### 6.2 Files

`enemies/bigfoot.rs`, `enemies/pirate.rs`, `enemies/warrior.rs` (D-W5-58), `enemies/goblin.rs`,
`enemies/fairground_worker.rs`, `enemies/tdl_dinosaur.rs`; the ring in
`enemies/ai/walker/common.rs`. No function of the unit is longer than 35 lines.

## 7. Idioms

- C6 and C10: `if message == Message::STOMPED { … }` and then the
  walker's hook as the function's value.
- C13's `default:` is the `_` arm; ATTACK is the walker's state
  constant, not a literal.
- C14's `ACTIVATED` arm falls into the default: written as a store
  before the common tail, not as a second call site.

## 8. Names

| Original | Name |
|---|---|
| message 0xB6 | `Message::STOMPED` (the walker's stomp sends it) |
| message 0x2E, 0x52 | `Message::DIALOG_ENDED`, `Message::DIALOG_AIM_YOURSELF` (both in the catalogue) |
| dinosaur states 19, 20 | `FACE_PLAYER`, `TURN_AWAY` |
| local +0x28, +0x2C | the **target roll**, the **resume yaw** |
| `unk64_20` in the dinosaur | **slope taken** |
| actor +0x95 bit 0 in the worker | group 2's `shadow_at_spawn` |

## 9. For the specification and the adapter

- **State:** the actor, `Motion`, block 0 with `Walker` (absent before
  the first update), the member's ROM data; the dinosaur's floor record.
- **The first updates** run `walker::start` under `allow`; their cases
  are `walker::C1`'s with the member's setters after it.
- **Thresholds:** C13's tolerance and the lunge's time; C7's count
  bounds (the seed).
- **Stubs:** `talk::approach` (none / some), `floor_normal`,
  `shadow::place_shadow_by_state`, the particle calls logged in order
  (C16: one `add` and `count` scripts).
- **Adapter derives:** the result of C6 and C10 from the walker's hook;
  the dinosaur's two floats from `Motion::velocity`.
- **Unit tests:** the descriptors' slots (C1); `emit_ground_ring` with
  a count of five gives five points 72 degrees apart.

## 10. Considered and rejected

- **One table of member parameters** (scale, collision scale, ring)
  instead of code per kind (the mapping's notes): the members differ in
  what they call and when (the warrior's test, the worker's shadow
  flag); 5-0's R-lib.
- **A `Dinosaur` state type for the local block:** the block is
  `Motion`, which the walker's moves need whole; O3 views.
- **Four `info` functions for the worker:** the hooks are the same; the
  data differ and come from four `KindDataRef`.

## 11. Open questions

- **Q-5b1-16. The result of the three forwarding message hooks** (C6,
  C10, and the ground minion's) is not written in the C. Planned: the
  walker's result; the porter confirms from the assembly.
  **Answered (provisional, 2026-12-22):** as planned; the porter reports.
- **Q-5b1-17. Who enters the dinosaur's FACE_PLAYER** (19): not this
  TU. Planned as a state the dialog's data starts; if the porter finds
  it unreachable, it is reported, not removed.
  **Answered (2026-11-16, W4 §E):** no decision; a note for the porter.

## 12. Checks

- [x] All 23 functions read in full; each once in §5.
- [x] Stops and draws: only the library's and C7's draw; checked "none"
      for the rest.
- [x] O3 cited (T2); O7 checked for C16 against the three sites.
- [x] Declarations compile (scratch crate).
- [ ] Not checked: the assembly of C6 and C10; `ApproachDialog`'s and
      the framing's row types (group 3's and 4d's); whether the pirate's
      and the worker's first update can run twice (the first-update
      hook runs once by stage F).
