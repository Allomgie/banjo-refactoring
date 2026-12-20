# Plan: `terry::{phlegm, phlegm_spitter}` (the goo; from `ch/phlegm.c`, decomp `dd255b2`)

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

Read with `dragon_brothers.md` §0.

## 1. Summary

**A.** The **goo ball** (0x398) flies under the move step (`move_actor`
with the ball's step word) and spins (`target_pitch`, `target_yaw` as
spin rates); on a wall or the floor it splats, and on `AFTER_LOOP` it
leaves a **goo blob** (0x399) when it came from the spitter (lifecycle
bit 20). The blob crawls towards the player (at most four blobs at once,
counted by `kit::find`), driven by a player when `player_driven`
(lifecycle bit 29), and is destroyed by a shot or an explosion. **B.**
The **phlegm spitter** (0x3A0) is the baby in the nest: it talks once
(flags 0x1A6, 0x170) and spits goo balls at the player.

## 2. Contract (ids C…)

| Id | Original; callers | Reads / writes | Calls, in order | Stops, draws | Domain; adapter |
|---|---|---|---|---|---|
| **A** | **phlegm** | | | | |
| C1 | `chphlegm_entrypoint_0` | – | – | – | the ball's descriptor (§6.1) |
| C2 | `chphlegm_entrypoint_1` | – | – | – | the blob's descriptor |
| C3 | `func_80800024`; ball first update | `target_pitch`, `target_yaw`, bit 20 | two random spins (`chance`, the C's order); collidable; bit 20 cleared | **Draws** as the C | – |
| C4 | `func_808000C4`; ball update | `Motion`, rotation, bits 19, 20, S | S 1: `move_actor(BALL_STEPS)`; result bits 0x08 or 0x20 → C10, S 2; else the spin (frame time, `normalize_degrees`), C11's puff; out of range (`length` of the position) without bit 19 → delete; S 2: the fade, `defer_message` | – | S 1, 2; each result bit |
| C5 | `func_8080026C`; ball message | – | `AFTER_LOOP`: scale; from the spitter (bit 20) → the blob spawned (`spawn_at_actor`; unchecked by the C, which scales the result at once: `None` panics "phlegm ball: blob spawn failed", P1-11, §9), collidable, C10, delete; `SHOT` → C10, delete; `ACTIVATED` → the model set again | – | each; replies as the C |
| C6 | `func_80800354`; blob first update | yaw | the yaw to the player plus a random offset | **Draws** one | – |
| C7 | `func_808003B4`; blob update | S, yaw, `Motion.speed`, position | S 1: the animation's end → uncollidable, S 2; S 2: driven → `kit::joy` (`_9`); else the yaw to the player, `turn_yaw`; flag 0 → stop; at most four active blobs (`kit::find` `_4`) and the chase test (`kit::chase` `_1`); the speed by the curve (`evaluate`) of the animation's time; the step (`add_assign_xz_direction`) and the floor ray (`segment_hit`) | – | S 1, 2; driven and not; 0..4 blobs |
| C8 | `func_808005E4`; blob message | – | `SHOT`: the attacker by ids bits 20..9 (`kit::find` `_9`), `model_centre`, the deferred drop (`_chbaddiesetup_entrypoint_5`), C10, the exploder (`_chexploder_entrypoint_4`); `EXPLODED`: the reply pointer's exploder (`_9`, `_10`), fade | – | each; others 0 |
| C9 | `func_80800704`; blob draw | – | the mesh switch (`func_800DF744`), the standard draw | – | – |
| C10 | `func_80800748`; C4, C5, C8 | – | the point `height` above; an emitter (`func_800B53A4`), its asset, the script (`run_particle_script`); the one-shot sound | – | – |
| C11 | `func_808007EC`; C4 | – | an emitter, its asset, the script | – | [D] `int` without `return` (O6: none) |
| **B** | **phlegm_spitter** | | | | |
| C12 | `chphlegm_entrypoint_2` | – | – | – | the spitter's descriptor |
| C13 | `func_80800848`; first update | – | – | – | empty |
| C14 | `func_80800850`; update | `SpitterLocal.target`, timer, S | the player's position (`player_sense_position`); no screen effect; S 1: the main player on the floor and within the distance → flags 0x1A6 / 0x170 set once, the line 0x1800 or 0x17FF (`kit::talk`), S 2; S 2: noticeable → `defer_message`, S 3; S 3: the countdown (random) → S 2 | **Draws** one per volley | S 1..3; each flag both ways |
| C15 | `func_808009DC`; spitter message | – | `AFTER_LOOP` → C16; `DIALOG_ENDED`, `ACTIVATED` → `start_animation` | – | each; others 0 |
| C16 | `func_80800A58`; C15 | – | the ball (0x398) spawned at the spitter (unchecked by the C: `None` panics, P1-11, §9) towards the main player's position (`set_length` 3500), random scale, its bit 20 set | **Draws** one | – |

Exceptions: O6 at C11. No O7 exception.

## 3. State

| Original | Class | Becomes |
|---|---|---|
| ball and blob local words | game state | `Motion` (R-motion: the ball's move step; the blob's `speed`) |
| ball `target_pitch`, `target_yaw` | game state | the spin rates (4a's fields used as the C uses them, R-view; 5b-3's O3 views `spin_pitch`, `spin_yaw` (p)) |
| spitter local words 0..2 | game state | `SpitterLocal` (R-local) |
| the three descriptors, scripts, sounds, the speed curve | initialised data | the descriptors; `PhlegmData` |

## 4. Types

Declarations: `workers/p5/g5b6/src/terry/{phlegm, phlegm_spitter}.rs`
(compiled). `PhlegmData`, `BALL_STEPS` (the code's step word as 5b-1's
`MoveSteps`), `SpitterLocal`. Constants (p): `BALL_ID` 0x398, `BLOB_ID`
0x399, `SPITTER_ID` 0x3A0, `MAX_BLOBS` 4, the flags and lines of C14.

## 5. Functions (ids F…)

`<W>` is `TerryWorld`. Fixed unless (p).

| Id | Original | Rust item | Kind | Row |
|---|---|---|---|---|
| F1 | `chphlegm_entrypoint_0` | `phlegm::ball_info` | ported | C1 |
| F2 | `chphlegm_entrypoint_1` | `phlegm::blob_info` | ported | C2 |
| F3 | `func_80800024` | `phlegm::ball_first_update` | ported | C3 |
| F4 | `func_808000C4` | `phlegm::ball_update` | ported | C4 |
| F5 | `func_8080026C` | `phlegm::ball_on_message` | ported | C5 |
| F6 | `func_80800354` | `phlegm::blob_first_update` | ported | C6 |
| F7 | `func_808003B4` | `phlegm::blob_update` | ported | C7 |
| F8 | `func_808005E4` | `phlegm::blob_on_message` | ported | C8 |
| F9 | `func_80800704` | `phlegm::draw` | ported | C9 |
| F10 | `func_80800748` | `phlegm::splat(world, actor, height, particle)` | ported | C10 |
| F11 | `func_808007EC` | `phlegm::puff(world, actor, particle)` | ported (O6) | C11 |
| F12 | `chphlegm_entrypoint_2` | `phlegm_spitter::spitter_info` | ported | C12 |
| F13 | `func_80800848` | `phlegm_spitter::first_update` | ported | C13 |
| F14 | `func_80800850` | `phlegm_spitter::update` | ported | C14 |
| F15 | `func_808009DC` | `phlegm_spitter::on_message` | ported | C15 |
| F16 | `func_80800A58` | `phlegm_spitter::spit` | ported | C16 |

16 originals, all ported.

## 6. The cut

### 6.1 The descriptors

| Kind | update | alt. | draw | handlers | first update | spawn | message |
|---|---|---|---|---|---|---|---|
| ball 0x398 | F4 | `follow_path` | `set_standard_draw` | `damageable_handlers` | F3 | std | F5 |
| blob 0x399 | F7 | `follow_path` | F9 | `damageable_handlers` | F6 | std | F8 |
| spitter 0x3A0 | F14 | `follow_path` | `draw_nothing` | – | F13 | std | F15 |

## 7. Idioms

- `Motion` in a short borrow around `move_actor` (K5, 5b-1's pattern).
- The four-blob limit through `kit::find`'s count, not a counter of
  the module's own.

## 8. Names

- N9 **goo ball**, **goo blob** (the decomp's "phlegm").

## 9. For the specification and the adapter

- C4's result bits from the stubbed `move_actor`: 0, 0x08, 0x20, both.
- C7 with 3 and 4 blobs present; driven and not.
- **DEVIATIONS row (P1-11 as for Q-5b2-12):** C16's goo ball spawn
  (`phlegm.c`:348) panics on `None` ("phlegm spitter: goo ball spawn
  failed") where the console writes through null; unreachable while
  0x398's descriptor has the standard constructor (`P1-11_CHECKS.md`
  §1). A guard never hit. The same for C5's blob spawn (`phlegm.c`:141,
  "phlegm ball: blob spawn failed"): a guard never hit.

## 10. Considered and rejected

- **A local struct for the ball**: rejected; the move step reads the
  local block (R-motion).

## 11. Open questions

- **Q-5b6-12 (against 4a g3, Q-5b6-5).** The blob reads lifecycle bit
  30 of the other blobs and bit 29 of its own (`kit::chase` reads the
  same pair: "a chaser has bit 30 and not bit 29"). Planned through
  `kit::chase`'s and `kit::joy`'s views; no own view.
  **Settled (2026-12-12, P3-13):** no decision asked; the blob's bits go
  through `kit::chase`'s and `kit::joy`'s views, as planned.

## 12. Checks

- [x] 16 functions declared (`cover.sh`); `cargo check` passes.
- [ ] Not checked: the assembly of C11 ([D]).
