# Findings report: `bt_game_core::actors::transformations::mumbo::states` (wave 4d, unit `t2/mumbo_states`)

Port of Mumbo's land states, his session and his interrupt answers: 83 functions (10124 bytes) of six TUs,
`overlays/bs/mum.c` (41 functions), `bs/mum/attack.c` (10), `cast.c` (6), `move.c` (11), `splat.c` (4) and `still.c` (11).
`bs/mum/swim.c` is the unit S3's and stays `planned`. Plan: `plans/4d/t2/mumbo_states.md`. Files
(`crates/bt-game-core/src/actors/transformations/mumbo/states/`): `common.rs` (the state names, `MumboServices`,
`MumboBounds`, the session, the interrupts, the stick's speeds), `die.rs`, `drone.rs`, `fall.rs`, `jump.rs`,
`somersault.rs`, `ow.rs` (the knock and the bump), `rest.rs`, `walk.rs` (run and walk), `idle.rs` (idle, land, the fidgets),
`splat.rs`, `wand_attack.rs`, `cast_spell.rs`. Specifications
(`verification/specs/bt_game_core/actors/transformations/mumbo/`): `bsmum.toml`, `bsmummove.toml`, `bsmumstill.toml`,
`bsmumsplat.toml`, `bsmumcast.toml`, `bsmumattack.toml` (one per overlay, 83 entry lines). Adapter and test
(`mips-runner/port_tests`): `src/actors_transformations_mumbo_states.rs`, `tests/actors_transformations_mumbo_states.rs`.

## Functions (83 originals, 83 oracle entries)

Every entry ran 3000 cases, 0 traps, 0 mismatches (last run w2-o0010).

| TU | Original | Rust item |
|---|---|---|
| `bs/mum.c` | `func_80800000_bsmum`, `func_80800040_bsmum` | `play_jump_voice`, `play_die_voice` |
| | `bsmum_entrypoint_0`, `func_80800130_bsmum` | `mumbo_interrupt`, `mumbo_drone_interrupt` |
| | `bsmum_entrypoint_1`, `_2`, `_13` | `leave_mumbo_session`, `enter_mumbo_session`, `apply_mumbo_stick_speed` |
| | `func_808002B8`, `func_80800428`, `func_80800454`, `func_80800484`, `bsmum_entrypoint_3` | `set_die_phase`, `die_exit`, `die_enter`, `die_update`, `die_hook` |
| | `func_80800560`, `func_80800588`, `func_808005B0`, `bsmum_entrypoint_4` | `drone_exit`, `drone_enter`, `drone_update`, `drone_hook` |
| | `func_808005E4`, `func_80800604`, `func_8080065C`, `bsmum_entrypoint_5` | `fall_exit`, `fall_enter`, `fall_update`, `fall_hook` |
| | `func_808007A0`, `func_80800980`, `func_808009C8`, `func_808009F8`, `bsmum_entrypoint_6` | `set_jump_phase`, `jump_exit`, `jump_enter`, `jump_update`, `jump_hook` |
| | `func_80800BC4`, `func_80800BEC`, `func_80800C2C`, `bsmum_entrypoint_7`/`_8`/`_9`/`_10`/`_11` | `ow_exit`, `ow_enter`, `ow_update`, `ow_hook`, `bump_enter`, `bump_update`, `bump_hook` |
| | `func_80800DC0`, `func_80800DE8`, `func_80800E10`, `bsmum_entrypoint_12` | `rest_exit`, `rest_enter`, `rest_update`, `rest_hook` |
| | `func_80800FA4`, `func_80800FE0`, `func_80801058`, `bsmum_entrypoint_14` | `somersault_exit`, `somersault_enter`, `somersault_update`, `somersault_hook` |
| `move.c` | `bsmummove_entrypoint_0`, `_1`, `_2` | `mumbo_run_speed`, `mumbo_walk_speed`, `mumbo_creep_speed` |
| | `func_80800030`, `func_80800068`, `func_808001D8`, `bsmummove_entrypoint_3` | `run_exit`, `run_enter`, `run_update`, `run_hook` |
| | `func_80800318`, `func_80800338`, `func_80800444`, `bsmummove_entrypoint_4` | `walk_exit`, `walk_enter`, `walk_update`, `walk_hook` |
| `still.c` | `func_80800000`, `func_808000EC`, `func_8080011C` | `idle_next_state`, `next_fidget`, `set_idle_phase` |
| | `func_808001F0`, `func_80800210`, `func_8080024C`, `bsmumstill_entrypoint_0` | `land_exit`, `land_enter`, `land_update`, `land_hook` |
| | `func_808002A4`, `func_808002D0`, `func_80800300`, `bsmumstill_entrypoint_1` | `idle_exit`, `idle_enter`, `idle_update`, `idle_hook` |
| `splat.c` | `func_80800000`, `func_808000A0`, `func_8080019C`, `bsmumsplat_entrypoint_0` | `splat_enter`, `splat_update`, `splat_exit`, `splat_hook` |
| `cast.c` | `func_80800000`, `bsmumcast_entrypoint_0` to `_4` | `set_cast_phase`, `cast_exit`, `cast_enter`, `cast_interrupt`, `cast_update`, `cast_hook` |
| `attack.c` | `func_80800000`, `func_80800054`, `func_80800060`, `func_808000AC`, `func_808000E0` | `release_charge_effects`, `forget_charge_effects`, `start_charge_effects`, `set_charge_pitch`, `update_wand_light` |
| | `func_808001B4`, `func_808002E8`, `func_80800344`, `func_808003DC`, `bsmumattack_entrypoint_0` | `set_attack_phase`, `attack_exit`, `attack_enter`, `attack_update`, `attack_hook` |

Every item carries its `#[doc(alias)]`. The state tables' getters (`*_hook`) are verified by the address of the
function the table holds for the exit, enter, update and interrupt position (the interrupt entries of other owners,
for example `_basudie_entrypoint_11`, by their symbol).

What runs for real on both sides: the family's own functions and the session across the six overlays (they share
one window, so every spec lists all six under `overlays`, plus `batimer`), the stick's zones, the timers, the animation
controllers, the angle functions, the yaw/pitch/roll blocks, the hit spheres, the model's scale, the egg options, the
fall-damage test (`func_8008E260`). What is a stub (the port reaches each through the narrow trait `MumboServices`,
one method per original function of another owner): the wand (`_bamum_entrypoint_4`/`_5`, `_bawandglow_entrypoint_3`
to `_7`), the voices and sounds, the footsteps, the death and the knock-back of their owners, the dust, the splat's
damage, the game flags, the music, the lights, the sound source's pitch and the cutscene state. The stubs' call log
(order, count, arguments) is part of the comparison.

