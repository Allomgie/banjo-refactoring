# Plan: `actors::transformations::detonator` (from `ba/pulse.c`, `bs/tnt.c`, decomp `dd255b2`)

> **Progress note (group T1; kept current at each clean point; a resumed run starts here)**
>
> - **Cut into units:** U1 `detonator` (`ba/pulse`, `bs/tnt`; this plan
>   also holds the group decisions G1 to G12, the group's calls table and
>   the questions of several units), U2 `vehicle_swim` (`bs/tntswim`,
>   `bs/vanswim`), U3 `van` (`ba/van`, `bs/van`, `ch/fair/coin`), U4
>   `washing_machine` (`ba/washer`, `bs/washer`, `ch/laundry`), U5
>   `snowball` (`ba/snowll`, `bs/snowball`). 329 functions, 5,008 lines.
> - **Read in full:** the C of all twelve TUs (compact dumps in
>   `workers/p4d/t1/tools/c_*.txt`); the washer's hook tables (its data
>   file, by symbol); the mapping entries of all TU parts; the §3
>   documents (stage F record, interface plans 4d and 4c with answers,
>   QUESTIONS_W4_W5 parts A to C, E, E2; ARCHITECTURE §4.1, 4.2, 4.12,
>   4.13, 4.20 and the decision log; PORTING_GUIDE §3, §6 to §8 and the
>   cited rules; VERIFICATION §3, §4; REVIEW_CRITERIA §4, §5); the 4c-3
>   plans; the 4c and 4b rows of every callee (`tools/callees.py names`);
>   T3's `stony.md` (its G-decisions are followed where the same case
>   arises).
> - **Done:** U1 to U5, all of the group's scope (plans `detonator.md`,
>   `vehicle_swim.md`, `van.md`, `washing_machine.md`, `snowball.md`;
>   `src/detonator.rs`, `vehicle_swim.rs`, `van.rs`, `washing_machine.rs`,
>   `snowball.rs` compile; getters written as literal functions by
>   `tools/expand_getters.py`). U4 keeps the stick-speed and ground helpers
>   per module (G12; the shared helper is in its §10).
> - **Alias check:** `tools/check_aliases.py` reads the oracle build's
>   linker map (`oracle_build/us`, read-only): 329 functions, 322 literal
>   `#[doc(alias)]` exactly once each, the 7 dropped originals (G9: size and
>   empty functions, listed in the script and in each plan's §5) none;
>   0 mismatches.
> - **State names (Q-4dS1-13):** all 49 states named (U1 11, U2 8, U3 10,
>   U4 11, U5 9), for 4c-3's block.
> - **Unit questions added since U3:** Q-4dT1-13, 14 (`washing_machine.md`),
>   Q-4dT1-15, 16 (`snowball.md`).
> - **Next:** the final answer.
> - **Answers applied (2026-11-18):** Q-4dT1-1 (P1-02, against the planner:
>   G2's byte views call `StateScratch::byte`/`set_byte`), -2 (P4-08), -3
>   (P1-04), -4 and -15 (P1-05: the owners declare the flags, options and
>   traits as (P); `FUSE_LIGHT` stays a module constant), -5 (P2-18), -6
>   (P1-11), -7 (P2-36: `GridWorld::send_message_around`), -8 (P4-17), -9
>   (P3-19), -10 and -13 (P4-01), -11 and -16 (P2-122), -12 and -14
>   (P2-169). Open: none.
> - **Round 2 (2026-11-18):** part A's requests (P4-01): 4a's queue timing confirmed
>   (`van.md` §3, §11) and the laundry's `velocity` / `gravity` views
>   (`washing_machine.md` §2 C19, §3, §11; crate doc of `spawn_laundry`); the crate's
>   interface copies brought to the interface's new forms. Open: none.

## 1. Summary

The detonator (Grunty Industries' TNT form, transformation 0xF, class
`StateClass::DETONATOR`, 12): eleven states in `bs/tnt.c` (idle, hop,
jump, fall, self-detonation, detonation at a target, death, drone,
knockback, bounce, rest), the family's session (the collision size, the
shadow, the stick zones, the egg option, the pulsing tint of the fuse
light) and the blast's effects. `ba/pulse.c` is the pulse block that
drives the tint: a value ramping up and down between 0 and a period.

Shape: the block `DetonatorPulse` (4d T5) with three methods in
`transformations::detonator`; the states in `transformations::detonator::states`
in the 4d family pattern (4d §4.1): hooks `<state>_<script>`, getters
`<state>_hook`, the session `enter_detonator_session` /
`leave_detonator_session` / `update_detonator_session`, the bundle
`DetonatorBounds`. The swim states of `bs/tntswim.c` are U2's; they call
the session, the interrupt and the detonation request of this unit.

### Group decisions (G…; fixed for U1 to U5 unless marked, cited by the other plans)

- **G1 (fixed) [O2, O3].** A state's phase word stays raw in the scratch
  (`u32` view); the phase is a private `enum` with `fn of(word: u32) ->
  Option<Self>`, `None` running no arm (the original's `switch` has no
  `default`); a phase setter takes the enum and stores `phase as u32`
  where the original stores. As T3 G1.
- **G2 (fixed form) [O3; P1-02].** A byte of the scratch has a getter and
  a setter, `fn <name>(scratch: &StateScratch) -> u8` and `fn
  set_<name>(scratch: &mut StateScratch, value: u8)`, each one line over
  4c-3's `StateScratch::byte(index)` / `set_byte(index, value)`, the index
  counted from +0x15C (+0x160 is index 4); the byte order lives in 4c-3
  only (Q-4dT1-1, P1-02; the shift-and-mask form in §10).
- **G3 (fixed) [D].** A float passed as its bit pattern through a K&R or
  `int` parameter (`0x3FC00000` as an `int`) is the float the pattern
  stands for; the port writes the decimal literal when it is exact
  (`1.5`), else `f32::from_bits(<pattern>)`. One DECOMP_NOTES row per TU.
- **G4 (fixed) [D].** A call without its arguments (`bstnt_entrypoint_3()`,
  `_basudie_entrypoint_8()`, `func_8009BC34()`, `baanim_getAnimCtrlPtr()`)
  passes the player still in `$a0`: the port passes `player`. Checked in
  the C for all five TUs of the group (not against the assembly): every
  such call is the first call of its function and no statement before it
  touches `$a0` (assignments of the argument to a local only). The one
  case of another kind is `bsvan_entrypoint_15`, a deferred callback,
  whose first call gets the deferred word (the slot) in `$a0` (U3). An
  assembly check, if wanted, disassembles `oracle_build/us` only. A K&R function declared with fewer
  parameters than a caller passes ignores the extra one.
- **G5 (fixed).** A hook or helper declared `int`/`s32` without a
  `return` returns nothing (`StateHook<W>` has no result; no caller reads
  `$v0` — checked per function in each plan's contract).
- **G6 (fixed).** Table entries that are another module's function become
  thin hooks of the family (4d §4.1), private, one per target and family
  module: `answer_interrupt_hook` (`func_80099B94`),
  `answer_interrupt_later_hook` (`func_80099AA8`), `death_interrupt_hook`
  (`_basudie_entrypoint_11`), `drone_interrupt_hook`
  (`_bsdrone_entrypoint_3`); each documented as "the table's entry
  `<original>`".
- **G7 (fixed).** A 4c callee of level 1 to 3 is called on the block or
  the player; a level-4 callee through its 4c service trait (4c §6.4); a
  method the 4c group plan names and its trait lacks is R-up on that
  trait, marked "(R-up)" in the calls table (demands: Q-4dT1-2). A
  library callee (bt_core, bt_render, bt_audio) is called directly.
- **G8 (fixed).** State ids are 4c-3's constants; T1 proposes the names of
  its 49 states (each plan's N1; Q-4dT1-3). The interrupt codes a family
  answers, the message codes it sends and its sound, script and asset
  references are constants of the family's module (`impl InterruptId {
  pub const … }` beside the hooks).
- **G9 (fixed).** Empty originals (`func_80800060_bstnt`,
  `bapulse_entrypoint_2`) are dropped: no read, no write, no call; their
  call sites drop the call. Size functions (`bapulse_entrypoint_0`,
  `bavan_entrypoint_0`, `bawasher_entrypoint_0`, `basnowball_entrypoint_0`)
  are dropped (D-20). Duplicates are one item with both aliases.
- **G10 (fixed).** Particle, sound and other ROM scripts the TUs name by
  symbol are `ParticleScriptRef` / `SoundScriptRef` constants by symbol
  (O14), declared in the family's module; their contents are not in the
  plans.
- **G11 (fixed; U2).** The swim pair is one module over a parameter type
  (U2 §4, G-decision there).
- **G12 (preferred; U3/U4, Q-4d-6).** The van and the washing machine stay
  two modules; shared helpers only where U4 §6 names them.

## 2. Contract (ids C…)

Wraps: none (no integer arithmetic but byte counters that cannot wrap:
the blast reach counts 10 down to 0 under a `max`). Random draws: the
hop's sound pitch (C17) only; the rest draw in their callees (stubs).
Stop points: the three float-to-integer conversions named in C6, C9,
C14; none is reachable in the game (the inputs are literals, a byte or a
clamped fraction). "Calls" in the original's order; names from §5
"Calls".

| C | Original (callers) | Reads / writes | Calls | Stop points | Raw values | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|
| C1 | `bapulse_entrypoint_1` (C14) | pulse `period`, `value` | `remap_clamped(value, 0, period, 0, 1)` | none | [D] declared `void` and with the period as a word: at the machine level the period is passed as the float and the result is the remap's (`$f0`), which C14 reads | period 0.15 in the game (C2); spec any | block pointer at +0xE8 | – |
| C2 | `bapulse_entrypoint_3` (C3) | writes `descending` false, `value`, `period` | none | none | – | (0, 0.15) in the game | – | – |
| C3 | `bapulse_entrypoint_4` (C14) | all three fields | frame time (passed in, G7 of 4d §4.2), `fmod` | none | – | frame time ≥ 0; `period` 0 (never stored) gives `fmod(x, 0)`: NaN, as the original | – | – |
| C4 | `func_80800000_bstnt` (C9 x1, C10 x1) | – | `play_effect_with_volume(IGNITE_SOUND, 1.0, 0x7FFF)` | none | – | – | – | – |
| C5 | `func_80800028_bstnt` (K&R), `func_8080009C_bstnt` (duplicates: the C differs only to match the register allocation) | fuse source byte (G2) | `finish_source(byte)` when not 0; byte := 0 | none | the byte as `SourceId` | 0 or a live source | – | – |
| C6 | `func_80800068_bstnt` | fuse source byte | `start_source(player, None, FUSE_SOUND)` | none | the result's low byte stored | – | – | – |
| C7 | `func_808000D4_bstnt` (C9, C14 via C9) | step timer 2; pulse; tint | if step timer 2 is 0: C2 (0, 0.15), `set_tint_enabled(true)`, `set_tint(255, 255, 255, 255)`; then timer 2 := `time` | none | – | `time` 10.0 or 0.1 (literals) | – | – |
| C8 | `func_80800164_bstnt` (C15, C16, C17, C18, C20) | – | stick zone position, zone; `set_target_speed(0)` or `set_target_speed(lerp(position, 30, 600))` | none | – | zone 0 / not 0 | – | – |
| C9 | `func_808007EC_bstnt` (self-detonation phases; C10) | word 0 (phase), float 0 (spin speed), float 1 (drawn yaw) | store the phase first; 1: animation once smooth (0xE6, 1.5 G3), modes, target speed 0, C7(10); 2: C12 start (10), C11, `change_health(-1)`, `set_model_facing(3)`, spin speed 800, yaw read, `set_drawn_yaw`; 0: ideal yaw := drawn yaw, `apply_ideal`, `set_model_facing(1)`, C7(0.1), `reset_fall_limits`, pitch ideal 0, roll ideal 0 | none | phase stored **before** the calls | phase 0, 1, 2 (literals) | – | – |
| C10 | `func_8080092C` exit, `func_80800960` enter, `func_80800998` update, `bstnt_entrypoint_0` getter (0x10E) | words 0, floats 0 and 1 | exit: C12 reset, C5, C9(0); enter: C12 restore [G4 inside C12], (`func_80800060` dropped, G9), word 0 := 0, C9(1); update: frame time, `align_to_floor(false)`, in water: gravity -10, terminal -20; phase 1: animation marks 0.1587 → C6, 0.277 → C4, 0.434 → C9(2); phase 2: C5, drawn yaw += spin × frame time (`normalize_degrees`), `set_drawn_yaw`, animation timer > 0.78 → spin := `max_f32(0, spin − 750 × frame time)`, mark 0.5 → C11b, spin 0 → idle; then C12 count, C14, `set_state` | none | – | phase word any (G1) | – | – |
| C11 | `func_808002AC`, `func_8080030C` (K&R), `func_808004F8` (K&R), `func_80800554`, `func_808005F4` (the blast's effects; C9, C21) | – | `05F4`: position, `impact_shake(3, 2)`, `play_sound(BLAST_SOUND, 1.0, 0x7FFF)`, then `04F8`, `030C`, `02AC` at the position; `02AC`: two `create_from_script` (counts 8, 0xC); `030C`: move-group slot emitter 8, `run_particle_script`, lifetime 0.43, frame rate 19/0.43, eight directions in 45° steps, two rings (`vec3::set` at pitch 0 and −45, lengths 480 and 430) each `set_velocity_cone` with the six components as `s16`, `spawn(1)`; `04F8`: `camera move_towards(player_view, pos, 80)` from a zero vector, one script; `0554` (C11b): position, moved 20 and 45 towards the camera, two scripts on slot emitter 8 | `030C`'s twelve float→`s16` conversions per direction: unreachable (lengths and angles are literals; |component| ≤ 480) | `05F4` returns `s32` without `return`: G5; `0554`'s position local is an `s32` the getter writes three floats over (the pad behind it): a `Vec3` local in Rust [D] | – | – | `04F8`'s argument `pos` is unused (it builds its own) |
| C12 | `func_80800668`, `func_80800694`, `func_808006B4`, `func_808006EC`, `func_80800720` (the blast reach; C9, C10) | reach byte (+0x169, G2); flag 0x32; hit spheres | `0668`: `HitSpheres::reset`, flag clear; `0694`: `restore` [G4]; `06B4`: byte := frames, flag set, sphere 1 radius 200; `06EC`: sphere 1 radius 30, flag clear; `0720`: byte := `max_f32(byte − 1, 0)` as `u32`, then if 0: `06EC` | `0720`'s float→`u32` conversion: unreachable (a byte minus one) | the conversion stores the byte's low 8 bits | frames 10 (literal) | – | `0668`, `06B4`, `06EC` declared `int` without `return` (G5) |
| C13 | `bstnt_entrypoint_2` leave session (K&R; every exit hook, U2), `bstnt_entrypoint_3` enter session (K&R; every enter hook, U2) | target word, pending byte, unread byte, step timer 2 | leave: `next_is(DETONATOR)`; if not: egg option off, shadow 1.0, pitch `reset_rate`, roll `reset_angular_velocity`, `pop_zone`, collision `reset_size`, tint off. Enter: `previous_is(DETONATOR)`; if not: target := none, pending := 0, unread byte := 0, step timer 2 := 0, shadow 0.899993896484375 (as written), pitch rate (1000, 12), roll angular velocity (1000, 12), `push_zone`, zone max 0 := 0.12, 1 := 1.0, collision size (85, 38), egg option on | none | – | previous / next state in or out of class 12 | the next/previous state's row | – |
| C14 | `bstnt_entrypoint_4` update session (K&R; every update hook, U2) | step timer 2, pulse, tint, pending byte | step timer 2 counts down: on reaching 0 tint off (pulse `_2` dropped, G9); else if > 0: C3, C1, tint := `remap_cosine_eased(C1, 0, 1, 0, 255)` as `s32`, `set_tint(255, t, t, 255)`; then pending := 0 | the tint's float→`s32` conversion: unreachable (C1 clamps to 0..1); spec stopping input: period 0 makes C1 NaN | the `s32` passed on as the tint's channel (low byte taken by the callee) | – | – | – |
| C15 | `func_80801058`, `func_80801080`, `func_80801190`, `bstnt_entrypoint_5` (death 0x104) | – | exit: `leave_death_in_place` [G4], C13 leave; enter: C13 enter [G4], `start_death_in_place(50.0 G3)`, C11b, position, `04F8`, `030C`, `02AC`, `play_sound(DEATH_SOUND, 1.0, 0x7FFF)`, `play_step_sound`, four `create_from_script` (counts 1, 1, 1, 9); update: `update_death_in_place` [G4], C14 | as C11 | – | – | – | – |
| C16 | `func_808011CC`, `func_808011F4`, `func_8080121C`, `bstnt_entrypoint_6` (drone 0x105) | – | C13 enter [G4] then `drone_enter`; `drone_update` [G4] then C14; C13 leave [G4] then `drone_exit` | none | – | – | – | – |
| C17 | `func_80801980` (hop phases), `func_80801C0C` enter, `func_80801C3C` update, `func_80801E20` exit, `bstnt_entrypoint_11` (hop 0x108) | word 0, float 0 (landing speed) | phase setter stores the word first; 1: `play_sound(HOP_SOUND, next_float_in(0.96, 1.04), 10000)`, `step(4)`, modes, stick → ideal yaw (distance not 0), target yaw, C8, velocity, animation 0xE2 subrange 0..0.4008 with duration `remap_clamped(speed, 30, 600, 0.35, 0.7)`, vertical velocity `remap_clamped(speed, 30, 600, 346.75, 693.5)`; 2: end 0.651 duration 3; 3: end 0.93 duration 0.7; 4: landing speed := horizontal speed × 0.25, turn mode 3, target speed, `step_variant(0)`, end 0.93 duration 0.7; 0: pitch, roll ideal 0. Enter: C13 [G4], word 0 := 0, phase 1. Update: C8, velocity (dropped value), per phase (C18's air decision in 1 to 3; in 4 the target, `align_to_floor`, stopped → phase 1 or idle, else target speed := landing speed, C19), in water → 0x111, C14, `set_state`. Exit: phase 0, C13 leave | none | the update's `switch` on the word as `u32` | phase any (G1) | – | – |
| C18 | `func_808001C8` (air decision; C17) | – | A pressed (button 8) → jump; C21 → self-detonation | none | `state` in, raw state out | – | – | – |
| C19 | `func_80800218` (ground decision; C17, C24) | pending byte | first person requested → `request_drone(Look)`; A → jump; C21 → self-detonation; pending and stable → detonation at target | none | – | – | – | – |
| C20 | `func_80801258` enter, `func_808012F8` update, `func_80801464` exit, `bstnt_entrypoint_7` (fall 0x106) | word 0 | enter: C13 [G4], animation controller (0xE5, start 0.5036, duration 0.7, type 3), modes, word := 0; update: `align_to_floor`, C8, velocity (dropped), phase 0: `about_to_land(0x82)` → end 0.6538, phase 1; 1: stable → `settle_steps`, target speed 0, end 1.0 duration 1 (int literal), phase 2; 2: nothing; in water → 0x111; stable and (zone > 0 or phase 2 and stopped): flag 0x19 → `request_drone(Transform)` else idle; C14; `set_state`. Exit: pitch, roll ideal 0, C13 leave | none | – | phase any | – | – |
| C21 | `bstnt_entrypoint_8` (detonation requested; C17 to C20, C24, U2) | – | B (button 9) pressed? health ≥ 2 → true; else `start_track(DENIED_JINGLE)` and false | none | – | health any | – | – |
| C22 | `func_8080150C` enter, `func_8080166C` update, `func_808018D0` exit, `bstnt_entrypoint_9` (jump 0x107) | word 0 | enter: C13 [G4], animation controller (no smooth, 0xE2, subrange 0..0.4008, duration 1, once), modes, yaw velocity bounded (1200, 10), stick → ideal yaw, target yaw, C8, velocity at the target speed, vertical 693.5, gravity −1200, `play_hop_cycle(1.35, 1.45)`, word := 0; update: C8, A released and rising → `reset_gravity`; phases 0 to 3 (land test, end/duration, `settle_steps`, slide at a quarter speed, turn mode 3, stopped → hop or idle); falling in water → 0x111; C21 → 0x10E; stable and A → jump; C14; `set_state`. Exit: `reset_gravity` [G4], pitch, roll ideal 0, C13 leave | none | – | phase any | – | – |
| C23 | `bstnt_entrypoint_10` (interrupt of nine detonator states and U2's five) | target word, pending byte | interrupt 0x42: target := `Interrupt::marker`, pending := 1, `set_reply(ACCEPTED)`; any other: `answer_interrupt` | none | the marker as it comes (may be none: see C24) | any `InterruptId` | – | – |
| C24 | `func_80800B60` (target phases), `func_80800CB0` exit, `func_80800CD8` enter, `func_80800D08` update, `bstnt_entrypoint_1` (detonation at target 0x10D) | word 0, target word | phase setter stores the word first; 1: animation once smooth (0xE2, 0.7 G3), modes, `send_to_marker(target, TARGET_STAND_POINT, 0)`, the reply vector, position, `yaw_towards_point`, ideal yaw, `GotoMove` reset / destination / duration 0.7 (G3) / `start_goto`; 2: animation (0xE3, 3.4 G3), modes, target speed 0, `marker_position(target)`, yaw from target to player (as written: the argument order makes the player face away from it), ideal yaw. Enter: (`0060` dropped), word := 0, phase 1. Update: phase 1: `arrived` → phase 2; phase 2: marks 0.1183 → C6, 0.592 → C4, 0.65 → close eyes, 0.665 → `send_to_marker(target, TARGET_DETONATE, slot)` and C5, 0.85 → open eyes, stopped → idle; C14; `set_state`. Exit: C5 [G4], open eyes | none | – | phase any; **the target none** (an interrupt 0x42 without a marker): the send and the position read through null: panic "detonator target without a marker" (glitch candidate, G) | the target as `MarkerId` (O14) | – |
| C25 | `func_80801E60`, `func_80801EA0`, `func_80801F20`, `bstnt_entrypoint_12` (knockback 0x109); `func_80801F5C`, `func_80801F9C`, `func_80802000`, `bstnt_entrypoint_13` (bounce 0x10A) | – | enter: C13 [G4 for 0x109], `start_knockback(1 / 2)`, `play_knockback_animation(0xE9, 0.4082 G3)`; update: (0x109 only) mark 0.5 → open eyes; `knocked_into_air` → C8; `knockback_done` → idle; C14; `set_state`; exit: `end_knockback` [G4], C13 leave | none | – | – | – | `1E60`, `1F5C`, `1F9C` declared `int`/`s32` without `return` (G5) |
| C26 | `func_8080203C`, `func_80802064`, `func_8080208C`, `bstnt_entrypoint_14` (rest 0x10B) | – | `leave_rest` [G4], C13 leave; C13 enter [G4], `enter_rest`; `update_rest` [G4] → `state_after_rest`, C14, `set_state` | none | – | – | – | – |
| C27 | `func_808020EC`, `func_80802114`, `func_8080217C`, `bstnt_entrypoint_15` (idle 0x10C) | – | exit: C13 leave [G4], blink `stop_sequence`; enter: C13, animation loop smooth (0xE5, 6.5 G3), modes, target speed 0, blink `start_sequence`; update: zone > 0 → hop; in water → 0x111; C19; C14; `set_state` | none | – | – | – | – |

Exceptions: O6 none (every helper returns its value or nothing). O7:
C14 stores the pulse (C3) before the tint's conversion — kept; stopping
input for the specification's trap entry: step timer 2 at 1.0, pulse
`period` 0 and `value` 0 (C1 gives NaN). C9, C17 and C24 store the phase
word before their calls; the port keeps the store first (O7: a callee
stub cannot see the word, but the order is the original's). C11's and
C12's conversions lie before any store of their function: no exception;
stopping inputs none reachable (O9: literal inputs).

## 3. State (ids T…)

| Original | Class | Becomes |
|---|---|---|
| `player->pulse` (+0xE8, 0xC bytes) | game state (4d T5) | `DetonatorPulse` in `Player<W>` |
| +0x15C `unk15C.word` | the state's scratch | view `phase` (T2) |
| +0x160 byte | the scratch | byte view `fuse_source` (T3) |
| +0x164 word | the scratch | view `target` (T4) |
| +0x168, +0x169, +0x16A bytes | the scratch | byte views `target_pending`, `reach_frames`, `unread_byte` (T3) |
| +0x16C, +0x170 floats | the scratch | views `spin_speed` / `landing_speed` (one float, two uses), `drawn_yaw` (T5) |
| player flag 0x32 | 4c-2's flag word | `PlayerFlagId::DETONATING` (P), declared by 4c-2 (Q-4dT1-4, P1-05: T1 writes it) |
| step timer 2 | 4c-3's step timers | the module constant `FUSE_LIGHT: StepTimerId` (Q-4dT1-4, P1-05: a per-family meaning of a shared timer) |
| `D_808023F8` … `D_808025CC` (eleven hook tables) | tables of functions | the getters' `match` (R-hook) |
| `D_80802230` (sound script), `D_8080223C` … `D_80802504` (nine particle scripts) | ROM content | `SoundScriptRef` / `ParticleScriptRef` constants by symbol (G10) |

No global, no static, no state memory (checked: no `_bastatemem` call in
either TU). The hook tables are defined in the C (TU-NOTE) but are code
for the port.

## 4. Types (ids T…)

Declared in `workers/p4d/t1/src/detonator.rs`.

```rust
/// T1 (fixed; 4d T5, the block moves here from the interface's blocks.rs). +0xE8.
pub struct DetonatorPulse { pub descending: bool, pub period: f32, pub value: f32 }

/// T2 (fixed) [O3, G1]. +0x15C: the phase of the self-detonation, the
/// target detonation, the fall, the jump and the hop.
fn phase(scratch: &StateScratch) -> u32;               // words[0]
fn phase_mut(scratch: &mut StateScratch) -> &mut u32;
/// T3 (fixed) [G2]. Bytes: +0x160 the fuse sound's source (0 none),
/// +0x168 a target is pending (0/1), +0x169 the blast reach's frames left,
/// +0x16A written by the session, read nowhere (decomp dd255b2).
fn fuse_source(scratch: &StateScratch) -> Option<SourceId>;
fn set_fuse_source(scratch: &mut StateScratch, source: Option<SourceId>);
fn target_pending(scratch: &StateScratch) -> u8;      fn set_target_pending(…, u8);
fn reach_frames(scratch: &StateScratch) -> u8;        fn set_reach_frames(…, u8);
fn set_unread_byte(scratch: &mut StateScratch, value: u8);
/// T4 (fixed) [O4, O14]. +0x164: the marker that asked to be detonated
/// (the interrupt 0x42's marker; 0 is none).
fn target(scratch: &StateScratch) -> Option<MarkerId>;
fn set_target(scratch: &mut StateScratch, target: Option<MarkerId>);
/// T5 (fixed) [O3]. +0x16C (spin speed of the self-detonation; landing
/// speed of the hop), +0x170 (the drawn yaw of the spin).
fn spin_speed_mut(scratch: &mut StateScratch) -> &mut f32;    // floats[0]
fn landing_speed_mut(scratch: &mut StateScratch) -> &mut f32; // floats[0]
fn drawn_yaw_mut(scratch: &mut StateScratch) -> &mut f32;     // floats[1]

/// T6 [G1]. Phases (private): DetonatePhase { Done = 0, Lighting = 1, Spinning = 2 },
/// TargetPhase { Approach = 1, Detonate = 2 }, FallPhase { Falling = 0, Landing = 1, Landed = 2 },
/// JumpPhase { Rising = 0, Hanging = 1, Landing = 2, Landed = 3 },
/// HopPhase { Done = 0, Rising = 1, Hanging = 2, Landing = 3, Landed = 4 }; each `fn of(u32) -> Option<Self>`.

/// T7 (fixed). The family's bounds (4d §4.1).
pub trait DetonatorBounds: PlayersState + StateMachineWorld + PlayerInputWorld
    + PlayerStatesWorld + MovementWorld + PlayerCollisionWorld + AppearanceWorld
    + PlayerEffectsWorld + VitalsWorld + AbilitiesWorld + EngineWorld
    + ParticleWorld + SoundWorld + MusicWorld + MarkerWorld {}
```

`target` stores `Option<MarkerId>` in the word as the marker's index
(`MarkerId` is a `u8` index, O14); the adapter maps the original's
pointer to it. Catalogue (types.toml): `DetonatorPulse` (origin
`ba/pulse.c`, `PlayerPulseState`), the phase enums (origin `bs/tnt.c`,
the phase setters).

## 5. Functions (ids F…)

| F | Original(s) | Rust item | Kind | C | |
|---|---|---|---|---|---|
| F1 | `bapulse_entrypoint_0` | – | dropped (size, D-20; G9) | – | fixed |
| F2 | `bapulse_entrypoint_1` | `DetonatorPulse::fraction(&self) -> f32` | ported | C1 | fixed |
| F3 | `bapulse_entrypoint_2` | – | dropped (empty, G9) | – | fixed |
| F4 | `bapulse_entrypoint_3` | `DetonatorPulse::restart(&mut self, value: f32, period: f32)` | ported | C2 | fixed |
| F5 | `bapulse_entrypoint_4` | `DetonatorPulse::step(&mut self, frame_time: f32)` | ported | C3 | fixed |
| F6 | `func_80800000_bstnt` | `play_ignite_sound` | ported | C4 | fixed |
| F7 | `func_80800028_bstnt`, `func_8080009C_bstnt` | `stop_fuse_sound` | merged (duplicates) | C5 | fixed |
| F8 | `func_80800060_bstnt` | – | dropped (empty, G9) | – | fixed |
| F9 | `func_80800068_bstnt` | `start_fuse_sound` | ported | C6 | fixed |
| F10 | `func_808000D4_bstnt` | `light_fuse(world, player, time: f32)` | ported | C7 | fixed |
| F11 | `func_80800164_bstnt` | `apply_stick_speed` | ported | C8 | fixed |
| F12 | `func_808001C8_bstnt`, `func_80800218_bstnt` | `air_next_state`, `ground_next_state(world, player, next) -> PlayerStateId` | ported | C18, C19 | fixed |
| F13 | `func_808002AC`, `_8080030C`, `_808004F8`, `_80800554`, `_808005F4` (bstnt) | `spawn_blast_clouds(world, pos)`, `spawn_blast_ring(world, pos)`, `spawn_blast_flash(world, player)`, `spawn_blast_smoke(world, player)`, `detonate_effects(world, player)` | ported | C11 | fixed |
| F14 | `func_80800668`, `_80800694`, `_808006B4`, `_808006EC`, `_80800720` (bstnt) | `reset_blast_reach`, `restore_blast_reach`, `start_blast_reach(world, player, frames: u8)`, `end_blast_reach`, `count_blast_reach` | ported | C12 | fixed |
| F15 | `func_808007EC`; `func_8080092C`, `_80800960`, `_80800998`, `bstnt_entrypoint_0` | `set_detonate_phase` (private); `detonate_exit`, `detonate_enter`, `detonate_update`, `detonate_hook` | ported | C9, C10 | fixed |
| F16 | `func_80800B60`; `func_80800CB0`, `_80800CD8`, `_80800D08`, `bstnt_entrypoint_1` | `set_target_phase` (private); `detonate_at_target_exit`, `_enter`, `_update`, `detonate_at_target_hook` | ported | C24 | fixed |
| F17 | `bstnt_entrypoint_2`, `_3`, `_4` | `leave_detonator_session`, `enter_detonator_session`, `update_detonator_session` (pub: U2) | ported | C13, C14 | fixed |
| F18 | `func_80801058`, `_80801080`, `_80801190`, `bstnt_entrypoint_5` | `die_exit`, `die_enter`, `die_update`, `die_hook` | ported | C15 | fixed |
| F19 | `func_808011CC`, `_808011F4`, `_8080121C`, `bstnt_entrypoint_6` | `drone_enter`, `drone_update`, `drone_exit`, `drone_hook` | ported | C16 | fixed |
| F20 | `func_80801258`, `_808012F8`, `_80801464`, `bstnt_entrypoint_7` | `fall_enter`, `fall_update`, `fall_exit`, `fall_hook` | ported | C20 | fixed |
| F21 | `bstnt_entrypoint_8` | `detonation_requested(world, player) -> bool` (pub: U2) | ported | C21 | fixed |
| F22 | `func_8080150C`, `_8080166C`, `_808018D0`, `bstnt_entrypoint_9` | `jump_enter`, `jump_update`, `jump_exit`, `jump_hook` | ported | C22 | fixed |
| F23 | `bstnt_entrypoint_10` | `detonator_interrupt` (pub: U2) | ported | C23 | fixed |
| F24 | `func_80801980`; `func_80801C0C`, `_80801C3C`, `_80801E20`, `bstnt_entrypoint_11` | `set_hop_phase` (private); `hop_enter`, `hop_update`, `hop_exit`, `hop_hook` | ported | C17 | fixed |
| F25 | `func_80801E60`, `_80801EA0`, `_80801F20`, `bstnt_entrypoint_12` | `knockback_enter`, `knockback_update`, `knockback_exit`, `knockback_hook` | ported | C25 | fixed |
| F26 | `func_80801F5C`, `_80801F9C`, `_80802000`, `bstnt_entrypoint_13` | `bounce_enter`, `bounce_update`, `bounce_exit`, `bounce_hook` | ported | C25 | fixed |
| F27 | `func_8080203C`, `_80802064`, `_8080208C`, `bstnt_entrypoint_14` | `rest_exit`, `rest_enter`, `rest_update`, `rest_hook` | ported | C26 | fixed |
| F28 | `func_808020EC`, `_80802114`, `_8080217C`, `bstnt_entrypoint_15` | `idle_exit`, `idle_enter`, `idle_update`, `idle_hook` | ported | C27 | fixed |
| F29 | – (the table entries `func_80099AA8`, `_basudie_entrypoint_11`, `_bsdrone_entrypoint_3`) | `answer_interrupt_later_hook`, `death_interrupt_hook`, `drone_interrupt_hook` | thin hooks (G6) | – | fixed |

76 originals: 73 planned as 72 items (one merge of two), merged 1 pair,
split 0, deferred 0, dropped 3 (F1, F3, F8). `detonate_at_target` and the
knockback/bounce pair share no helper beyond C13/C14 (each hook is three
to six calls).

**Who calls out of the unit:** U2 calls F17, F21, F23 (the swim states
of class 12); `TransformationsWorld` has no detonator method; 4c-5 and
others reach the pulse only through `Player<W>::pulse` (none found).

**Calls (the group's table; G7; "(R-up)" a demand, Q-4dT1-2).** The
other plans list only callees not here.

| Original | Rust | Level |
|---|---|---|
| `func_8009E74C`, `func_8009E77C` | `StateMachine::next_is`, `previous_is(&table, class)` | 1 |
| `func_8009E6C4`, `func_8009E69C` | `StateMachine::previous_has`, `next_has(&table, StateTraits(1))` | 1 |
| `func_8009E6EC`, `func_80099A4C`, `func_8009E830`, `func_80099B94` | `StateMachine::interrupt`, `Interrupt::marker`, `set_reply`, `StateMachineWorld::answer_interrupt` | 1 / 4 |
| `func_800947EC` | `EggSelection::set_option(option, on)` | 1 |
| `func_800959C8`, `func_80095A40` | `PlayerCollision::set_size`, `reset_size` | 1 |
| `func_80092864`, `func_80092744`, `func_80092750`, `func_8009328C`, `func_80092BE8`, `func_800931AC` | `PlayerModel::set_shadow_scale`, `set_tint_enabled`, `set_tint(r, g, b, a)`, `set_drawn_yaw`, `drawn_yaw`, `set_model_facing` (4c-5 `model.md`) | 1 |
| `func_8009C000`, `func_8009BFE4`, `func_8009BF5C`; `baroll_*` | `Pitch::reset_rate`, `set_rate`, `set_ideal`; `Roll::set_ideal`, `set_angular_velocity`, `reset_angular_velocity` | 1 |
| `bastick_*` | `Stick::zone`, `zone_position`, `push_zone`, `pop_zone`, `set_zone_max`, `distance`; `PlayerInputWorld::stick_angle_in_view` | 1 / 4 |
| `bakey_pressed`, `bakey_released` | `Buttons::pressed`, `released` | 1 |
| `bainput_should_enter_first_person`, `_badrone_entrypoint_24`, `_25`, `_28` | `Player::slip_requested`; `StateMachineWorld::request_drone(DroneRequest::Look / Slide / Transform)` | 2 / 4 |
| `player_isStable`, `player_inWater`, `func_8008DF8C`, `func_8008DD04` | `Player::is_stable`, `in_water`, `about_to_land(0x82)`, `is_falling_far` | 2 |
| `baphysics_*`, `func_8009BB24`, `func_8009BB5C`, `func_8009BC34`, `func_8009BC5C` | `Physics::set_target_speed`, `target_speed`, `set_target_yaw`, `set_horizontal_velocity`, `set_vertical_velocity`, `vertical_velocity`, `set_gravity`, `set_terminal_velocity`, `velocity`, `horizontal_speed`, `reset_fall_limits`, `set_target_yaw`; `MovementWorld::reset_gravity`, `reset_terminal_velocity` (R-up) | 1 / 4 |
| `yaw_*` | `Yaw::get`, `ideal`, `set_ideal`, `apply_ideal`, `set_velocity_bounded`, `set_update_type` | 1 |
| `func_8009D3A8`, `func_8009D2D8` | `Player::align_to_floor(false)`; `TurnControl::set_mode` | 2 / 1 |
| `func_8009FFD8`, `bs_setState`, `func_800A02DC` | `StateMachineWorld::set_modes`, `set_state`, `state_from_flags` | 4 |
| `_batimer_set`, `_get`, `_decrement` | `StepTimers::set`, `get`, `count_down(timer, frame_time) -> bool` | 1 |
| `baflag_set`, `_clear`, `_isTrue` | `PlayerFlags::set`, `clear`, `get` | 1 |
| `func_8009E474`, `func_8009E4AC`, `func_8009E55C` | `HitSpheres::reset`, `restore`, `set_radius(sphere, radius)` | 1 |
| `func_800A1718`, `func_800A17A8` | `VitalsWorld::health`, `change_health` | 4 |
| `baanim_*`, `anctrl_*`, `func_8008C9F0`, `func_8008CA4C` | `PlayerAnimation::{play_once_smooth, play_loop_smooth, is_at, timer, is_stopped, set_end, set_end_and_duration, set_duration_range, set_speed_range, set_update_mode}`; `controller_mut()` → `AnimationController` (`bt_render`) | 1 |
| `func_8009DB04`, `DF94`, `DE74`, `DEC0`, `D7A4`, `D9D4` | `PlayerEffectsWorld::play_sound`, `play_effect_with_volume`, `play_voice_random_pitch`, `play_voice_random`, `play_hop_cycle`, `play_step_sound` (R-up, 4c-5 `sounds.md`) | 4 |
| `func_8009D454`, `func_800C2FDC` | `start_source` (4c-5, R-up); `SoundWorld::finish_source` | 4 |
| `func_800A2EAC`, `A2EEC`, `A2FCC` | `PlayerEffectsWorld::settle_steps`, `step(kind)`, `step_variant(kind)` (R-up, 4c-5 `footsteps.md` F8) | 4 |
| `func_8009514C`, `func_800951B4`, `func_800909CC`, `func_80090A2C` | `EyeBlink::close_eyes`, `open_eyes`; `AppearanceWorld::start_sequence`, `stop_sequence` (R-up) | 1 / 4 |
| `_babounce_entrypoint_2` to `_5`, `_9` | `knocked_into_air`, `end_knockback`, `start_knockback(mode)`, `play_knockback_animation`, `knockback_done` (4c-4; R-up `PlayerCollisionWorld`) | 4 |
| `_bamovegoto_entrypoint_0`, `_4`, `_7`, `_12`, `_13` | `GotoMove::reset`, `arrived`, `set_duration`, `set_destination`; `MovementWorld::start_goto` (R-up) | 1 / 4 |
| `_basudie_*`, `_bsdrone_*`, `_bsrest_*` | `PlayerStatesWorld` (4d §5.2) | 4 |
| `_bashake_entrypoint_0` | `PlayerEffectsWorld::impact_shake(strength, kind)` (R-up, 4c-5) | 4 |
| `func_8009C128` | `Position::get` | 1 |
| `func_800A4C48`, `func_800CA3F4` | 4b `player_view(world, player)`; camera `move_towards(view, pos, distance)` (4b, `CameraWorld` R-up) | 4 |
| `func_800B5BE4`, `func_800BABB8`, `func_800BBCB8`, `func_800BA8F8`, `BA5BC`, `BA994`, `BA22C`, `BA930` | `ParticleWorld::slot_emitter`, `run_particle_script`, `create_from_script`; emitter `set_lifetime_range`, `set_frame_rate_range`, `set_velocity_cone`, `spawn`, `set_velocity_box` (`bt_render::particles`) | 4 / lib |
| `func_8010114C`, `func_80101038`, `func_8008F880` | 4a `send_to_marker`, `MessageReplies::vector`, marker position (`MarkerWorld`, 4a) | 4 |
| `func_800FC660` | `MusicWorld::start_track` (4a; `start_track_at`) | 4 |
| `func_800D8FF8`, `func_8001210C` | `EngineWorld::frame_time`, `frame_counter` | 4 |
| `func_800DC0C0`, `func_800DC178` | `Rng::next_unit`, `next_float_in` (through `EngineWorld::rng_mut`) | lib |
| `func_800F10B4`, `F1214`, `F13C4`, `F0E00`, `F12D4`, `136E4`, `F1E6C`, `EFA4C`, `EE7F8` | `bt_core::math`: `remap_clamped`, `lerp`, `fmod`, `max_f32`, `remap_cosine_eased`, `normalize_degrees`, `yaw_towards_point`, `vec3::set`, `vec3::copy` | lib |

## 6. The cut

`actors/transformations/detonator/mod.rs`: `DetonatorPulse`'s methods
(F2, F4, F5). `actors/transformations/detonator/states.rs` (one file,
about 650 lines of Rust expected): constants (G8, G10), views (T2 to
T5), phase enums (T6), bounds (T7), session (F17), interrupt (F23),
helpers (F6 to F14, F21, F12), then the states in the table's order
(0x104 to 0x10E), each state's phase setter beside its hooks, getters
last per state, thin hooks at the end. The longest function is C17's
update (about 45 lines of C): no helper beyond the phase setter. Blast
effects (F13) are five small functions; no data-driven interpreter.

## 7. Idioms

- **The update's single `set_state`**: `let mut next =
  PlayerStateId::NONE;` overwritten in the original's order (a later test
  wins), one `set_state` at the end. C17's update reads the phase as
  `u32` (the C's cast) and runs C19 only in phase 4.
- **C14 at every update's end**: the session's update runs before the
  `set_state`, after the state's logic; it clears the pending byte, so a
  target interrupt is seen by at most the next update (the interrupt
  arrives between frames).
- **C24's two yaws**: phase 1 faces from the player to the target's
  stand point, phase 2 from the target to the player (the argument order
  of the C). Keep both as written; no "fix" (a DEVIATIONS row is not
  needed: it is the original's behaviour).
- **C11's `s16` conversions**: `as i32 as i16` per component, in the C's
  order, two rings per direction.
- **`landing_speed` and `spin_speed`** are one float of the scratch
  under two names (two states): the two views read the same slot.

## 8. Names (ids N…)

| N | Original | Name |
|---|---|---|
| N1 | states (proposed to 4c-3, G8) | `DETONATOR_DIE` 0x104, `DETONATOR_DRONE` 0x105, `DETONATOR_FALL` 0x106, `DETONATOR_JUMP` 0x107, `DETONATOR_HOP` 0x108, `DETONATOR_KNOCKBACK` 0x109, `DETONATOR_BOUNCE` 0x10A, `DETONATOR_REST` 0x10B, `DETONATOR_IDLE` 0x10C, `DETONATOR_DETONATE_AT_TARGET` 0x10D, `DETONATOR_DETONATE` 0x10E (U2 names 0x63, 0x64, 0x10F to 0x111) |
| N2 | vocabulary | **detonate** (the self-detonation 0x10E: costs one health, needs two), **target** (the actor that asked by interrupt 0x42), **fuse light** (step timer 2 and the pulsing tint), **blast reach** (hit sphere 1 widened for a few frames), **hop** (the detonator's walk) |
| N3 | interrupt 0x42; messages 6, 5 | `InterruptId::DETONATE_AT_TARGET`; `Message::TARGET_STAND_POINT`, `Message::TARGET_DETONATE` (P), in stage F's `Message` (Q-4dT1-5, P2-18; the wave-5 receivers use them) |
| N4 | sounds 0x504, 0x413, 0x693, 0x3F0; track 0xF; `D_80802230` | `IGNITE_SOUND`, `BLAST_SOUND`, `DEATH_SOUND`, `HOP_SOUND`, `DENIED_JINGLE`, `FUSE_SOUND` (P) |
| N5 | flag 0x32, step timer 2 | `PlayerFlagId::DETONATING` (P, 4c-2 declares), module constant `FUSE_LIGHT: StepTimerId` (Q-4dT1-4, P1-05) |
| N6 | pulse fields; ep1, ep3, ep4 | `descending`, `period`, `value`; `fraction`, `restart`, `step` |
| N7 | animations 0xE2, 0xE3, 0xE5, 0xE6, 0xE9 | `HOP_ANIMATION`, `DETONATE_AT_ANIMATION`, `IDLE_ANIMATION`, `DETONATE_ANIMATION`, `KNOCKBACK_ANIMATION` (`AssetId` constants, P) |

## 9. For the specification and the adapter

- Files `pulse.toml` (overlay `bapulse`, block at +0xE8) and `tnt.toml`
  (overlay `bstnt`); the scratch words random at entry (O3).
- **Stubs:** every level-4 call; `set_state` logs the decision; block
  methods run for real (the pulse in C14 runs for real).
- **Bands and specials:** C3 at `value` = `period` ± one frame and at 0;
  C14 step timer 2 at 0 (no tint), at one frame (reaches 0: tint off),
  above; the stop input of §2. C10: animation timer 0.78 and neighbours;
  spin 750 × frame time around 0 (exactly 0 → idle). C12: frames 0, 1,
  10. C21: health 1, 2, 3. C17: speed 30, 600 and between; phase 0 to 4
  and 7. C24: target none (panic case, a `should_panic` test), present.
  C13: previous / next in and out of class 12.
- **Getters:** `Call::address_of` per script (Q-4d-3).
- **Glitch candidate (G):** C24 with no marker (interrupt 0x42 sent
  without one). Not reachable unless a wave-5 sender passes none.

## 10. Considered and rejected

- **Porting the empty `bapulse_entrypoint_2`/`func_80800060` as no-op
  items:** they have no effect; the stub log of the callers does not see
  block methods; G9.
- **The pulse step as a world function:** the block form of 4d §4.2
  (frame time passed in).
- **One knockback hook pair with the mode as a parameter:** two states,
  two rows; the hooks are three calls each and differ in the eyes' mark
  and the session's enter.
- **`target` as `MarkerId` without `Option`:** the session stores 0 and
  the interrupt can store a null marker; the read panics where the
  original reads through null (C24).
- **G2's per-family shift-and-mask byte views** (big-endian in the word;
  the planner's Q-4dT1-1 (a)): rejected by P1-02 (4c-3's `byte` /
  `set_byte`).
- **`DETONATING` as a module constant** (the planner's Q-4dT1-4):
  rejected by P1-05 (the flag's writer names it; 4c-2 declares it).

## 11. Open questions (ids Q-4dT1-…; the group's)

- **Q-4dT1-1 (joins Q-4dT3-1).** Byte views of the scratch: T1 has bytes
  at +0x160, +0x168, +0x169, +0x16A (this unit), +0x15C to +0x15F (U3,
  U4). Assumed: T3's option (a), G2.
  **Answered (2026-11-18, P1-02):** against the planner: 4c-3 adds `StateScratch::byte(index)` / `set_byte(index, value)` with the byte order written once; G2's views call them (the shift-and-mask form in §10).
- **Q-4dT1-2 (demands on 4c, R-up).** The "(R-up)" rows of §5 "Calls"
  and those of U2 to U5: 4c-4 `MovementWorld::{reset_gravity,
  reset_terminal_velocity, start_goto}`, `PlayerCollisionWorld::{start_knockback,
  end_knockback, knocked_into_air, knockback_done,
  play_knockback_animation, start_spin_out, end_spin_out, spin_out_step}`;
  4c-5 `PlayerEffectsWorld::{play_sound, play_effect_with_volume,
  play_voice_random_pitch, play_voice_random, play_voice_with_volume,
  play_hop_cycle, play_step_sound, play_random_cry, start_source,
  settle_steps, step, step_variant, impact_shake}`,
  `AppearanceWorld::{start_sequence, stop_sequence}`; 4b `CameraWorld::move_towards`.
  Recommended: the owners add them (4c §5.1's naming). Assumed: as written.
  **Answered (2026-11-18, P4-08):** each 4c owner adds the R-up methods under the proposed names (4c §5.1).
- **Q-4dT1-3 (to 4c-3).** The state names N1 of each unit (G8).
  Recommended: accept.
  **Answered (2026-11-18, P1-04):** the N1 names accepted as (P); into 4c-3's block with the group's first ported unit.
- **Q-4dT1-4.** Provisional names: player flag 0x32 `DETONATING` (set while
  the blast reach is wide; read by 4c-6's attack classifier?), step timer 2
  `FUSE_LIGHT` (this family's use; other families use timer 2 otherwise:
  the name is per family, so a constant in the module, not in 4c-3).
  Recommended: module constants; 4c-2 names 0x32 if it reads it.
  **Answered (2026-11-18, P1-05):** 4c-2 declares flag 0x32 as `PlayerFlagId::DETONATING` (P) (T1 writes it); `FUSE_LIGHT` stays a module constant (a per-family meaning of a shared step timer).
- **Q-4dT1-5 (to wave 5).** The detonator's protocol with its targets:
  interrupt 0x42 (sender: the target, with its marker), message 6 (the
  target answers with its stand point in the reply vector), message 5
  (with the player's slot: detonate). The receivers are wave 5's actors.
  Recommended: wave 5 uses the constants N3 from this module.
  **Answered (2026-11-18, P2-18):** (a): the two message names go into stage F's `Message` as (P) and the wave-5 receivers use them (N3); the interrupt 0x42 stays the module's constant (G8).

## 12. Checks

- [x] The C of all 76 functions read in full; each once in §5.
- [x] Contract complete; stop points and wraps filled (§2, three
      unreachable conversions, O7/O9 stated).
- [x] Threshold comparisons with bands (§9).
- [x] Pointers: the target marker (O14), the scripts (G10); the hook
      tables are code.
- [x] Closed sets: phases [O2, G1]; interrupt and message codes as
      constants.
- [x] No `&mut` output (the position local of C11 is a returned `Vec3`).
- [x] Grep for existing types: `DetonatorPulse` (4d T5, moved here),
      pulse, detonator, tnt in `mapping/types.toml` and the crates: none
      else.
- [x] One representation per concept.
- [x] No function over 80 lines; ≤ 5 parameters.
- [x] Repeated blocks: the duplicates merged (F7); the blast effects in
      F13 serve C11, C15.
- [x] Names §8; no placeholder left (+0x16A named `unread_byte`).
- [x] No initialised data, no bodies, formulas or quoted C.
- [x] Declarations compile: `workers/p4d/t1/src/detonator.rs`.
- [ ] Not checked: whether 4c-6's attack classifier reads flag 0x32
      (Q-4dT1-4).
