# Plan: `actors::framework::registry` (from `ge/markersDll.c`, entry point 0, decomp `dd255b2`)

The group's progress note, vocabulary and open questions are in
`spawn_respawn.md`. Scope by the interface plan (Q-4a-4, answered (a)):
the table's type, the range check, the lookup by actor id and the
up-call. The table's content (about 400 kinds) and the comparison of the
function against the original with that content are wave 5's.

## 1. Summary

`gemarkersDll_entrypoint_0` gives an actor id the getter of its kind's
descriptor: a range check and one read of a table of getters (the rest
of the 1,970-line file is that table). In the port the kinds live in
`bt_game`, above the core. The core declares the table's type,
`KindRegistry`, with the check and the lookup; `bt_game` owns the
instance, fills it when it registers its kinds, and answers the
framework's up-call `ActorWorld::kind_of` from it.

## 2. Contract (ids C…)

| Id | Original | Reads / writes | Calls | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C90 | `gemarkersDll_entrypoint_0`, one caller (`func_80108C90`, the spawn) | the table `D_80800090_gemarkersDll` | – | none | the id is an `int`: below the first id or from the end id on, no kind; inside, the table's entry, which may be NULL | none | the caller passes actor ids of 12 and 16 bits; the specification covers 0 to 0xFFFF (Q-g2-30) | maps a getter's address to the `KindRef` of the registry and back; NULL is `None` | in 4a: the table's content (wave 5) |
| C91 | `gemarkersDll_entrypoint_1`, one caller (`ba/setup.c`), mapped to `world::transit::entrances` | – | `func_800A9C98` | none | the entrance as an `int`; outside its range the result is 0 | none | -1 to 0x29, both answers of the stub | – | – |

O2 for C90: the set of ids is open (mods add kinds, R-8.4) and NULL
entries exist, so the id stays `ActorId(u16)` and the lookup returns
`Option<KindRef>` (O4: the original has one "none", the NULL getter, and
the range check produces the same NULL).

## 3. State (ids T…)

| Id | Original | Class | Becomes |
|---|---|---|---|
| T40 | `D_80800090_gemarkersDll` (one getter or NULL per actor id from the first id to the end id; the mapping notes the declaration's length is written as 490 where the range check implies 0x490 entries) | table of function pointers | `KindRegistry`, filled by `bt_game` (D-27: the registry of kinds); stage F fixed the form of a kind's reference (`KindRef`, O14) |

## 4. Types (ids T…)

Compiled in `workers/p4a/g2/src/registry.rs`.

```rust
/// The table that gives an actor id its kind.
pub struct KindRegistry {
    /// One entry per actor id from `FIRST` to `END - 1`. Invariant: `LEN` entries.
    pub kinds: Vec<Option<KindRef>>,
}
impl KindRegistry {
    pub const FIRST: ActorId;      // the first id of the range check
    pub const END: ActorId;        // the id behind the last one
    pub const LEN: usize;          // END - FIRST
}
```

- Derives `Clone, Debug, PartialEq, Eq`; `Default` is `new()` (a table of
  `LEN` `None`s), written by hand so that the invariant holds.
- The field is `pub` for the adapter (O11); `register` keeps the
  invariant for production code.
- The two bounds are literals of the C's range check (code, PORTING_GUIDE
  §8). The table's content is not ROM content the core reads: each entry
  is the reference of a kind `bt_game` registers.
- `ActorId` is declared in `kind.rs` (`spawn_respawn.md` T4).
- Catalogue entry: `KindRegistry` (origin
  `overlays/ge/markersDll.c:D_80800090_gemarkersDll`).

## 5. Functions (ids F…)

| Id | Original | Rust item | Kind | Row | |
|---|---|---|---|---|---|
| F120 | `gemarkersDll_entrypoint_0` | `KindRegistry::kind_of(&self, actor_id: ActorId) -> Option<KindRef>` | ported | C90 | fixed |
| F121 | – | `KindRegistry::new() -> KindRegistry` | new | – | fixed |
| F122 | – | `KindRegistry::register(&mut self, actor_id: ActorId, kind: KindRef)` | new (for `bt_game`); panics for an id outside the table | – | preferred |
| F123 | – | `ActorWorld::kind_of(&mut self, actor_id: ActorId) -> Option<KindRef>` | new required method (an up-call: logged as `_gemarkersDll_entrypoint_0`) | C90 | fixed (Q-4a-4) |
| F124 | `gemarkersDll_entrypoint_1` | `entrance_marker_id<W: SessionWorld>(world: &mut W, entrance: i32) -> i32` in `world/transit.rs` | ported there (Q-g2-31) | C91 | fixed |

