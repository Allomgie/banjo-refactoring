## Findings: bt_game_core::actors::framework::{kit::fade, shadow, kit::audio} (from overlays/su/baddie/fade.c, ch/bad/shad.c, su/baddie/audioquick.c; wave 4a, step K0-g1)

Specification: `presentation.toml`, `presentation_shadow.toml`, `presentation_audio.toml` (same directory). Adapter: `port_tests/src/actors_framework_presentation.rs`, oracle test `port_tests/tests/actors_framework_presentation.rs`.

### Functions ported and compared

| Original | Rust | Cases | Traps | Mismatches | Cases, traps and notes |
|---|---|---|---|---|---|
| `subaddiefade_entrypoint_0` | `Actor::alpha` | 400 | 0 | 0 |  |
| `subaddiefade_entrypoint_2` | `Actor::start_fade_in` | 400 | 0 | 0 |  |
| `subaddiefade_entrypoint_5` | `Actor::start_fade_out` | 400 | 0 | 0 | all four states |
| `subaddiefade_entrypoint_9` | `Actor::tint_as` | 400 | 0 | 0 |  |
| `func_80800450_subaddiefade` | `grey` | 400 | 0 | 0 |  |
| `func_8080082C_chbadshad` | `remove` | 400 | 0 | 0 | 1 to 4 actors, a link in three quarters, the id 0x243 in a quarter |
| `subaddieaudioquick_entrypoint_0` | `set_source_mode` | 400 | 0 | 0 |  |

(`traps` are the cases the original ends in a float-to-int stop and the port in the matching panic.)

### Deviations from the plan

| Plan id | What was done instead | Why | Evidence |
|---|---|---|---|
| `g1/presentation.md` 9 (one specification per plan) | three specifications: `presentation.toml` (fade, overlay `subaddiefade`), `presentation_shadow.toml` (overlay `chbadshad`), `presentation_audio.toml` (overlay `subaddieaudioquick`) | a specification loads one overlay; the functions lie in three | VERIFICATION §4 |
| `g1/presentation.md` F51 (`func_80800450_subaddiefade` merged into `grey`) | compared in `presentation.toml` and in `rotation_flags_floor.toml` | each original stays in the specification of its own TU | PORTING_GUIDE 6.7 |

### C lookups

| Function | Kind | What the C showed that the plan did not say |
|---|---|---|
| `subaddiefade_entrypoint_9` | [D] site | writes the tint widened to integers through the second argument; no return |
| `subaddiefade_entrypoint_0`, `_2`, `_5`, `func_80800450_subaddiefade` | plan unclear (the bit positions) | byte +0x79's low two bits are the fade state; `_2` sets 1, `_5` ORs 3; the grey's body is `func_80105390`'s |
| `subaddieaudioquick_entrypoint_0` | unverifiable (I/O) | `func_800C3418(sound, 1)` then `func_800C32C4(sound, 0x40)` for a positional source, else `func_800C3418(sound, 2)` |
| `func_8080082C_chbadshad` | unverifiable (I/O) | the owner is the actor of the shadow's link, its link word cleared; the shadow is marked by `func_800FFAB0` |

### Findings

- **[E]** `func_80800450_subaddiefade` and `func_80105390` are one function, `grey`; each original is compared against it in its
  own specification.
- **[A]** The mode argument of `subaddieaudioquick_entrypoint_0` is an int that is only tested; the port takes a `bool` (its callers pass
  bit 0 of the territory word).
- **[E]** `shadow::remove` clears the owner's link first and marks the shadow after, as the original (the shadow's own link
  is read before and left to `mark_for_deletion`).


## Step K1 (wave 4a)

Ported (no oracle entry yet): `subaddiefade_entrypoint_11` (`kit::fade::set_tint`), `_12` (`set_tint_components`), `subaddieaudioquick_entrypoint_1` (`new_one_shot`), `_2` (`play_one_shot`), `subaddieskeleton_entrypoint_4` (`point_buffer_of`), `func_8080078C_chbadshad` (`settles_this_frame`), `func_8080086C_chbadshad` (`cast_to_floor`), `func_8080028C_chbadshad` (`settle_on_floor`), `chbadshad_entrypoint_4` (`spawn_deferred`, `spawn`), `chbadshad_entrypoint_1` (`place_shadow`), `func_80800664_chbadshad` (`refresh`). **Not ported: `subaddievolume_entrypoint_0`** (needs the hit volumes' decoder and the matrix-stack calls, which no K0 declaration provides; out of capacity).

Deviations from the plan: `new_one_shot` takes `Option<&Vec3>` (the plan's `&Vec3`), because `play_one_shot`'s position is optional (P2-10) and the original passes it on. `ShadowWorld` is declared in `shadow.rs` as a bound bundle without `DrawWorld`, which only the draw hook (not in this step) needs. `KitScripts` numbers the five scripts 0 to 3 in the plan's order (a place in the world's table, O14). Findings: **[D]** `subaddiefade_entrypoint_11` and `_12` and `subaddieaudioquick_entrypoint_2` rely on argument registers (see DECOMP_NOTES fragment).
