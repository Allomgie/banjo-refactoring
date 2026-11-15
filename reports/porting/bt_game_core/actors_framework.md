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
