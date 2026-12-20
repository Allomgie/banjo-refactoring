## Findings: bt_game_content::interactables::{switch, slab_door::slab_switch} (from overlays/ch/swit.c, ch/lava/slabswitch.c; wave 5, unit K0c)

K0c of layer 5a: the switch library (7 originals of `ch/swit.c`) and the slab switch (3 originals of `ch/lava/slabswitch.c`) as a kind next to the slab door, with
the narrow services trait of the 5-0 §3.5 amendment (`SwitchServices: ActorWorld`, one method per callee that leaves the content), plus the oracle points 4 and 5
(the real update loop with slab doors and slab switches; switch → door through the registry).

| TU | Rust | Functions | Compared | Cases | Traps | Mismatches |
|---|---|---|---|---|---|---|
| `overlays/ch/swit.c` (7 of its functions) | `switch` | 7 | 7 | 4000 each | 0 | 0 |
| `overlays/ch/lava/slabswitch.c` | `slab_door::slab_switch` | 3 | 3 | 4000 each | 0 | 0 |
| `core2/1E7F4D0.c` `func_800FF62C` (points 4 and 5) | the manager's update loop with the two kinds (adapter) | 1 | 1 | 600 | 0 | 0 |

No original: `LinkedSwitch` (T4), `bind_linked` (F22), `on_message_linked` (F23), `switch::messages::{SWITCH_PRESSED, SWITCH_RELEASED}` (compared through the slab switch's and the loop's cases).

### The port

- `interactables/switch.rs`: `Switch` (the library's four words of a member's local block, words 4 to 7 = actor +0x28..+0x34; the fifth word has two views, the pressers' mask and the reset flag),
  `SwitchServices` (25 methods, one per callee that leaves the content: timers, the player queries, the sound list, the animation start, `send_to_actor_id`
  (`func_80101180`), `run_first_update`, `enter_pod_with_node_camera`, `querier`, ...) and `SwitchWorld` (blanket), the hooks `update`, `bind_flag`, `set_pressers`, `deactivate_when_pressed`, `on_message`,
  `on_activated`, `on_resources_acquired`, `NodeShot`, `LinkedSwitch`, `bind_linked`, `on_message_linked`. `ActorWorld`-only kit functions (`send_message`) run for real; the unit tests (`switch/tests.rs`, 8) pin the views of word 5, the order of
  `bind_linked`, the press and release messages and the library's reply.
- `interactables/slab_door/slab_switch.rs`: the kind (`SlabSwitchWorld`, `LINK`, `KIND_DATA = KindDataRef { overlay: OverlayRef(479), offset: 0xA0 }`, `slab_switch_entry/info/first_update/on_message`), registered in `interactable_kinds`
  (`SLAB_SWITCH = ActorId(0x246)` in `actor_ids.rs`). `InteractablesWorld: SlabSwitchWorld`.
- Core: `GameFlag::SWITCHES_ACCEPT_PLAYERS` (0x9D4); `SLAB_OPEN` stays private to `slab_door`, the slab switch (a child module) reads it.
- **[Q] Module placement.** `check_mapping.py tree` rejects `interactables/slab_switch.rs` (the family module `interactables` is only a prefix; the mapping gives `slabswitch.c` to `slab_door`). The slab switch is
  therefore `slab_door::slab_switch` (the mapping file is untouched; its row for `ch/lava/slabswitch.c` already says module `slab_door`). The specifications keep their file names (`slab_switch.toml`, `slab_loop.toml`) and name that module.

### Findings

- **Doc aliases (coordinator's audit).** `rest_fns.py` counts only `#[doc(alias = "<full name>")]`: added for K0b's door (12 of `ch/door.c` with the `_chdoor` names in `door/run.rs`, and `func_80800000_chdoormake`, `func_808000B8_chdoormake`, `func_808008C4_chdoormake` in `door/build.rs`)
  and corrected for K0c (`func_80800694_chswitch`, `func_8080093C_chswitch`). `rest_fns.py` now reports `door.c` 14 of 14 ported, `doormake.c` 7 of 16 (the 7 K0b claimed), `swit.c` 7 of 21; the slab switch's 3 carry their full names.
  Mapping fragment `integration/mapping.toml`: `ch/swit.c` `in_progress`, `ch/lava/slabswitch.c` `ported`, with `rust_notes`.
- **[E] Edit outside the unit's own files.** `port_tests/src/actors_framework_manager.rs` (another unit's adapter, 2101 → 4438 lines; the original is saved as `scratch/manager_before_transplant.rs`). Point 4 needs a native
  world: the door world's trait impls (from `content_interactables_door_world.rs`) were merged into `TestWorld` (macro lines and unreachable stand-ins from the door world, the manager's own bodies preferred), its fields became `pub(crate)` with new
  `content`, `physics`, `native`, `rng`; `kind_info` has a native branch (kind 0 = slab door, kind 1 = slab switch, taken from the entries; for the switch it asserts that the descriptor holds the hooks the loop does not run);
  `candidate` has a native mode (a spec with `fn` symbols): it translates the kind words, takes the switch's words and the door's block out of the case and gives them back. New `unreachable!` stand-ins: `PosedModelDrawing`, `ExpressionWorld`,
  `PathState`, `PathLeafWorld`. The manager's own oracle test is unchanged and was not rerun by me (I ran only my targets); the coordinator should run `actors_framework_manager` with the gate.
