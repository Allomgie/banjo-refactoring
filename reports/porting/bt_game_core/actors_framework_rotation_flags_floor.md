## Findings: bt_game_core::actors::framework::{rotation, body, kind, floor} (from core2/1EDC070.c, 1EDC7B0.c, 1EDDC40.c; wave 4a, step K0-g1)

Specification: `rotation_flags_floor.toml`, `rotation_flags_floor_sync.toml` (same directory). Adapter: `port_tests/src/actors_framework_rotation_flags_floor.rs`, oracle test `port_tests/tests/actors_framework_rotation_flags_floor.rs`.

### Functions ported and compared

| Original | Rust | Cases | Traps | Mismatches | Cases, traps and notes |
|---|---|---|---|---|---|
| `func_80102780` | `Actor::rotation_angles` | 400 | 0 | 0 |  |
| `func_8010279C` | `Actor::set_rotation` | 409 | 75 | 0 | 1e12 and NaN stop (the stores before it are made) |
| `func_80102924` | `Actor::set_target_yaw` | 409 | 18 | 0 |  |
| `func_80102A04` | `Actor::stepped_angle` | 792 | 217 | 0 | angles 50 apart, equal, a turn apart; steps 0, 1, 5, 50, +-2^31 |
| `func_80102BF8` | `turn_yaw` | 427 | 37 | 0 |  |
| `func_80102CF4` | `Actor::facing_target` | 408 | 42 | 0 |  |
| `func_80102D78` | `yaw_towards` | 410 | 0 | 0 |  |
| `func_80102FA0` | `KindFlags::has` | 409 | 0 | 0 |  |
| `func_80102FDC` | `Actor::set_scale` | 405 | 0 | 0 |  |
| `func_80103110` | `Actor::set_active` | 400 | 0 | 0 |  |
| `func_801043D8` | `FloorRecords::of_actor` | 400 | 0 | 0 |  |
| `func_80104410` | `FloorRecords::of_actor_or_spare` | 400 | 0 | 0 |  |
| `func_80104460` | `acquire_floor` | 400 | 0 | 0 | free slots and a full pool (growth by ten slots) |
| `func_80104504` | `release_floor` | 400 | 0 | 0 |  |
| `func_8010486C` | `FloorRecord::set_normal` | 413 | 43 | 0 |  |
| `func_801048E4` | `FloorRecord::normal` | 400 | 0 | 0 |  |
| `func_80104958` | `FloorRecord::set_vertices` | 400 | 108 | 0 |  |
| `func_80104D80` | `brightened` | 430 | 0 | 0 |  |
| `func_80104E24` | `clamped` | 400 | 0 | 0 |  |
| `func_80105390` | `grey` | 400 | 0 | 0 |  |
| `func_80103014` | `sync_marker_rotation` | 400 | 36 | 0 | the marker is a slot of the pool; cube kept or moved |

(`traps` are the cases the original ends in a float-to-int stop and the port in the matching panic.)

### Deviations from the plan

| Plan id | What was done instead | Why | Evidence |
|---|---|---|---|
| `g1/rotation_flags_floor.md` F57 (`turn_yaw(factor, max_step, dead_zone)`), F48 | `turn_yaw(factor, dead_zone, max_step)` in the original's argument order | the original passes its second argument as the fourth of `func_800F1FF0` (`turn_towards_damped(current, target, factor, dead_zone, max_step)`): that is the dead zone; the plan's names are in the other order | the C of `func_80102BF8` and `bt_core::math::angle::turn_towards_damped`; the oracle (a swap would differ) |
| `g1/rotation_flags_floor.md` F20, F21, F19 (`floor_tint` helper) | not added | its users (`func_801045AC`, `func_80104780`, `func_80105010`) are K1's | the K0 table |
| `g1/rotation_flags_floor.md` 6 (`rotation.rs`: "the four world functions below it") | `turn_yaw` and `yaw_towards` only | the others (`turn_towards_and_animate`, `turn_randomly`, `align_to_floor`) are K1's | the K0 table |

### C lookups

