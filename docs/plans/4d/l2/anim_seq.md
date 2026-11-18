# Plan: the animation event list and the character's slots (group 4d L2, unit 2)

From `an/seq.c` (12 functions, 112 lines) and `ch/anim.c` (10, 88).
Modules `subsystems::cutscene::{anim_seq, anim_sequence}` (crate
`bt_game_core`). The group's section and the progress note:
`director.md`.

## 1. Summary

The **event list** (`anseq`) is a growing vector of timed events of an
animated cutscene character: each event has an animation time (or -1 for
"every frame"), a frame delay, and a callback with up to four words. Once
per frame the holder runs the list against the character's animation
controller: an event fires when the controller has just passed its time
(or every frame for -1); a delay counts frames down first, and an event
with a delay fires once. A global keeps the delay for the next push and
the last pushed event (for a mark byte nothing reads).

The **character's slots** (`chanim`) are block 0 of a cutscene actor:
60 part selectors the draw copies to the model, the actor's event list,
its cue character and the animation of the last frame. When the actor's
animation changes, the list is cleared and the cue character's cues for
the new animation are registered (unit 3); then the list runs. Three
callbacks write a slot (to 0, to a value, to a random value), and three
registrations push them.

Shape: the list is an R-object record (`AnimSequence`, T8) held as
`Option<AnimSequence>` by its two holders; the callbacks are the closed
enum `CueAction` (T6); the three pushes and the three registrations
merge into one `push_anim_event`; the global is the root's field.

## 2. Contract (ids C…)

Unless a row says otherwise: no wrap, nothing not observable. "Block 0"
is the actor's `KindBlock` slot 0 (T10).

