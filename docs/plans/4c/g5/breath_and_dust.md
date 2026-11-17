# Plan: `actors::player::effects` — `breath`, `dust` (from `core2/1E6A730.c`, `overlays/ba/dust.c`; decomp `dd255b2`)

Group section (§0; §0.4 the rules for the specifications), questions Q-4c5-1 to 12 and 18: `animation.md`.

## 1. Summary

Two particle effects at the player:

- **Breath bubbles** (`1E6A730.c`): under water, bursts of air bubbles from
  Banjo's or Kazooie's mouth (random bursts, Kazooie only, single bubbles,
  or off), each bubble a puff of 4b's air-bubble emitter with a sound on a
  cooldown; and the bubble trail of the torpedo by the speed.
- **Dust** (`ba/dust.c`): puffs of 4d's smoke emitter at the feet: a
  trail paced by state timer 8, alternating or cycling sides, behind, low,
  in rings, the skid's, a burst of eight, and the landing's two rings.

Shape: `BreathBubbles` and `Dust` blocks (setters as block or `Player<W>`
methods); the puffs, bursts and updates are world functions with the
particles (`ParticleWorldAdditions`), the effects (`EffectsWorld`), the
random generator and the sounds.

## 2. Contract (ids C…)

Unless a row says otherwise: no wrap. Random draws by `RngWorld` in the
order of the C.

