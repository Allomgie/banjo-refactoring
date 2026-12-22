# Plan: `actors::enemies::{lava_hand, wall_snake}` (from `ch/lava/hand.c`, `ch/wallsnakebaddy.c`; decomp `dd255b2`)

> **Erratum (2026-12-19, wave-6 answers):** Bottles' revenge (6-3) is the only sender of messages 1, 2 and 0x97, so they are global `Message` constants (P1-01, Q-63-1, Q-63-3): `WOKEN` → `Message::POSSESSED` (1); `LEFT_BEHIND` → `Message::RELEASED` (2); `OFFSET_QUERY` → `Message::ATTACH_POINT` (0x97) (the message constants only; a state-change reason `WOKEN` stays). The provisional module constants are not declared; the first porter who needs one adds it to 4a's `impl Message` under the global name.

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

> **Plan check 5b-3 (2026-12-22):** the callees, messages, flag accessors, bounds and module paths are aligned with main (the checkout of 2026-12-22); the record of every change (old → new), the items main lacks (M1–M6) and the questions PC-5b3-1 to PC-5b3-5 (answered provisionally by D-W5-62 to D-W5-64, 2026-12-22) is `claude-workspace/wave5/coord/plancheck/PC_5b-3.md`. The plan's own questions keep their history: where an Answered line names a (P) item that main now has under another name, main's name in the plan's tables wins. Bounds follow rule 19a as `anemone.md` §0.1 states it; the shared `lob` helper is `actors::enemies::gargoyle::lob`.

