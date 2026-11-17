# Plan: actors::transformations::submarine::sonar_ping (from ch/ping.c, decomp dd255b2)

Group conventions G1 to G8 and the group questions: `stony.md` §1, §11.
Spawned by `submarine_component.md` (U5) C15.

## 1. Summary

The submarine's sonar ping, actor kind 0x169: it follows its player 60
above for 4.2 seconds, draws three rings 0.4 s apart that grow for 3
seconds each, wobbles the player's view (a lens shake in counter-phase,
fading over 3 s), and for its first 3 seconds sends an area hit whose
radius grows from 14 to 840 to the other kinds' markers. (The decomp's
comment calls the wobble a sound pan; the callee is `bt_render`'s
`lens::add_shake` on the player's pane.)

Shape: `submarine/sonar_ping.rs` in stage F's kind form:
`sonar_ping_entry<W>() -> ActorInfo<W>` with the update and a draw hook,
`PingLife` in data block 0.

## 2. Contract (ids C…)

Stop points: C1's alpha conversion cannot stop (10 + b + b·t lies in 10
to 90). Wraps: none. Draws: none. Panics: none.

| Id | Original(s) (callers) | Reads / writes | Calls | Stop / wrap | Raw values; domain | Adapter |
|---|---|---|---|---|---|---|
| C1 | `func_80800000` (draw) | life | `model := actor_model(marker)` (4a); `rotation := view rotation` (`bt_render::camera::view`); for i in 0..3: `t := age − i × 0.4`; skip unless 0 ≤ t ≤ 3; `scale := remap_clamped(t, 0, 3, 0.5, 30)`; `b := remap_clamped(age, 0, 3, 40, 0)`; `s := sin_degrees(fraction_of_period(age, 0.5) × 360)`; `set_env_alpha((10 + b + b × s)` **truncated to `i32`**`)`; `set_render_mode(2)`; `draw(position, rotation, scale, None, model)`. The display list argument is not read | the conversion (cannot stop) | – | – |
| C2 | `func_808001B8` (update) | life, position | `p := player_position_of(owner)`, y + 60, position := p; `phase := fraction_of_period(age, 0.5)`; `left := sin_degrees(phase × 360)`, `right := sin_degrees(phase × 360 + 180)`; `k := remap_clamped(age, 0, 3, 3, 0.01)`; `lens add_shake(pane(owner), left × k, right × k)`; `age < 3` → `r := remap_clamped(age, 0, 3, 14, 840)`, `set_collidable(false)`, querier `(5, actor)`, `area_hit_other_kinds(position, r, marker)`, querier cleared, `set_collidable(true)`; `age += frame_time`; `age > 4.2` → `delete_by_marker(marker)` | – | – | – |
| C3 | `chping_entrypoint_0` (U5 C15) | life | `p := player_position_of(player)`; `actor := spawn_at(0x169, p, 0)`; `age := 0`; `owner := player`; `set_collidable(true)`; its marker | – | O5: the argument is U5's slot word (+0x184 of the player) | the result dropped by U5 |
| C4 | `chping_entrypoint_1` | – | the kind's entry: update C2, alternative update `func_80105834`, draw C1, the handlers' `func_80108ED0`, `func_80107C2C`; the rest of `D_80800410` by symbol | – | – | – |

**Exceptions.** O6: none. O7: none. O8: none.

## 3. State (ids T…)

| Original | Becomes |
|---|---|
| data block 0: +0x00 word, +0x04 float | T1 `PingLife { owner: PlayerSlot, age: f32 }` |
| `D_80800410`, `D_80800410_rest` | the kind's descriptor (C4) |

## 4. Types (ids T…)

```rust
/// T1. Data block 0 (8 bytes).
pub struct PingLife { pub owner: PlayerSlot, pub age: f32 }
pub trait PingBounds: ActorWorld (4a) + PlayerWorld (4c) + CollisionWorld (4b-2) + EngineWorld
    + ModelRenderWorld (4a, the draw) {}
```

`owner` is a `PlayerSlot` (O5): its only writer stores C3's argument,
which is the slot word of a player (U5); readers pass it to the player
functions.

## 5. Functions (ids F…)

| Id | Original(s) | Rust item | Kind | Row |
|---|---|---|---|---|
| F1 | `func_80800000` | `ping_draw` (a `DrawHook<W>`) | kind hook | C1 |
| F2 | `func_808001B8` | `ping_update` | kind hook | C2 |
| F3 | `chping_entrypoint_0` | `spawn_sonar_ping -> MarkerId` | kind API | C3 |
| F4 | `chping_entrypoint_1` | `sonar_ping_entry` | descriptor | C4 |

4 originals: 4 planned; none merged, split, deferred or dropped.

**Calls:**

| Original | Rust | Level |
|---|---|---|
| `func_80100094`, `func_80108474`, `func_800FFA88`, `func_8010A590`, `func_8010A570`, `func_801039E4` | 4a: `local_data`, `spawn_at`, the removal by marker, `set_collidable`, `actor_model` | 4 |
| `func_80109CC4`, `func_800CB840`, `func_800CB870` | 4a g3 `area_hit_other_kinds`; 4b-2 the querier | 4 |
| `func_800F5A00`, `func_800A940C` | 4c `player_position_of`, `pane` | 4 |
| `func_800C4B90` | `bt_render::camera::lens::add_shake` (through 4b's camera) | 4 |
| `func_800E3A58`, `func_800DF410`, `func_800DF830`, `func_800DE448` | `bt_render`: `camera::view::rotation`, `model::settings::set_env_alpha`, `set_render_mode`, `model::draw::draw` (through 4a's `ModelRenderWorld`) | 4 |
| `func_800D8FF8`, `func_800F10B4`, `func_800F0F9C`, `func_80013970`, `func_800EE7F8` | `frame_time`; `bt_core`: `remap_clamped`, `fraction_of_period`, `sin_degrees`, `vec3::copy` | 4 / – |

## 6. The cut

One file `submarine/sonar_ping.rs`: N1, T1, the bounds, F1 to F4.

## 7. Idioms

- C1: `(10.0 + b + b * s) as i32` is the truncation the original does
  (`trunc.w.s`; checked in the assembly).
- C2 reads the life once and writes the age back at the end (R-local).

## 8. Names (ids N…)

| Id | Original | Name |
|---|---|---|
| N1 | actor 0x169 | `PING_ACTOR` |
| N2 | the module's vocabulary | **ring** (the drawn model, three per ping), **wobble** (the lens shake) |

## 9. For the specification and the adapter

- `chping.toml`; `[[layout]]` of `PingLife`.
- Specials: age 0, 0.4, 0.8, 3, 3 ± 1 ulp, 4.2 and 4.2 ± 1 ulp (the
  ring windows, the hit's end, the removal).

## 10. Considered and rejected

- **The decomp comment's "pans the sound":** the callee is the lens
  shake; the plan names what the callee does.

## 11. Open questions (ids Q-4dT3-…)

None of its own.

## 12. Checks

- [x] The C of all 4 functions read; each once in §5.
- [x] C1's conversion checked in the assembly.
- [x] Declarations compile (`src/submarine/sonar_ping.rs`).
