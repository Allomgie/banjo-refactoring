# Plan: the registry against `gemarkersDll` (oracle unit of `bt_game::registry`, with PL-26; decomp `dd255b2`)

The group's progress note, cut and open questions are in `world.md`.

## 1. Summary

The oracle comparison that 4a group 2's `registry.md` §9 set for wave 5
and 5-0 K7 gave to `bt_game`: for every actor id, the original's table of
getters (`gemarkersDll_entrypoint_0`) against the registry the port built
(W4). With PL-26 folded in (Q-6W-11): for every id that has a kind, the
original descriptor's data fields against the port's `ActorInfo`, and
each hook slot's presence. The hooks' identities are compared by each
kind's own oracle tests already (PL-26's premise) and are not repeated.

The unit is a specification and an adapter in `mips-runner/port_tests`
plus a candidate function in `bt_game`; it ports no original. It can land
right after W4 with a list of kinds not yet ported (the readiness, F-O3);
it is done when that list is empty (5-0 K7: "done when the last group is
ported"), at the end of wave 6.

## 2. Contract (ids C-O…)

| Id | Original | Reads / writes | Calls | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C-O1 | `gemarkersDll_entrypoint_0` (4a g2 C90) | r the table of getters | – | none | the id as an `int`; outside the range NULL | none | 0 to 0xFFFF and the specials `FIRST - 1`, `FIRST`, `END - 1`, `END` (Q-g2-30's narrowing) | NULL ↔ `None`; a getter ↔ `Some(k)` (F-O2) | – |
| C-O2 | the getter a non-NULL entry names (one per kind; `<overlay>_entrypoint_n`) | r the overlay's descriptor | – | none | the descriptor's words | none | the ids C-O1 answers non-NULL | the descriptor's 0x50 bytes read after the call; each data field against `ActorInfo` (field by field, 4a's names); each hook slot NULL ↔ `None` | the hooks' identities (each kind's own tests) |

## 3. State

The case state is the id; the build's data (the table, the descriptors)
is read from the pinned oracle build at test time, never written to the
repository (PL-26's rule; R-1.10).

## 4. Types (ids T-O…)

```rust
// mips-runner/port_tests/src/game_registry.rs
pub struct DescriptorImage { pub words: [u32; 20] }             // T-O1: the original's 0x50 bytes as read
pub struct Readiness { pub pending: Vec<ActorId> }               // T-O2: ids whose kind is not ported yet
```

`DescriptorImage` lives in the adapter only (raw layout belongs to the
adapter, REVIEW_CRITERIA §4.7).

## 5. Functions (ids F-O…)

| Id | Item | What | |
|---|---|---|---|
| F-O1 | `bt_game::registry::lookup(kinds: &Kinds<World>, id: ActorId) -> Option<&ActorInfo<World>>` | the candidate: `kind_of` then `info` (no new behaviour; a `pub` entry for the adapter) | fixed |
| F-O2 | `port_tests::game_registry` adapter | builds `Kinds<World>` once with `World::new` on `BT_ROM` (or `Kinds::build` over `kind_lists()` with W2's `RomData`); per case: the original's answer → `None`/`Some`; for `Some`, runs the getter (its overlay loaded) and compares the image's data fields with the port's descriptor | fixed |
| F-O3 | the readiness list | the ids whose original getter's function has no `doc(alias)` in the port (by the mapping): their mismatch is expected and reported as pending, not failed; empty at the end of wave 6 | preferred |

## 6. The cut

`crates/bt-game/src/registry.rs` (F-O1, a few lines),
`verification/specs/bt_game/registry.toml` (the specification),
`mips-runner/port_tests/src/game_registry.rs` and
`tests/game_registry.rs` (adapter and test). `port_tests` gains the
dependency `bt_game` (shared with W6, W7).

## 7. Idioms

None beyond the adapter's: data fields are compared by name, so a
renamed field (L1: a placeholder named later) changes one line.

## 8. Names

| Id | Word | Meaning | |
|---|---|---|---|
| N-O1 | descriptor image | the original descriptor's bytes as the adapter reads them | preferred |
| N-O2 | pending kind | an id whose kind is listed in the original but not ported (F-O3) | preferred |

## 9. For the specification and the adapter

- **Domain:** ids 0 to 0xFFFF in sequence (a sweep, not random), plus the
  four specials; the range constants (`FIRST`, `END`) are the live
  `KindRegistry`'s.
- **The getter's call needs its overlay loaded:** the runner maps
  overlays by I4/I20; each getter lies in another overlay and the
  overlays share link addresses, so the adapter loads the overlay of the
  returned getter per case. If the runner cannot load an overlay by a code
  address today, that is a missing harness feature to report (brief §7),
  not to design around.
- **Data fields compared** (4a group 2's T4 names): `marker_kind`,
  `actor_id`, `model`, `initial_state`, `animations`, `activity_radius`,
  `draw_distance`, `shadow_scale`, `removal_flag`, `animation_asset`,
  `flags`, `handlers` (presence), `local_data_sizes`, `respawn`
  (presence), `unknown_48`, `unknown_4c`; the hook slots by presence:
  `update`, `alternative_update`, `draw`, `on_remove`, `first_update`,
  `spawn`, `on_message`.
- **Typed fields** (`animations`, `respawn`, `handlers`): the port holds a
  reference (O14), the original a pointer; the adapter compares presence
  and, where the reference names a table of the port's, the table's
  identity by its symbol (the alias of the table's type or const).
- No stubs (the getters are leaves).

## 10. Considered and rejected

- **Comparing hook identities here:** the hooks are functions of other
  modules; their identities are each kind's oracle tests' (PL-26: they are
  compared there) and a fn pointer cannot be named at run time without
  a table kept only for the oracle (§4.13).
- **Random ids:** the sweep over 0 to 0xFFFF is cheap and complete.
- **Waiting with the unit until the end of wave 6:** the readiness list
  makes it useful as soon as W4 exists.

## 11. Open questions

- **Q-6W-11 (PL-26 here).** PL-26 asks for a comparison of every ported
  descriptor's data fields with the original's, read at test time. W5
  reads the same descriptors. Blocks: §9's field list. Options: (a) W5
  does PL-26 for every kind; (b) PL-26 stays a per-adapter polish of 4c
  and 4d. Recommendation: (a), and PL-26 is closed by W5. Meanwhile: (a).
  **Answered (2026-12-19):** (a): W5 does PL-26 for every kind; PL-26 is closed by W5.

## 12. Checks

- [x] 4a g2's C90 and §9, Q-g2-30 read; 5-0 K7 read; PL-26 read.
- [x] Contract rows with stop points (none) and wraps (none).
- [x] No values of data; the descriptors are read at test time.
- [–] Declarations: `lookup` is one line over W4's compiled types; the
      adapter's types are port_tests' (not compiled here).
- Not checked: whether the runner loads an overlay by a code address
  today (VERIFICATION §4 not read to that point).