| Id | Original, callers | Reads / writes | Calls, in order | Stop points | Raw values | Wraps | Domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C40 | `anseq_entrypoint_0`; C42, C54, unit 4 | w the list's length | – (the vector's clear) | none | – | none | empty and not | the vector | the old elements' bytes |
| C41 | `anseq_entrypoint_1`; C44 only | w the mark of the **last pushed event of any list** (`B_80800490.last_entry`) | – | none | – | none | – | – | the mark byte (nothing reads it; Q-4dL2-4) |
| C42 | `anseq_entrypoint_6`; C59, unit 4 | – | a handle of the movable heap, a vector (element 0x1C, capacity 2), C40 | none | – | none | – | handle ↔ `Some` (D-20) | the handle's number |
| C43 | `func_80800000_anseq`; C50 | rw the event's delay | delay 0xFF: nothing; delay > 0: delay − 1, nothing unless now 0, then 0xFF; then the action (T6's variant; the original's switch on the count: counts 0, 1, 5 are pushed by nobody) | none | – | none | delay 0, 1, 2, 0xFF; each variant | the callback pointer ↔ the variant | – |
| C44 | `func_80800134_anseq`; C45 to C47 | rw the list, the global | append (the vector may grow); time, count, callback, four words; delay := the pending delay; time -1: C41 with 1 (the **previous** event's mark), else the new mark 0; the pending delay 0; the last pushed := the new event | none | the pending delay `as u8` | the delay's truncation | -1 and not; growth and not | the words from the variant (O10) | the new event's mark when the time is -1 (uninitialised in the original) |
| C45, C46, C47 | `anseq_entrypoint_2`, `_3`, `_4`; unit 3, unit 4, C55 to C57 | as C44 | C44 with the count 2, 3, 4 | none | – | none | – | – | – |
| C48 | `anseq_entrypoint_5`; C58, unit 4 | – | the vector freed, the handle freed | none | – | none | – | `Some` → `None` | – |
| C49 | `anseq_entrypoint_7`; unit 4 | w the pending delay | – | none | – | none | – | – | – |
| C50 | `anseq_entrypoint_8`; C60, unit 4 | r the list, the controller | per event from the first while not at the end (the end re-read each step): time -1 or `has_passed(time)`: C43 | **the controller** (G panic "anim sequence without an animation controller": unit 4's update runs it without the test; Q-4dL2-12) | – | none | -1, passed, not passed; no events | – | – |
| C51 | `anseq_entrypoint_9`; C60, unit 4 | – | the handle's object (declared `void`; the callers use the result [D]) | none | – | none | – | dropped: the holder holds the object | – |
| C52 | `chanim_entrypoint_0`; event (C43) | w a slot of the marker's actor's block 0 | `actor_of_marker` [D: called without the marker; the event's first word passes through, Q-4dL2-9] | none | – | none | – | – | – |
| C53 | `chanim_entrypoint_1`; event, unit 4 (slot 0xD with flag 0xD) | as C52 | as C52 | none | – | none | – | – | – |
| C54 | `chanim_entrypoint_2`; event | as C52 | as C52; **random** `next_int_in(0, max + 1)` | none | – | none | max 0 and more | – | – |
| C55, C56, C57 | `chanim_entrypoint_3`, `_4`, `_5`; unit 3 (antab) | – | C45 with C52; C46 with C53; C46 with C54 | none | – | none | – | – | – |
| C58 | `chanim_entrypoint_6`; unit 4 (on remove) | rw block 0's handle | handle set: C48; handle 0 | none | – | none | set and not | – | – |
| C59 | `chanim_entrypoint_7`; unit 4 (first update, the row's cue character) | w block 0 (0xFC bytes) | the block allocated; handle 0, last animation 0, cue character, slots 0; cue character set: C42 | none | – | none | set and not | the block | – |
| C60 | `chanim_entrypoint_8`; unit 4 (draw message) | r block 0 | controller (`ActorAnimations::of_actor`) and handle: `copy_part_selectors(slots)` | none | – | none | each | – | – |
| C61 | `chanim_entrypoint_9`; unit 4 (update) | rw block 0 | controller and handle: the animation id; changed: last := it, C40, cue character set: `register_anim_cues(cue character, marker, list, id as i16)` (unit 3); C50 with the controller | none | the id `as i16` | the id's truncation | changed and not; cue character and not | – | – |

Exceptions to O6, O7: none. Slot indices are code literals (3, 4, 0xD):
the index into `[i32; 60]` panics past it without a domain question.

## 3. State (ids T…)

| Original | Port |
|---|---|
| `B_80800490` {pending delay, last pushed event} | T9 `AnimSeqState { pending_delay }`, root field `Cutscenes::anim_seq`; the last pushed event is not kept (Q-4dL2-4) |
| the list's handle and vector | T8 `AnimSequence` (R-object) |
| block 0 of a cutscene character | T10 `AnimSlots` (R-block) |

## 4. Types (ids T…)

- **T6 `CueAction`** (fixed): the eleven callbacks, each with its words
  as typed fields: `MapPart`, `SkyPart`, `StepMessage`, `ClearSlot`,
  `CameraShake`, `Audio`, `Fx`, `Lights`, `SetSlot`, `RandomSlot`,
  `RandomDuration`. Marker words are `MarkerId`; the count is the
  variant's (O10). The shake's third word is -1 in every push and nothing
  reads it: derived by the adapter.
- **T7 `AnimEvent`** (fixed): `at: Option<f32>` (`None` is -1.0, O4 in
  its reading: the list's two tests are one meaning), `delay: u8`,
  `action`. No mark (Q-4dL2-4).
- **T8 `AnimSequence`** (fixed): `events: Vec<AnimEvent>`; `new`
  (C42), `clear` (C40); dropped for C48.
- **T9 `AnimSeqState`** (fixed): `pending_delay: i32`.
- **T10 `AnimSlots`** (fixed): `sequence: Option<AnimSequence>`, `slots:
  [i32; 60]`, `cues: Option<CueCharacter>` (unit 3's T11; 0 is `None`),
  `last_animation: i32`.

## 5. Functions (ids F…)

Declared in `workers/p4d/l2/src/anim_seq.rs`.

| F | Name | C | Note |
|---|---|---|---|
| F40 | `AnimSequence::clear` | C40 | method |
| – | (dropped) | C41 | the dead mark (Q-4dL2-4) |
| F42 | `AnimSequence::new` | C42 | method |
| F43 | `fire` (private) + F43a `run_action` | C43 | split: the delay, then the action's `match` |
| F44 | `push_anim_event(world, &mut AnimSequence, time, CueAction)` (NEW) | C44 to C47, C55 to C57 | merged: the three pushes are one function with the count in the variant; the three registrations are a push with the slot variants |
| F45 | `free_anim_sequence_list(AnimSequence)` | C48 | the drop |
| F46 | `set_anim_event_delay` (NEW) | C49 | |
| F47 | `run_anim_sequence(world, &mut AnimSequence, actor)` (NEW) | C50 | looks the controller up once as `Option`; panics only when a timed event needs it |
| – | (dropped) | C51 | the handle's dereference |
| F48 to F50 | `clear_slot`, `set_anim_slot` (NEW: unit 4 calls it), `random_slot` | C52 to C54 | |
| F51 to F54 | `free_anim_sequence`, `init_anim_sequence`, `apply_anim_slots`, `update_anim_sequence` (all NEW: unit 4) | C58 to C61 | |

The action's dispatch (F43a): `MapPart`, `StepMessage`, `CameraShake`,
`Audio`, `Fx`, `Lights`, `RandomDuration` go to unit 3 through the NEW
`CutsceneWorld` methods (`cue_map_part`, `cue_step_message`,
`cue_camera_shake`, `cue_audio`, `cue_fx`, `cue_lights`,
`cue_random_duration`); `SkyPart` to `SceneWorld::set_sky_part` (4b);
the slot variants to F48 to F50 directly.

Counts: 22 originals; planned 20 (12 functions); merged 6 (C45 to C47,
C55 to C57 into F44); split 1 (F43); deferred 0; dropped 2 (C41, C51).

## 6. The cut

One unit with the slots: `chanim` is the list's only holder besides the
character, and its registrations are pushes.

## 7. Idioms

- R-object: a holder takes the list out of its block (`Option::take`),
  runs it, and stores it back; the callbacks never touch the running
  list (they write slots, cue effects, or another actor's block 0).
- C50's loop re-reads the length each step (O7 for the original's
  end pointer); nothing pushes during a run, so it is a plain index loop.
- C43's delay: the branches as the original orders them; 0xFF is a
  `const DONE: u8`.

## 8. Names (ids N…)

- **N5** "event list" (`AnimSequence`), "event" (`AnimEvent`), "cue
  action" (`CueAction`), "slots" (`AnimSlots`); the NEW methods of §5.

## 9. For the specification and the adapter

- The adapter maps a handle to the vector's elements: time (-1.0 ↔
  `None`), the count and callback ↔ the variant, the words, the delay.
  The mark byte is masked (C41, C44).
- C44's growth is not observable beyond the vector's contents.
- Stubs: unit 3's cue methods and `set_sky_part` (logged by name, I19);
  `has_passed` from the controller; `next_int_in`.
- **DEVIATIONS** (row, P1-28): "anim seq mark: the write of mark 1 into
  the previously pushed event (possibly of another list, possibly freed by
  the vector's growth) is not reproduced; nothing reads the byte."
- G panic (C50): a unique message; a DEVIATIONS row marked as a glitch
  candidate (P1-22), domain unsettled: whether every character row
  reaches C86 with the controller set depends on the kind's set-up order
  (C81, C59), not traced (case check Q-4dL2-12 (d)).

## 10. Considered and rejected

- `Box<dyn FnMut>` events (the mapping note): rejected; the set is closed
  and the adapter needs the words back (O2, O10).
- Separate push functions per count: rejected (thin wrappers become a
  parameter, PORTING_GUIDE §6).
- A pointer-like `last_entry` index in T9: rejected with Q-4dL2-4.

## 11. Open questions

- **Q-4dL2-4 (the mark).** C44 with time -1 calls C41, which writes 1 into
  the mark of the event pushed before (the global's last entry: of any
  list, and a pointer into the old buffer when this push grew the
  vector); the new event's own mark is left uninitialised. Nothing reads
  the mark. Options: (a) reproduce with a global (list, index) reference;
  (b) mark the previous event of the same list; (c) **recommended**: no
  mark (O10: a byte nothing reads), the byte masked, a DEVIATIONS row.
  The only -1 push is unit 3's cue set 0x47 (reachable).
  **Answered (2026-11-18, P1-28):** (c): no mark field, the byte masked, and the DEVIATIONS row of §9.

## 12. Checks

- C43: delay 0, 1, 2, 0xFF; every variant once.
- C44: time -1 and not; the pending delay above 0xFF (the truncation).
- C50: an empty list; -1 events; passed and not; unit 4's call without a
  controller (the G panic).
- C61: the animation unchanged, changed with and without a cue
  character; the id above 0x7FFF (the truncation).
