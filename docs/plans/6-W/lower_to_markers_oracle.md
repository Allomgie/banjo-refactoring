# Plan: PL-3, an oracle entry for `lower_to_markers`, and the case-loaded `World` (`port_tests`; decomp `dd255b2`)

The group's progress note, cut and open questions are in `world.md`.

## 1. Summary

`func_8011458C` (`subsystems::camera::clip_planes::lower_to_markers`,
4b-3 F41) is unit-tested only: its inputs are the framework's own state
(the cubes' props, the markers, the actors, the respawn records) and a
model's bounds, which no stub-based test world could serve from a case
(D-4b-11). PL-3: once the concrete `World` exists, give it an oracle
entry that loads that state from the case's memory.

This unit writes the piece W7 needs too: the **case-loaded `World`**, a
`World::blank` whose states are read from the case's memory by the
existing per-module adapters' readers, so that a function runs over the
concrete `World` with every callee real on both sides. PL-3 is its first
user and its pilot (one function, a bounded state).

## 2. Contract (ids C-C…)

| Id | Original (callers) | Reads / writes | Calls, in order | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C-C1 | `func_8011458C` (`func_80114774`, `near_from_surroundings`, F42) | r the cubes around the position and the outside cube, their props, the markers, the actors, the respawn records, the models' bounds, the view; r/w `nearest` | per cube, per prop: the flag tests, the marker's actor and model, the actor's bit 14, delete mark and respawn cycle, `bounds` (4a), `func_801143A4` (`lower_to_sphere`, F38), which reads the view | none drawn: the port's panics (as `bounds`; the array of cube props missing) are invariants the case always holds (the array exists, a marker with a model has its model object) | `nearest` stored as computed; 0 on a negative; at least 25 when any sphere lowered it | none | a view, a position and `nearest` from the case (§9) | the case-loaded `World` (F-C1); `nearest` as an `f32` out-word | – |

Every callee runs for real on both sides (`allow`), none is stubbed: the
port's side cannot stub a call of the concrete `World` (its forwarding
reaches the ported function), so the original's side may not either.

## 3. State

| Symbol | Class | Becomes (read by F-C1 into) |
|---|---|---|
| the cube grid and the cubes' prop ranges | game state | `World::spatial` (`GridWorld`), the props in `World::framework.props` |
| the marker pool | game state | `World::framework.markers` |
| the actor array | game state | `World::framework.actors` |
| the respawn records (`D_80136F00`, live `RespawnRecords`) | game state | `World::framework.respawns` |
| the models' data `bounds` reads | asset | the asset cache of `World::assets` (the case's model objects) |
| the view (`ViewHandle`'s record) | game state | `World::render` (split screen) / `World::cameras` |

## 4. Types (ids T-C…)

```rust
// mips-runner/port_tests/src/case_world.rs
pub struct CaseWorld { pub world: bt_game::world::World }        // T-C1 [preferred]
pub trait StateReader {                                          // T-C2 [preferred]
    /// Reads one state of the world from the case's memory (the module's adapter's reading).
    fn read_into(machine: &Machine, world: &mut bt_game::world::World);
    /// Writes it back for the comparison after the run.
    fn write_from(world: &bt_game::world::World, machine: &mut Machine);
}
```

One `StateReader` per state the case covers (framework parts, grid,
views, asset cache), each a thin wrapper over the reader that the
module's oracle adapter already has (stage F's `actors_framework_array::
model`, the grid's, the views'). Q-6W-14 asks whether these readers move
to a shared module.

## 5. Functions (ids F-C…)

| Id | Item | What | |
|---|---|---|---|
| F-C1 | `CaseWorld::from_case(machine: &Machine, readers: &[…]) -> CaseWorld` | `World::blank(Box::new(QuietHost))`, then each reader | fixed |
| F-C2 | spec `verification/specs/bt_game_core/subsystems/camera/clip_planes_markers.toml` | the entry `func_8011458C`, `allow` = every callee (C-C1), no stubs | fixed |
| F-C3 | test `port_tests/tests/camera_clip_planes_markers.rs` | builds the case's arrays (as `actors_framework_manager.rs` builds stage F's), runs both sides, compares the return value, `nearest` and the written-back states | fixed |
| F-C4 | the unit tests of `lower_to_markers` (`clip_planes.rs` `marker_tests`) | stay (they cover the branches the random case reaches rarely) | fixed |

## 6. The cut

`port_tests/src/case_world.rs` (T-C1, T-C2, F-C1), the spec, the test.
`port_tests/Cargo.toml` gains `bt_game` (shared with W5, W7).

## 7. Idioms

- **The case-loaded `World` is filled, never constructed from the ROM:**
  `World::blank` (W1 F-W2) and readers; no ROM tables are needed by this
  function.

## 8. Names

| Id | Word | Meaning | |
|---|---|---|---|
| N-C1 | case-loaded world | a `World::blank` filled from a case (F-C1) | preferred |
| N-C2 | state reader | one state's read and write-back (T-C2) | preferred |

## 9. For the specification and the adapter

- **The arrays:** as stage F's manager case (`actors_framework_manager.rs`):
  zero to six actors with markers and props of their own; the props laid
  into two to four cubes around the position and the outside cube; per
  prop the flags drawn so that each of enabled / marker / solid is set in
  about half; per marker an actor link in three quarters and a model of
  0, all ones, or a model object in the case; per actor bit 14 in half,
  the delete mark in a quarter, a respawn record in a quarter with the
  record in its cycle in half of those.
- **Bands and specials** (brief §7): `nearest`'s floor 25 (specials 25,
  25 ± one ulp, 24.5, 25.5 for the incoming `nearest` and spheres whose
  distance lands there); the sign test (a sphere whose distance is just
  below and just above 0); the 0.8 share of the radius; `distance <
  nearest` (equal, one ulp below, one above). The view's position and
  forward are fixed per case file so that spheres fall in front of the
  view: a specification file of its own with the view near the props
  (as `draw_shrunk.toml`), beside one with the view drawn at random.
- **Stubs:** none (C-C1). If a callee touches state no reader covers
  (found when the spec runs), the reader is added or the callee is
  reported; it is not stubbed.

## 10. Considered and rejected

- **A hand-written test world with stubs** (the usual adapter): the
  original's callees would be stubbed while the port's ran for real, so
  the composition PL-3 asks for is not compared (and the unit tests
  already cover the function alone).
- **Stubbing `bounds` on both sides:** the concrete `World` cannot stub.

## 11. Open questions

- **Q-6W-14 (the readers).** The per-module adapters each read their
  state into their own test world. Options: (a) W6 moves each reader it
  needs into a shared `port_tests::state` module (a refactor of existing
  test files; the old tests then call the shared reader); (b) W6 copies
  the readers into `case_world.rs`. Recommendation: (a) (one reading per
  state, which W7 needs for many more states). Meanwhile: (a) for the
  framework's arrays only.
  **Answered (2026-12-19):** (a), a shared `port_tests::state` module.

## 12. Checks

- [x] PL-3, D-4b-11 and the live `lower_to_markers`, `lower_to_sphere`
      read; the manager test's array building read.
- [x] Contract with stop points and wraps; bands with specials.
- [–] Declarations: port_tests' types, not compiled here.
- Not checked: which existing adapters already read the grid, the views
  and the asset cache's models into live types (the porter finds them;
  a missing one is written by W6).
