## Findings: bt_game_content::interactables::{superstash, move_pads, split_up_pads, swappy} (wave 5, units 5a-2 U4 and U6)

The Superstash safe with its numbered switches (U4) and the three pad kinds of U6: 35 original functions in five TUs.

| TU | Rust | Functions | Compared | Cases | Traps | Mismatches |
|---|---|---|---|---|---|---|
| `overlays/ch/fantasy/safe.c` | `interactables::superstash` | 5 (3 specified entries; the 2 descriptor getters by unit test) | 3 entry lines | 9000 | 0 | 0 |
| `overlays/ch/fantasy/safeswitch.c` | `interactables::superstash` | 4 (3 specified entries; the getter by unit test) | 3 | 9000 | 0 | 0 |
| `overlays/ch/shockjump.c` | `interactables::move_pads` | 7 (5 entries; the 2 getters by unit test) | 5 | 2000 | 0 | 0 |
| `overlays/ch/podiumbankaz.c` | `interactables::split_up_pads` | 11 (9 entries; the 2 getters by unit test) | 9 | 3600 | 0 | 0 |
| `overlays/ch/swappy.c` | `interactables::swappy` | 8 (7 entries; the getter by unit test) | 7 | 56000 | 0 | 0 |

### The port

- Files: `crates/bt-game-content/src/interactables/{superstash,move_pads,split_up_pads,swappy}.rs`; `interactables.rs` got the `pub mod` lines, the four `*Bounds` in the union list and the `*_kinds()` in `interactable_kinds`.
- Kind pattern: `ActorInfo` hooks with `..ActorInfo::default()`, typed local state by `local`/`local_mut` (`Safe`, `SafeSwitch`, ...); every `KindEntry` has a real `KindDataRef`: safe 0x417 overlay 603 @0xAA0, blocker 0x50D overlay 603 @0xAE8, switch 0x418 overlay 628 @0x288 (the others as in their files). Each module has a unit test `the_kinds_have_their_hooks_in_their_slots`.
- Services (rule 19): one narrow trait per module (`SuperstashServices`, `MovePadsServices`, `SplitUpPadsServices`, `SwappyServices`), one method per callee that leaves the content, named after the port item (its decomp symbol in the doc line); `*Bounds` bundles with blanket impls. Bound audit (D-W5-42/52, by the bound of the port item on main): `Progress` methods (`flag_is_set`, `set_flag`, `ability_learned`), the player/roster methods (`main_player`, `slot_of`, `player_position`, `player_in_use`, `transformation_of`, `standing_on`, `has_transformation_in`, `send_interrupt*`), audio/dialog/animation/camera/particle/rng/view methods are services of their world traits; ActorWorld-bounded kit items are called directly (`first_of_id` for the safe's door lookup, the actor array's `send_to_actor_id` as `func_80101180`, the prop flag and standard-draw kit). `reset_activity_radius` (`_subaddieDll_entrypoint_4`) stays a service (D-W5-52). `draw_nothing_with_model` stays a service (it asks the model).
- ROM data as typed data on the content state (default/unloaded; the adapters fill it from the specs' `[[rom]]` words): `SuperstashData { dial_angles: [f32; 5], keys: Vec<SafeKey>, approach_rules, approach_texts }` and `SwappyData` (3 u16 words); two fields added to `Interactables` in `state.rs` (a hunk outside the four modules).
- DLL trampolines (`subaddiefade_entrypoint_N`, `subaddiefind_entrypoint_2`) are allowed with their overlays in the spec; the move_pads spec lists overlays `chshockjump` and `subaddiefade`.

### Corrections to unit 495 (bubble_elevator, cannon) and the registration guard

- **bubble_elevator**: the kind was registered under `ACTOR_ID` 0x356; the descriptor's id is 0x412. Fixed (`bubble_elevator.rs`, the hooks-in-slots assert in `tests/content_interactables_bubble_elevator.rs`, the id line in `reports/porting/bt_game_content/bubble_elevator.md`).
- **cannon**: `first_actor_of_id` (`_subaddiefind_entrypoint_2`) is no longer a service: the lookup is the direct kit call `first_of_id(world.framework(), BLOCKER_ID)` (ActorWorld-bounded, D-W5-52). The method left `CannonServices` (the world forwarding was regenerated). The oracle spec `cannon.toml` runs the lookup for real: overlay `subaddiefind`, the state `actor_array` (`D_80136EE0`), the layouts `ActorArray`/`ActorVector` (with the ten actor marker pointers), a Marker layout with ptr/handler words; the test builds a few actors with one carrying the blocker's id, each with a marker and a prop object (oracle run w4-o0021 PASSED, 7200 cases, 0 mismatches). Mapping fragment: `rust_notes` of `overlays/ch/bubbleelevator.c` and `overlays/ch/fantasy/cannon.c` name both fixes.
- **Registration guard** (new, no SPEC): module `port_tests::content_kind_registration` (`port_tests/src/content_kind_registration.rs`, test `port_tests/tests/content_kind_registration.rs`; no `Module` row, so drop its automatic MODULES entry at integration). For every entry of `interactable_kinds` and `collectible_kinds` (instantiated on `bt_game::world::World`) it reads word 0 of the descriptor at the entry's `KindDataRef` from the original through the runner and asserts that the low 16 bits equal the registered `ActorId`; it stores no data, and the failure line names the family, the registered id and the descriptor's id. The overlay's name comes from its number through the decompilation's `overlays.us.toml` (`BT_DECOMP_DIR`, else the gate's path); without the build or the table the test skips. Result on this tree (oracle run w4-o0023): all entries equal, nothing fails outside my modules. Mutants m265/m266 (the bubble's id) are caught by it.

### Rule 18: world forwarding

`python3 tools/gen_world_forwarding.py` was run after the last body edit (the last edit afterwards was two doc-link fixes; `--check` is clean, 0 changed). No override rows, no forward config edit, no load row. Changed by regeneration: the stand-ins of the four services traits and the bounds list in `crates/bt-game/src/world/forward/`.

For W2b (`<Module>Data` types with decomp symbols):
- `SuperstashData`: `D_80800998_chfantasysafe` (5 f32 dial angles), `D_80800A08_chfantasysafe` (12 keys of 12 bytes: time f32, blend f32, switch mask u8), `D_808009AC_chfantasysafe` / `D_808009DC_chfantasysafe` (approach texts and rules, passed by symbol), sounds `D_808009D4`, `D_808009F4`, `D_808009FC`, `D_80800A98` (places passed by symbol); descriptors at overlay 603 @0xAA0/0xAE8 and overlay 628 @0x288.
- `SwappyData`: `D_808006CC_chswappy` (3 u16 words at +0/+2/+4); the sparkle script `D_80800690_chswappy` is a place.

### Integration notes

- `MODULES` entries: `content_interactables_move_pads`, `_split_up_pads`, `_swappy`, `_superstash` (safe.c) and `_superstash_switch` (safeswitch.c); shared adapter helper `content_interactables_actor_array` (`install_actor_array`, a plain `pub mod`).
- No shared types: no `integration/types.toml` fragment. `integration/mapping.toml` has the five `[[tu]]` blocks, all `ported`.
- Standard-slots note: every kind uses the standard hook slots only (first_update, update, on_message, draw/pre-draw where the original sets them).
- Test code: `port_tests/src/content_interactables_*.rs`, `port_tests/tests/` likewise; specs in `verification/specs/bt_game_content/interactables/{superstash,superstash_switch,move_pads,split_up_pads,swappy}.toml`.

### Findings

- **[B-10]** `swappy` (first_update, update, sparkle_trail) and `superstash::safe_update` carry a `b10` note: a product just above the smallest normal float is flushed to 0 by the console and kept by the host.
- **[E]** Unlisted bytes of spec objects are random: the marker layouts constrain the handler words and the vector actors' kind word to 0, otherwise the original calls "callbacks of the file".
- Coverage gap (rule 20): the original's message to the actors of an id (`func_80101180`, the safe's id 0x417) reaches only kinds with a hook; the cases' actors have no hooks, so the id constant `SAFE_ID` is not visible (survivor m177). The kit function has its own oracle.
- Boundary equalities of floats (m124, m218) and the clamp of the glow alpha (m012) are equivalent (see below).

