## Findings: bt_game_core::subsystems::timers (from the timer part of `core2/1EA78C0.c`; wave 4b, rest `rest_timers`, worker w10)

Of the plan `g2/timers.md` (26 functions, none of them core) this unit ports **all 26** into
`crates/bt-game-core/src/subsystems/timers.rs` (the plan's one file, section 6). None is deferred, dropped or
merged. The module doc carries the provenance and the equivalence decisions.

Specifications (four, `verification/specs/bt_game_core/subsystems/`; the TU has no overlay):
`timers.toml` (the functions that take the slot, over the nine timers as a state block; the expiry hook is a
callback; the config table `D_8011AA30` is drawn as state, see below), `timers_rom.toml` (`func_800CE59C`,
`func_800CE628`, `func_800CEBD8` over the build's own config rows, read as ROM words), `timers_pointer.toml` (the five functions that take the timer's pointer; the timer is a struct input that
the adapter puts into a slot and takes back) and `timers_hooks.toml` (`func_800CE928`, `func_800CE95C`; the hook is
a `fn` of nine functions that stand for the nine expiry ids). Adapter `port_tests/src/subsystems_timers.rs` with the
world `subsystems_timers_world.rs` (helper) and three thin modules (`subsystems_timers_pointer`, `subsystems_timers_hooks`,
`subsystems_timers_rom`); oracle test `port_tests/tests/subsystems_timers.rs` (the four files).

**The config table as state.** The plan has the adapter load `D_8011AA30` from the ROM. The build's nine rows use few
of its values: the sound flag is 0 in every row (so `update_timers` never reaches `update_timer_sounds` over them: the
first mutation job showed it) and the LOCKED and INPUT_FROZEN gate bits come together (so the two conditions cannot be
told apart). So `timers.toml` and `timers_pointer.toml` declare the table as a state block of nine rows (initialised data,
but writable memory in the emulator) that the harness draws with every gate combination and sound flag, and
`timers_rom.toml` runs the three functions that read it over the build's rows as ROM words. The port is the same in both:
`Timers::config`.

### Functions ported

All entries: **0 mismatches** (34 entries, 26 originals; `func_800CE628` has three entries, `func_800CEC94` two,
`func_800CE928` two).

| Original | Rust item | Cases | Traps | What the cases hold |
|---|---|---|---|---|
| `func_800CE3E0` | `timer`, `timer_mut` | 1009 | 0 | slots 0 to 8, the address of the slot as a reference into the block (G16, slot outside: unit test) |
| `func_800CE3F4` | `show_timer_value` | 1009 | 0 | the counter's item from the config row, the display (negative, 32767, -32768) as an int |
| `func_800CE438` | `time_from_display` | 1009 | 0 | display and maximum around 0, equal, negative; maximum time 0 (zero-width range); the new time and the shown display |
| `func_800CE49C` | `update_display` | 1036 | 0 | time at 0, at the maximum, above it, below 0; maximum display -1, 0, 1, 32767 (the sum 32768 wraps the halfword); shown by 0, 1, 2, -1 |
| `func_800CE524` | `clear_timers` | 1000 | 0 | every field of nine random timers; the sound bytes stay; the argument word of the slots goes to 0 |
| `func_800CE59C` | `timer_allowed` | 3304 + 2904 | 0 | gate rows drawn (0 to 15, 16, 0xFFFF) and the build's rows against the four conditions 0, 1, 2, -1 |
| `func_800CE628` | `update_timers` | 3 x 1000 + 600 | 0 | (a) the world plays (and once over the build's rows): running, paused, held, gated, counts 0, 1, -1, 127, -128; the time at 0, at one to four retraces (the exact zero: not expired), above and below; the hook called with slot and argument and cleared, the count 0 after the call, the display and the counter; the tick and alarm limits 0, 1, 5 (neither at 1 and 5); the alarm handle random (b) the same with the handle 0 or 1 (c) the world's state is not 2: nothing happens |
| `func_800CE7DC` | `stop_timer_sounds` | 1000 | 0 | alarm handle 0, 1, 2, 255; tick flag 0, 1 |
| `func_800CE83C` | `set_timer_paused` | 1036 | 0 | the byte 0, 1, 2, 255 |
| `func_800CE864` | `hold_timer` | 1009 | 0 | [D] the slot in the register |
| `func_800CE88C` | `enable_timer` | 1036 | 0 | count 127 and -128 up and down (G17), 0, enable 0, 1, 2, -1 |
| `func_800CE8D8` | `start_timer` | 1540 | 0 | time and display specials; hook and gated sounds cleared, count kept |
| `func_800CE928` | `set_timer_expiry` | 1005 + 600 | 0 | nine function tokens; the argument 0, 1, -1, the int limits; a NULL hook stores its argument (the adapter reproduces it, see assumptions) |
| `func_800CE95C` | `timer_expiry` | 609 | 0 | the stored token or NULL, [D] |
| `func_800CE980` | `set_timer_time` | 1396 | 0 | the time around the maximum (raised only when exceeded), skip 0, 1, 2, -1; the display and the counter |
| `func_800CE9E8` | `set_timer_display` | 1063 | 0 | display around the maximum, 32767, -32768; the time and the counter |
| `func_800CEA38` | `set_timer_sounds_when_gated` | 1036 | 0 | the byte |
| `func_800CEA60`, `func_800CEA84`, `func_800CEAA8`, `func_800CEAD0` | `timer_time`, `timer_display`, `timer_running`, `timer_expired` | 1009 each | 0 | counts 0, -1, 127, -128; times 0, 0.0001 |
| `func_800CEB08` | `crossed_time` | 1018 | 0 | threshold equal to the previous time and to the time (the strictness of both comparisons); count 0, negative |
| `func_800CEB54` | `timer_crossed_time` | 1162 | 0 | as above through the slot; the returned word is compared ([D]: no `return`) |
| `func_800CEB80` | `timer_crossed_display` | 1063 | 0 | the value equal to the display and to the previous display |
| `func_800CEBD8` | `show_timer` | 1036 + 636 | 0 | show 0, 1, 2, -1 against the gates; the main player is asked even when nothing is shown |
| `func_800CEC94` | `update_timer_sounds` | 2 x 1036 | 0 | tick between 1 and 5 (tempo of the time), alarm between 0 and 1, both only for a running timer that is allowed or sounds when gated; the previous activity; handle 0 or random |

Unit tests (`subsystems::timers::tests`, 8 added to the 1 of K0-D): the slot panic and its message for 9, 10, -1 and
`i32::MIN`; the enable count's wrap at 127 and -128; start and clear; the gates one by one; the crossing tests'
boundaries; the setters and readers (`-0.0` is expired).

### Declarations added (D-4b-5; every one required, no default body)

| Trait | Method | Original (owner) | Needed by |
|---|---|---|---|
| `PlayerWorld` | `is_locked(slot) -> bool` | `func_800F6D24` (4c group 1, `is_locked`) | `update_timers`, `show_timer` |
| `PlayerWorld` | `input_frozen(slot) -> bool` | `func_800F8004` (4c group 1, `input_frozen`) | the same |
| `PlayerWorld` | `is_walking_as_drone(slot) -> bool` | `func_800F68B8` (4c group 1, `is_walking_as_drone`) | the same |
| `MusicWorld` | `stop_track(track: i32)` | `func_800FC74C` (`bt_audio::music::Music::stop_track`; 4d `snowball.md` names it too) | `stop_timer_sounds`, `update_timer_sounds` |
| `MusicWorld` | `set_track_tempo(track: i32, tempo: i32)` | `func_800FCD14` (`Music::set_track_tempo`) | `update_timer_sounds` |

The names of the first three are those of 4c's interface plan (rows 995, 1000, 1016); I grepped the crates and the
runner of this worker for the trait and method names first: none was declared. Stubs: the macro
`unreached_player_gates!` (called by `unreached_player_world!`) in `actors/framework/test_stubs.rs` and in the runner's
`framework_stubs.rs`; explicit bodies in the unit-test worlds that name `unreached_player_volumes!` (`player_sense.rs` x2,
`population.rs`, `kit/util.rs`) and in `subsystems/progress.rs`'s `MusicWorld`; in the runner the same for every
adapter world that implements the two traits (the one-line `unreached_player_gates!` or the two bodies; 16 files,
listed under "Changes to code on main").

### Deviations from the plan

| Plan id | What I did | Why | Evidence |
|---|---|---|---|
| §5 `TimersEnv: TimerState + TimerCalls + TimerExpiryWorld` | `TimersEnv` is the bundle of the traits that `update_timers` and `show_timer` call (`TimerState + TimerWorld + ManagerWorld + PlayerWorld + CutsceneWorld + UiWorld + SoundWorld + MusicWorld + EngineWorld`), blanket-implemented; `TimerCalls` and `TimerExpiryWorld` do not exist: `run_timer_expiry` is a method of K0-D's `TimerWorld` | the plan's two names are its stand-ins; K0-D declared the methods on `TimerWorld` | compiler; K0-D report |
| §5 F2 to F4, F15, F16, F8, F26 (`W: TimersEnv`) | narrower bounds: `TimerState + UiWorld` (F2 to F4, F15, F16), `TimerState + SoundWorld + MusicWorld` (F8, F26) | each function names exactly what it calls; the adapters of these functions need not implement the rest | compiler |
| §5 F27 `gate_conditions(world)` (preferred) | `gate_conditions(world, player)`: the caller asks the main player | `func_800CEBD8` asks the main player before it tests `show`, so also when nothing is shown; `func_800CE628` asks it before the frame time | the C of both; the oracle compares the call log |
| §5 F11 `enable_timer`: "down by one unless 0" | the decrement wraps (`-128` goes to 127) | `s8` arithmetic of the original; the plan says G17 for the increment only | unit test `disabling_counts_down_unless_zero_and_wraps_from_the_minimum`; the oracle's count specials |
| §5 F24 `timer_crossed_display(value: i16)`, F16 `display: i16` | as planned; the original's argument is an `int` | the plan fixes the halfword; the original compares the `int` with the halfwords, so a value outside the halfword differs | \[A\] below; the spec keeps the value inside i16 |
| §3 T4 `TimerAlarmPreset` (a unit struct "naming the address") | the constant `TIMER_ALARM_PRESET: SoundScriptRef = SoundScriptRef(4)`, a place in the world's table of sound scripts (as `KitScripts`), passed to `SoundWorld::run_sound_script`; the struct is not declared | the sound call of the port takes a script reference, not an address; the number is this unit's pick (the kit uses 0 to 3), see Q below | `SoundWorld::run_sound_script` signature |

### C lookups

| Function | Kind | What the C showed that the plan did not say |
|---|---|---|
| the whole timer part of `core2/1EA78C0.c` (read before the module: the plan's contract is a table of one-liners, and the orders of the calls decide the oracle's call log) | plan unclear | (1) `func_800CEBD8` asks `func_800F54E4` first and the four conditions only when `show` is set; (2) `func_800CE628` asks the world's state first, then the main player, then the frame time (state, no call), then the four conditions once; (3) the count tests: `func_800CE628` and `func_800CEAA8` use `> 0`, `func_800CEB08` and `func_800CEB80` use `!= 0` (a negative count counts as enabled there), `func_800CEC94` uses `> 0`; (4) `func_800CE49C`'s output range is `1.0` to `max_display + 1.0`, the bias is subtracted after the remap and the converted value is stored as a halfword; (5) the tick's tempo is `((time - 1.0) * 200000.0 / 4) + 200000.0`, the pitch call and the track stop are music calls (`func_800FCD14`, `func_800FC74C`), not sound-source calls, and the alarm's handle is the low byte of `func_800C4350`'s answer; (6) `func_800CE524` clears the sound flag, the gated-sounds byte, hold, count, pause, the hook and its argument, and keeps the maxima |
| `func_800CEB54` ([D], plan: checked in the assembly) | confirm | not re-read: the oracle compares the returned word (`returns = "i32"`), 0 mismatches |

### Narrowed domains and glitch candidates

| Where | Panic message | DEVIATIONS row |
|---|---|---|
| `timer`, `timer_mut` (so every function): a slot outside 0 to 8 | "timers: no timer <slot>" | fragment `deviations.md`, row 1 (glitch candidate; latent: the callers pass constants and table slots) |
| the float conversion of `update_display` (NaN or out of the `i32` range) | the float trap of `bt_core::math::float` | none: the console stops the same way (R-4.5b). The oracle cannot produce it: the remap's output is clamped to 1 to `max_display + 1`, and a NaN time traps earlier in the original's arithmetic (the specs carry no NaN) |

G17 (the enable count wraps at 128 enablings) is reproduced: fragment `deviations.md`, row 2.

### Assumptions

- **\[A\]** The argument word of a timer without a hook (+0x1C) is read by no function of the TU, so the port keeps none (`on_expiry: Option<(id, argument)>`). The adapter writes back what the original leaves there (the word it had; 0 after `func_800CE524` and after an expiry; the given argument after `func_800CE928` with a NULL hook), so the oracle does not compare it and does not see a function that leaves a wrong value there.
- **\[A\]** The timer's two padding bytes (+0x11, +0x17) are touched by no function; the adapter leaves them.
- **\[A\]** The byte at +0x16 (sounds active) and the tick flag hold only 0 or 1 (every writer stores a comparison or a literal); the specs draw them from 0 and 1. The port keeps `bool`s.
- **\[A\]** `func_800CE83C`, `func_800CEA38` and `func_800CE8D8` take an `int` in the original and store its low byte or halfword; the port takes the narrow type (the plan), and the adapter truncates, so the oracle checks the port on the narrow domain. The same for the `value` of `func_800CEB80` and the display of `func_800CE9E8`.
- **\[A\]** The expiry's identity: the oracle's callback stands for every id (the adapter maps the one callback to `TimerExpiry(1)`); the nine ids are compared only through the nine `fn` tokens of `timers_hooks.toml` (stored and handed out). The ids' functions are called by `bt_game`'s mapping (`run_timer_expiry`), not by this module.
- **\[A\]** NaN and infinite times are outside the specs: the original traps on a NaN operand in its arithmetic, a state the running game does not reach.
- **\[A\]** The frame time is state: `func_800D9004` runs for real in the original (`allow`) over `D_8012C764`; the port reads a `FrameTime`. The spec draws the retraces 0 to 4 and 15.

### Findings

- **\[G, latent\]** `func_800CE3E0`: no check of the slot (DEVIATIONS row 1).
- **\[G, latent\]** `func_800CE88C`: the enable count is an `s8` that wraps (DEVIATIONS row 2).
- **\[D\]** K&R definitions and calls without an argument (`func_800CE3E0`, `func_800CE438`, `func_800CEC94`, `func_800CE864`, `func_800CE95C`, `func_800CE980`, `func_800CEA60`, `func_800CEA84`, `func_800CEAA8`, `func_800CEAD0`), `func_800CEB54` without `return` (fragment `decomp_notes.md`).
- **\[E\]** The hook and its argument are one `Option` (P3-21); `update_timers` takes the pair out of the slot before it calls `run_timer_expiry`, as the original clears both before the call.
- **\[Q\]** `TIMER_ALARM_PRESET`'s number (4) is this unit's pick in the table of sound scripts that `bt_game` loads (the kit's scripts are 0 to 3); the coordinator fixes the numbering when the table exists.
- Functions without a caller in the game: not checked beyond the plan (it lists none).

### Changes to code on main and shared files

| File | Change | Why |
|---|---|---|
| `crates/bt-game-core/src/actors/framework/world.rs` | three methods on `PlayerWorld`, two on `MusicWorld` | D-4b-5 (the table above) |
| `actors/framework/test_stubs.rs` | `unreached_player_gates!`, called by `unreached_player_world!` | the stubs of the new methods |
| `actors/framework/{player_sense,population,kit/util}.rs`, `subsystems/progress.rs` (test modules only) | `unreached_player_gates!` lines, the two `MusicWorld` bodies | they implement the traits |
| runner `port_tests/src/framework_stubs.rs` | the same macro | same |
| runner adapters whose worlds implement the traits (`actors_framework_{damage_targets_rest,expression_world,navigation_util,navigation_world,player_sense,spawn_respawn_lifecycle,talk_control_dialog,talk_control_item_joy}.rs`, `subsystems_camera_{dynamic_world,k1a_world}.rs`, `subsystems_collision_volumes/{area,push}.rs`, `subsystems_progress.rs`, `subsystems_ui_world.rs`, `world_manager/traits.rs`, `world_transit_world.rs`) | one macro line or two `unreachable!` bodies each | same |

Everything else is this unit's: `subsystems/timers.rs`, the three specifications, the adapter files and this report.

### Fragments

`integration/`: `mapping.toml` (the TU's note and the confirmed kind `snapshot`), `types.toml` (`GateConditions`),
`deviations.md` (two rows), `decomp_notes.md` (three rows), `lib_rs.txt` (the four adapter modules with `SPEC` and
`candidate`: `subsystems_timers`, `subsystems_timers_hooks`, `subsystems_timers_pointer`, `subsystems_timers_rom`; and the helper
`subsystems_timers_world`, which needs a `pub mod` line without a registry entry). No `deferred.toml` (nothing to add or
remove: no entry names a function of the unit), no `cargo_deps.txt`.

### Verification kind

`core2/1EA78C0.c` stays `snapshot` (global state `D_8012B030`; R-6.5): confirmed for the timer part.

### Mutation check

Tool `mut.sh`, job file `scripts/mutants.toml` (generated by `scripts/gen_mutants.py`): every bound, comparison,
constant, order, store and removed store of the 26 functions. The ticket, the result path and the counts are in the
final answer (the report is in the hashed tree).

### Runs needed until green

One oracle run to green after the adapter compiled (a first run failed on the adapter's missing ROM words in the
hooks specification and on NaN specials: the original traps on NaN arithmetic, so the specs carry none).
