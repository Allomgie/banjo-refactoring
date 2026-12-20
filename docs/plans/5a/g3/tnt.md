# Unit plan 5a-3 U2: the TNT detonator and its targets, `interactables::tnt::{detonator, targets}` and `interactables::tnt_demolition::mine_cell_door` (from `ch/tnt/detonator.c`, `ch/tnt/blockage.c`, `ch/tnt/hut.c`, `ch/tnt/minecelldoor.c`; decomp `dd255b2`)

> **Decision round 5a (2026-12-19, provisional):** the decisions in the
> section "Decision round 5a" at the end of this plan override its text
> where the two differ (`claude-workspace/wave5/coord/plancheck/DECISIONS_5A_DRAFT.md`).

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

Decomp `dd255b2`, port snapshot `af49620`. Rust: `workers/p5/g5a3/src/tnt.rs`.
Group questions: `breakables.md` §11 (Q-5a3-n).

## 1. Summary

Glitter Gulch Mine's TNT: the detonator (`tnt/detonator.c`, 11 functions)
is placed beside a target; on `ACTIVATED` each target links the nearest
detonator (the detonator's entry point 1). The Detonator transformation
near the stand point is told by an interrupt; the player's `TARGET_DETONATE`
(5) starts the countdown with a camera shot of the target; when the
animation stops the detonator blasts, sends `TARGET_DETONATE` to the
target and goes. The targets (the blockage, the hut: `tnt/blockage.c`,
`tnt/hut.c`, 11; the mine cell door, `tnt/minecelldoor.c`, 4) set off the
exploder (F2 of U1), set it up on `EXPLODED`, set their flag and, for the
blockage and the hut, finish with a sound after half a second.

Planned 26 of 26: merged 1 (`func_80800380` into `debris_bursts` with
`func_808003C0`: the same call with another count and script, called
back to back); split 0; deferred 0; dropped 1 (the hut's empty first
update `func_8080000C_chtnthut`: `do_nothing`). 588 C lines.

The three targets are R-lib (N-16), not one R-param kind: their
`EXPLODED` statements differ in setters, order and the flag's place.

## 2. Contract

| Id | Original | Reads / writes | Calls | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `func_8080000C_chtntdetonator` | r scale | `set_scale(scale / 2)`, `set_tint_from_ambient`, `set_prop_flag` | none | – | – | – | – | the missing `return` |
| C2 | `func_80800054_chtntdetonator` | r state; rw the glow frame (+0x50) | `fuse_sound` first; state 1: `notice_player`; state 2: frame += delta · 40, ≥ 14 → 0; `is_stopped` → `blast`, partner's actor (none: no send) ← `TARGET_DETONATE` (0), `mark_for_deletion` | none | – | – | – | – | – |
| C3 | `func_80800148_chtntdetonator` | w stand point | standard draw; drawn (presentation accessor) → stand point := model point 4; state 2 → glow sprite 0x9C6, sprite modes (1, 1), billboard (frame as int, stand point, 0.4 each) | none | the frame truncated | – | – | – | – |
| C4 | `func_8080021C_chtntdetonator` | r stand point | `PlayerSense::transformation()` = 15, stand point not zero, `PlayerSense::position()`, `distance_squared_xz` < 4900, stand y − 50 < player y < stand y + 140 → `PlayerWorld::main_player_send_interrupt_from(DETONATOR_NEAR, own marker)` | none | – | – | – | – | – |
| C5 | `func_808002D8_chtntdetonator`, `func_808003C0`, `func_80800380` | – | point = position, y + 270; `create_from_script(point, none, 1.5, 1, explosion_script)`; debris (15, smoke) then (12, sparks) at the position with the scale; `play_script(position, blast)` (not on `SoundWorld` yet: missing item, PC_5a-3 §5); `start_shake_at(0, 30, 0.9, position)`; `EngineWorld::rumble_mut().request_constant(0, 3, 0.25)` | none | the scale and 1.5 passed as float bits in integer registers | – | – | – | – |
| C6 | `func_80800400_chtntdetonator` | – | `TARGET_DETONATE`: target := partner's actor (none: **panic**, D1, DEVIATIONS); shot by its id: blockage → `blockage_shots[variant − 0x32]` (Q-5a3-9), cell door → 0, hut → 0x41, other → none; a shot: tracked := none, or for blockage row 2 the marker of `first_of_id(0x2A3)`; `main_enter_pod_with_node_camera(own, tracked, shot, 0x10)`; then `play_animation(2)`, `reset_activity_radius(true)`; `TARGET_STAND_POINT`: `set_vector(stand point, or the position when it is zero)` | none | – | – | blockage variants 0x32..0x35 | – | the second argument the C passes to `set_vector` (assembly check) |
| C7 | `func_80800588_chtntdetonator` | r state, sound source | state 2, or the source ≠ 0 → `update_loop_sound(position, state = 2, fuse_loop)` | none | – | – | – | – | – |
| C8 | `chtntdetonator_entrypoint_1` | w partner (of the target), w partner (of the detonator) | flag set: `target_nearest(target, 0x149, 800)` ≠ −1 → `mark_marker_for_deletion(partner)`; `mark_for_deletion(target)` → false; else `target_nearest` ≠ 0 → detonator := partner's actor; some → its partner := the target's marker; → true | `target_nearest`'s (distance 2^31) | – | – | the flag a `GameFlag` | – | – |
| C9 | `fuse_burnt` (NEW, the inline statements of C10 and C13) | r state, rw timer (+0x58) | state 2: timer += delta; true when > 0.5 | none | – | – | – | – | – |
| C10 | `func_8080000C_chtntblockage`, `func_80800088`, `func_808000A8` | r variant | update: C9 → `play_script(position, blockage_sound)` (`func_800C4AF0`; not on `SoundWorld` yet: missing item), `mark_for_deletion`; first: `set_tint_from_ambient`; flag = variant + 0x4C | none | – | – | variant 0..511 | – | [D] the first update passes the actor in the register only; the update's extra argument to `play_script` |
| C11 | `func_808000B8_chtntblockage`, `func_80800184` | – | `TARGET_DETONATE`: F2(−300, −110, 0); `EXPLODED`: F1; `set_exploder_radius(0x32)`; `set_exploder_speed(1200, 1400)`; `set_exploder_impact_sound(4)` (entry point 13); `set_exploder_dust(1, 1.2)`; `ParticleWorld::run_particle_script(none, position, `ExploderLocal::read(actor).centre` (4d L5's `exploder::kind`; P2-31's `exploder_centre` was not made), scale, debris)`; store the flag; `start_animation(2)`; `set_active(true)`; `ACTIVATED`: C8 with the flag | none | speed and dust scale passed as float bits | – | – | – | – |
| C12 | `func_80800014_chtnthut` | – | C9 → `play_positional(0x43F, 0.9, 0x6D60, position, 1250, 2500)` (`func_800C4104`; not on `SoundWorld` yet: missing item), `mark_for_deletion` | none | – | – | – | – | the empty first update `func_8080000C_chtnthut` (dropped) |
| C13 | `func_808000B0_chtnthut`, `func_80800170` | – | `TARGET_DETONATE`: F2(−100, 75, 0); `EXPLODED`: F1; `set_exploder_radius(0x3C)`; `set_exploder_impact_sound(4)` (entry point 13); `keep_exploder_bones(hut_bones)`; `ParticleWorld::run_particle_script(none, position, `ExploderLocal::read(actor).centre`, scale, debris)`; `start_animation(2)`; `set_active(true)`; store 0x84; `ACTIVATED`: C8 with 0x84 | none | – | – | – | – | – |
| C14 | `func_8080000C_chtntminecelldoor`, `func_80800034`, `func_808000F4` | – | first: `set_tint_from_ambient`, `set_prop_flag`; `TARGET_DETONATE`: F2(100, 25, 0x28); `EXPLODED`: F1; `set_exploder_impact_sound(1)` (entry point 13); `set_exploder_radius(0x3C)`; store 0x85; `ACTIVATED`: C8 with 0x85 | none | – | – | – | – | [D] the first update; the extra copy of the exploder |
| C15 | the 4 getters: `chtntdetonator_entrypoint_0`, `chtntblockage_entrypoint_0`, `chtnthut_entrypoint_0`, `chtntminecelldoor_entrypoint_0` | – | – | none | – | – | – | descriptors; the cell door's update slot is 4a's `func_80102EC0` | – |

Thresholds for the trials (§9): the notice band (70 units, open both
ends), the frame's wrap at 14, the fuse's 0.5 (strict).

## 3. State

- **T1 `Detonator`** (local): words 0..2 `stand_point` (zero until the
  first drawn frame: a vector tested with `is_zero`, not an `Option`:
  the draw writes it every drawn frame).
- **Views (R-view):** the state (territory 15..10: `kind_state`/`set_kind_state`), the glow
  frame (+0x50: `Actor::target_pitch`) and the fuse timer (+0x58:
  `Actor::timer`), 4a's names on main; the partner
  (`Actor::partner`, +0x3C, `Option<MarkerId>`; P1-17: 4a's neutral
  field); the sound source (`Actor::loop_sound`, +0x5F, `Option<SourceId>`).
- **Content (K6):** `DetonatorData { fuse_loop, blast_sound, sparks,
  smoke, blockage_shots }`, `TntTargetsData { blockage_sound,
  blockage_debris, hut_debris, hut_bones }`: fields `tnt_detonator`,
  `tnt_targets` of `Content.interactables` (the cell door has no data).

## 4. Types

- T1 above (fixed). No new enum: the target is told apart by its actor
  id (`detonator::BLOCKAGE` 0x145, `MINE_CELL_DOOR` 0x14B, `HUT` 0x14A,
  `DETONATOR` 0x149, `THIRD_BLOCKAGE_VIEW` 0x2A3: named constants, K6).
- Flags: `targets::HUT_BLOWN_UP` (0x84), `mine_cell_door::BLOWN_UP`
  (0x85); the blockage's base 0x4C a private constant.
- The camera shot `Option<i32>` inside C6 (one test, O4).

## 5. Functions

| Id | Original(s) | Rust item | Kind | Contract row | fixed/preferred |
|---|---|---|---|---|---|
| F1 | `chtntdetonator_entrypoint_0` | `detonator::entry`/`info` | pub | C15 | fixed |
| F2 | `func_8080000C_chtntdetonator` | `detonator::first_update` | hook | C1 | fixed |
| F3 | `func_80800054_chtntdetonator` | `detonator::update` | hook | C2 | fixed |
| F4 | `func_80800148_chtntdetonator` | `detonator::draw` | draw hook | C3 | fixed |
| F5 | `func_8080021C_chtntdetonator` | `notice_player(world, actor)` | private | C4 | preferred |
| F6 | `func_808002D8_chtntdetonator` | `blast(world, actor)` | private | C5 | preferred |
| F7 | `func_808003C0_chtntdetonator`, `func_80800380_chtntdetonator` (merged) | `debris_bursts(world, actor)` | private | C5 | preferred |
| F8 | `func_80800400_chtntdetonator` | `detonator::on_message` | message hook | C6 | fixed |
| F9 | `func_80800588_chtntdetonator` | `fuse_sound(world, actor)` | private | C7 | preferred |
| F10 | `chtntdetonator_entrypoint_1` | `detonator::link_target(world, target, flag) -> bool` | pub (the targets call it) | C8 | fixed |
| F11 | – (NEW, R-lib) | `targets::fuse_burnt(world, actor) -> bool` | private | C9 | preferred |
| F12 | `chtntblockage_entrypoint_0` | `targets::blockage_entry`/`blockage_info` | pub | C15 | fixed |
| F13 | `func_8080000C_chtntblockage` | `targets::blockage_update` | hook | C10 | fixed |
| F14 | `func_80800088_chtntblockage` | `targets::blockage_first_update` | hook | C10 | fixed |
| F15 | `func_808000A8_chtntblockage` | `blockage_flag(world, actor) -> GameFlag` | private | C10 | preferred |
| F16 | `func_808000B8_chtntblockage` | `targets::blockage_on_message` | message hook | C11 | fixed |
| F17 | `func_80800184_chtntblockage` | `blockage_blown_up(world, actor)` | private | C11 | preferred |
| F18 | `chtnthut_entrypoint_0` | `targets::hut_entry`/`hut_info` | pub | C15 | fixed |
| – | `func_8080000C_chtnthut` | dropped (empty first update; `do_nothing`) | – | – | – |
| F19 | `func_80800014_chtnthut` | `targets::hut_update` | hook | C12 | fixed |
| F20 | `func_808000B0_chtnthut` | `targets::hut_on_message` | message hook | C13 | fixed |
| F21 | `func_80800170_chtnthut` | `hut_blown_up(world, actor)` | private | C13 | preferred |
| F22 | `chtntminecelldoor_entrypoint_0` | `mine_cell_door::entry`/`info` | pub | C15 | fixed |
| F23 | `func_8080000C_chtntminecelldoor` | `mine_cell_door::first_update` | hook | C14 | fixed |
| F24 | `func_80800034_chtntminecelldoor` | `mine_cell_door::on_message` | message hook | C14 | fixed |
| F25 | `func_808000F4_chtntminecelldoor` | `blown_up(world, actor)` | private | C14 | preferred |

## 6. The cut

| Module | File | Functions | C lines |
|---|---|---|---|
| `interactables::tnt::detonator` | `tnt/detonator.rs` | 11 | 273 |
| `interactables::tnt::targets` | `tnt/targets.rs` | 11 | 219 |
| `interactables::tnt_demolition::mine_cell_door` | `tnt_demolition/mine_cell_door.rs` | 4 | 96 |

The cell door keeps the mapping's path (`tnt_demolition`); its only link
to `tnt` is F10.

## 7. Idioms

- **F7 merge (preferred):** the two bursts are one helper that makes both
  calls in the original's order (smoke, then sparks); no parameter list.
- **F11 (R-lib):** the fuse statements are the same in the blockage and
  the hut; what follows them differs (a script, a positional sound).
- **F10's two tests** keep the original's operators: `≠ −1` in the flag
  branch, `≠ 0` in the link branch (a target exactly on a detonator, at
  distance 0, links none; not found, −1, reads the partner
  `target_nearest` left). Neither is changed (§9 trial).
- **Float bits in integer registers** (the scale, 1.5, the speeds, the
  dust scale): the port passes the floats.
- **The glow frame** is a float truncated to the sprite frame (O-rule:
  `as i32` toward zero).

## 8. Names

`tnt::detonator` (`Detonator`, `stand_point`, `notice_player`, `blast`,
`debris_bursts`, `fuse_sound`, `link_target`); `tnt::targets`
(`blockage_…`, `hut_…`, `fuse_burnt`, `HUT_BLOWN_UP`);
`tnt_demolition::mine_cell_door` (`BLOWN_UP`). Messages 5 and 6 are 4d
T1's `TARGET_DETONATE` and `TARGET_STAND_POINT`; the interrupt 0x42 is a
named constant beside the detonator (`DETONATOR_NEAR`, an `InterruptId`; main names no 0x42).

## 9. For the specification and the adapter

- **Oracle trials:** the notice band (inside, on the 70 boundary, the y
  band's ends); the frame wrap; `TARGET_DETONATE` for each target id and
  each blockage variant (row 2 with and without actor 0x2A3); the stand
  point zero and not; the link with the flag set and clear, with no
  detonator in range, a detonator at distance 0; each target's
  `EXPLODED` with a stub exploder (the setters' order); the fuse at
  exactly 0.5.
- **Assembly checks:** C1's missing `return`; C6's `set_vector` second
  argument; C10's and C14's first updates without the actor argument.
- **Adapter:** `Detonator`'s three words; the `…Data` references.

## 10. Considered and rejected

- **One target kind with a parameter row (R-param):** the three
  `EXPLODED` bodies differ in setters and order (O7), the blockage's flag
  is computed, the cell door has no fuse (N-16 leaves the choice here).
- **`Option<Vec3>` for the stand point:** the draw writes it each frame
  and the readers test zero twice; the vector is the state.
- **Two debris helpers** (one per original): same call shape back to
  back; merging keeps the order and halves the items.

## 11. Open questions

None of this unit's own. It uses Q-5a3-3 (the message names), Q-5a3-4
(the partner and the sound source as neutral accessors), Q-5a3-5
(the exploder's centre; on main `exploder::kind::ExploderLocal::read(actor).centre`, P2-31's `exploder_centre` was not made), Q-5a3-9 (the blockage shots' four
rows); all answered in `breakables.md` §11 (2026-12-12): P1-03, P1-17,
P2-31, P2-09.

## 12. Checks

- [x] All 26 functions read in full and listed once.
- [x] Contract complete; the stop point of `target_nearest` noted (C8).
- [x] Thresholds listed (notice band, frame, fuse) and in §9.
- [x] Tables as ROM references (the shots, the bones, the sounds).
- [x] O4: the shot and the target are `Option` with one test; the
      message-5 target panics (D1).
- [x] No `&mut` output; no stop-point exception.
- [x] No duplicate type (grepped the snapshot and round-1 scratch
      crates for `Detonator`, `fuse_burnt`, `link_target`).
- [x] One representation per concept; names without positions.
- [x] No original over 80 lines; no signature over seven parameters.
- [x] No bodies, formulas, quoted C, initialised values.
- [x] Declarations compile (`cargo check`, 0 errors, 0 warnings).

## Decision round 5a (2026-12-19, provisional)

Decided provisionally by the coordinator (the author's rule of 2026-12-19); rows in `claude-workspace/wave5/coord/plancheck/DECISIONS_5A_DRAFT.md`. Where this section and the text above differ, this section holds.

- **Order (D-W5-33).** Before this unit: U1, PS-2.
- **M2 (D-W5-19).** The positional sound with volume and range (listener mode 2) is PS-2's `SoundWorld::play_positional_sound_muffled_underwater`; M1 as in `breakables.md`.
- **Flag names (D-W5-8, D-W5-9).** PS-1 (a pre-step before the group units) adds the neutral accessors by storage: lifecycle bit 20 `LifecycleFlags::kind_latch`, bit 19 `kind_latch_2` (main's `ambient_alternate` and `loop_volume_raised` become the effects kinds' private views), bit 24 `lifecycle_bit_24`, bits 28..27 the setter `set_controller`; ids bits 8..0 `ActorIds::kind_value` (no longer K0c's); presentation bits 23..20 `PresentationFlags::kind_index`, bit 2 `presentation_bit_2`; behaviour bit 29 `BehaviourFlags::kind_behaviour_bit_29`; the marker word +0x28 bits 12 and 13 `marker_bit_12`, `marker_bit_13`; the marker +0x18 bits 20..17 `contact_kind` (each with its setter). Where this plan calls one of them "not on main", "missing", "W-3" or "K0c adds it", PS-1 holds; each kind wraps the accessor in its private view by meaning. Bits main names after a framework decider keep main's name (territory 17 `cutscene_only`, behaviour 30 `talk_latched`, lifecycle 16 `visible`); the kind's view wraps them.
- **Message 0x0B (D-W5-10).** `Message::SHOT_END`, added by PS-1 (with `pod.rs`'s literal and `heal.rs`'s local `CANCEL` pointed at it). Where this plan says it is not in the catalogue, PS-1 holds.
- **Shared up-calls (D-W5-19).** PS-2 adds to the owner traits, with the stubs of every implementor: `SoundWorld::{set_default_sound, set_default_volume, set_default_pitch, play_sound_list, play_sound_with_pitch_and_volume, play_packed_sound, play_packed_positional_sound, play_sound_script, play_positional_sound_muffled, play_positional_sound_muffled_underwater, set_source_position, set_source_audible_range, stop_source}`, `ModelRenderWorld::{set_extra_scale, set_fade_color}`, `ViewWorld::{current_view_rotation, current_view_sees_sphere}`, `SessionWorld::unlock_frontend_entry`, and 5d-1's `tannoy::announce` with `TannoyWorld` (D-W5-20). Where this plan calls one of them missing, plans an R-up for it in this unit, or names it as if it were on main, PS-2 holds and this unit uses PS-2's name.
