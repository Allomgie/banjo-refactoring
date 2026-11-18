# Plan: `actors::player::movement`, flight, swimming and root motion (from `overlays/ba/fly.c`, `overlays/ba/boost.c`, `overlays/ba/swim.c`, `overlays/ba/translate.c`; decomp `dd255b2`)

Read `movement_pose.md` §0 first (the group's cut, how its functions are
reached, Q-4c4-1).

## 1. Summary

Helpers that the flying, gliding and swimming states of 4d call, and the
root motion:

- Flight (+0x8C, 0x10 bytes): the aim, the physics by the pitch against
  two limits, steering by the stick (roll, yaw, pitch), the wing sound's
  pitch, the crash and take-off launches, the landing tests, the red
  feathers, the first-person switch.
- Flight boosts (+0x24): up to five running boost timers and one waiting
  request; a boost is refused while another started less than a quarter
  of a second before.
- Swimming (+0x134, 8 bytes): a forward speed and its decay, depth tests,
  the paddle buttons, steering, the forward push each frame, the
  first-person aim.
- Root motion (+0x140): when on, the animation's root translation
  (scaled by the skeleton, turned by the yaw) replaces last frame's.

Shape: block methods for the stores (level 1), player methods where two
blocks meet (level 2), world functions where 4b's sound, camera or
progress, or 4d's states are asked (level 4). All are entries of 4d; each
keeps its own function.

## 2. Contract (ids C…)

