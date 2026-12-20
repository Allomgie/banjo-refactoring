## Findings: bt_game_content::interactables::{bubble_elevator, cannon, onion_platform} (wave 5, unit 5a-4 U3)

The bubble elevator and the two Cloud Cuckooland kinds of group 5a-4 U3: 27 original functions in three kinds.

| TU | Rust | Functions | Compared | Cases | Traps | Mismatches |
|---|---|---|---|---|---|---|
| `overlays/ch/bubbleelevator.c` | `interactables::bubble_elevator` | 7 (6 specified entries + 2 focused `update` entries; the descriptor getter by unit test) | 8 entry lines | 4800 | 0 | 0 |
| `overlays/ch/fantasy/cannon.c` | `interactables::cannon` | 14 (12 specified entries; the 2 descriptor getters by unit test) | 12 | 7200 | 0 | 0 |
| `overlays/ch/fantasy/onion.c` | `interactables::onion_platform` | 6 (5 specified entries; the descriptor getter by unit test) | 5 | 3000 | 0 | 0 |

### The port

- Files: `crates/bt-game-content/src/interactables/{bubble_elevator,cannon,onion_platform}.rs`; `interactables.rs` got the three `pub mod` lines, the
  three `*Bounds` in the union `InteractablesWorld` and the three `*_kinds()` in `interactable_kinds` (local hunk).
- Kind pattern (K0a): `BubbleElevatorState`, `CannonState` + `CannonView` (data block 0), `OnionState` are `KindState`s made by `local_mut`; each
  `KindEntry` carries a real `KindDataRef` (D-W5-42): bubble overlay 600 offset 0xC58 (id 0x412); cannon overlay 606 offsets 0xD30 (id 0x47D) and 0xD78
  (the pad, id 0x47E); onion overlay 607 offset 0x754 (id 0x47F). The offsets are the descriptor address minus 0x80800000.
- Services (rule 19): one narrow trait per kind (`BubbleElevatorServices`, `CannonServices`, `OnionPlatformServices`), one method per callee that leaves the
  content, `*Bounds` bundles with blanket impls (the bubble's and the onion's also name `ContentWorld`). PC-5a4-2 (shared services) is superseded by rule 19.
- ROM content as typed data on the content state, left unloaded (default), read through `world.content()`: `BubbleElevatorData { warp: [BubbleWarp; 2] }`
  (`interactables.bubble_elevator`) and `OnionPlatformData { shadow_rotation: Vec3 }` (`interactables.onion_platform`); two fields added to `Interactables` in
  `state.rs` (a hunk outside the three modules, as pickup_kinds did for its data). The adapters fill them from the specifications' `[[rom]]` words.
  The cannon has no table value in code: its smoke script and the bubble's loop-sound table are places (symbols) the adapters pass.
