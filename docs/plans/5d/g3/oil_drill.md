# Plan 5d-3 U6: `bt_game_content::world::environments::hailfire_peaks::oil_drill`, `bt_game_content::world::environments::hailfire_peaks::oil_drill::switch` (from `ch/oildrill.c`, decomp `dd255b2`)

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

> **Plan check 5d-3 (2026-12-23):** heading and originals named in full
> (tool 15 = plan 15); §2.1 (new) gives main's items, `ufo_interior.md`
> §0.4 the group's. Corrected against the original: `SHOT_END` never
> falls into `MAP_LOADED` (C9: it always replies 3); C5 converts a float
> for the emitter's floor; C10's volume reaches 1.1; when the switch's own
> handler is not called (C14). Record:
> `claude-workspace/wave5/coord/plancheck/PC_5d-3.md`.

Group conventions and group-wide questions: `ufo_interior.md` §0, §11.

## 1. Summary

The oil drill (kind 0x484) and its switch. Outside the drill's map the
kind is the rig: it turns at rest (its two rocking bones, twinkles while
drawn) and, once the switch (flag 0x351) sends `START`, spins up along
the ROM key table (speed, two clank sounds, an oil spray) and runs.
Mumbo's spell (the pod's `SHOT_END` with 0x54) spins it down, gives the
jiggy 0x42 and starts the stopping cutscene in map 0x111. There the same
kind is the bit: absent (removed) until the jiggy is out; in the
cutscene's step it bounces out (three hops) and lies still, splashing;
touching the jiggy defers its collection (`AFTER_LOOP`: `collect::start`,
Q-5a5-7). The switch hints twice to a player who cannot press it yet.

## 2. Contract (ids C…)

