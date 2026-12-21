# Findings report: `bt_game_content::interactables::door` the rest of `ch/doormake.c` (wave 5, unit `5a-1 door`)

The nine functions of `overlays/ch/doormake.c` that K0b left (plan `plans/5a/g1/door.md`): the entrypoints `_0`, `_1`, `_2`, `_4`, `_7`, `_9`, `_10`, `_11`, `_12`. With them `doormake.c` stands at **16 of 16 ported** (K0b: `_3`, `_5`, `_6`, `_8`,
`func_80800000`, `func_808000B8`, `func_808008C4`), `ch/door.c` at 14 of 14 (K0b). `rest_fns.py` reports 0 open for the plan. All nine live in `crates/bt-game-content/src/interactables/door/build.rs`; no new type, no new services trait (the library's
`DoorWorld` bundle is the bound of every function, as for K0b's seven).

## Functions

| Original | Rust (`door::build`) | What it does |
|---|---|---|
| `chdoormake_entrypoint_0` | `make_yaw` | a door that turns about the yaw: open yaw = the actor's yaw plus the angle, whole degrees |
| `chdoormake_entrypoint_1` | `make_pitch` | as `make_yaw` on the actor's pitch |
| `chdoormake_entrypoint_2` | `make_rolling` | a door that slides as `make_sliding` and rolls on the way (roll in 1/256 degree from the distance on the scaled model's circumference) |
| `chdoormake_entrypoint_4` | `make_fading` | a door that fades away when it opens (an open door is invisible and no longer fades) |
| `chdoormake_entrypoint_7` | `set_close_delay` | the seconds before the door closes, in ticks (`to_ticks`) |
| `chdoormake_entrypoint_9` | `set_event` | gives an event record (0 opening, 1 closing) its camera shot and the shot's options, arms it and clears the shown flag |
| `chdoormake_entrypoint_10` | `set_event_flag` | the flag that says an event's shot was shown; the record keeps its low fifteen bits (`SHOWN_FLAG_MASK`, helper `shown_flag_bits`) |
| `chdoormake_entrypoint_11` | `set_event_mark` | the mark of the event's shot the door waits for, in seconds (ticks) |
| `chdoormake_entrypoint_12` | `set_event_cutscene` | the cutscene whose running step starts the event's motion |

Oracle: `door_turn.toml` (`_0`, `_1`, `_2`, `_4`; overlays `chdoormake` and `subaddiefade`) and `door_make.toml` (`_7`, `_9`, `_10`, `_11`, `_12` next to K0b's `_5`, `_6`, `_8`), adapter `content_interactables_door.rs` (`SPEC_TURN`, `SPEC_MAKE`), the case world `content_interactables_door_world.rs`.
1500 cases per entry, 0 traps, 0 mismatches (33 functions in the door adapter's last run, `w3-o0024`). Mapping: `ch/doormake.c` -> `ported` (`integration/mapping.toml`).

## Shape

- The nine are free functions over `DoorWorld` as K0b's seven. They read and write the door's block (`block_mut::<W, Door>`); a door whose actor has no block does nothing (as the original), documented under `# Panics` / the item docs.
- **Services (rules 19, 19a): none added.** Every callee of the nine is the library's own (the framework's blocks, the actor's position, the game flags, the maths) or a kit call the oracle lets run (`subaddiefade:*` of `make_fading`, `sqrtf`, `func_800136D0` of the angle maths). Hence **no row** in the services table, no stand-in for the regeneration, no `<Module>Data` type (the doors' data is the 0x48-byte `Door` block of K0b).
- Regeneration: `gen_world_forwarding.py --check` passes; no file changed for this unit.

## Differences from the plan, equivalence decisions

- **\[D\] The event's shown flag keeps fifteen bits.** `set_event_flag` stores the flag `& 0x7FFF`; the helper `shown_flag_bits` carries it and the unit test `an_event_keeps_fifteen_bits_of_its_shown_flag` pins it (0x7FFF stays, 0x8000 becomes 0, 0xFFFF becomes 0x7FFF): the specification's flag draws stay below 0x8000 (real flag ids do), so the oracle cannot see the mask. Two mutants of the mask (`d-event-flag-mask`, `d-event-mask-const`) survived the oracle in the first round and are caught by this unit test.
- **\[E\] `b10`** (B-10: the console flushes subnormals, the port does not) on `make_yaw`, `make_pitch` and `make_rolling` (`door_turn.toml`): inputs just above the smallest normal float are not drawn (the angle goes through the original's float-to-int conversion). The door only sees whole-degree angles.
- **\[E\] Allow list of `door_turn.toml`**: `func_800136D0` (the angle conversion; `func_800136E4` is a label in the middle of it and no symbol), `sqrtf`, `subaddiefade:*` (overlay `subaddiefade` loaded).
- **\[D\] D-W5-17 stays OPEN for the door variants.** The doors' placement variants outside those the ROM places are unverified (the placement test was deleted: a repo test must not print ROM values); the two panics live in the temple's report (`targitzan_temple.md`) with the same line, which also names fire_torch's glow ids 0x2A7, 0x2A8, 0x2A9 and 0x2AC (they panic in `fire_torch` until the same walk checks them).

## Narrowed domains \[A\]

As K0b: block `flag` -1..2500; delays and moves in whole seconds drawn 0..3; angles in whole degrees; the event row's cutscene and sound ids 0..3 so that coincidences happen; kind state 1..6.

## Coverage gaps

- The PUSHES_OUT branch of the door (`options & 0x10000`) stays as in K0b (D-W5-45): not run, pinned to 0.
- No pinned kit calls of this unit (rule 20): `make_fading` runs `subaddiefade` for real.

## Declarations added

`integration/mapping.toml` (`ch/doormake.c`, `ported`; the unit's block also carries the temple's seven TUs), no new types, no `lib_rs` line of its own (`content_interactables_door` exists since K0b), no deviation row of its own. Edits outside the unit's files: none for the door itself (`door/build.rs` only); the oracle crate's `content_interactables_door.rs` and
`content_interactables_door_world.rs` carry the adapter entries of the nine.

**`MODULES` entries:** no new ones (`content_interactables_door_make` with `SPEC_MAKE` and `content_interactables_door_turn` with `SPEC_TURN` exist in the worker's `port_tests/src/lib.rs`).

## Tests and checks

- Oracle: with the temple (27 runs in all, `w3-o0001` to `w3-o0027`); the door's last run `w3-o0024`, 33 functions, 0 mismatches.
- Unit test `an_event_keeps_fifteen_bits_of_its_shown_flag` (`interactables::door::build::tests`); `bt_game_content --lib interactables::` is green.
- Mutation: the door's 74 mutants (`d-`) ran with the temple's; the numbers (final rounds `w3-0006`, `w3-0007`, source hash `c538dc23c688`, all caught, the two shown-flag mutants by the unit test, 0 survivors) are in `targitzan_temple.md`. First round `w3-0001`: 71 caught, 2 survivors (closed by `shown_flag_bits` and the unit test), 1 build error (`d-preset-loop`, rewritten in place).
- Lints: `cargo clippy --workspace --all-targets -- -D warnings`, `cargo fmt --check`, `cargo doc -D warnings` in both repositories, `gen_world_forwarding.py --check`, `check_mapping.py tree` (0 problems), `rest_fns.py` 0 open.
- Gate: `gate_full.sh 3 --no-stamp`, see the final message.