## Deviations from the plan

| Plan id | What was done instead | Why | Evidence |
|---|---|---|---|
| G1 (inline modules) | The 13 files under `mumbo/states/` that 4d-0 laid out; `states.rs` is unchanged. | The coordinator's decision: 4d-0's layout on main wins. | compile |
| Swim state names | `PlayerStateId::MUMBO_SWIM_IDLE` (0xF0) and `MUMBO_SWIM_ENTRY` (0xF4) are declared in `common.rs`; S3's swim unit declares 0xF1 to 0xF3 and uses them. | The swim unit is not on main yet and these two are targets of this unit's states. The coordinator agreed. | compile |
| Wand, lights, flags, music as the real owner's code | Narrow trait `MumboServices` (rule 12), implemented by the adapter with logging stubs. | The owners are other units (`ba/wandglow`, `ch/wandglow`, core2 lights, music, flags). | oracle (stub log) |
| `WandGlowBlockBounds`, `ProgressWorld` in `MumboBounds` | Not used: `MumboBounds = DetonatorBounds + MumboServices + FallDamageWorld + MumboTablesWorld`. | One service per callee is simpler than two trait families. | compile |
| `MumboBounds` for the idle's decision | `idle_next_state` is bound to `PlayersState + DetonatorStates` only (callers keep `MumboBounds`, which implies both). | It reads only the player's block, the buttons, the first person and the drone request; the narrow bound makes the unit test world (22 one-line methods) small, and the oracle cannot separate the A button from the B button. | unit test, compile |
| Phase words as numbers | Newtypes `MumboDiePhase`, `MumboJumpPhase`, `MumboIdlePhase`, `CastPhase`, one enum `WandAttackPhase`. | The setter stores the phase first and a word outside the arms runs none (the originals' switches have no default); the enum of the attack is only called with 0 to 3, the spec's domain. | oracle |

## C lookups

| Function | Kind | What the C showed |
|---|---|---|
| `bs/mum/splat.c` `func_80800000_bsmumsplat` | callee | `baanim_playForDuration_onceStartingAt`: the plain start, not the smooth one (the first port used the smooth one; the oracle found the controller flag). |
| `bs/mum/cast.c` `func_80800000_bsmumcast` (assembly) | callee | the continue phase starts the animation without the smooth transition (`play_once_from`), found by the oracle. |
| `bs/mum/cast.c` `bsmumcast_entrypoint_2` (assembly) | jump table | The ignored codes (21, 28 to 30, 37, 67) return at once: the reply is NOT written. The first port wrote the reply `IGNORED`; the oracle found it. |
| `bs/mum.c` `func_800A0DAC`, `func_80093230`, `func_8009BD88` | blocks | The idle hands byte (+0x13 of the block at +0x138), the model's scale, radii and centre, and the invulnerability byte (+0xD4) are read and written by the session and the splat: added to the layouts. |

## Glitch candidates and narrowed domains

- None found. Narrowed domains: the attack's phase setter takes 0 to 3 (the type is an enum; the original stores any
  word and runs no arm for others, which the caller never passes); the cast, jump, die and idle setters take any
  word (newtypes).
