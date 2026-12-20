## Findings: bt_game_content::interactables::{door, slab_door} (from overlays/ch/door.c, ch/doormake.c, ch/lava/slab.c; wave 5, unit K0b)

K0b of layer 5a: the door library (21 originals) and the slab door (2) as the first kinds of the content crate, with the
oracle shape of D-W5-41 (the manager adapter world, kit callees run for real under `allow`, other modules stubbed).

| TU | Rust | Functions | Compared | Cases | Traps | Mismatches |
|---|---|---|---|---|---|---|
| `overlays/ch/door.c` | `door::run` | 14 | 14 | 6000 each | 0 | 0 |
| `overlays/ch/doormake.c` (7 of 16) | `door::build` | 7 | 7 | 1500 each | 0 | 0 |
| `overlays/ch/lava/slab.c` | `slab_door` | 2 | 2 | 1500 each | 0 | 0 |
| `core2/1EE1510.c` `func_80108C90` (point 6(ii), D-W5-46) | `spawn_slab_door` (adapter) | 1 | 1 | 100 | 0 | 0 |

The other nine doormake functions stay with 5a-1 `door` (mapping: `ch/doormake.c` stays `in_progress`).

### The port

- `interactables/door/mod.rs`: `Door` (the 0x48-byte block, big-endian layout in the fragment `types.toml`), `DoorOptions`, `DoorMotion`,
  `DoorEvent`, sounds, `DoorWorld` (the trait set the door needs, blanket-implemented); `run.rs`: the 14 `door.c` functions;
  `build.rs`: `make_block`, `make_sliding`, `apply_rest_state`, `flag_says_open`, `set_move_time`, `set_open_delay`, `use_sound_preset`.
- `interactables/slab_door.rs`: first update, `KIND_DATA = KindDataRef { overlay: OverlayRef(496), offset: 0xA0 }` (D-W5-42), registered
  in `interactable_kinds`; `InteractablesWorld: SlabDoorWorld`. `SLAB_DOOR = ActorId(0x250)` in `actor_ids.rs`.
- Core additions: `Message::{DOOR_OPENED, DOOR_CLOSED, POD_NODE_REACHED}`, `GameFlag::DOORS_MAY_OPEN`.
- **Real port bug found by the oracle:** `player_crossed` used the sine for the x offset and the cosine for z; the original's
  `func_800137AC` is the cosine. Fixed; pinned by the unit test `the_crossing_line_runs_across_the_yaw` (table-free via `crossing_line_across`).

### Findings

