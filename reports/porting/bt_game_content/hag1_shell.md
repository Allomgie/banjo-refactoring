## Findings: bt_game_content::actors::bosses::hag1::shell (wave 5, unit 5b-4 U1)

The shell of Hag 1's mortars and the bomblets it splits into: 12 functions (F1 to F12 of the plan), the whole TU `overlays/ch/digger/bossshell.c`. The first unit of the Grunty chain.

| TU | Rust | Functions | Compared | Cases | Mismatches |
|---|---|---|---|---|---|
| `overlays/ch/digger/bossshell.c` | `actors::bosses::hag1::shell` | 12 of 12 | 12 entries | 24000 | 0 |

### The port

- **Files.** New: `crates/bt-game-content/src/actors/bosses/hag1.rs` (the module's documentation and `pub mod shell;`, nothing of the boss) and `hag1/shell.rs`, tests in `hag1/shell/tests.rs`. Local hunks: `actor_ids.rs` (`HAG1_SHELL`, `HAG1_BOMBLET`), `state.rs` (`Bosses.hag1_shell`), `actors/bosses.rs` (module, `BossesWorld + ShellWorld`, `shell_kinds()` in `boss_kinds`).
- **Rule 19a:** one narrow trait `ShellServices: ActorWorld`; the bundle `ShellWorld` adds the core's `LightServices` and `ContentWorld`. The plan has `ContentWorld` as a supertrait of the services; the bundle holds it here, as in the sibling kinds.
- **Direct calls** (bound `ActorWorld` or less): `distance_xz`, `yaw_towards`, `set_direction`, `add_assign_scaled`, `pitch_and_yaw_of_vector`, `normalize_degrees`, `yaw_to_player`, `spawn_at_point`, `Actor::set_scale`, `Actor::start_fade_out_and_delete`, `set_collidable`, `mark_for_deletion`, `FrameTime::step_timer`.
- **Services** (original, meaning, port item, bound):

- `frame_time`: `func_800D8FF8`, `func_800D9078`: the time of the last frame and the timers it steps (`EngineWorld::frame_time`; bound `EngineWorld`).
- `create_from_script`: `func_800BBCB8`: makes an emitter from a script at a position and spawns `count` particles (`ParticleWorld::create_from_script`; bound `ParticleWorld`).
- `set_standard_draw`: `func_80101870`: the standard draw of an actor (`model_draw::set_standard_draw`; bound `DrawWorld + ManagerWorld`).
- `spawn_egg_smoke`: `_fxegg_entrypoint_5`: a puff of an egg's smoke (`egg_effects::spawn_egg_smoke`; bound `EggBounds`).
- `explosion_script`: `_fxgenlist_entrypoint_2`: the script of the explosives (`generic_presets::explosion_script`; bound `GenericPresets`).
- `play_one_shot`: `_subaddieaudioquick_entrypoint_2`: plays a one-shot sound of the actor (`kit::audio::play_one_shot`; bound `ActorWorld + SoundWorld`).
- `start_shake_at`: `func_800E1610`: shakes the camera from a point (`shakes::start_shake_at`; bound `CameraState + EngineWorld`).
- `request_constant`: `func_80018820`: a constant rumble of a controller's channel (`Rumble::request_constant`; bound `EngineWorld`).
- `fade_out_light`: `_chlightfader_entrypoint_1`: fades a light out over a time (`lights::fader::fade_out_light`; bound `LightFadeBounds`).
- `start_animation`: `func_80101FDC`: starts an animation, whose index is also the state (`animation::playback::start_animation`; bound `AnimationWorld + EngineWorld`).
- `defer_message`: `func_80108B04`: queues the message `AFTER_LOOP` for an actor (`spawn::defer_message`; bound `DeferredWorld`).
- `set_model`: `func_80103140`: gives the actor another model (`model::set_model`; bound `ResourceWorld`).
- `move_actor`: `func_8010B990`: moves the actor by a move word (`physics::steps::move_actor`; bound `StepsEnv`).

- **Kinds.** Overlay 380. Both descriptors have the empty first hook (`func_80102EC0`), which is `None`, and the framework's own spawn hook, which stays out of `ActorInfo` as in the sibling kinds.
- **For the units of `boss.c`.** Who fires a shell writes the local `Motion`: `anchor` is the target, `speed` the bomblets' speed (not the shell's), and the target yaw turns the bomblets' cross. `HAG1_SHELL` and `HAG1_BOMBLET` are in `actor_ids`.
- **Core items added:** none. No new HandlersRef, TimerExpiry or CustomHitsRef.
- **Differences between the plan and the port:** the plan's `dist` is the horizontal distance (`distance_xz`); its `rumble_mut().request_constant` is the service `request_constant`, as in the walker.
- **The mapping's summary** said that a bomblet explodes on contact with a player. It explodes at a wall (`MoveResult::HIT_WALL`) or when it is shot; the fragment corrects it.

### Rule 18: world forwarding

