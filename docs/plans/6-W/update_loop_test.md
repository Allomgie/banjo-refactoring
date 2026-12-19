# Plan: the second test of the actor update loop (`port_tests`; 6-0 §6.3, Q-6-11; decomp `dd255b2`)

The group's progress note, cut and open questions are in `world.md`.

## 1. Summary

Stage F's call-order test runs the update loop `func_800FF62C` with three
made-up kinds whose hooks are callback stubs (STAGE_F_RECORD §3, I19).
The second test, planned since stage F and given to 6-W by Q-6-11, runs
the loop with **real kinds on both sides**: the getter at actor +0x10 is
the kind's real descriptor in its overlay, the hooks run under `allow`,
the port's registry (W4) answers with the same kind, and the hooks reach
real services through the concrete `World` (W3). It is the first test
that compares the composition of the framework, the kinds, the forwarding
and the session's getters. Wave 5 K0's trial point 4 runs the same loop
with its two kinds over a test world; this test generalises it to the
concrete `World` and to a growing list of kinds.

## 2. Contract (ids C-U…)

| Id | Original | Reads / writes | Calls | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C-U1 | `func_800FF62C` (the frame's actor update) | r/w the actor array, the markers, the props, the pools, the respawn records, the kinds' blocks; r `Session`'s and `GameCore`'s fields the hooks ask (6-0 §6.3 point 3); r/w every state the drawn kinds' hooks touch | the manager's loop and, per actor, its kind's hooks (real), and everything they call (real) | as `manager.toml`'s entry (`traps = "float_to_int"`), plus the drawn kinds' own | as each callee's | as each callee's | the case (§9) | the case-loaded `World` (W6 F-C1) with the registry of W4 | the order of calls (no stubs: compared through the order-sensitive state, e.g. the spawn order in the actor array) |

## 3. State (ids T…)

The case state is stage F's manager case (`actors_framework_manager.rs`:
actor array with room for twelve, markers, props, the pools, the respawn
records) **plus**:

| Symbol | Becomes |
|---|---|
| `Session`'s originals (the globals 6-1 maps, 6-0 T1) | `World::session` via 6-1's adapter reader |
| `GameCore` (`D_80127630`) | `World::manager.game` |
| the drawn kinds' blocks (data block 0, local blocks) | inside the actors (5-0 T1), as the kinds' adapters read them |
| every other state a drawn kind's hooks touch | by its module's reader (W6 T-C2, Q-6W-14) |

## 4. Types (ids T-U…)

```rust
// mips-runner/port_tests/src/game_update_loop.rs
pub struct TestKind { pub actor_id: ActorId, pub readers: &'static [&'static str] } // T-U1 [preferred]
```

`TestKind` is the spec's list of kinds the case may draw, each with the
state readers its hooks need (by name, resolved in the adapter).

## 5. Functions (ids F-U…)

| Id | Item | What | |
|---|---|---|---|
| F-U1 | spec `verification/specs/bt_game/update_loop.toml` | entry `func_800FF62C`, `rust = "update"` over `World`; `allow` = the manager's list (as `manager.toml`) plus `"<overlay>:*"` for each drawn kind's overlay and every callee of the kinds' hooks; no callback stubs; `stubs` only for the platform (none expected) | fixed |
| F-U2 | test `port_tests/tests/game_update_loop.rs` | per case: builds the array with kinds drawn from the `TestKind` list, loads their overlays, writes the original's memory; builds the case-loaded `World` (W6) with `Kinds` from W4 over `BT_ROM`; runs both; compares the written-back states | fixed |
| F-U3 | the `TestKind` list | starts with wave 5 K0's two kinds (the slab door and the slab switch) and the core's kinds `manager.toml` already places (the blob shadow); grows by family as their groups are ported: a kind joins when its hooks reach no stand-in (W3's report) and every state they touch has a reader | preferred |
| F-U4 | the readiness line | the test prints the number of listed kinds against the registry's count (W4), the measure of the composition's coverage | preferred |

## 6. The cut

`port_tests/src/game_update_loop.rs` (T-U1, case building),
`tests/game_update_loop.rs`, the spec. It uses W6's `case_world.rs`.
Placement [fixed by Q-6-11]: a unit of 6-W, after W4 (the registry), W6
(the case-loaded `World`) and 6-1's ported getters; the `TestKind` list
grows in later units (each family's last unit adds its kinds, or a 6-W
follow-up does: Q-6W-10).

## 7. Idioms

None in port code; the test reuses the manager test's array building
(moved to the shared module of Q-6W-14).

## 8. Names

| Id | Word | Meaning | |
|---|---|---|---|
| N-U1 | the second update-loop test | this test (stage F's name: "the second call-order test") | fixed |
| N-U2 | test kind | a kind the case may draw (F-U3) | preferred |

## 9. For the specification and the adapter

- **The case:** zero to six actors as in stage F (room for twelve), each
  of a kind drawn from the `TestKind` list, with its descriptor's real
  getter at +0x10 and its blocks drawn as its own adapter draws them;
  `Session` and `GameCore` drawn as 6-1's adapters draw them (game modes,
  special sequence, multiplayer, replay flags, player count: the values
  the hooks branch on, 6-0 §6.3 point 3).
- **Overlays:** each drawn kind's overlay loaded at its link address. If
  two drawn kinds' overlays overlap in the build's address space, the
  case draws its kinds from overlays that do not; whether the runner can
  hold several overlays at once is checked first (I4/I20), and a missing
  feature is reported.
- **The ROM:** the port's `Kinds` need `KindData` from `BT_ROM` (W2,
  W4); without `BT_ROM` the test is skipped, as the ROM tests are.
- **Traps:** `float_to_int` as `manager.toml`; a drawn kind's own traps
  from its spec.
- **Comparison:** every written-back state; a mismatch names the state
  and the actor.

## 10. Considered and rejected

- **Callback stubs for the hooks' service calls** (stage F's form): the
  concrete `World` cannot stub, and the stubs would hide exactly the
  composition this test exists for.
- **All kinds at once from the start:** most kinds' hooks reach states
  no reader covers yet; the list grows instead (F-U3).
- **Waiting for B-5's recordings:** they will give real frames (a better
  case), but the test is useful before (Q-6W-10 (c)).

## 11. Open questions

- **Q-6W-10 (the case).** Options: (a) all callees real, kinds from a
  growing list (this plan); (b) stage F's form with stubbed services
  (impossible over the concrete `World`); (c) cases from B-5's per-frame
  recordings (real frames; waits for B-5). Also: who grows the list:
  each family's last port unit, or one 6-W follow-up after wave 5.
  Recommendation: (a) now, (c) as a second case source when B-5 exists;
  the list grows with each family's last unit. Meanwhile: (a), with K0's
  two kinds and the shadow.
  **Answered (2026-12-19):** (a) now, (c) as a second source when B-5 exists; each family's last unit grows the list.

## 12. Checks

- [x] 6-0 §6.3, Q-6-11, STAGE_F_RECORD §3 (I19, the second call-order
      test), 5-0 §3.9 point 4, `manager.toml`'s update entry and the
      manager test's case building read.
- [x] Contract with stop points and wraps (as the manager's entry).
- [–] Declarations: port_tests' types, not compiled here.
- Not checked: the runner's ability to hold several overlays at once;
  VERIFICATION §4 not read to that point.
