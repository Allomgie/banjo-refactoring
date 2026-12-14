# bt_game_core::actors::transformations::submarine::torpedo (wave 4d, t3/submarine_torpedo)

TU `src/overlays/ch/torpedo.c` (overlay `chtorpedo`), 9 functions, 0x838 bytes, all ported: the TU is "ported".
Module `crates/bt-game-core/src/actors/transformations/submarine/torpedo.rs` (+ `torpedo/tests.rs`).

## Functions

| Original | Address | Bytes | Rust |
|---|---|---|---|
| func_80800000_chtorpedo | 80800000 | 0xB8 | `spawn_trail` (F1) |
| func_808000B8_chtorpedo | 808000B8 | 0x128 | `spawn_blast_effects` (F2) |
| func_808001E0_chtorpedo | 808001E0 | 0x170 | `set_torpedo_phase` (F3) |
| func_80800350_chtorpedo | 80800350 | 0x44 | `face_velocity` (F4) |
| func_80800394_chtorpedo | 80800394 | 0x48 | `torpedo_on_remove` (F5) |
| func_808003DC_chtorpedo | 808003DC | 0x1BC | `torpedo_update` (F6) |
| chtorpedo_entrypoint_0 | 80800598 | 0x188 | `spawn_torpedo` (F7) |
| func_80800720_chtorpedo | 80800720 | 0x10C | `torpedo_on_message` (F8) |
| chtorpedo_entrypoint_1 | 8080082C | 0xC | `torpedo_entry` (F9) |

Not ported: the jump stubs `_chtorpedo_entrypoint_0/1` (800872e0/800872e8). The ROM data stays by symbol only
(`D_80800840`, `D_808008B4`, `D_808008F4`, `D_80800918`, `D_80800950`, the descriptor `D_8080095C`).

## Design

- Narrow service trait `TorpedoServices: ActorWorld` with one method per original callee (the block, the frame time,
  the particles, the shake, the light, the querier, the area hit, the players found and shot, the move steps, the
  sweeps, the homing's search and steering, the wall segment, the spawn, the phase start, the map), as the stinger's
  and the sonar ping's. `TorpedoBounds` is the blanket bound the descriptor needs.
- `TorpedoLife<W>` (T2, 0x34 bytes) is the data block 0: the shared `Homing` record, the last position, the age, the
  water's height, the quiet flag, the owner's hook (`Option<TorpedoOwnerHook<W>>`, the submarine's seam) and its
  argument. The velocity lives in the actor's local `Motion`; the phase is `TorpedoPhase` in the kind state.
- The collidable bit is the framework's `set_collidable`: the sweep sets it, afterwards it is cleared, the spawn
  clears it.
- The descriptor writes only the actor id and the three hooks the code names; the adapter checks each with
  `fn_addr_eq`.

## Deviations from the plan

- F1 to F4 are `pub` (the plan had them private): the oracle compares each directly, which reaches the quiet
  and the water branches of the blast and the explosion of the phase change that the update and the message hook
  cannot reach (the phase start is a stub that changes nothing).
- Collidable polarity: as in the sonar ping, `func_8010A590` sets the bit and `func_8010A570` clears it; the plan's
  C6/C7 had them the other way round. The oracle compares the marker's packed word.
- The quiet word is a `bool` in the port. Its domain in the oracle is 0 and 1 (the spawn writes 0, the message 1; no
  other writer): the original writes 1 on every 0x98 message, the port's flag cannot express a rewrite of 2.
- The spawn's callback is never NULL in the oracle (the submarine always passes its hook; the original stores any word).

## C lookups

Plan claims C1 to C9 were checked against `torpedo.c` and the assembly (the collidable polarity above; the K&R call
`func_80101FDC()` receives the actor and the phase in `a0`/`a1`, which the logged stub arguments confirm).

## Glitch candidates / narrowed domains

- The spawn finds no actor: the original writes through NULL (Q-4dT2-10). The port panics "torpedo: the spawn
  finds no actor"; the stub always hands an actor out.
- An actor without a marker: the original reads through NULL; the port panics ("torpedo: the actor has no marker").
- The phase start is a stub that changes nothing (stinger's precedent): the explosion is reached in the oracle by
  the phase change called directly (F3) and by the spawn of an actor that is in phase 3 already.
- The crossing test's result (-1 or a player) and the players found (three, or none) are fixed per spec entry; the
  update and the phase change are listed twice for that (the oracle's stubs cannot draw -1).
- B-10: the entries with vector helpers switch the B-10 specials off, as the stinger's.

## Helpers

None: the one adapter has `pub const SPEC`.

## Declarations

Types `TorpedoLife`, `TorpedoPhase`, `TorpedoLightColour` (fragment `types.toml`); the origins
`ActorLocal_Torpedo` and `TorpedoEvents` are the two typedefs of the block in the C.

## Deferred

None.

## Unit tests

57 tests in `torpedo/tests.rs`: the trail and the blast (water, quiet), the phase change in order, the players loop,
the facing, the removal hook, the update's order and windows (wall, marker, crossed player, 3 s, exploded removal,
age, last position, collidable during the sweep, motion stores around the move), the spawn (block contents, maps,
wall step, panic), every message and the descriptor's hooks (`fn_addr_eq`).

## Oracle and gate runs

- Oracle runs: 5 (1 and 2 spec parse errors on the callback input; 3 and 4 mismatches that were fixed: pointer
  kinds of the vector arguments, the muzzle/aim array references, traps, B-10, the quiet word's domain, the spawn
  block's owner layout and the behaviour/presentation words; 5 green: 12 entries, 0 mismatches, 16500 cases).
- `gate_full.sh 3 --no-stamp` after the last edit: GREEN in 699 s (951 of 951 tests passed; the first run of the day was red only for the order of the `pub mod` line in `port_tests/src/lib.rs`, fixed).

## Mutation check

193 mutants (`scripts/mutants.toml`: 160 of the port's source, 33 the adapter's argument routing and
descriptor checks). Round 1 in two tickets (w3-0001: 97, w3-0002: 96): 185 caught by the oracle, 5 caught by unit tests,
3 survived: t091 and t092 (the motion's stores around the move: the test world's mover now checks the stored motion
and changes it; a unit test kills both) and t174 (the adapter forwards the script scale; all five port call sites pass
1.0 and the port mutants that change the scale are caught, so the adapter's forwarded value is the literal every
caller passes: equivalent). Final round: `--only t091,t092,t174`.
