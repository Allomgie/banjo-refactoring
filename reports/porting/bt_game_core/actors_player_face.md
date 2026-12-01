# Port report: `actors::player` — plan `g5/face` (wave 4c step K0-c)

Worker w2. Status: **ported (5 of 6)**. Functions of this step: 6.

## Functions: cases, traps, mismatches, fix

| Original | Rust item | Cases | Traps (expected panics) | Mismatches | Fix |
|---|---|---|---|---|---|
| `func_80095124` | `EyeBlink::close_to_idle` | 440 | – | 0 | – |
| `func_8009518C` | `EyeBlink::open` | 440 | – | 0 | – |
| `func_800A0D14` | `Appearance::set_expression_after` | 466 | – | 0 | – |
| `func_800A0D68` | `Appearance::set_banjo_alone` | 408 | – | 0 | – |
| `func_800A0DB8` | `Appearance::set_feet` | 408 | – | 0 | – |

Traps are the stop points of the plan (panics of the port where the original reads beside a block); every trap case is compared with the original's outcome. Undefined results: none.

### Deferred

| Original | Planned Rust item | Waits for |
|---|---|---|
| `func_800A0714` | `apply_part_selectors(world, player, model_id)` | a whole `Player<W>` (K0-E) |

Each row has an entry in `integration/deferred.toml` (`waits_for_step`).

## Deviations from the plan

- The functions sit in two translation units (`core2/1E6E870.c` and `core2/1E79FD0.c`) and a specification has one `tu`, so there are two specifications: `face.toml` (the eyelids) and `face_appearance.toml` (the appearance setters).
- `EyeBlink::close_to_idle` and `open` take the channel as `i32` and panic beyond 0 to 3 (see glitch candidates); the plan leaves the channel's type open.

## C lookups

None needed.

## Glitch candidates and narrowed domains

`func_80095124`, `func_8009518C`: the channel indexes the four eyelid channels of 8 bytes with no test; a channel beyond 0 to 3 (also a negative one) writes beside the block. The port panics with "EyeBlink::close_to_idle: the channel N is not one of the four channels (0 to 3)" and the same for `open` (DEVIATIONS row in `integration/deviations.md`, unit tests). The oracle draws the channel 0 to 3.

## Declarations added or missing

None missing.

## Deferred entries closed

None: the plan names no entry of `mapping/deferred.toml` for these functions.

## Gate and oracle runs

- `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` (unit tests of the touched modules green), `python3 -B tools/lint_port.py` (0 findings), `python3 -B tools/check_mapping.py tree` and `coverage` (0 problems), `python3 -B tools/spec_skeleton.py --check` on every specification of this step (0 TODO markers), `cargo doc --no-deps -p bt_game_core` with `RUSTDOCFLAGS=-D warnings` (clean).
- Runner: `cargo fmt`, `cargo clippy --release --all-targets -- -D warnings` (one lint, `unnecessary_lazy_evaluations` in the shoes adapter, fixed), `cargo test --release -p port_tests --test <adapter> -- --nocapture`: pass, 0 mismatches in every row above.
- The whole suite (`gate_full.sh 2 --no-stamp`) and the mutation job run once for all 12 plans of this step (K0-c); their results are in the final answer to the coordinator (mutation round 1: ticket w2-0001, 90 mutants, 90 caught by the oracle, `mut/w2-0001/result.md`).
- No rustc ICE occurred.

## Wave 4c step K0-G

`func_800A0714` is ported as `face::apply_part_selectors` (625 cases, 0 traps, 0 mismatches, `face_parts.toml`; `allow` names `func_800F1214`). The tables `D_80119250` and `D_80119254` are `AppearanceData::pane_parts` (`PaneParts`, a declaration added by this step). Glitch candidate: a pane beyond the four (the port panics, "apply_part_selectors: the pane N is beside the table"); pane domain 0 to 3. Details: `actors_player_k0g_4c.md`.

## Wave 4c step K1a

Four functions of `appearance/face.rs`: `EyeBlink::close_eyes`, `EyeBlink::open_eyes`, `Appearance::set_expression` and `apply_appearance`. Specifications: entries added to `face.toml`, `face_appearance.toml` and `face_parts.toml` (its `PlayerState` layout gained the model block at +0x50 and a new `ModelBlock`); adapter `actors_player_face.rs` extended.

| Original | Rust item | Cases | Traps | Mismatches |
|---|---|---|---|---|
| `func_8009514C` | `EyeBlink::close_eyes` | 400 | 0 | 0 |
| `func_800951B4` | `EyeBlink::open_eyes` | 400 | 0 | 0 |
| `func_800A0CF4` | `Appearance::set_expression` | 406 | 0 | 0 |
| `func_800A06E8` | `apply_appearance` | 600 | 0 | 0 |

### Deviations from the plan

None. The callees (`func_80095124`, `func_8009518C`, `func_800A0D14`, `func_800A0714`, `func_80092B80`) run for real in the oracle.

### C lookups

The four bodies.

### Glitch candidates and narrowed domains

`apply_appearance` panics as `apply_part_selectors` (pane beside the table); the specification draws only the models the function knows plus a few others.

### Declarations added or missing

None.

## Wave 4c rest

Worker w3. The rest of `g5/face`: 30 functions (1992 bytes) of `core2/1E6A190.c`, `core2/1E6E870.c` and `core2/1E79FD0.c`; with the 10 functions already on main, every function of the three translation units is ported or dropped (the three size functions `func_800908A0`, `func_80094F80`, `func_800A06E0`, D-20). 30 of 30 units done. All new items are in `appearance/face.rs`, each with `#[doc(alias)]`.

### Functions: cases, traps, mismatches

