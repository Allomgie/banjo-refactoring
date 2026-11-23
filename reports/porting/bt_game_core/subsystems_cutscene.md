## Findings: bt_game_core::subsystems::cutscene, the first rest (`rest_cutscene`; wave 4b; plan `g4/cutscene.md`; from `core2/1EA1DA0.c` (the game-side delayed actions), `core2/1EB2B30.c` and `core2/1EB45C0.c` (`func_800DB9B0`))

The unit's brief lists 22 functions. **Ported and compared: 22** (none deferred, none merged, none dropped).
The oracle: three specifications (`verification/specs/bt_game_core/subsystems/`: `cutscene.toml` for `core2/1EA1DA0.c`,
`cutscene_players.toml` for `core2/1EB2B30.c`, `cutscene_flag.toml` for `core2/1EB45C0.c`), adapter
`port_tests/src/subsystems_cutscene.rs` with the helper module `port_tests/src/subsystems_cutscene_stubs.rs` (copies of the runner's
unreached-method macros without the methods this adapter implements; written by a script from `framework_stubs.rs`),
test `port_tests/tests/subsystems_cutscene.rs`: 19 518 cases in 37 entries, 0 mismatches, 0 undefined.
Oracle runs until green: 2 (the first compared and was green for every function; the second, after the case counts of two entries
were trimmed, was green again). Gate runs: see the final answer.

All cutscene code is in `crates/bt-game-core/src/subsystems/cutscene.rs` (K0-D's declarations unchanged; the module doc, imports,
the items of the plan and the unit tests are new).

### Functions

