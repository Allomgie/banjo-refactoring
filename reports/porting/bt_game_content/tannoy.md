## Findings: bt_game_content::world::environments::grunty_industries::tannoy (from overlays/ch/mrtannoy.c; wave 5 pre-step PS-2)

PS-2 of layer 5a (D-W5-19, D-W5-20): the shared up-call methods layer 5a needs, with a stub or forwarding body in every
implementor, and the one original `chmrtannoy_entrypoint_0` as `announce`.

| TU | Rust | Functions | Compared | Cases | Traps | Mismatches |
|---|---|---|---|---|---|---|
| `overlays/ch/mrtannoy.c` | `announce` | 1 | 1 | 1 | 0 | 0 |

### The port

`announce<W: TannoyWorld>(world)` plays sound 0x3E9 at pitch 0.75 and volume 0x7FFF (`SoundWorld::play_sound_with_pitch_and_volume`,
`func_800C3FC0`), then queues it 0.2 s later at 0.58 (`CutsceneWorld::play_sound_later`, `func_800C9BB4`). `TannoyWorld` is
`SoundWorld + CutsceneWorld` with a blanket impl. The literals are named private constants. The specification has no input and no
state; both callees are stubs and the log compares order and arguments (one case: nothing varies).

### The new methods (no original, stubs in every implementor)

- `SoundWorld` (13): `set_default_sound`, `set_default_volume`, `set_default_pitch`, `play_sound_list`,
  `play_sound_with_pitch_and_volume`, `play_packed_sound` (`func_800C3F48`), `play_packed_positional_sound` (`func_800C4140`),
  `play_sound_script`, `play_positional_sound_muffled` (`func_800C4208`), `play_positional_sound_muffled_underwater`
  (`func_800C4104`), `set_source_position`, `set_source_audible_range`, `stop_source`.
- `ModelRenderWorld` (2): `set_extra_scale`, `set_fade_color`.
- `subsystems::camera::ViewWorld` (2): `current_view_rotation`, `current_view_sees_sphere`.
- `SessionWorld` (1): `unlock_frontend_entry`.
- Implementors: every one in `bt-game-core` (test worlds, test_stubs) and in `port_tests` got an `unreachable!` stub in its own
  message style (`unimplemented!` where the file uses it), found by a script over all `impl` blocks of the four traits. The port_tests
  macros `unreached_sound_source_methods!` and `unreached_draw_settings_methods!` carry the new methods for the worlds that use them.
  None of the new methods is called by an existing test; no oracle behaviour changed.

### Findings

- **[Q, decided D-W5-34 (provisional, coordinator)]** Three of the new `SoundWorld` methods had the same name and signature as methods of
  two local traits in `actors/player/effects/sounds.rs` (`SoundWorldAdditions::set_source_position`,
  `SoundWorldAdditions::play_positional_sound_muffled`, `SoundSourceServices::stop_source`): bounds that include both made 13 call
  sites ambiguous (E0034). Resolution: the three methods are removed from the local traits and their stub bodies (`func_800C35E8`,
  `func_800C4208`, `func_800C3CE8`) moved into the `SoundWorld` impls of the adapters actors_player_sounds_rest, sounds_k1b,
  breath_dust, states_first_person_world (forwarding) and states_state_hook_world (`unimplemented!`). The calls and their order
  are unchanged. D-W5-19's "local declarations stay" holds for the rest.
- **[Q]** Names: the plans of later units call `func_800C4140` `play_packed_sound` (three arguments, e.g. 5c mr_fit C11). Following
  D-W5-19 it is `play_packed_positional_sound(packed_sound, position, packed_distances)`; `play_packed_sound(packed)` is `func_800C3F48`.
  Each later unit renames its plan's callers.
- **[Q]** `CutsceneWorld` has no macro in `port_tests` that leaves `play_sound_later` out, so the tannoy adapter lists the trait's
  methods itself (local `never_reached!`).
- **[E]** The original's two calls with literals become named constants; equivalent (same values, same order).
- Process: one stray empty-input temp file was written to `/tmp` by a sed command and deleted at once.
- No mapping status change (not asked); `integration/lib_rs.txt` carries the adapter's `pub mod` line.

### Verification

- Oracle: ticket w4-o0001 (1 run), PASSED, 1 case, 0 mismatches.
- Gate: GREEN (fmt, clippy -D warnings, tests, docs, runner suite 1061 of 1061) on the tree the mutation round ran on; run again after this report.
- Mutation check: ticket w4-0001, 15 mutants on `announce` (constants, each argument of both calls, dropped calls, swapped order, wrong call variant), 15 caught, 0 survived, 0 build-error, 0 not-applied. The moved adapter bodies and the unreachable stubs are test or stub code, without mutants.
