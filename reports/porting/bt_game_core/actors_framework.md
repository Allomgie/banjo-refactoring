## Findings: bt_game_core::actors::framework (from core2/1EDFED0.c; stage F skeleton)

The skeleton of the actor framework, ported in stage F in the order of the
brief: the actor array first. The decisions it follows (storage,
iteration, world access, the kind descriptor, components, messages,
markers) are ARCHITECTURE D-27 and §4.3; the reasons and the oracle
constraints are in the stage F decision record.

| TU | Rust | Functions | Compared | Cases | Traps | Mismatches |
|---|---|---|---|---|---|---|
| `core2/1EDFED0.c` | `actors::framework::array` (`Actors`) | 13 | 12 | 4800 | 0 | 0 |
| `core2/1EDA900.c` | `actors::framework::messages` | 12 | 11 | 4400 | 0 | 0 |
| `core2/1ED8C80.c` | `actors::framework::manager` (and `kind`) | 28 | 23 | 9200 | 0 | 0 |
| `core2/1EC4CC0.c` (marker part, so far) | `actors::framework::markers` | 38 | 12 | 4800 | 0 | 0 |

### core2/1EDFED0.c: the actor array

`Actors` holds `Option<Vec<Actor>>`: the array does not exist before
`init` and after `free`, and the readers answer for that as the original
does. The order is the original's, and removal is its unordered erase
(`Vec::swap_remove`) with the fix-up of the moved actor's marker. The four
cursors are `ActorCursor` values the caller keeps; they hold no borrow.

The specification gives every case its array by hand (the vector holds
pointers into itself): a vector with room for ten actors and zero to ten
of them, each with a marker object, or no vector for the functions that
test for it. The vector library, `_bzero` and `aligned4_memcpy` run for
real; the served heap shows the new vector's block, the free and the
growth of a full vector (a quarter of the push cases), which the adapter
lays out from the port's state.

- **\[E\]** `func_80106630` (re-bases the vector after a heap
  defragmentation) is not ported: a `Vec` never moves under its owner
  (ARCHITECTURE §5, PORTING_GUIDE §6.6). Its mapping target should be
  `none::replaced_by_std`, as `func_800CA174` in `bt_core::time`.
- **\[E\]** The vector's room (30 at the start, five more when full) is
  not modelled: nothing but the vector reads it (D-20). The oracle sees the
  growth through the served heap, and the adapter derives it from the
  case's room.
- **\[A\]** Every caller passes `func_801066C0` and `func_80106768` an
  index inside the array; the original works on the memory behind the last
  actor, the port panics. The specification draws the index inside.
- **\[A\]** The actor that `func_801066C0` moves into the hole has a
  marker: the original writes through the pointer without a test, the port
  expects one.
- **\[A\]** `func_80106668`, `func_801066C0`, `func_80106768` and
  `func_80106790` are only called while the array exists; the original
  reads through the NULL vector (a bad address), the port panics. Unit
  tests cover the panics; the oracle cannot compare a bad address with a
  panic.
- **\[D\]** `func_801066C0`: the C declares `vector_at` as returning
  `E_1066C0 **`, so the index is written into the marker that the moved
  actor's first word points to, not into the actor (DECOMP_NOTES).
- **\[D\]** `func_80106768` and `func_80106790` have no `return`; the actor
  is returned in `$v0` from `vector_at` (DECOMP_NOTES).
- **\[D\]** `func_801068A8` does not advance its cursor; the caller does
  (DECOMP_NOTES).
- **\[D\]** `S_1069A4` (`func_801069A4`) is a view of the marker; the type
  catalogue classifies it as private (DECOMP_NOTES).

Not seen by the oracle, covered by unit tests: the NULL marker of
`func_801069A4` (a struct input cannot be NULL) and the panics above. A
marker index of 1024 or more (more than 1024 actors) is not reachable
with the cases' ten actors.

### core2/1EDA900.c: messages and the reply registers

