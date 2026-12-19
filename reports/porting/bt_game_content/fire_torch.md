## Findings: bt_game_content::interactables::fire_torch (from overlays/ch/fire/gen.c; wave 5, unit 5a-4 U2)

The fire torches of group 5a-4: 34 original functions: 18 descriptor getters (three families of six kinds: the torch, its map light and its
mesh glow) and the 16 hooks and helpers behind them, and `LightServices::nearest_light` (decision M7).

| TU | Rust | Functions | Compared | Cases | Traps | Mismatches |
|---|---|---|---|---|---|---|
| `overlays/ch/fire/gen.c` | `fire_torch` | 34 (16 specified entries; 18 getters by unit test) | 16 | 9600 | 0 | 0 |

### The port

- File: `crates/bt-game-content/src/interactables/fire_torch.rs` (one file, under the mapped module `bt_game::interactables::fire_torch`;
  `interactables.rs` got `pub mod fire_torch;` only).
- Kind pattern (K0a): `TorchState` (words 0, 3, 5, 6, 7 of the local block) and `GlowState` (words 0 to 2, 3, 6; used by the light and the glow)
  are `KindState`s in `Actor::local`, made by `local_mut` from the zeroed block. `torch_info`, `light_info`, `glow_info` set only the hooks of the
  overlay (`update`, `first_update`, `on_message` / `on_remove`); the ROM's descriptor words (ids, flags, generic hooks) fill the rest through
  `ActorInfo::with_data`. `fire_torch_kinds()` returns the 18 `(ActorId, KindEntry)` pairs.
- Services: a narrow `FireTorchServices` (one method per original callee the oracle stubs, distinct method names so that no bound is ambiguous) next
  to the existing `LightServices`; `FireTorchBounds = ActorWorld + LightServices + FireTorchServices` with a blanket impl. The wide traits
  (`ProgressWorld`, `CameraWorld`, ...) are not in the bound: each would need a `..._but_...` stub macro in shared adapter files outside this
  unit's file list (note 12).
- Field views of PS-1 only (kind value, kind state, kind index, placement value, the two latches, `drawn_this_frame`); float-to-int through
  `truncate_to_i32`, with the original's order of stores before a conversion.
- M7: `LightServices::nearest_light(&Vec3) -> Option<LightId>` (`func_800C9128`, 0 is `None`); stubs in `lights_tests.rs` and
  `port_tests/src/subsystems_effects_lights.rs` (`unreachable!`).

### Integration notes (for the coordinator)

- `interactable_kinds` / `InteractablesWorld` in `interactables.rs` are untouched (K0b edits the file too): the integration must connect
  `fire_torch::fire_torch_kinds::<W>()` to the family's list.
- The kind entries use `OverlayRef(404)` (chfiregen, "Overlay 404" in the decomp's overlays.us.toml) and the descriptor's data offset
  = vaddr - 0x80800000 (torches 0x15B4 + 0x48 n, lights 0x17BC, glows 0x196C). This is this unit's convention; K0b may have another.
- `MODULES` entry for the adapter: `content_interactables_fire_torch` (one `SPEC`). Fragments: `integration/types.toml` (`TorchState`, `GlowState`,
  `origin = []`), `lib_rs.txt`, `deviations.md` (one section-1 row).
- Test code: `port_tests/src/content_interactables_fire_torch.rs`, `port_tests/tests/content_interactables_fire_torch.rs`,
  `verification/specs/bt_game_content/interactables/fire_torch.toml`.

### Findings

- **[Q, open]** The placement walk of C14[D] (is a glow with id 0x2A7, 0x2A8, 0x2A9 or 0x2AC ever placed) could not be run: no walk tool was found
  (`claude-workspace/wave5/coord/post/` only holds the map_setup scripts). The port takes variant (a): `glow_controller` panics with "fire torch glow: no mesh group
  for this id"; the DEVIATIONS row (glitch candidate) is in `integration/deviations.md`. The specification keeps the glow ids to 0x2AA and 0x2AB.
- **[E]** The torch's roll (`rotation.z` against the level, guarded by `(s32) target_pitch != -1`) is dead code in the original (the torch stores -1.0 there);
  kept as it is and covered by the oracle (a random `target_pitch`).
- **[E]** Light and torch constants are named private constants; the state numbers are the original's.
- **[B-10]** `light_update` has `b10` switched off (a colour word just above the smallest normal float makes a product subnormal; the console flushes
  it, the port stops at the subnormal conversion); unreachable (colours are whole numbers 0 to 255).
- Process: the oracle runs 1 and 2 found spec and adapter slips only (allow list of the shot, a null argument that the original passes as a scalar,
  an id range, the B-10 case); no port bug. Run 3 (an overflow in the test) and run 4 (subnormal neighbours of a 0.0 limit) failed on my own test code, not on the port.

### Verification

- Oracle: 8 runs (w4-o0001 to w4-o0008; the 1st, 3rd, 4th and 7th did not pass: spec/adapter slips, two slips of my test file and a compile error in it), last PASSED, 16 entry lines, 9600 cases, 0 mismatches.
  The test file adds the thresholds of the random draws (the limits 0.005, 0.03, 0.08 and 0.25, the flare's 4.0 and its duration of 1e7) and a unit test
  of the 18 kinds (ids, overlay, offsets, the hook in each slot).
- Mutation: tickets w4-0001 (110), w4-0002 (113), w4-0003 (20), final round w4-0005 (w4-0004 ran the same 170 before a doc-link fix): 170 mutants on every body and constant of the module
  (comparisons, signs, literals, the id and offset tables, the hook slots), 150 caught, 19 caught-panic (the kinds unit test), 1 survived,
  0 build-error, 0 not-applied. "source hash of the result = source hash of the final tree: yes".
  - Survivor m057 (`if this.target_yaw < LOOP_PITCH_MIN` to `<=`): equivalent, both branches store the same value 0.6.
  - 63 generated mutants of rounds 1 and 2 were build errors (a comparison operator put into a generic list, `<=` in a turbofish, `||` in a let chain,
    a `-` in a trait bound); they are not in the final round. Those with a runtime meaning have a compiling copy appended (m215 to m232: the hook slots,
    the counter and flicker stores, the flag test, the family builders); the rest (signatures, bounds, `collect::<Vec<_>>`) have none.
- Gate: see the coordinator's message (run after this report).
