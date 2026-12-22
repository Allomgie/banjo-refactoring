# Plan: `actors::enemies::{lil_terry, zubba, fire_imp}` and `actors::bosses::hag1::minions::{fly, ground, spawner}` (from `ch/lilterry.c`, `ch/zubba.c`, `ch/fire/imp.c`, `ch/digger/fly.c`, `ch/digger/ground.c`, `ch/digger/groundgen.c`; decomp `dd255b2`)

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

> **Plan check 5b-1 (2026-12-22):** the callees, messages, flag accessors and module paths are aligned with main (`main` at `3c78a01`); the record of every change, the items main lacks (M1–M7) and the open questions is `claude-workspace/wave5/coord/plancheck/PC_5b-1.md`. By the standing placement rule (author, 2026-12-19: shared code goes below a mapped kind, never into an unmapped module) `ai::common` is `ai::walker::common` and `enemies::burrowing` is `enemies::hillbilly::burrowing`; The author's provisional answers of 2026-12-22 (D-W5-55 to D-W5-61) are applied: one file per kind as the mapping has them, `HandlersRef` places 9 to 13, `impl KindState for Motion` and `BehaviourFlags::burning` in the core.

Read `walker.md` §0 first; `flyer.md` §5 and `walker.md` §5 for the
library's functions; `walkers.md` C16 for the ground ring.

## 1. Summary