- Audit of the services methods against rule 19 (the port item's bound, the state the original needs):
  - `send_to_actor_id`: kit `send_to_actor_id`, bound `ActorWorld`: **direct call**, `func_80101180` runs for real (allowed with its callees). Coverage gap:
    the case's actor list is empty, so the send reaches nobody (survivors bub-0002 `CANARY_ID`, bub-n2 the argument); the kit function has its own oracle.
  - `set_prop_flag`, `clear_prop_flag` (`func_8010A63C`, `func_8010A624`): kit, bound `ActorWorld`: **direct calls**; the cannon adapter builds the found
    actor, its marker and its prop (spec layouts `BlockerActor`, `BlockerMarker`, `BlockerProp`) and compares the prop's flags.
  - `reset_activity_radius` (`_subaddieDll_entrypoint_4`): kit `reset_activity_radius<W: ActorWorld>`; **stays a service** (D-W5-52): with `everywhere == false` it reads
    the kind's descriptor through the actor's kind pointer, which a narrow case cannot hold. Coverage gap: that read; the kit's own unit covers it.
  - `fetch_data_block` (`func_80100094`): port item `block::<W: ActorWorld, T>(world, actor, slot)`; **stays a service** (D-W5-52): the original goes through the handle table
    (`func_8001B798`), state the narrow case cannot hold. Coverage gap: the handle lookup; the kit's own unit covers it.
  - `player_start_position`: signature `fn player_start_position(&mut self, actor: ActorIndex, player: PlayerSlot) -> Vec3`; stays (it is `player_position`, a `PlayerWorld` callee,
    written into the actor's start field by the original).
  - `place_on_path`: signature `fn place_on_path(&mut self, actor: ActorIndex, path: PathId, t: f32) -> Vec3`; stays (it is `path_position`, a paths callee, written into the actor's position).
- Q-5a4-9 (NaN of the cannon camera's blend, a ratio of squared distances): kept as the original has it; the spec keeps the aim point away from the cannon.

### Rule 18: world forwarding

`python3 tools/gen_world_forwarding.py` was run after the last body edit (`--check` is clean). Changed: `crates/bt-game/src/world/forward/mod.rs` (three bounds
in the list) and `forward/content_interactables.rs` (the stand-ins of the three services traits). No explicit `not_ported!` stand-in is left (the warp table is content data now). No override rows, no forward config edit, no load row.

For W2b (`<Module>Data` types with decomp symbols):
- bubble (`BubbleElevatorData`): `D_80800C20_chbubbleelevator` (2 rows of 0x18 bytes: shot node, ride-on shot node, entrance at +4, map at +8, rise at +0xC, pitch from/to at +0x10/+0x14;
  `BubbleWarp`), `D_80800C50_chbubbleelevator` (the loop-sound table, 2 words, passed by symbol to `_subaddieaudioloop_entrypoint_4`), `D_80800C58_chbubbleelevator` (the descriptor).
- cannon: `D_80800CF8_chfantasycannon` (the smoke's script), `D_80800D30_chfantasycannon` (cannon descriptor), `D_80800D78_chfantasycannon` (pad descriptor).
- onion (`OnionPlatformData`): `D_80800748_chfantasyonion` (the shadow's rotation, three f32; the adapter fills the field from the ROM words and passes the symbol's address), `D_80800754_chfantasyonion` (descriptor).

### Integration notes

- `MODULES` entries: `content_interactables_bubble_elevator`, `content_interactables_cannon`, `content_interactables_onion_platform` (one `SPEC` each).
- No shared types: `BubbleWarp`, the state types and `CannonView` are local to `bt_game_content`; no `integration/types.toml` fragment (`types_classify --check` clean).
- Test code: `port_tests/src/content_interactables_{bubble_elevator,cannon,onion_platform}.rs`, `port_tests/tests/` likewise, specs in
  `verification/specs/bt_game_content/interactables/{bubble_elevator,cannon,onion_platform}.toml`.

### Findings

- **[E]** The state numbers, ids and thresholds are named private constants; the original's float-to-int conversions go through the shared helpers.
- **[B-10]** `onion_platform::first_update` (fmod of a path position), `bubble_elevator::enter_state` and `draw`, `cannon::first_update` and `find_free_view`
  carry a `b10` explanation in the spec: a product or difference of coordinates just above the smallest normal float is subnormal; the console flushes or traps, the
  host keeps it. No placement has such coordinates.
- **[E]** The cannon's `fire` lifts the player while the animation time is at most 0.3 (`LIFT_UNTIL`); the oracle's `populate` draws the animation time at the
  limits (0.3, 0.5) to cover both boundaries.
- Process: the oracle runs found spec and adapter slips only (allow lists of nested callees, `LeftAllowedCode`, a stub argument that is the actor's own field, a service
  that has to write into the actor); one port change came out of it (`place_on_path`, `player_start_position`).

### Verification

- Oracle: 24 runs (w4-o0001 to w4-o0024: onion 7 + 1 re-run for the content data, cannon 7 + 2, bubble_elevator 4 + 3); the last run of each kind PASSED, 0 mismatches, 0 traps.
  The test files add a hooks-in-their-slots unit test per kind (ids, overlay, offsets, the hook in each slot).
- Mutation: tickets w4-0001 (108 bubble), w4-0002 (186 cannon and onion), w4-0003 (300, before the audit), final round w4-0004 (304 mutants on every body, constant, comparison and
  sign of the three files, the direct calls and the data reads): 286 caught, 1 caught-panic (oni-0001, the kind's data offset, by the hooks unit test), 6 expected-equivalent, 5 survived,
  6 build-error, 0 not-applied. "source hash of the result = source hash of the final tree: yes".
  - Survivors: can-0101 (`reach > 0.0` to `>=`): unreachable, it differs only for `reach == 0.0` exactly. can-0117 (`if step < 0` to `<=`): equivalent, `step` is incremented from 0 just before.
    oni-0009 (`YAW_DEAD_ZONE` 0.01 to 0.02): **gap**, visible only for a yaw within 0.02 degrees of the target; the oracle cannot steer the rotation that close; the damping is the kit's
    `Actor::turn_yaw_damped`. bub-0002 (`CANARY_ID`) and bub-n2 (the message argument): **gap**, the case's actor list is empty (see the audit).
  - The 6 build-errors are `+` turned into `-` in trait bounds (bub-0039/0040, can-0042/0043, oni-0023/0024); their compiling copies swap the terms of the bound (`*-r1`, `*-r2`, expected-equivalent).
  - Mutants of the earlier tickets whose lines the clippy/fmt fixes or the audit changed (bub-0102, can-0092, can-0104, can-0115, can-0116, bub-0039/0040/r1/r2, can-0081/0083, oni-0023/0024/r1/r2/0059) had their `old` text
    adapted; their mutations are unchanged. Two focused `update` entries (a player near the bubble, the shot timer around 1) were added to the bubble spec for bub-0023 and bub-0051.
- Gate: see the coordinator's message (run after this report).