`send_message` reaches the kind's message hook through the registry
(`kind::actor_info`, the port of `func_80100368`, and
`ActorWorld::kind_info`, an up-call into `bt_game`); the sends to many
actors walk the array with the reverse cursor, look each actor up again
after every send (a hook may change the array) and keep the first positive
reply. The reply registers stay state (`MessageReplies`).

The oracle runs the kinds as I19 callbacks: the actor's kind word points to
a getter callback that hands out the kind's descriptor (an object), whose
message hook is a second callback. Two kinds with their own replies, the
delete and message flags, the actor id and the positions are drawn per
actor (see the specification).

- **\[E\]** The overlay residency around the hook (`func_80081D34`,
  `func_80081D80`, `func_800819B4`) is dropped: with static linking there
  is nothing to load (R-3.6). The oracle runs `func_80081D34` for real; a
  callback address lies outside the syscall table, so the residency calls
  are not reached, which is the port's behaviour.
- **\[E\]** The reply registers are not return values (ARCHITECTURE
  §4.3 says "return values instead of mailboxes"): nothing clears them, so a
  sender whose message no hook answered reads the previous reply. Stage F
  record A6, Q-F1.
- **\[A\]** `func_8010108C` calls the message hook without a NULL test; the
  port expects a hook for a kind that accepts messages and panics
  otherwise.
- **\[G, unknown\]** `func_801013A8`: the second loop tests the reply left
  by the first loop, not its own (DEVIATIONS). The function is deferred to
  `world::spatial` (its callees are the cube grid's).
- **\[D\]** `func_80101010` returns no value; `func_80100368` passes the
  actor to the getter only through `$a0` (DECOMP_NOTES).
- **B-10** `func_801012D0`: a radius below about 10⁻¹⁹ has a subnormal
  square, which the console flushes (DEVIATIONS §5); the harness's B-10
  values are off for this entry.

### core2/1ED8C80.c: the actor manager

The set-up and free of the actor system, the update of each frame,
deferred deletion, the end of the frame, the release of stale resources,
the kinds' one-time hooks and the actors' extra data blocks. The update
walks the actors with the reverse cursor and looks the actor up again
after every call that can change the world (decision A2): a hook may mark
actors for deletion or spawn actors, which lie behind the cursor. The
calls into the components' pools are up-calls of service traits per called
module (`SceneWorld`, `CutsceneWorld`, `CameraWorld`, `MeshFxWorld`,
`PathWorld`, `EngineWorld`) and, for the framework's own units of wave 4a
that are not ported yet, of `PendingFramework` (record Q-F6). The
framework's globals are one struct, `Framework`. The flag words of the
actor are newtypes over their words with named views of the bits the
functions decide on (`flags`), the components' records are ids
(`components`), the extra data blocks are owned buffers on the actor
(Q-4a-9, record Q-F7).

The oracle runs the kinds as I19 callbacks with the continuation `then`:
in the update loop, kind a's update goes on in the real `func_800FFAB0`
(it marks its actor, and the linked actor, for deletion) and kind b's in
the real `func_80106668` (it spawns an actor); in the first updates of
`func_801001D8` and `func_801002C0`, kind a's hook marks its actor. That is
the call-order test of `func_800FF62C`: up to six actors of three kinds
with random flag words, 400 cases, up to 61 calls in a case, the same
calls in the same order with the same arguments. The adapter lays out what
the original leaves in the vector's freed and vacated bytes (the actors
of the freed array; the bytes the unordered erase leaves behind the end).
The handle table of the extra data blocks is stubbed; the adapter logs its
calls from the port's change of the block.

- **\[E\]** The overlay residency (R-3.6): `func_801002C0` unloads the
  code of the kinds of active actors without a radius or outside it
  (`func_80100230`, `func_80081D34`, `func_800819B4`), `func_8010038C`
  asks the residency on an activation. With static linking there is
  nothing to unload; `func_80100230` is not ported. The oracle runs the
  residency query for real (it finds no overlay), and the adapter logs the
  two calls for the main player's position.
