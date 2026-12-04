# Findings report: `bt_game_core::subsystems::combat::freeze::block` (wave 4d, unit `l9/freeze_block`)

Port of the ice block of `overlays/ch/freezy.c` (actor 0x363, the freeze's fallback) and of the entry that freezes an
actor: 10 functions ported here (1700 bytes) plus `func_8080003C_chfreezy` as an alias of K-freeze's
`restore_target_classes`; with the three 8-byte jump stubs left out, all 11 functions of the TU are on main. Plan:
`plans/4d/l9/freeze_block.md`. Files: `crates/bt-game-core/src/subsystems/combat/freeze/block.rs` (the kind, the hooks,
the encasing, the placement, the sparkle, the trait `BlockIceEnv`; 3 unit tests; one more in `freeze.rs` for the descriptor) and `freeze.rs` (`freeze`, the
`BehaviourFlags` view `resists_freeze`, the alias). Specifications:
`verification/specs/bt_game_core/subsystems/combat_freeze_ice_block.toml` (9 entries) and
`combat_freeze_ice_block_descriptor.toml`. Adapter and test: `port_tests/src/subsystems_combat_freeze_ice_block.rs`,
`port_tests/tests/subsystems_combat_freeze_ice_block.rs`.

## Functions (10 oracle entries for 10 originals and one alias)

| Original | Rust item | Cases | Traps | Mismatches |
|---|---|---|---|---|
| `chfreezy_entrypoint_0` + `D_80800700_chfreezy` | `block_entry`, `block_info` (the descriptor spec) | 20 | 0 | 0 |
| `func_8080000C_chfreezy` | `block_first_update` | 400 | 0 | 0 |
| `func_8080003C_chfreezy` | alias of `restore_target_classes` (K-freeze's; run by the message hook's entry) | (via F5) | – | – |
| `func_80800080_chfreezy` | `block_update` | 400 | 0 | 0 |
| `func_80800190_chfreezy` | `block_on_message` | 400 | 0 | 0 |
| `chfreezy_entrypoint_1` | `freeze` (in `freeze.rs`) | 400 | 0 | 0 |
| `chfreezy_entrypoint_2` | `encase` (the deferred hook) | 400 | 0 | 0 |
| `func_8080044C_chfreezy` | `place_on_frozen` | 400 | 0 | 0 |
| `func_808004B8_chfreezy` | `fit_to_frozen` | 400 | 0 | 0 |
| `func_80800538_chfreezy` | `sparkle` | 400 | 0 | 0 |
| `func_808006C0_chfreezy` | `release_and_remove` | 400 | 0 | 0 |

Every item carries its `#[doc(alias)]`. What runs for real on both sides: the actor link, `actor_of_marker`, the marker's
bit functions, the freeze's service functions (`su/freezy.c`), the mark for deletion, the frame's time step, the vector,
angle and trigonometric functions; what is a stub: the random draws, the sounds, particles, flash, messages, egg test,
hit table's match and dispatch, deflect, twinkle, view position, model centre, marker radius, the two spawns of an ice
and the deferred push (logged as the original's `_chbaddiesetup_entrypoint_5`, with the address of the jump stub
`_chfreezy_entrypoint_2`).

## Deviations from the plan

| Plan id | What was done instead | Why | Evidence |
|---|---|---|---|
| §4 `FreezeEnv: ... + CombatWorld + EffectsWorld + ...` | `freeze` and the block's items are generic over a new narrow trait `BlockIceEnv: FreezeEnv + DeferredWorld` with 8 methods (`spawn_chunk_ice`, `spawn_block_actor`, `frame_delta`, `frozen_model_centre`, `marker_radius`, `deflect_around`, `view_position`, `spawn_twinkle`). | Rule 12 (a narrow trait). The chunk ice's spawn is a method, not a call of the free function, so that the oracle can stub `_chnewfreezy_entrypoint_0` as the plan's §9 says. Six methods have the names of `ChunkIceEnv`'s: a world that has both answers them in one place and calls them by their trait. | compile, oracle |
| §5 F1 `block_entry -> KindEntry<W>` | `block_entry` returns `ActorInfo<W>`, like `chunks_entry`. | The registry type of K2 is not on main; `chunks_entry` is the precedent. | `block.rs` |
| §5 F6 `freeze<W: FreezeEnv>` | `freeze<W: BlockIceEnv>`. | It pushes `encase`, a hook of the world's type, which needs the block's services. | `freeze.rs` |
| N22 `FINISH` | The message 5 keeps the one name `TARGET_DETONATE` of the catalogue (the detonator's); `FINISH` is gone, `finish_toucher` sends `TARGET_DETONATE`. `STAND_DOWN` (3) and `STAND_TO` (4) moved to `messages.rs`; the value test has all three. | Value 5 is one message with two readings; one name. | `messages.rs` |
| §8 N19, N21 | The views `BehaviourFlags::resists_freeze`/`set_resists_freeze` (bit 24) in `freeze.rs`, `ActorIds::sparkle_countdown`/`set_sparkle_countdown` (bits 8..0) in `block.rs`. | Named bit views of the owner's words. | unit tests |
| §9 spec: `func_80100094` as the handle table | The stub of `func_80100094` hands out the link's block (K-freeze's way). | One block, placed by the test. | spec |

## C lookups

| Function | Kind | What the C showed |
|---|---|---|
| `ch/freezy.c` `func_808006C0_chfreezy` | register the call leaves unset \[D\] | Calls `_sufreezy_entrypoint_2` without an argument; the assembly keeps `a0` (the actor) through the call, as K-freeze found. The result is not returned (declared `s32`). |
| `ch/freezy.c` `chfreezy_entrypoint_1` | hook address | The push passes `_chfreezy_entrypoint_2`, the 8-byte jump stub in the main code (0x80085F88), not the overlay function: the adapter logs the stub's address. |
| `ch/freezy.c` `func_80800538_chfreezy` | loop | The loop adds a draw to both angles (pitch and yaw), unlike `ch/newfreezy.c`'s sparkle that jitters only the yaw twice. |

## Glitch candidates and narrowed domains

- **G8** (`place_on_frozen`, `fit_to_frozen`): the kind test passes for the chunk ice too (both descriptors give the kind);
  reproduced, the oracle draws the kind in three quarters of the cases.
- **G9** (`encase`): the saved target classes keep four bits; reproduced.
- **G6, G7**: K-freeze's rows (`restore_target_classes`, `pass_hit_to_frozen`, `finish_toucher`); the cases have a frozen
  actor and a toucher.
- **G14** (`encase`): an actor without a marker queues the word 0; the port panics "freeze: the encasing names no actor";
  the oracle's cases name a marker.

## Mutation check

Job w6-0001 (111 mutants over `block.rs` and `freeze.rs`, target `subsystems_combat_freeze_ice_block`): 106 caught, 5 survived.

- w6-0006 (the block's actor id) and w6-0010 (the descriptor's marker kind): real gaps, because the descriptor spec only compares a stubbed run. Closed by the unit test `the_block_kind_names_its_actor_and_marker_kind` in `freeze.rs`, which pins the actor id 0x363, the marker kind 0x2F6 and the hooks.
- w6-0019, w6-0053, w6-0060: equivalent mutants (the changed expression yields the same value on every reachable input, or only changes a value that is rewritten before it is read).

Second round: `--only w6-0006,w6-0010,w6-0019,w6-0053,w6-0060` after the last edit (result recorded in the final message).

## Declarations

Added beyond the plan: the trait `BlockIceEnv`, the two bit views, `STAND_DOWN` and `STAND_TO` in the catalogue.
Nothing found missing on main.

## Deferred entries closed

None.

## Names across groups

`BlockIceEnv`, `ICE_BLOCK`, `ICE_MARKER_KIND`, `SPARKLE_SPRITE`; no new catalogue type (no `types.toml` fragment).

## Helpers

None: `subsystems_combat_freeze_ice_block` exposes `SPEC`, `SPEC_DESCRIPTOR`, `SPECS` and `candidate`; the test
installs the trigonometric tables itself (`port_tests::trig::install_tables`), because the shared `run_oracle` does not.

## Files and fragments

- Port: `subsystems/combat/freeze/block.rs`, `freeze.rs`, `actors/framework/messages.rs`, `subsystems/combat.rs` (a doc line).
- Specs: the two TOML files above.
- Runner: the adapter and the test above, `pub mod subsystems_combat_freeze_ice_block;` in `lib.rs` and
  `integration/lib_rs.txt`.
- Fragments (`workers/w6/integration/`): `mapping.toml` (`ch/freezy.c`, `ported`), `deviations.md` (three rows),
  `lib_rs.txt`.

## Runs

Oracle runs of `subsystems_combat_freeze_ice_block`: 5 (w6-o0001 to w6-o0005; o0003 did not compile). Mismatches found and
fixed (all in the test setup): allow list too short (`glhittableDll_entrypoint_2`, `func_800F13F0`, `func_800F1574`,
`func_800F0E00`, the trigonometric helpers), the trigonometric tables not installed, the jump stub's address for the push
(o0001); the `link` field missing in the actor layout (`mark_for_deletion` followed a random pointer) (o0002); the vector's
other actors without markers for the link's search (o0004). No finding in the port. Gate runs: see the final message.
