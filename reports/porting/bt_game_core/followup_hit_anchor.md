# Follow-up A10: the hit-sphere anchor as a data call, the last clockwork seam gone (wave 4d)

Worker w3 (W4_P03), author's go 2026-12-17. Brief: `claude-workspace/wave4/coord/4d/msg_fu-hit-anchor.txt`. On main 8fcd4c4 / runner e9e9562. No git was used; nothing is committed.

## What changed

- `first_person/combat.rs`: `CombatServices::set_hit_sphere_anchor` is gone. `install_hit_spheres` and `remove_hit_spheres` call `HitSpheres::set_anchor` (`func_8009E4E0`) on the player's block. `HitSpheres` was already the data owner: no function was missing there, nothing was edited in it.
- `first_person.rs`: `set_dash_phase` (phase 2) sets the third sphere's anchor with `set_anchor`; `FirstPersonRestServices::enter_clockwork_session` is gone and `clockwork_enter` / `detonate_enter` call `clockwork_kazooie::states::enter_clockwork_session` directly (bound `ClockworkSessionBounds`, as the other session functions since 461). This was the last clockwork seam of the first person.
- Test worlds: the `set_hit_sphere_anchor` impl is gone from the first_person_combat_rest adapter and `state_hook_world.rs` (local hunk), the `enter_clockwork_session` impl from the first_person_part2 adapter and `state_hook_world.rs` (local hunk). `framework_stubs.rs` / `test_stubs.rs` are **not** touched: their `enter_clockwork_session` entry belongs to `TransformationsWorld` (transformations.rs:46), another trait whose method still exists; only `FirstPersonRestServices`' own method went.

## Specs (nine first_person specs, `player/states/`)

`func_8009E4E0` is real in every function that reached it (52 function entries): its stub entry is dropped, it is added to `allow`, the player layouts of those functions (`Player`, `PlayerRest`, `PlayerKaz`, `PlayerKazPop`) have the spheres pointer (+0x114 -> `HitSpheres`) where they had none, and the file has the `HitSpheres` layout. In `first_person_drone_clockwork.toml`, `clockwork_enter` and `detonate_enter` also got the real `bsbabykaz_entrypoint_4` merged (its stubs and allow list, overlays unchanged; layouts `PlayerRest`, `PlayerKazRest`, `Ck*`).

| spec | functions with the real `func_8009E4E0` | layouts that gained the spheres pointer | adapter (loads and stores the spheres) | test binary run |
|---|---|---|---|---|
| first_person_combat_rest | `install_hit_spheres`, `remove_hit_spheres` | `Player` (+ its own `HitSpheres` already there) | combat_rest (`load_anchors`/`store_anchors`) | actors_player_states_first_person_combat_rest |
| first_person_session | enter/leave session | `Player` | states (`load_player`/`store_player`) | actors_player_states_first_person_states |
| first_person_dash_walk | 9 (dash, idle, walk, `set_dash_phase`, `end_dash_blocked`, exits) | `Player` | states | ..._states |
| first_person_fire | 9 | `Player` | states | ..._states |
| first_person_interrupt | `answer_first_person_interrupt` | `Player` | states | ..._states |
| first_person_die | 4 | `Player` | part2 (through states' `load_player`) | actors_player_states_first_person_part2 |
| first_person_raise | 9 | `Player` | part2 | ..._part2 |
| first_person_rest | 5 | `Player`, `PlayerRest` | part2 | ..._part2 |
| first_person_drone_clockwork | 11, with the merged `bsbabykaz_entrypoint_4` in `clockwork_enter`, `detonate_enter` | `Player` (`PlayerKaz`, `PlayerKazPop` had it) | part2 (+ the clockwork adapter's session blocks) | ..._part2 |

Adapter code is in `actors_player_states_first_person_combat_rest.rs` (`load_anchors`, `store_anchors`, `anchor_word_of`, `use_anchor_word`, shared with the states and part2 adapters; no other file is new), plus `actors_player_states_first_person_states.rs` (call sites, candidate), `actors_player_states_first_person_part2.rs` (`SESSION_BLOCKS` also for `func_80806E0C_bsfirstp`, the anchors after the session blocks' store, candidate). The scripts that regenerate the specs are in w3/scratch (`hit_specs.py`, `merge_generic.py` with `cfg_dc.json`, `regen_dc.sh`).

### Domain changes

- **Anchor words**: the six callback words of `HitSpheres` (`anchor0..2`, `saved_anchor0..2`) were `u32 range [0,0]` in the copies in the first_person specs; they are now `fn`, `nullable`, `one_of = ["_bsfirstp_entrypoint_13"]`. Without it no function that removes or keeps an anchor could be seen (the first mutation round left 11 survivors for this reason; they were caught after the change).
- **State table** in `clockwork_enter` / `detonate_enter` (merged layout `CkStateMachine`): `previous`, `current`, `next` are 0..400 instead of 0..512 (the table has 401 rows; the original reads the trait of a row beyond it, the port panics on it; the other clockwork functions already had this domain).

### Anchor word mapping (a stated limit)

The original writes the address (an `fn` token in a case) of `_bsfirstp_entrypoint_13` or 0; the port holds `Option<fn>`. The adapter maps a case word != 0 to `Some(loaded_anchor::<W, I>)` (one function per word, so a saved sphere moving to a live one is followed), writes back 0 for `None`, the case's own word for an anchor that came from the case, and the `fn` token of `_bsfirstp_entrypoint_13` for any other anchor. The comparison therefore sees **whether** an anchor is set (and that an untouched one stays untouched), not **which Rust function** it is. There is only one anchor function in the first person (`hit_sphere_anchor`), so this is faithful. The clockwork adapter's own `write_sphere` writes 0/1 into the word; part2 writes the first person's words after it.

## Oracle runs

11 oracle tickets (w3-o0001 .. w3-o0011); the failed ones were fixes of the specs' domains and of the adapter (clockwork_enter's state table, the anchor words). Final state, all green on the final tree: combat_rest, states, part2 (o0010), aim, camera, movement, viewmodel_rest, actors_player_first_person, actors_player_first_person_rest, state_hook (o0011; they share `load_player` or the world with the changed files). Unit tests: `cargo test -p bt_game_core --lib first_person` 121 passed, clockwork 2 passed.

## Mutation

Job file `w3/scripts/mutants.toml` (`scratch/gen_mutants_a10.py`, frozen, appended: 3 compiling copies of the first round's build-error mutants, then the `-eq` copies). Mutants on every changed body: `install_hit_spheres`, `remove_hit_spheres`, `set_dash_phase`, `clockwork_enter`, `detonate_enter`, each aimed at the binary that reaches it (combat_rest, states, part2). Final round on one unchanged tree (both tickets "source hash of the result = source hash of the final tree: yes"):

| ticket | mutants | caught | other |
|---|---|---|---|
| w3-0002 | 71 | 57 | 3 build-error (swaps with a borrow conflict; the compiling copies `ckenter-c-draw-mode-first`, `dashphase-c-reaction-first`, `install-c-lean-first` are in the same ticket), 11 survivors |
| w3-0003 | 11 | 0 | 11 expected-equivalent (the survivors as `-eq` copies) |

The 11 survivors are equivalent: ten swaps/hoists of independent statements (a stub call against member writes, two fields of the memory, the animation controller against the clockwork session's blocks) and `install-range-long` (the loop also anchors the third sphere and the next statement clears it). The reason of each is in the job file (`reason`). Round one (w3-0001, before the anchor domain was widened) is not part of the final round.
