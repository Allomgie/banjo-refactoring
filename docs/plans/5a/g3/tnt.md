# Unit plan 5a-3 U2: the TNT detonator and its targets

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
| C4 | `func_8080021C_chtntdetonator` | r stand point | transformation = 15, stand point not zero, `player_sense_position`, `distance_squared_xz` < 4900, stand y − 50 < player y < stand y + 140 → `send_interrupt_from(0x42, own marker)` | none | – | – | – | – | – |
| C5 | `func_808002D8_chtntdetonator`, `func_808003C0`, `func_80800380` | – | point = position, y + 270; `create_from_script(point, none, 1.5, 1, explosion_script)`; debris (15, smoke) then (12, sparks) at the position with the scale; `play_script(position, blast)`; `start_shake_at(0, 30, 0.9, position)`; `rumble(0, 3, 0.25)` | none | the scale and 1.5 passed as float bits in integer registers | – | – | – | – |
| C6 | `func_80800400_chtntdetonator` | – | `TARGET_DETONATE`: target := partner's actor (none: **panic**, D1, DEVIATIONS); shot by its id: blockage → `blockage_shots[variant − 0x32]` (Q-5a3-9), cell door → 0, hut → 0x41, other → none; a shot: tracked := none, or for blockage row 2 the marker of `first_of_id(0x2A3)`; `main_enter_pod_with_node_camera(own, tracked, shot, 0x10)`; then `play_animation(2)`, `reset_activity_radius(true)`; `TARGET_STAND_POINT`: `set_vector(stand point, or the position when it is zero)` | none | – | – | blockage variants 0x32..0x35 | – | the second argument the C passes to `set_vector` (assembly check) |
| C7 | `func_80800588_chtntdetonator` | r state, sound source | state 2, or the source ≠ 0 → `update_loop_sound(position, state = 2, fuse_loop)` | none | – | – | – | – | – |
| C8 | `chtntdetonator_entrypoint_1` | w partner (of the target), w partner (of the detonator) | flag set: `target_nearest(target, 0x149, 800)` ≠ −1 → `mark_marker_for_deletion(partner)`; `mark_for_deletion(target)` → false; else `target_nearest` ≠ 0 → detonator := partner's actor; some → its partner := the target's marker; → true | `target_nearest`'s (distance 2^31) | – | – | the flag a `GameFlag` | – | – |
| C9 | `fuse_burnt` (NEW, the inline statements of C10 and C13) | r state, rw timer (+0x58) | state 2: timer += delta; true when > 0.5 | none | – | – | – | – | – |
| C10 | `func_8080000C_chtntblockage`, `func_80800088`, `func_808000A8` | r variant | update: C9 → `play_script(position, blockage_sound)`, `mark_for_deletion`; first: `set_tint_from_ambient`; flag = variant + 0x4C | none | – | – | variant 0..511 | – | [D] the first update passes the actor in the register only; the update's extra argument to `play_script` |
| C11 | `func_808000B8_chtntblockage`, `func_80800184` | – | `TARGET_DETONATE`: F2(−300, −110, 0); `EXPLODED`: F1; radius 0x32; speed (1200, 1400); max bounces 4; dust (1, 1.2); `run_script(none, position, exploder_centre (4d L5, P2-31), scale, debris)`; store the flag; `start_animation(2)`; `set_active(true)`; `ACTIVATED`: C8 with the flag | none | speed and dust scale passed as float bits | – | – | – | – |
| C12 | `func_80800014_chtnthut` | – | C9 → `play_positional(0x43F, 0.9, 0x6D60, position, 1250, 2500)`, `mark_for_deletion` | none | – | – | – | – | – |
| C13 | `func_808000B0_chtnthut`, `func_80800170` | – | `TARGET_DETONATE`: F2(−100, 75, 0); `EXPLODED`: F1; radius 0x3C; max bounces 4; `keep_exploder_bones(hut_bones)`; `run_script(none, position, exploder_centre, scale, debris)`; `start_animation(2)`; `set_active(true)`; store 0x84; `ACTIVATED`: C8 with 0x84 | none | – | – | – | – | – |
| C14 | `func_8080000C_chtntminecelldoor`, `func_80800034`, `func_808000F4` | – | first: `set_tint_from_ambient`, `set_prop_flag`; `TARGET_DETONATE`: F2(100, 25, 0x28); `EXPLODED`: F1; max bounces 1; radius 0x3C; store 0x85; `ACTIVATED`: C8 with 0x85 | none | – | – | – | – | [D] the first update; the extra copy of the exploder |
| C15 | the 4 getters | – | – | none | – | – | – | descriptors; the cell door's update slot is 4a's `func_80102EC0` | – |

Thresholds for the trials (§9): the notice band (70 units, open both
ends), the frame's wrap at 14, the fuse's 0.5 (strict).

## 3. State

- **T1 `Detonator`** (local): words 0..2 `stand_point` (zero until the
  first drawn frame: a vector tested with `is_zero`, not an `Option`:
  the draw writes it every drawn frame).
- **Views (R-view):** the state (territory 15..10), the glow frame
  (+0x50) and the fuse timer (+0x58) under 4a §3 T1's names; the partner
  (`ActorBits::partner`, Q-5a3-4 stand-in: 4a has the field +0x3C as
  `Option<MarkerId>`; P1-17: 4a's neutral accessors); the sound source byte.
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
named constant beside the detonator (`DETONATOR_NEAR`).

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
(`exploder_centre`, DEMAND on 4d L5), Q-5a3-9 (the blockage shots' four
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