- `python3 tools/gen_world_forwarding.py` was run after the last change of the trait; `--check` is clean. No override row, no config edit.
- Changed: `crates/bt-game/src/world/forward/content_actors_bosses.rs` (the stand-ins of `ShellServices`) and `forward/mod.rs`.

### For W2b (`<Module>Data` types with decomp symbols)

- `ShellData` (all `_chdiggerbossshell`): `D_808005F0` explosion's sound, `D_80800600` flash's colour, `D_8080060C` bomblets' particles.
- Descriptors: `D_80800560` (shell), `D_808005A8` (bomblet).

### Integration notes

- `integration/lib_rs.txt`: one `pub mod` line. **MODULES entry (one):** `content_actors_bosses_hag1_shell` (`SPEC`, `candidate`), as in this worker's `lib.rs`. No helper adapter without a SPEC.
- `integration/mapping.toml`: one block, `ported`, with the corrected summary. `integration/types.toml`: `ShellData`; main has no type of that name. `integration/deviations.md`: two rows.
- **Hunks shared with klungo_parts and dragon_parts:** `actors/bosses.rs` (one `use`, `pub mod hag1;`, one bound, one `kinds.extend`) and one field in `state.rs`.
- No existing test world or adapter was changed.

### Deviations and equivalence decisions

- **\[D\] The untyped calls, settled with the built object.** The floats of the effects, the shake, the rumble, the light's radii and its fading are handed over as their bit patterns in the argument registers, so they are the plan's values. `func_808002CC` is declared to return an `int` but returns nothing. `func_80800330` calls `func_8010CD28` without an argument while the shell is still in the first argument register: the yaw is the one from the shell to the player.
- **\[O6\]** `func_80800330` returns its argument for `func_80800188` to delete; the port returns nothing and `on_message` deletes its own actor.
- **C3, no arc.** The console stops with an invalid operation exactly where the port gets a NaN: a target further above the shell than away from it, one at the shell itself, and one exactly as far above as away along an axis. It does not stop at that edge off the axes (an infinite speed, equal on both sides) or for a target straight above the shell. The stopping cases are left out of the draws; the port goes on with the NaN. One row in `integration/deviations.md`.
- **Open point for the hag1 unit (`boss.c`):** confirm that the fight never fires a shell at a target that stops the console. Read so far: Grunty sets the target at her own height, up to 1800 units off the arena's middle, and the shell at a bone of the machine's mortar; so it takes a target almost at the mortar and above it. The row in DEVIATIONS says "latent" until then.
- **C8, the guard.** "shell: bomblet spawn failed" where the original would write through NULL. One row; a unit test.
- **C10.** A bomblet that hits a wall in the frame its time ends is marked for deletion and starts its fade as well, as in the original; the oracle draws this case.
- **B-10:** no filter was needed.

### Verification

- Unit tests: 4 pass (`actors::bosses::hag1::shell`): a shell that comes down explodes once and stays at its anchor's height, the cross of the bomblets above the arena's floor (each its own actor, model and speed), the failed spawn, and the motion a move step changed is kept.
- Oracle: 6 tickets.
  - o0001: a type error of the test. o0002, o0003: faults of the bench (two names of the allow list, a missing layout, the later pointers of a stub).
  - o0004: the diagnosis of C3. o0005: green, 12 entries, 24000 cases, 0 traps, 0 mismatches.
  - o0006: the same on the frozen tree (after o0005 a doc comment and a cast in `tests.rs` had changed): green, 24000 cases, 0 mismatches
- **What the oracle does not see:** that the four bomblets are four actors, and that a spawn moves the actor array. The harness places only the first pointer a stub returns, not the later ones of `per_call`. The spawn stub therefore hands out the same actor four times in a case. All four spawns and `set_model` calls are compared with their arguments; a unit test has four different actors. The original finds the shell again by its marker after a spawn; the port's index stays valid.
- Mutation: the last round, w2-0002, is the whole job without `--only`: 92 mutants, 88 caught by the oracle, 2 by unit tests alone, 1 equivalent, 1 build error, **0 survivors**. Source hash of the result = source hash of the final tree: yes. 83 of the 88 verdicts are carried over from w2-0001 (same sources), 5 more ran again as a check and ended as before.
  - By unit tests alone: m0078 (the motion after the move steps is not stored back; the oracle's stub changes no motion) and m0091 (the guard of the failed spawn).
  - Equivalent: m0066 (a height that is exactly the floor's is set to the floor's).
  - The build error m0068 has the appended compiling copy m0091.
  - w2-0001 (91): the same but for m0066, then not flagged yet, and m0091. The list was frozen after its generation; later only the flag and the copy were added.
- `rest_fns.py`: 12 ported, 0 open in the TU (`rest_fns.py --tu`).
- Lints: fmt (both repositories), clippy `-D warnings` (bt_game_content and bt_game all targets; the port_tests test), rustdoc `-D warnings` (bt_game_content, bt_game, port_tests), `lint_port.py` 0 findings, `check_mapping.py tree` 0 problems, `gen_tu_map.py --check`, `gen_world_forwarding.py --check` and `types_classify.py --check` clean. `table_values.py`: only literals of the C and round test values.
- Process: no git.
