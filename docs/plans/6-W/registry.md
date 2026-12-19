# Plan: `bt_game::registry` (the walk of the kind lists; no translation unit, decomp `dd255b2`)

The group's progress note, cut and open questions are in `world.md`.

## 1. Summary

The original finds a kind's descriptor by its actor id through a table of
getters (`ge/markersDll.c`, `gemarkersDll_entrypoint_0`); the port's
descriptors are `ActorInfo<World>` values behind `KindRef`, and 4a group
2's `KindRegistry` maps an actor id to its `KindRef` (D-27, 5-0 K7). This
unit writes `bt_game`'s side: it walks the kind lists that the core and
the content expose, in a fixed order, reads each content entry's
descriptor data from the ROM (W2, `KindData`), builds the table of
descriptors (`Kinds<World>`) and fills the registry; it also registers
the kinds' own collision-handler tables (Q-5-6 (a)). `World::kind_info`
and `World::kind_of` answer from it (W1 F-W5). It extends wave 5 K0's
walk (5-0 §3.9: the walk over the slab door and switch) to every list.

## 2. Contract (ids C-R…)

| Id | Rule | Checked by |
|---|---|---|
| C-R1 | Every listed kind is registered under the actor id its list gives, once | F-R6 (duplicate test), W5 |
| C-R2 | `KindRef` numbers follow the walk's order (R-4.10); no game code depends on them | review (no `KindRef(n)` literal outside tests) |
| C-R3 | Two entries with one actor id, or an id outside `KindRegistry`'s range, fail the walk with the family's name (`RegistryError`), never overwrite | F-R6 |
| C-R4 | A content kind's descriptor data is the ROM's (`KindData` at `KindEntry::data`); its hooks are the code's (5-0 "hooks are code") | W5 (data and hooks against the original's descriptors) |
| C-R5 | The handler tables are registered in the lists' order; each table's `HandlersRef` equals its constant in `bt_game_content::handlers` | F-R7 |

## 3. State (ids T…)

| Symbol | Class | Becomes |
|---|---|---|
| `ge/markersDll.c`'s table of getters | code | the lists (the families' functions), walked here |
| the descriptors in the overlays' data | ROM content | `KindData` (wave 5 K0's type, read by W2's `RomData`) merged into `ActorInfo` |
| the kinds' handler tables (getters at descriptor +0x2C) | code | `HandlerTables<World>` registered by the walk (Q-5-6) |

## 4. Types (ids T-R…)

Compiled in `workers/p6/g6_W/src/registry.rs` (5-0's scratch sketch
`workers/p5/scratch/src/registry.rs` taken over).

```rust
pub struct Kinds<W> { pub infos: Vec<ActorInfo<W>>, pub registry: KindRegistry }        // T-R3 [fixed]
pub struct KindList<W> { pub family: &'static str, pub entries: Vec<(ActorId, Listed<W>)> } // T-R4 [fixed]
pub enum Listed<W> { Code(ActorInfo<W>), Rom(KindEntry<W>) }                            // T-R6 [preferred, Q-6W-13]
pub trait KindDataSource { fn kind_data(&mut self, place: KindDataRef) -> Result<KindData, LoadError>; } // T-R2
pub enum RegistryError { Load(LoadError), Duplicate(&'static str, ActorId), OutOfRange(&'static str, ActorId) } // T-R5
```

- **T-R3:** `infos[k.0]` is the descriptor of `KindRef(k)`; `registry` is
  4a's `KindRegistry` (live `actors/framework/registry.rs`).
- **T-R6:** the core's lists give complete descriptors in code (live
  `current_kinds<W>() -> [(ActorId, ActorInfo<W>); 2]`, 4d L9's
  Q-4dL9-22); the content's give `KindEntry { data, info }` (5-0 T3). The
  walk takes both (Q-6W-13).
- `KindData`, `KindDataRef`, `OverlayRef`, `KindEntry` are wave 5 K0's
  (P1-17: in `bt_game_core::actors::framework`); 6-W declares none of
  them.

## 5. Functions (ids F-R…)

