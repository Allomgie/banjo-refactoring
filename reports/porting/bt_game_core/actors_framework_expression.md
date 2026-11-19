## Findings: bt_game_core::actors::framework::expression (from overlays/su/expression.c; wave 4a, step K0-g1)

Specification: `verification/specs/bt_game_core/actors/framework/expression.toml`. Adapter: `port_tests/src/actors_framework_expression.rs`, oracle test `port_tests/tests/actors_framework_expression.rs`.

### Functions ported and compared

| Original | Rust | Cases | Traps | Mismatches | Cases, traps and notes |
|---|---|---|---|---|---|
| `func_80800CF4_suexpression` | `ExpressionModels::get` | 411 | 0 | 0 | models around 0xC and 0xD2, negatives, the int limits |
| `suexpression_entrypoint_20` | `Actor::expression` | 400 | 0 | 0 | slot 0 to 3, handles 0 to 3 (no block) |

(`traps` are the cases the original ends in a float-to-int stop and the port in the matching panic.)

### Deviations from the plan

| Plan id | What was done instead | Why | Evidence |
|---|---|---|---|
| `g1/expression.md` T10 (`ExpressionBlock<'a>` with all views) | only the bytes are declared (`new`, `bytes`, `bytes_mut`) | `Actor::expression` (F21) needs the type; the views are the unit's rest | `suexpression_entrypoint_20` |
| `g1/expression.md` T2 (`ExpressionModels`) | declared with `get`; no decoder | `get` (F22) needs the table; the decoder is Q-g1-13's, the rest's | `func_80800CF4_suexpression` |

### C lookups

| Function | Kind | What the C showed that the plan did not say |
|---|---|---|
| `suexpression_entrypoint_20` | plan unclear (the slot arithmetic) | the slot is `(word << 12) >> 30` of +0x94, minus one; the block is `func_80100094(actor, slot - 1)` |
| `func_80800CF4_suexpression` | plan unclear (the table type) | `D_80800D60_suexpression` is `u8[200][6]`; the index is `model - 0xC`, unsigned, below 0xC6 |

### Findings

- **[A]** The loaded model table holds at least 198 rows; `get` indexes it after the range test.
- **[E]** `ExpressionBlock` declares the bytes only; the views of the fields are the unit's rest.
- **[Q]** The three ROM tables' decoder (Q-g1-13) is the rest's.


## Step K1 (wave 4a)

Ported (no oracle entry yet; unit tests for the block's getters and the capacity): `suexpression_entrypoint_1` (`ExpressionModels::override_capacity`), `suexpressjoint_entrypoint_4` (`joint::apply_joint_pose`), `suexpression_entrypoint_19` (`apply_look_at`), `suexpressmorph_entrypoint_2` and `suexpression_entrypoint_11` (`morph::apply_morph`). Types and views added: `ExpressionTables`, `ExpressionWorld`, `JointBone`, `JointSigns`, `JointPreset`, `MorphRow`, `MorphPreset`, `JointBlock`, `MorphBlock` and `ExpressionBlock`'s getters.

Findings: **[D]** `suexpressjoint_entrypoint_4` passes the pose row's first three floats to the translation override (`func_800E0C20`) and the second three to the rotation override (`func_800E0AFC`); the plan's T3 lists them as (rotation, translation, scale). The port keeps the order of the floats and names the triples by use (`JointPose`). **[G, latent]** a preset index outside the table (panics). `suexpression_entrypoint_11` forwards to `suexpressmorph_entrypoint_2`; both are `apply_morph`.