| Original | Rust item | Cases | Traps | Mismatches |
|---|---|---|---|---|
| `func_800908F0` | `set_sequence_mode` | 508 | – | 0 |
| `func_80090938` | `init_face_sequence` | 500 | – | 0 |
| `func_8009097C` (+ `func_800908A8`) | `start_sequence` | 503 | – | 0 |
| `func_800909CC`, `func_800909EC`, `func_80090A0C` | `start_sequence` (IDLE, ONCE, DOUBLE) | 500 each | – | 0 |
| `func_80090A2C` | `stop_sequence` | 500 | – | 0 |
| `func_80090A4C` | `update_face_sequence` | 500 + 500 (sequence 1) + 500 (sequence 2) | – | 0 |
| `func_80094F88` | `Appearance::eyelid` | 507 | – | 0 |
| `func_80095004` | `Appearance::set_eyelid` | 570 | – | 0 |
| `func_80095068` | `init_eyelids` | 500 | – | 0 |
| `func_800950FC` | `EyeBlink::close` | 540 | – | 0 |
| `func_800951F4` | `update_eyelids` | 500 + 500 (`face_eyelids_edge.toml`) | – | 0 |
| `func_800A0C20` | `Appearance::expression` | 500 | – | 0 |
| `func_800A0C2C`, `func_800A0C38` | `Appearance::eyelid_of` | 500 each | – | 0 |
| `func_800A0D74`, `func_800A0D84` | `Appearance::set_eyelid_of` | 509 each | – | 0 |
| `func_800A0C44` | `Appearance::reset` | 500 | – | 0 |
| `func_800A0CD0`, `CDC`, `CE8`, `D94`, `DA0`, `DAC`, `DC4`, `DD0` | `set_pack_shown`, `set_beak_pose`, `set_leg_pose`, `set_first_person_part`, `set_casting_hands`, `set_idle_hands`, `set_torpedo_pose`, `set_long_legs` | 508 each | – | 0 |
| `func_800A0D44` | `Appearance::set_expression_soon` | 506 | – | 0 |
| `func_800A0DDC` | `update_appearance` | 500 | – | 0 |

No traps: the panicking domains (a sequence beyond 0 to 2, a channel beyond 0 to 3 in `EyeBlink::close`) are not drawn (the original reads or writes beside the data); they are glitch candidates below. Undefined results: none. `Appearance::count_down` is the body of `update_appearance` after the delta is read; it has unit tests.

Specifications (generated by `scripts/gen_face_specs.py`): `face_sequence.toml`, `face_sequence_seq1.toml`, `face_sequence_seq2.toml` (the update on the two long tables), `face_eyelids.toml`, `face_eyelids_edge.toml` (focus: closing sum exactly 1, from the survivors of mutation round 1), `face_appearance_rest.toml`. The ROM tables `D_80117D80`, `D_80117CFC`, `D_80117CC0` are drawn as state blocks (entries of wait, channel, close time; the last entry ends with channel 4; the waits of the entries after the first are at least 0.01 so the walk ends); `D_8012C760` is the frame time. All callees run for real (`allow`): the world of the adapter (`FaceWorld`) has no stubs.

### Deviations from the plan

- `Appearance::reset` (`func_800A0C44`): the plan's C11 says it clears the whole block; the original calls the setters for the expression (with its delay and pending expression), the leg and beak poses, both eyelids, the feet (1), the long legs, the pack (1) and the torpedo pose only, so the hands, the first-person part and the lone-Banjo byte stay. The port follows the C; the oracle compares the whole block.
- `Appearance::eyelid_of` / `set_eyelid_of` take the channel as `usize` (0 or 1, a panic beyond), each carrying the aliases of its two originals.
- Free functions take `PlayerSlot` and a world with `PlayersState` (+ `EngineWorld` for the three updates, which read `frame_time().delta()`); `EngineWorldAdditions` of the plan is not needed.

### C lookups

- Assembly (`objdump` of `func_800A0C20`): the load is `lbu`, so the expression is unsigned. Of `func_80090938`, `func_8009097C`, `func_800908F0`: the sequence, entry and mode stores are `sb` (bytes), the timer `swc1`. The C12 selector order (plan §12) is already on main and not touched.
- The C of the three translation units was read for every function.

### Glitch candidates and narrowed domains

- `func_8009097C` / `func_800908A8`: a sequence beyond 0 to 2 (NULL read in the original): the port panics; the wrappers pass literals. Row in `integration/deviations.md`.
- `func_80090A4C`: an entry beyond the table's end entry reads beside the table; the port panics; the domain keeps `entry + 1` inside the table (D80: 0..1, CC0: 0..3, CFC: 0..9 in the focus specs).
- `func_800950FC`: a channel beyond 0 to 3 writes beside the block (as `close_to_idle`, `open`; existing row); the domain is 0 to 3.
- `func_80094F88` / `func_80095004`: any channel is defined (channels beyond 1 read 0 and store nothing); drawn from -1 to 5.
- The waits of the drawn tables after the first entry are at least 0.01 (zero waits in a cycle would loop forever in the original too); the first wait may be 0.
- Durations of 0 in the eyelid update are drawn (division by 0): no mismatch.

### Declarations added

None: the port uses `OptionalComponent::FaceSequence`, `ComponentSwitches::set`, `EngineWorld::frame_time` and `BlinkTables` of main. No deferred entry opened or closed.

### Helpers

None: no new port_tests module (the adapter `actors_player_face.rs` is extended; its `SPECS` lists nine specifications).

### Gate and oracle runs

- Oracle runs: 2 (w3-o0001 and w3-o0002 after the focus spec was added, both 0 mismatches). Clippy, fmt and unit tests (8 in `appearance::face`) green; no rustc ICE.
- The final gate and the mutation rounds are in the final answer to the coordinator.
