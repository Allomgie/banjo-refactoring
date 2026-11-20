## Findings: bt_game_core::actors::framework::{eye_blink, shadow, kit::audio, kit::stun_fx} (from overlays/ch/blink.c, ch/bad/shad.c, su/baddie/{audioloop,audioquick,fx}.c; wave 4a, rest presentation_sound_shadow, worker w11)

Specifications: `presentation_sound_shadow_{blink,audioloop,fx,shadow}.toml`. Adapter `port_tests/src/actors_framework_presentation_sound_shadow.rs` (helper `..._stubs.rs`: macros generated from `framework_resource_stubs.rs`), oracle test `port_tests/tests/actors_framework_presentation_sound_shadow.rs`.

**The unit is done but for two functions** (see the section "sound_shadow-b" at the end, which supersedes the "Not done" list below): the first porter stopped for capacity (clean porting first, follow-up porter for the rest) and the follow-up (w11, "sound_shadow-b") compared the rest.

### Functions ported and compared

| Original | Rust | Cases | Traps | Mismatches | Notes |
|---|---|---|---|---|---|
| `chblink_entrypoint_0` | `EyeBlink::restart` | 404 | 0 | 0 | random streams real |
| `chblink_entrypoint_1` | `EyeBlink::new` | 405 | 0 | 0 | the adapter makes the handle calls |
| `func_808000CC_chblink` | `EyeBlink::set_target` | 412 | 0 | 0 | ramp 0, slot 0/1; b10 off (subnormal speed unreachable) |
| `func_80800118_chblink` | `EyeBlink::advance` | 400 | 0 | 0 | the case's own 5-step table; repeat true/false |
| `chblink_entrypoint_2` | `EyeBlink::update` | 402 | 0 | 0 | the overlay's real table (ROM words by symbol) |
| `chblink_entrypoint_3` | `EyeBlink::free` | 402 | 0 | 0 | |
| `chblink_entrypoint_4` | `apply_eye_blink` | 402 | 0 | 0 | |
| `subaddieaudioloop_entrypoint_0` to `_8` | `set_loop_pitch`, `set_loop_volume`, `stop_loop_sound`, `stop_source`, `update_loop_sound`, `update_loop_sound_in_range`, `update_source_in_range`, `update_source`, `fade_in_loop_sound` | 400 to 409 each | 0 | 0 | range -1, 0, 3000, 46340/46341 (square wraps), 65536; the quick overlay's mode function and `func_8010D640` run for real |
| `subaddiefx_entrypoint_0` | `update_stun_fx` | 404 | 0 | 0 | bone -1/0/1/5, drawn and not, users 0/1/2, shared sound placed and not |
| `subaddiefx_entrypoint_1` | `stop_stun_fx` | 400 | 0 | 0 | counted 0..3, users wrap at -32768 |
| `func_8080000C_chbadshad` | `shadow::first_update` | 400 | 0 | 0 | unlit-shadow flag set/clear, with and without a link |
| `func_80800090_chbadshad` | `shadow::update` | 400 | 0 | 0 | stamp at frame - 1 (kept) and below |

### Not done (for the follow-up porter)

- `subaddieaudioquick_entrypoint_3`, `_4` (`play_one_shot_at`, `play_one_shot_at_any`): ported, **not compared**. `has_passed` reads the animation pool; the oracle needs the pool of `animation_playback.toml` (the allow list there) or a world with an `ActorAnimations`. Unit tests: none yet.
- `chbadshad_entrypoint_0` (`shadow::info`), `func_808000E0` (`shadow::draw`): ported, **not compared**. The draw needs the resource world (`model_of`, the model renderer: `ShadowKindWorld = ShadowWorld + ResourceWorld`) and its stubs.
- `chbadshad_entrypoint_2`, `_3` (`place_shadow_at_bone`, `place_shadow_by_state`): ported with a local trait `BonePositions` for `kit::skeleton::bone_position` (the other part's, not on main), **not compared**. Their oracle runs the whole placement chain (K1's `refresh`, `settle_on_floor`, `cast_to_floor`, the floor records, the deferred spawn); that chain has no oracle entry anywhere yet. Also open: `place_shadow` (entrypoint_1), `spawn_deferred` (entrypoint_4).
- No unit tests were written for the new functions (the oracle covers the compared ones); the shadow's four paths of C11 are open with the chain.
- Fragments done: `lib_rs.txt`, `mapping.toml`, `types.toml`, `deviations.md`, `decomp_notes.md`. No `deferred.toml` (nothing closed). The mapping fragment leaves the TUs `in_progress`.