- **\[E\]** Defragmentation (D-20): `func_800FFE08` and its cursor
  (`D_80124394`) are not ported, nor the empty `func_800FFBE4` and
  `func_80106A20`. Mapping targets: `none::replaced_by_std` and
  `none::matching_artifact` (the coordinator splits the target).
- **\[E\]** `func_800FF564` clears each actor's marker pointer before it
  frees the array; the port drops the actors with the array. The oracle
  sees the cleared pointers in the freed block, which the adapter lays out.
- **\[E\]** The extra data blocks (+0x82) are handles of the movable heap
  in the original (`core1/1E32FE0.c`) and owned buffers in the port: the
  size is rounded up to four bytes as in the original, the new bytes are
  zero. `Actor::local_data` returns the block, not a pointer.
- **\[A\]** An actor whose marker the update gives its rotation (behaviour
  bit 5 without bounce) has a marker, and an actor marked for deletion
  whose link names a marker names one whose actor lies inside the array:
  the original writes through the pointers without a test, the port
  panics (a unit test covers the first).
- **\[A\]** A kind whose actors use the alternative update (behaviour bit
  4) has the hook: the original calls it without a test.
- **\[A\]** `func_801002C0` removes the actors marked by the automatic
  spawns (`_suautobaddies_entrypoint_1`); the oracle's stub marks none, a
  unit test covers it.
- **\[G\]** The original holds the actor's pointer across the kind's
  hooks; a hook that spawns an actor into a full array moves the vector and
  the loop goes on in the freed block. The port looks the actor up again
  (decision A2). The oracle's array has room for every spawn of a case.
- **\[D\]** `func_800FF390` is an `int` function without a `return`; its
  callers ignore the value. `func_8010038C`'s view names the kind word
  (+0x10) `marker`: the residency query gets the kind's getter
  (DECOMP_NOTES).

Not seen by the oracle, covered by unit tests: the panics above and the
removal after the automatic spawns. The release cursor kept after the
first step of `func_800FFD10` is equivalent to not keeping it (the
mutation check's survivor 69, see the record).

### core2/1EC4CC0.c: the marker pool (in part)

Ported so far: the pool and the marker's setters, 12 of the 38 functions
of the marker target; the cube entry, the position, the collision
handlers, the model's radius and the draw are left (stage F record §7).
`Markers` holds the 200 markers, the bitmap of the slots in use and the
running number; `MarkerId` is the slot. The allocation takes the lowest
free slot, as the original's bitmap search does; the release clears the
slot's bit with a mask derived from the slot (`!(0x80 >> bit)`), not
copied from the original's table. `Marker` names the bytes these functions
touch: +0x0C (custom hits, a word), +0x12 (`MarkerStamp`: the running
number and the bit that keeps the marker out of the cube grid), +0x14
(model), +0x16 (animation).

The specification gives the pool as three state words: the 200 markers
(`D_80132ED0`), the bitmap (`D_80135450`) and the number (`D_8013546C`).
The oracle test fills the bitmap's leading bytes in half of the
allocation cases (all 25 in an eighth of those).

- **\[E\]** `func_800EBB74` tests the pool's address, which is never
  NULL: the port answers `true`.
- **\[E\]** `func_800EBB6C` and `func_800EBC04` are empty: not ported
  (target `none::matching_artifact`).
- **\[A\]** `func_800EC800` has no `return` for a marker without an actor;
  the original's result register then holds the test's zero, and the port
  returns `false` (compared: 0 mismatches).
- **\[A\]** A marker input of the oracle can only be the pool's first
  marker (the harness passes a struct input as an object's start and
  places state blocks only at symbols, record Q-F11). The release's slot
  arithmetic for the other slots is covered by unit tests.
- **\[G\]** A full pool: `func_800EBD78` returns NULL, and its caller
  `func_800EBED4` (not yet ported) zeroes 0x30 bytes at address 0.
