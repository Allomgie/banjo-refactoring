# Findings report: `bt_game_core::actors::transformations::bee` and `::bee::stinger` (wave 4d, unit `t2/bee`)

Port of 26 of the 28 functions of `overlays/ba/bee.c` (9 of 10), `overlays/ba/buzz.c` (7 of 8) and
`overlays/ch/stinger.c` (10 of 10): the bee's sting block, its wing buzz block and the stinger actor (a homing
projectile over l9's `Homing`). The two dropped functions are the size functions `babee_entrypoint_0` and
`babuzz_entrypoint_0` (D-20). Size of the ported functions: 4128 bytes (the list sent to the coordinator said
3652: `func_80800420_chstinger`, 476 bytes, was missing from the sum; the function itself was in the list).
Plan: `plans/4d/t2/bee.md`. Files: `crates/bt-game-core/src/actors/transformations/bee.rs` (code, 11 unit tests),
`.../bee/stinger.rs` (code, 8 unit tests with a recording test world). Specifications:
`verification/specs/bt_game_core/actors/transformations/bee.toml`, `bee_buzz.toml`, `bee_stinger.toml`,
`bee_stinger_descriptor.toml`. Adapter and test: `port_tests/src/actors_transformations_bee.rs`,
`port_tests/tests/actors_transformations_bee.rs`.

## Functions (26 of 26)

| Original | Rust item | Cases | Traps | Mismatches |
|---|---|---|---|---|
| `babee_entrypoint_1` | `fire_stinger` (deferred hook) | 400 | 0 | 0 |
| `babee_entrypoint_2` | `sting` | 400 | 0 | 0 |
| `babee_entrypoint_3` | `end_sting` (empty) | 400 | 0 | 0 |
| `babee_entrypoint_4` | `BeeForm::reset_sting` | 400 | 0 | 0 |
| `babee_entrypoint_5` | `BeeForm::pop_sting` | 400 | 0 | 0 |
| `babee_entrypoint_6` | `BeeForm::push_sting` | 400 | 0 | 0 |
| `babee_entrypoint_7` | `BeeForm::set_sting` | 400 | 0 | 0 |
| `babee_entrypoint_8` | `BeeForm::update` | 400 | 0 | 0 |
| `func_80800008_babee` | `spawn_muzzle_puff` | 400 | 0 | 0 |
| `babuzz_entrypoint_1` | `stop_buzz` | 400 | 0 | 0 |
| `babuzz_entrypoint_2` | `start_buzz` | 400 | 0 | 0 |
| `babuzz_entrypoint_3` | `update_buzz` | 400 | 0 | 0 |
| `babuzz_entrypoint_4` | `BeeBuzz::set_target_pitch` | 400 | 0 | 0 |
| `babuzz_entrypoint_5` | `BeeBuzz::set_target_volume` | 400 | 0 | 0 |
| `func_80800008_babuzz` | `buzz_wobble` | 400 | 0 | 0 |
| `func_80800074_babuzz` | `approach` | 400 | 0 | 0 |
| `func_80800000_chstinger` | `spawn_impact_effect` | 500 | 0 | 0 |
| `func_8080015C_chstinger` | `set_stinger_phase` | 500 | 0 | 0 |
| `func_80800218_chstinger` | `face_velocity` | 500 | 0 | 0 |
| `func_8080025C_chstinger` | `stinger_on_remove` (empty) | 500 | 0 | 0 |
| `func_80800264_chstinger` | `find_target_player` | 500 | 0 | 0 |
| `func_808003B0_chstinger` | `hit_players` | 500 | 0 | 0 |
| `func_80800420_chstinger` | `stinger_update` | 500 | 0 | 0 |
| `chstinger_entrypoint_0` | `spawn_stinger` | 500 | 0 | 0 |
| `func_80800774_chstinger` | `stinger_on_message` | 500 | 0 | 0 |
| `chstinger_entrypoint_1` | `stinger_entry` (and `stinger_info`, `D_80800870_chstinger`) | 20 | 0 | 0 |