- The idle's fidget table `D_80800400_bsmumstill` is read by the adapter as the case's ROM words (`[[rom]]`) and handed
  to the port as `IdleFidgets` (symbol and size only: four bytes); no table value appears in the code, the tests or
  this report.

## Helpers

None. The new `port_tests` module `actors_transformations_mumbo_states` has `pub const SPEC` (and `SPECS`,
`candidate`). Its fuzz registry entry (`MODULES`) is for the integration.

## Deferred entries closed

None.

## Fragments

`integration/mapping.toml` (6 TUs `ported`), `lib_rs.txt` (1 `pub mod` line), `types.toml` (6 types:
`MumboDiePhase`, `MumboJumpPhase`, `MumboIdlePhase`, `CastPhase`, `WandAttackPhase`, `IdleFidgets`). No
`deviations.md`: no row.

## Gate, oracle and mutation runs

Oracle: 10 runs (w2-o0001 to w2-o0010; o0008/o0009 diagnostics, o0010 with the run's stick zone and speeds forced): o0001 52 entries mismatched (the session reads the appearance block and the
model's scale: layouts and adapter extended), o0002 26 (the angle functions `func_800136D0`/`func_80013ABC` in the allow
lists, the table words of the core trampolines unshifted, the splat's animation start, the cast's continue start,
the cast's interrupt reply, the invulnerability block), o0003 a spec error (a label that is no symbol), o0004 3
entries (the model's offset, the interrupt's position as real code), o0005 green (83 of 83 entries, 0 mismatches), o0006 green again after the mutation round's spec changes (below), o0007 green after the test's populate step drew the boundaries.
Unit tests: 5 (the idle's decision: 4, in `idle.rs`; the state names: 1; `cargo test -p bt_game_core --lib actors::transformations::mumbo::states`: the state names are the table's numbers).

Mutation: round 1 (w2-0001): 766 mutants over 13 targets (one per file; `common.rs` runs the whole test, the
others only their own entries): 738 caught, 22 survived, 6 build errors (the generator mutated a `+` of the trait
bounds into a `-`: no such mutants in the later round). The 22 survivors:
- Closed by the spec and the test's populate step (the harness draws no specials into the blocks a struct points to,
  so the test draws them): the splat's `health == 0` branch (the health stub is now 0 or 1), the boundaries of the
  dust and stop speeds of the run and the splat (velocity and target speed values 3, 18, 120, 140, 200 and half a unit
  above), the run following the walk (previous state 0xE6/0xE7 in a quarter of the cases), the strike flag's clearing
  at 0.2 of the charge timer (first step timer values around 0.2 and 0.4), and the charge's sound script (the adapter
  hands the reference's number on, so another script is another address).
- Closed by the unit test: the names of the states no state of this unit enters (OW, BUMP, DRONE, REST).
- Closed by the code: the two thin interrupt hooks of other owners (`die_interrupt`, `ow_interrupt`) were removed;
  the rows use the detonator unit's `death_interrupt_hook` and `answer_interrupt_later_hook`, which are the same two
  one-line calls (`_basudie_entrypoint_11`, `func_80099AA8`) and are on main.
- Equivalent (5, `expect = "equivalent"` in the survivors job): the subrange's start 1.0 against 0.0 and the end
  1.6064 against 0.6064 (`set_subrange` keeps the fractional part), the release's playback type set twice, and the
  cast's phase word 0 overwritten by the setter on the next line.
Round 2 (the survivors, `--only`): walk344 (run stop limit) was closed by forcing the stick zone and the boundary speeds
for the run's update. Round 3 (idle454 only, `mut/idle454.toml`): idle454 (`idle_next_state`, A-pressed result JUMP→FALL) is not
separable by the oracle: the harness's `bakey_pressed` stub returns one value for every call, so A and B are always
pressed together and B's wand attack overrides A. Closed by narrowing the bound of `idle_next_state` (below) and a unit
test with a small world (A alone jumps, B beats A, the first person beats A). Result: see the final message.
Round 4 (the table's rows, `mut/hooks.toml`, 17 mutants, on the coordinator's request): `row` in common.rs
(exit/enter swapped, update/interrupt swapped) and one mutant per getter (15) that swaps the exit and the enter
hook. The oracle's getter test (the four hook names of each state) is the check; the result is in the final message.
Gate: see the final report.