Stop points: none. Divisions: C3's `speed / 10` (no stop). No float
conversion (C9's `0.0` to the byte is a literal zero). Wraps: none. No
random draw.

| Id | Original, callers | Reads / writes | Calls | Raw values, order | Domain, specials |
|---|---|---|---|---|---|
| C1 | `bafly_entrypoint_1` (4d), `_2`, `_3`, `_6`, `_7`, `_12` | `Flight` | flag 0x30; 4d `shot_ray`; 4b camera `func_800CA740` (the view direction), `func_800CA9D8`; `scale_assign`; `Player::is_stable`, `PlayerCollision::floor_flags`; `spend_item(…, 0x46, 1)` | aim: the shot's or the view's direction, scaled, and the view's second output as a `Vec3` (the callers read its pitch and yaw, P2-89); `_2`: stable and the floor's bit 20 clear; `_12`: 1 in the two unlimited maps, else the red feathers' count | flag 0x30 on/off; the bit 20 |
| C2 | `bafly_entrypoint_4`, `_5`, `_11` (4d) | `Flight`; the wing sound | 4b `bt_audio::sfx` (`func_800C2E04`, `C2FDC`, `C3418`, `C31DC`, `C3058`, `C3D78`, `C301C`, `C330C`, `C3BDC`); 4b `gcstatusDll` 11; `WorldCore::map`; 4b camera `func_80110818`; `signed_angle_difference`, `abs_f32`, `remap_clamped` | start: a sound only below status 2; pitch 1, bias 0, fast off; unlimited feathers in the maps 0xE4 and 0x17B. Stop: the sound freed, the handle 0. Pitch step: the target from the fast flag, the camera's angle to the yaw and the bias, approached by at most 0.01; the sound updated (twice), started once | status exactly 2; difference exactly 0.01 |
| C3 | `bafly_entrypoint_8` (4d) | the physics; `Flight::climb_bias` | `Pitch::get`, flag 9, `Physics` setters (`set_gravity` up to twice, `set_terminal_velocity`, `set_velocity(None)`, `set_target_yaw`, `set_target_speed`), `remap_clamped`, `PlayerCollision::displacement`, `contact` | with flag 9: no fall, no motion, speed 0; at or below the lower limit: gravity, terminal speed, speed and bias blended over the last 20 degrees; above it: against the upper limit; a contact with the displacement's y above −1 stops the speed | pitch at each limit and limit+10, +20, +40 |
| C4 | `bafly_entrypoint_9`, `_10`, `_20`, `_21` (4d); swim `_11`, `_12` | yaw, roll, pitch | `Stick::x`, `y`; `button_held(3)`; `Yaw::set_bounded_speed`, `ideal`, `set_ideal`; `Roll::set_ideal`; `Pitch::set_ideal`, `set_rate`; `FirstPerson::look_scale`; `remap_clamped`, `lerp`; swim's speed factor (C11) | the stick maps to roll and yaw steps, faster with button 3 (flight); the stick's y to the pitch (down: towards 360); the pitch rate scaled by the look scale | stick exactly 0 (the y branch) |
| C5 | `bafly_entrypoint_13`, `_16` (4d) | position, yaw, physics | `Position::get`; 4b `camera::shake(2, …)` (`func_800E1610`); 4c-5 `play_for_duration_once`; `play_step_sound`; `rumble_fading`; 4c-2 `func_800A32C4` (Q-4c4-21); `yaw_towards_point` (none ⇒ 0); `Yaw::set_ideal`, `apply_ideal`; the physics setters; `set_modes(1, 1, 2, 3)`; 4b camera `func_800A4DA4(3)`, `_ncbafly_entrypoint_4`; `disable_marker_collision` | crash (mode 0 or else) and take-off: away from the point, a horizontal and a vertical launch | mode 0 vs 1 |
| C6 | `bafly_entrypoint_14`, `_17`, `_15`, `_18`, `_19` (4d) | – | animation stopped (4c-5), `Player::is_stable`, `is_falling_far`, `PlayerCollision::contact`; `StateMachineWorld::set_state`; `reset_fall_limits`, `enable_marker_collision`, `make_invulnerable_briefly`, camera `func_800A4E30`; `reset_gravity`; `FirstPerson::mode`, `set_first_person`, `set_byte_11`, `set_options`; flag 0x2F; `ability_learned(0x1B)` | `_14`, `_17` set the state 0 when neither test passes (stable wins over the animation in `_14`); `_17`'s landing output only when the animation stopped and it is near the floor or touching; `_18` calls the gravity's reset without an argument [D: the player is still in the first argument register, the oracle checks] | neither / both tests |
| C7 | `baboost_entrypoint_1` to `_5` (4d's flying states) | `FlightBoost` | bt_core `countdown` (`func_800D9078`) | count of running timers; start: refused (stored as waiting) when one started less than 0.25 before, else the first free slot, else waiting; clear; switch (off also clears); step: timers down, then the waiting one tried once | `boost_time − 0.25` exactly a timer; five running |
| C8 | `baswim_entrypoint_1`, `_2`, `_3`, `_14` (4d) | `Swim` | `PlayerCollision::water_height`, `water_found`; `Position::y`; `button_held(8)`, `(9)`; `ability_learned(0x30)` | near the surface (< 100 below); in water and above 130 below; paddle 3 only with the ability | depth exactly 100, 130 |
| C9 | `baswim_entrypoint_4`, `_5`, `_8`, `_9`, `_10`, `_13` (4d) | `Swim`, the physics | `Stick::reset_zones`, `set_zone_max`; `Pitch::get`, `Yaw::get`; `rotate_x_then_y`; `max_f32`; `FrameTime::delta`; `Physics::set_target_velocity`, `set_velocity` | the push: the speed along pitch and yaw, then the speed decays by delta, not below 0; `_10` raises only | speed below decay·delta |
| C10 | `baswim_entrypoint_6`, `_7` (4d) | – | `FirstPerson::set_byte_11`, `mode`, `set_first_person(2)`, `leave` (`_17`), `set_options(4, true)`; `ability_learned(0x1F)`; `transformation_of` | on: unless already mode 3, first person 2 and the option when the ability is missing or (from `_7` with the third argument 0) Banjo is the form | each count |
| C11 | `func_808003B8_baswim` (C4) | – | `Physics::velocity`, `length`, `remap_clamped` | the speed factor [D: declared `f32` with no `return`: the remap's result register] | speed 50, 200 |
| C12 | `batranslate_entrypoint_2` (init), `_3` (4d), `_4` (the lifecycle), `func_80800008_batranslate` | `RootMotion`; the position | 4c-5 `PlayerAnimation::set_pins_root_bone` (`func_8008C9E4`), `root_offset` (`func_8008C958`), `model_asset` (`func_80092B04`) (4c-5's names, P4-10); `bt_assets` skeleton scale (`func_800B27E0`, `_dbskeleton_entrypoint_1`); `ComponentSwitches::set(6, …)`; `Yaw::get`, `rotate_y`, `scale_assign`; `Position::get`, `set` | mode 1 off; 2 on with a two-frame wait (the first applies nothing, the second turns the animation's root motion on); the mode stored whatever it is; the step moves by the new delta minus last frame's | mode 1, 2, other |

Exceptions to O6: none beyond C1's aim (the aim and the word returned).
O7: none. O8: none.

## 3. State (ids T…)

| Original | Class | Becomes |
|---|---|---|
| +0x8C (0x10) | game state | `Flight` (T1) |
| +0x24 (`BaBoost`, 0x1C) | game state | `FlightBoost` (T2) |
| +0x134 (8) | game state | `Swim` (T3) |
| +0x140 (`BaTranslate`, 0x20) | game state | `RootMotion` (T4) |

## 4. Types (ids T…)

```rust
/// T1. +0x8C.
pub struct Flight {
    pub climb_bias: f32,           // +0x00 (C3's blend, added to C2's target)
    pub wing_pitch: f32,           // +0x04
    pub fast: u8,                  // +0x08 [O1: stored as it comes]
    pub wing_sound: Option<SfxHandle>, // +0x09 [O4: 0 none; 4b's handle]
    pub unlimited_feathers: bool,  // +0x0E [O1: 0/1 literals]
}                                  // +0x0A..+0x0D, +0x0F padding [O10]
/// T2. +0x24.
pub struct FlightBoost { pub enabled: u8, pub waiting: f32, pub timers: [f32; 5] } // +0x00 [O1], +0x04, +0x08
/// T3. +0x134.
pub struct Swim { pub speed: f32, pub decay: f32 }
/// T4. +0x140.
pub struct RootMotion { pub wait: u8, pub mode: i32, pub delta: Vec3, pub spare: Vec3 } // +0x00, +0x04 [O2 open], +0x08, +0x14 (cleared, never read)
pub struct RootMotionMode;         // constants OFF 1, ON 2 (C12)
```

## 5. Functions (ids F…)

All fixed unless P. `FlightBounds` = `PlayersState + CameraWorld (4b) +
SfxWorld (4b) + ProgressWorld + ManagerWorld + PlayerInputWorld +
StateMachineWorld + AbilitiesWorld + PlayerStatesWorld + AppearanceWorld
+ FrameClock`.

| Id | Original(s) | Rust item | Kind | Row |
|---|---|---|---|---|
| F1 | `bafly_entrypoint_0`, `baboost_entrypoint_0`, `baswim_entrypoint_0`, `batranslate_entrypoint_0`, `batranslate_entrypoint_1` | – | dropped (four sizes, an empty free) | – |
| F2 | `bafly_entrypoint_1`, `_2`, `_3`, `_6`, `_7`, `_12` | `flight_aim<W>(world, player, scale: f32) -> (Vec3, Vec3)` (the second: the two angles the callers read, P2-89), `Player::can_land_from_flight(&self) -> bool`, `Flight::fast() -> u8`, `set_climb_bias(&mut self, bias: f32)`, `set_fast(&mut self, value: u8)`, `red_feathers<W>(world, player) -> i32` | ported | C1 |
| F3 | `bafly_entrypoint_4`, `_5`, `_11` | `stop_wing_sound<W>`, `start_flight<W>`, `update_wing_sound<W>` | ported | C2 |
| F4 | `bafly_entrypoint_8` | `Player::flight_physics(&mut self, upper: f32, lower: f32, speed: f32, gravity: f32, terminal: f32, top_gravity: f32, top_terminal: f32)` | ported | C3 |
| F5 | `bafly_entrypoint_9`, `_10`, `_20`, `_21`, `baswim_entrypoint_11`, `_12` | `steer_flight<W>(world, player)`, `Player::pitch_by_stick(&mut self, down: f32, up: f32)`, `Player::flight_pitch_rate(&mut self)`, `Player::fast_flight_pitch_rate(&mut self)`, `Player::steer_swim(&mut self)`, `Player::pitch_swim(&mut self)` | ported | C4 |
| F6 | `bafly_entrypoint_13`, `_16` | `crash_launch<W>(world, player, mode: i32, animation: AssetId, duration: f32)`, `take_off<W>(world, player, animation, duration)` | ported | C5 |
| F7 | `bafly_entrypoint_14`, `_17`, `_15`, `_18`, `_19` | `flight_next_state<W>(world, player, done: PlayerStateId, stable: PlayerStateId)`, `landing_next_state<W>(…) -> bool` (the landing output, O6), `leave_flight<W>`, `end_launch<W>`, `enter_flight_first_person<W>` | ported; `_14`, `_15` declared `int`, no `return` [D] | C6 |
| F8 | `baboost_entrypoint_1` to `_5` | `FlightBoost::running() -> i32`, `start(&mut self, time: f32) -> bool`, `clear`, `set_enabled(&mut self, value: u8)`, `update(&mut self, delta)` | ported | C7 |
| F9 | `baswim_entrypoint_1`, `_2`, `_3`, `_14` | `Player::near_surface(&self) -> bool`, `Player::swimming_high(&self) -> bool`, `paddle<W>(world, player) -> SwimStroke` (P2-90; 4d S3's T1 `SwimStroke { None 0, Glide 1, Paddle 2, Fast 3 }` (P), declared here beside its producer, S3 uses it), `Swim::speed() -> f32` | ported | C8 |
| F10 | `baswim_entrypoint_4`, `_5`, `_8`, `_9`, `_10`, `_13` | `Player::leave_swim(&mut self)` (zones), `Player::enter_swim(&mut self)`, `Swim::set_decay`, `set_speed`, `raise_speed`, `Player::swim_push(&mut self, delta: f32)` | ported; `_8` declared `int`, no `return` [D] | C9 |
| F11 | `baswim_entrypoint_6`, `_7` | `swim_first_person<W>(world, player, on: bool)`, `swim_first_person_with<W>(world, player, on: bool, keep_banjo: i32)` | ported | C10 |
| F12 | `func_808003B8_baswim` | `Physics::swim_speed_factor(&self) -> f32` | ported [D] | C11 |
| F13 | `batranslate_entrypoint_2`, `_3`, `_4`, `func_80800008_batranslate` | `reset_root_motion<W>`, `set_root_motion_mode<W>(world, player, mode: i32)`, `update_root_motion<W>`, `scaled_root_delta<W>(world, player, delta: &mut Vec3)` | ported | C12 |

50 originals: 45 ported, 5 dropped, 0 merged, 0 split. Steps: init
`reset_root_motion`; update `update_root_motion`.

R-up (§0.3): all F2 to F13 world functions on `MovementWorld` for 4d's
states at wave 5 (R-outside); the demands of Q-4c4-21.

## 6. The cut

`movement/flight.rs` (F2 to F7), `movement/flight_boost.rs` (F8),
`movement/swim.rs` (F9 to F12), `movement/root_motion.rs` (F13). The
longest function is C2's pitch step (about 30 lines).

## 7. Idioms

- C2's sound calls through 4b's `SfxWorld` with the `SfxHandle`; C2's
  two identical updates are kept (two calls, the stub log shows both).
- F4's seven floats are one parameter list as the original (4d passes
  literals); no struct.

## 8. Names (ids N…)

| Id | Original | Name |
|---|---|---|
| N1 | fly +0x00, +0x04, +0x08, +0x09, +0x0E | `climb_bias`, `wing_pitch`, `fast`, `wing_sound`, `unlimited_feathers` |
| N2 | boost `unk0`, `unk4`, `unk8` | `enabled`, `waiting`, `timers` |
| N3 | translate `unk0`, `unk4`, `unk8`, `unk14` | `wait`, `mode`, `delta`, `spare` (P) |

## 9. For the specification and the adapter

- One to one into the four blocks; `wing_sound` 0 is none.
- Raw values: `fast` 0, 1, 2; `enabled` 0, 1, 2; `mode` 0, 1, 2, 3.
- Stubs: the sound, camera, shake, the status, the progress, the
  animation, the skeleton scale, the first-person block's answers.
- Specials: the rows' last column.

## 10. Considered and rejected

- A `bool` for `FlightBoost::enabled`: 4d stores its argument's low byte
  (callers pass 0 and 1, but the store is as it comes).
- `flight_aim -> (Vec3, i32)` and `paddle -> i32`: the callers read two
  angles, and the stroke is a closed set (P2-89, P2-90).

## 11. Open questions (ids Q…)

- **Q-4c4-21 (demands on 4c-2 and 4c-5).** No plan names these yet:
  4c-2 `func_800A32C4` (a point of the common block written to the
  caller: proposed `CommonState::hit_source(&self) -> Vec3`, P),
  `func_800A32EC` (proposed `CommonState::hit_source_kind(&self) -> i32`,
  P); 4c-5 `func_8008C9E4` (`AnimationState::set_root_motion(&mut self,
  on: bool)`), `func_8008C958` (`root_translation(&self) -> Vec3`),
  `func_80092B04` (`PlayerModel::model(&self, index: i32) ->
  Option<AssetRef>`), `func_800931AC` (`PlayerModel::set_facing_mode(&mut
  self, mode: i32)` with its yaw turn; a world function by 4c-5's level),
  `baanim_playForDuration_once`, `baanim_isStopped`, `baanim_isAt`,
  `baanim_setEndAndDuration`. Planned so.
  **Answered (2026-11-18, P4-10):** the owners' names exist: 4c-2's `CommonState::hit_origin`, `hit_kind`; 4c-5's `PlayerAnimation::set_pins_root_bone`, `root_offset`, `model_asset`, `Player::set_model_facing`, and the animation's `baanim_*` items (`animation.md` F17-F21); this plan's rows use them.
- **Asks of 4b:** `bt_audio::sfx` (nine calls of C2), the camera's
  `func_800CA740`, `func_800CA9D8`, `func_80110818`, `func_800A4DA4`,
  `func_800A4E30`, `func_800E1610`, `_ncbafly_entrypoint_4`, the status
  `_gcstatusDll_entrypoint_11`: planned as `SfxWorld`, `CameraWorld`
  methods by the owners' names.
- **Q-4c4-1 rows (O5).** `crash_launch`'s mode as `i32` (literals 0,
  1); `set_root_motion_mode` as `i32` (literals 1, 2; stored as it
  comes).
  **Answered (2026-11-18, P2-86):** accepted (literals only).

## 12. Checks

The list of the planner brief's §10:

- [x] The C of every function was read in full (`fly.c`, `boost.c`, `swim.c`, `translate.c`); every function
      of the mapping for this unit appears once in §5 (checked against
      `scripts/g4fns.py tu`).
- [x] The contract table is complete; stop points and wraps are stated
      for the unit (none where none).
- [x] Thresholds have their bands and specials in the last column.
- [x] Pointers into tables cite O14 or O8 (none).
- [x] Closed sets, flags and sentinels cite O1, O2, O4 or O5.
- [x] `&mut` outputs cite O6 (the exceptions listed under §2).
- [x] No duplicate type: grepped the interface declarations
      (`workers/p4c/scratch/src`), the committed `bt-core` and
      `bt-game-core` crates and the written plans of 4a, 4b and 4c.
- [x] One representation per concept.
- [x] Functions over about 80 lines have helpers (none needed); no signature
      over about seven parameters (F4 has seven floats, as 4d passes them).
- [x] Repeated blocks: flight `_9` and swim `_11` are the same stick-to-roll-and-yaw sequence with other constants; one helper `steer_by_stick(rate, roll)` (preferred; O7 holds: same calls in the same order).
- [x] No positional names left; the P names are listed in §11.
- [x] Initialised data named as ROM content; no values.
- [x] No body, formula or quoted C.
- [x] Every decision has an id; rejected forms in §10.
- [x] Open questions carry the proposal followed ("Planned so").
- [x] The declarations compile (`workers/p4c/g4/src/flight.rs`, `cargo
      check`, 2026-11-17).

Not checked: 4b's sound and camera method names (asks in §11); the register of `bafly_entrypoint_18`'s argumentless call (the oracle checks).