Every item carries its `#[doc(alias)]`. Final oracle run w3-o0015: 26 entry lines, 0 mismatches.

How the oracle runs them. The vector helpers, the angle functions, the actor/marker bit functions
(`func_8010A570`, `_8010A590`, `_8010A5B0`, `_8010A610`, `vector_at`, `func_80106790`) and the homing's setters
(`sumissilehome_entrypoint_0`, `_1`, `_3`, `_4` with the actor link `subaddielink_entrypoint_0`, `_2`, `_4`) run
for real on both sides (the stinger spec lists the overlays `chstinger`, `sumissilehome` and `subaddielink`).
Stubbed (the call log is part of the comparison): the sounds, the particles, the player queries, the homing's
search and steer (`sumissilehome_entrypoint_5`, `_6`), the step function (`func_8010B990`, random result 0, 0x20 or
other), the segment test, the marker queries, the map's options, the start of a phase (`func_80101FDC`: changes
nothing, as in the spell bag), the random draws. Data block 0 of the stinger (`StingerLife`, 0x2C bytes) is an
object the test places and the stub of `func_80100094` hands out (asked for exactly as often as the original asks).
In a third of the cases the players of `find_target_player` and `hit_players` stand on the same spot (ties of the
distance). The `f32` inputs that the vector helpers scale are kept out of the subnormal range (`b10` rows, B-10).

## Deviations from the plan

| Plan id | What was done instead | Why | Evidence |
|---|---|---|---|
| §5 `set_stinger_phase` returns nothing | It returns `bool`: whether it has set the block's skip flag. `stinger_update` ors it into its own copy of the block before the final store. | The original sets the flag in place in the block; the port's `life` is a copy, and its final store would otherwise put the stale flag back. The oracle found it (the stubbed start of a phase leaves the state flying, so the impact call takes the flying arm). | oracle w3-o0009 |
| §3 `sting` queues the fire with `unk184` | It queues it with the slot read from the player's own state (`world.player(player).slot`). | The word `unk184` is the player's slot; the port has the slot typed. | `bee.rs`, unit test `the_deferred_fire_needs_a_slot` |
| §5 one trait per TU | `StingServices` and `BuzzServices` (narrow, per block) and `StingerWorld` (extends `ActorWorld` and `ParticleWorld`); the adapter implements them over the oracle's stubs. | Brief rule 12. | `bee.rs`, `bee/stinger.rs` |
| §2 C3 "a wrap of the index" | `pop_sting` and `push_sting` count the index byte down and up without a test and wrap; only the use of the entry (`current`) panics. | As the original: the byte wraps, the read is the glitch. | unit tests |
| types `StingBounds`, `BuzzBounds`, `StingerBounds` | Not created; the literals are named constants (`FIRST_RANGE`, `AIM_REACH`, `FLIGHT_LIMIT`, ...). | They would have had one use each. | `bee.rs`, `stinger.rs` |

## C lookups

| Function | Kind | What the C showed |
|---|---|---|
| `babee_entrypoint_1` | plan unclear | The lock-on test reads the player's bone 4 through `func_80092CDC` (which returns `func_800EEF24` of the out vector): `has_target` is "that vector is not zero"; the muzzle is the anchor 5. |
| `chstinger_entrypoint_0` | the registers the call leaves unset \[D\] | The original adds the offset to its own muzzle array in place and passes that array on to `func_80108474` (the spawn): the muzzle array, not a copy, is written. The adapter writes the position back into input 0. |
| `func_800136E4` | tooling | It is an entry inside `func_800136D0` (not a function of its own): the spec allows `func_800136D0`. |
| `func_80800420_chstinger` | plan unclear | After a phase change inside the update the original does not store its own block again as a whole: only age, distance and last position are written at the end. The flag set in place stays (see the deviation row). |

## Glitch candidates and narrowed domains

- **C3** (`current` of `babee_entrypoint_2`, `_7`, `_1`): an index past the stack. The port panics with "bee sting:
  settings index beyond the stack"; DEVIATIONS row; unit test `an_index_beyond_the_stack_has_no_entry`.
