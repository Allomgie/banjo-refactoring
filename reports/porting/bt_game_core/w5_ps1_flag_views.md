## Findings: bt_game_core::actors::framework::{flags, markers, messages} (wave 5, layer 5a, pre-step PS-1: flag accessors and shared names)

A follow-up of wave 5, not a plan unit: no original is ported, no behaviour changes, no mapping status changes
(`DECISIONS_5A_DRAFT.md` §3 items 1 to 4, §4; decisions D-W5-8 to D-W5-11). It gives the five 5a groups one home for the
neutral views of the actor flag words, so that four porters do not edit `flags.rs` and `markers.rs` side by side.

### What changed

| Item | Where | Decision |
|---|---|---|
| `LifecycleFlags::kind_latch` / `set_kind_latch` (bit 20), `kind_latch_2` / `set_kind_latch_2` (bit 19) | `flags.rs` | D-W5-8 |
| `ambient_alternate`, `loop_volume_raised` (and setters) removed from `flags.rs`; now private views of the kinds that own them: floor smoke `hisses` / `set_hisses` (bit 20), waterfall `without_drops` / `set_without_drops` (bit 20) and `loop_volume_raised` / `set_loop_volume_raised` (bit 19) | `subsystems/effects/floor_smoke.rs`, `waterfall.rs` (their test: `ambient_kit_tests.rs`) | D-W5-8 |
| `ActorIds::kind_value` / `set_kind_value` (bits 8 to 0) | `flags.rs` | D-W5-9 |
| `PresentationFlags::kind_index` / `set_kind_index` (bits 23 to 20), `presentation_bit_2` / `set_presentation_bit_2` (bit 2) | `flags.rs` | D-W5-9 |
| `LifecycleFlags::lifecycle_bit_24` / `set_lifecycle_bit_24`, `set_controller` (bits 28 and 27; the reader `controller` was there) | `flags.rs` | D-W5-9 |
| `BehaviourFlags::kind_behaviour_bit_29` / `set_kind_behaviour_bit_29` | `flags.rs` | D-W5-9 |
| `MarkerPacked::marker_bit_12` / `marker_bit_13` with setters (bits 12 and 13 of the word at +0x28) | `markers.rs` | D-W5-9 |
| `Marker::contact_kind` / `set_contact_kind` (bits 4 to 1 of `flags` = bits 20 to 17 of the word at +0x18) | `markers.rs` | D-W5-9 |
| `Message::SHOT_END` (0x0B); `pod.rs`'s three literals `Message(11)` (one in the code, two in its tests) and `heal.rs`'s local `CANCEL` (and its two test literals) use it | `messages.rs`, `pod.rs`, `heal.rs` | D-W5-10 |
| doc of `Message::STOOD_ON_TALK`: sent every frame to the actor a stable player stands on, argument the player's slot; the name stays | `messages.rs` | D-W5-11 |
| the docs of `BehaviourFlags::kind_latch` and `PresentationFlags::kind_latch` (bit 18) name the lifecycle word's latches, and the doc of `LifecycleFlags::kind_latch` names theirs | `flags.rs` | D-W5-8 |

Every new accessor is documented by its storage (word, bits). The field views use the file's `field_view!` form
(`u32` in and out), the single bits its `bit_view!` form; `set_controller` takes a `usize` like its reader returns.
Bits that a framework decider already names keep their name (territory 17 `cutscene_only`, behaviour 30
`talk_latched`, lifecycle 16 `visible`; D-W5-8). The accessors that now share a bit with an older view of another
module (`PresentationFlags::frozen` and `saved_target_classes` with `presentation_bit_2` and `kind_index`,
`LifecycleFlags::shattered` with `kind_latch`, the path scripts' `set_script_bit_19` with `kind_latch_2`,
`ActorIds::piece_count` and `sparkle_countdown` with `kind_value`) are named in the neutral accessor's doc; the
older views stay as they are (each is a view by meaning in a unit that is ported).