| Function | Kind | What the C showed that the plan did not say |
|---|---|---|
| `func_80102780`, `func_80102CF4`, `func_80102D78` | [D] site | no return / the callee's result / the second register passed on |
| `func_8010279C`, `func_80102924`, `func_80102A04`, `func_80102BF8`, `func_80102BAC` | plan unclear (argument order, the step's types) | the order of `func_800F1FF0`'s arguments (a deviation above); `func_80102A04`'s step is an int compared as a float, negated as an int |
| `func_80102FA0`, `func_80102FDC`, `func_80103014`, `func_80103110` | plan unclear | bit 31 selects the word; the scale is word 14; `func_800EC124(position, marker, rotation)`; the byte +0x7E bit 6 is activity bit 14 |
| `func_801043D8` to `func_80105390` (the floor records), `func_801049B4` (for context) | plan unclear (the formulas) | the pool functions; `func_8010486C` converts per component and truncates to a byte; `func_80104D80`: `scale = 1 - amount * 0.00390625`, `c * scale + amount`; `func_80105390`: the sum of the three ints divided by 3.0f |

### Findings

- **[D]** The plan's names of the damped turn's parameters are in the other order from the original's (a deviation above;
  DECOMP_NOTES).
- **[E]** The record's first two bytes of the packed normal are the free list's link in the original while the slot is free; the
  port keeps the link beside the record (`floor.rs` module doc). The adapter overlays the link on the head and on the free slots.
- **[G, latent]** `func_801043D8`, `func_80104410`, `func_80104504` with an id beyond the pool: the port panics ("floor record N lies
  beyond the pool of M slots"), DEVIATIONS §1 (glitch candidate).
- **[A]** The original crashes (a NULL pool) where the port panics ("the floor pool exists", "the animation pool exists"): the
  oracle cannot compare a bad-address stop with a panic, so the cases keep the pools; unit tests cover the panics.
- **[Q, B-10]** Five functions diverge for angles just above the smallest normal float (DEVIATIONS §5): `b10` is off for them with the
  reason in the specification; `facing_target` and `yaw_towards` need no switch.
- **[A]** The step's `bool`/`i32` narrowings (O1/O5): `Actor::set_active(bool)` (the original tests an int), `stepped_angle`'s step is an `i32`.

### The bridge (stage F) and the shared files

- **PendingFramework** (`world.rs`): the methods `sync_marker` (`func_80103014`) and `release_floor`
  (`func_80104504`) are removed (two doc-and-signature blocks).
- **Stage F's call sites:** `manager.rs` `release_components` (`world.release_floor(actor)` is
  `release_floor(world.framework_mut(), actor)`) and `update_actor` (`world.sync_marker(index)` is
  `sync_marker_rotation(world, index)`); the bounds of `update` and `update_actor` gain `SpatialWorld +
  TriggerWorld + EngineWorld` (the bounds of `markers::place`). The unit-test worlds of `manager.rs` and
  `markers.rs` lose the two methods (`manager.rs` gains the grid, props and triggers `update` now needs).
- **Stage F's specifications:** `manager.toml` runs `func_80103014` (with `func_800EC124`, `func_800EC0EC`,
  `func_800EC058`, `func_800EC030`, `func_800EE904`) and `func_80104504` (with `freelist_erase`) under
  `allow` instead of as stubs; the cube grid and the triggers stay stubs (`func_800BD97C` answers the
  markers' cube 0, `func_800CDFD0`). The test gives the actors no floor record and the markers cube 0 in the
  grid; the moves between cubes and the release of a record are compared in `markers.toml` and
  `rotation_flags_floor*.toml`. The adapters of `markers` and `manager` lose the two methods; the manager's
  gains `TriggerWorld`, the props of the case and `cube_id_at`.
- **Stage F's four oracle tests** (array, messages, markers, manager): 0 mismatches in every function (4800,
  4400, 14000 and 9200 cases).
- **Other shared files touched (and why):** `kind.rs` (`KindFlags::has`, the step's), `state.rs` (the
  `doc(alias)` of the merged accessors), `animation.rs` (cut into `animation/{pool,playback,posing,shared}.rs`).
  In the runner: `render_animation.rs` (nine items made `pub(crate)` for the animation adapter), `lib.rs` (the
  `pub mod` lines). No other shared file.

### Narrowed domains and glitch candidates (this report's plan)

- Narrowed to `bool` (O1/O5, no panic: the type holds the callers' values): `Actor::set_active(set)`.
- Glitch candidate with a panic message and a DEVIATIONS row: the floor pool's out-of-range id (above).
