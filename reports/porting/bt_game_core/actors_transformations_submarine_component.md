# Findings: bt_game_core::actors::transformations::submarine::component (from overlays/ba/sub.c; plan `4d/t3/submarine_component`)

Wave 4d, unit `t3/submarine_component`. Worker w2, branch `port/w4d-t3-submarine-component`, runner branch
`worker/w4d-t3-submarine-component`. The 23 functions (3048 bytes) of `overlays/ba/sub.c` (overlay `basub`) that work on the
player's submarine block (+0x130, 0x6C bytes). The torpedo (U6), the sonar ping (U7) and the submarine's states (U4) are not on main.

## What is ported

Module `crates/bt-game-core/src/actors/transformations/submarine/component.rs`; every function carries its `#[doc(alias)]`.
`basub_entrypoint_0` (the size) is dropped (D-20); `SubmarineForm` carries its alias. No function carried an alias on main.

| Original | Rust | Cases | Mismatches | Traps and notes |
|---|---|---|---|---|
| `func_80800008_basub` | `set_burst_state` | 400 | 0 | states 0..3 and 255; READY from FIRING, FIRING from READY and from others |
| `func_808000CC_basub` | `reset_burst` | 400 | 0 | |
| `func_80800110_basub` | `update_burst` | 400 | 0 | timers around the time step, both states, queue window |
| `func_80800254_basub` | `SubmarineForm::track_torpedo` | 400 | 0 | torpedo word from the list in 3 of 4 cases |
| `func_80800358_basub` | `SubmarineForm::untrack_torpedo` | 400 | 0 | doubled words |
| `func_80800458_basub` | `message_torpedoes` | 400 | 0 | slot word as argument |
| `func_808004C8_basub` | `SubmarineForm::clear_torpedoes` | 400 | 0 | |
| `basub_entrypoint_1` | `detonate_torpedoes` | 400 | 0 | |
| `basub_entrypoint_2` | `SubmarineForm::boost_speed` | 400 | 0 | |
| `basub_entrypoint_3` | `SubmarineForm::start_boost` | 400 | 0 | |
| `basub_entrypoint_4` | `spawn_ping_later` | 400 | 0 | |
| `basub_entrypoint_5` | `ping` | 400 | 0 | |
| `basub_entrypoint_6` | `torpedo_gone` | 400 | 0 | [D] int without return |
| `basub_entrypoint_7` | `fire_torpedo` | 400 | 0 | muzzle zero, minus zero, tiny, far; shown byte 0,1,2,255 |
| `basub_entrypoint_8` | `SubmarineForm::queue_torpedo` | 400 | 0 | count+queued around 9, 10 |
| `func_80800834_basub` | `launch_torpedo` | 400 | 0 | |
| `basub_entrypoint_9` | `leave_submarine_form` | 400 | 0 | |
| `basub_entrypoint_10` | `enter_submarine_form` | 400 | 0 | |
| `basub_entrypoint_11` | `SubmarineForm::set_engine_pitch` | 400 | 0 | |
| `basub_entrypoint_12` | `SubmarineForm::set_fin_target` | 400 | 0 | [D] int without return |
| `basub_entrypoint_13` | `SubmarineForm::set_propeller_speed` | 400 | 0 | |
| `basub_entrypoint_14` | `update_submarine_form` | 400 | 0 | |
| `basub_entrypoint_15` | `SubmarineForm::set_torpedo_mode` | 400 | 0 | [D] int without return; any int is a bool |

No float traps in any entry.

## Design decisions

- **Narrow trait `SubmarineServices: PlayersState`** (rule 12) instead of the plan's `SubmarineFormBounds`: one method per callee of
  the original, as the bee's `StingServices`. U6 `spawn_torpedo` and U7 `spawn_sonar_ping` are methods of it (no deferred entry).
- `defer_call(hook, words: &[u32])` serves both hooks (ping: one word, fire: two); hooks have the `DeferredHook` signature (`&[u32]`).
- `set_burst_state`, `reset_burst` and `launch_torpedo` are `pub` (the plan had them private) because they are entries of the spec.
- Bone overrides are three methods (`bone_overrides`, `set_bone_override_weight`, `rotate_bone`); the wobble calls are `clear_wobble`
  and `stop_wobble` services, so that the oracle sees the call.
