# Plan: `actors::enemies::{electric_eel, pufferfish}` (from `ch/eel.c`, `ch/pufferfish.c`; decomp `dd255b2`)

> **Erratum (2026-12-19, wave-6 answers):** Bottles' revenge (6-3) is the only sender of messages 1, 2 and 0x97, so they are global `Message` constants (P1-01, Q-63-1, Q-63-3): `WOKEN` → `Message::POSSESSED` (1); `LEFT_BEHIND` → `Message::RELEASED` (2); `OFFSET_QUERY` → `Message::ATTACH_POINT` (0x97) (the message constants only; a state-change reason `WOKEN` stays). The provisional module constants are not declared; the first porter who needs one adds it to 4a's `impl Message` under the global name.

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

> **Plan check 5b-3 (2026-12-22):** the callees, messages, flag accessors, bounds and module paths are aligned with main (the checkout of 2026-12-22); the record of every change (old → new), the items main lacks (M1–M6) and the questions PC-5b3-1 to PC-5b3-5 (answered provisionally by D-W5-62 to D-W5-64, 2026-12-22) is `claude-workspace/wave5/coord/plancheck/PC_5b-3.md`. The plan's own questions keep their history: where an Answered line names a (P) item that main now has under another name, main's name in the plan's tables wins. Bounds follow rule 19a as `anemone.md` §0.1 states it; the shared `lob` helper is `actors::enemies::gargoyle::lob`.

