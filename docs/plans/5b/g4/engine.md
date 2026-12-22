# Plan: `actors::bosses::hag1` — the engine and the drill (from `ch/digger/boss.c`, decomp `dd255b2`; `hag1/engine.rs`)

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

> **Plan check 5b-4 (2026-12-22):** the callees, messages, flag accessors, module paths and the group's services bounds are aligned with main (`main` at `3c78a01`) and with the checked 5b-1 plans; `hag1.md` §0.6 maps every callee of the six TUs to main's item. The record of every change, the items main lacks and the open questions is `claude-workspace/wave5/coord/plancheck/PC_5b-4.md`.

Read `hag1.md` §0 first.

## 1. Summary

Two parts of the machine's block, run by the machine's update
(`machine.md` C9) and switched by Grunty's script:

- the **engine**: a mode (off, starting, running, idling, stalling)
  with a loop sound each, a bob of the hull from a sprite animator
  (posed on three bones), exhaust puffs from bone 7, coughs while few
  interior targets are left, a blast that pushes a player behind the
  machine, and a stall with six timed bangs;
- the **drill**: a mode (stopped, slow, fast) the speed approaches, the
  bit's angle on bone 0x2A, its loop sound, and the fling of players in
  front of a turning drill (which also pauses Grunty's charge).

## 2. Contract (ids C…)

No stop, no wrap, no draw unless said. "The speed" is the machine's
`Motion::speed`; remaps are `bt_core::math::scalar::remap_clamped`, order as the C.

| Id | Original; callers | Reads / writes | Calls, in order | Stops, draws | Domain; adapter |
|---|---|---|---|---|---|
| C1 | `func_80803E10`; `machine` C8 | `Engine` | the three sounds 0; `cough_timer` := `next_float_in(0.85, 2.5)`; `bob` := a new sprite animator (4b `func_800E8B74(0)`), its frame table set (`func_800E8D5C`, the frames, 3) | **Draw:** one | – |
| C2 | `func_80803E84`; `machine` C9 | `Engine`; the loop sounds | by `mode` (§6.1); then C4 | **Draws:** one when a cough starts | **modes 0 to 4 and one other** |
| C3 | `func_808040D8`; `machine` C10 | `bob`, the three sounds | `bob` set → freed (4b), 0; the three loops released (`kit::audio`) | – | `bob` 0 and set |
| C4 | `func_80804140`; C2 | the animator | its rate := remap(speed, 0..350 → 15..25) as an integer; its step := remap(speed, 0..350 → 0.35..0.2) (4b's two setters) | – | the speed at 0, 350 and beyond |
| C5 | `func_808041E4`; `machine` C2, `moves`, Grunty | `mode`, `timer`, the sounds | `mode`; OFF → the three loops released; STARTING → timer 1.4; RUNNING → idle and start released; IDLING → run and start released; STALLING → all three released, timer 0 | – | each mode and one other |
| C6 | `func_808042D8`; Grunty | – | `mode` | – | – |
| C7 | `func_808042FC`; `machine` C6 | the bone overrides | `mode` ≠ OFF → the animator's value (as `f32`); the scale 1 / the model skeleton's length (`_dbskeleton_entrypoint_1`); translation overrides of bones 3 (+value), 10 (−value), 24 (−value) | – | OFF and other |
| C8 | `func_808043D8`; C2, C9 | – | bone 7's position (`kit::skeleton`) found → an emitter (one), its colour (`EngineData::puff_colours[colour]`), emitted from the bone to the machine's position at the scale with the puff particles | – | bone not found |
| C9 | `func_80804450`; C2 | `timer` | §6.2 | C8's | each threshold crossed and not; the end |
| C10 | `func_80804644`; C9 | – | `at < now && before <= at` | – | equalities on both sides |
| C11 | `func_80804680`; C2 | the player's velocity | bone 7 found → 150 ahead along the yaw; the ray 1000 long at yaw − 180; `nearest_player_in_cone(from, ray, 650, 325, -1)` → a player: the push of remap(distance, 0..650 → 1400..100) along the angle from the bone to the player (4c `func_800F48BC`) | – | no player; the distance at 0 and 650 |
| C12 | `func_80804784`; `machine` C8 | `drill.sound` | 0 | – | – |
| C13 | `func_808047A8`; `machine` C9 | `Drill` | by `drill.mode`: 0, 1, 2 → `speed` towards 0, 0.2, 1 by frame time × 0.4 (4a `approach`), C18(mode ≠ 0); then C15; pitch remap(speed, 0..1 → 0.7..1.1), volume remap(→ 22000..32000) as an integer; no sound yet → the next sound's pitch and volume (preset); the drill loop (on while speed > 0); a sound → its pitch and volume | – | modes 0 to 2 and one other (no approach, no fling) |
| C14 | `func_808049A8`; `machine` C10 | `drill.sound` | released | – | – |
| C15 | `func_808049DC`; C13 | `drill.angle` | += remap(speed, 0..1 → 0..300) × frame time; normalised to 0..360 (`func_800136E4`) | – | the angle at 360 |
| C16 | `func_80804A50`; Grunty, `moves` | `drill.mode` | – | – | [D] a result declared, none returned (unread) |
| C17 | `func_80804A7C`; `machine` C6 | – | bone 0x2A's rotation override by `drill.angle` | – | – |
| C18 | `func_80804AC8`; C13 | the players | active → each slot 0 to 7 in use (4c), present (`func_800F6478`) and with status bit 28 (`func_800F581C`): the launch velocity (`func_800F018C`) from the machine's position 275 up towards the point 1300 ahead 275 up, for the player's position; `func_800F7A2C(player, 6, velocity)` (4c, the launch); `moves::pause_charge(grunty)` | – | inactive; each player condition |

Exceptions: none of O6, O7, O9.

## 3. State

| Original | Class | Becomes |
|---|---|---|
| machine +0x08 .. +0x17 | game state | `Engine` (T1) |
| machine +0x18 .. +0x23 | game state | `Drill` (T3) |
| `D_80809F3C`, `D_80809F40` | initialised data | `EngineData::puff_colours` |
| `D_80809F44`, `D_80809F5C`, `D_80809F74`, `D_80809F88` | initialised data | `EngineData::cough_sounds` (0 to 3 in that order) |
| `D_80809F98` | initialised data | `EngineData::bob_frames` |
| `D_80809FB0`, `D_80809FC0`, `D_80809FD0`, `D_8080A028` | initialised data | the start, run, idle and drill sounds |
| `D_80809FE0` | initialised data | `EngineData::puff_particles` |

## 4. Types

Declarations: `workers/p5/g5b4/src/hag1/engine.rs` (compiled).

- **T1 `Engine`**: `mode` +0x08, `burst` +0x09, `bob: AnimatorId` +0x0A,
  `run_sound`, `idle_sound`, `start_sound` +0x0B .. +0x0D, `timer`
  +0x10, `cough_timer` +0x14.
- **T2 `EngineMode(u8)`**: `OFF` 0, `STARTING` 1, `RUNNING` 2, `IDLING`
  3, `STALLING` 4 (O2).
- **T3 `Drill`**: `mode: i16` +0x18 (O2: 0 to 2), `sound` +0x1A, `angle`
  +0x1C, `speed` +0x20.
- **T4 `EngineData`**. Constants (p): the speed range 350, the bones 3,
  7, 10, 24, 0x2A, the blast's 150, 1000, 650, 325, 1400, 100, the
  fling's 1300 and 275, the stall's thresholds (§6.2).

## 5. Functions (ids F…)

| Id | Original | Rust item | Kind | Row |
|---|---|---|---|---|
| F1 | `func_80803E10` | `engine::init` | ported | C1 |
| F2 | `func_80803E84` | `engine::update` | ported | C2 |
| F3 | `func_808040D8` | `engine::release` | ported | C3 |
| F4 | `func_80804140` | `engine::bob_speed` | ported | C4 |
| F5 | `func_808041E4` | `engine::set_mode(world, machine, EngineMode)` | ported | C5 |
| F6 | `func_808042D8` | `engine::mode(world, machine) -> EngineMode` | ported | C6 |
| F7 | `func_808042FC` | `engine::pose_bob(world, machine, BoneOverridesRef, model)` | ported | C7 |
| F8 | `func_808043D8` | `engine::puff(world, machine, scale, colour)` | ported | C8 |
| F9 | `func_80804450` | `engine::stall` | ported | C9 |
| F10 | `func_80804644` | `engine::crossed(now, before, at) -> bool` | ported | C10 |
| F11 | `func_80804680` | `engine::blow_players` | ported | C11 |
| F12 | `func_80804784` | `engine::drill_init` | ported | C12 |
| F13 | `func_808047A8` | `engine::drill_update` | ported | C13 |
| F14 | `func_808049A8` | `engine::drill_release` | ported | C14 |
| F15 | `func_808049DC` | `engine::drill_turn` | ported | C15 |
| F16 | `func_80804A50` | `engine::set_drill_mode(world, machine, mode: i16)` | ported | C16 |
| F17 | `func_80804A7C` | `engine::pose_drill(world, machine, BoneOverridesRef)` | ported | C17 |
| F18 | `func_80804AC8` | `engine::fling_players(world, machine, active)` | ported | C18 |

18 originals, all ported.

## 6. The cut

### 6.1 The engine's update (C2)

STARTING: the start loop on (`kit::audio`); `step_timer(timer)` ran out
→ C5(RUNNING). RUNNING: pitch remap(speed, 0..350 → 0.85..1.1), volume
remap(→ 25000..32000) as an integer; no run sound yet → the preset
pitch and volume; the run loop on; a sound → its pitch and volume;
`interior_targets_left` (hag1; [D] the C calls it with no argument, it
reads none) under 2 and the cough timer out (`func_800D90A4`) → a quick
cough (sound 0), `cough_timer` := `next_float_in(0.85, 2.5)`, `burst`
4; C11; an odd frame (`func_8001210C(1)`) → `burst` > 0: C8(1.25,
colour 0) and `burst` − 1; else C8(1.0, colour 1). IDLING: the idle
loop on. STALLING: C9. OFF: nothing.

### 6.2 The stall (C9)

`before` := `timer`; `finished` := the timer stepped up towards 4
(`func_800D91EC`); for each crossing (C10) in order: 0.1 and 0.4 →
cough sound 0, C8(1.0, colour 0); 1.2 → sound 2, C8(1.25, 0); 2.0 →
sound 0, C8(1.0, 0); 2.4 → sound 1, C8(1.0, 1); 3.4 → sound 3,
C8(1.5, 0). `finished` → C5(OFF).

## 7. Idioms

- The preset of pitch and volume before a loop starts (C2, C13) sets
  the sound system's "next sound" values (4a `kit::audio`'s pattern in
  5b-2): kept in that order.
- C18 pauses Grunty's charge through the partner (R-other).

## 8. Names

| Original | Name |
|---|---|
| +0x08 modes | **off**, **starting**, **running**, **idling**, **stalling** |
| +0x09 | the start's **burst** of dark puffs |
| +0x0A | the hull's **bob** (a sprite animator) |

## 9. For the specification and the adapter

- **State:** `Engine`, `Drill`; the animator's rate, step and value (4b's
  adapter); the loop sounds; the players' velocities.
- **Cases:** each mode with its timer at the end and before; each stall
  threshold crossed exactly (equal `before` and `at`); the speed at the
  remaps' ends; the drill's modes; the fling's three player conditions;
  the blast with and without a player in the cone.
- **Random:** C1, C2 (the cough timer): fix the draws.

## 10. Considered and rejected

- **One mode type for engine and drill:** different ranges and sizes
  (`u8` and `i16`, O1); two types.

## 11. Open questions

None of its own.

## 12. Checks

- [x] All 18 functions read in full; each once in §5.
- [x] Draws C1, C2; no stop; the drill's angle is normalised, not
      wrapped by overflow.
- [x] Declarations compile.
- [ ] Not checked: 4b's names of the sprite animator's entries
      (`func_800E8B74`, `func_800E8C08`, `func_800E8C58`,
      `func_800E8D28`, `func_800E8D5C`, `func_800E8DB0`); 4c's names of
      `func_800F48BC`, `func_800F7A2C`, `func_800F018C`, `func_800F581C`.