### Deviations from the plan

| Plan id | Done instead | Why / evidence |
|---|---|---|
| Brief's function list (blink) | also ported `chblink_entrypoint_2`, `_3`, `_4` (F5 to F7) | K&R definitions the list missed; the TU is mine |
| T5 `ShadowWorld` (+ `DrawWorld`) | `ShadowKindWorld = ShadowWorld + ResourceWorld`; `first_update<W: ActorWorld>`, `update<W: ActorWorld + EngineWorld>` | the hooks reach only these; `DrawWorld` contains `ResourceWorld`; a narrower bound is satisfied by the plan's |
| F35 `W: ResourceWorld + ...` | `W: ActorWorld + ModelWorld + EngineWorld + ParticleWorld + SoundWorld + CameraWorld + DrawnPoints` | `ResourceWorld` adds animation, physics and the bridge it never uses |
| F14, F15, F35 call `skeleton::bone_position` / `drawn_point` | local traits `shadow::BonePositions`, `kit::stun_fx::DrawnPoints` | the items are the other part's and were not on main; the coordinator replaces the bound at integration |
| F8 `shadow::info` with data | hooks only, default data, `spawn: None` | Q-g1-9 (a); the generic spawn hook `func_80107C2C` is group 2's `construct_actor`, not a `SpawnHook` yet |
| F25 to F29 range, Q-g1-6 | none needed: `func_8010D640` always gives a position (player, else camera), through `player_or_camera_position_in_play` | the C: `func_8010D640` falls back to `func_800E3980` |
| `KitScripts` | new constant `STUN_PARTICLES` (the particle script place); `DEFAULT_LOOP_RANGE` | T8 |
| F33, F34 position | `Option<&Vec3>` (as `play_one_shot`, P2-10) | the original passes the pointer on |

### C lookups

| Function | Kind | What the C showed that the plan did not say |
|---|---|---|
| all of blink.c, audioloop.c, audioquick.c, fx.c, shad.c | read in full (rendering, rng, I/O) | `func_8010D640` falls back to the camera; `_1`'s volume is `$a1`; `_8`'s second parameter is unused; `fx_0` stores `phase_a` twice (plan §7 confirmed); the three blink entries `_2` to `_4` are K&R |
| `func_80105494` | plan unclear | returns the actor's path record (activity index != 0) or NULL; K1's `settle_on_floor` tests `path_focus == 0` instead (see findings) |

### Findings