### Findings

- **[E]** The two effects kinds' views are `pub(super)` methods of `LifecycleFlags` in the kind's own file (an
  `impl LifecycleFlags` beside the kind, as `combat.rs`, `paths/script.rs` and the freeze items already do), so the kind
  reads `lifecycle.hisses()` as it read `ambient_alternate()` before; they are visible to the `effects` tests (the one
  unit test of the three views sits in `ambient_kit_tests.rs`) and to no other module. The floor smoke and the waterfall
  got different names because the same bit 20 means different things there ("the hiss is on" against "no drops"), and
  two methods of one type cannot share a name. Equivalent: the same bit is read and written.
- **[E]** (follow-up, coordinator's request) `subsystems/effects/ambient_kit.rs` had its own `kind_value` /
  `set_kind_value` over the same nine bits and their mask. They are removed; their callers (`floor_smoke`,
  `floor_bubbles`, `water_drips`, `cutscene/credits` with `chompas_lunch`, `cutscene/intro/camera`, and the tests of
  `ambient_kit`, `credits` and `intro/camera`) call `actor.ids.kind_value()` / `actor.ids.set_kind_value(v)`: one
  home. Equivalent: the same mask and shift (`ActorIds::kind_value` is bits 8 to 0, tested). No body is new beyond
  the call rewrite, so no mutation round (the accessors' own mutants are in the final round above).
- **[E]** (follow-up) The `rust_notes` of the TUs `floor_smoke` and `waterfall_fx` in `mapping/overlays.toml` name the
  new neutral accessors and the private views instead of `ambient_alternate` / `loop_volume_raised`; nothing else of
  the mapping is touched. The older report `subsystems_effects_ambient_kinds.md` stays as the record of that unit.
- **[Q]** The setters of the new field views (`set_kind_value`, `set_kind_index`) take `u32`, like every `field_view!`
  of the file; 5c-5's D2 wrote `u16`. Later units' plans write `u32::from(..)` at the call.
- **[D]** none; no original was read.

### Verification

No original is ported, so there is no new specification or adapter.

- **Unit tests** (`bt_game_core`, all green): in `flags.rs` the bit tables of the lifecycle, behaviour and
  presentation words list the new views (`lifecycle_bit_24`, `kind_latch`, `kind_latch_2`, `kind_behaviour_bit_29`,
  `presentation_bit_2`, with their setters, which set exactly one bit and clear exactly one bit); new tests for the
  controller setter (all four values, the low two bits of a larger one, the other bits stay), `kind_value`
  (neighbouring fields untouched, the low nine bits), `kind_index` (the high nibble of the byte at +0x79) and for
  `presentation_bit_2` against `clear_deletion_bit`; in `markers.rs` for `contact_kind` (bits 4 to 1, the other bits
  of the flags stay, a larger value is cut to four bits) and for `marker_bit_12` / `marker_bit_13` (bits 12 and 13 of
  the second word, the other bits and each other stay); in `messages.rs` the distinct-ids test lists `SHOT_END`; in
  `ambient_kit_tests.rs` a test for the three views of the effects kinds.
- **Oracle**, first run (`w3-o0001`): `actors_transformations_mumbo_heal` (9 entry lines),
  `subsystems_camera_pod_world` (45), `subsystems_effects_floor_smoke` (5), `subsystems_effects_waterfall` (5): 64 entry
  lines, 0 mismatches. They run on the worker's tree with the new names (heal and pod now match on `SHOT_END`).
  Second run after the follow-up (`w3-o0002`, 2 runs in all): `subsystems_effects_floor_smoke` (5), `subsystems_effects_floor_bubbles` (4),
  `subsystems_effects_water_drips` (6), `subsystems_cutscene_credits` (47), `subsystems_cutscene_intro_camera` (5),
  `subsystems_effects_waterfall` (5): 72 entry lines, 0 mismatches.
- **Lints:** `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` and `RUSTDOCFLAGS=-Dwarnings cargo doc`
  of the port repository green; `cargo fmt --check` of the runner repository green (the runner repository is not
  changed).

### Mutation check

Job file `scripts/mutants.toml` of the worker (77 mutants, generated once by `scripts/gen_ps1_mutants.py`, frozen),
on every changed or new body: the new bit and field views (bit number, shift, width), `set_controller`,
`marker_bit_12` / `marker_bit_13` (get and set), `contact_kind` (get and set), `SHOT_END`'s value, the two users of
`SHOT_END` (`pass_event_to_camera`, `heal_on_message`) and the private views of the floor smoke and the waterfall.
The new accessors have no original, so every one of them is seen by unit tests only (verdict `caught-unit`); the
oracle targets of the touched modules stand beside them (the tool wants one per mutant): `subsystems_effects_floor_smoke`
and `subsystems_effects_waterfall` for `flags.rs`, `subsystems_camera_pod_world` for `markers.rs`, and the matching test
for each user.

First round `w3-0001` (all 77, 2427 s): 50 `caught-unit`, 26 `caught`, 1 `survived`: `ck-set-52`
(`set_contact_kind` without the mask on the value). It was a gap in the unit test (the test started from a flags
word with every high bit already set, so an uncut value changed nothing); closed by a case that starts from 0 with
the value `0xFFFF_FFFA`. That ticket is on the tree before the fix and is not the final one.

**Final round**, on the final tree, in four chunks of one round (the tree did not change between them; every result
says "source hash of the result = source hash of the final tree: yes", `banjo-refactoring/reports/` excluded):

| Ticket | Mutants | `caught` | `caught-unit` | `survived` | `build-error` | `not-applied` |
|---|---:|---:|---:|---:|---:|---:|
| `w3-0002` (flags, effects views, `heal-arm`) | 43 | 23 | 20 | 0 | 0 | 0 |
| `w3-0003` (`mb12-*`, `ck-get-*`) | 14 | 0 | 14 | 0 | 0 | 0 |
| `w3-0004` (`mb13-*`, `ck-set-47` to `51`) | 14 | 0 | 14 | 0 | 0 | 0 |
| `w3-0005` (`ck-set-52` to `54`, `msg-shot-end`, `pod-event-*`) | 6 | 3 | 3 | 0 | 0 | 0 |
| **Total** | **77** | **26** | **51** | **0** | **0** | **0** |

No mutant is `caught-panic`, `timeout`, `expected-equivalent` or `equivalent-caught`.

`caught` (26): `latch-bit-*` (2) and the six `smoke-*` view mutants by `subsystems_effects_floor_smoke`; `latch2-bit-*` (2)
and the twelve `wf-*` view mutants by `subsystems_effects_waterfall`; `heal-arm` by
`actors_transformations_mumbo_heal`; `msg-shot-end`, `pod-event-eq` and `pod-event-other` by
`subsystems_camera_pod_world`. (The unit test of the three effects views, which pins their bits, is not the only
check of them: the oracle sees every one of their mutants.)

`caught-unit` (51), each one a case that only a unit test can see, because the accessor has no original: the new
bit views of `flags.rs` (`lc24-bit-*`, `bh29-bit-*`, `pr2-bit-*`: 6), `set_controller` (`sc-0` to `sc-6`: 7), `kind_value`
and `kind_index` (`kv-*`, `ki-*`: 7), `marker_bit_12` / `marker_bit_13` (`mb12-*`, `mb13-*`: 18) and `contact_kind`
(`ck-get-*`, `ck-set-*`: 13). No `survived`, nothing equivalent to explain.

Cost: a chunk with the `pod` target pays the pod target's baseline (416 s, the original is emulated for every case in
`verify` mode) and each oracle survivor then runs that target again with the stock build (about 7 minutes per wave of
8): the chunks that carry the marker mutants took 1200 to 1300 s each.