| Id | Item | What | |
|---|---|---|---|
| F-R1 | `Kinds::<W>::build(lists: Vec<KindList<W>>, source: &mut impl KindDataSource) -> Result<Kinds<W>, RegistryError>` | the walk: per list, per entry in order: `Code` → the descriptor; `Rom` → `with_data((entry.info)(), &source.kind_data(entry.data)?)`; push, register | fixed |
| F-R2 | `Kinds::info(&self, KindRef) -> &ActorInfo<W>` | for `ActorWorld::kind_info` | fixed |
| F-R3 | `Kinds::kind_of(&self, ActorId) -> Option<KindRef>` | for `ActorWorld::kind_of` | fixed |
| F-R4 | `with_data<W>(info: ActorInfo<W>, data: &KindData) -> ActorInfo<W>` | the data fields from the ROM, the hooks from the code | fixed |
| F-R5 | `kind_lists<W: GameBundle>() -> Vec<KindList<W>>` | the lists in the walk's order (below) | fixed: one function; the order preferred |
| F-R6 | unit tests `registry::tests` | a fake source; two lists with one id → `Duplicate`; an id past `KindRegistry::END` → `OutOfRange`; the `KindRef` numbers follow the order; every list of `kind_lists` is non-empty once its group is ported (a list's family name in the failure) | fixed |
| F-R7 | handler tables (Q-5-6 (a)) | the families' `fn <name>_handlers<W>() -> Vec<(HandlersRef, MarkerHandlers<W>)>` walked in the same order into `World`'s handler tables; a test asserts each position equals its `bt_game_content::handlers` constant | fixed (5-0) |

**The walk's order [preferred]:** the core's lists in module order
(`actors::framework` and the player's kinds, `subsystems::combat`
(freeze), `subsystems::physics` (currents), the other 4d lists, P1-17);
then the content's families in `Content`'s field order (5-0 K6:
`interactables`, `enemies`, `bosses`, `npc`, `collectibles`, `minigames`,
`environments`); then wave 6: `session_kinds` (6-1 F-K),
`game_select_kinds` (6-2), `bottles_revenge_kinds` (6-3). A list a group
has not ported yet is absent; the test of F-R6 names the ported ones
(5-0 K7: "until then the registry's test names the ported kinds").

`GameBundle` is the union of every family's bundle (a blanket trait in
`bt_game::registry`), which `World` satisfies (W3 F-F10).

## 6. The cut

One file, `bt_game/src/registry.rs`. The lists' functions are their
owners' (core modules, content families, 6-1 to 6-3).

## 7. Idioms

- **No `KindRef` literal** outside tests (C-R2): code that needs a kind
  asks the registry by actor id.
- **The walk fails loud and early:** `World::new` returns the error
  (W1 F-W1); a duplicate is a port bug, not a ROM problem.

## 8. Names

| Id | Word | Meaning | |
|---|---|---|---|
| N-R1 | kind list | a family's `<family>_kinds<W>()` (5-0 K7) | fixed |
| N-R2 | the walk | F-R1 over F-R5's lists | fixed |
| N-R3 | `Listed` | an entry with its data in code or in the ROM | preferred |

## 9. For the specification and the adapter

No oracle entry (the comparison with the original is W5). The unit tests
of F-R6 and F-R7, and a ROM test (`BT_ROM`): `World::new` succeeds and
`kind_of` answers for every listed id.

## 10. Considered and rejected

- **One global registry (`static`):** D-27 put the registry in the
  world; tests build their own.
- **The registry keyed by `ActorId` in a `HashMap`:** 4a's `KindRegistry`
  (a vector over the id range) is committed and answers the original's
  range behaviour (FIRST/END).
- **Reading the core's descriptors from the ROM too:** the core's
  committed lists carry their data in code; changing them is the core's
  decision (Q-6W-13 (b)).

## 11. Open questions

- **Q-6W-13 (against 5-0 K7 / P1-17 and the live core).** 5-0 K7 and P1-17
  give every list the form `Vec<(ActorId, KindEntry<W>)>` with the data
  read from the ROM; the live core's `current_kinds` returns `[(ActorId,
  ActorInfo<W>); 2]` with the data in code (4d L9, Q-4dL9-22). Blocks:
  F-R1, T-R6. Options: (a) the walk takes both (`Listed::{Code, Rom}`) and
  W5 checks both kinds of descriptor against the original; (b) the core's
  lists move to `KindEntry` with a ROM place (needs a core2 variant of
  `KindDataRef`, whose `overlay` field cannot name core2). Recommendation:
  (a). Meanwhile: (a).
  **Answered (2026-12-19):** (a): the walk takes both forms; W5 checks both kinds of descriptor.
- Q-6W-7 (6-1's list form) in `world.md` §11.

## 12. Checks

- [x] 4a g2's registry (F120 to F124, §9) and 5-0 K7, §3.9 read; the live
      `registry.rs`, `kind.rs` and `water_current.rs` read.
- [x] No duplicate type: `Kinds` is 5-0's sketch, taken over; `KindList`,
      `Listed`, `RegistryError`, `HandlerTables`, `GameBundle` grepped
      (`scripts/s15.sh`: none).
- [x] Declarations compiled (`registry.rs`, `cargo check` exit 0).
- Not checked: the core's other list functions (4d's, the player's
  passengers) are not in the live port yet (P1-17 names them).