Read `anemone.md` §0 first (the group's pattern, flag views, messages).

## 1. Summary

Two kinds that wait in a hole and strike out when the player comes near.

- A **lava hand** (actor 0x3E9, Hailfire Peaks) waits small in the lava.
  A player in its cylinder (or the driver's button) makes it rise on the
  player's side with one of two models and swipe. While up it lights the
  lava (a light at its palm bone) and roars (a loop sound whose pitch and
  volume follow the distance or the animation). Shot by an egg it burns
  and sinks, fading; burning it throws flame particles. Two **flame
  children** (actor 0x400) spawned on activation follow it: the first
  is drawn by the hand's draw at six bones, the second at two.
- A **wall snake** (actor 0x111) waits in a wall hole and lunges up or
  down at a player within its circle and height band. Shot, it dies with
  a burst of particles, trails smoke for a while and may drop a reward
  (a deferred bouncing spawn).

Two K2 modules; the hand's module has `lava_hand::flame` for the child
kind (it lives only through the hand: the hand spawns, links and draws
it).

## 2. Contract (ids C…)

No stop, no wrap, no draw unless said. `h:` rows are the hand's, `f:`
the flame child's, `s:` the snake's.

| Id | Original; callers | Reads / writes | Calls, in order | Stops, draws | Domain; adapter |
|---|---|---|---|---|---|
| C1 | `chlavahand_entrypoint_0`, `chlavahand_entrypoint_1`, `chwallsnakebaddy_entrypoint_0` | – | – | – | the descriptors (§6.1) |
| C2 | h `func_80800000`; first update | lifecycle 24, 16; `target_yaw` | `set_alert(true)`, not visible; the full scale := scale | – | – |
| C3 | h `func_80800024`; C4 (WAIT) | shadow mode, model, state | shadow mode 1; the side of the main player (`yaw_offset_to_point` from `player_position_of(main_player)`): −90..0 → `set_model(left model, the marker's animation)`, SWIPE_LEFT; 0..90 → the right model, SWIPE_RIGHT; else no change; `set_collidable(true)` | – | outside ±90: the state stays WAIT (planned as the C) |
| C4 | h `func_80800124`; update | state, timer, scale, local radii, loop sound | §6.2; then C5 | C6's | all 64 states |
| C5 | h `func_80800910`; C4 | lifecycle 16, local light | §6.2 (the light) | – | `bone_position` none: the light keeps its position (**[D]**: the C passes an unset local) |
| C6 | h `func_80800A30`; C4 | – | drawn this frame and `bone_position(a drawn burn bone)` → `run_script(none, the bone, none, scale, flame script)` | **Draw:** one (the bone) | the draw is 0..12 over a table of 12: index 12 reads the next initialised word (the hand's descriptor's first word, defined ROM data outside the halfword range), which no joint id matches, so `bone_position` gives `None` and no flame spawns; reproduced: the draw is kept and index 12 is no bone (P1-11; `P1-11_CHECKS.md` §4; Q-5b3-6) |
| C7 | h `func_80800AAC`; message | §6.3 | §6.3 | – | – |
| C8 | h `func_80800D8C`; draw | – | `set_standard_draw`; a partner and drawn this frame and the state in 2..7 → C10(partner) | – | – |
| C9 | f `func_80800E0C`; the child's update | scale, alpha, lifecycle 16 | the partner's marker number equals the kept number: the hand (`of_marker`) not suspended and above scale 0.2 → by the hand's state (§6.2); else `mark_marker_for_deletion(own marker)` | – | – |
| C10 | h `func_80800FB4`; C8 | the child's frame flag | `standard_pre_draw(child)`; the child's model: the first flame → C11 at six bones of the hand, else at two; drawn this frame | – | the child's shadow-mode argument is unread by C11 (not ported) |
| C11 | h `func_808011BC`; C10 | – | `bone_position(hand, bone)`, `set_env_alpha(alpha)`, `set_render_mode(2)`, the model drawn at the bone with the scale | – | `bone_position` none: drawn at an unset point in the C (**[D]**: skip the bone) |
| C12 | s `func_80800000`; update | state, timer, lifecycle 19 | §6.2 | – | all 64 states |
| C13 | s `func_8080027C`; draw | lifecycle 20, 19 | §6.2 (the draw) | **Draw:** the particles' (`bt_render`) | – |
| C14 | s `func_808004FC`; C15 (`SHOT`) | lifecycle 20, collidable, state | latch set; `set_collidable(false)`; `play_animation(DYING_DOWN if LUNGE_DOWN else DYING_UP)`; two `play_one_shot`; `drops_reward` → the point 60 ahead (`add_assign_xz_direction`), `DeferredCalls::push(spawn_bouncing, [the reward id, x, y, z, yaw as words])` | **Draw:** `drops_reward`'s | the floats go as their bits (T26 `word_of`) |
| C15 | s `func_808005D8`; message | – | §6.3 | – | – |
| C16 | s `func_80800650`; first update | – | `probe_floor_ahead` | – | [D] the actor passes through its register |

Exceptions: none of O6, O7, O9 (C6's index 12 reads defined data and is
reproduced, P1-11; Q-5b3-6).

## 3. State

| Original | Class | Becomes |
|---|---|---|
| hand local words 4, 5, 6 (+0x28..+0x30) | game state | `LavaHandLocal { light: Option<LightId>, inner_radius, outer_radius }` (R-local) |
| hand `target_yaw` (+0x54) | game state | the full scale (O3 view `full_scale`) |
| flame `target_pitch` (+0x50) as an integer | game state | the hand's marker number when spawned (O3 view `hand_number`, T26) |
| both +0x3C | game state | `partner` (Q-5-5) |
| hand presentation 15..14 | game state | 4a group 1's shadow mode (1 risen, 2 shot) |
| hand, flame activity 31..16 | game state | `radius()` (stage F): set on `ACTIVATED`, copied to the second flame |
| snake lifecycle 20, 19 | game state | private views `burst_pending` (5-0's `kind_latch`), `smoking` (5-0's lifecycle-19 accessor, D1 of 5b-2) |
| `D_808013D0`, `D_80801418` (hand, flame), `D_808007B4` (snake) | initialised data | the descriptors |
| hand: loop sound, flame script, burn bones (12), respawn table | initialised data | `LavaHandData::{roar, flame_script, burn_bones, …}` |
| snake: five sounds, the burst's emitters (counts, asset ids, scripts), the smoke colour, respawn table | initialised data | `WallSnakeData::{wake_sound, lunge_sounds, death_sounds, burst: [BurstPart; 5], smoke_script, smoke_colour, …}` |

## 4. Types

Declarations: `workers/p5/g5b3/src/lava_hand.rs` (compiled).

- **T1 `LavaHandLocal`** (R-local): `light: Option<LightId>` (O4: the C
  tests the word for zero), `inner_radius: f32`, `outer_radius: f32`.
- **T2 states.** `lava_hand::state::{WAIT 1, SWIPE_LEFT 2, SWIPE_RIGHT 3,
  BURN_LEFT 4, BURN_RIGHT 5, SINK_LEFT 6, SINK_RIGHT 7, GONE 8, DONE 9}`
  (p: left and right are the player's side); `wall_snake::state::{WAIT 1,
  LUNGE_DOWN 2, LUNGE_UP 3, DYING_DOWN 4, DYING_UP 5}`.
- **T3 `BurstPart`** (the snake's data): `count: u8`, `asset: u16`
  (the emitter's asset type, `set_asset_type_from`).
- **T4 constants:** `HAND_ID`, `FLAME_ID`, the two hand models and two
  flame models, the palm bone, the six and two flame bones; `SNAKE_ID`,
  `REWARD_ID` (3, p); the snake's height band (500 below, 360 above),
  the lunge sound marks, the rest time (0.4); the hand's swipe scale
  marks (0.09, 0.8), the roar range (1000), the light colour.

## 5. Functions (ids F…)

`<W>` is `LavaHandWorld`, `WallSnakeWorld` (K3; the hand's adds
main's `LightServices` for the light list, the snake's `DeferredWorld`). Fixed unless (p).

| Id | Original | Rust item | Kind | Row |
|---|---|---|---|---|
| F1 | `chlavahand_entrypoint_0` | `lava_hand::info` (and `entry`) | ported | C1 |
| F2 | `func_80800000_chlavahand` | `lava_hand::first_update` | ported | C2 |
| F3 | `func_80800024_chlavahand` | `lava_hand::rise` | ported | C3 |
| F4 | `func_80800124_chlavahand` | `lava_hand::update` | ported | C4 |
| F5 | `func_80800910_chlavahand` | `lava_hand::update_light` | ported | C5 |
| F6 | `func_80800A30_chlavahand` | `lava_hand::throw_flame` | ported | C6 |
| F7 | `func_80800AAC_chlavahand` | `lava_hand::on_message` | ported | C7 |
| F8 | `func_80800D8C_chlavahand` | `lava_hand::draw` | ported | C8 |
| F9 | `func_80800E0C_chlavahand` | `lava_hand::flame::update` | ported | C9 |
| F10 | `func_80800FB4_chlavahand` | `lava_hand::flame::draw_on_hand<W>(world, flame: ActorIndex, list: &mut DisplayList)` | ported | C10 |
| F11 | `func_808011BC_chlavahand` | `lava_hand::flame::draw_at_bone<W>(world, list, hand: ActorIndex, bone: i32, scale: f32, alpha: u8, model)` | ported | C11 |
| F12 | `chlavahand_entrypoint_1` | `lava_hand::flame::info` (and `entry`) | ported | C1 |
| F13 | – | `lava_hand::swipe`, `burn`, `sink` (the arms of F4 with the roar) | helpers (cut) | C4 |
| F14 | `func_80800000_chwallsnakebaddy` | `wall_snake::update` | ported | C12 |
| F15 | `func_8080027C_chwallsnakebaddy` | `wall_snake::draw` | ported | C13 |
| F16 | `func_808004FC_chwallsnakebaddy` | `wall_snake::die` | ported | C14 |
| F17 | `func_808005D8_chwallsnakebaddy` | `wall_snake::on_message` | ported | C15 |
| F18 | `func_80800650_chwallsnakebaddy` | – (`probe_floor_ahead` is the first-update hook) | merged (a pass-through) | C16 |
| F19 | `chwallsnakebaddy_entrypoint_0` | `wall_snake::info` (and `entry`) | ported | C1 |
| F20 | – | `wall_snake::burst` (the five emitters and the dust, F15's first part) | helper (cut) | C13 |

18 originals: 17 ported, 1 merged (F18); helpers F13, F20 cut.

## 6. The cut

### 6.1 The descriptors

| Kind | update | alt. | draw | remove | handlers | first update | message | data |
|---|---|---|---|---|---|---|---|---|
| hand (0x3E9) | F4 | std | F8 | – | std | F2 | F7 | – (local only); respawn table |
| flame (0x400) | F9 | std | `draw_nothing` | – | std | – | – | – |
| snake (0x111) | F14 | std | F15 | – | std | `probe_floor_ahead` | F17 | – ; respawn table |

### 6.2 The updates

**Hand** (F4). The states:

- WAIT: driven → `button_frames(actor, 1)` nonzero → F3. Else the timer
  ran out (`step_timer_or_expire`) and
  `noticeable_player_within_cylinder(position, placement × 10, 200,
  −200)` → F3. The scale := the hidden scale (0.1) every frame.
- SWIPE (F13 `swipe`): the scale grows from the hidden scale to the full
  one over the first marks, shrinks over the last, full between. The
  roar: `update_loop_sound` while within the roar range, its pitch by
  the distance (`remap_clamped`), its volume by the sine of the
  animation. At 0.2 and 0.52 `play_packed_positional_sound` with a drawn
  pitch (**Draw:** one each); else stopped → timer := 1 (driven) or 2,
  WAIT, `stop_loop_sound`. The radii := scale × 150, × 300.
- BURN (F13 `burn`): a chance of 0.1 → F6 (**Draw**); the roar on, its
  pitch and volume by the animation; the scale approached to full; at
  0.02 a packed sound with a drawn pitch, at 0.7 a fixed one; stopped →
  `set_target_class(2)`, `set_respawn_state(2)`, SINK of the same side,
  and the radii are left as they are this frame; else the radii grow
  with the animation.
- SINK (F13 `sink`): the alpha as a fraction drives the roar's pitch and
  volume, the chance of F6 (**Draw**) and the radii (shrinking to 0).
- GONE: a loop sound → `stop_loop_sound`; then as DONE: nothing.

Then F5: visible := the state in 2..=7. A light without visible → freed,
none; visible without a light → allocated at the position, its colour,
flags 1, the radii, lit. With a light: at the palm bone, the radii.

**Flame** (F9), by the hand's state: SWIPE → the scale pulses with the
sine of the flame's own animation over the hand's scale, alpha 255;
BURN → below 0.99 of the hand's animation the scale grows to twice the
hand's, alpha 255; SINK → the scale and alpha follow the hand's alpha;
other states → nothing more. In the three cases visible is set.

**Snake** (F14):

- WAIT: the timer counts down by the frame time while above 0 (the C
  subtracts; no `step_timer`). At 0: the main player's height
  (`Position::y`); driven → `button_frames(actor, 1) == 1`, else
  `noticeable_player_within_circle(position, placement)`; then the
  height band: at or below → LUNGE_DOWN when within 500 below; above →
  LUNGE_UP when within 360 above; the wake sound.
- LUNGE: the hiss at 0.18 and 0.31, the bite at 0.6; at 0.999 → WAIT,
  timer := the rest time.
- DYING: stopped → `set_respawn_state(3)`; past 0.7 → smoking cleared.

**Snake draw** (F15): part selectors (`set_part_selector`) 3 (the
hole's cover: WAIT or `in_cycle` → 0, else 1), 4 (alive) and 5
(dying); `set_standard_draw`; drawn this frame: burst pending → cleared,
smoking set, F20 at model point 4 (the drawn model's points, 4a group
1's shared points buffer); smoking → `in_cycle` clears it; at model
point 4 on odd frames (`frames`) one smoke particle with the colour.

### 6.3 The message hooks

| Message | Hand (F7) | Snake (F17) |
|---|---|---|
| `AFTER_LOOP` (0x3D) | two flames `spawn_at_point(FLAME_ID, position, 0)`: the first gets the first flame model, the hand and the flame become partners, the flame keeps the hand's marker number; the second gets the second model, its partner the hand, the number, and the hand's radius (each `None` panics, "lava hand: first flame spawn failed" and "lava hand: second flame spawn failed": P1-11, §0.1 of `anemone.md`, §9's DEVIATIONS row) | – (0) |
| `SHOT` (0x40) | SWIPE_LEFT → BURN_LEFT, SWIPE_RIGHT → BURN_RIGHT; shadow mode 2; `set_collidable(false)` | F16 |
| `Message::POSSESSED` (0x01, on main's catalogue; sender: Bottles' revenge (`ch/evilspirit.c`, wave 6, 6-3); Q-63-1) | WAIT | – (0) |
| `Message::RELEASED` (0x02, on main's catalogue; as above) | timer := 2, WAIT | – (0) |
| `ACTIVATED` (0x95) | `defer_message(0)` (the flames come in `AFTER_LOOP`); radius := placement × 10 × 1.2 (truncated) | – (0) |
| `Message::ATTACH_POINT` (0x97, global by Q-63-3; **missing** in the catalogue: the first porter adds it, `PC_5b-3.md` M1) | `set_vector`: forward and up by 200 / scale | `set_vector`: forward 150 |

Every handled message replies 1.

## 7. Idioms

- The roar's three calls (update, pitch, volume) repeat in each arm with
  different inputs: one private helper `roar(world, actor, on, pitch,
  volume)` (F13's arms call it).
- The hand's radii are kept only for the light (F5 reads them): fields
  of the local, not `Motion` (the hand never moves).
- The flame keeps its link as `partner` plus the number (a
  `TrackedActor` split over two fields, as the C has it).

## 8. Names

| Original | Name |
|---|---|
| actor 0x3E9, 0x400, 0x111 | **lava hand**, **flame**, **wall snake** |
| the hand's loop sound | **roar** |
| bone 0x2D | **palm bone** (p) |
| snake lifecycle 20, 19 | **burst pending**, **smoking** |

## 9. For the specification and the adapter

- **State:** local words 4..6; `target_yaw`, `target_pitch` (flame);
  partner; presentation 15..14; activity 31..16; lifecycle 16, 19, 20,
  24; the light list; the loop sound.
- **Cases:** every state of the three kinds; the side outside ±90; F6's
  index 12; a flame whose hand was replaced (number mismatch); a hand
  below scale 0.2 or suspended; the snake at both band edges.
- **Draws:** C6, the packed sounds' pitches, BURN's and SINK's chances,
  C14's `drops_reward`.
- **DEVIATIONS row (the unit adds; P1-11 as for Q-5b2-12):** a failed
  flame spawn of `AFTER_LOOP` panics where the console writes through
  null (a TLB-miss crash); unreachable while the flame's descriptor
  (0x400) has the standard constructor, which never returns null
  (`P1-11_CHECKS.md` §1). A guard never hit.

## 10. Considered and rejected

- **The flame as its own module:** it has no behaviour apart from the
  hand (its update reads the hand's state, the hand draws it).
- **One function for the hand's three roar arms:** they differ in the
  enable, the pitch and the volume inputs and in the scale; F13 keeps
  three arms with the shared `roar` helper.

## 11. Open questions

- **Q-5b3-6. The flame bone draw reads past its table** (F6): the draw
  is 0..12, the table has 12 bones, so index 12 reads the next word
  (the descriptor's first word) as a bone. Recommendation: keep the
  draw and treat index 12 as no bone (no particle), which is what
  `bone_position` of a bone beyond the skeleton gives; the porter
  checks that against the original's skeleton lookup.
  **Answered (2026-12-12, P1-11):** as planned: index 12 reads defined
  ROM data and is reproduced (the draw kept, no bone, no flame); the
  lookup check is done (`P1-11_CHECKS.md` §4: both skeleton searches
  find no joint for that word, as the port's `bone_position` gives
  `None`).

## 12. Checks

- [x] All 18 functions read in full; each once in §5.
- [x] Draws listed (C6, F13's, C14); no stops.
- [x] F4 (140 lines) cut by state (F13); F15 with F20.
- [x] Declarations compile (scratch crate).
- [ ] Not checked: [D] items C5, C11 (an unset local in the C); the
      flame's second model branch is reached only through the partner
      link (the hand's partner is the first flame).
