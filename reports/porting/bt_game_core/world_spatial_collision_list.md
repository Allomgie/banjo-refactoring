## Findings: bt_game_core::world::spatial, plan spatial_collision_list (step K0-world: core2/1E83B90.c)

Ported: `func_800AA3B4` (`LastHit::remember`), `func_800AA4D4` (`CollisionList::cells_in_box`), `func_800AA7FC` (`cells_in_int_box`), `func_800AAFEC` (`segment_bounds`), `func_800ABC58` (`swept_bounds`). `CollisionList` and `CollisionCell` (T4) are declared (the two cell queries need them); `parse`, F1, F7, F8 are the plan's rest. `func_800ABB34` and `func_800ABC0C` (cursor steps of the chunk list `D_8012798C`) have no Rust item: the `Vec` replaces the list (D-20, Q-4b1-16); not compared, no spec entry. Oracle test `world_spatial_collision_list`: green at the first run.

| Original | Rust | Cases | Traps | Mismatches |
|---|---|---|---|---|
| `func_800AA3B4` (hit) | `LastHit::remember` | 600 | 0 | 0 |
| `func_800AA3B4` (NULL) | `LastHit::remember` | 600 | 0 | 0 |
| `func_800AA4D4` | `cells_in_box` | 856 | 0 | 0 |
| `func_800AA4D4` (stopping) | `cells_in_box` | 744 | 585 | 0 |
| `func_800AA7FC` | `cells_in_int_box` | 681 | 0 | 0 |
| `func_800AAFEC` | `segment_bounds` | 600 | 0 | 0 |
| `func_800ABC58` | `swept_bounds` | 600 | 0 | 0 |

Traps: the stopping entry draws corners beyond the integers; nothing is stored before the stop, on both sides. The cell queries are compared through the scratch list `D_801277A0` (pointers into the grid object, as references) and the two output pointers; boxes cover 1 to 512 cells (the cap of 100 is reached).

B-10: `segment_bounds` (4 of 600 cases) and `swept_bounds` (5,921 of 52,872) differ with the special values on, only where `to - from` or a corner is subnormal; `b10` is set with the reason, rows in `deviations_sec5.md`. With the values off none differ.

### Deviations from the plan

| Plan id | What was done instead | Why | Evidence |
|---|---|---|---|
| F3, F4 | indices are `u16` as planned; an index beyond 16 bits (a corrupt header) panics ("collision list: a cell index beyond 16 bits") | the original's index is 32 bits; the plan's type cannot hold it | narrowed domain, no list of the game reaches it; the spec keeps indices below 512 |
| F2 | a vertex number beyond the vertex list panics ("last hit: a triangle names a vertex beyond the vertex list") | the original reads behind the list | glitch candidate, row in `deviations.md` |
| T4 | no `parse` | not a function of the original; the rest checks it against the ROM | – |

### C lookups

`func_800AA4D4`, `func_800AA7FC` (plan unclear: the clamp order and the -1 below 0), `func_800AAFEC`, `func_800ABC58` (plan unclear: the equal-ends case), `func_800ABB34`, `func_800ABC0C` (confirm they have no item): the float tests the float (-0.5 is below 0), the clamp tests lowest then highest, equal ends take the second end as the lower.

### Findings

- **[G, latent]** `func_800AA3B4`: vertex number beyond the list reads behind it.
- **[A]** the scratch list's bytes beyond the end are not observable.
- Deferred entries closed: none. Changes to code on main: none (new declarations only).

Runs: 1 oracle run until green.
