# Plan: bt_game::world::mesh_fx::bounce (from overlays/id/bounce.c, decomp dd255b2)

Group decisions G1 to G8 and the group's questions: `registry.md` §0, §11.

## 1. Summary

A bouncy floor: each vertex of the mesh is a spring towards its rest
height, with one velocity per vertex. While the main player stands on a
bouncy floor, vertices inside an inner radius sag by the player's weight
(scaled by the transformation and by the landing speed) and those
between the inner and outer radius sag less; the first vertex inside the
inner radius with an upward velocity launches the player once a frame.
Two frame hooks of the root track the contact (before the actors) and
hold the player down when no launch came (after them). Actors (some
bosses and platforms) and five maps use it.

Shape: `BounceEffect` (the 0x60 bytes) with a `Vec<f32>` of velocities
and a cursor; the frame's contact state `MeshBounce` is a field of the
root's `MeshFx` (R-field); the three kernels are one function with
`BounceKernel` run by the world over the runs (G3); the row of the ROM
table by mesh id (O14).

## 2. Contract

| C | Original | Reads / writes | Calls | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `func_80800000_idbounce` (C7 twice) | none | `func_8008FD48` (`main_player_transformation`) | none | the transformation id compared with four literals | none | any id | – | – |
| C2 | `idbounce_entrypoint_0`, `_1`, `_2` (kernels through `_glid_entrypoint_0` / `_1`) | the effect's player, sag, radii, spring, damping, frame time, the velocity at the cursor (advanced per vertex), dst y; `D_80135481` read, `D_80135482` read and set | `sqrtf` per vertex while on a bouncy floor; on a launch `func_800F54E4` then `func_800F83E4` | per vertex: the y's float→s16 conversion, after the velocity's store; the launch's calls and the flag's store follow it (O7) | – | none in integers; the cursor walks the velocity block | rest/current lists from the world; the cursor stays inside the block when the runs' total equals the vertex count of the init | the cursor ↔ index; `vel_end` derived (O10) | – |
| C3 | `func_80800874_idbounce` (C6) | reads `D_80800E50_idbounce` (ROM) | none | none | mesh id compared as `int` | none | mesh id 1700 to 1799 (the range) or an actor's | row pointer → row index (O14) | the end row is returned when no row matches |
| C4 | `func_808008B4_idbounce` (C8) | none | `func_800F54E4`, `func_800F6C5C` (`is_stable`), `func_800F55FC` (`floor_flags`) only when stable | none | the floor's flag bit (0x8000, `SurfaceFlags::BOUNCY` (P) of 4b-1: Q-4dL6-13, P2-29) | none | – | – | – |
| C5 | `idbounce_entrypoint_3` (registry H5, root T61) | frees the velocities; `D_80135483` −1 | heap free | none | – | `D_80135483` u8 (`wrapping_sub`) | – | heap (I11) | – |
| C6 | `idbounce_entrypoint_4` (registry H3, root T61; reads the host) | the whole effect; `D_80135483` +1 | C3, `_glidmake_entrypoint_3`, heap alloc; host 4: `func_80106314`, `func_80106790`, `copy`; else `func_800EA05C` (`current_map`) | the reciprocal of the actor's scale (a zero scale divides by zero [A]); the reciprocal of the row's radius difference (non-zero in the ROM rows [A]); the velocities, sag and row values are stored before them | the actor id compared with literals (default mode 1); the map id with five literals | `D_80135483` +1 (`wrapping_add`) | host 1 to 4 (G2); with host 4 the root's dispatch has an actor in the making (`func_80106314` non-null) | – | host 4 without an actor in the making reads through NULL: a panic `"bounce: actor effect without an actor"`, DEVIATIONS row, glitch candidate (not reached: the root sets it around the init) |
| C7 | `idbounce_entrypoint_5` (registry H4, root T61) | frame time, player, sag, cursor reset | frame time; `func_800F54E4`, `func_800F5A00`; `subtract_assign`; `scale_assign` when scaled; C1; when landed `func_800F54E4`, `func_800F5D70`, C1; the kernel run by mode | the landing term's division by the frame time (0/0 with frame time 0 and a still player: invalid operation); frame time, player and the first sag are stored before it | mode tested by `switch` (0 to 3, no default) | none | – | – | – |
| C8 | `idbounce_entrypoint_6` (the root's frame, before the actors) | clears `D_80135482`, then writes `D_80135480` (from the previous `D_80135481`) and `D_80135481` | C4 | none | – | none | – | – | – |
| C9 | `idbounce_entrypoint_7` (the root's frame, after the actors) | reads `D_80135481`, `D_80135482` | `func_800F54E4`, `func_800F83E4` with −1 | none | – | none | – | – | – |

Exceptions (O7 by stop point; O9 inputs):
- C2: the velocity is stored before the y's conversion, the launch after
  it. Input: a velocity state of 1.0e10 with frame time 1.
- C6: stores before the reciprocals. Input: host 4 with an actor of scale
  0 (`func_80106790`'s object with scale 0).
- C7: frame time, player and sag before the landing division. Input:
  landed set, frame time 0, player velocity 0.

## 3. State

| Original | Class | Becomes |
|---|---|---|
| `D_80135480`, `_81`, `_82` (bytes) | game state | `MeshFx::bounce: MeshBounce` (T1; demand Q-4dL6-1) |
| `D_80135483` | game state (the number of bounce effects) | the root's `MeshFx::bounce_count: u8` (Q-4dL6-4, P4-07) |
| the effect's data | game state | T5 |
| the velocity block (heap, vertex count × 4) | game state | `BounceEffect::velocities` |
| `D_80800E50_idbounce` | initialised data | `BounceTable` (T4), read from the ROM (D-11) |
| the three kernel pointers | function pointers | `BounceKernel` (T6) |

## 4. Types

Declared in `workers/p4d/l6/src/bounce.rs`:

- **T1** `MeshBounce { landed, on_bouncy_floor, launched: bool }` [fixed
  O1: each written 0 or 1 and only tested].
- **T2** `BounceMode { MapInPlace = 0, ActorInPlace = 1,
  FromOtherListClamped = 2, FromOtherList = 3 }` [fixed O2: written only
  with these literals; the `switch` has no default; `#[repr(u8)]`].
- **T3** `BounceSettings { mesh_id: i32, strength, inner_radius,
  outer_radius, spring, damping, launch_threshold, launch_scale }`
  [fixed R-1.10, a ROM row of 0x20 bytes].
- **T4** `BounceTable { rows }` with `find` (F1) [fixed O14].
- **T5** `BounceEffect { mode, player: Vec3, frame_time, sag, velocities:
  Vec<f32>, cursor: usize, strength, inner_radius, outer_radius, falloff,
  spring, damping, launch_threshold, launch_scale, inverse_scale, origin:
  Vec3 }` [fixed; +0x2C `vel_end` derived (O10); the padding +1..+3 and
  +0x10..+0x1B not fields (O10: nobody reads them)].
- **T6** `BounceKernel { MapInPlace, ActorInPlace, FromOtherList }`
  [fixed R-hook].

## 5. Functions

| Id | Original(s) | Rust item | Kind | C | fixed/preferred |
|---|---|---|---|---|---|
| F1 | `func_80800874_idbounce` | `BounceTable::find(&self, mesh_id: i32) -> &BounceSettings` | method | C3 | fixed |
| F2 | `func_80800000_idbounce` | `launch_factor(world) -> f32` | fn | C1 | fixed |
| F3 | `idbounce_entrypoint_0`, `_1`, `_2` (copies that differ: in place, in place with the floor clamp and scaled launch, from the other list with the clamp by mode) | `bounce_run(world, kernel: BounceKernel, effect, rest, src: Option<&[N64Vertex]>, dst)` | fn | C2 | fixed G3 |
| H1 | (repeated in the three kernels) | `launch(world, speed)` | private fn | C2 | fixed O7 |
| F4 | `func_808008B4_idbounce` | `on_bouncy_floor(world) -> bool` | fn | C4 | fixed O13 |
| F5 | `idbounce_entrypoint_3` | `release_bounce(world, bounce)` | fn | C5 | fixed |
| F6 | `idbounce_entrypoint_4` | `init_bounce(world, bounce, mesh_id, groups, mesh, host)` | fn | C6 | fixed G2 |
| H2 | (the actor-id `switch` of ep4) | `actor_mode(actor_id) -> BounceMode` | private fn | C6 | preferred |
| F7 | `idbounce_entrypoint_5` | `update_bounce(world, bounce, groups, mesh)` | fn | C7 | fixed |
| F8 | `idbounce_entrypoint_6` | `begin_bounce_frame(world)` | fn | C8 | fixed |
| F9 | `idbounce_entrypoint_7` | `end_bounce_frame(world)` | fn | C9 | fixed |

11 originals: 11 planned; F3 is one item for three kernels (copies that
differ; the difference is the `BounceKernel` parameter, a `match` at the
two places where they differ: the list read and the clamp/scale); split
0; deferred 0; dropped 0.

Environment: `BounceWorld: MeshFxState + RootMeshFxWorld + PlayerWorld +
EngineWorld + ManagerWorld + ModelRenderWorld` with `bounce_table`,
`actor_scale`, `actor_position`, `actor_id`, `actor_of_marker` (stage F's
actor; 4b-4's `mesh_fx_making_for` is `func_80106314`). The kernels
need `MeshFxState + PlayerWorld` only: the world calls `bounce_run` back
per run with the effect it holds (`run_bounce_kernel`, Q-4dL6-3).

## 6. The cut

One file `bounce.rs`. The kernels are about 50 lines each and share all
but two steps: one function with the kernel as parameter (F3), the
launch block repeated in all three becomes H1 (stores and calls in the
original's order: main player, then the velocity set, then the flag).
The init's actor-id `switch` is H2.

## 7. Idioms

- F3: the cursor advances once per vertex across the runs of one update;
  F7 resets it before the run. Not an index per run.
- F3: `dist` is computed only while on a bouncy floor and read only then
  (the same flag guards both; the launch flag cannot clear it between).
- F7: C1 is called twice when landed; keep both calls (the stub log).
- F6: the map list of mode 3 and the actor list are literals of the C
  (code, R-1.10): `match` arms, named by what they are where known
  (the actor and map ids are not named here: Q-4dL6-12 covers the
  actor fields, the map ids stay literals with a comment).

## 8. Names

| N | Original | Name |
|---|---|---|
| N1 | `D_80135480`, `_81`, `_82`, `_83` | `landed`, `on_bouncy_floor`, `launched`, the root's bounce count |
| N2 | bounce +0, +4, +0x1C, +0x20, +0x24, +0x28, +0x30 … +0x54 | `mode`, `player`, `frame_time`, `sag`, `velocities`, `cursor`, `strength`, `inner_radius`, `outer_radius`, `falloff`, `spring`, `damping`, `launch_threshold`, `launch_scale`, `inverse_scale`, `origin` |
| N3 | `func_80800000_idbounce` | `launch_factor` |
| N4 | `func_80800874_idbounce` | `BounceTable::find` |
| N5 | `func_808008B4_idbounce` | `on_bouncy_floor` |
| N6 | `D_80800E50_idbounce` | `BounceTable` |
| N7 | `unk_48`, `unk_4C` | `launch_threshold`, `launch_scale` (by use: the launch's limit and its scale, divided by the scale for actors) |

## 9. For the specification and the adapter

- Layout: the effect (0x60) with the velocity block as an object; the
  table as `[[rom]]`; `D_80135480` as a 4-byte state block.
- Stubs: `func_800F54E4` (returns a player object), `func_800F5A00` (out
  `f32[3]`), `func_800F5D70` (out `f32[3]`, ranges including 0),
  `func_8008FD48` (`value = "random"` over the transformation ids and
  their four specials), `func_800F6C5C` (`random_bool`), `func_800F55FC`
  (random with the bit set and clear), `func_800F83E4` (logged with its
  float), `func_80106314`/`func_80106790` (an actor object with scale,
  position and id fields), `func_800EA05C` (the five map ids and others);
  the kernels as I19 callbacks with `then` into the real kernels.
- Specials: the distance at and around the two radii; the velocity
  around 0 and the launch limit; the transformation's four ids; mode 0
  to 3; the actor ids of H2 and one other; the five maps and one other;
  `D_80135483` 0 and 255 (the wrap).
- Fixed contexts: the launch needs a vertex inside the inner radius with
  an upward velocity while on a bouncy floor and not launched; a file
  `bounce_launch.toml` fixes the player at a vertex's position, the flags
  1/0, and a positive velocity at the cursor.

## 10. Considered and rejected

- Three kernel functions: they share about 45 of 50 lines; the
  difference is two steps (merged with the kernel as a parameter, O7
  checked for the launch).
- `MeshBounce` inside `BounceEffect`: the flags are per frame for all
  bounces (globals), not per effect.
- A `bool` for the count `D_80135483`: it is incremented and
  decremented (Q-4dL6-4).
- An iterator over the velocities instead of the cursor: the cursor is
  state (+0x28) the adapter compares after the call.

## 11. Open questions

Group questions apply: Q-4dL6-1 (the `bounce` field), Q-4dL6-2 (host),
Q-4dL6-3 (`run_bounce_kernel`), Q-4dL6-4 (the count), Q-4dL6-13
(the floor flag's name, written in `furnace_fire.md`).

## 12. Checks

- [x] C read in full; all 11 once in §5.
- [x] Contract complete; stop points and wraps filled.
- [x] Thresholds with bands; fixed contexts named (§9).
- [x] The table row by O14.
- [x] T1 O1, T2 O2, the count Q-4dL6-4; F4 O13.
- [x] O7/O9 for C2, C6, C7.
- [x] Types grepped: no spring or bounce type in `bt_core` or the 4c
  player plans (the player's bounce pads are different code).
- [x] One representation: positions as `Vec3`.
- [x] F3 merged with H1; ≤ 7 parameters (F3 has 6).
- [x] Repeated block H1 (O7).
- [x] Names §8.
- [x] The table as ROM content; no values.
- [x] No bodies, formulas or quoted C.
- [x] Ids everywhere; rejected forms §10.
- [x] Questions referenced.
- [x] Declarations compile.
