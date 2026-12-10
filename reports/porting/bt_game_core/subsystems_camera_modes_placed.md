# Port report: `subsystems::camera::modes` (L1, unit l1/modes_placed)

## Wave 4d unit l1/modes_placed: the placed camera modes (`overlays/nc/ba/{dolly, fixpos, jig, pan, pivot, spiral, string, target, waypoint}.c`, `overlays/ch/camwaypoint.c`)

Worker w6, session W4_P03. Status: **39 of 39 functions ported and verified** in
`crates/bt-game-core/src/subsystems/camera/modes/{dolly, fixed_position, jiggy_jig, pan, pivot, spiral, string, target, waypoint}.rs`
and the helper module `modes.rs`. The TUs `dolly.c`, `fixpos.c`, `jig.c`, `pan.c`, `pivot.c`, `spiral.c`, `target.c`,
`waypoint.c` and `camwaypoint.c` are complete; `string.c` contributes `ncbastring_entrypoint_3` and `_4` (its enter, `_1`, is the
ledge's, unit l1/modes). Nine size functions (`*_entrypoint_0`, D-20) and ten 32-byte forwards of the dynamic camera's focus
(`func_80800008_*`, `func_80800028_*`, `func_80800058_*`, `func_8080007C_*`; merged, as the plan says) have no Rust function.

### Per function: cases, traps, mismatches (oracle run w6-o0038, plain; w6-o0039, B-10)

| Original | Rust item | Specification | Cases | Traps | Mismatches |
|---|---|---|---|---|---|
| `func_8080000C_chcamwaypoint` | `waypoint::waypoint_first_update` | modes_camwaypoint.toml | 3000 | 0 | 0 |
| `func_8080005C_chcamwaypoint` | `waypoint::waypoint_update` | modes_camwaypoint.toml | 3000 | 0 | 0 |
| `chcamwaypoint_entrypoint_0` | `waypoint_kind` | modes_camwaypoint_descriptor.toml | 20 | 0 | 0 |
| `ncbadolly_entrypoint_1` | `dolly::enter` | modes_dolly.toml | 3000 | 0 | 0 |
| `ncbadolly_entrypoint_2` | `empty_hook` | modes_dolly.toml | 3000 | 0 | 0 |
| `ncbadolly_entrypoint_3` | `dolly::update` | modes_dolly.toml | 3000 | 0 | 0 |
| `ncbadolly_entrypoint_4` | `dolly::start` | modes_dolly.toml | 3002 | 0 | 0 |
| `func_8080003C_ncbafixpos` | `fixed_position::player_height` | modes_fixpos.toml | 3000 | 0 | 0 |
| `ncbafixpos_entrypoint_1` | `fixed_position::enter` | modes_fixpos.toml | 3000 | 0 | 0 |
| `ncbafixpos_entrypoint_2` | `empty_hook` | modes_fixpos.toml | 3000 | 0 | 0 |
| `ncbafixpos_entrypoint_3` | `fixed_position::update` | modes_fixpos.toml | 3000 | 0 | 0 |
| `ncbafixpos_entrypoint_4` | `fixed_position::start` | modes_fixpos.toml | 3002 | 0 | 0 |
| `ncbajig_entrypoint_1` | `jiggy_jig::enter` | modes_jig.toml | 3000 | 0 | 0 |
| `ncbajig_entrypoint_2` | `empty_hook` | modes_jig.toml | 3000 | 0 | 0 |
| `ncbajig_entrypoint_3` | `jiggy_jig::update` | modes_jig.toml | 3000 | 0 | 0 |
| `func_80800048_ncbapan` | `pan::keep_yaw` | modes_pan.toml | 3000 | 0 | 0 |
| `ncbapan_entrypoint_1` | `pan::enter` | modes_pan.toml | 3000 | 0 | 0 |
| `ncbapan_entrypoint_2` | `empty_hook` | modes_pan.toml | 3000 | 0 | 0 |
| `ncbapan_entrypoint_3` | `pan::update` | modes_pan.toml | 3000 | 0 | 0 |
| `ncbapivot_entrypoint_1` | `pivot::enter` | modes_pivot.toml | 3000 | 0 | 0 |
| `ncbapivot_entrypoint_2` | `empty_hook` | modes_pivot.toml | 3000 | 0 | 0 |
| `ncbapivot_entrypoint_3` | `pivot::update` | modes_pivot.toml | 3000 | 0 | 0 |
| `ncbaspiral_entrypoint_1` | `spiral::enter` | modes_spiral.toml | 3000 | 0 | 0 |
| `ncbaspiral_entrypoint_2` | `empty_hook` | modes_spiral.toml | 3000 | 0 | 0 |
| `ncbaspiral_entrypoint_3` | `spiral::update` | modes_spiral.toml | 3000 | 0 | 0 |
| `ncbaspiral_entrypoint_4` | `spiral::set_centre` | modes_spiral.toml | 3007 | 0 | 0 |
| `ncbaspiral_entrypoint_5` | `spiral::start` | modes_spiral.toml | 3003 | 0 | 0 |
| `ncbastring_entrypoint_2` | `empty_hook` | modes_string_rest.toml | 3000 | 0 | 0 |
| `ncbastring_entrypoint_3` | `string::update` | modes_string_rest.toml | 3000 | 0 | 0 |
| `ncbastring_entrypoint_4` | `string::update_distance` | modes_string_rest.toml | 3000 | 0 | 0 |
| `func_80800008_ncbatarget` | `target::look_point` | modes_target.toml | 3007 | 0 | 0 |
| `ncbatarget_entrypoint_1` | `target::enter` | modes_target.toml | 3000 | 0 | 0 |
| `ncbatarget_entrypoint_2` | `empty_hook` | modes_target.toml | 3000 | 0 | 0 |
| `ncbatarget_entrypoint_3` | `target::update` | modes_target.toml | 3000 | 0 | 0 |
| `ncbatarget_entrypoint_4` | `target::set_blend` | modes_target.toml | 3009 | 0 | 0 |
| `ncbatarget_entrypoint_5` | `target::set_point` | modes_target.toml | 3007 | 0 | 0 |
| `ncbawaypoint_entrypoint_1` | `waypoint::clear` | modes_waypoint.toml | 3000 | 0 | 0 |
| `ncbawaypoint_entrypoint_2` | `waypoint::add` | modes_waypoint.toml | 3392 | 0 | 0 |
| `ncbawaypoint_entrypoint_3` | `waypoint::route` | modes_waypoint.toml | 3001 | 0 | 0 |

### Deviations from the plan

- **D1: `PlacedModeWorld` (narrow trait, in `modes.rs`).** The node database (flags, target, springs, near/far of the volume's node, the
  first prop of an id near a point and its place) is one narrow trait of `modes.rs`; unit l1/node_db's functions answer
  it at integration (the oracle's adapter, `subsystems_camera_modes_placed`, answers the original's getters). `ModePlayerWorld`
  gained `player_floor_height` (`func_800F5628`) and `player_in_water` (`func_800F71D4`) for `fixed_position::player_height`; the
  trait methods the wider traits have (`PartyWorld::floor_height_of`, `PlayerWorld::water_byte_of`) are unreachable stubs in the
  shared `K1aWorld`, which is why they are narrow here.
- **D2: `WaypointRoute` is retired.** The swim camera (unit l1/modes) called the routing over a narrow trait because this unit
  was not on main; `swim::update` now calls `waypoint::route` and the trait and its adapter impl are removed. The swim
  specification loads the waypoint overlay (`overlays = ["ncbawaypoint"]`) and has the full list layout; `_ncbawaypoint_entrypoint_3`
  is no longer a stub there.
- **D3: the waypoint list is a type with methods** (`WaypointList::{clear, add, route}`, pure, six unit tests); the free functions
  `waypoint::{clear, add, route}` are the aliased ones that fetch the camera's component.
- **D4: helpers with unit tests**: `DollyCamera::keep_distance`, `StringCamera::hold`, `TargetModeCamera::look_point`,
  `placed::node_field` (the panic of rows V12).
- **D5: `K1aWorld` got a field `placed`** (what the adapter of the placed modes reads and writes: the components, the prop, the
  string flag, the controller flag) and answers `player_position` and the controller's mode.

### C lookups (where the C text differs from the plan; the C wins)

- Differences found against the plan: the pan's and jig's avoidance end is by yaw
  (`by_yaw`), not by position; `pivot::update` reads the yaw offset through `func_801125E8` before the follow; the string
  mode's `update_distance` is written by the enter's twin (`ncbastring_entrypoint_4`) and is run for real by the string spec
  (the `report_distance` of the ledge is the same function).
- The camera waypoint actor's id is `0x1DD` (the descriptor starts `0x015801DD`); its mode check compares the main camera's
  controller mode with 2.

### Findings

- The spiral prop stub in the specification returns a non-null object: the original returns early for a NULL prop where the
  port panics (row V13), so the panic is not oracle-covered; it is unit-test-free too (needs a `ModeWorld` test world, which the
  crate does not have).

### Glitch candidates and narrowed domains

- **V12** (`dolly::start`, `fixed_position::start`, `spiral::start`): a node without the field the start reads. Port: panic
  "`<mode>` start: node without `<field>`". Latent by code: the volume dispatch calls each start only for the node kind that has
  the fields.
- **V13** (`spiral::start`): no centre prop near the player. Port: "spiral start: no centre prop". The original reads through
  NULL.
- **V14** (`waypoint::waypoint_update`): no main camera. Port: "camera waypoint: no main camera". The original reads the
  mode through NULL.
- **B-10.** Differences explained by values just above the smallest normal float: pan update 22 of 22, pivot update 14 of 14,
  spiral update 19 of 19, string update 28 of 28, target update 6 of 6, `waypoint::route` 22 of 22 (swim update 21 of 21,
  unit l1/modes); dolly, fixed-position and jig differ in no case. Rows in `deviations_sec5.md`.

### Declarations

New types: `DollyCamera`, `FixedPositionCamera`, `JigCamera`, `PanCamera`, `SpiralCamera`, `StringCamera`, `TargetModeCamera`,
`Waypoint`, `WaypointList`, `WaypointPlane` (the first eight and `WaypointList` replace the provisional declarations of
`dynamic.rs`, which re-exports them); trait `PlacedModeWorld`; helper `node_field`; `modes::PlacedModeWorld` lives in modes.rs. Fragments: `mapping.toml` (ten TUs and the
swim note), `types.toml`, `deviations.md` (V12 to V14), `deviations_sec5.md`, `lib_rs.txt`.

### Deferred

None.

### Helpers

`subsystems_camera_modes_placed` (the adapter's `PlacedModeWorld` impl for `K1aWorld`: components, prop, node reads; no `SPEC`),
`subsystems_camera_camwaypoint` (`SPEC`, `SPEC_DESCRIPTOR`, `SPECS`, `candidate`), the `SPEC_*` constants of the nine new
specifications in `subsystems_camera_modes`, `scripts/make_specs.py` (generates the specifications from the ledge header),
`scripts/diffmm.py`, `scripts/make_mutants.py`. Shared edits: `K1aWorld` (`placed`, `player_position`, `camera_of`),
`subsystems_camera_k1b` (`read_waypoints`/`write_waypoints`), `subsystems_camera_k1b_world` (`select_node`, `node_position`,
`node_number`, `update_string_distance`), `modes_swim.toml`, `swim.rs`, `modes.rs` (`WaypointRoute` removed, `ModePlayerWorld` +2, `empty_hook` +8 aliases: the `_entrypoint_2` hooks of dolly, fixpos, jig, pan, pivot, spiral, string and target, at the coordinator's request). The mode table `D_801247A0` is ROM content and has no Rust table, so there is no row to compare with `fn_addr_eq` and no swapped-pointer mutant for these hooks (as for unit l1/modes's ten).

### Unit tests

`modes.rs`: `node_field` (3), `yaw_or_zero` (1); `dolly.rs`: `keep_distance` (2); `string.rs`: `hold` (3), `is_beyond_both` (1); `target.rs`: `look_point` (1);
`waypoint.rs`: `WaypointList` (6); the descriptor's hooks are compared with `fn_addr_eq` in the oracle test
`the_camera_waypoint_descriptor_matches_the_original`.

### Oracle and gate runs

Oracle runs: tickets w6-o0021 to w6-o0043 (23). The earlier ones failed on specification errors (own-overlay names in the
allow lists, missing layouts, stubs not named, the roll component) and on the B-10 subnormal values of the route; a spec
fix after the first gate (the sweep of `i20` loads only a spec's `overlay`, so four specs use the `overlays` list) and the move of `placed.rs` into `modes.rs` were rerun; the last
two (o0042 plain: 12 tests, 42 entries, 0 mismatches; o0043 B-10: 10 tests) pass on the final sources. The gate result is in
the final message to the coordinator.

### Mutation check

Round 1 (w6-0002 to w6-0004, the generated job `scripts/mutants.toml`, 171 mutants of `scripts/make_mutants.py` incl. 18 by hand, run in three chunks of 57
by `--only`; the first attempt w6-0001 as one job was cancelled at 12/171 because its ETA was 46 min): 152 caught (3 of them by the unit tests,
1 by a panic), 7 + 4 + 0 survived or were rejected, 4 build errors:

- Equivalent, each at its exact site (now `expect = "equivalent"`): `dolly::keep_distance` `<` to `<=` at the three clamps (001 to 003: at equality the branch stores
  the value the distance already has) and the same in `jiggy_jig::update` (037, `max_distance`); `dolly::update` `offset.y = 0.0` changed or deleted (006, 007: `offset.y`
  is read only by `length_xz`, which ignores it, and `set_length_into` then overwrites every component).
- Gaps, closed with a helper and a unit test: the zero-vector yaw `unwrap_or(0.0)` in `pan::keep_yaw`, `spiral::update` and `target::update` (the oracle never draws
  coincident points): `modes::yaw_or_zero` with a unit test (mutant `r2-yaw-zero`); the string's `far < total && far < new` boundaries (the floats are never equal in the
  oracle): `string::is_beyond_both` with a boundary test (`r2-beyond-1` to `-3`).
- Four build errors (the `<W>` of the descriptor's hooks turned into an operator: 148 to 151): replaced in effect by `r2-kind-update` and `r2-kind-first` (no hook).
- Mutants are never removed: the twelve that an earlier edit of the job file had dropped are back in their places, unchanged. Final verdicts and the appended mutant that covers each site:

| id | final verdict | covered by |
|---|---|---|
| `pan-keep_yaw-042` | survived, then not-applied (the refactor removed its text) | `r2-yaw-zero` |
| `pan-keep_yaw-043` | not-applied (text removed by the same refactor) | `r2-yaw-zero` |
| `spiral-update-069` | survived, then not-applied | `r2-yaw-zero` |
| `target-update-111` | survived, then not-applied | `r2-yaw-zero` |
| `string-update-100` | survived, then not-applied | `r2-beyond-1` |
| `string-update-101` | survived, then not-applied | `r2-beyond-2` |
| `string-update-102` | not-applied (text removed by the refactor) | `r2-beyond-3` |
| `string-update-103` | not-applied (text removed by the refactor) | `r2-beyond-3` |
| `waypoint-waypoint_kind-148` to `-151` | build-error | `r2-kind-update`, `r2-kind-first` |
- Caught by the unit tests only: `StringCamera::hold` boundaries (084, 087) and `node_field`'s message (170).

Round 2 (the last ticket, on the final tree): the six equivalent mutants, `r2-*` (see the final message for its result).
