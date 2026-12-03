# Port report: `actors::player::states::first_person::viewmodel` (S5, rest)

## Wave 4d unit s5/viewmodel — the first person's view model in `overlays/bs/firstp.c`

Worker w3, session W4_P02. Status: **42 of 42 functions ported and verified**, all in
`crates/bt-game-core/src/actors/player/states/first_person/viewmodel.rs`, below the K-S5 declarations. The other 14 functions
of the unit carry aliases from K-S5 and are not part of this port. The TU stays `in_progress`.

### Functions: cases, traps, mismatches (oracle run w3-o0011 and the later runs; see the last section)

| Original | Rust item | Cases | Traps | Mismatches |
|---|---|---|---|---|
| `func_80800190` | `reset_view_model_motion` | 300 each | – | 0 |
| `func_80800228` | `view_model_animation_held` | 300 each | – | 0 |
| `func_80800264` | `set_view_model_timer` | 300 each | – | 0 |
| `func_808004F8` | `update_expected_velocity` | 300 each | – | 0 |
| `func_8080053C` | `reset_velocity_smoothing` | 300 each | – | 0 |
| `func_8080056C` | `update_sway` | 300 each | – | 0 |
| `func_808006DC` | `update_bob` | 300 each | – | 0 |
| `func_80800830` | `update_view_model_motion` | 300 each | – | 0 |
| `func_80800864` | `is_posing` | 300 each | – | 0 |
| `func_80800888` | `start_fade` | 300 each | – | 0 |
| `func_808008B0` | `step_fade` | 300 each | – | 0 |
| `func_80800900` | `set_fade_strength` | 300 each | – | 0 |
| `func_80800A18` | `pose_view_model_1_6` | 300 each | – | 0 |
| `func_80800B44` | `pose_view_model_4` | 300 each | – | 0 |
| `func_80800C88` | `pose_view_model_5` | 300 each | – | 0 |
| `func_80800D18` | `pose_view_model_2_3` | 300 each | – | 0 |
| `func_80800F14` | `pose_view_model` | 300 each | – | 0 |
| `func_80801000` | `pose_arms` | 300 each | – | 0 |
| `func_80805380` | `approach_angle` | 300 each | – | 0 |
| `func_808078F4` | `raise_view_model` | 300 each | – | 0 |
| `func_80807A70` | `restore_player_model` | 300 each | – | 0 |
| `func_80807DD4` | `switch_view_model` | 300 each | – | 0 |
| `func_80807EEC` | `enter_view_by_interrupt` | 300 each | – | 0 |
| `func_80807F24` | `leave_view_by_interrupt` | 300 each | – | 0 |
| `func_80807F9C, func_80807FBC` | `init_tint (two entries)` | 300 each | – | 0 |
| `func_8080800C` | `update_tint` | 300 each | – | 0 |
| `func_80808084` | `disable_tint` | 300 each | – | 0 |
| `func_808080A4` | `set_tint_alpha` | 300 each | – | 0 |
| `func_808080B4` | `apply_tint` | 300 each | – | 0 |
| `func_80808100` | `floor_tint` | 300 each | – | 0 |
| `func_80808148` | `floor_light` | 300 each | – | 0 |
| `func_808084AC` | `desaturate` | 300 each | – | 0 |
| `func_8080853C` | `brighten` | 300 each | – | 0 |
| `func_808085A8` | `to_tint` | 300 each | – | 0 |
| `func_80808B8C` | `update_view_model_script (three entries: character 1, character 5, characters 2 to 4)` | 300 each | – | 0 |
| `func_80802AA8` | `FirstPersonTables::form_models` | 300 each | – | 0 |
| `bsfirstp_entrypoint_0` | `view_model_placement` | 300 each | – | 0 |
| `bsfirstp_entrypoint_1` | `evaluate_animation` | 300 each | – | 0 |
| `bsfirstp_entrypoint_37` | `draw_first_person_overlay` | 300 each | – | 0 |
| `func_80809C30` | `draw_arms` | 300 each | – | 0 |
| `func_80800978` | `aim_split (no own entry: covered through the pose entries)` | covered | – | 0 |

Specification: `first_person_viewmodel_rest.toml` (43 entries, 300 cases each). It reuses the K-S5 and movement layouts and lists
the overlay under `overlays` (plural): the entries read ROM rows by pointer. The pose, tint and animation services of the rest
of the game (42 callees) are stubs; the physics, the trig functions of `core2`, the movement and K-S5 functions run for real
(allow). The adapter implements the narrow trait `ViewModelServices` in `FpWorld`.

### Deviations from the plan