- New `Message::OWNER_GONE` (0x2C) in `messages.rs`. No constant for 0x78 (the original's case is an empty `break`).
  `roster.rs` has a private `CLOCKWORK_RECALLED = Message(0x2C)`: same value, left alone.
- `message_torpedoes` reads each slot when its turn comes: a torpedo's reply (`torpedo_gone`) can empty a later slot (unit test).
- The torpedo's word is a marker (slot + 1); the oracle's lists hold words 1 to 255.

## Verification

- Specification `verification/specs/bt_game_core/actors/transformations/submarine/basub.toml` (`overlays = ["basub"]`, plural,
  because the hooks' addresses are overlay stubs), `snapshot`, 400 cases per function. Real: the roster look-up, the muzzle bone
  and the model byte, the vector, countdown and approach helpers, the time step. Stubs: everything else.
- Adapter `port_tests/src/actors_transformations_submarine_component.rs`, oracle test `port_tests/tests/...`; the test's populate
  step draws the block (the harness does not draw blocks a struct points to), the model's byte and the muzzle's bone.
- **Oracle runs: 3** (build error, 244 mismatches in `_14` for the missing `allow` of `func_800F13F0`/`func_800F0E00`, green).
  **Gate runs: 1 so far green** (the final one follows the last edit). Unit tests: 50.

## Deviations from the plan

- The narrow trait, the `&[u32]` words, the public three functions, the bone-override and wobble methods (above).
- `torpedo_gone` takes the player's slot from its `argument` as the original does.

## C lookups

- All of `sub.c` read. Field order of the block taken from the C's struct views (+0x54 timer, +0x58 window, +0x5C shots, +0x5D state,
  +0x5E queued, +0x5F size, +0x60 delay, +0x64 interval). `message_torpedoes` passes the player's +0x184 word, not the index.
- `fire_torpedo`'s `found` is the int the muzzle call returns [D]; as the bee, the port tests the vector for a nonzero component.

## Findings

- Glitch candidates (panics, DEVIATIONS rows): "submarine: the deferred ping finds no player in the slot n", "...the deferred
  torpedo finds no player in the slot n", "...a torpedo's owner is gone, no player in the slot n", "...the player's model has no
  bone overrides".
- Narrowed domains: untrack/track take a torpedo of 1 to 255 (the original's untrack of 0 would match an empty slot; no caller);
  `set_burst_state`'s state is a byte (the original's int switch would take 256+ as default and store the low byte).
- B-10 row for `fire_torpedo` (vector helpers).

## Changes to code on main and why

- `actors/framework/messages.rs`: `OWNER_GONE`. `submarine/component.rs` replaces the K0-D declaration (fields unchanged).

## Fragments

`integration/mapping.toml` (`overlays/ba/sub.c` ported), `types.toml` (`SubmarineForm`, `TorpedoBurst`), `deviations.md` (4 rows),
`deviations_sec5.md` (1 row), `lib_rs.txt`.

## Helpers

None: the new port_tests module has `pub const SPEC`.

## The mutation check

`scripts/make_mutants.py`: 250 mutants over every non-test line (comparisons, arithmetic, constants, conditions, removed calls,
identifier swaps of burst states, messages and sounds, and multi-line statements). 
- Round 1 (w2-0001, 250 mutants, `result.md` in `workers/w2/mut/w2-0001/`): 229 caught, 1 caught-unit (the snapshot of the list
  in `message_torpedoes`), 20 survived. All 20 are equivalent (`expect = "equivalent"`, reasons in `scripts/equiv.json`):
  - s022 `*slot = Default::default()` in `untrack_torpedo`, s025 `torpedoes = Default::default()` and s027 `torpedo_count =
    Default::default()` in `clear_torpedoes`: `None` and 0 are the values assigned.
  - s060 (`set_burst_state`), s076, s078, s080 (`reset_burst`), s093 (`update_burst`): `queued`, `queue_window` and `burst_timer`
    `= Default::default()` is `= 0`, the value assigned.
  - s082 `burst_state = Default::default()` is `TorpedoBurst(0)`, the value assigned; s081 `TorpedoBurst(1)`: `set_burst_state(READY)`
    follows at once and only a FIRING state has an effect there.
  - s168, s170, s171, s177, s178, s180, s182, s184 (`enter_submarine_form`): the field is assigned 0 and `Default` is 0; for
    `boost_left` and `fin_angle` the source is the field just set to 0.
  - s231 `engine_source = SourceId::default()`: `SourceId(0)` is `NONE`.
  - s239 swaps `stop_wobble` and `reset_burst`: `reset_burst` makes no service call from state 0.
- The final ticket (the equivalents re-run with `--only`) and its hash line are in the final message.