| Original | Rust | Cases | Traps / special | Mismatches |
|---|---|---|---|---|
| `func_800C9974` | `start_music_now` | 416 | the two words at 0, 0xE, 0x7FFF, 0xFFFFFFFF, 0x80000000 (they pass through the argument registers) | 0 |
| `func_800C9994` | `fade_music_now` | 464 | the three words at their ends, the step 0x3E8 | 0 |
| `func_800C99B4` | `play_sound_now` | 688 | the thousandths 0, 1, 500, 1000, -1, -1000 and the `int` ends (signed word), the third word as the volume (0x7FFF, 0x55F0, -1, ends) | 0 |
| `func_800C99F0` | `play_positional_sound_now` | 400 | the block as an object of the case (sound, pitch, volume, position, near, far); the pointee of the vector is compared | 0 |
| `func_800C9A38` | `say_now` | 400 + 400 | the position near the zero vector (components 0, -0.0, 1.0) and, in an entry of its own, the zero vector in every combination of 0 and -0.0 (no position passed; `func_800EEEA8` runs for real); the voice at the halfword's ends | 0 |
| `func_800C9AB0` | `set_player_control_now` | 411 | the control words -2 to 8 (0 to 3, 5 act, 4, 6, 7 and negatives do nothing), `i32` ends | 0 |
| `func_800C9B30` | `send_message_now` | 455 | the marker in use and not (stub `random_bool`); the id equal, different, -1, 0x7FFF, 0x8000, 0xFFFF; the marker's halfword 0, ..., 11, 0xFFFE, 0xFFFF | 0 |
| `func_800C9BB4` | `play_sound_later` | 3 460 | **377 traps** (`traps = "float_to_int"`): the value 2147484.0, -2147484.0 (thousandths outside `int`), 2147483.0, -2147483.0 (inside), 0.0, 0.0005, 1.0, 0.0004, 0.0006, and the extra word as the volume | 0 |
| `func_800C9C04` | `start_music_later` | 550 | delay 0.0, 0.5, 1.0 and the near-smallest-normal floats; the words at their ends | 0 |
| `func_800C9C34` | `fade_music_later` | 1 150 | as above | 0 |
| `func_800C9C70` | `play_positional_sound_later` | 1 840 | the block built in the original's frame (the pointee is compared field by field); the position copied from a vector argument | 0 |
| `func_800C9CD0` | `say_later` | 1 120 + 480 | with a vector, and, in an entry of its own, with NULL (the cleared vector is the port's zero vector) | 0 |
| `func_800C9D38` | `set_player_control_later` | 460 | any control word (the callback's switch decides) | 0 |
| `func_800C9D60` | `fix_camera_later` | 430 | the place at its ends; the port queues its adapter `fix_camera_now` for `func_800A54F8` | 0 |
| `func_800C9D88` | `release_camera_later` | 406 | no word; the adapter `release_camera_now` stands for `func_800A5524` | 0 |
| `func_800C9F48` | `send_message_later` | 430 | the original calls the insertion `func_800C9750` itself (count 3, two unused words 0); the marker's index is 5 plus the object's, so a wrong index word is seen | 0 |
| `func_800D9240` | `return_to_parked_member` | 4 x 307 | one entry per map the follower left from: 0x123, -2, 0x7FFF, -32768 (the stub's word is what the original passes to the leaf, the port goes through an `i16`); the member the caller passes (0, 1, 0xA, 0xB, -1, the `int` ends) | 0 |
| `func_800D9290` | `park_all_players` | 6 x 300 | slot count 0, 1, 4, 8, -1 and a count that changes while the loop runs (`values = [3, 2, 4, 1, 4]`: the count is asked again after every slot); in use per slot at random | 0 |
| `func_800D92EC` | `cutscene_hook` | 300 | empty | 0 |
| `func_800D92F4` | `unpark_controlled_member` | 300 | the controlled member (a byte) parked and not | 0 |
| `func_800D9330` | `interrupt_all_players` | 6 x 305 | as `func_800D9290`, with the state word 0, 1, 0x17, 0xFFFFFFFF, 0x80000000 | 0 |
| `func_800DB9B0` | `in_cutscene` | 100 | the flag 0x641 set and not | 0 |

Unit tests (`subsystems::cutscene::tests`, 11): both blocks' round trips and their layouts byte by byte, a NaN's bits through a
block, the control words both ways, the panic of `PlayerControl::word` for a lock without a word, the delayed message (sent to a
marker in use with its id; not sent for another id, for -1 and for a marker not in use; the panic for a marker word that is no index),
the empty hook.

### Declarations added (D-4b-5; every one required, no default body)

| Trait | Method | Original (owner) | Needed by |
|---|---|---|---|
| `SoundWorld` (`actors/framework/world.rs`) | `play_sound_with_value(sound: i32, value: f32, volume: i32)` | `func_800C3FF0` (`bt_audio::sfx`, `play_with_pitch_and_volume_unaffected`; `g4/progress.md` names it with two arguments, the C's definition takes three) | `func_800C99B4` |
| `SoundWorld` | `play_positional_sound(sound, pitch, volume, position: &Vec3, near, far)` | `func_800C4244` (`bt_audio::sfx`, `play_positional`; `g4/progress.md` names it) | `func_800C99F0` |
| `MusicWorld` | `start_track_at(track: i32, volume: i32)` | `func_800FC63C` (`bt_audio::music`; `g4/progress.md` names it) | `func_800C9974` |
| `MusicWorld` | `fade_track(track, volume, step)` | `func_800FCAE0` (`bt_audio::music`; `g4/progress.md` names it) | `func_800C9994` |
| new trait `TalkWorld` (`actors/framework/world.rs`) | `say(marker: u32, text: u32, options: u32, position: Option<&Vec3>, voice: i32) -> u32` | `_subaddiedialog_entrypoint_11` (the talk kit's dialog entry; returns the word of `func_800C0534`; `g4/progress.md` names it `say`) | `func_800C9A38` |
| `FrameworkWorld` | `marker_alive(marker) -> bool` | `func_801069A4` (`Actors::holds_marker`; `g4/progress.md` names it) | `func_800C9B30` |
| `FrameworkWorld` | `send_message(marker, message, argument) -> i32` | `func_8010114C` (`messages::send_to_marker`; `g4/progress.md` names it) | `func_800C9B30` |
| `PlayerWorld` | `set_main_player_control_lock(lock: i32)` | `func_80090708` (4c `set_main_player_control_lock`) | `func_800C9AB0` |
| `PlayerWorld` | `unpark_member(member: i32)` | `func_800F8E78` (4c `Party::unpark`) | `func_800D9240`, `func_800D92F4` |
| `PlayerWorld` | `follower_transformation() -> i32` | `func_800F89BC` (4c `Party::follower_transformation`) | `func_800D9240` |
| `PlayerWorld` | `parked_map(member: i32) -> i16` | `func_800F8A5C` (4c `Party::parked_map`) | `func_800D9240` |
| `PlayerWorld` | `set_member_controlled(member: i32, controlled: i32)` | `func_800F9070` (4c `Party::set_controlled`) | `func_800D9240` |
| `PlayerWorld` | `controlled_member() -> i32` | `func_800F8AA4` (4c `Party::controlled_member`) | `func_800D92F4` |
| `PlayerWorld` | `park_member(slot: PlayerSlot)` | `func_800F8EE4` (4c `park_member`) | `func_800D9290` |
| `PlayerWorld` | `send_interrupt_with_word(slot, interrupt: u32, word: i32) -> i32` | `func_800F7C58`, and `func_800F78C8` is it with the interrupt 0x17 (4c `send_interrupt_with_word`; 4c's `InterruptId` is not on main, the code is a `u32` like `interrupt_player`'s) | `func_800D9330` |

Used from main, not declared: `EngineWorld::timed_calls_mut`, `PlayerWorld::slot_count`, `slot_in_use`, `character_is_parked`,
`CameraWorld::reset_main_camera`, `fix_main_camera`, `release_main_camera`, `CutsceneWorld::set_cutscene_return_map`,
`suppress_theme_hold`, `ProgressWorld::progress_flag`, `subsystems::dialog::MarkerQuery::marker_id` (state, not a call).
I searched `crates/` and `port_tests/` of this worker's main for every method name before declaring it: none was declared.
The names are those of `g4/progress.md` (which declares them as NEW for its own callers) and of 4c's plans, so the progress rest's
porter should find the same names; **the two differ in one place**: `play_sound_with_value` takes three arguments here (the volume,
see the C lookups), `g4/progress.md` plans two.

Where the new methods got bodies (all `unreachable!`, "not called by this test world", except the adapter's): in the crate the test worlds
of `actors/framework/{kit/util,manager,player_sense,population}.rs`, `subsystems/{dialog,progress}.rs` and `world/mesh_fx.rs`; in the
runner 34 adapters of `port_tests/src/` (one script, `add_impl_bodies.py`, from the compiler's list of missing items). No
`k0d_*` stub macro changed: no trait of this unit's additions has one (a trait with a `k0d_*` macro, `CutsceneWorld`, got no method).
All of this is D-4b-5.

### Deviations from the plan

| Plan id | Done instead | Why | Evidence |
|---|---|---|---|
| F123 (`play_sound_now`, `unused`) / C1 "the third word of `C99B4`, queued, not read" | the third word is read: it is the sound's **volume**; the parameter is `volume`, the trait method has three arguments | `func_800C99B4` is declared `(sound, value_milli)` but calls `func_800C3FF0`, which takes `(sound, pitch, volume)`: the third argument register still holds the queued third word | `oracle_build/us` (assembly: `a0` and `a2` untouched, `a1` is the float's bits), the C of `func_800C3FF0` (three parameters), the oracle (the stub's third argument is logged and compared) |
| F127 (`MarkerIdQuery`, `marker_id(&self, MarkerId) -> u32`) | `subsystems::dialog::MarkerQuery` (`marker_id(&self, MarkerId) -> i32`), which is on main | the same query, the same meaning (the upper 15 bits of the halfword at +0x12, "state, not a call"); a second trait would be a duplicate | the dialog's declaration on main; the id is compared as an unsigned word (`id == marker_id as u32`) |
| C3 (`D9240`: "the controlled member's index") | the index is the follower transformation (`func_800F89BC`, 0xB while the party is split up, else 1): `follower_transformation()` | the C and the assembly call `func_800F89BC`; 4c's name for it is `Party::follower_transformation`. The controlled member's index (`func_800F8AA4`) is what `func_800D92F4` asks | the C of both; 4c `g1/party_members.md` F3, F7 |
| C3, F134 (`interrupt_all_players`, "interrupt") | `PlayerWorld::send_interrupt_with_word(slot, 0x17, state)`, not `interrupt_player` (`func_800F7B9C`) | the original calls `func_800F78C8(slot, state)`, which sends the interrupt 0x17 with the state as its first word | assembly of `func_800F78C8` (`li a1, 0x17; jal func_800F7C58`), 4c `g3/interrupt.md` C7 |
| C2 (`C9F48`: "`schedule` once") | the oracle logs the queue's generic insertion `func_800C9750` (count 3, words 0, 0) for `func_800C9F48` | the original calls the generic insertion itself, not a wrapper; the adapter's stub is that one | the C of `func_800C9F48` |
| F126 (`set_player_control_now`, `PlayerControl::word`) | `PlayerControl::word` is not called by the port (the scheduler queues the control word as it is) | no function needs the inverse; it stays as K0-D's declaration with its panic for a lock without a word | – |
| T26 `PlayerControl` | declared as the plan's code block says; in the catalogue as a new entry | – | – |

### C lookups

| Function | Kind | What the C showed that the plan did not say |
|---|---|---|
| `func_800C99B4` (assembly) | plan unclear (a [D] site) | the volume word, see above |
| `func_800D9240` (assembly) | plan unclear | `func_800F8E78` gets the caller's `$a0`, `func_800F8A5C` gets the follower, `_glcutDll_entrypoint_10` gets the result unchanged (the oracle passes the leaf the halfword sign-extended) |
| `func_800D9290`, `func_800D9330` (assembly) | plan unclear | the slot count `func_800F5898` is called before the loop and after every slot (a test in the loop), so the stub's log has one more call than the slots; the port asks it the same way |
| `func_800F78C8` (assembly) | plan unclear | sends the interrupt 0x17 through `func_800F7C58`, the state as the first word |
| `_subaddiedialog_entrypoint_11` (assembly, overlay `su/dialog`) | plan unclear | the return word is `func_800C0534`'s result; `func_800C9A38` ignores it. The first argument is the marker word as stored |
| `func_800C9AB0`, `func_800C9B30`, `func_800C9F48`, `func_800C9C70`, `func_800C9CD0` (C) | plan unclear | `func_800C9B30` reads the marker's id only if the marker is in use; the id is compared as an unsigned word; `func_800C9F48` calls `func_800C9750` directly; `func_800C9CD0` stores a cleared vector for a NULL position |

### Findings

- **[D]** `func_800C99B4`: the volume of a delayed sound is the third queued word (DECOMP_NOTES row, fragment `decomp_notes.md`).
- **[D]** `func_800C9974`, `func_800C9994`, `func_800D9240`, `func_800D92F4`: K&R calls whose arguments pass through the registers (rows in the fragment).
- **[D]** `func_800C9AB0`, `func_800C9D38`, `func_800C9D60`: `int` without `return`; nobody reads a value (the port returns nothing).
- **[G, latent]** `func_800C9C70`, `func_800C9CD0` with `func_800C9EF8`: the queue copies 0x50 bytes from a 0x20- and a 0x1A-byte record in the frame; the 0x30 bytes behind it are stack contents. The callbacks never read them; the port's block holds zeros (DEVIATIONS row, fragment `deviations.md`; not observable).
- **[A]** `fix_camera_now`, `release_camera_now` (the queue's adapters for `func_800A54F8`, `func_800A5524`, which the original queues itself) are queued but never run by the oracle: no original calls them, and the test world's camera methods are stubs of the camera module. They are one line each; two mutants (the place plus one, the release replaced by the reset) cannot be seen by the oracle or a unit test (the crate's `CameraWorld` has about a hundred methods and the stub macros are not visible in `subsystems/`): listed with the mutation check in the final answer.
- **[A]** The leaf's return-map entry (`_glcutDll_entrypoint_10`) takes the map as a signed halfword: the port's `MapId` is made from the follower's `i16` (`map as u16`) and the adapter gives the stub the halfword sign-extended; four entries (0x123, -2, 0x7FFF, -32768) compare. A stub that answers a 32-bit word that is no sign-extended halfword is outside the original's domain (`func_800F8A5C` returns an `s16`).
- **[A]** The marker is `MarkerId(5 + k)` for the case's object `k` in the adapter, so that a queued index that is not the marker's is seen; the original queues the marker's address.
- **[A]** `func_800C99F0` and `func_800C9A38` read their blocks with the decoder of the port; the adapter reads the same bytes for its stubs with its own offsets (`block_pointee`), so a wrong offset in the port's encoder or decoder is a mismatch (checked by the mutants).
- **[Q]** B-10: no float arithmetic in this unit except `func_800C99B4` (`milli / 1000.0`, an exact conversion of an `int`, never subnormal) and `func_800C9BB4` (`value * 1000.0`). A subnormal `value` makes the original stop (a subnormal operand is an unimplemented operation); the port computes and truncates to 0. The callers pass literals (wave 5's actors), so this cannot be reached; the specification's near-smallest-normal values match.
- Functions without a caller in the game (decomp `dd255b2`): `func_800C9D38`, `func_800C9D60`, `func_800C9D88` (the plan says so; their doc comments say so). The other delayed actions have callers in wave 5's actors and the game select; the party functions in 4c and 4d L2.

### Glitch candidates and narrowed domains

| Panic message | Where | DEVIATIONS row |
|---|---|---|
| "cutscene: a queued marker word is the index of a marker" | `send_message_now` | no: a narrowed domain. The word comes from `send_message_later`, which queues a `MarkerId`'s index; the original queues an address (any pointer would do) |
| "cutscene: no control word stands for the lock {lock}" | `PlayerControl::word` | no: a narrowed domain of a function no caller uses |
| the panic of `truncate_to_i32` | `play_sound_later` (`func_800C9BB4`) | no: the console stops there too (R-4.5b, `traps = "float_to_int"`; 377 cases) |

No glitch candidate of the original.

### Changes to code on main

Besides `subsystems/cutscene.rs` (module doc, imports, the items, unit tests; K0-D's declarations unchanged): `actors/framework/world.rs`
(the 15 methods and the trait `TalkWorld` above) and the test worlds named above, each given an `unreachable!` body for the new
methods; in the runner the 34 adapters and `src/lib.rs` (my copy of the two `pub mod` lines). All of this is D-4b-5. No shared file was edited
except as D-4b-5 allows.

### Deferred entries closed

None (no deferred entry names these functions).

### Verification kind

`snapshot` for all three TUs, confirmed (no state word: the functions call and queue; the log of the stubs is the state). `core2/1EB2B30.c` had
`verification_source = "auto"`: removed in the fragment `mapping.toml`.

### Mutation check

157 mutants (`scripts/mutants.toml`, every comparison, boundary, constant, word order, delay, offset and order of calls of the unit's
functions). First job w2-0001: 149 caught, 3 caught-unit, 3 survived, 2 build-error (the two build errors were "build over 600 s":
the machine was short of memory, the mutants are plain edits; they were re-run with `--only`). The last result and ticket are in the
final answer.

- `caught-unit` (3): the three mutants of `PlayerControl::word` (the inverse of `from_word`, which no function of the port calls: the
  scheduler queues the control word as it is). Only the unit test can see them; they are not original behaviour.
- `survived` (m082): `marker as u8` for `u8::try_from(marker).expect(..)` in `send_message_now`: equivalent for every word the scheduler
  queues (an index below 256); the unit test `a_marker_word_that_is_no_index_panics`, added after the job, catches it (re-run).
- `survived` (m084, m085): the queue's adapters `fix_camera_now` (the place plus one) and `release_camera_now` (the reset called instead of
  the release). Unreachable for the oracle: the original queues the camera module's own functions and the schedulers' entries only
  compare that the adapter is queued with its words; nothing runs the adapter. A unit test needs a `CameraWorld` of about a hundred
  methods, whose stub macros are private to `actors/framework`. One line each; left unexplained by tests, explained here.