| Id | Original, callers | Reads / writes | Calls, in order | Stop points; raw values; wraps; draws | Domain; adapter |
|---|---|---|---|---|---|
| C1 | `func_80090E48`; C3 | `from_kazooie`, `sound_cooldown`, `sounds_on` | the main player's transformation, the mouth's model point (`model` C4), the medium, the air-bubble emitter (`subsystems::effects`, `func_8009FBB0`), the bubble sound (`sounds` `play_effect_with_volume`) with a random pitch when the cooldown is over | draw: the pitch. The C reads an undefined local in the sound's condition and multiplies it by 0; the assembly has no load and uses 0 [decompiler artefact, no DEVIATIONS row] | Banjo's or Kazooie's mouth; the cooldown at 0 |
| C2 | `func_80090F38`; C3 | `bubbles_left`, `burst_wait`, `bubble_wait`, `from_kazooie` | – | draws: the burst's kind (one draw of the generator), its count (integer ranges), the waits (float ranges), in the C's order | each kind |
| C3 | `func_80091110` (update) | the block | the cooldown's count-down; under water (`medium_class` 2) and not OFF: the frame's delta, the bubble wait, C1 per bubble, C2 at the burst's end (or the single burst in SINGLE), a random draw for RANDOM's mouth | draws as the C | each mode; the medium; the waits at 0 |
| C4 | `func_8009105C` (init), `func_80091054` (free), `func_80091030`, `func_800910BC`, `func_80091104`; 4d | the block | `set_mode` twice (the init) | the setters keep the low byte [wrap]; leaving OFF clears the waits, the count and the remainders | each mode from each |
| C5 | `func_80091290`, `func_800914FC`; 4d (the torpedo) | `trail_remainder`, `second_remainder` | the remap of the speed (`bt_core::math`), the model point by number (`model` C5), the frame's delta, the air-bubble emitter, its settings (the emitter's setters, Q in `animation.md` §0.3), its particles | two **stop points**, each after a store: the remainder (`trail_remainder` plus speed times delta) is stored, then its integer part converted (`truncate_to_i32`; the fraction kept); the same for `second_remainder` (the count unused). They stop for a remainder of 2^31 or more; the order is the C's own, no O6/O7/O8 exception (no O9 case) | the speed at the remap's ends; `wide` both |
| C6 | `_badust_entrypoint_11` (init), `_12`, `_13` (update) | the block; component switch | `_12`: the mode, the component switch (off for OFF), the trail's start; `_13`: by mode the trail (C7) or the idle (nothing) [D: `func_80800010_badust` is called without its argument; the player stays in `$a0`] | the mode stored as given; the switch knows 1–3 [O2] | each mode; a mode beyond |
| C7 | `func_80800010_badust`, `func_80800008_badust`; C6 | `trail_side` | state timer 8 (group 3); the footsteps' `step` (`footsteps` C8); C9 behind at the trail's side | the side alternates 0, 1 (the third case of the switch is not reached) | the timer done and not |
| C8 | `_badust_entrypoint_2`; C9, C10, 4d | – | 4d's smoke emitter (`smoke_emitter`), its settings (position, velocity, sizes, lifetime, fade), one particle | the emitter's call and setters first (logged); the fade's rate is a constant over the lifetime (a lifetime of 0 gives ∞, no trap); the velocity's components go to halfwords (`truncate_to_i32`, then the low half): from 2^15 to 2^31 they wrap [wrap: `as i16`], from 2^31 they stop (**stop point**, after the emitter's calls) | lifetime 0 and its smallest positive value; velocities inside, beyond the halfword range, at 2^31 |
| C9 | `_badust_entrypoint_4`; C7, C11, 4d | – | the yaw's direction, the player's position, the same emitter calls as C8 | as C8 | – |
| C10 | `_badust_entrypoint_1`, `_3`, `_5`, `_6`, `_7`, `_8`, `_9`, `_10`; 4d | `phase`, `skid_side` | the player's position, the floor (group 4), the speed; C8 or C9 per puff; `_7` the skid's draws (side, offsets, sizes) | the speed test (`_1`: faster than a literal) [threshold]; the phases step 0–1 and 0–2 in one counter | the speed at the test's edge; each side |

Exceptions: O6 none. O7: C9 repeats C8's emitter sequence; a private
`emit_smoke(world, position, velocity, sizes, lifetime)` serves both
(preferred). C10's eight functions are thin and stay.

## 3. State (ids T…)

| Original | Class | Becomes |
|---|---|---|
| the breath block (0x18) | game state | `BreathBubbles` (T1) |
| the dust block (0xC) | game state | `Dust` (T3) |
| `D_80117DB0` (the puff's particle script) | initialised data | `EffectsData::puff_script` (S2) |

## 4. Types (ids T…)

- **T1 `BreathBubbles`**: `sound_cooldown`, `burst_wait`, `bubble_wait:
  f32`, `bubbles_left: u8`, `from_kazooie: bool` [O1], `mode: BubbleMode`,
  `sounds_on: u8` [O1], `trail_remainder`, `second_remainder: f32`.
- **T2 `BubbleMode(u8)`** [O2]: `RANDOM` 1, `KAZOOIE` 2, `SINGLE` 3, `OFF` 4.
- **T3 `Dust { mode: DustMode, phase: i32, skid_side: u8, trail_side: u8 }`**.
- **T4 `DustMode(i32)`** [O2]: `OFF` 1, `TRAIL` 2, `IDLE` 3.
- Bounds: `BreathBounds` (`ModelBounds`, the particles, `EffectsWorld`,
  the generator, the sounds, `PlayerWorld`, `LifecycleWorld`);
  `DustBounds` (the same with `FootstepsBounds`).

## 5. Functions (ids F…)

| Id | Original | Rust item | Kind | Row | |
|---|---|---|---|---|---|
| F1 | `func_80090E48` | private `puff(world, player)` | ported | C1 | fixed |
| F2 | `func_80090F38` | private `roll_burst(world, player)` | ported | C2 | fixed |
| F3 | `func_80091110` | `update_breath_bubbles` (update) | ported | C3 | fixed |
| F4 | `func_8009105C`, `func_80091054`, `func_80091030`, `func_800910BC`, `func_80091104` | `init_breath_bubbles` (init), `free_breath_bubbles` (free; empty), `BreathBubbles::set_single_burst` (private), `set_mode(i32)`, `set_sounds_on(i32)` | ported | C4 | fixed |
| F5 | `func_80091290`, `func_800914FC` | `bubble_trail(world, player, speed, wide: bool, point: i32)`, `bubble_trail_default(…, speed, wide)` (EW, new) | ported | C5 | fixed |
| F6 | `_badust_entrypoint_11`, `_12`, `_13` | `init_dust` (init), `Player::set_dust_mode(i32)`, `update_dust` (update) | ported | C6 | fixed |
| F7 | `func_80800010_badust`, `func_80800008_badust` | private `update_trail`, `update_idle` (empty) | ported | C7 | fixed |
| F8 | `_badust_entrypoint_2` | `spawn_puff(world, player, position, velocity, start_size, end_size, lifetime)` | ported | C8 | fixed |
| F9 | `_badust_entrypoint_4` | `puff_behind(world, player, yaw, distance)` | ported | C9 | fixed |
| F10 | `_badust_entrypoint_1`, `_3`, `_5`, `_6`, `_7`, `_8`, `_9`, `_10` | `puff_alternating`, `puff_at(yaw, speed)`, `puff_low(yaw, speed)`, private `ring_puff(height, yaw, speed, rise)`, `skid_puff`, `puff_burst`, `puff_cycle`, `landing_rings(height)` (EW, new) | ported | C10 | fixed |
| F11 | `func_80090E40`, `_badust_entrypoint_0` | – | dropped: sizes (D-20) | – | fixed |

27 originals: 25 ported, 2 dropped; one helper (`emit_smoke`). F8 has
seven parameters (the limit; the original's own).

## 6. The cut

Two files: `effects/breath.rs` (a leaf of `effects`), `effects/dust.rs`
(the mapping's module). The longest functions, C3 and C5 (about 60 lines
each), keep their order; no helper beyond `emit_smoke`.

## 7. Idioms

- Draws: one statement per draw, in the C's order (the generator's
  sequence is compared).
- C1's undefined read: write the condition as the assembly has it (the
  sound when the cooldown is over); a comment cites the artefact.
- C6's missing argument [D]: the port passes the player.

## 8. Names (ids N…)

| Original | Name |
|---|---|
| the breath's +0x0D, +0x0F | `from_kazooie`, `sounds_on` |
| the dust's +0x04, +0x08, +0x09 | `phase`, `skid_side`, `trail_side` |
| `_badust_entrypoint_1` … `_10` | by what each spawns (§5 F10) |

## 9. For the specification and the adapter

The group's rules: §0.4. This unit:

- State: the two blocks; the medium; state timer 8; the main player's
  transformation; the generator's seed.
- Run for real: the generator (its draws in the C's order), the remaps,
  state timer 8 (level 1), the sounds and the footsteps' `step` (same
  `effects` module; their audio and 4d callees are stubs).
- Stubs: the emitters and their setters, particles (4a, 4b, 4d), the
  model points (AW).
- Thresholds: C3's waits at 0; C5's remap ends; C10's speed test; C1's
  cooldown.
- Specials: C5's remainders just below and at 2^31 (the stop: the
  original's exception, the port's panic, after the store); C8's
  velocities at 2^15 and 2^31, its lifetime 0.

## 10. Considered and rejected

- **Merging `puff_at` and `puff_low`:** they differ in one literal; 4d
  calls both by name.
- **Dropping `second_remainder`:** the original stores it; the block's
  bytes are compared.

## 11. Open questions

Group questions: `animation.md` (none specific to this unit).

## 12. Checks

- [x] The C of all 27 functions read in full; the assembly of
      `func_80090E48` for the undefined read; each once in §5.
- [x] Stop points: C5 (after a store, the C's order), C8 (after the emitter's calls); wraps: C4's bytes, C8's halfwords.
- [x] Thresholds: C3, C5, C10 (§9).
- [x] Pointers into tables: the puff script by name in S2 [O14].
- [x] Flags and closed sets: O1, O2.
- [x] No `&mut` output.
- [x] Grep: no breath or dust type in the crates; `EmitterId`, `Emitter`
      of `bt_render::particles` used.
- [x] Declarations compile.
- [ ] Not checked: whether the particle setters' names of `bt_render`
      match the four `func_800BA…` calls one to one.
