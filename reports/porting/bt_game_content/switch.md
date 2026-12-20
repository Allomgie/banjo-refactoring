## Findings: bt_game_content::interactables::switch, bt_game_content::handlers (from overlays/ch/swit.c; wave 5, unit 5a-2 U1)

5a-2 U1 of layer 5a: the 14 functions of `ch/swit.c` that K0c left, on K0c's switch library (`SwitchServices`). With them `rest_fns.py` shows `swit.c` 21 of 21 ported, 0 open.

| TU | Rust | Functions | Compared | Cases | Traps | Mismatches |
|---|---|---|---|---|---|---|
| `overlays/ch/swit.c` (14 of its 21 functions) | `switch` | 14 | 14 | 4000 each | 0 | 0 |

The 14: the three table getters `chswitch_entrypoint_0`, `_1`, `_2` (`toggle_handlers`, `pound_handlers`, `press_handlers`), the four contact hooks `func_80800024_chswitch` (`toggle_on_attack`), `func_808000B8_chswitch` (`toggle_on_shot`),
`func_8080012C_chswitch` (`press_on_contact`), `func_808002B4_chswitch` (`pound_on_contact`), and `chswitch_entrypoint_3` (`bind_pounded`), `_4` (`update_pounded`), `_5` (`on_message_pounded`), `_11` (`update_released_by_flag`),
`_12` (`bind_flag_with_reset`), `_13` (`update_timed`), `_14` (`bind_timed`). Oracle runs of this unit: 4 (`w2-o0001` to `w2-o0004`; the first three found adapter and specification gaps, the fourth passed, 3 tests, 0 mismatches).

### The port

- `interactables/switch.rs` (582 → 1005 lines): the three tables as functions (`toggle_handlers<W>`, `pound_handlers<W, S>`, `press_handlers<W, S>`, each a `MarkerHandlers` value), the four contact hooks (private, `ContactHook<W>`; they are reached through the tables),
  the pounded switch (`bind_pounded`, `update_pounded`, `on_message_pounded`), the switch released by a second flag (`update_released_by_flag`, `bind_flag_with_reset`) and the timed switch (`bind_timed`, `update_timed`). Private helpers: `toggle`, `start_pressing`, `press_pounded`,
  `run_down_timer`, `player_of`. K0c's functions are unchanged.
- `handlers.rs` (a root file of `bt_game_content`, as the mapping tool allows): `SWITCH_TOGGLE = HandlersRef(6)`, `SWITCH_POUND = HandlersRef(7)`, `SWITCH_PRESS = HandlersRef(8)` (Q-5-6 (a)). Places 0 to 5 are taken on main (`HandlersRef::{DEFAULT, ACTOR, PLAYER}` in `markers.rs`, `DAMAGEABLE`, `DAMAGEABLE_ASKING`,
  `CONTACT_ONLY` in `combat.rs`). **The numbers are allocated by the coordinator** (6 to 8 to this unit; BRIEF_RULES_W5 keeps the list).
