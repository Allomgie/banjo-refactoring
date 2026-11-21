## Findings: bt_game_core::subsystems::collision, plan collision (step K0-world: core2/1EA0210.c, 1EA5130.c, 1EC3810.c)

Ported: `func_800C6A7C`, `func_800C6B78`, `func_800C6C94` (`segment_hit`, `sweep_hit`, `sphere_hit`), `func_800C69FC` (`hit_owner`), `func_800CB854` (`querier`), `func_800EA600`, `func_800EA614` (`set_marker_hit_hook`, `clear_marker_hit_hook`), all in `subsystems/collision/cube_props.rs`. Oracle test `subsystems_collision` (own populate: registries of 0 to 8 whole entries, vectors in one object): green at the first run after two adapter fixes (an end pointer missing in `hit_owner`; two hook functions merged by the compiler: bodies now differ).

| Original | Rust | Cases | Mismatches |
|---|---|---|---|
| `func_800C6A7C` | `segment_hit` | 600 | 0 |
| `func_800C6B78` | `sweep_hit` | 600 | 0 |
| `func_800C6C94` | `sphere_hit` | 600 | 0 |
| `func_800C69FC` | `hit_owner` | 600 | 0 |
| `func_800CB854` (no out / out) | `querier` | 600 + 600 | 0 |
| `func_800EA600` | `set_marker_hit_hook` | 600 | 0 |
| `func_800EA614` | `clear_marker_hit_hook` | 600 | 0 |

### Deviations from the plan

| Plan id | What was done instead | Why | Evidence |
|---|---|---|---|
| F1-F14, F35 file | the functions stand in `collision/cube_props.rs`, not the root `collision.rs` | step rules forbid editing a root file | plan section 6 vs the brief; the coordinator may move them |
| F16-F18 (cube props provider) | the `CubeProps` arm calls the up-calls of a new trait `CubePropsQueries`, and `CollisionEnv` is `CollisionState + GeometryWorld + CubePropsQueries` | F16-F18 are the plan's rest, not on main | the rest replaces the trait by direct calls |
| F35 | none (`Option` hook as planned); a NULL hook keeps no argument | NULL with an argument has no form | module doc |

Missing declaration: none beyond the above. Narrowed domain: the querier's pair is mapped only for (0,0), (1, slot), (3..7, actor); other pairs are not generated. The provider tests write nothing to `to`/`normal` (stub limit, INTERFACE section 9).

### C lookups

`func_800C6A7C` and its twins (plan clear), `func_800CB854`, `func_800EA600/614` (confirm the word layout of `D_80132DD0`): hook word then argument; no surprises.

### Findings

- Glitch candidates: none in this step. Deferred entries closed: none. Changes to code on main: none.

Runs: 3 oracle runs until green.