Three members of the flyer (Lil Terry, the Zubba, the fire imp), each
in a file of its own, `actors::enemies::{lil_terry, zubba, fire_imp}` as
the mapping has them (D-W5-58; 5-0's N-8 had one shared file), and Hag 1's
minions: a flying one (two descriptors on the flyer), a walking one that
gets its walker only when it has landed, and the spawner that throws
walking minions in an arc to a point it chooses.

Shape: as `walkers.md`: an entry, a descriptor function and private
hooks per kind. The fire imp has a host state (`FireImp`: the flyer's
part and a timer); the spawner has a state of its own in data block 0
(`MinionSpawner`, made from the descriptor's sizes); the others use the
library's part.

## 2. Contract (ids C…)

No stop, no wrap, no draw unless said.

| Id | Original; callers | Reads / writes | Calls, in order | Stops, draws | Domain; adapter |
|---|---|---|---|---|---|
| C1 | `chlilterry_entrypoint_0`, `chzubba_entrypoint_0`, `chfireimp_entrypoint_0`, `chdiggerfly_entrypoint_0`, `chdiggerfly_entrypoint_1`, `chdiggerground_entrypoint_0`, `chdiggergroundgen_entrypoint_0` | – | – | – | the descriptors' hooks (§6.1) |
| C2 | `func_8080000C_chlilterry`; first update | collision scale | `flyer::start::<W, Flyer>`, `set_collision_scale` | `flyer::C2`'s | [D] no result declared |
| C3 | `func_8080000C_chzubba` | as C2 | as C2 with the Zubba's scale | as C2 | – |
| C4 | `func_80800040_chzubba`; update hook | state | `flyer::update`; `audio::update_loop_sound_in_range(actor, position, on, None, buzz)` with "on" in HOVER to HOME_IN | the flyer's | states 0, 1, 9, 10 |
| C5 | `func_8080000C_chfireimp` | chatter timer, collision scale | `flyer::start::<W, FireImp>`; when true the timer's first value; then `set_collision_scale` | as C2 | – |
| C6 | `func_8080005C_chfireimp`; update hook | state, chatter timer | `flyer::update`; outside FLINCH to AWAY: `FrameTime::step_timer_or_expire(&mut chatter_timer)`; expired: `player_or_camera_position_in_play`, `is_point_in_sphere` (the chatter's range), and inside it one `next_float_in` into the timer and `audio::play_one_shot(chatter)` | **Draw:** one, only on its path | states 9, 10, 16, 17; the range on both sides; the timer at 0, at the frame's delta |
| C7 | `func_80800018_chdiggerfly` | scale, collision scale | `flyer::start::<W, Flyer>`, `Actor::set_scale(scale × its factor)`, `set_collision_scale` | as C2 | – |
| C8 | `func_8080000C_chdiggerground`; update hook | `landed`; block 0 present | only when landed: without block 0: C10 and `send_message(actor, ACTIVATED, 0)`; then `walker::update` | the walker's | landed and not; block present and not |
| C9 | `func_80800070_chdiggerground`; first update | `ids.placement()`; writes `landed` | a placed minion (placement other than 0): `start_animation(CARRIED)`, C10, `landed` set; always `set_collision_scale` | C10's | placement 0 and 5 |
| C10 | `func_808000C4_chdiggerground`; C8, C9 | `ids.placement()`; writes `notice_delay`, `alert` | `kit::util::assign_territory_here`; `walker::start::<W, Walker>`; when true: one `chance`, `walker::enter_state(STROLL or IDLE)`; a spawned minion (placement 0): `notice_delay` from `seconds_to_frames`; `alert` set; `set_collidable(true)` | **Draw:** one. `walker::C1`'s stop | – |
| C11 | `func_80800168_chdiggerground`; message hook | block 0 present | 0 without block 0; `STOMPED`: C13; then `walker::on_message` | – | [D] the result with a block is the walker's (Q-5b1-16) |
| C12 | `func_808001C8_chdiggerground`; draw hook | block 0 present | without block 0 `set_standard_draw`, else `common::draw` | – | both paths draw the same; kept as two calls (the log names the callee) |
| C13 | `func_80800214_chdiggerground` | position, yaw, scale | `common::emit_ground_ring` with eight points, `GROUND_RING`, particle scale 1 | – | – |
| C14 | `func_8080000C_chdiggergroundgen`; first update | spawner: minion | `TrackedActor::clear` | – | [D] no result declared |
| C15 | `func_80800034_chdiggergroundgen`; update hook | state; spawner | WAIT: `TrackedActor::actor`; none: C17. THROW: C19 | – | all 64 states |
| C16 | `func_808000AC_chdiggergroundgen`; message hook | spawner | `AFTER_LOOP`: C18. `ACTIVATED`: `TrackedActor::rebind`. Reply 1 for these, 0 for any other | – | – |
| C17 | `func_80800118_chdiggergroundgen` [asm_review]; C15 | position, territory group, `collision_filter`; writes landing, timer | `yaw_to_player`; a loop: `next_unit` (the heading), `angle_difference_magnitude` (too near the player's heading: again), `next_float_in` (the distance), `add_assign_xz_direction`, `territory_volume_at(point, group, 0)` until it is not -1; then `map_segment_hit` from above to below the point (the landing's height is the cast's end point, hit or not); the landing; `defer_message(actor, 0)`; `start_animation(THROW)`; the timer | **Draws:** one or two per round. The loop does not end outside every volume (as the original; the specification gives a volume) | the heading on both sides of the bound; a first point outside the zone |
| C18 | `func_808002C4_chdiggergroundgen`; C16 | landing; the minion's scale and yaw | `spawn::spawn_at_actor(world, GROUND_MINION, actor)` (main's free function, bound `ActorWorld`: called directly); one `next_float_in` into `set_scale` of the minion; its yaw from `yaw_between_points(position, landing)`; `TrackedActor::track(minion's marker)`; `audio::play_one_shot(throw_sound)` | **Draw:** one | a failed spawn reads through NULL in the original: the port panics (the specification's stub always hands out an actor) |
| C19 | `func_8080035C_chdiggergroundgen`; C15 | timer; the minion's position, scale; landing | `TrackedActor::actor` (none: panic, as above); `step_timer`; `remap_clamped` (the throw's progress), `lerp` into the minion's position, the arc from `sin_radians`; `main_player_push_out_of_cylinder`; when the timer ran out: `spawn_debris` at the minion, `play_positional_sound_muffled_underwater` (the landing sound), the minion's `landed` set, `start_animation(WAIT)` | – | the frame the timer runs out; [D] no result declared |

Exceptions: none. **R-other, C19:** the spawner writes the ground
minion's `landed`; the view is `minions::ground`'s and
`pub(in crate::actors::bosses::hag1)`: 5b-4's Grunty (`attacks.md`
C21, the minion jump) and the interior (`exit_lift.md` C12) set it too,
and `hag1` is an ancestor of `hag1::minions::ground`, so the path
compiles (P2-18, Q-5b4-4).

## 3. State

| Original | Class | Becomes |
|---|---|---|
| the fire imp's 4 bytes behind the flyer's part | game state | `FireImp::chatter_timer` |
| the spawner's data block 0 (0x14 bytes, by the descriptor's sizes) | game state | `MinionSpawner { minion: TrackedActor, landing: Vec3 }`, made by the descriptor's `data_blocks[0]` (R-zero) |
| `D_808001C0_chzubba`, `D_80800240_chfireimp` (sound scripts) | initialised data | `ZubbaData::buzz`, `FireImpData::chatter` |
| `D_80800450_chdiggerground` (particle script) | initialised data | `GroundMinionData::stomp_particle` |
| `D_80800548` (sound script), `D_80800554_chdiggergroundgen` (the dust cloud's colours) | initialised data | `MinionSpawnerData::{throw_sound, landing_dust}` |
| the seven descriptors and their animation tables | initialised data | `KindData` from the ROM |

## 4. Types

Declarations: `workers/p5/g5b1/src/members.rs` (`flyers`, `minions`;
compiled).

- **T1 `FireImp { flyer: Flyer, chatter_timer: f32 }`** (+0x1C),
  `impl Embeds<Flyer>`.
- **T2 `MinionSpawner { minion: TrackedActor, landing: Vec3 }`** (+0x00,
  +0x08), `impl KindState`; 4a group 3's `TrackedActor` embedded as 4a
  §4.5 says.
- **T3 states and private views.** `minions::ground::CARRIED` (1);
  `landed` over `lifecycle.kind_latch` (`pub(in
  crate::actors::bosses::hag1)`: the spawner, 5b-4's Grunty and the
  interior set it; the doc names them; P2-18, Q-5b4-4); `is_awake(world, actor) -> bool` (block 0 exists [O4: the
  original's one test for a missing block]). `minions::spawner::{WAIT
  1, THROW 2}`.
- **T4 the data structs** of §3; **constants**: the collision scales and
  scale factors, the fire imp's timer values and range,
  `GROUND_RING`, the minion's start chance and delay, the spawner's
  angle bound, distances, cast heights, `THROW_SECONDS`, `THROW_HEIGHT`,
  the landing sound's literals; `actor_ids::GROUND_MINION` (the id the
  spawner spawns).

## 5. Functions (ids F…)

Every kind has `<kind>_entry` (the fly minion `entries() -> [KindEntry<W>;
2]`). `<W>` is `FlyerWorld` or `WalkerWorld`; the spawner's bundle is
`ActorWorld + EngineWorld + ContentWorld + SpatialWorld + PlayerWorld +
EffectsWorld + SoundWorld + FrameworkWorld + DeferredWorld`. Hooks are
private. Fixed unless (p).

| Id | Original | Rust item | Kind | Row |
|---|---|---|---|---|
| F1 | `chlilterry_entrypoint_0` | `lil_terry::info<W>() -> ActorInfo<W>` | ported | C1 |
| F2 | `func_8080000C_chlilterry` | `lil_terry::first_update<W>(world, actor)` | ported | C2 |
| F3 | `chzubba_entrypoint_0` | `zubba::info` | ported | C1 |
| F4 | `func_8080000C_chzubba` | `zubba::first_update` | ported | C3 |
| F5 | `func_80800040_chzubba` | `zubba::update` | ported | C4 |
| F6 | `chfireimp_entrypoint_0` | `fire_imp::info` | ported | C1 |
| F7 | `func_8080000C_chfireimp` | `fire_imp::first_update` | ported | C5 |
| F8 | `func_8080005C_chfireimp` | `fire_imp::update` | ported | C6 |
| F9 | `chdiggerfly_entrypoint_0`, `_1` | `minions::fly::info` with two aliases (two descriptors, one set of hooks) | merged | C1 |
| F10 | `func_80800018_chdiggerfly` | `minions::fly::first_update` | ported | C7 |
| F11 | `chdiggerground_entrypoint_0` | `minions::ground::info` | ported | C1 |
| F12 | `func_8080000C_chdiggerground` | `minions::ground::update` | ported | C8 |
| F13 | `func_80800070_chdiggerground` | `minions::ground::first_update` | ported | C9 |
| F14 | `func_808000C4_chdiggerground` | `minions::ground::wake` | ported | C10 |
| F15 | `func_80800168_chdiggerground` | `minions::ground::on_message` | ported | C11 |
| F16 | `func_808001C8_chdiggerground` | `minions::ground::draw<W>(world, actor, list: &mut DisplayList)` | ported | C12 |
| F17 | `func_80800214_chdiggerground` | `minions::ground::emit_stomp_ring` | ported over the ring | C13 |
| F18 | `chdiggergroundgen_entrypoint_0` | `minions::spawner::info` | ported | C1 |
| F19 | `func_8080000C_chdiggergroundgen` | `minions::spawner::first_update` | ported | C14 |
| F20 | `func_80800034_chdiggergroundgen` | `minions::spawner::update` | ported | C15 |
| F21 | `func_808000AC_chdiggergroundgen` | `minions::spawner::on_message` | ported | C16 |
| F22 | `func_80800118_chdiggergroundgen` | `minions::spawner::choose_landing` | ported | C17 |
| F23 | `func_808002C4_chdiggergroundgen` | `minions::spawner::spawn_minion` | ported | C18 |
| F24 | `func_8080035C_chdiggergroundgen` | `minions::spawner::carry_minion` | ported | C19 |

25 originals: 23 ported, 2 merged into one item (F9).

## 6. The cut

### 6.1 The descriptors

| Kind | update | draw | remove | handlers | first update | message |
|---|---|---|---|---|---|---|
| Lil Terry, fly minion (two) | `flyer::update::<W, Flyer>` | `common::draw` | `common::on_remove` | `flyer::hit_handlers::<W, Flyer>` at `handlers::FLYER_HIT` (12) | own | `flyer::on_message::<W, Flyer>` |
| Zubba | own | as above | as above | as above | own | as above |
| fire imp | own | as above | as above | `…::<W, FireImp>` at `handlers::FIRE_IMP_HIT` (13) | own | `flyer::on_message::<W, FireImp>` |
| ground minion | own | own | `common::on_remove` | `walker::hit::hit_handlers::<W, Walker>` at `handlers::WALKER_HIT` (9) | own | own |
| spawner | own | the standard "draws nothing" | none | none of its own | own | own |

The standard alternative update and spawn in all; the spawner's
`data_blocks[0]` makes `MinionSpawner::default()`.

### 6.2 Files

`enemies/lil_terry.rs`, `enemies/zubba.rs`, `enemies/fire_imp.rs` (D-W5-58);
`bosses/hag1/minions/{fly,ground,spawner}.rs`. `choose_landing` (33
lines) is the longest function; no cut needed.

## 7. Idioms

- C4's and C6's `switch` with nine and seven empty cases is a range
  test on the state number (`HOVER..=HOME_IN`, `FLINCH..=AWAY`).
- C6: the frame time is read first, then the timer is stepped in place
  through `member_mut::<W, FireImp>` (5-0 §3.6 point 7).
- C17 is a `loop` with `continue` and `break` at the original's two
  tests; the two draws stay in their order (the distance is drawn only
  for an accepted heading).
- C19 reads the minion through the tracked actor each frame; it keeps
  no index across frames.

## 8. Names

| Original | Name |
|---|---|
| "digger" fly, ground, groundgen | Hag 1's **fly minion**, **ground minion**, the minions' **spawner** |
| the spawner's block +0, +8 | the tracked **minion**, the **landing** |
| spawner states 1, 2 | `WAIT`, `THROW` |
| `unk64_20` in the ground minion | **landed** |
| ground minion state 1 | `CARRIED` |
| the fire imp's float | the **chatter timer** |

## 9. For the specification and the adapter

- **State:** as the library's; for the ground minion block 0 absent and
  present; for the spawner block 0 with `MinionSpawner` (the tracked
  marker is a reference to a marker object of the case) and a second
  actor for the minion.
- **Thresholds:** C6's range and timer; C17's heading bound; C19's last
  frame.
- **Stubs:** `spawn_at_actor` hands out an actor object (C18);
  `territory_volume_at` -1 once and then a volume (C17 in a file of its own,
  with the seed fixed so that the loop is short); `map_segment_hit` hit and
  miss.
- **Adapter derives:** the spawner's block size from its state; the
  results of C2, C14, C19 (none in the port).
- **Unit tests:** the descriptors' slots; the spawner's `data_blocks`
  gives a `MinionSpawner`.

## 10. Considered and rejected

- **`Option<Walker>` in a ground-minion state:** the block's presence is
  the original's test and the framework's `KindBlock::is_empty` carries
  it (R-zero).
- **The spawner holding an `ActorIndex`:** 4a's `TrackedActor` is the
  original's weak reference (marker and number).
- **A closed form for the arc:** R-4.5a; the order is the C's.

## 11. Open questions

Q-5b1-16 (the ground minion's message result). For this unit also:

- **Q-5b1-20. The fire imp's `step_timer_or_expire` on a field of the
  host state:** the borrow is of the actor's block while the frame time
  comes from the world; planned as 5-0 §3.6 point 7 (read the time,
  then borrow). No option; stated for the porter.
  **Answered (2026-11-16, W4 §E):** no decision; a note for the porter.
- **Q-5b1-21. Where the spawner and the fly minions are placed** (the
  mapping's question) does not touch the plan.
  **Answered (2026-11-16, W4 §E):** no decision; a note for the porter.

## 12. Checks

- [x] All 25 functions read in full; each once in §5.
- [x] Stops: only the library's; draws C6, C10, C17, C18; the rest
      "none".
- [x] O4 cited (T3); R-other named (C19).
- [x] Declarations compile (scratch crate).
- [ ] Not checked: the assembly of C17 (asm-reviewed in the mapping;
      the present C decompiles it); `main_player_push_out_of_cylinder`'s and
      `spawn_debris`'s owners and names (demand); whether
      `ActorInfo::data_blocks` exists as 5-0 plans it (unit K0).
