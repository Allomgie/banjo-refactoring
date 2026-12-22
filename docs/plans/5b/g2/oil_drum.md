# Plan: `actors::enemies::{oil_drum, toxic_cloud}` (from `ch/factory/drums.c`, `ch/factory/toxiccloud.c`; decomp `dd255b2`)

> **Erratum (2026-12-19, wave-6 answers):** Bottles' revenge (6-3) is the only sender of messages 1, 2 and 0x97, so they are global `Message` constants (P1-01, Q-63-1, Q-63-3): `WOKEN` → `Message::POSSESSED` (1); `LEFT_BEHIND` → `Message::RELEASED` (2); `OFFSET_QUERY` → `Message::ATTACH_POINT` (0x97) (the message constants only; a state-change reason `WOKEN` stays). The provisional module constants are not declared; the first porter who needs one adds it to 4a's `impl Message` under the global name.

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

> **Plan check 5b-2 (2026-12-22):** aligned to main as checked out in worker w7 (the names below are main's) and to 5b-1's checked API; the changes (old → new), the items main lacks (M1…) and the open points (PC-5b2-…) are in `claude-workspace/wave5/coord/plancheck/PC_5b-2.md`.

Read `minjo.md` §0 first (the group's pattern, flag views, messages).

## 1. Summary

Grunty Industries' waste area: drums and the clouds they release.

- An **oil drum** (actor 0x3F0) lies dormant until its timer runs out
  while the player is in its territory and no other drum works the same
  side of the player. It then rolls after the player along its route.
  At random checks it attacks, while the cap of clouds and attacking
  drums in its territory volume is not reached: in the attack animation
  a deferred message spawns a **toxic cloud**. When knocked or broken it
  bursts into three particle emitters whose particles bounce with the
  drum's callbacks.
- A **toxic cloud** (actor 0x3FF) fades in and drifts inside its volume.
  When the player enters the volume, the nearest cloud chases them along
  the floor. While the player is inside, a cloud starts their air timer
  (4c's water functions) and engulfs them. It is drawn as nine puffs.

The two TUs share nothing but the cloud's id and the cap count. Two K2
modules.

## 2. Contract (ids C…)

No stop, no wrap, no draw unless said. `d:` rows are the drum's, `t:`
the cloud's.

| Id | Original; callers | Reads / writes | Calls, in order | Stops, draws | Domain; adapter |
|---|---|---|---|---|---|
| C1 | `chfactorydrums_entrypoint_2`, `chfactorytoxiccloud_entrypoint_0` | – | – | – | the descriptors (§6.1) |
| C2 | d `func_80800000`; C4 | – | the clouds (`actors_of_id`) and the drums in ATTACK in the same territory volume (`territory_volume_at`) counted against the cap (`placement_value` − the first variant) | – | the cap from the variant; a negative cap allows none |
| C3 | d `func_80800130`; C4 | – | no other attacking drum on the drum's side of the player (the dot product of the two offsets) | – | – |
| C4 | d `func_808002B8`; ROLL | `timer` | driven: one frame in eight, not the special variant, C2 and button 1 pressed → `play_animation(ATTACK)`. Else the timer ran out (the reporting step) and one frame in eight: not special and C2 → `play_animation(ATTACK)`; `timer` := `next_float_in` (the check period) | **Draw:** one when the timer ran out on such a frame | – |
| C5 | d `func_808003A8`; first update | data | `SteerResult::reset` | – | – |
| C6 | d `func_808003DC`; update | §6.2 | §6.2 | C4's; the bounce callbacks' | all 64 states |
| C7 | d `chfactorydrums_entrypoint_0`, `chfactorydrums_entrypoint_1`; the emitters' bounce callbacks | – | a particle of the bounce script at the particle's position (`bt_render::particles::script::create_from_script`): the normal drum's or the variant's | – | **a `bt_render` callback** (`EmitterSettings::set_last_bounce_callback`, `func_800BA544`): two items of main's type `bt_render::particles::emitter::BounceCallback` = `fn(&mut EmitterSettings, &Vec3)` (the emitter and the particle's position) |
| C8 | d `func_80800CD0`; C6, C9 | state, `Motion`, `timer`, target speed | by the state **before** the animation: DORMANT: `set_collidable(true)`, `visible` set, `timer` := `next_float_in`, speed 0; ROLL: `set_duration`, speed 0, target speed := the roll speed; BROKEN: `set_respawn_state(3)` (result unread); then `play_animation(state)` | **Draw:** DORMANT's | every state |
| C9 | d `func_80800D90`; message | §6.3 | §6.3 | – | – |
| C10 | t `func_80800000`; first update | alpha, state | placed (the private view `placed` over main's `PresentationFlags::overlay_resident`, presentation bit 5, D-W5-56): fully visible, DRIFT; else FADE_IN with alpha 0 | – | – |
| C11 | t `func_808000F0`; C12 | – | not in FADE_IN or ENGULF; the main player in the zone (`territory_volume`) and in range; `has_transformation_in(the breathing transformations)` | – | – |
| C12 | t `func_808001B8`; update | §6.2 | §6.2 | C17's | all 64 states |
| C13 | t `func_80800AD8`; C12 | – | **the chase point**: the player's face (the midpoint of two body parts for the bear-and-bird forms, else the head) pushed forward | – | **[D] asm-only** (the mapping's review gives its contract; ported from the assembly) |
| C14 | t `func_80800BF8`; C12 | – | the player within the engulf radius (the scale × one of two factors by the driven bit) | – | – |
| C15 | t `func_80800C7C`; draw | puffs | nine billboards (`bt_render::sprite`) at the puffs' positions, each with its frame and alpha; marks drawn | – | – |
| C16 | t `func_80800FCC`; C12 | – | the floor below (`world::spatial::map_query::map_segment_hit`, `func_800BEF00`: a services method) and the volume's top (`territory_volume`): the height to keep | – | – |
| C17 | t `func_80800A34`; C12 | puffs | a puff whose timer ran out gets new offsets (`next_float_in`, `Rng`) and timer; drawn: a particle at it | **Draw:** several per renewed puff | – |
| C18 | t `func_808010B8`; DRIFT, CHASE | target yaw, `Motion` | driven: `steer_by_stick`, the speed from the stick, C19 | – | – |
| C19 | t `func_80801164`; C12, C18 | yaw, target yaw | the yaw and the target yaw swapped around `move_actor_or_stay(steps, undo_on)`, so the move goes along the target yaw | – | **[D] the move word and mask come in registers from the caller** (planned as parameters) |
| C20 | t `func_808011A0`; message | §6.3 | §6.3 | – | – |
| C21 | t `func_808012C4`; C12 | – | the nearest cloud (`actors_of_id`) that is not `placed` (presentation bit 5, `overlay_resident`) | – | none: `None` |

Exceptions: none of O6, O7, O9.

## 3. State

| Original | Class | Becomes |
|---|---|---|
| drum data block 0 (0xC) | game state | `OilDrum { steer }` |
| drum ids 8..0 | game state | the block copy (`ActorIds::kind_value`/`set_kind_value`; **wraps**, Q-5b2-15) |
| drum `target_pitch` (actor +0x50) | game state | the target speed (O3 view) |
| cloud data block 0 (0x144) | game state | `ToxicCloud { puffs: [Puff; 9] }` |
| cloud lifecycle 19 | game state | `air_timer_running` (private view over main's `LifecycleFlags::kind_latch_2`) |
| `D_8080125C` (drum), the cloud's descriptor, the tables | initialised data | the descriptors' data |
| `D_808011CC`, `D_80801208` (bounce scripts), `D_80801044` (ice), `D_80801250` (attach offset), the sounds and curves of the update | initialised data | `OilDrumData::{bounce, variant_bounce, ice_chunks: IceChunksRef, attach_offset, rise_sound, roll_loop, speed_curve, …}` |
| the cloud's sprite, particle and timer tables | initialised data | `ToxicCloudData::{puff_sprite, puff_particle, …}` |

## 4. Types

Declarations: `workers/p5/g5b2/src/drums.rs` (compiled).

- **T1 `OilDrum`** (0xC): `steer: SteerResult`.
- **T2 `Puff`** (0x24, p: the porter confirms the field types from the
  draw): `timer: f32`, `elapsed: f32`, `index: i32`, `first: Vec3`,
  `second: Vec3`. **`ToxicCloud { puffs: [Puff; 9] }`**.
- **T3 states.** `oil_drum::state::{DORMANT 1, RISE 2, ROLL 3, STOP 4,
  ATTACK 5, BREAK 6, BROKEN 7, RELEASED 8}` (8 has no case: the drum
  stands still until removed); `toxic_cloud::state::{FADE_IN 1, DRIFT 2,
  CHASE 3, ENGULF 4, RECOVER 5, FADING 6}` (p).
- **T4 constants:** `DRUM_ID`, `CLOUD_ID`, `VARIANT_SPECIAL` (the variant
  with the other model and bounce), `FIRST_VARIANT`, the steer numbers,
  the speeds; the cloud's `CHASE_SPEED`, the engulf factors, the heading
  tries (6), `WATER_KIND` (4c's air timer 4).

## 5. Functions (ids F…)

`<W>` is `OilDrumWorld`, `ToxicCloudWorld` (K3; the cloud's services add 4c's
water functions `enter_water(water: WaterType)` and `leave_water()` of `actors::player::vitals::air`; `kind_latch_2` is on main). Fixed unless (p).

| Id | Original | Rust item | Kind | Row |
|---|---|---|---|---|
| F1 | `chfactorydrums_entrypoint_2` | `oil_drum::info` (and `entry`) | ported | C1 |
| F2 | `func_80800000_chfactorydrums` | `oil_drum::below_cap -> bool` | ported | C2 |
| F3 | `func_80800130_chfactorydrums` | `oil_drum::side_free -> bool` | ported | C3 |
| F4 | `func_808002B8_chfactorydrums` | `oil_drum::try_attack` | ported | C4 |
| F5 | `func_808003A8_chfactorydrums` | `oil_drum::first_update` | ported | C5 |
| F6 | `func_808003DC_chfactorydrums` | `oil_drum::update` | ported | C6 |
| F7 | `chfactorydrums_entrypoint_0` | `oil_drum::bounce_particle` | ported | C7 |
| F8 | `chfactorydrums_entrypoint_1` | `oil_drum::variant_bounce_particle` | ported | C7 |
| F9 | `func_80800CD0_chfactorydrums` | `oil_drum::enter_state` | ported | C8 |
| F10 | `func_80800D90_chfactorydrums` | `oil_drum::on_message` | ported | C9 |
| F11 | – | `oil_drum::roll` (ROLL's body) | helper (cut) | C6 |
| F12 | – | `oil_drum::burst` (BREAK's three emitters) | helper (cut) | C6 |
| F13 | `chfactorytoxiccloud_entrypoint_0` | `toxic_cloud::info` (and `entry`) | ported | C1 |
| F14 | `func_80800000_chfactorytoxiccloud` | `toxic_cloud::first_update` | ported | C10 |
| F15 | `func_808000F0_chfactorytoxiccloud` | `toxic_cloud::player_in_zone -> bool` | ported | C11 |
| F16 | `func_808001B8_chfactorytoxiccloud` | `toxic_cloud::update` | ported | C12 |
| F17 | `func_80800AD8_chfactorytoxiccloud` | `toxic_cloud::chase_point -> Vec3` | ported (from the assembly) | C13 |
| F18 | `func_80800BF8_chfactorytoxiccloud` | `toxic_cloud::player_engulfed -> bool` | ported | C14 |
| F19 | `func_80800C7C_chfactorytoxiccloud` | `toxic_cloud::draw` | ported | C15 |
| F20 | `func_80800FCC_chfactorytoxiccloud` | `toxic_cloud::hover_height -> f32` | ported | C16 |
| F21 | `func_80800A34_chfactorytoxiccloud` | `toxic_cloud::renew_puffs` | ported | C17 |
| F22 | `func_808010B8_chfactorytoxiccloud` | `toxic_cloud::driven_move` | ported | C18 |
| F23 | `func_80801164_chfactorytoxiccloud` | `toxic_cloud::move_along_target<W>(world, actor, steps: MoveSteps, undo_on: MoveResult) -> MoveResult` | ported | C19 |
| F24 | `func_808011A0_chfactorytoxiccloud` | `toxic_cloud::on_message` | ported | C20 |
| F25 | `func_808012C4_chfactorytoxiccloud` | `toxic_cloud::nearest_cloud -> Option<ActorIndex>` | ported | C21 |
| F26 | – | `toxic_cloud::drift` (DRIFT's heading search) | helper (cut) | C12 |

23 originals: 23 ported (F17 from the assembly); three helpers cut.

## 6. The cut

### 6.1 The descriptors

| Kind | update | alt. | draw | remove | handlers | first update | message | data |
|---|---|---|---|---|---|---|---|---|
| drum (0x3F0) | F6 | std | `draw_with_message_setup` | – | std | F5 | F10 | block 0 `OilDrum` (0xC) |
| cloud (0x3FF) | F16 | std | F19 | – | std | F14 | F24 | block 0 `ToxicCloud` (0x144) |

### 6.2 The updates

**Drum** (F6). Not BROKEN: `push_players_out_of_actor(…, the half
radius)`. Nothing more while suspended. The states:

- DORMANT: driven: the stick past the wake threshold → RISE. Else the
  timer ran out, `player_in_territory` and F3 → RISE.
- RISE: the rise sound; stopped → ROLL.
- ROLL (F11). Driven: `steer_by_stick`, the speed from the stick,
  `move_actor_or_stay(DRIVEN_STEPS, HIT_WALL)`, `set_duration`; F4. Not
  driven:
  - on a turn frame: in the territory and F3 → target yaw :=
    `yaw_to_player_of(main)`; else F9(STOP);
  - the steer block: the block copy goes into ids 8..0 (wrap);
  - `turn_after_step(the block copy, …)`;
  - the speed approached to the target speed;
  - `move_actor_scaled(ROLL_STEPS, the curve)`, `set_duration_by_speed`;
  - F4.
- STOP: `play_one_shot_at` (the stop sound); stopped: suspended → the
  frame ends; else `timer` := the pause, F9(DORMANT).
- ATTACK: the loop sound while the animation is in its moving part, its
  pitch eased by the animation; at the attack time `defer_message` (the
  cloud spawns in `AFTER_LOOP`) and the frame ends; stopped:
  `stop_loop_sound`, then driven or in the territory → F9(ROLL), else
  F9(STOP).
- BREAK (F12): three emitters with the bounce callback (F7 or F8 by the
  variant); the break sound; particles; a deferred message; → F9(BROKEN).
- BROKEN, 9: nothing.

**Cloud** (F16). The chase point (F17). The player inside (F18) →
ENGULF. Else, when the air timer runs (bit 19): `leave_water`, bit 19
cleared. Nothing more while suspended. The states:

- FADE_IN: alpha up to full (`count_up_to_limit`) → DRIFT.
- DRIFT (F26): driven → F22. Else:
  - speed to the drift speed, `turn_yaw_damped`, F23;
  - on a block: a new heading by `stays_in_territory_after`, up to six
    tries with a drawn heading each;
  - F15 and this cloud is F25's nearest → CHASE.
- CHASE: the target yaw to the chase point; speed to the chase speed;
  F23; the height kept by F20 (floor and volume top); not F15 → DRIFT.
- ENGULF: `enter_water(WaterType(4))` once (bit 19 set; the porter names the value as an associated constant of `WaterType`); the player out → CHASE.
- RECOVER: at its end → DRIFT.
- FADING: nothing (the fade deletes it).

Then F21 every frame.

### 6.3 The message hooks

| Message | Drum (F10) | Cloud (F24) |
|---|---|---|
| `TOUCHED`, `STRUCK` | not driven and not suspended → F9(STOP); not already STOP → `SoundWorld::play_packed_positional_sound` (`func_800C4140`) at the position; reply 1 | – (0) |
| `SHOT` | F9(BREAK) | the burst particles at the anchor; `mark_for_deletion`; bit 19 set → `leave_water`, bit 19 cleared |
| `POSSESSED` (0x01; sender: Bottles' revenge, §0.4 of `minjo.md`) | F9(RISE) | not FADE_IN → `play_animation(CHASE)` |
| `RELEASED` (0x02; sender: Bottles' revenge, §0.4 of `minjo.md`) | F9(RELEASED) | `set_respawn_state(1)` refused → `play_animation(FADING)`, `start_fade_out_and_delete` |
| `AFTER_LOOP` | `spawn_at_point(CLOUD_ID, position, 0)`; `None` panics "oil drum: cloud spawn failed" (the C does not check it; P1-11's answer to Q-5b2-12: the spawn path returns null only for a kind without a getter or a constructor that returns null, and the standard constructor never does; the porter confirms that 0x3FF's descriptor names it; §9's DEVIATIONS row); the cloud raised by the drum's `scaled_model_height` | – (0) |
| `ICE_CHUNKS` | `set_pointer(Some(ReplyRef::IceChunks(…)))` with the data's list; reply its count | the same; reply 2 |
| `ACTIVATED` | `acquire_route`; the special variant: `set_model` (its model, the marker's animation); F9(DORMANT) | – (0) |
| `ATTACH_POINT` (0x97, global, 6-3's name; not in main's catalogue yet: added by the first integrated unit of 5b-2 or 5b-3, D-W5-70) | `set_vector(attach offset)` | `set_vector(its offset)` |

## 7. Idioms

- The emitter callbacks (F7, F8) are `bt_render` particle callbacks
  passed by item, not through a descriptor.
- The drum's target speed lives in the actor's `target_pitch` (an O3
  view), the cloud's heading in its yaw.
- F23's swap is a scoped exchange: the porter restores the yaw after the
  move even when the move panics (no: a panic ends the run; plain code
  in order).

## 8. Names

| Original | Name |
|---|---|
| actor 0x3F0, 0x3FF | **oil drum**, **toxic cloud** |
| `FactoryDrumStateFlags::stick_driven` | `player_driven` |
| the cloud's bit 19 | **air timer running** |
| the variant 0x32 | **special drum** (p: other model and bounce; what it is is not in the code) |

## 9. For the specification and the adapter

- **State:** the blocks; ids 8..0 (the wrap); `target_pitch`; lifecycle
  19, 29; presentation 2, 5; the player's water timer.
- **Cases:** F2 with zero, one and the cap reached; F3 on both sides; the
  block copy above 511 (the wrap); every state of both; the cloud's six
  failed tries; F25 with only placed clouds.
- **Draws:** C4, C17, F26's tries.
- **Assembly:** F17; F23's register arguments.
- **DEVIATIONS row (the unit adds; P1-11 as for Q-5b2-12):** the drum's
  `AFTER_LOOP` panics on a failed cloud spawn where the console writes
  through null (a TLB-miss crash); unreachable while 0x3FF's descriptor
  has the standard constructor, which never returns null
  (`P1-11_CHECKS.md` §1). A guard never hit.

## 10. Considered and rejected

- **One module for drum and cloud:** different kinds with different
  data; the drum only spawns the cloud by id.
- **`u16` for the drum's block copy:** the original keeps nine bits in
  the ids word; the wrap is behaviour (Q-5b2-15).

## 11. Open questions

- **Q-5b2-15. The drum's block copy wraps to nine bits** (ids 8..0):
  `turn_after_step` gets the truncated block. Planned as the original
  (`ActorIds::kind_value`). The author may prefer a full `SteerBlock`
  field if the wrap never matters (the block bits above bit 8).
  **Answered (2026-12-12, P1-13):** reproduced as planned: the block
  copy keeps nine bits in the ids word (the oracle compares the
  original's behaviour); no full `SteerBlock` field.
- **Q-5b2-16. The cloud's chase point** (F17, asm-only) and F23's
  register-passed move word: planned from the mapping's review. The
  porter writes their contracts from the assembly.
  **Answered (2026-12-12, P2-10):** as planned [D]: the porter reads the
  assembly in `oracle_build/us`; the register-passed move word and mask
  become F23's explicit parameters with the caller's values.

- **PC-5b2-2 (plan check 5b-2). Who adds `Message::ATTACH_POINT` (0x97).** Main's catalogue
  lacks it; the erratum of 2026-12-19 names it global; 5b-3's users need it too.
  **Answered (provisional, D-W5-70, 2026-12-22):** the first integrated unit of 5b-2 or 5b-3 adds it
  (numeric order in the catalogue); the others import it. If this unit is the first, it adds the constant.

## 12. Checks

- [x] All 23 functions read in full (F17 through the mapping's review);
      each once in §5.
- [x] Draws C4, C17; no stops.
- [x] F6 (220 lines) cut with F11, F12; F16 (230 lines) with F26 and
      the per-state arms.
- [x] Declarations compile (scratch crate).
- [ ] Not checked: F17, F23 against the assembly; the puff's field types
      (T2, p); the cloud's state names (p).
