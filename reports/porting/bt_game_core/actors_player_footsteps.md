# Port report: `actors::player` — plan `footsteps`

## Wave 4c step K1b

Plan `g5/footsteps`: 2 functions (`place_step_effect`, the second footstep function).

### Functions: cases, traps, mismatches

| Original | Rust item | Cases | Traps | Undefined | Mismatches |
|---|---|---|---|---|---|
| `func_800A2C84` | `place_step_effect` | 600 | 0 | 0 | 0 |
| `func_800A2EEC` | `step` | 605 | 0 | 0 | 0 |

### Deviations from the plan

None.

### C lookups

None.

### Glitch candidates and narrowed domains

`with_effect` panics where the original works on a missing record.

### Declarations added or missing

`StepEffectWorld`.
