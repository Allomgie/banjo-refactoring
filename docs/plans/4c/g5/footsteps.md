# Plan: `actors::player::effects::footsteps` (from `core2/1E7BFA0.c` (17 of its functions); decomp `dd255b2`)

Group section (§0; §0.4 the rules for the specifications), questions Q-4c5-1 to 12 and 18: `animation.md`.

## 1. Summary

The player's footsteps: a step effect of 4d (`fx/step`) owned by the
player, placed at the player each step with the floor's flags and the
water's height, triggered by the states at animation frames, and two hooks
the effect calls back at a step: splashes at the water's surface or the
step's point, the transformation's step sounds, extra effects, the camera
shake, and the reactions of the snowball, the van and the washer.

Shape: `Footsteps<W>` holds the step record (4d L5's `StepSounds<W>`, boxed; P2-94), the last step's kind and
the volume; everything else is world functions (`FootstepsBounds`), the
two hooks are `StepHook<W>` functions registered in the effect with the
slot as their argument.

## 2. Contract (ids C…)

Unless a row says otherwise: no wrap, no random draw.

| Id | Original, callers | Reads / writes | Calls, in order | Stop points; raw values; wraps | Domain; adapter |
|---|---|---|---|---|---|
| C1 | `func_800A26B8`; C4 | – | the player's position, the water's height (group 4), the medium, ripples at the player (`subsystems::effects`), the emitter's spawn of a splash (4d `spawn_splash`) | – | above, at, below the surface |
| C2 | `func_800A275C`; C3 | `kind` | ripples, the remap of the speed (`bt_core::math`), the step's model point (`model` C4 with the **main** player's anchor, `func_8008FE94`, by the step's kind) — G row: the main player's, not the stepping player's — the splash, the emitter's settings and its particles | no stop point: the splash's extent is clamped to 70–250 by the remap (`remap_clamped`) before its conversion; the decompiler's halfword locals receive a vector [artefact, no row] | the speed at both ends of the remap |
| C3 | `func_800A2848`; the effect's second hook | – | `Players::get` (group 1) — panics on an empty slot [the original reads through NULL: a stop of the console (`BadAddress`), reproduced as a panic; the specification's domain is slots in use (O5, Q-4c-9); reachability unknown: the hook can outlive the player, and if it is reachable the kept crash is a DEVIATIONS §1 row of category G]; C2; then by the **main** player's transformation (`main_player_transformation`, `func_8008FD48`) — G row: two players of different forms get the main player's step effects; the extra effects (`step_extra_once`), sounds, `impact_shake` (`sounds` C18), the shoes (group 6) with the state's trait | as noted | each transformation; one and two players |
| C4 | `func_800A2A00`; the effect's first hook | – | `Players::get` (panic as C3); C1; by the main player's transformation (G row as C3): the snowball's size and step (4d), remaps, sounds, shakes, the van's and the washer's step (4d), the shoes; then C5, the floor's flags (`func_80096628`, group 4), the effect's floor and position | – | each transformation; the snowball's size at the bands' edges |
| C5 | `func_800A2C84`; C4, C6, C7 | the effect | the player's position, the floor's flags, the water's height; the effect's floor and position | – | in water and not |
| C6 | `func_800A2D94` (init), `func_800A2D70` (free), `func_800A2EDC` | `effect`, `volume` | the effect's new, the volume, the effect's settings (single player by `in_multiplayer`), the two hooks with the slot; the effect's free | `func_800A2EDC` [D] declared `int`, no `return`, none read | multiplayer and not |
| C7 | `func_800A2E18` (EW row 1135; 4d, group 3) | – | the current state (`bs_getCurrentState` called without its argument [D]), C5, the state's class (8, wading boots) or trait 0x40 (talon trot): the effect's refresh with a delay, else without | – | each of the three cases |
| C8 | `func_800A2EAC`, `A2EEC`, `A2F90` (no caller), `A2FCC`; 4d, `breath_and_dust` | `kind` | C5 (called without its argument in `A2EAC` and `A2FCC` [D]); the effect's entries 9, 2, 11, 12 (4d); the kind stored | – | each kind |
| C9 | `func_800A2CE8`, `func_800A2D2C`; 4d | – | the controller's `is_at(frame)` (`animation` F18), then C8's step or variant | – | the frame passed or not |

Exceptions: O6 none. O7: C3 and C4 call the shake and the extra effects
in arms that differ in literals; no helper (each arm two or three calls).

## 3. State (ids T…)

| Original | Class | Becomes |
|---|---|---|
| the footsteps block (+0x124, 0xC) | game state | `Footsteps<W>` (T1; generic: the record it holds stores two hooks of the holder, R-hook, P2-94) |
| the shake strengths and sounds per transformation | code literals | C3's and C4's arms |

## 4. Types (ids T…)

- **T1 `Footsteps<W> { effect: Option<Box<StepSounds<W>>>, kind: i8, volume:
  f32 }`** [O4 for `effect`]; the record is 4d L5's T1 (`StepSounds<W>`, the 4d interface's T23), so the block is generic (P2-94, against the planner).
- **T2 `StepHook<W> = fn(&mut W, &mut StepSounds<W>, StepSurface, i32)`** (4d L5's T2: the record, the surface, the hook's argument; P2-94).
  The slot is the hook's argument.