- **C4** (`babee_entrypoint_1`, the deferred fire): a slot without a player reads through NULL. The port panics
  ("bee sting: the deferred fire finds no player in the slot n" and "... carries no slot"); DEVIATIONS row; unit
  tests `the_deferred_fire_needs_a_slot`, `the_deferred_fire_needs_a_player_in_the_slot`.
- **C11** (`chstinger_entrypoint_0`): the actor spawn finds no free actor (the array is full): the original writes
  the block through NULL. The port panics with "stinger: the spawn finds no actor"; DEVIATIONS row. No unit test:
  it needs a full `StingerWorld` over a full actor array; the oracle's cases always have room (narrowed domain).
- Narrowed domains: the cooldown is never NaN (the original traps on the float to integer conversion of a NaN
  cooldown in `fire_stinger`; the cases keep NaN out), the buzz rate in `[0.01, 200]` and the vector helpers'
  inputs are kept above the subnormal range (B-10, `deviations_sec5.md`).

## Mutation check

First job `w3-0001` (255 mutants, `scripts/mutants.toml` generated by `scripts/make_mutants.py`: the constants, the
comparisons, the arithmetic, the literals and removed calls of every function of `bee.rs` and `bee/stinger.rs`
outside the unit tests; 32 targets, one per function or group): 230 caught, 23 survived, 2 build errors. The
build errors (a removed condition that the next line uses, a `Default` for `ActorId`) are dropped from the set.
Second job `w3-0002` (253 mutants, final tree of that round): 235 caught, 18 expected-equivalent. Rework after the
coordinator's review (six of the 18 were gaps of the stubs, not equivalences): the tests now close them (below);
the set has 257 mutants (253 generated, 4 new for `current` and `current_mut`) and the third round is `--only`.

What the first round's survivors showed:

- `find_target_player` with `<=` instead of `<` (tie of the distances): a gap of the draws. The test now makes
  the players stand on the same spot in a third of the cases. Descriptor literals (`STINGER_MARKER_KIND`,
  `LIFE_SIZE`, `marker_kind`, `local_data_sizes` of `stinger_info`): the adapter of `chstinger_entrypoint_1` checks
  them against the literals of the C source (`0x27F`, `0x16F`, `[0x2C, 0]`).
- Six mutants of `stinger_update` and `set_stinger_phase` were marked equivalent because the oracle stubs the start
  of a phase, the move and the sweep. They are gaps: the world's behaviour is an input. A unit-test world `Sim` in
  `bee/stinger.rs` (it records the calls and does what the real services do: the start of a phase writes the phase
  into the kind state, the move works on the stored motion, the sweep is asked while the marker is collidable)
  now separates them:

| Mutant | What it changes | Test that must catch it |
|---|---|---|
| `b159` | `set_stinger_phase`: the early return (phase already in force) answers `true` | `a_wall_and_a_player_in_one_frame_start_the_impact_twice_and_keep_the_flag_clear` (the second ask must not set the stored skip flag) |
| `b169` | `set_stinger_phase`: the result of the other phases `true` | `entering_the_impact_leaves_the_skip_flag_clear` |
| `b195` | the `store_motion` before the move removed | `the_move_finds_the_steered_velocity_stored_in_the_block`: the original's `func_8010B990` works on the actor's block in place (it reads the motion the steering left there), so `StingerWorld::move_actor`'s doc states that contract |
| `b196` | the `store_motion` after the move removed | `the_motion_after_the_move_is_stored` |
| `b205` | the first `set_collidable` of the update set to `false` | `the_sweep_is_asked_while_the_marker_is_collidable_and_the_bit_ends_clear` |
| `b206` | the same call removed | the same test |

- `current` and `current_mut` (the settings stack's index) have four new mutants `h00` to `h03` (the index replaced
  by 0, the index plus one): the setter's mutants are caught by the oracle (`babee_entrypoint_7`); those of `current` first survived (its only reader in the oracle is the indexed entry the sting reads, with entries too alike), so the unit test `the_entry_in_force_is_the_one_at_the_index` (two different entries, both indexes) was added.