### Verification

- Oracle: 23 runs (w4-o0001 to w4-o0023; o0013 to o0021 for the cannon change, o0022/o0023 for the guard); the last run of each module PASSED, 0 mismatches, 0 traps. Failed runs were adapter/spec slips (random bytes read as callbacks, an allow-list name of size 0 `func_80013B7C`, a missing `b10`, an allow list missing `func_800F1434`/`func_8001395C`, the ROM-word read in the switch adapter).
- Mutation: tickets w4-0001 (100), w4-0002 (154), w4-0003 (251, before the cannon/bubble correction), final round w4-0004 (259 mutants: every operator, comparison, sign and constant of the four files, plus m265-m272 on the corrected lines of bubble_elevator and cannon, the first two against the guard test): 232 caught, 14 caught-panic, 12 expected-equivalent, 1 survived, 0 build-error, 0 not-applied. "source hash of the result = source hash of the final tree: yes".
  - Survivor m177 (`SAFE_ID` 0x417 to 0x418): **gap**, see above.
  - Expected-equivalent: m012 (alpha clamped), m124 and m218 (float boundary equality), m186 (array one longer, entry never read), m257-m264 (the bounds in another order: compiling copies of the 12 build-error mutants m019/20/52/53/102-105/187-190, `+` turned into `-` in trait bounds; those 12 are left out of the final ticket).
  - Spec changes after the first rounds closed m079 (swappy keep-out range: positions and player range narrowed, 8000 cases) and m231 (superstash message arguments: 3000 cases); the ids of the switch test's actors now include neighbouring ids.
- Process slip: one read-only `git diff --stat` was run by mistake (reported to the coordinator).
- Gate: see the coordinator's message (run after this report).
