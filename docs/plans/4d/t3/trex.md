# Plan: actors::transformations::trex::states (from bs/trexlarge.c, bs/trexsmall.c, decomp dd255b2)

Group conventions G1 to G8 and the group questions Q-4dT3-1 to -5: `stony.md` §1, §11.

## 1. Summary

The two T-Rex forms of Terrydactyland: the small one (class 16,
`StateClass::TREX_SMALL`, states 0x13B to 0x146) and the large one (class
17, `TREX_LARGE`, 0x147 to 0x152). Each has twelve states in the same
order of getters (landing, death, drone, fall, jump, flinch, knockback,
rest, roar, run, idle, walk), a session (stick zones, shadow, hit
spheres, collision size, gravity, egg option), the stick's speed, two
"next state" choosers and the roar-range test the attack classifier
calls (`TransformationsWorld::{small,large}_trex_roar_reaches`).

**Q-4d-6 decided: separate modules with shared helpers.** The two TUs
share their order and about half their functions, but the session, the
roar, the death, the interrupt filter and the per-frame helper are
different code, not different numbers. One parameterised module would
put a `match size` into most hooks. So:

- `trex/states/mod.rs`: what both use: `TrexSize`, the tuning records
  (`Stride`, `JumpTuning`, `IdleCues`, `RoarReach`), the shared
  helpers H1 to H9 (§5), the scratch byte views both read, the bounds
  `TrexBounds`, the thin hooks (G6).
- `trex/states/large.rs` and `trex/states/small.rs`: each family's
  session, its own helpers, its 48 hooks, its 12 getters and its
  roar-range entry point.

Every merge says its case: **duplicates** (one item carries both
aliases) or **copies that differ** (one helper, the difference as a
`TrexSize` or a tuning record; where the originals are table entries or
interface entry points both stay as their own items over the helper).

## 2. Contract (ids C…)

All functions: no division. The stop points and wraps are named in
their rows; everything else "none". Calls in order; "G4" marks an
argument-less K&R call that is the function's first call ($a0 still
holds the player; every one checked in the C, and `func_80800154`'s in
the assembly of `oracle_build/us`).