Read `anemone.md` §0 first (the group's pattern, flag views, messages).

## 1. Summary

Two swimmers that stay inside their water territory and can be driven by
a player (`kit::joy`).

- An **electric eel** (actor 0x31E, Jolly Roger's Lagoon) wanders inside
  its territory volume, turns back at its edge, chases a player in its
  territory (a different chase against the submarine form) and is
  stunned by a torpedo-like toucher. Its body bends through ten bones
  from a history of its head's yaw and pitch (bone overrides). At
  random it charges (it becomes collidable): a loop sound, a light at
  its tail point, spark beams between two model points and a flickering
  tint. Touching a charged eel shocks the player (an interrupt for the
  submarine, a hit for the others). Shot, it dies and respawns.
- A **pufferfish** (actor 0x29A) swims around its home with a timed
  speed curve, chases or attacks (by the main player's attack on it)
  a player in its territory, blows bubbles, and inflates to twice its
  size near the player; shot, it inflates quickly and bursts.

Two K2 modules. Both move (`Motion`, R-motion) and keep some of their
own values in `Motion`'s slots (private O3 views, §3).

## 2. Contract (ids C…)

No stop, no wrap, no draw unless said. `e:` rows are the eel's, `p:` the
pufferfish's. "Speed" is `Motion::speed`.

| Id | Original; callers | Reads / writes | Calls, in order | Stops, draws | Domain; adapter |
|---|---|---|---|---|---|
| C1 | `cheel_entrypoint_0`, `chpufferfish_entrypoint_0` | – | – | – | the descriptors (§6.1) |
| C2 | e `func_80800000`; C3, C13 | block 0's six histories | all zero (the blend and the light stay) | – | – |
| C3 | e `func_808000B4`; first update | block 0, `Motion`, territory 0, lifecycle 25 | C2; `vertical` := 0; C12(WANDER); the spark point := the position; speed := the cruise speed; sounds 3D; lifecycle 25 set (stage F's neutral accessor, P1-17; Q-5b3-8) | C12's draws | – |
| C4 | e `func_80800128`; on remove | block 0's light | a light → freed, none | – | – |
| C5 | e `func_80800168`; C7 | `Motion`, rotation | driven → `turn_pitch_by(8)`, `turn_yaw_by(4)`; else 5, 3; `move_actor(motion, SWIM_STEPS)` reported a block or a wall (`ROUTE_BLOCKED`, `HIT_WALL`) and not RETURN → C12(RETURN) | **Stop:** `turn_*_by`'s (constant steps: never) | – |
| C6 | e `func_8080020C`; C7 | territory volume bits | the point 200 ahead (`set_direction(pitch, yaw)` + position); `territory_volume_at(point, group, volume)` ≠ −1 → the volume bits := it + 1, true | – | the group and volume read stored plus one (4a's views) |
| C7 | e `func_8080031C`; update | block 0, state, `Motion`, targets, timer | §6.2 | C5's, C8's, C12's; **Draw:** CHASE's jitter | **[D] asm-only** (the mapping's asm review gives the contract; the porter writes it from the assembly, the C is an outline) |
| C8 | e `func_80800D60`; C7 | collidable, lifecycle 19, timer, block 0's light, the spark point, loop sound | §6.3 | **Draw:** up to four per frame | – |
| C9 | e `func_80801120`; C7, C12 | anchor | `territory_volume(group, volume)`; the height outside the volume's band → anchor.y := its centre; the plane test → anchor x/z := its centre | – | **[D]** the C's plane test reads as a bool cast compared with the radius: the porter takes the comparison from the assembly |
| C10 | e `func_808002A0`; C7 | – | the yaw within 30 of the target yaw, or the anchor within 200 (`is_point_in_sphere`) | – | – |
| C12 | e `func_80801200`; C3, C5, C7, C13 | latch, state, targets, collidable, lifecycle 19 | latch set; `play_animation(state)`; §6.4 | **Draw:** two (WANDER) | [D] K&R, no result |
| C13 | e `func_80801330`; message | – | §6.5 | – | – |
| C14 | p `func_80800000`; first update | `Motion` | `kit::util::assign_territory_here()` false → `mark_for_deletion`; else the base scale := scale | – | – |
| C15 | p `func_80800040`; update | mode, `Motion`, target yaw | C18; `push_players_out_of_actor_sphere`; §6.2 | C21's draws | modes 3, 4: nothing |
| C16 | p `func_80800274`; C15, C17, C18 | mode, timer, collidable | §6.4 | **Draw:** BURST's particles | the mode stored last |
| C17 | p `func_808003C8`; message | – | §6.5 | – | – |
| C18 | p `func_80800518`; C15 | scale, loop sound, word 5 (re-arm) | §6.3 | **Draw:** a 0.5 chance in SWIM and INFLATED | all 64 states |
| C19 | p `func_8080086C`; C16, C17, C18 | state, scale, animation timer, timer, re-arm | `play_animation(state)`; SWIM → the base scale; INFLATE from SWIM → `set_timer(0)`; INFLATED → twice the base; DEFLATE from INFLATED → `set_timer(0.999)`, timer 5, re-arm 2 | – | – |
| C20 | p `func_8080093C`; C18 | – | `drawn_point(marker, 4)` some → jitter ±20 on each axis; `spawn_air_bubbles(point, 1, point.y + 1000, scale)`; `set_velocity_cone` (the pitch, the yaw ±35, 1.5 and 2 × the speed); `spawn(count)` | **Draw:** three plus the spawn's | the cone's integer conversions (truncated) |
| C21 | p `func_80800AB0`; C15 | targets, swim words, roll | §6.6 | **Draw:** up to four per period | **[D] asm-only** (the mapping's review) |
| C22 | p `func_80800E20`; C15 | speed | the swim curve over the period (rise, hold to 3/4, fall), the speed approached to it | – | – |
| C23 | p `func_80800F30`; C15 (driven) | target pitch, speed, roll | §6.6 | – | – |

Exceptions: none of O6, O7, O9. (C11 is not used.)

## 3. State

| Original | Class | Becomes |
|---|---|---|
| eel data block 0 (0xE0) | game state | `EelBody { blend, yaw: Wave, pitch: Wave, light: Option<LightId> }` with `Wave { history: [f32; 9], delta: [f32; 9], bend: [f32; 9] }` |
| eel `Motion::velocity` | game state | the spark point (model point 5; O3 view `spark_point`) |
| eel `Motion::anchor` | game state | the home point (C9 clamps it) |
| eel lifecycle 20, 19, 25 | game state | 20 `kind_latch` (set on every state change, cleared when dying: private `swimming`); 19 the flicker (`bright`, over `kind_latch_2`, D1 of 5b-2); 25: `LifecycleFlags::set_lifecycle_bit_25` (D-W5-9 form; 5b-1's flyer unit adds it, `PC_5b-1.md` M5; Q-5b3-8's (P) name goes) |
| puffer `Motion` slots: anchor x, y, z; velocity x, y; `vertical` | game state | O3 views `cruise_speed`, `roll_target`, `swim_timer`, `swim_period`, `rearm_timer`, `base_scale` |
| puffer presentation 23..20 | game state | the swim mode (5-0's neutral accessor; `SwimMode`) |
| the descriptors, respawn tables, sounds, scripts, the offset reply | initialised data | `ElectricEelData`, `PufferfishData` |

## 4. Types

Declarations: `workers/p5/g5b3/src/swimmers.rs` (compiled).

- **T1 `Wave`**, **`EelBody`** (block 0). `Default` zero.
- **T2 states.** `electric_eel::state::{WANDER 1, RETURN 2, CHASE 3,
  RETURN_FROM_CHASE 4, SUB_CHASE 5, STUNNED 6, STUNNED_RETURN 7, HIT 8,
  DYING 9}` (10..12 have no animation case but clear the latch: p);
  `pufferfish::state::{SWIM 1, INFLATE 2, INFLATED 3, DEFLATE 4}`.
- **T3 `SwimMode`** (O2, the pufferfish's presentation 23..20):
  `{Wander 0, Chase 1, Attack 2, Hit 3, Burst 4}`; stored as its number
  through 5-0's accessor; an unknown stored value → panic (O9: only the
  kind writes it).
- **T4 constants:** the eel's speeds (cruise, return, chase, the stick's
  minimum, the steps of the ramps), turn steps (driven, free), the
  probe distance (200), the facing tolerance (30), the stun time (10),
  `SUBMARINE` (transformation 12), `STUNNING_TOUCHER` (marker kind
  0x26E, p), `SHOCK_INTERRUPT` (0x54), `SHOCK_HIT` (0xF), the ten bent
  bones; the puffer's speeds per mode, the inflate range (500), the
  attack kind (0x14), the move steps.

## 5. Functions (ids F…)

`<W>` is `ElectricEelWorld`, `PufferfishWorld` (K3; both add
`PhysicsWorld`, main's `LightServices` for the eel's light). Fixed unless (p).

| Id | Original | Rust item | Kind | Row |
|---|---|---|---|---|
| F1 | `cheel_entrypoint_0` | `electric_eel::info` (and `entry`) | ported | C1 |
| F2 | `func_80800000_cheel` | `EelBody::clear_waves(&mut self)` | ported | C2 |
| F3 | `func_808000B4_cheel` | `electric_eel::first_update` | ported | C3 |
| F4 | `func_80800128_cheel` | `electric_eel::on_remove` | ported | C4 |
| F5 | `func_80800168_cheel` | `electric_eel::swim` | ported | C5 |
| F6 | `func_8080020C_cheel` | `electric_eel::water_ahead -> bool` | ported | C6 |
| F7 | `func_8080031C_cheel` | `electric_eel::update` | ported (from the assembly) | C7 |
| F8 | `func_80800D60_cheel` | `electric_eel::electrify` | ported | C8 |
| F9 | `func_80801120_cheel` | `electric_eel::keep_home_in_volume` | ported | C9 |
| F10 | `func_808002A0_cheel` | `electric_eel::facing_target -> bool` | ported | C10 |
| F11 | `func_80801200_cheel` | `electric_eel::enter_state` | ported | C12 |
| F12 | `func_80801330_cheel` | `electric_eel::on_message` | ported | C13 |
| F13 | – | `electric_eel::bend_body` (F7's body wave: the histories, `set_bone_override_weight`, ten `add_bone_override`) | helper (cut) | C7 |
| F14 | – | `electric_eel::ramp_speed(motion, target, step)` (the repeated "towards the limit by a step" of F7) | helper (cut) | C7 |
| F15 | `chpufferfish_entrypoint_0` | `pufferfish::info` (and `entry`) | ported | C1 |
| F16 | `func_80800000_chpufferfish` | `pufferfish::first_update` | ported | C14 |
| F17 | `func_80800040_chpufferfish` | `pufferfish::update` | ported | C15 |
| F18 | `func_80800274_chpufferfish` | `pufferfish::set_mode(world, actor, mode: SwimMode)` | ported | C16 |
| F19 | `func_808003C8_chpufferfish` | `pufferfish::on_message` | ported | C17 |
| F20 | `func_80800518_chpufferfish` | `pufferfish::inflation` | ported | C18 |
| F21 | `func_8080086C_chpufferfish` | `pufferfish::enter_state` | ported | C19 |
| F22 | `func_8080093C_chpufferfish` | `pufferfish::blow_bubbles(world, actor, count: i32)` | ported | C20 |
| F23 | `func_80800AB0_chpufferfish` | `pufferfish::steer(world, actor, mode: SteerModes, min_speed: f32, max_speed: f32)` | ported (from the assembly) | C21 |
| F24 | `func_80800E20_chpufferfish` | `pufferfish::follow_swim_curve` | ported | C22 |
| F25 | `func_80800F30_chpufferfish` | `pufferfish::driven_swim` | ported | C23 |

23 originals: 23 ported (F7, F23 from the assembly); helpers F13, F14.
`SteerModes` (p) is a bit set of the three mode bits F23 tests (1
wander, 2 chase, 4 attack; the tests combine them: O2 bit flags).

## 6. The cut

### 6.1 The descriptors

| Kind | update | alt. | draw | remove | handlers | first update | message | data |
|---|---|---|---|---|---|---|---|---|
| eel (0x31E) | F7 | std | `draw_with_message_setup` | F4 | std | F3 | F12 | block 0 `EelBody`; respawn table |
| pufferfish (0x29A) | F17 | std | `set_standard_draw` | – | std | F16 | F19 | respawn table |

### 6.2 The updates

**Eel** (F7). First F13 when the marker has bone overrides
(`bone_overrides_of(marker, 10)`): the blend eases towards 1 while
swimming (the latch), towards 0 otherwise, by the frame time; the
histories shift and smooth by a quarter of each angle difference; the
first entry follows the yaw (pitch); the deltas are the differences of
neighbours; the bends ease towards the deltas; bone 3 gets the base
override, the ten bones their (pitch bend, yaw bend). Then the states:

- WANDER: F5; not F6 → RETURN; else `player_in_territory` → CHASE; else
  the speed ramps down to the cruise speed. F8. Driven: the speed from
  `stick_strength_or_yaw(actor, target yaw, 3)` × the cruise speed, at
  least the stick minimum.
- RETURN, RETURN_FROM_CHASE: F9; the target yaw and pitch towards the
  anchor (`yaw_between_points`, `pitch_between_points`); F5; F10 and F6
  → WANDER; not F10 → the speed ramps down to the return speed. F8.
- CHASE: the pitch and yaw to the player (the target pitch negated);
  driven → the stick speed; else the target yaw is the yaw, with a
  chance of 0.05 of a jitter (±90; **Draw**). F5; out of the territory
  → WANDER; not F6 → RETURN_FROM_CHASE; else the speed ramps up to the
  chase speed. F8.
- SUB_CHASE: the target pitch the pitch, the target yaw the negated yaw
  (kept as written); F5; out → WANDER; not F6 → RETURN; else ramps up.
  F8.
- STUNNED: as SUB_CHASE's angles; F5; the timer above 0 → minus the
  frame time, not F6 → STUNNED_RETURN (the frame's state code ends),
  else ramps up; the timer at or below 0 → WANDER. No F8.
- STUNNED_RETURN: F9, towards the anchor; F5; the timer counts down,
  then WANDER; ramps down; F10 and F6 → STUNNED.
- HIT: stopped → RETURN. DYING: stopped → `set_respawn_state(2)`
  refused → `mark_for_deletion`.

**Pufferfish** (F17). F20, `push_players_out_of_actor_sphere`, then by
the swim mode:

- Wander: driven → F25. Else F23(wander, 300, 300), F24,
  `move_actor_or_stay(SWIM_STEPS, undo on the wall bit)` reported →
  target yaw + 10; in the territory and the timer at 0 →
  `main_player_attack_on(marker) == ATTACK_KIND` → Attack, else Chase.
- Chase: F23(chase, 600, 600), F24, the move as above; out of the
  territory → Wander.
- Attack: F23(attack, 450, 550), F24, the move; (out of the territory or
  the attack changed) and the timer at 0 → Wander.
- Hit, Burst: nothing.

### 6.3 Charging and inflating

**F8 (the eel's charge).** Collidable (charged): the buzz
(`update_loop_sound`); free: a 0.5 chance (not in CHASE) discharges
(`set_collidable(false)`, not bright); driven: no button 1 discharges.
Then discharged → the light freed. Still charged: a 0.5 chance flips
bright; the timer above −0.15 → minus the frame time; else a new timer
(0.15..0.5) and, drawn this frame, two beam emitters (`spawn_in_box`
between the position, the spark point and model point 4, the spark
asset); the light's colour (bright or dim) and position (the spark
point). Not charged: driven → button 1 charges; free → a 0.5 chance
(or in CHASE 0.2) charges; charged without a light → a light (radii 200,
500) at the spark point.

**F20 (the puffer's inflation).** SWIM, INFLATED: between 0.1 and 0.7 of
the animation a 0.5 chance → F22(1). SWIM: driven → the re-arm timer
ran out and button 1 → INFLATE; else the timer ran out and a noticeable
player within 500 → INFLATE. INFLATED: driven → button 0 → DEFLATE;
else at 0.999 → DEFLATE. INFLATE: the scale lerps from the base to twice
it by the animation; stopped → `stop_loop_sound`, then Hit mode → F18
(Burst), else INFLATED; else the loop sound and its pitch by the
animation. DEFLATE: the same lerp; at 0.1 → stop, SWIM; else the loop;
then F22(1).

### 6.4 Entering states and modes

| F11 (eel) | |
|---|---|
| WANDER | target yaw and pitch := the current + a draw in ±90 each |
| RETURN, RETURN_FROM_CHASE | F9 |
| CHASE | the main player's transformation is the submarine → the state number := SUB_CHASE (**without** an animation change: the CHASE animation plays; kept) |
| HIT | `set_collidable(false)` |
| STUNNED | discharged, not bright |
| DYING, 10..12 | discharged, the latch cleared |

| F18 (pufferfish) | |
|---|---|
| Wander | timer 5 |
| Hit | F21(INFLATE), `set_duration(0.5)`, discharged (`set_collidable(false)`) |
| Burst | the burst sound, four particle scripts, `set_respawn_state(3)` refused → `mark_for_deletion` |
| any | the mode stored after the above |

### 6.5 The message hooks

| Message | Eel (F12) | Pufferfish (F19) |
|---|---|---|
| `Message::ATTACH_POINT` (0x97, global by Q-63-3; **missing** in the catalogue: the first porter adds it, `PC_5b-3.md` M1) | `set_vector(the offset)` | – (0) |
| `PRE_DRAW` (0x1F) | part selector 3 := bright; env colour bright or dim; `standard_pre_draw` | – (0) |
| `STRUCK` (0x3F) | the toucher's marker kind the stunning one → STUNNED, timer 10; else HIT | – (0) |
| `TOUCHED` (0x3E) | the toucher a player (kind 0): the submarine → `main_player_send_interrupt(SHOCK_INTERRUPT)`; else `main_player_hit(SHOCK_HIT, HitSource::Marker(own marker))` | the target yaw towards the territory volume (`yaw_towards`), Attack |
| `SHOT` (0x40) | the death sound; DYING | Hit |
| `RESPAWN_STATE` (0x8F) | argument 4 → F2 | argument 1 or 4 → Wander, SWIM |
| `Message::POSSESSED` (0x01, on main's catalogue; sender: Bottles' revenge (`ch/evilspirit.c`, wave 6, 6-3); Q-63-1) | – (0) | Wander; not SWIM → DEFLATE; re-arm 2 |
| `Message::RELEASED` (0x02, on main's catalogue; as above) | – (0) | Wander; `set_respawn_state(1)` |

Every handled message replies 1. The touchers are read through
`argument_marker` (D4 of 5b-2).

### 6.6 The puffer's steering (F23, F25)

**F23** (from the assembly, after the mapping's review): the territory
volume; at its top or bottom the target pitch is forced down or up
(at the limit); chase or attack → towards (chase) or away from (attack:
the yaw + 180) the player, the pitch clamped to ±25; the swim timer ran
out → a new period (2..4 s), cruise speed (min..max), unless at the
limit a pitch draw (±8.3), and for wander or attack a yaw offset (±35);
outside its home leash (`kit::util::stays_in_territory_after`, the scale × 3 ×
the data's radius) → the target yaw towards the volume, a new period;
the roll target from the yaw difference (±15); `turn_yaw_damped`,
`turn_pitch_damped`; the roll eased (`turn_towards_damped`).

**F25** (driven): the stick speed (`kit::joy::steer_by_stick` × 300); the
target pitch towards the player, clamped to 30 up and down; the speed
rises to the stick speed at once or decays by 2% (below 30 → 0); the
cruise speed := the speed; the roll target; faster damped turns; the
roll; `move_actor_or_stay(DRIVEN_STEPS, the wall bit)`.

## 7. Idioms

- The eel's six histories are two `Wave`s (yaw, pitch) of three arrays:
  the C's 6 × 9 matrix rows and their order. The C's first shift loop
  runs one entry past the yaw history into the first delta, which is
  overwritten before it is read: the port shifts the nine entries only
  (no state differs).
- The speed ramps are one helper (F14): "if below (above) the limit,
  add (subtract) the step" without clamping, as the C.

## 8. Names

| Original | Name |
|---|---|
| actor 0x31E, 0x29A | **electric eel**, **pufferfish** |
| the eel's collidable bit | **charged** (the kind uses collidability as its charge) |
| eel lifecycle 19 | **bright** (the flicker) |
| the puffer's presentation 23..20 | **swim mode** |
| eel model point 5 | **spark point** |

## 9. For the specification and the adapter

- **State:** eel block 0 (0xE0), `Motion` (all slots), lifecycle 19, 20,
  25, territory 0 and 9..4; puffer `Motion` slots, presentation 23..20,
  scale; the light list; the loop sounds.
- **Cases:** every state and mode; the submarine and the other forms;
  the stunning toucher; driven both kinds; the puffer at its volume's
  top and bottom and outside its leash.
- **Draws:** C7's jitter, C8's chances, C12's, C18's, C20's, C21's.
- **Assembly:** F7, F23 (asm only), C9's comparison.

## 10. Considered and rejected

- **A shared swim library for the eel and the pufferfish:** they share
  no step (the eel moves by turn limits and a probe ahead, the puffer by
  a timed speed curve and damped turns).
- **`[[f32; 9]; 6]` for the eel's histories:** six unnamed rows;
  `Wave` names them.

## 11. Open questions

- **Q-5b3-8. Lifecycle bit 25** (the eel's first update sets it): 4a
  lists 25 among the constructor's kind-flag bits (R-bit, no view).
  Planned as a demand on 4a group 2 for a setter (provisional
  `set_lifecycle_option_25(bool)`); the owner names it.
  **Answered (2026-12-12, P1-17):** one neutral accessor with a setter
  for lifecycle bit 25 in 4a's flag table, named by position (wave-4
  change, part A's work item); `set_lifecycle_option_25` (P) until 4a
  names it.

## 12. Checks

- [x] All 23 functions read (F7, F23 through the mapping's asm review and
      the C outline); each once in §5.
- [x] Draws listed; the only stops are `turn_*_by`'s (never with these
      constants).
- [x] F7 (330 lines in the C) cut by F13, F14 and the states; F20 and
      F23 under 60 lines.
- [x] Declarations compile (scratch crate).
- [ ] Not checked: F7, F23, C9 against the assembly; the states 10..12
      (no caller found in the TU).