- F120: `None` for an id outside `FIRST..END`, else the entry.
- F123 is implemented by the game's `World` with its registry's
  `kind_of`; the adapters of the spawn's entries stub it (a getter
  callback or NULL, `spawn_respawn.md` C19).
- F124: with the special sequence active (`SessionWorld::
  in_special_sequence`, `func_800A9C98`) entrances 1 to 8 give the
  entrance plus an offset; otherwise entrances 1 to 0x28 give themselves;
  every other entrance gives 0. The result stays the original's `int`
  (0 is "no marker" and the one caller passes it on: O5).

## 6. The cut

One file, `registry.rs`: the type and its three methods. F124 goes to
`world/transit.rs` (the mapping's target; the file exists).

## 7. Idioms

The range check is `checked_sub` on the id against `FIRST` and `get` on
the vector; no subtraction that can wrap.

## 8. Names (ids N…)

| Original | Name |
|---|---|
| `gemarkersDll_entrypoint_0` | `KindRegistry::kind_of` |
| `D_80800090_gemarkersDll` | `KindRegistry::kinds` |
| the two bounds of the range check | `KindRegistry::FIRST`, `KindRegistry::END` |
| `gemarkersDll_entrypoint_1` | `entrance_marker_id` |

N3 (actor id) and N2 (kind) of the interface plan hold; "marker id" of
the overlay's name is the actor id.

## 9. For the specification and the adapter

- **4a:** no oracle entry for F120 (the table is not filled); unit tests
  assert: an id below `FIRST` and `END` itself give `None`; `FIRST` and
  `END - 1` give what was registered; a registered `None` stays `None`;
  `LEN` matches the bounds.
- **Wave 5:** the entry `gemarkersDll_entrypoint_0` with the id as its
  input over 0 to 0xFFFF plus the specials `FIRST - 1`, `FIRST`,
  `END - 1`, `END`, and the comparison of the result as "the getter of
  kind k" against the registry `bt_game` built.
- **F124:** stub `func_800A9C98` (`"random_bool"`); specials 0, 1, 8, 9,
  0x28, 0x29.
- The spawn's specifications stub `_gemarkersDll_entrypoint_0` and never
  run it.

## 10. Considered and rejected

- **A `match` over all ids** (the mapping's note): closes the set of
  kinds (R-8.4) and would sit in the core, which does not know the kinds.
- **The registry as a field of `Framework`:** the kinds' descriptors are
  generic over the world; the instance belongs where the descriptors are
  (`bt_game`). The core needs only the up-call.
- **A map keyed by `ActorId`:** the original's table is dense with holes;
  a vector with the same range check is the same lookup without hashing
  and keeps the "outside the table" and "NULL entry" cases apart for the
  tests.
- **Moving the whole unit to wave 5:** Q-4a-4, answered (a).

## 11. Open questions

- **Q-g2-30 (author, O5).** `kind_of` takes `ActorId(u16)`, the original
  an `int`. Negative ids and ids above 0xFFFF give "no kind" in the
  original and cannot be passed in the port. Recommendation: accept the
  narrowing; the callers store ids in 12 and 16 bits.
- **Q-g2-31 (against the interface plan, Q-4a-4).** The answer names
  "entry point 1" for this unit; the mapping gives
  `gemarkersDll_entrypoint_1` to `world::transit::entrances` and counts
  one function for the registry. Options: (a) this unit's porter ports
  F124 into `world/transit.rs` with its own specification entry; (b) it
  waits for the wave that ports `world::transit`. Recommendation: (a), it
  is ten lines with one up-call. Assumed: planned (F124), ported on the
  coordinator's word.

## 12. Checks

- [x] Both functions of the file read in full; the table was not read as
      data (its values are not in this plan).
- [x] Stop points and wraps: none, checked (integer compares and one
      table read).
- [x] Specials for the two range checks (§9).
- [x] O14: the table's entries are `KindRef`s.
- [x] O2, O4, O5 cited.
- [x] No `&mut` output.
- [x] Grep: `KindRef` (stage F's), no existing registry type in the
      crates or `mapping/types.toml`.
- [x] No function body, no data value, no quoted C.
- [x] Compiled (`workers/p4a/g2/src/registry.rs`).
- [ ] Not checked: the table's real length against the overlay's data
      (wave 5).