| Id | Original(s) (callers) | Reads / writes | Calls | Stop / wrap | Raw values; domain | Adapter |
|---|---|---|---|---|---|---|
| C1 | L `func_80800000`, `_8080000C`, `_80800024` (ground grace: L landing, run, idle, walk) | word 3 (+0x168) | – | `0C`: decrement only if the word as `i32` is > 0; `24`: the word compared **unsigned** with 1 (the literal is `1u`): true only for 0 | word any value (random at entry) | – |
| C2 | L `func_80800034`, `func_80800044` (fall frames: L fall, jump) | word 2 (+0x164) | `44`: `position`, `displacement`, `height_above_floor`, `stable`, `vertical_velocity`, `contact` (in this order); all five tests true (contact, not stable, height < 70, displacement y < 5, vertical velocity < -100): word := `min_f32(word + 1, 100)` converted back to `i32`; else 0. `34`: word as `i32` >= 4 | `word + 1` wraps (`wrapping_add`); the conversion cannot stop (the value is at most 100 and at least `i32::MIN`); `truncate_to_i32` all the same | word any | – |
| C3 | L `func_80800140`, S `func_80800000` (roar requested; H8) | – | L: `pressed(B)`; S: `pressed(B)` and only then `ability_learned(AbilityId(0x20))` | – | – | the `&&` short-circuits |
| C4 | L `func_80800160`, S `func_8080003C` (jump requested; H7) | – | `pressed(A)` | – | – | – |
| C5 | L `func_80800180` (interrupt filter), `func_8080024C`, `func_80800270`, `func_80800294` | byte 1 (+0x15D) | `interrupt()`: the eleven hit and squash codes (0x20, 0x21, 0x2E, 0x4E, 0x51, 0x52, 0x59 to 0x5C, 0x91) → `set_reply(IGNORED)`; `CAVE_GUARD_PRESENT` (0x7E) → byte 1 := 2; else the fallback hook (`answer_interrupt`, or the drone's). `294` (roar): the four control codes (0x1C, 0x1D, 0x1E, 0x25) → nothing [G4]; else `24C` | – | interrupt any `InterruptId` | – |
| C6 | S `func_8080005C`, `func_8080007C` | – | `5C`: `answer_interrupt` [G4]; `7C` (roar): the four control codes → nothing, else `answer_interrupt` [G4] | – | – | – |
| C7 | L `func_808002E0`, S `func_80800154` (move next state; H5) | L: word 3 | L: grace over (C1) first; `zone()` [S: G4]: 0 idle, 1 walk, 2 run; `current()` differs → that state; C3 → roar; (L: grace over and) `is_falling_far` → fall; C4 → jump | **zone outside 0 to 2: the original reads a stack slot never written** (`$sp+28`, both TUs; checked in the assembly): panic, DEVIATIONS row (Q-4dT3-7) | `next` in; zone 0 to 2 expected | L's third argument is the literal 1 at all callers (O5: literal, the three call sites) |
| C8 | L `func_808003C4`, S `func_8080020C` (stand next state; H6) | L: word 3 | as C7 but zone 0 keeps `next`, no current-state test, and `wants(EnterFirstPerson)` → `drone_state(Look)` between the zone and C3 | none (no undefined local: zone 0 has an arm and other zones keep `next`) | – | L: literal 1 (O5, three callers) |
| C9 | L `func_808004B4`, S `func_808002B8` (stick speed; H1) | – | `zone_position()`, `zone()`: 0 → target speed 0; 1 → `lerp(position, 100, L 400 / S 300)`; 2 → `lerp(position, L 400 / S 300, L 1000 / S 600)`; other zones nothing | – | zone any | – |
| C10 | L `bstrexlarge_entrypoint_1`, `_2`, `_3` (session) | bytes 1, 2, words 2 | leave (unless `next_is(TREX_LARGE)`): `pop_zones`, `set_zoom_scales(1, 1)`, shadow 1, `HitSpheres::restore`, `reset_size`, `set_probe_top(0)`, `reset_gravity`, `skip_water_surfaces(false)`, egg option `NO_CYCLE` off. Enter (unless `previous_is`): `push_zones`, zone maxima 0.12, 0.6, 1.0, `set_zoom_scales(1.75, 0.75)`, shadow 6, `save`, sphere 0 radius 180 height 0, sphere 1 radius 240 height 0, `set_size(400, 270)`, probe top 400, gravity -3000, skip water on, egg option on, byte 1 := 0, byte 2 := 0, word 2 := 0. Update: byte 1 decremented if not 0 | – | – | – |
| C11 | S `bstrexsmall_entrypoint_1`, `_2`, `_3` (session) | bytes 2, 4 (+0x15E, +0x160) | leave: C13(0), `pop_zones`, shadow 1, `restore`, `reset_size`, probe top 0, `reset_gravity`, egg option off. Enter: byte 2 := 0, C13(1), `push_zones`, maxima as C10, shadow 1.5, `save`, spheres 70 / 80 with heights 0, `set_size(100, 56)`, probe top 125, gravity -3000, egg option on. Update (the roar's fade): source byte not 0 and mode `Fading`: `source_volume(source)`, `max_i32(0, volume - frame_time × 60000)` with the float converted to `i32`; not 0 → `set_source_volume`; 0 → C13(1) | **stop: the conversion (`truncate_to_i32`, PORTING_GUIDE §6.1) for a frame time that makes the product leave `i32`** (O9: the stopping input is the frame time) | mode byte any | `func_800C3920`'s two extra arguments dropped (G4's rule: the callee reads the source only) |
| C12 | S `func_80800680` (dust ring, death) | – | `puff_low(angle, 230)` for angle 0, 45, … 315 | none (the float sum is exact) | – | – |
| C13 | S `func_808000C8` (roar sound) | bytes 2, 4 | mode byte 0 before → source byte := 0; mode byte := mode; 0, 1: source not 0 → `finish_source`, source := 0; 2: source := `start_source(0, the overlay's sound description)` stored as a byte; 3: nothing | the source id stored as `u8` (truncation as the original's `sb`) | mode 0 to 3 (G1: `RoarSound::of`) | the description is ROM content (Q-4c5-13's reference type) |
| C14 | landing: L `func_80800560`, `_580`, `_5D4`, ep0; S `func_80800364`, `_384`, `_3D0`, ep0 | L word 3 | exit: session leave [G4]. Enter: session enter [G4], `set_modes(1,3,3,2)`, bounded yaw speed (L 300, 3.5; S 500, 6.5); L grace := 5. Update: L grace step, S `align_to_floor(false)`; session update; `is_stopped` → idle; C8 | – | – | – |
| C15 | death: L `func_80800834`, `_854`, `_874`, ep4 (session only); S `func_8080070C`, `_744`, `_818`, ep4 | S byte 0, float 0 | S enter: float 0 := 250; the controller (reset, smooth off, index 0x148, subrange 0 to 0.12, duration 4.5, once, start); `start_death_with_camera(float 0, 800, -2400, 10)`; `Pitch::set_rate(1000, 12)`; `play_random_cry(1.4)`; byte 0 := 0. Update: `update_death`; target speed := float 0; phase 0: `about_to_land(0x5A)` → 1; 1: `is_stable` → voice 0x428 (1.0, 0x4650), rumble request (1, 1, 0.4), C12, `play_death_cry_low`, `set_end_and_duration(0.6, 2.5)`, → 2; 2: float 0 := `max_f32(float 0 - 7, 0)`, > 140 → `puff_cycle`, controller stopped → `set_end(1)`, → 3, float 0 := 0; 3 nothing; `set_state(NONE)`. Exit: `leave_death` [G4], pitch and roll ideals 0. No session call (as the original) | – | phase byte any (G1) | – |
| C16 | drone: L `func_808008A8`, `_8D0`, `_8F8`, ep5; S `func_80800998`, `_9C0`, `_9E8`, ep5 | – | exit: session leave [G4], `drone_exit`; enter: session enter [G4], `drone_enter`; update: `drone_update` [G4], session update | – | – | – |
| C17 | fall: L `func_80800934` (= S `func_80800A24`, H2), `_A00`, `_A20`, `_A50`, ep6; S `_AF0`, `_B10`, `_B40`, ep6 | byte 0; L word 2 | setter: 1 the controller (reset, index 0x1D1, duration 4.0, subrange 0 to 0.715, once, start 0.45, start); 2 `set_end_and_duration(1, 0.8)`; byte 0 := phase **after**. Enter: session enter [G4], byte 0 := 0, setter 1. Exit: session leave. Update: session update [G4], C9; 1: `about_to_land(0x82)` → 2; 2: L: C2's count, `is_stable` or C2's test → `settle_steps`, target speed 0, landing; S: `align_to_floor(false)`, `is_stable` → `refresh_footsteps`, target speed 0, landing; one `set_state` | – | phase byte any | – |
| C18 | roar reach: L `bstrexlarge_entrypoint_7`, S `bstrexsmall_entrypoint_7` (H4) | – | `position`, `distance_squared_xz(position, target)`: < near → true; > far → false; `faces_away_from(target, 90)` false → false; else true. L near 160000 far 2250000; S 40000, 250000 | – | target any `Vec3` (the classifier's) | – |
| C19 | jump: L `func_80800BC4`, S `func_80800CA4` (H3); L `_DAC`, `_DD8`, `_E08`, ep8; S `_E94`, `_EC0`, `_EF0`, ep8 | byte 0 | setter: byte 0 := phase **first**; 1: the controller (reset, index 0x1D1, duration 2.2, subrange 0 to 0.715, once, start 0.194, start), `set_modes(1,1,3,6)`, ideal yaw := stick angle in view (only for a distance not 0), target yaw := ideal, horizontal velocity (ideal, target speed), vertical velocity (L 900, S 1100), gravity (L -1350, S -1800), one random draw > 0.5 → sound 0x4D8 else 0x4D9 with `play_sound_random_pitch(pitch L 0.5 to 0.55, S 1.3 to 1.35; volume L 25000, S 22000)`; 2: `set_end_and_duration(1, 0.8)`; 0: gravity -3000. Exit: setter 0, session leave. Enter: session enter [G4], byte 0 := 0, setter 1. Update: session update; `velocity()`; A released and velocity y > 0 → `reset_gravity`; 1: C9, `about_to_land(0x82)` → 2; 2: L: C9, C2's count, stable or long fall → `settle_steps`; S: `align_to_floor(false)`, C9, stable → `refresh_footsteps`; then target speed 0, landing | one draw | phase byte any | the draw's order (before the sound) |
| C20 | flinch: L `func_80800F2C`, `_F4C`, `_F6C`, ep9 (session only); S `func_80801004`, `_102C`, `_106C`, ep9 | – | S exit: `end_knockback` [G4], session leave; enter: session enter, `start_knockback(1)`, `play_knockback_animation(0x147, 0.69)`; update: session update, `is_at(0.5)` → eyes open, `knockback_done` → idle | – | – | – |
| C21 | knockback: L `func_80800FA0`, `_FC8`, `_1008`, ep10; S `func_808010E8`, `_1110`, `_1150`, ep10 | – | as S's flinch with mode 2 and no eyes; L's enter session enter [G4] | – | – | – |
| C22 | rest: L `func_80801060`, `_1088`, `_10B0`, ep11; S `func_808011A8`, `_11D0`, `_11F8`, ep11 | – | exit: `leave_rest` [G4], session leave; enter: session enter [G4], `enter_rest`; update: `update_rest` [S: G4] → `state_after_rest`; session update; one `set_state` | – | – | – |
| C23 | L roar: `func_80801110`, `_11A8`, `_1208`, `_1230`, `_1244`, `_126C`, `_12EC`, ep12, interrupt C5 | bytes 1, 2; word 1 (+0x160) | enter: session enter [G4], `play_once_smooth(0x1D0, 3.1)`, `set_modes(1,3,8,2)`, bounded yaw (55, 0.8), target speed 0, word 1 := -1, byte 2 := byte 1. Update: the controller's timer first, session update; byte 2 not 0 → `model_bone_overrides()`, `set_weight(1)`, angle = `remap_clamped(timer, 0.75, 1, -25, 0)`, rotation overrides of bones 1 and 0x12 by (angle, 0, 0) with weight 1; `in_cutscene()` and turn mode 8 → turn mode 2; timer in [0.3, 0.7] → `send_message_around(position, LARGE_ROAR, slot)`; `is_at(0.13)` → start shake: position, word 1 := `start_shake_at(UP, 30, 1, position)`, voice 0x56C (1.0, 0x7FFF), sphere 2 bone 1, radius 600, rumble request (1, 1, 5); `is_at(0.9)` → end shake: word 1 not -1 → `set_shake_decay(word 1, 0.86)`, sphere 2 radius 0, rumble force (1, 0.1, 0.5); `is_stopped` → idle. Exit: session leave [G4], end shake [G4], byte 2 := 0 | **no bone-override list (`None`): the original writes through null: panic, DEVIATIONS row** | word 1 any (random at entry, then -1) | the shake handle is a stub result |
| C24 | S roar: `func_80801258`, `_1294`, `_13E8`, `_1414`, `_1438`, ep12, interrupt C6 | bytes 0, 1 | phase setter: old byte 0 = 2 → `send_message_around(position, SMALL_ROAR_SHORT, slot)`, = 3 → `SMALL_ROAR_LONG` [the K&R call's third argument dropped, G4]; byte 0 := phase; 0: C13(3); 1: session enter, `play_once_smooth(0x1D0, 3.1)`, `set_modes(1,3,8,2)`, bounded yaw (55, 0.8), target speed 0, byte 1 := 1; 2: subrange 0 to 0.29; 3: subrange 0 to 0.49. Exit: session leave [G4], setter 0. Enter: byte 0 := 0, setter 1. Update: session update; cutscene and turn mode 8 → 2; 1: `is_at(0.13)` → C13(2); B just released → byte 1 := 0; `is_at(0.2)` → setter 3 if byte 1 else 2; 2: `is_at(0.25)` → C13(3), stopped → idle; 3: `is_at(0.45)` → C13(3), stopped → idle | – | phase byte any | – |
| C25 | run, walk: L `func_808014A4`, `_14C4`, `_1574`, ep13, `_17DC`, `_17FC`, `_18AC`, ep15; S `func_808015BC`, `_15DC`, `_1688`, ep13, `_1970`, `_1990`, `_1A3C`, ep15 | L word 3 | exit: session leave [G4]. Enter: session enter, H9 with the stride (animation 0x1CF / 0x1CE, 0.7 / 1.2; modes (2,3,1, L 14 / S 2); bounded yaw L (300, 3.5) S (500, 6.5); duration range 0.1 to 10; speed range L run (400, 1000, 1, 0.6), L walk (100, 400, 1.5, 1), S run (300, 600, 0.86, 0.48), S walk (100, 300, 1.15, 0.61); duration scale 1); L grace := 5. Update: L: grace step, session update, C9, `step_variant_at_frame` ×2; S: session update [S run: G4], C9, `align_to_floor(false)`, `step_at_frame` ×2 (run 0.5702 → 3, 0.0702 → 4; walk 0.8977 → 3, 0.3977 → 4); C7 | – | – | – |
| C26 | idle: L `func_80801604`, `_1634`, `_16B4`, ep14; S `func_80801718`, `_1748`, `_1844`, ep14 | L word 3 | exit: `stop_sequence` [G4], eyes open, session leave. Enter: L session enter, `play_loop_smooth(0x1D2, 8.5)`; S session enter, the controller (reset, transition 0.5 if the previous state is the small roar else 0.2, index 0x1D2, duration 8.5, start 0.13, loop, start); `set_modes(1,3,2,2)`, bounded yaw (L 300, 3.5; S 500, 6.5), target speed 0, `start_sequence(IDLE)`; L grace := 5. Update: L grace step [G4], S `align_to_floor(false)`; session update; H9's cues; C9; C8 | – | – | – |
| C27 | the 24 getters (ep0, 4, 5, 6, 8 to 15 of each TU) | – | – | – | `script` closed (4c T7) | `Call::address_of` (Q-4d-3) |

Exceptions: none to O6, O7, O8. **O7 checked** for H5 and H6 (each the
original helper of three call sites). The phase setters store as the
originals do: the fall's after its calls, the jump's and the small
roar's before.

## 3. State (ids T…)

| Original | Class | Becomes |
|---|---|---|
| +0x15C byte (both) | the scratch (4c T30) | `phase` / `set_phase` (G2) |
| L +0x15D byte | scratch | `guard_window` / `set_guard_window` (frames left of the cave guard's last interrupt) |
| L +0x15E byte | scratch | `looks_down` / `set_looks_down` (the roar lowers its head) |
| L +0x160 word | scratch | `roar_shake_mut -> &mut u32` (raw; −1 none; `ShakeRef(word as i32)` at the use) |
| L +0x164 word | scratch | `fall_frames_mut -> &mut u32` (signed at the use) |
| L +0x168 word | scratch | `ground_grace_mut -> &mut u32` (signed and unsigned uses as C1) |
| S +0x15D byte | scratch | `roar_held` / `set_roar_held` |
| S +0x15E byte | scratch | `roar_sound` / `set_roar_sound_byte` (the mode, G1 `RoarSound`) |
| S +0x160 byte | scratch | `roar_source` / `set_roar_source` (the sound source id, 0 none) |
| S +0x16C float | scratch | `death_speed_mut -> &mut f32` (floats[0]) |
| `D_80801990` … (L, 12 tables), `D_80801B08` … (S, 12) | code | the getters' `match` |
| `D_80801AF0_bstrexsmall` (24 bytes) | the roar's sound description, ROM content | read from the ROM by 4c-5's reference type (Q-4c5-13); no value in the port's source |

No static, no state memory (no `_bastatemem_entrypoint_0` in either TU).

## 4. Types (ids T…)

```rust
// trex/states/mod.rs
/// T1 (fixed). Which T-Rex a shared helper serves.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum TrexSize { Small, Large }
/// T2 (fixed) [G1]. The fall's and the jump's phases (byte 0; both sizes).
enum FallPhase { Ended = 0, Falling = 1, Landing = 2 }      // + of(u8)
enum JumpPhase { Ended = 0, Rising = 1, Landing = 2 }
/// T3 (fixed). The differences of the shared helpers (code literals, consts per size).
pub(super) struct Stride { animation: AssetId, duration: f32, physics: PlayerPhysicsMode,
    yaw_limit: f32, yaw_rate: f32, speeds: [f32; 4] }
pub(super) struct JumpTuning { vertical_velocity: f32, gravity: f32, pitch: (f32, f32), volume: i32 }
pub(super) struct IdleCues { first: f32, random: (f32, f32), third: f32, fourth: f32 }
pub(super) struct RoarReach { near_squared: f32, far_squared: f32 }
/// T4. The family bounds of both sizes (one bundle, 4d §4.1).
pub trait TrexBounds: PlayersState + StateMachineWorld + PlayerStatesWorld + PlayerInputWorld
    + PlayerCollisionWorld + AppearanceWorld + PlayerEffectsWorld + MovementWorld
    + ProgressWorld(4b) + EngineWorld + SoundWorld(4b) + CameraWorld(4b, R-up) + CutsceneWorld(4b)
    + SpatialWorld(4b, R-up) {}
// small.rs
/// T5 [G1]. The small death's phases: falling, bouncing, sliding, lying.
enum DeathPhase { Falling = 0, Bouncing = 1, Sliding = 2, Lying = 3 }
/// T6 [G1]. The small roar's phases (byte 0) and its sound's modes (byte 2).
enum RoarPhase { Ended = 0, Start = 1, Short = 2, Long = 3 }
enum RoarSound { Ended = 0, Silent = 1, Playing = 2, Fading = 3 }
```

Catalogue: `TrexSize`, the four tuning records (origin: the literals
of both TUs), the phase enums. A `match size` stands only in H3 (none)
and H5, H6, H8 (the state ids and the roar test).

## 5. Functions (ids F…)

**Shared helpers (`mod.rs`)**

| Id | Original(s) | Rust item | Case | Row |
|---|---|---|---|---|
| H1 | L `func_808004B4`, S `func_808002B8` | `apply_stick_speed(world, player, size)` | copies that differ (the lerp ranges by size) | C9 |
| H2 | L `func_80800934`, S `func_80800A24` | `set_fall_phase(world, player, FallPhase)` | **duplicates** (one item, both aliases) | C17 |
| H3 | L `func_80800BC4`, S `func_80800CA4` | `set_jump_phase(world, player, JumpPhase, &JumpTuning)` | copies that differ (four literals) | C19 |
| H4 | L `bstrexlarge_entrypoint_7`, S `bstrexsmall_entrypoint_7` | `roar_reaches(world, player, target, &RoarReach)`; entry points `large::roar_reaches`, `small::roar_reaches` (aliases there) | copies that differ: two entry points over one helper | C18 |
| H5 | L `func_808002E0`, S `func_80800154` | `move_next_state(world, player, size, next) -> PlayerStateId` | copies that differ (ids, L's grace check, the roar test) | C7 |
| H6 | L `func_808003C4`, S `func_8080020C` | `stand_next_state(world, player, size, next)` | copies that differ | C8 |
| H7 | L `func_80800160`, S `func_8080003C` | `jump_requested(world, player) -> bool` | **duplicates** | C4 |
| H8 | L `func_80800140`, S `func_80800000` | `roar_requested(world, player, size) -> bool` | copies that differ (S adds the ability) | C3 |
| H9 | the walk and run enters' common calls (4 originals, below) and the idle updates' four cues (2 originals) | `start_stride(world, player, &Stride)`, `play_idle_cues(world, player, &IdleCues)` (no alias: parts of functions) | copies that differ, inside hooks that stay their own | C25, C26 |
| H10 | – (table entries `_basudie_entrypoint_11`, `_bsdrone_entrypoint_3`) | `death_interrupt_hook`, `drone_interrupt_hook` (thin, G6) | – | – |

**Large (`large.rs`, 72 originals)**

| Id | Original(s) | Rust item | Row |
|---|---|---|---|
| L1 | `func_80800000`, `_8080000C`, `_80800024` | `start_ground_grace`, `step_ground_grace`, `ground_grace_over` (private) | C1 |
| L2 | `func_80800034`, `func_80800044` | `fell_long_enough`, `count_fall_frames` | C2 |
| L3 | `func_80800180`, `_24C`, `_270`, `_294` | `filter_interrupt(world, player, fallback: StateHook<W>)`, `answer_interrupt_hook`, `drone_answer_hook`, `roar_interrupt` | C5 |
| L4 | `bstrexlarge_entrypoint_1`, `_2`, `_3` | `leave_large_trex_session`, `enter_large_trex_session`, `update_large_trex_session` | C10 |
| L5 | `func_80800560`, `_580`, `_5D4`; ep0 | `landing_exit`, `landing_enter`, `landing_update`; `landing_hook` | C14, C27 |
| L6 | `func_80800834`, `_854`, `_874`; ep4 | `death_exit`, `death_enter`, `death_update`; `death_hook` | C15 |
| L7 | `func_808008A8`, `_8D0`, `_8F8`; ep5 | `drone_*`; `drone_hook` | C16 |
| L8 | `func_80800A00`, `_A20`, `_A50`; ep6 | `fall_*`; `fall_hook` | C17 |
| L9 | `bstrexlarge_entrypoint_7` | `roar_reaches` (over H4) | C18 |
| L10 | `func_80800DAC`, `_DD8`, `_E08`; ep8 | `jump_*`; `jump_hook` | C19 |
| L11 | `func_80800F2C`, `_F4C`, `_F6C`; ep9 | `flinch_*`; `flinch_hook` | C20 |
| L12 | `func_80800FA0`, `_FC8`, `_1008`; ep10 | `knockback_*`; `knockback_hook` | C21 |
| L13 | `func_80801060`, `_1088`, `_10B0`; ep11 | `rest_*`; `rest_hook` | C22 |
| L14 | `func_80801110`, `_11A8`, `_1208`, `_1230` | `start_roar_shake`, `end_roar_shake`, `finish_roar`, `prepare_roar` (private) | C23 |
| L15 | `func_80801244`, `_126C`, `_12EC`; ep12 | `roar_*`; `roar_hook` | C23 |
| L16 | `func_808014A4`, `_14C4`, `_1574`; ep13 | `run_*`; `run_hook` | C25 |
| L17 | `func_80801604`, `_1634`, `_16B4`; ep14 | `idle_*`; `idle_hook` | C26 |
| L18 | `func_808017DC`, `_17FC`, `_18AC`; ep15 | `walk_*`; `walk_hook` | C25 |

Plus the large's aliases on H1 to H8 (seven: `004B4`, `00934`, `00BC4`,
`002E0`, `003C4`, `00160`, `00140`; ep7 on L9).

**Small (`small.rs`, 65 originals)**

| Id | Original(s) | Rust item | Row |
|---|---|---|---|
| S1 | `func_8080005C`, `_7C` | `answer_interrupt_hook`, `roar_interrupt` | C6 |
| S2 | `func_808000C8` | `set_roar_sound(world, player, RoarSound)` | C13 |
| S3 | `bstrexsmall_entrypoint_1`, `_2`, `_3` | `leave_small_trex_session`, `enter_…`, `update_…` | C11 |
| S4 | `func_80800364`, `_384`, `_3D0`; ep0 | `landing_*`; `landing_hook` | C14 |
| S5 | `func_80800680`, `_70C`, `_744`, `_818`; ep4 | `puff_dust_ring` (private), `death_*`; `death_hook` | C12, C15 |
| S6 | `func_80800998`, `_9C0`, `_9E8`; ep5 | `drone_*`; `drone_hook` | C16 |
| S7 | `func_80800AF0`, `_B10`, `_B40`; ep6 | `fall_*`; `fall_hook` | C17 |
| S8 | `bstrexsmall_entrypoint_7` | `roar_reaches` (over H4) | C18 |
| S9 | `func_80800E94`, `_EC0`, `_EF0`; ep8 | `jump_*`; `jump_hook` | C19 |
| S10 | `func_80801004`, `_102C`, `_106C`; ep9 | `flinch_*`; `flinch_hook` | C20 |
| S11 | `func_808010E8`, `_1110`, `_1150`; ep10 | `knockback_*`; `knockback_hook` | C21 |
| S12 | `func_808011A8`, `_11D0`, `_11F8`; ep11 | `rest_*`; `rest_hook` | C22 |
| S13 | `func_80801258`, `_1294` | `send_roar_message`, `set_roar_phase` (private) | C24 |
| S14 | `func_808013E8`, `_1414`, `_1438`; ep12 | `roar_*`; `roar_hook` | C24 |
| S15 | `func_808015BC`, `_15DC`, `_1688`; ep13 | `run_*`; `run_hook` | C25 |
| S16 | `func_80801718`, `_1748`, `_1844`; ep14 | `idle_*`; `idle_hook` | C26 |
| S17 | `func_80801970`, `_1990`, `_1A3C`; ep15 | `walk_*`; `walk_hook` | C25 |

Plus the small's aliases on H1, H2, H3, H5 to H8 (`002B8`, `00A24`,
`00CA4`, `00154`, `0020C`, `0003C`, `00000`).

**Counts.** 137 originals (72 + 65): 123 ported as their own items, 14
merged pairwise into 7 shared helpers (H1 to H3, H5 to H8: two
duplicates, five copies that differ), the two roar-reach entry points
ported over H4; none split, deferred or dropped. Signatures compiled in
`workers/p4d/t3/src/trex/{mod,large,small}.rs`.

**Calls** (G7; R-up marks a demand, Q-4dT3-2 / Q-4dT3-6):

| Original | Rust | Level |
|---|---|---|
| `func_8009E74C`, `_E77C`, `bs_getCurrentState`, `bs_getPreviousState`, `func_8009E6EC`, `func_8009E830` | `StateMachine::next_is`, `previous_is`, `current`, `previous`, `interrupt`, `set_reply` | 1 |
| `bastick_*` | `Stick::push_zones`, `pop_zones`, `set_zone_max`, `zone`, `zone_position`, `distance` | 1 |
| `func_800A4D6C` | `CameraWorld::set_zoom_scales(player, flat, height)` (R-up on 4b; 4b g3 `player_control` F22) | 4 |
| `func_80092864` | `PlayerModel::set_shadow_scale` | 1 |
| `func_8009E474`, `_E4AC`, `_E53C`, `_E55C`, `_E5A4` | `HitSpheres::restore`, `save`, `set_height`, `set_radius`, `set_bone` (4c-4 F10) | 1 |
| `func_800959C8`, `_95A40`, `_9590C`, `_95964` | `PlayerCollision::set_size`, `reset_size`, `set_probe_top`, `skip_water_surfaces` | 1 |
| `func_800947EC` | `EggSelection::set_option(NO_CYCLE, on)` | 1 |
| `baphysics_*`, `func_8009BB24` | `Physics::{set_gravity, set_target_speed, target_speed, set_target_yaw, set_horizontal_velocity, set_vertical_velocity, vertical_velocity, velocity}`; `reset_gravity` (R-up, as stony) | 1, 4 |
| `func_8009C128`, `func_80096394`, `_962D4`, `_96518`, `_9650C` | `Position::get`, `PlayerCollision::displacement`, `height_above_floor`, `stable`, `contact` | 1 |
| `yaw_*`, `func_8009BF5C`, `_BFE4`, `baroll_setIdeal`, `func_8009D2E4`, `_D2D8`, `func_8009D3A8` | `Yaw::{set_bounded_speed, ideal, set_ideal}`; `Pitch::set_ideal`, `set_rate`; `Roll::set_ideal`; `TurnControl::mode`, `set_mode`; `Player::align_to_floor(false)` | 1, 2 |
| `func_8008DD04`, `_DF8C`, `player_isStable`, `func_8008DAE8` | `Player::is_falling_far`, `about_to_land`, `is_stable`; `PlayerInputWorld::faces_away_from` | 2, 4 |
| `bakey_pressed`, `bakey_released`, `bakey_newlyReleased`; `bainput_should_enter_first_person`; `_badrone_entrypoint_24` | `Buttons::pressed`, `released`, `just_released`; `wants(EnterFirstPerson)`; `drone_state(Look)` | 1, 4 |
| `func_800C6E38` | `ProgressWorld::ability_learned(AbilityId(0x20))` (4c interface; 4b) | 4 |
| `anctrl_*`, `func_8008B1C8`, `baanim_*`, `func_8008C9F0`, `_8008CA30` | `AnimationController::{reset, set_smooth_transition, set_transition_duration, set_animation_index, set_subrange, set_duration, set_playback_type, set_start, start, timer, is_stopped}`; `PlayerAnimation::{controller_mut, play_loop_smooth, play_once_smooth, set_duration_range, set_speed_range, set_duration_scale, set_end, set_end_and_duration, is_stopped, is_at}` | 1 |
| `func_8009FFD8`, `bs_setState` | `set_modes`, `set_state` | 4 |
| `func_8009DF18`, `_DEC0`, `_DBB0`, `_D820`, `_E058` | `play_voice_with_volume`, `play_voice_random`, `play_sound_random_pitch`, `play_random_cry`, `play_death_cry_low` (4c-5 `sounds.md` F10, F13, F16; R-up `PlayerEffectsWorld`) | 4 |
| `func_800A2CE8`, `_A2D2C`, `_A2EAC`, `_A2E18` | `step_at_frame`, `step_variant_at_frame`, `settle_steps` (R-up), `refresh_footsteps` | 4 |
| `func_8009D454`; `func_800C2FDC`, `_C3058`, `_C3920` | `PlayerEffectsWorld::start_source`; `SoundWorld::finish_source`, `set_source_volume`, `source_volume` (4b `progress.md`'s SoundWorld) | 4 |
| `_bamotor_entrypoint_1`, `_2` | `PlayerInputWorld::rumble` with 4c-2's `RumbleRequest` variants of `request` and `force` (R-up: the interface has the door of ep1 only, `rumble_fading`; ep2 has none, 4c-2 F19) | 4 |
| `_badust_entrypoint_5`, `_9` | `puff_low(angle, 230)`, `puff_cycle` (4c-5 dust) | 2 |
| `func_800909CC`, `_90A2C`, `func_800951B4` | `start_sequence(IDLE)`, `stop_sequence` (R-up); `EyeBlink::open_eyes` | 4, 1 |
| `func_80092AD8`; `func_800E0AF0`, `_E0AFC` | `AppearanceWorld::model_bone_overrides` (R-up; 4c-5 `model.md` F9); 4a's existing `ModelRenderWorld::set_bone_override_weight(overrides, 1)` and `add_bone_override(Some(overrides), OverrideKind::Rotation, bone, 1, (angle, 0, 0))` on the list's `BoneOverridesRef` (P2-36; part A's round 2: nothing new in 4a) | 4 |
| `func_800E1610`, `_E144C` | `CameraWorld::start_shake_at(ShakeAxis::UP, …)` (4b); `set_shake_decay(shake, 0.86)` (R-up on 4b `CameraWorld`; `Shakes::set_decay`) | 4 |
| `func_801013A8` | `GridWorld::send_message_around(position, message, argument) -> i32` (R-up on 4b `world::spatial`; nobody names it: stage F Q-F4 deferred it) | 4 |
| `func_800DB9B0` | `CutsceneWorld::in_cutscene` (4c interface row 1201) | 4 |
| `_babounce_entrypoint_3`, `_4`, `_5`, `_9` | `end_knockback`, `start_knockback(mode)`, `play_knockback_animation(0x147, 0.69)`, `knockback_done` (R-up, as stony) | 4 |
| `_basudie_entrypoint_3`, `_5`, `_6`; `_bsdrone_entrypoint_0` to `_2`; `_bsrest_entrypoint_13`, `_14`, `_16`, `_20` | `PlayerStatesWorld::start_death_with_camera`, `update_death`, `leave_death`; `drone_enter`, `drone_update`, `drone_exit`; `state_after_rest`, `leave_rest`, `enter_rest`, `update_rest` (S1 `die.md`, `rest.md`) | 4 |
| `func_800D8FF8`, `func_800DC0C0` | `EngineWorld::frame_time`, `rng_mut().next_float()` | 4 |
| `func_800F1214`, `_F0E00`, `_F0E28`, `_F10B4`, `_F13F0`, `func_800EFC7C` | `bt_core::math::scalar::{lerp, max_f32, max_i32, remap_clamped, min_f32}`, `vec3::distance_squared_xz` | – |

## 6. The cut

Three files under `actors/transformations/trex/states/`:
`mod.rs` (T1 to T4, H1 to H10, the byte views both sizes read: `phase`
/ `set_phase`), `large.rs` (constants, views, L1 to L18 in the table's
order), `small.rs` (S1 to S17). Each family file: its session first,
its private helpers, then the states in getter order, each state's
getter after its hooks. No function over 40 lines: the large roar's
update (35 lines of C) keeps the bone overrides inline (one call
site). Two blocks repeat inside the TUs and become H9 (stride, cues).

## 7. Idioms

- **The single `set_state`** at each update's end, `next` overwritten in
  the original's order (G1/stony §7).
- **H5's undefined local** is a `match` with a panicking `_` arm (Q-4dT3-7)
  whose message names both originals, and a DEVIATIONS row marked as a
  glitch candidate (P1-22) stating `CASE_CHECKS_W4.md`'s reachability: the
  zone is 0 to 2 at every call (H5 runs only from the walk and run
  updates, inside the session's three zones), not reached as traced; the
  residue is a walk or run update in the frame the session is entered
  (not observed in the C). H6 has a `_ => next` arm.
- **The fallback hook of L3** is a `StateHook<W>` parameter (the original
  passes a function address); the two callers pass `answer_interrupt_hook`'s
  thin form and `drone_interrupt_hook`.
- **The raw shake word**: `*roar_shake_mut(s) = start_shake_at(…).0 as
  u32`; the test `!= u32::MAX`; the decay call with `ShakeRef(word as
  i32)` (O4 at the point of use, as G1).
- **The source byte**: `start_source(…) as u8` (the original's byte store).

## 8. Names (ids N…)

| Id | Original | Name |
|---|---|---|
| N1 | small 0x13B to 0x146 (to 4c-3, G8 / Q-4dS1-13) | `TREX_SMALL_LANDING`, `_DEATH`, `_DRONE`, `_FALL`, `_JUMP`, `_FLINCH`, `_KNOCKBACK`, `_REST`, `_ROAR`, `_RUN`, `_IDLE`, `_WALK` |
| N2 | large 0x147 to 0x152 | `TREX_LARGE_` with the same twelve words |
| N3 | interrupt 0x7E (sent each frame by the Oogle Boogle cave guard, wave 5 `ch/nicecavemenguard.c`) | `InterruptId::CAVE_GUARD_PRESENT` (P), in `large.rs` |
| N4 | messages 0x1B, 0x1D, 0x1E | `Message::LARGE_ROAR`, `SMALL_ROAR_SHORT`, `SMALL_ROAR_LONG` (P; wave 5's kinds answer them) |
| N5 | ability 0x20 | `AbilityId::TREX_ROAR` (P; 4c-2 names abilities, Q-4dT3-4) |
| N6 | vocabulary | **grace** (frames after landing in which no fall starts), **flinch** (knockback mode 1), **guard window**, **looks down**, **stride** |

## 9. For the specification and the adapter

- Two specification files (`trexlarge.toml`, `trexsmall.toml`); the
  shared helpers are compared under both overlays' symbols (each alias).
- Scratch bytes and words random at entry; specials: the phase bytes 0
  to 4 and 0xFF; word 3 at 0, 1, 5, −1 (`0xFFFFFFFF`: the unsigned test);
  word 2 at 3, 4, 99, 100, `i32::MAX` (wrap); word 1 at −1 and not.
- **Bands:** C2's five thresholds (height 70, displacement 5, vertical
  velocity −100) each at the value and ±1 ulp; C18 the two distances
  squared at the bound and ±1 ulp and the 90° cone through the stub;
  C24's `is_at` marks are stub results; C11's fade at volume 0, 1 and a
  frame time making `volume − t·60000` exactly 0; the death's speed 140,
  7, 0.
- **Stop points:** C7's zone 3 and 4 (a stub of `zone()` may return
  them; the case is a `should_panic` in the adapter); C11's frame time
  beyond the `i32` range; C23's `None` bone overrides.
- Stubs: every level-4 row of §5; `rng` draws counted.

## 10. Considered and rejected

- **One parameterised module** (the mapping's rust note): see §1; the
  sessions, roars, deaths and filters are different code.
- **Merging the walk and run updates across sizes:** different callees
  (`step_variant_at_frame` and the grace in the large; `align_to_floor`
  and `step_at_frame` in the small), different order.
- **Using S1's dust ring (`bs/die`'s `func_80800000_bsdie`) for C12:**
  the same calls, but another group's private helper; reuse would be a
  cross-group merge the interface did not list (4d §6.3). Recorded as a
  near copy for S1 (Q-4dT3-8).
- **`Option<ShakeRef>` as the view:** the word holds what the last state
  left; the view stays raw (G1's reason).
- **Dropping L's `can_fall` parameter test:** kept as the size's rule
  (L always checks the grace, S never), O5 with the literal evidence.

## 11. Open questions (ids Q-4dT3-…)

- **Q-4dT3-6 (demands on 4b and 4a, R-up).** `CameraWorld::set_zoom_scales(player,
  flat, height)` and `set_shake_decay(shake, decay)` (4b g3);
  `GridWorld::send_message_around(position: &Vec3, message: Message,
  argument: i32) -> i32` (4b `world::spatial`, stage F's `func_801013A8`;
  also called by S5's first person, T1's van and `bs/babykaz`); 4a's
  `ModelRenderWorld` access to a model's `BoneOverrides` by
  `BoneOverridesRef`. Recommended: the owners add them under these names.
  **Answered (2026-11-18, P2-36):** T3's `GridWorld::send_message_around(position, message, argument) -> i32` in 4b-1's `world::spatial` (T1 and S5 use it); `set_zoom_scales`, `set_shake_decay` go to 4b-3 and the `BoneOverrides` access to 4a.
  4a's form (part A, round 2): the existing `ModelRenderWorld::set_bone_override_weight` and `add_bone_override` on the `BoneOverridesRef` (C23's row in §5; `submarine_component.md` C13).
- **Q-4dT3-7 (DEVIATIONS, O5).** H5 reads an undefined local for a stick
  zone outside 0 to 2. The session sets zone 2's upper end to 1.0 and the
  stick's distance is at most 1 (4c-2's stick), so the zone should never
  be 3 or 4; the port panics there with a DEVIATIONS row. Recommended:
  accept.
  **Answered (2026-11-18, P1-22):** the panic with a unique message and a DEVIATIONS row marked as a glitch candidate; the case check finds the zone 0 to 2 at every call, not reached as traced (§7).
- **Q-4dT3-8 (to S1).** The small death (C15, C12) is a near copy of
  `bs/die.c`'s first death and its dust ring; not merged (different
  groups, 4d §6.3 did not list the pair). Recommended: note only.
  **Settled (2026-11-18, P3-26):** a note for the author's list; not merged.
- Further names: N3 to N5 join Q-4dT3-4; N1, N2 join Q-4dT3-3.

## 12. Checks

- [x] The C of all 137 functions read in full; each in §5 once (aliases
      checked by script, `tools/aliases.py`).
- [x] Stop points: C7 (undefined local, assembly checked), C11 (float to
      int), C23 (null); wraps: C2, C13.
- [x] Thresholds with bands: §9.
- [x] Closed sets: T2, T5, T6 [G1]; flags none.
- [x] No `&mut` output; results returned (H4 to H8).
- [x] Grep for existing types: `ShakeRef`, `ShakeAxis` (4b g3),
      `SourceId` (`bt_audio`), `BoneOverrides`, `OverrideKind` (`bt_render`),
      `Message` (stage F), `AbilityId` (4c).
- [x] No function over 80 lines; no signature over five parameters.
- [x] Repeated blocks: H9.
- [x] No placeholder names (provisional names marked P).
- [x] No initialised data but the getters' tables and the sound
      description (ROM).
- [x] Declarations compile (`cargo check`).
- [ ] Not checked: whether 4c-5 gives `puff_low`/`puff_cycle` as level 2
      or level 4 (written as its plan names them).
