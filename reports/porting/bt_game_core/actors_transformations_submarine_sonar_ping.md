## Findings: bt_game_core::actors::transformations::submarine::sonar_ping, plan t3/submarine_sonar_ping (wave 4d, TU `overlays/ch/ping.c`)

### Functions

All four functions of the TU (1024 bytes, 0x400); the TU becomes `ported`. The 8-byte jump stubs `_chping_entrypoint_0` and `_chping_entrypoint_1` are not part of it.

| Original | Address | Bytes | Rust |
|---|---|---|---|
| `func_80800000_chping` | 80800000 | 0x1B8 | `ping_draw` |
| `func_808001B8_chping` | 808001B8 | 0x1CC | `ping_update` |
| `chping_entrypoint_0` | 80800384 | 0x64 | `spawn_sonar_ping` |
| `chping_entrypoint_1` | 808003E8 | 0xC | `sonar_ping_entry` (also aliased `D_80800410_chping`) |

Every function carries `#[doc(alias)]`.

### Design

One file, `actors/transformations/submarine/sonar_ping.rs` (`submarine.rs` already holds `pub mod sonar_ping;`): `PingLife` (T1, block 0: owner slot word and age, with `read`/`write` over the block's big-endian bytes), the narrow service trait `PingServices`, the bound `PingBounds` (T4: `ActorWorld + PingServices`, blanket impl) and the four functions.

- `PingServices` has one method per call of the original outside the framework: the block (`func_80100094`, logged; its stores are `store_ping_life`), the frame time (`func_800D8FF8`), the player's position (`func_800F5A00`) and pane (`func_800A940C`), the lens shake (`func_800C4B90`), the collision query (`func_800CB840`, `func_800CB870`), the area hit (`func_80109CC4`), the deletion (`func_800FFA88`), the spawn (`func_80108474`), the marker's model (`func_801039E4`), the view's rotation (`func_800E3A58`) and the three draw calls (`func_800DF410`, `func_800DF830`, `func_800DE448`).
- The collidable bit is the framework's `set_collidable` and runs for real in the oracle (with `func_8010A5B0` and `func_8010A610` below it).
- `ping_draw` asks the block, then the marker's model, then the view's rotation, and draws up to three rings (ring `i` at age − 0.4 i, drawn while 0 ≤ t ≤ 3): scale from the ring's own time, alpha 10 + b + b·sin, with b fading 40 to 0 over the age, render mode 2.
- `ping_update` moves to the owner's position + 60 on y, wobbles the owner's pane (left/right sine in counter-phase times a strength fading 3 to 0.01), sends the area hit while age < 3 (radius 14 to 840, querier mode 5, the marker collidable for the hit only), adds the frame time, stores the block and, with the age past 4.2, marks the actor for deletion.
- `spawn_sonar_ping` spawns at the owner's position, stores owner and age 0 and clears the collidable bit; the result is the marker. `sonar_ping_entry` holds the actor id and the update and draw hooks; the rest of the descriptor is the content's.

### Deviations from the plan

- **C2 and C3, the collidable bit's polarity.** The plan has the update call `set_collidable(false)` before the area hit and `set_collidable(true)` after it, and the spawn `set_collidable(true)`. The original's `func_8010A590` sets the bit and `func_8010A570` clears it (their shared body `func_8010A5B0` is called with 1 and 0), and the C calls `func_8010A590` before the hit, `func_8010A570` after it and in the spawn. The port follows the original: the bit is set for the hit, clear after it and clear after the spawn. Evidence: the assembly of the three functions and oracle runs 3 to 5 (the marker's packed word differed in the spawn and the update until this was changed).
- **T4, `PingBounds`.** The plan lists `ActorWorld + PlayerWorld + CollisionWorld + EngineWorld + ModelRenderWorld`. The port uses the narrow trait `PingServices` instead, as the other T3 kinds do (the glow, the stinger): each method is one call of the original, so the oracle's world stubs them one by one and the unit tests need a tiny world. The root implements `PingServices` over `PlayerWorld`, `CollisionWorld`, `EngineWorld`, `ModelRenderWorld`, the camera and the actor world.
- **C4, the descriptor.** The plan's row lists the alternative update `func_80105834`, the handlers `func_80108ED0` and the spawn hook `func_80107C2C` beside the two hooks. The port writes only the actor id and the update and draw hooks (§1 of the plan: "with the update and a draw hook"); the other words are the framework's and the content's (as for the sibling kinds). The marker kind and the sizes are initialised data and are not written.

### C lookups

`ping.c` once, whole (132 lines; the plan marks the draw partly unverifiable): it confirmed the order of the draw's asks (block, model, view's rotation), that the draw reads the age only from the block, and that the update reads the age once and stores it after the area hit. The assembly of `func_8010A570`, `func_8010A590` and `func_8010A5B0` (the deviation above).

### Glitch candidates / narrowed domains

- "sonar ping: the spawn finds no actor": the original stores through NULL where the spawn makes no actor (Q-4dT2-10); the port panics.
- The actor's marker is never NULL (the original reads and calls through it); the port panics with "sonar ping: the actor has no marker". The oracle's cases hold a marker.
- The owner's slot word is 0 to 3 in the cases (a slot word is read only by the stubs).
- Age: −0.5 to 5 with the ring windows, the hit's end and the removal limit and their float neighbours as specials. No B-10 value is switched off; the sine runs for real on both sides.

### Helpers

None: the adapter `actors_transformations_submarine_sonar_ping` has `SPEC` and `candidate` (its `pub mod` line is in `lib_rs.txt`).

### Declarations

Public: `PING_ACTOR` (N1), `PingLife` (T1), `PingServices`, `PingBounds`, `ping_draw`, `ping_update`, `spawn_sonar_ping`, `sonar_ping_entry`. Private: the constants and `marker_of`.

Root edits: none (`component.rs` calls `spawn_sonar_ping` on its own trait; binding it to `spawn_sonar_ping` is the root's concern when the concrete world implements `PingServices`).

### Deferred

Nothing.

### Unit tests

13 tests in `sonar_ping/tests.rs` (a logging test world): the block's layout, the follow (60 above), the update's order of asks, the wobble's counter-phase pair, the hit window (age < 3) and radius, the removal past 4.2 only, the rings (count by age), the draw's order and the ring scale, the spawn (owner, age, bit) and its panic, and the descriptor's hooks (`fn_addr_eq`) and actor id. The collidable bit during the hit is only visible to the unit tests (the oracle's area-hit stub does not read the marker): they catch two mutants.

### Oracle and gate runs

Oracle: 6 runs (`w3-o0001` to `w3-o0006`); the last passed with 0 mismatches over 9020 cases (3000 per function and 20 for the descriptor). The earlier runs found: the stub syntax, the sine's holder `func_8001395C` (`func_80013970` is a label inside it), the callees `func_800F13C4`, `func_8010A5B0` and `func_8010A610` under `allow`, and the collidable polarity above; none a divergence of the port's arithmetic.

Gate: `gate_full.sh 3 --no-stamp`, one full run after the last source edit (result in the final message).

### Mutation check

Job file `w3/scripts/mutants.toml` (outside the repository); 96 mutants, `p001` to `p096`, frozen from round 1: constants, the block's byte order and offsets, the rings' windows and formulas, the alpha, the follow, the wobble, the hit's window, radius, bit and querier, the age and the removal, the spawn, the descriptor's hooks and the adapter's stub argument routing.

- Round 1 (`w3-0001`, all 96): 92 caught, 2 caught by a unit test only (`p062`, `p063`: the bit around the hit), 2 survivors: `p001` (the actor id constant; closed by a unit test and an adapter assertion on the literal 0x169) and `p042` (equivalent).
- `p042` (`.abs()` on the alpha's word) is marked `expect = "equivalent"`: the alpha is 10 + fade + fade·pulse with fade between 0 and 40 and the pulse a sine, so the word is never negative and `abs` is the identity.
- Last round: `p001` and `p042` rerun after the last edit (see the final message).