- The rest carries `expect = "equivalent"` with its own reason in `scripts/mutants.toml` (12 mutants; the tool
  runs them every time):

| Mutant | Line | Reason |
|---|---|---|
| `b017` | `bee.rs` 148, `index = Default::default()` | the default of the index is 0, the literal it replaces |
| `b019` | `bee.rs` 149, `cooldown = Default::default()` | the default is 0.0, the literal it replaces |
| `b065` | `bee.rs` 388, `buzz.source = Default::default()` | the default is 0 and `SourceId::NONE` is 0 |
| `b076` | `bee.rs` 408, `buzz.time = Default::default()` | the default is 0.0, the literal it replaces |
| `b085` | `bee.rs` 442, `1.0 < wave` | at wave = 1.0 both branches give 1.0 (2.0 - 1.0) |
| `b097` | `bee.rs` 455, `target <= value` | at value = target the clamp assigns the value it has |
| `b191` | `stinger.rs` 496, `skip_move = Default::default()` | the default is false, the literal it replaces |
| `b192` | `stinger.rs` 497, store removed (skip branch) | the block is stored again at the end of the update with the same life; nothing in between reads the flag |
| `b194` | `stinger.rs` 501, store removed (after the steer) | the block is stored again at the end with the same life; nothing in between reads it (the move reads the motion block, not this one) |
| `b229` | `stinger.rs` 575, `motion.vertical = Default::default()` | the default is 0.0, the literal it replaces |
| `b234` | `stinger.rs` 579, `distance = Default::default()` | the default is 0.0, the literal it replaces |
| `b237` | `stinger.rs` 581, `age = Default::default()` | the default is 0.0, the literal it replaces |

(The ids are those of the regenerated `scripts/mutants.toml`; the second round's ids for the last three were
b229, b234 and b237 as well.) Functions without own mutants: `marker_of`, `velocity_of` (one-line accessors) and
`stinger_entry` (a forwarder to `stinger_info`, whose mutants run through the descriptor entry). The `--only` job
on the final tree and its counts are in the final message.

## Declarations

`StingerLife` (0x2C, origin `overlays/ch/stinger.c:StingerLife`) and `StingerPhase` (newtype of the phase byte, no C
type) in `types.toml`. The traits are above. Nothing found missing on main.

## Deferred entries closed

None (the TUs have no deferred entry for these functions).

## Names across groups

`StingerLife`, `StingerPhase`, `StingServices`, `BuzzServices`, `StingerWorld`, `STINGER_ACTOR` (`0x16F`).

## Helpers

None: `actors_transformations_bee` exposes `SPEC` and `candidate`.

## Files and fragments

- Port: `actors/transformations/bee.rs`, `actors/transformations/bee/stinger.rs`; four specifications (above).
- Runner: `port_tests/src/actors_transformations_bee.rs`, `port_tests/tests/actors_transformations_bee.rs`,
  `pub mod actors_transformations_bee;` in `lib.rs` (and `integration/lib_rs.txt`).
- Fragments (`workers/w3/integration/`): `mapping.toml` (`ba/bee.c`, `ba/buzz.c`, `ch/stinger.c`: rust_notes plus
  one sentence, `status = "ported"`), `types.toml` (`StingerLife`, `StingerPhase`), `deviations.md` (C3, C4, C11),
  `deviations_sec5.md` (two B-10 rows), `lib_rs.txt`.

## Runs

Oracle runs of `actors_transformations_bee`: 14 (w3-o0001 cancelled while the queue held it; o0002 to o0014 and
o0015, the last, green: o0002 the original could not look up `func_800136E4`, then the allow lists of the vector
helpers, the actor bit functions and the homing setters, the NaN cooldown, the subnormal inputs, the raw addresses
of the array arguments, the actor's behaviour word, the skip flag, the overlay `subaddielink`; o0013 green; o0014
after a clippy fix of a literal; o0015 after the tie draws and the descriptor check). Gate runs: see the final
message.