- **Point 4 and 5 hold at the runner level** (no stop): `func_800FF62C` with 1 to 5 actors (slab doors and slab switches, `fn` kind words `chlavaslab_entrypoint_0` / `chlavaslabswitch_entrypoint_0`, loader stubs run for real) matches in 600 cases;
  214 of them (28 oracle runs ago: 261) carry a press that the real switch update sends as message 7 to itself and the slab switch's hook tells the door through the real `func_80101180` and the door's real message hook (`chdoor_entrypoint_1`).
  Specification `slab_loop.toml` (generated by a script, 66 stubs, 466 allowed names).
- **[Q] Coverage gaps (pinned, not hidden).**
  - `func_80102424` (play animation) is a stub in the loop and in the unit specs: the kind's descriptor and animation tables come from the ROM (`KindPointers` is `not_ported!` in `bt_game`); with it run for real 4 of 600 loop cases differed only by the port world's missing table.
    The kit's `play_animation` has its own oracle.
  - `func_800F55D0` (what a player stands on): the harness resolves the pointer of the first call of a per-call stub only; later calls are raw, so the draws give the first call a marker or none and the later calls none. `another_on_it` is therefore true only for the first asked slot.
  - The loop pins: no animation, fade, shadow, mesh effect, floor or respawn record; the plain update (no path follower); the doors have a handle block; `func_800BD97C` answers 0 (the manager's value).
  - The slab switch's descriptor hooks the loop does not run (alternative update = path follower, draw, spawn) are only asserted present by the adapter's `kind_info`; the overlay number 479 is no fact the oracle can see (the runner knows overlays by name): pinned by the unit test
    `the_descriptor_lies_in_overlay_479_at_0xa0`; the data offset is compared by `slab_switch_entry` (0xA0).
  - The slab switch never names pressers and never tells a release (`LINK.pressers = None`, `on_released = None`), so the branches of `bind_linked` and `on_message_linked` for them are covered by unit tests only (`switch/tests.rs`), not by an oracle case.
  - `chswitch_entrypoint_10`'s STOOD_ON_TALK arm (walk the main player onto the switch) is reached by random cases only through a targeted draw (half of the 0x91 messages are drawn so that the whole chain of conditions can hold).
- **[E] Deviations of the specifications** (none changes the port's behaviour): `func_800F55D0` as above; stub values of the player queries are drawn from small sets (slots -1..8, transformations 0..24) so that equalities happen; hold timers in the loop are 0.0001/0.001 (the
  countdown needs a positive timer), prepared switches are down and unpressed; `b10` as in K0b.
- **World forwarding**: `gen_world_forwarding.py` was run after the last body edit and `--check` is clean; regeneration changed only the stand-in list of `bt_game` for `SlabSwitchWorld`/`SwitchWorld` (46 files, 1 changed on the way). No `<Module>Data` types; `integration/types.toml` lists `Switch` only.
- **Extra specs / adapters for the MODULES registry**: adapter module `content_interactables_switch` with `SPEC` (`switch.toml`) and `SPEC_SLAB_SWITCH` (`slab_switch.toml`); adapter module `content_interactables_slab_loop` with `SPEC` (`slab_loop.toml`; its `candidate` is the manager's with the native mode).

### Point 8: the costs of the narrow-trait shape (K0b for comparison)

| Item | K0c (narrow) | K0b (case world) |
|---|---|---|
| world | the adapter's `SwitchCase` implements 2 traits (`ActorWorld`, `SwitchServices` with 25 methods, each a stub call or a field access) | `DoorCase` 3340 lines, about 30 traits |
| adapter | `content_interactables_switch.rs` 458 lines (including the dispatch of 10 entries and the world) | 301 + 3340 |
| test | `tests/content_interactables_switch.rs` 115 lines (+ 504 for the loop test, which is the manager's loop in the new native mode) | 220 |
| specifications | `switch.toml` 186, `slab_switch.toml` 115 lines (generated), `slab_loop.toml` 924 | 6 files, about 1540 |
| build / run | switch tests 4.5 s run, loop 6.6 s; builds 30 to 100 s | 100 to 176 s builds; 0.1 to 60 s |
| oracle runs | 28 (8 for switch and slab switch, 20 for the loop) | 51 |

What made it expensive: for the unit specs the narrow shape was cheap (one small world, no copies, 8 runs to green). The loop (points 4 and 5) was the cost: it needs a world that implements everything the door and the switch reach at the same time, so the door world was merged into the
manager's `TestWorld` (+2337 lines, 11 more trait impls) and the loop spec is the union of the manager's, the door's and the switch's stubs and allow lists (conflicts to resolve by hand: `func_800BD97C`, `func_800DA298`, the per-call pointer rule of the runner); then 15 runs
of populate tuning (a press needs a down, unpressed switch, a positive hold timer, a slot, a door with the right id) and the ROM-less animation table. Without the loop the unit would have been about a third of the work.

### Verification

- Oracle: 28 runs; final: `w2-o0027` (switch and slab switch, 7 + 3 entries, 4000 cases each, 0 mismatches) and `w2-o0028` (loop, 600 cases, 0 mismatches, 214 presses reach the door).
- Unit tests: `bt_game_content --lib interactables` 16 passed (8 switch, 1 slab switch, the rest of the family). Fmt, clippy `-D warnings`, `cargo doc` with `-D warnings` (both repositories, runner and port_tests docs too), `lint_port.py` (0 findings) and
  `check_mapping.py tree` (0 problems) clean.
- Mutation (job file `scripts/mutants.toml`, 126 mutants, generated by `scratch/gen_mutants.py`, ids frozen, 7 copies appended after the first rounds): rounds `w2-0001` (60 mutants, all caught) and `w2-0002` (59: 39 caught, 2 caught by unit tests, 4 build errors, 14 survivors: the `on_stood_on` tail, three descriptor hooks and the descriptor data), then the oracle was extended
  (a targeted draw for the 0x91 message chain; the getter adapter no longer cancels the offset; the loop leaves a quarter of the switches without their first update and asserts the hooks of the descriptor; a unit test pins the overlay number), 4 compiling copies of the build-error mutants and
  3 re-targeted copies were appended (126 ids in all), and the final full round `w2-0005` (all 126 ids, after the doc aliases below): **115 caught, 3 caught by unit tests, 4 build errors, 4 survivors**.
  `source hash of the result = source hash of the final tree: yes`.
  - The 4 build errors are the first-round forms `ss-first`, `ss-flag`, `ss-pressers`, `ss-target` (a name not imported in `slab_switch.rs`); their copies `*-b` compile and are caught (`ss-pressers-b` is the exception below).
  - Caught by a unit test only: `lk-nopress`, `lk-released` (the slab switch uses neither: see the coverage gaps) and `ss-entry-ovl` (the overlay number).
  - Survivors of `w2-0005`: `ss-info-alt`, `ss-info-draw`, `ss-info-spawn` (frozen round-1 ids with only the getter as target; the same edits as `ss-info-*-b`, which are caught), and **`ss-pressers-b` is equivalent**: `pressers: Some(ANY_PRESSER)` instead of `None` calls `set_pressers(ANY_PRESSER)` right after `bind_flag`,
    which has just set the same mask.
- Gate: `gate_full.sh 2 --no-stamp` (see the final message).