Random draws: C2 (running: the sound period, one draw per beat; the bit's
sparkles: per frame four `next_float < 0.015`, each hit two angle draws),
C3 (`next_float < 0.4`), C6 (one per splash), C7 (states 5, 7, 8: one
draw each), C11 (two angles per frame in `RUNNING`). Stop points: C10
converts the volume (`truncate_to_i32` of the scaled float) before
any store; the volume comes from the ROM keys or, turning, from the speed
(0.8..1.1, §9); C5 converts the floor's height to the emitter's `i16`.
Wraps: C10's volume word is shifted into the top bits (above 1.0 the top
bit is set: a `u32` shift); else none (the key field counts up to the
table's end mark; the bounces count down from 4 to 0).

| Id | Original | Reads / writes | Calls, in order | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `func_80800000_choildrill` (first update) | state; local words 0..2 | map 0x111: `collected_state(jiggy)` not 0 → delete; else `is_spawned(jiggy)` → C7(JIGGY_OUT); else C7(BIT_ABSENT); other maps C7(RIG_IDLE); 0x351 set → `set_active(false)`; else `bone_position(0x2B)`, the point 5000 below in words 0..2, `map_segment_hit` moves it to the hit | none | no bone: an unset stack value ([D]) | none | – | – | – |
| C2 | `func_80800104_choildrill` (update, 117 lines) | state, timer, words 3, 5, 7, key, bounces, phase, angle | 1 → delete; 4: F2a (`count_up_to_limit(timer, the key's time)`, speed by the keys × 180, past 3 s C3 by the speed, at the key its events and volume → C10, the next key; the end mark → C7(RUNNING)); 5: sound beat (`play_packed_sound`), timer, C3(0.5, on); 6: F2b; 7, 8: C6; 9: speed down, out → C7(RIG_IDLE), `set_active(false)`; then the rig model (`Marker::model` 0x91F): F2c; else drawn: sparkles, then the turn angle | none | key + 1 into 9 bits | none (key bounded by the end mark) | – | the `OilActor` fields beside the block | sounds |
| C3 | `func_808007DC_choildrill` | the loop sound | on: `update_loop_sound`, `set_loop_pitch`, spray by `next_unit() < 0.4`; off: `stop_loop_sound` | none | – | none | – | – | – |
| C4 | `choildrill_entrypoint_0` | – | particles at the point | none | the point as an int argument (the emitter callback's form) | none | – | – | – |
| C5 | `func_808008AC_choildrill` | the point's y (restored) | `add_emitter(8)`; the point's y := `floor_height_or_default` + 5; `run_particle_script`; `set_emitter_min_y(y)`; `set_bounce_hook(C4)`; `spawn_particles(8)`; C4; y restored | the float to `i16` conversion of the floor's height, after the script ran | – | none | – | – | – |
| C6 | `func_8080097C_choildrill` | timer | timer out → C4 at the floor height + 5; new timer (2 × draw) | none | – | none | – | – | – |
| C7 | `func_808009F8_choildrill` (K&R) | state, timer, words, bounces, `visible`, `placement_value` | 1: C8, `set_visible(false)`; 2: phase, previous phase and speed 0; 4: timer 0, `main_enter_pod_with_node_camera(own, None, 0x54, 0x810)`, `play_packed_sound`, the key := 1; 5: `start_track_if_free(0x18)`, speed 180, period (one draw) and countdown, timer 5; 6: origin, C8, bounces 4, timer 0.75; 7: random timer; 8: C8, random timer; 9: speed 180, timer 4, C3 off; then `play_animation(state)` | none | – | none | 1, 2, 4..9 | – | – |
| C8 | `func_80800B90_choildrill` | prop flag, collidable bit; model | `clear_prop_flag` (called without its argument: [D], the actor), `set_collidable(true)`, `set_model(0x610, the marker's animation)` | none | – | none | – | – | – |
| C9 | `func_80800BCC_choildrill` (message) | – | `SHOT_END`: 0x54 → C7(9), `spawn_collectible(DRILL_JIGGY, position, 3, None)`, `start_cutscene(0x111, 0x85)`; reply 3 for every argument; `MAP_LOADED`: 0x85 → C7(6), `main_enter_pod_with_node_camera(own, None, 8, 0x900)`, 1; else 0; `AFTER_LOOP`: `collect::start(own, DRILL_JIGGY, false)`, delete, 1; `TOUCHED`: `defer_message(0)`, `mark_collected(DRILL_JIGGY)`, 1; `START` → C7(4), 1; else 0 | none | – | none | – | – | – |
| C10 | `func_80800CF0_choildrill` | – | event 4, then 8: `play_packed_positional_sound` with the volume in the packed word, at the position; event 2, speed > 135 and `frame_masked(1)` not 0: spray | `truncate_to_i32` of volume × 1023 (no store before) | – | none | volume 0..1.1 | – | sounds |
| C11 | `func_80800F08_choildrill` (draw) | – | `set_standard_draw`; `RUNNING`: the bit's model (`cached_asset(0x610)`) along the cutscene's path, hop, `spawn_gold_twinkle`, `set_render_mode(1)`, `draw_model` | none | – | none | – | – | the draw |
| C12 | `choildrill_entrypoint_1` | – | – | none | – | none | – | – | – |
| C13 | `func_808010C0_choildrill` (switch first update) | the switch block; `kind_latch` | `bind_flag(0x351)`, `deactivate_when_pressed`, `kind_latch` := the flag | none | – | none | – | – | – |
| C14 | `func_80801110_choildrill` (switch message) | behaviour bits 29, 30 | `SWITCH_PRESSED`: `send_to_actor_id(0x484, START, 0)`, then the switch's handler; `STOOD_ON_TALK`: `strong_snowball(main)`: bit 29 clear and 0x351 clear → hint 0x12BE, bit 29, the switch's handler; else 0 (no handler); not strong: bit 30 clear and 0x351 clear → hint 0x12BD, bit 30; 0; other messages the switch's | none | – | none | – | – | – |
| C15 | `choildrill_entrypoint_2` | – | – | none | – | none | – | – | – |

### 2.1 Main items of the calls (plan check 5d-3, 2026-12-23)

Trait `OilDrillServices: ActorWorld + ContentWorld`; the switch's hooks add
`SwitchWorld`. The rest is `ufo_interior.md` §0.4.

| Plan word (rows) | Original | Main item | Reach |
|---|---|---|---|
| the jiggy (C1, C9) | `func_800D0B68`, `func_800D0A9C`, `func_800D0BD4`, `func_800D1000`, `_chjigsawcollect_entrypoint_1` | `collected_state`, `is_spawned`, `mark_collected`, `spawn_collectible`; `collectibles::jiggy::collect::start(world, spawner, CollectibleRef, territory_bit0)` | S |
| `line_hit` (C1) | `func_800BEF00` | `spatial::map_query::map_segment_hit(from, to: &mut Vec3, normal: &mut Vec3, SurfaceFlags) -> Option<TriangleHit>` | S |
| the landing particles (C4, C5) | `func_800BA4D0`, `func_800BA544` | `set_emitter_min_y(emitter, i16)`, `set_bounce_hook(emitter, BounceHook<Self>)` (names as `WaterServices`; `effects::water::BounceHook<W> = fn(&mut W, &Vec3)`); F4 is the hook | S |
| the floor (C5, C6) | `func_800C6920` | `collision::floor_height_or_default(position, above, below, SurfaceFlags) -> f32` | S |
| the clanks (C10) | `func_800C4140` | `SoundWorld::play_packed_positional_sound(packed: i32, position, packed_distances: i32)` | S |
| `may_press` (C14) | `func_800F6B94` | `actors::player::api::state::strong_snowball(player) -> bool` | S |
| the rocking bones (C2) | `func_8010262C`, `func_800E0AFC` | `posing::bone_overrides_of(marker, 2)`, `ModelRenderWorld::add_bone_override` | S |
| the twinkles (C2, C11) | `_fxtwinkle_entrypoint_2`, `_0` | `effects::sparkle::{spawn_slow_twinkle(position, sprite), spawn_gold_twinkle(position)}` | S |

## 3. State

Local block (T3); the actor's own floats the TU names beside the block
(+0x48 angle, +0x50 phase, +0x54 previous phase: the turn-target words
4a names, used here for the phase; +0x58 timer); behaviour bits 15..7
(`placement_value`: the key reached), `PresentationFlags::kind_index`
(bounces), `drawn_this_frame`. Switch: 5a-2's `Switch`, behaviour bits 29
(`kind_behaviour_bit_29`), 30 (`talk_latched`), lifecycle bit 20
(`kind_latch`). Flags 0x351; jiggy 0x42.

## 4. Types (ids T…)

- **T1** `OilDrillData { keys: Vec<SpinKey>, bounce_direction, jiggy_from,
  jiggy_to }`, `SpinKey { time, speed, events, volume }` (K6; the end
  mark is a key whose time is the end value, O5).
- **T2** `SpinEvents(u8)` with `SPLASH`, `CLANK_A`, `CLANK_B` [O2: three
  bits; others ignored].
- **T3** `OilDrillState { origin, sound_countdown, word_4 [O10],
  sound_period, word_6 [O10], speed }`.
- **T4** `states::{BIT_ABSENT 1, RIG_IDLE 2, SPINNING_UP 4, RUNNING 5, BOUNCING 6,
  STOPPED 7, JIGGY_OUT 8, SPINNING_DOWN 9}`; `literals`, `messages`.
- **T5** `DrillSwitchState { switch }`; `HINT_PRESS`, `HINT_CANNOT`.

## 5. Functions (ids F…)

Declarations: `src/hailfire_peaks/oil_drill.rs`, `oil_drill/switch.rs`.

| Id | Original | Rust item | Kind | C | fixed/preferred |
|---|---|---|---|---|---|
| F1 | `func_80800000_choildrill` | `first_update` | hook | C1 | fixed |
| F2 | `func_80800104_choildrill` | `update` with `spin_up`, `bounce`, `turn_phase` | hook | C2 | fixed |
| F3 | `func_808007DC_choildrill` | `running_sound(world, actor, pitch, on)` | fn | C3 | fixed |
| F4 | `choildrill_entrypoint_0` | `pub fn splash(world, point)` (the unused first argument dropped; the emitter's callback is this function) | pub fn | C4 | preferred |
| F5 | `func_808008AC_choildrill` | `floor_splash` | fn | C5 | fixed |
| F6 | `func_8080097C_choildrill` | `idle_splashes` | fn | C6 | fixed |
| F7 | `func_808009F8_choildrill` | `enter_state` | fn | C7 | fixed |
| F8 | `func_80800B90_choildrill` | `show_bit` | fn | C8 | fixed |
| F9 | `func_80800BCC_choildrill` | `on_message` | hook | C9 | fixed |
| F10 | `func_80800CF0_choildrill` | `key_events(world, actor, SpinEvents, volume)` | fn | C10 | fixed |
| F11 | `func_80800F08_choildrill` | `draw` | hook | C11 | fixed |
| F12 | `choildrill_entrypoint_1` | `drill_info` | pub fn | C12 | fixed |
| F13 | `func_808010C0_choildrill` | `switch::first_update` | hook | C13 | fixed |
| F14 | `func_80801110_choildrill` | `switch::on_message` | hook | C14 | fixed |
| F15 | `choildrill_entrypoint_2` | `switch::info` | pub fn | C15 | fixed |

## 6. The cut

`oil_drill.rs` and `oil_drill/switch.rs`. F2 (117 lines) splits into
`spin_up` (state 4), `bounce` (state 6) and `turn_phase` (the rig's
phase, events at the two crossings, the rocking bones); the rest stays in
`update` (O7: state step, then rig or sparkles, then the angle).

## 7. Idioms

- **`SHOT_END` replies 3 for every shot**, also for the ones it does
  nothing with.
- **The key reached is kept in the placement value's field** (behaviour
  bits 15..7), as the jukebox keeps its track.
- **`collect::start`** gets the drill itself as spawner and
  `territory_bit0 = false` (**Q-5a5-7 answered: agreed**; every C caller
  passes the address of its own actor).

## 8. Names (ids N…)

- **N9** `SpinKey`, `SpinEvents`, `spin_up`, `bounce`, `turn_phase`,
  `running_sound`, `splash`, `floor_splash`, `idle_splashes`, `show_bit`,
  `key_events`; states as T4.

## 9. For the specification and the adapter

- C1: map 0x111 with the jiggy collected / out / neither; other maps;
  0x351 set / clear.
- C2: the key band (timer at and past the key's time; the end mark);
  bounces 1 and more; the phase crossing 92 and 272 from below.
- C9: `SHOT_END` 0x54 and another argument (3 both); `MAP_LOADED` 0x85 /
  another.
- C10: volumes 0, 1, 1.1; event bits combined; odd and even frames.
- C14: a strong snowball / not; each hint heard / not; 0x351 set; whether
  the switch's own handler ran.

## 10. Considered and rejected

- A key-table interpreter type: the table is read in one place (F2a).
- The LinkedSwitch R-param for the switch (Q-5d3-10).

## 11. Open questions (ids Q-5d3-…)

- Q-5d3-10 (U1): the switch's steps (answered in U1: as planned, P1-16).
- 0x49 is 4a g2's `MAP_LOADED` (P1-02; was `CUTSCENE_STEP`).
- **Q-5d3-15 (against 4a).** The drill uses the actor's turn-target
  floats (+0x50, +0x54) and +0x48 as its phase and angle (the TU's own
  struct). Planned as views on those fields with the drill's names;
  recommended: 4a's names stay, the drill's views document the reuse.
  **Answered (2026-12-12, P2-08):** as planned: the drill's phase and
  angle are views over 4a's turn-target fields; 4a's names stay.

## 12. Checks

- [x] All 15 functions read; each once.
- [x] Contract complete; C10's stop point; key and bounces bounded.
- [x] F2 has helpers.
- [x] Declarations compile.
- [x] `func_800BEF00` is main's `map_query::map_segment_hit`: it shortens
      the second point to the hit (plan check).