- **`aim_split` (`func_80800978`)** lost its `data` parameter in the port (the table is the pose's own) and has no entry of its
  own; the four pose entries cover it.
- **Pose functions take the overrides** (`BoneOverridesRef`): `pose_view_model` fetches `view_model_overrides` once and passes
  them on, as the original does (the stub log would differ otherwise).
- **`raise_view_model`** asks `multiplayer_game()` twice; the second answer decides the scale.
- **Narrow trait.** `ViewModelServices: PoseBuffers` has one method per callee the rest of the game answers; the bound is
  `ViewModelBounds`. Chosen: narrow trait, no deferred entry.
- **`bsfirstp_entrypoint_37`** (`draw_first_person_overlay`) has no display-list parameter.
- **Aliased functions are `pub`** where the oracle calls them one by one.
- **`ViewModelTables`** gained `fade_rows` and `models` (5 rows of 4 panes, characters 1 to 5); the K-S5 adapter's literal ends
  with `..ViewModelTables::default()` and its `tables_of` is `pub(crate)`.
- **`_bapreload_entrypoint_0`** (called by `switch_view_model`): its two outs are scalar `i16` in the port; the original writes
  overlapping stack slots (checked in the assembly of `func_80807DD4`, stack offsets of the outs).

### C lookups

Decomp symbols and sizes, the call lists of all 42 functions (`scripts/calls.py`), the assembly of `func_80807DD4` ([D]: the
stack offsets of the `_bapreload` outs) and of the size-0 label symbols `func_800136E4` and `func_80013970` (allowed through
the containing functions `func_800136D0` and `func_8001395C`). No value of a ROM table is in the code, the tests, the
specification's comments or this report.

### Glitch candidates and narrowed domains

- **`update_sway`**: the sine between the two velocities beyond 1 makes the original's square root NaN; the port panics
  ("update_sway: the sine between the velocities is beyond 1"). DEVIATIONS row; the specification keeps the velocities real.
- **Fade kind beyond the table** (`start_fade`, `step_fade`): the port panics. DEVIATIONS row.
- **Model tables** (`form_models`): character 0 reaches the tables' G-2 case (panic); a character or pane out of range panics.
  The specification draws characters 1 to 5 and panes 0 to 3. DEVIATIONS row.
- **Time step**: the frame's delta is drawn from 0.005 to 0.25 s.
- **B-10** (subnormal results): the console flushes them; `b10` texts on the affected entries, DEVIATIONS §5 rows.

### Mutation round

First job w3-0001: 52 mutants, 42 caught, 10 survived. Closed: `m02` (`update_sway`'s remainder of exactly 0, a sine of 1) and `m44` (the stand-in denominator of the floor blend) by two extracted pure helpers, `cosine_of_sine` and `blend_floor`, with three unit tests. Equivalent: `m03` (the sway's clamp never acts: the speed fraction and the sine are at most 1), `m11` and `m13` (equal scaled and forward or side values give the same amount), `m18` and `m19` (an aim component of 0 gives 0 times either bound), `m46` and `m47` (a channel of 0 gives 0, a channel of 255 gives 255 after rounding, both ways), `m26` (character 6 lies outside the narrowed domain 0 to 5 of the tables). The final result is in the message to the coordinator.

### Declarations added or missing

Added: `ModelPair`, `ViewModelServices`, `ViewModelBounds`, the fields `fade_rows` and `models` of `ViewModelTables`
(types.toml fragment replaces the older `ViewModelTables` entry). Missing: nothing.

### Deferred entries closed

None; none opened.

### Names across groups

`ModelPair` is unique in the catalogue (grep of `mapping/types.toml`).

### Helpers (new `port_tests/src` modules without `pub const SPEC`)

None: `actors_player_states_first_person_viewmodel_rest` has `SPEC`, `SPECS` and `candidate`. It reuses K-S5's `tables_of` and
the world helper `actors_player_states_first_person_world`.

### Files and fragments

Port: `viewmodel.rs`, the specification above. Runner: the adapter, the test
`port_tests/tests/actors_player_states_first_person_viewmodel_rest.rs`, the K-S5 adapter's `pub(crate)` and `..default()`, and
`lib.rs` (`pub mod`). Fragments in `integration/`: `mapping.toml`, `types.toml`, `lib_rs.txt`, `deviations.md`.

### Gate and oracle runs

Oracle runs: 13 (w3-o0001 to w3-o0013; the last passed 43 entries × 300 cases, 0 mismatches, 0 traps; o0012 followed the lint fix, o0013 the two extracted helpers). The gate result
and the mutation result are in the messages to the coordinator.