- **`StepEffectId`**: gone; the box takes its place (P2-94).
- **`StepEffectWorld`**: 4d's `fx/step` entries 0–13 as the footsteps
  call them (new; 4d names them).
- **`FootstepsBounds`**: `PlayersState + StepEffectWorld + EffectsWorld +
  ParticleWorld + ParticleWorldAdditions + SessionWorldAdditions +
  PlayerStatesUse + PlayerWorld + SoundsBounds + ShakeBounds`.

## 5. Functions (ids F…)

| Id | Original | Rust item | Kind | Row | |
|---|---|---|---|---|---|
| F1 | `func_800A26B8` | private `surface_splash(world, player)` | ported | C1 | fixed |
| F2 | `func_800A275C` | private `step_splash(world, player, reads_water: bool)` | ported | C2 | fixed |
| F3 | `func_800A2848` | `on_step_second(world, sounds: &mut StepSounds<W>, surface: StepSurface, slot: i32)` | ported (a hook) | C3 | fixed |
| F4 | `func_800A2A00` | `on_step_first(world, sounds: &mut StepSounds<W>, surface: StepSurface, slot: i32)` | ported (a hook) | C4 | fixed |
| F5 | `func_800A2C84` | private `place_step_effect(world, player)` | ported | C5 | fixed |
| F6 | `func_800A2D94`, `func_800A2D70`, `func_800A2EDC` | `init_footsteps` (init), `free_footsteps` (free), `Footsteps::set_volume(f32)` | ported | C6 | fixed |
| F7 | `func_800A2E18` | `refresh_footsteps(world, player)` (EW) | ported | C7 | fixed |
| F8 | `func_800A2EAC`, `A2EEC`, `A2F90`, `A2FCC` | `settle_steps`, `step(…, kind)`, `restart_step(…, kind)`, `step_variant(…, kind)` (EW, new) | ported | C8 | fixed |
| F9 | `func_800A2CE8`, `func_800A2D2C` | `step_at_frame(…, frame, kind)`, `step_variant_at_frame(…, frame, kind)` (EW, new) | ported | C9 | fixed |
| F10 | `func_800A26B0`, `func_800A300C` | – | dropped: size, defragmentation (D-20) | – | fixed |

17 originals: 15 ported, 2 dropped. The TU's other functions belong to
other groups (the mapping's lists).

## 6. The cut

One file, `effects/footsteps.rs`. The two hooks are the longest (about 90
and 110 lines of C): one switch over the transformation each, whose arms
are calls with literals. Preferred: no helper; if the porter's review asks
for one, a private `form_step(world, player, form)` per hook.

## 7. Idioms

- The hooks read the stepping player only for `Players::get`'s test and
  the splash; the form comes from the main player (G rows). Write it as
  the original; do not "fix" it to the stepping player.
- The hooks are registered once (C6) with the slot as an `i32`; they look
  the player up each call.
- C7's missing argument [D]: the port passes the player.
- `func_800A2F90` has no caller: its doc ends "No caller in the game
  (decomp dd255b2)" (§0.4).

## 8. Names (ids N…)

| Original | Name |
|---|---|
| the hooks of `_fxstep_entrypoint_4`, `_7` | `on_step_first`, `on_step_second` |
| the block's +0x04 | `kind` (the model point of the splash) |

## 9. For the specification and the adapter

The group's rules: §0.4. This unit:

- State: the block; the roster with one and with two players of different
  transformations (the G rows' case).
- Run for real: `Players::get` (level 3), the remaps, the sounds and
  `impact_shake` (same `effects` module; their audio and 4b callees are
  stubs), the state's class and trait (level 1).
- Stubs: `StepEffectWorld` (in order), the splash and ripples, the
  particles, the shoes (group 6), 4d's form reactions, the main player's
  transformation and anchor (AW). The two hooks are cases of their own
  with the slot as their argument.
- Thresholds: C2's remap ends (the clamp at 70 and 250); C4's snowball
  size bands (the remap edges); C7's class and trait.

## 10. Considered and rejected

- **The hooks choosing by the stepping player's form:** it changes the
  behaviour of a two-player game (G rows; DEVIATIONS keeps it).
- **A marker field for a world parameter:** superseded: the block holds the record with the hooks, so it is `Footsteps<W>` (P2-94).
- **`Footsteps` without `W`, holding a 4d handle `StepEffectId`, and `StepHook<W> = fn(&mut W, StepEffectId, i32, i32)`:** the planner's choice, overturned by P2-94 (Q-4dL5-6).

## 11. Open questions (this unit's)

None. Q-4c5-14 is withdrawn (**Settled (2026-11-18, P3-01):** withdrawn; nothing to decide): 4c's interface and its compiled scratch
declare `Footsteps` without a world parameter; T1 follows them.

## 12. Checks

- [x] The C of all 17 functions read in full; each once in §5.
- [x] Stop points: none (C2's extent is clamped before its conversion); wraps: none.
- [x] Thresholds: C2, C4, C9 (§9).
- [x] No pointer into a table.
- [x] Flags and closed sets: O4 (the effect).
- [x] No `&mut` output.
- [x] Grep: no step effect type in the crates (4d's).
- [x] Declarations compile.
- [ ] Not checked: 4d's `fx/step` entries' meaning beyond their calls
      here (entries 2, 9 keep placeholder names `step_effect_entry_2`,
      `_9` until 4d names them; L1: named as 4d's).