- **[Q, D-W5-45] Coverage gap: the door's PUSHES_OUT branch** (`options & 0x10000`). It reaches `metrics::scaled_model_bounds`, which calls the
  free function `model::model_of` (`metrics.rs:279`) instead of `ResourceWorld::model_of` (`world.rs:227`), so 5-0 §3.5's rule "model/resource functions are
  stubs through the trait" cannot be applied: running it for real pulls in `acquire_resources` and about 20 asset stubs. The bit is pinned
  to 0 in the specs (Block `options` range 0..65535, no special with the bit). `scaled_model_bounds` and `keep_out_of_turned_box` have their own oracle tests; the branch's
  glue (5 lines, `run.rs`, `update`'s motion tail) is covered by no test (a unit test needs a full `DoorWorld`). Not a DEVIATIONS row (behaviour unchanged).
- **Kit functions the door reaches that call a framework free function directly where 5-0 §3.5 expects the trait** (as far as seen on the door's path, no further search):
  `metrics.rs:279` `model_of` (in `scaled_model_bounds`) and `metrics.rs:130` `cached_model_of`. Author question (D-W5-45): kit through the trait (edit 4a kit) or as today.
- **[Q, D-W5-46] Point 6(ii) without the original registry lookup.** `func_80108C90` reaches the lookup through the game's DLL trampoline
  `_gemarkersDll_entrypoint_0` at 0x80089750, whose code is `syscall 0x31a` (index in `t0`): the dispatch is done by the game's exception
  handler, which the runner does not model; the original lookup is therefore **not run**. The spec `door_spawn.toml` stubs the trampoline with the relocated
  getter of the slab door (0x80A00090, the first further overlay), runs the getter for real, and stubs the constructor `func_80107C2C` (arguments logged: position, yaw,
  descriptor, getter, node). The port side asks a `KindRegistry` holding `SLAB_DOOR` for the kind, takes the descriptor's place from
  `KIND_DATA` and calls the constructor stub. Covered: getter, descriptor place (496 / 0xA0), constructor arguments. The registry table's content stays with `registry.toml`.
  **Not covered:** `interactable_kinds::<W>()` is not instantiated by any test world (no world implements `SlabDoorWorld` in port_tests); it is exercised when `bt_game`'s world lands.
  (b) Later checks that need the original lookup: a spawn by id of every kind, and any original code that reaches another actor's kind through a trampoline. I could not tell from what I read whether
  K0c's calls (the +0x10 getter, send-by-id `func_80101180`) go through a trampoline; the first reads `_..._entrypoint_*` symbols of overlays and would, a send by id in the main binary goes directly.
  Runner step (model `syscall 0x31a`, or a spec alias for a trampoline) decided by the coordinator with K0c's brief.
- **[E] Deviations of the specifications** (none changes the port's behaviour):
  - Block `flag` drawn from −1..2500 (real flag ids are below 0x8000; the original stores the flag through a sign-extending halfword, the port keeps `Option<GameFlag>`).
  - `b10` on every function: inputs just above the smallest normal float are not drawn (B-10, flush vs truncate); the door only sees fractions 0..1 and whole-degree angles.
  - Delays: the original's zero and restore of the open/close delay around a motion is kept as is (no cleanup).
  - Padding: the original leaves the halfword behind the flag as it was and clears the motion word's spare bits; zero-fill of new or grown blocks (`func_800FFECC`) is modelled in the test world
    (`allocate_block`, `resize_block`), the padding bytes are restored from the input.
  - Small ranges on spec fields so that coincidences happen (cutscene, shot, sounds 0..3; armed events always armed in the range; kind state 1..6): coverage tuning, no effect on semantics.
  - `0x49` quirk and the spare bit 0 of the motion byte are kept as in the original.
- **[Q]** `slab_door_first_update` is `pub` (the adapter calls it directly; `slab_door_info::<W>` needs `SlabDoorWorld`, which no test world implements); `SlabDoorWorld`'s bound is relaxed to `DoorWorld` for it.

### Point 8: the costs of D-W5-41 (case world on the manager adapter, no narrow seam)

| Item | Size |
|---|---|
| world `content_interactables_door_world.rs` (`DoorCase`) | 3340 lines: about 1210 copied from the manager adapter's impls, about 330 generated tail of unreachable methods, about 600 for the Camera/Sound/Player impls and the door's model/loader, the rest the per-state mapping (read/write of actor, block, marker pool, rng) |
| adapter `content_interactables_door.rs` | 301 lines (dispatch of 24 entries, `pool_of`, `spawn_slab_door`) |
| test `tests/content_interactables_door.rs` | 220 lines (own case loop: `OracleStore`, specials, populate) |
| specifications | 6 files, about 1540 lines, generated by a script (about 40 stubs per function, an allow list of 310 math/kit names) |
| traits implemented by `DoorCase` | about 30 (most by macros of the manager adapter, a dozen explicit) |
| build / run | 100 to 176 s per build; test run 0.1 to 4.4 s (store hit), 20 to 60 s emulated |
| oracle runs | 51 |

What made it expensive: (1) copying the manager adapter world, which has no reusable form; (2) dozens of unreachable trait methods to generate, and macro conflicts (PlayerWorld,
SoundWorld, CameraWorld) forcing explicit impls; (3) the stub catalogue and the allow lists (the math allow list alone is 310 names; names must be nonzero-size and not overlay-named); (4) the heap-handle stubs
for the builders (two regimes, B and C), and the zero-fill of blocks; (5) the model-bounds path (PUSHES_OUT) that was too expensive and is pinned; (6) waiting for other workers' mutation jobs (cargo refuses) and the oracle queue.
The cost of a narrow seam would have been the door-local trait implemented by the case world (not measured; D-W5-41 forbids it).

### Verification

- Oracle: 51 runs; final `w2-o0051`: 1 test passed, all spec entries 0 mismatches (door.toml 6000 cases per entry, the others 1500, door_spawn 100).
- Unit tests: `bt_game_content --lib` 8 passed. Fmt, clippy `-D warnings`, `cargo doc` with `-D warnings` and `check_mapping.py tree` (0 problems) clean in both repositories.
- Mutation (job file `scratch/mutants_r2.toml`, 184 mutants, ids frozen): rounds `w2-0001` (100 mutants: 40 caught, 49 build errors, 11 survivors), `w2-0002` to `w2-0008` (appended 84 body mutants,
  unit target, spec coverage tuning) and the final full round `w2-0009`: **130 caught, 1 caught by a unit test, 52 build errors, 1 survivor**.
  `source hash of the result = source hash of the final tree: yes`.
  - The 52 build errors are mutants of signature, generic and trait-bound lines (`<W>` to `<=W>`, `+` to `-` in bounds, field types); they are not bodies. They got
    compiling copies in the form of the 84 appended body mutants (generator skips such lines).
  - Survivor `n077` (`run.rs:525`, `start_event_shot(…, 0)` to `1` in `begin_opening`'s closing arm): needs the door to reverse out of CLOSING with both events armed, different, and open delay 0;
    the combination is too rare for random cases (not unreachable). A coverage gap; closing it needs a dedicated entry that pins the state, which the specification format does not offer per entry.
  - The earlier boundary survivor `k050` (`timer < 0.2` to `<=`, one f32 value) was caught after the timer special 0.2 was added.
- Gate: `gate_full.sh 2 --no-stamp` (see the final message).
