# Findings report: `bt_game_core::subsystems::cutscene` leaves `anim_seq` and `anim_sequence` (wave 4d, unit `l2/anim_seq`)

Port of the animation event list of a cutscene character and of its data block 0: 20 functions (1972 bytes) of two TUs,
`overlays/an/seq.c` (12 functions, 10 ported, 2 dropped) and `overlays/ch/anim.c` (10, all ported). Plan:
`plans/4d/l2/anim_seq.md` (rows C40 to C61). Files (`crates/bt-game-core/src/subsystems/cutscene/`): `anim_seq.rs` (the
closed enum `CueAction`, `AnimEvent`, the list `AnimSequence`, `AnimSeqState`, the traits `AnimSeqServices` and
`AnimSeqBounds`, `fire`, `push_anim_event`, `set_anim_event_delay`, `run_anim_sequence`, `free_anim_sequence_list`),
`anim_sequence.rs` (`AnimSlots`, the trait `AnimSlotServices`, the slot actions, `init_anim_sequence`,
`free_anim_sequence`, `apply_anim_slots`, `update_anim_sequence`); the root `cutscene.rs` gains the field
`Cutscenes::anim_seq`; `intro/anim_cues.rs` and `intro/cue_drivers.rs` gain five minimal newtypes (below).
Specifications (`verification/specs/bt_game_core/subsystems/`): `cutscene_anim_seq.toml` (10 entries) and
`cutscene_anim_sequence.toml` (10). Adapter and test (`mips-runner/port_tests`): `src/subsystems_cutscene_anim_seq.rs`
(`SPEC`, `SPEC_SLOTS`, `SPECS`, `candidate` dispatching on the original's name), `tests/subsystems_cutscene_anim_seq.rs`.

## Functions (22 originals, 20 ported, 2 dropped, 20 oracle entries)

Every entry ran 3000 cases, 0 traps, 0 mismatches (last run w3-o0005).

| TU | Original | Rust item |
|---|---|---|
| `an/seq.c` | `anseq_entrypoint_0`, `_6` | `AnimSequence::clear`, `AnimSequence::new` |
| | `func_80800000_anseq` | `fire` (one event: the delay, then the action) |
| | `func_80800134_anseq`, `_2`, `_3`, `_4` | `push_anim_event` (the count is the action's) |
| | `_5`, `_7`, `_8` | `free_anim_sequence_list`, `set_anim_event_delay`, `run_anim_sequence` |
| | `_1`, `_9` | dropped (the mark byte, Q-4dL2-4; the handle's dereference, the holder holds the object) |
| `ch/anim.c` | `chanim_entrypoint_0`, `_1`, `_2` | `clear_slot`, `set_anim_slot`, `random_slot` |
| | `_3`, `_4`, `_5` | `anim_seq::push_anim_event` with `ClearSlot`, `SetSlot`, `RandomSlot` |
| | `_6`, `_7`, `_8`, `_9` | `free_anim_sequence`, `init_anim_sequence`, `apply_anim_slots`, `update_anim_sequence` |

## Deviations from the plan

- **The five cue newtypes are declared in unit 3's own files** (coordinator's decision): `CueCharacter(i32)` (T11) and
  `ShakePreset(i32)` (T14) in `intro/anim_cues.rs`, `AudioTarget(i32)` (T18), `FxCue(u32)` (T20) and `LightCommand(u32)`
  (T21) in `intro/cue_drivers.rs`, each with the plan's derives (`Clone, Copy, Debug, PartialEq, Eq`) and a one-line doc
  saying l2/anim_cues adds its constants and methods. `types.toml` lists them with those modules.
- **Narrow traits instead of `L2World` / `CutsceneWorld` methods.** `AnimSeqServices` (the callbacks the actions call, the
  actor's controller and its test of a time), `AnimSlotServices` (the actor of a marker, block 0, the animation id, the
  random draw, the part selectors, the registration of the cues) and the bound `AnimSeqBounds` (`CutsceneState` plus both).
  No method of a widely implemented trait was added.
- **`fire` is `pub`** (the plan has it private): the oracle calls the firing of one event (`func_80800000_anseq`) directly.
- **`cue_camera_shake(marker, preset)`** takes the marker and the preset only: the original's third word is -1 in every
  push (plan T6), so the logged stub call carries the -1 itself.
- **The animation controller is two service calls**, `has_animation_controller` and `controller_has_passed`: the original
  asks `func_80104248` twice in `chanim_entrypoint_9` (the update's test, the run's), and the run itself tests it once
  more; the port keeps one call per original call.
- **`set_anim_slot(world, marker, slot: i32, value: i32)`** as the plan names it (unit 4 calls it); the slot is checked
  against the 60 selectors (a panic, below).
- **The list is the holder's `Option<AnimSequence>`** (D-20): `chanim_entrypoint_6` takes it out, `_7` makes a new one when
  the cue character is set, `_9` takes it out of block 0 for the run and puts it back; the heap's handle management is not
  ported. The adapter logs the original's stub calls for it (`func_8001B668`, `func_800B2DC0`, `func_800B2D48`,
  `func_8001B754`) where the original makes them, and writes the handles and the vector's header back.
- **The mark byte is not kept** (Q-4dL2-4, DEVIATIONS P1-28 of the plan): the original writes 1 into the previously pushed
  event's byte (possibly of another list); nothing reads it. In the oracle the global's last-pushed pointer points to an
  object whose byte holds 1 already, and a timed new event gets its 0.

## C lookups

`overlays/an/seq.c` read in full (148 lines), `overlays/ch/anim.c` has no C (ten `GLOBAL_ASM`): its functions are read from
the plan's rows C52 to C61 and checked by the oracle (the stub log: the order of `func_80100074`, `func_8001B668`,
`func_800B2DC0` in the init; `func_80104248` twice in the update; the cell, not the block, passed to
`inantab_entrypoint_4`; the resident stubs `_chanim_entrypoint_0` to `_2`, not the overlay's addresses, stored by the three
registrations — found by the oracle's runs 2 and 4).

## Glitch candidates and narrowed domains

- **A timed event on an actor without a controller** (`anseq_entrypoint_8`): the original reads through a null pointer; the
  port panics "anim sequence without an animation controller" (unit test, not the oracle: the standalone entry gets a
  controller, the update tests it first). Row in `integration/deviations.md`.
- **A slot index past 59** (`chanim_entrypoint_0` to `_2`): the original writes behind the block; the port panics "anim slot
  outside the 60 part selectors" (unit test). The index is a code literal (3, 4, 0xD) of the registrations. Row in
  `integration/deviations.md`.
- **Narrowed domains [A]:** a marker word is a small integer 0 to 255 (the port's `MarkerId`; `func_80106790` is a stub, so
  the word never serves as a pointer); the slot words are 0 to 59; an event's count is its callback's own and the words past
  it are 0 (what the pushes pass: NULL), the camera shake's third word is -1; a vector holds at most seven events of its
  eight places (a full vector grows by moving its block through the movable heap, which the stub cannot do: the growth is the
  `Vec`'s and covered by unit tests); the controller of the standalone run is not NULL; the delay bytes are 0 to 4 and 0xFF.

## Helpers

None: the new port_tests module `subsystems_cutscene_anim_seq` has `pub const SPEC` (and `SPEC_SLOTS`, `SPECS`, `candidate`).

## Deferred entries closed

None.

## Fragments

`integration/mapping.toml` (both TUs `ported`; `rust_notes` = the current text plus one sentence), `types.toml` (ten new types:
`CueAction`, `AnimEvent`, `AnimSequence`, `AnimSeqState`, `AnimSlots` and the five cue newtypes), `lib_rs.txt`
(`pub mod subsystems_cutscene_anim_seq;`), `deviations.md` (two rows, both glitch candidates).

## Gate, oracle and mutation runs

- Oracle: 5 runs (w3-o0001: every entry mismatched on the vector's `mem_end` pointer, which points one past its object;
  o0002: the slots' pushes stored the resident stubs' addresses, the init lacked the list handle, `vector_begin` and
  `vector_end` were not allowed; o0003: two blocks of one case could share a vector, the adapter's cache is keyed by the
  block and writes only changes; o0004: the cell, not the block, goes to `inantab_entrypoint_4`; w3-o0005: 20 entries, 0
  mismatches).
- Gate: see the final message (`gate_full.sh 3 --no-stamp` after the last edit).
- Oracle run 6 (w3-o0006, after the spec change below): 20 entries, 0 mismatches.
- Mutation, round 1 (w3-0001, generated by `scripts/make_mutants.py`: comparisons, connectives, conditions, negations, boundaries,
  removed statements and calls, plus hand-written mutants for every enum-to-enum match of `run_action`, the service calls'
  arguments and the constants; 77 mutants over the non-test lines of the two files): 70 caught by the oracle, 3 caught by the
  unit tests, 3 survived, 1 build error (the removal of the `return` of a `let ... else`; replaced by the mutant "update runs
  an empty list for an actor without one").
- The three caught only by unit tests (the oracle cannot see them: the original has no bound test, the glitch candidate
  above): the slot bound `<` to `<=` and the selector count 60 to 61 (`a_slot_past_the_block_panics`), and "apply copies
  zeros", which the oracle did not see because the stub of `func_800DF758` logged only the pointer: the spec now declares its
  argument as the pointee `i32[60]`, so the log holds the 60 selectors (oracle run 6); the mutant is caught by the oracle in
  round 2.
- Survivors, all equivalent (`expect = "equivalent"` in the job):

| id (round 1) | mutant | why no input separates |
|---|---|---|
| seq-17 | `free_anim_sequence_list`: `drop(sequence)` removed | the list is moved into the function and dropped at its end either way |
| seq-h40 | `AnimSequence::new`: `with_capacity(2)` to 3 | a `Vec`'s capacity is not part of its value |
| slots-h75 | `update_anim_sequence`: `.take()` to `.clone()` | the store at the end overwrites the block's list, and no event action reads the block's list during the run |

- Round 2 (`--only`: the three equivalents, the "apply copies zeros" mutant, the replacement of the build error, and the
  caught-unit mutants): result in the second message.