- **[G, reachable]** `subaddiefx_entrypoint_0` writes both phases into the first phase field; reproduced (DEVIATIONS fragment).
- **[G/E, unknown]** K1's `shadow::settle_on_floor` tests `path_focus(owner) == 0`; the original tests the existence of the path record (`func_80105494`). Not changed here (uncompared chain); fragment row. The follow-up should compare `chbadshad_entrypoint_1` and fix it from the oracle.
- **[D]** `_1`'s volume register, `_2` without return, `_8`'s unused parameter, `fx_0`'s double store, K&R blink entries (DECOMP_NOTES fragment).
- **[A]** The blink's handle table is replaced by ownership; the adapter logs the original's three handle calls itself, so the stub log of those calls compares trivially.
- **[A]** The actors of the specs have a vertex radius of at least 1 (the model measuring returns at once; it is compared in `model_draw.toml`); the case's blink steps move value 0 or 1 and have delays of at least 0.05.
- **[E]** `stop_source` always returns `None`; `_2` has no defined return and is compared by effect.
- **B-10:** `set_target` has `b10` off (the speed is subnormal only for a ramp below 1e-38; the game's ramps are at least 0.034).

### Runner repository note

The runner branch on disk contains the animation rest adapters (`actors_framework_animation*.rs`), whose port items are not in this port branch; to build, the test copy of `port_tests/src/lib.rs` has those two `pub mod` lines and the animation registry entry commented out (`TESTING-ONLY (w11)`). `lib_rs.txt` has only my line; the coordinator resets the file.

### Runs

Oracle runs until green: 14 (single functions iterated; failures were adapter and spec setup, no port fault). Gate runs: port 3, runner see the final answer.

## sound_shadow-b (follow-up porter, w11)

Specifications added: `presentation_sound_shadow_chain.toml` (the shadow's placement chain), `presentation_sound_shadow_quick.toml` (the one-shots that wait for an animation), `presentation_sound_shadow_audioloop_boundary.toml` and `presentation_sound_shadow_fx_tie.toml` (boundary cases for the mutation gaps). Helpers of the adapter (not adapters, no registry entry): `actors_framework_presentation_sound_shadow_stubs`, `..._chain` and `..._quick`. Runner-side visibility changes in the animation rest's adapter (`actors_framework_animation.rs`, behaviour unchanged): `AnimWorld`, its field `call`, `Setup`, `Setup::of` and `table_op` are `pub(crate)`; the integration must carry these (they are the only edits outside my files).

### New oracle entries

| Original | Rust | Cases | Mismatches | How |
|---|---|---|---|---|
| `subaddieaudioquick_entrypoint_3` | `kit::audio::play_one_shot_at` | 421 | 0 | the animation rest's `AnimWorld` (controller pool for real, `has_passed` = `func_80101E14` for real) with the sound stubs |
| `subaddieaudioquick_entrypoint_4` | `kit::audio::play_one_shot_at_any` | 403 | 0 | the same; the list of times is an object of four floats, the last -1.0 |
| `func_8080028C_chbadshad` | `shadow::settle_on_floor` | 400 | 0 | floor pool, path pool, props, ray stub; after the two fixes below |
| `chbadshad_entrypoint_1` | `shadow::place_shadow` | 400 | 0 | the chain's world; the deferred push is logged as the original's `_chbaddiesetup_entrypoint_5` |
| `func_80800664_chbadshad` | `shadow::refresh` | 400 | 0 | |
| `func_8080078C_chbadshad` | `shadow::settles_this_frame` | 400 | 0 | |
| `func_8080086C_chbadshad` | `shadow::cast_to_floor` | 400 | 0 | the second cast after a miss returns the same stub object (a miss again): the retry is a unit test |
| `chbadshad_entrypoint_4` | `shadow::spawn_deferred` | 400 | 0 | registry, getter and spawn hook are stubs; the new actor is an object of the case |
| `chbadshad_entrypoint_2` | `shadow::place_shadow_at_bone` | 400 | 0 | `_subaddieskeleton_entrypoint_0` is a stub; the local trait `BonePositions` is kept (doc names its owner, the part `fade_draw`) |
| `chbadshad_entrypoint_3` | `shadow::place_shadow_by_state` | 400 | 0 | the list of states is `i16[4]` with the end mark -1 put in by the test |
| `subaddieaudioloop_entrypoint_5`, `_6` | (boundary spec) | 400 each | 0 | sound at the origin, listener on one axis at 2999.5, 3000, 3000.5, -3000 |
| `subaddiefx_entrypoint_0` | (tie spec) | 400 | 0 | camera at the origin, centre (0, 5, 0), shared sound (3, 4, 0): equal distances |

### Not compared (and what is missing)

- `chbadshad_entrypoint_0` (`shadow::info`): the original hands out the address of its descriptor, whose data is ROM and whose hooks are code; the port's `info` holds the hooks only (Q-g1-9 a). Nothing to compare bit by bit; marked \[A\].
- `func_808000E0_chbadshad` (`shadow::draw`): its oracle needs `model_of` for real (`ResourceWorld`: the model cache, resources, the renderer) and two actors (the shadow and its owner: the owner's alpha and its keep-size flag). K1-c2's resource world holds one actor and does not implement `CollisionWorld`/`PathWorld`/`DeferredWorld`, which the bound `ShadowKindWorld` also asks. Missing: a resource world with two actors; the scale rule is a pure helper (`drawn_scale`) with unit tests, the rest of the draw is the same calls as `model_draw.toml` compares.

### The settle_on_floor finding (outcome)

The oracle shows both suspected faults of K1's code on main and a third that reading had not found:
- **`cast_to_floor` rotation order (new).** `func_800F1988`'s first output is the tilt and its second the yaw (`out_mag`, `out_yaw`); the shadow stores `angles[0]`, `angles[1]` as the rotation's x and y. The port stored yaw in x and tilt in y. Caught in the first cases of `settle_on_floor`; fixed in `shadow.rs` (`x: split.tilt, y: split.yaw`). Every shadow cast onto the floor was affected.
- **`settle_on_floor` path follower.** The port asked `PathWorld::path_focus(owner) == 0`; the original asks whether the owner has a follower record at all (`func_80105494`, the index in the activity word's low 12 bits). Shown by the oracle first with the old test (the adapter's `path_focus` was implemented from the original's record: 16 of 400 `settle_on_floor` cases differed, an owner whose follower has focus entry 0), then fixed: `activity.path_follower().is_none()`; 0 mismatches. The adapter has no `path_focus` any more.
- The two fixes are faults of code on main, found by this rest (fixed and reported here, no DEVIATIONS row: they were port faults, not behaviour of the original).

### Findings

- **\[A\]** The ray's hit point lies within +-3000 and the stub's normal within +-0.7 per component (a normal outside the unit sphere makes the arcsine table read past, the original's float trap and the port's panic then differ in kind; real normals are unit).
- **\[A\]** `cast_to_floor`'s retry (the second ray after a miss) is not reachable by the stub mechanism (one object per stub); covered by the unit tests of `cast_down`.
- **B-10:** `settle_on_floor`, `place_shadow`, `refresh`, `cast_to_floor` and `spawn_deferred` have `b10` set: a height is the difference of two world coordinates, subnormal only for coordinates 1e-38 apart (DEVIATIONS 5, unreachable); the oracle showed the flush in 6 of 400 `settle_on_floor` cases with subnormal specials.
- **\[E\]** The code was refactored for tests without changing behaviour: `kit::audio::within_range`, `kit::stun_fx::{real_bone, nearer_to}`, `shadow::{cast_down, drawn_scale}`.

### Deviations from the plan (sound_shadow-b)

| Plan id | Done instead | Why / evidence |
|---|---|---|
| F12 `settle_on_floor` (C10: "owner has a floor record and no path follower") | the test is `activity.path_follower().is_none()` | the port on main asked `PathWorld::path_focus(owner) == 0` (the oracle: 16 of 400 cases differed) |
| F20 `cast_to_floor` (C18: `set_rotation` stores yaw and tilt of the normal) | x is the tilt, y the yaw | the oracle (rotation bytes of the shadow differed): `func_800F1988`'s first output is the tilt |
| T5/F11 `draw` bound | kept `ShadowKindWorld` (not narrowed) | narrowing to `ResourceWorld` would not make the draw comparable (it needs two actors) |
| F8 `info`, F11 `draw` | not compared | see "Not compared" above |

### C lookups (sound_shadow-b)

| Function | Kind | What the C showed that the plan did not say |
|---|---|---|
| `func_800F1988` | mismatch (oracle) | `out_mag` (first) is the arcsine of the XZ length, `out_yaw` second; the shadow's rotation is `angles[0]`, `angles[1]` |
| `func_801084B0` | plan unclear (the spawn's stubs) | passes `&owner` (a pointer to the local), converts the owner's position and yaw (`func_800EE904`, a float-to-int that traps), calls `func_80108C90` and re-finds the owner by its marker (`func_80106790`) |
| `func_80105494`, `func_8010A654`, `func_80104410` | plan unclear (allow lists) | the follower record by index (NULL for 0, no bounds test in `freelist_at`); the prop's solid bit through the marker's first word; the record getter with the spare record |

### Mutation check (sound_shadow-b)

First job `w11-0005` (137 mutants, before the one-shot entries): 126 caught, 8 caught-unit, 1 expected-equivalent, 2 survived. The predecessor's gaps m009 (timer exactly 0 after the step), m025 (default range 3001), m027 (range boundary) and m055 (equal camera distances) are caught now (the cases: blink timer and frame step both 0.016666668 / 0.033333335 / 0.25; the boundary spec; the tie spec). Survivors of the first job: **m078** (`cast_to_floor` clears the solid bit with `true`): the map's ray is a stub and cannot show the bit; closed by an assertion of the adapter (`segment_hit` panics when the owner's prop is solid, \[A\]: the original clears it for real before the stub). **m105** (`place_shadow` without its own store of the scale): equivalent, `refresh` stores the same scale (the original stores it twice).
Equivalent and unit-caught: m019 (the downward clamp with `<=`: the clamp runs only for a value that differs from its target, so an equal value is set to what it is) is `equivalent`; m024 (`Some(-1)` as a range) and m062 (`Some(-1)` as a bone) are `caught-unit` through the pure helpers `within_range` and `real_bone` (the adapter maps the original's -1 to `None`); m004, m059 and the four `drawn scale` mutants are `caught-unit`.
Final job `w11-0007` (a repeat of `w11-0006` on the tree that holds this report, because the report is part of the hashed tree; `--only` the 19 mutants that needed a round: the first job's survivors, the unit-caught and equivalent ones, and the 8 new one-shot mutants; result at `/home/lukas/banjo-tooie_refactoring/workers/w11/mut/w11-0007/result.md`, run on the final tree): 9 caught, 8 caught-unit, 2 expected-equivalent (m019, m105), 0 survived, 0 build-error, 0 not-applied. m078 is caught now (the adapter's assertion), m137 to m143 (the one-shots) are caught by the oracle. The whole set is 145 mutants; the first full job (`w11-0005`) had no build-error or not-applied either.
source hash of the result = source hash of the final tree: yes (the hash line is in the final answer: it cannot be in the hashed report itself)

### Gate and runs (sound_shadow-b)

- Port: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` (269 tests of `actors::framework`), `cargo doc --no-deps -p bt_game_core` with `RUSTDOCFLAGS=-D warnings`, `check_mapping.py tree` and `coverage`, `lint_port.py`, `spec_skeleton.py --check` (8 specs): pass.
- Runner: `cargo fmt`, `cargo clippy --release --all-targets -- -D warnings` (pass line: `Finished release`), the oracle test (24 entries, 0 mismatches): pass.
- `gate_full.sh 11 --no-stamp`: first run RED (2 of 392: the overlay sweep `i20_further_overlays` named three of my functions, because `subaddiefx_entrypoint_1` (the predecessor's) and the two new one-shots pass overlay data addresses and lacked the `overlay_window` input the other overlay specs carry; and `actors_framework_player_sense`, see below), second run GREEN (392 passed, 228 s).
- **Runner copy skew (environment, not a finding):** the worker's runner copy was older than the port base: the specs `player_sense_notice.toml` (port base) had no adapter and `player_sense.toml` had arms missing (`no adapter for player_touches_sphere`, ...), so `actors_framework_player_sense` failed independently of this unit. I copied main's `actors_framework_player_sense.rs`, `actors_framework_player_sense_notice.rs` and their two test files into my runner copy (and their `pub mod` line); they are main's own files, nothing to integrate. `lib.rs` of my copy also carries my helper `pub mod` lines (`..._chain`, `..._quick`, `..._stubs`).
- Oracle runs of the follow-up until green: about 45 (one function at a time while the chain's world and the specs were built; the failures were adapter or spec setup except the two faults above). Gate runs: port 3 (script), `gate_full` 2.
- One internal compiler error: none.

### Deferred entries closed

None (`deferred.toml` not needed).

### Decisions a reviewer should check

- The two fixes in `shadow.rs` (rotation order, path follower test), with their oracle evidence above.
- The refactors for unit tests (`within_range`, `real_bone`, `nearer_to`, `cast_down`, `drawn_scale`): behaviour unchanged, the oracle is green.
- The adapter's assertion that the owner's prop is not solid at the ray (assumption \[A\]).
- The visibility changes in the animation rest's adapter (`pub(crate)`: `AnimWorld`, its `call`, `Setup`, `Setup::of`, `table_op`).
- The boundary and tie specs are copies of the loop sounds' and the stun effect's with narrowed ranges (the stub's camera at the origin).