- `SwitchServices` grows from 25 to 33 methods (8 new, listed below); `switch/tests.rs` has 12 tests (4 new: the slots of the three tables, the places of the tables, the hit slot's hand-over to the combat service).
- Adapter `content_interactables_switch.rs` (458 → 624 lines): `SwitchCase` implements the 8 new methods; the actor may be an input object or the object the stub of `func_80106790` hands out (the hooks take markers, the actor is the object of the stub `object = { type = "Actor*" }`);
  markers are written back (the packed word: `func_8010A570` changes it in the original). The hooks are called through the tables (`toggle_handlers().contact[0]`, `.contact[2]`, `press_handlers().contact[0]`, `pound_handlers().contact[0]`), so each entry also pins its hook's slot.
  The table getters answer the original's table address when the port's table holds a hook in the same slots (the original's words that are not 0).
- `actors_framework_manager.rs` (K0c's loop adapter) implements `SwitchServices` too: the 8 new methods are `unreachable!` stand-ins (the loop's slab switch uses none of them).
- Specifications: `switch.toml` (7 new entries, 14 in all) and the new **extra spec `switch_handlers.toml`** (7 entries: the three getters, the four hooks); adapter constant `SPEC_HANDLERS` (the module's `SPEC` is `switch.toml`, `SPEC_SLAB_SWITCH` as before). The coordinator adds `SPEC_HANDLERS` to MODULES.
  Test `content_interactables_switch` has one new test, `the_switch_handler_tables_and_hooks_match_the_original`.

### The services methods (one line each: port item, its bound, why it is a service)

1. `actor_of_marker(MarkerId) -> ActorIndex`: `ActorArray::of_marker(&Markers, MarkerId)` (`func_80106790`), no world bound (a method of the array that needs the markers beside it): a service as the pickups' of the same name; in the oracle the original's lookup is a stub that hands out the actor.
2. `main_player_attack_on(Option<MarkerId>) -> AttackKind`: `main_player_attack_on<W: PartyWorld + PlayerWorld>` (`func_8008FCC8`): wide bound, a service.
3. `main_player_touch_attack() -> AttackKind`: `main_player_touch_attack<W: PartyWorld + AbilitiesWorld>` (`func_8008FCF4`): wide bound, a service. The original passes the marker it was called with; the port's callee takes none (the oracle's stub logs no argument).
4. `has_passed(ActorIndex, f32) -> bool`: `animation::playback::has_passed<W: AnimationWorld>` (`func_80101E14`): `AnimationWorld` is not `ActorWorld`, a service.
5. `set_animation_timer(ActorIndex, f32)`: `animation::playback::set_timer<W: AnimationWorld>` (`func_80101EE4`): as 4.
6. `is_busy(PlayerSlot) -> bool`: `api::state::is_busy<W: PlayersState>` (`func_800F6CC8`): wide bound, a service.
7. `frame_delta() -> f32`: `FrameTime::delta` (`func_800D8FF8`, reached through the engine's frame time): no `ActorWorld` access to the frame time, a service as K0c's `step_timer`; the oracle runs the original for real over the state words.
8. `apply_hit(MarkerId, Option<MarkerId>, HitMatch)`: `combat::apply_hit<W: HitWorld>` (`func_80108F08`), wide bound: a service, so that the toggle table's hit slot is a function of `SwitchWorld` without a second bundle; the oracle never calls it (the slot is a pointer, not a call): pinned by a unit test.

Called directly (bound `ActorWorld`, the spec allows their originals): `markers::set_collidable` (`func_8010A570`, with `func_8010A5B0` and `func_8010A610`), `send_message` (`func_8010108C`, a stub in the case: the member's hook), `ActorBody::set_active` (`func_80103110`), `Marker::player`.

### Differences to the plan

- **[Q] `pound_handlers` and `press_handlers` are generic over the host's state `S`** (the plan: `<W>` only). The hooks write the presser (word +0x28) into the member's local block, which is reachable only through `local_part_mut::<W, S, Switch>`; a `ContactHook<W>` is a plain function pointer, so `S` is part of the table's type (`pound_handlers::<W, S>()`). `toggle_handlers<W>` needs no `S` (no word of the block). A member calls `press_handlers::<W, MyState>()`.
- **[Q] The toggle table's hit slot** is `apply_hit` behind a service (above) instead of the combat's `apply_hit::<W>` directly (`HitWorld` would be a second bound on every `SwitchWorld`).
- **[Q] `update_released_by_flag` panics** when the switch is down and has no reset flag (word 5 = -1): the original asks `func_800DA298` for flag -1, which reads outside the flags; the port's `GameFlag` is 16 bits and has no -1. No kind of the game calls `chswitch_entrypoint_12` (see below), so no member of this unit binds a reset flag; documented under `# Panics`; the oracle draws a real flag.
- The plan's `SwitchWorld` bundle is the narrow `SwitchServices` since K0c (erratum of 2026-12-20); the three table getters have no `HandlersRef` registry of `bt_game` to test against yet (the plan's "unit test of `bt_game`" cannot exist).

### Findings

- **[E] No caller in the game: `chswitch_entrypoint_1` (the pound table, hook `func_808002B4`) and `chswitch_entrypoint_12` (`bind_flag_with_reset`)** (Q-5a2-1 (a): ported all the same). The oracle checks them like the others.
- **[E] The hooks' reply**: the decompilation's `void`; the port's `ContactHook` returns `i32` and the hooks return 0 (the adapter asserts it).
- **[E] Order of the stores in `pound_on_contact`**: the original stores the presser (+0x28) in the delay slot of the `func_800F7F98` call, so before the freeze; the port does the same (`press_pounded`).
- **[Q] Coverage gaps (pinned, not hidden).**
  - The tables are compared by their occupied slots only (the original's table is a block of pointers the harness cannot compare to Rust function pointers); the identity of each hook is compared through the hook's own entry (the adapter calls the hook through the table's slot), and the three tables' distinct hooks are pinned by a unit test.
  - The hit slot (`apply_hit`) is never called by the oracle; the unit test `the_toggle_table_hands_a_hit_to_the_combat_service` pins the hand-over.
  - `HandlersRef` places 6 to 8 are allocated (see above); no registry exists to compare them.
- **[E] Deviations of the specifications** (none changes the port's behaviour): the attack kinds the stubs answer are drawn from {0, 1, 2, 3, 0x14} with 1 and 2 doubled so that both attacks are met; word 5 of `update_released_by_flag` is a real flag (0 to 2499); `b10` as in K0b.
- **World forwarding**: `gen_world_forwarding.py` was run after the last trait change and `--check` is clean; regeneration added 8 `not_ported!` stand-ins (the new services methods: `func 80106790`, `8008FCC8`, `8008FCF4`, `80101E14`, `80101EE4`, `800F6CC8`, `800D8FF8`, `80108F08`) to `crates/bt-game/src/world/forward/content_interactables.rs` (46 files, 1 changed). No `<Module>Data` types; `integration/types.toml` is not needed (no new type).
- **Integration fragments** (`integration/`): `lib_rs.txt` (`pub mod handlers;`), `mapping.toml` (`overlays/ch/swit.c`: `ported`, `rust_notes`). The `lib.rs` of `bt_game_content` carries `pub mod handlers;` in the worker's tree.
- **Extra specs / adapters for the MODULES registry**: adapter module `content_interactables_switch` with `SPEC` (`switch.toml`), `SPEC_SLAB_SWITCH` (`slab_switch.toml`) and the new `SPEC_HANDLERS` (`switch_handlers.toml`).

### Verification

- `rest_fns.py` on `docs/plans/5a/g2/switch.md`: 0 open; `swit.c` 21 functions ported 21.
- Oracle: `content_interactables_switch` passes (3 tests, 24 entries, 0 mismatches, 4000 cases each).
- Mutation (`scripts/gen_mutants.py` → `scripts/mutants.toml`; 139 mutants, the last three appended after round 1): round 1 `w2-0001` 133 caught, 2 caught-unit, 1 survived (the swapped hooks of the toggle table, whose targets named the table's entry only);
  final round `w2-0002` (the source hash of the result = the source hash of the final tree: yes): **136 caught, 2 caught-unit, 1 survived**. The 3 not caught are the originals `tt-swap` (survived), `tp-hook` and `tr-hook` (caught by the unit test of the tables); each has an appended copy
  (`tt-swap-b`, `tp-hook-b`, `tr-hook-b`: the hooks' entries are targets too) that the oracle catches (`h4`, `h7`, `h6`). No equivalent mutant.
- `cargo fmt --check` (both repos), `clippy -D warnings` (`bt_game_content`, `bt_game`, `port_tests`), `RUSTDOCFLAGS="-D warnings" cargo doc` (both), `lint_port.py` (0 findings), `check_mapping.py tree` (0 problems), `gen_world_forwarding.py --check`: clean.
