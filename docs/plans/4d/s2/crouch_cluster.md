# Plan: the crouch cluster — `actors::player::states::{crouch, egg_fire, flamethrower, kazooie::{crouch, egg_fire, flamethrower}}` (S2 unit 1; from `bs/crouch.c`, `bs/kaz/crouch.c`, `bs/beggass.c`, `bs/begghead.c`, `bs/kaz/eggass.c`, `bs/kaz/egghead.c`, `bs/bkflamethrower.c`, `bs/kaz/flamethrower.c`, decomp dd255b2)

> **PROGRESS NOTE (group 4d S2; a resumed run starts here)**
>
> - **State (2026-11-17, end of scope):** all six units written, their
>   declarations compile (`workers/p4d/s2`, `cargo check`, no warning):
>   U1 (this file), U2 `talon_trot.md`, U3 `trot_shoes_wonderwing.md`,
>   U4 `attacks.md`, U5 `flight_and_carry.md`, U6 `scenes.md`. The 4d
>   leaves L1 to L9 are all written (coordinator, resumed run); U3 to U6
>   plan against them, and §11's leaf demands are re-checked against them
>   (`map_light_state` is 4b-1's, not L7's; L5's name of the smoke puff
>   is `spawn_smoke_puff`). Questions Q-4dS2-1 to Q-4dS2-13.
> - **Cut (fixed, §6 below):** U1 `crouch_cluster.md` (this file: 8 TU
>   parts, 49 functions, 1,161 lines); U2 `talon_trot.md` (the trot's
>   helpers and its seven movement states: 51 functions, about 985
>   lines); U3 `trot_shoes_wonderwing.md` (the trot's seven other states
>   and `bs/bwhirl.c`: 70 functions, about 1,134 lines); U4 `attacks.md`
>   (`bs/bbarge.c`, `bs/bbuster.c`, `bs/bbilldrill.c`,
>   `bs/breegullbash.c`, `bs/claw.c`, `bs/bpeck.c`: 41 functions, 1,171
>   lines); U5 `flight_and_carry.md` (`bs/bflap.c`, `bs/bflip.c`,
>   `bs/hock.c`, `bs/carry.c`, `bs/throw.c`: 54 functions, 1,110 lines);
>   U6 `scenes.md` (`bs/ride.c`, `bs/talk.c`, `bs/silowait.c`, `bs/jig.c`,
>   `bs/timeout.c`, `bs/splitup.c`: 75 functions, 1,082 lines). 340
>   functions, each in exactly one §5 row of one unit.
> - **C read in full (all 340 functions, `cf.py` compact bodies):** all
>   27 TU parts of the group; callers outside the group (`g4d.py who`,
>   grep of `_bs…_entrypoint` in the decomp: `core2/1E76360.c` the state
>   table, `core2/1E78BF0.c` the jiggy dance cancel, ten `ch/` descriptor
>   tables naming `_bsbtrot_entrypoint_8` and `_10`, U2 §11); the callee
>   bodies needed for names (`func_800D0018`, `func_800A32F8`,
>   `func_8009EA64`, `func_800C8A98`, `subaddiefind_entrypoint_2`, the
>   Actor's first word).
> - **§3 documents read as §3 names them:** the four briefs; planner
>   brief §1 to §13; 4d interface plan §1 to §12 (§4.1, §5.2.1, §5.2.4,
>   §5.3, §5.4, §6 re-read for this cut); `QUESTIONS_W4_W5.md` (all
>   answers to Q-4d-1 to Q-4d-12); `STAGE_F_RECORD.md` §0 to §4, §8 to
>   §11; PORTING_GUIDE §3, §6.1 to §6.8, §7, §8; ARCHITECTURE §4.2, §4.10,
>   §4.13, D-1 to D-27; RULES (the ids cited); VERIFICATION §3, §4;
>   REVIEW_CRITERIA §4, §5; WAVE4_PLAN §2; the mapping entries
>   (`overlays.toml`) of all 27 TU parts; 4c-3 `machine.md`, `drone.md`,
>   `helpers.md`, `timers.md`, `form_data.md`, `control.md`,
>   `answers.md`, `interrupt.md` (§5 rows); the §5 rows of every other
>   4c group plan that names an S2 callee (`f4c_s2.txt` in the scratch
>   crate's `work/`: 176 rows), 4c-6 `shoes.md` C24 to C33 and Q-4c6-11,
>   4b-3 `player_control.md`, 4b-4 `effects.md`, `progress.md` (the rows
>   of S2's callees), 4a-3 `search_links.md` C1 to C25 and §5 F3, F6; for
>   U3 to U6 the written leaf plans where S2 calls them (L1 `modes.md`,
>   L3's dialog rows, L5 `lights.md`, `fire.md`, `water_presets.md`),
>   4b-1 `scene_map.md` C26 and `transit.md` C9, 4c-1 `party_members.md`,
>   `party_roster.md`, `duo.md` and its declarations, 4c-5 `model.md`
>   F2, `face.md` F8, 4c-6 `first_person.md` F13, F17, `abilities.md`
>   F18, and the state table's rows of the fifteen U6 getters.
> - **Next:** nothing in scope; the final report to the coordinator.
> - **Answers applied (2026-11-18):** Q-4dS2-1 (P1-02, against the
>   planner: byte views through 4c-3's `StateScratch::byte` / `set_byte`;
>   U4 T1, U5, the crate's `byte_view!`), -2 (P2-146), -3 (P2-172), -4
>   (P1-07: `slip_requested`), -5 (P3-06), -6 (P2-168), -7 (P1-04), -8
>   (P2-99), -9 (P2-147), -10 (P2-119), -11 (P1-09), -12 (P1-05), -13
>   (P2-11); Q-4d-7's evidence (§3: no family memory). Open: none.
> - **Round 2 (2026-11-18):** part A's request (P2-11): `set_thrown`'s bit
>   22 in `flight_and_carry.md` C17, §11; the crate's interface copies
>   (`src/iface`) brought to the interface's new forms (`rumble(player,
>   RumbleRequest)`, the renames of part C's round 2). Open: none.

Group questions (Q-4dS2-n) and the group's demands are in this file's
§11; the other units point here.

## 1. Summary

The crouch and what the pair and Kazooie do out of it: the pair's crouch
(`bs/crouch.c`: slide to a stop, fidget, turn in place, and the crouch's
move table that every crouching state asks), Kazooie's crouch (a copy
with her own animations, session and move table), the four egg states
(the pair and Kazooie, each from the rear and from the beak), and the two
flamethrower states (the dragon pair and Kazooie). The near copies are
planned as §6.1 and Q-4d-6 fix: the four egg states are **one
parameterised module** with a second parameter for the rider; the crouch
pair and the flamethrower pair stay **separate modules over shared
helpers** (Q-4d-6's default, the group planner's decision after the full
read). No family memory (no `StateMemory` variant; the states keep their
words in the scratch). Answers 4c-6's Q-4c6-11 (`flame_ray`) and provides
`crouch_next_state` (4d F1).

## 2. Contract (ids C)

Common to every row: the hooks take `(world, player)`; one `set_state` at
the end of each update (the original's single `bs_setState`, `NONE` for
"stay"); no stop point (no float to integer conversion in the eight TUs);
no random draw; the argument is a player slot of the roster (4c), a state
id where a row says so.

| Id | Original(s) (callers) | Reads / writes | Calls | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `bscrouch_entrypoint_0`, `bskazcrouch_entrypoint_1` (state table rows 0x07, 0xDD) | r previous state, velocity; w animation controller, yaw block, turn block, physics, per-state timers 0 and 1, scratch word 0, float 0 | Kazooie: `PlayerStatesWorld::enter_kazooie_state` **first**; `set_update_mode`, `Yaw::set_update_mode`, `set_bounded_speed`, `TurnControl::set_mode`, `set_threshold`, `set_physics_mode`, `play_slide_loop` above 140 | none | the late start for the previous states 9, 0x0A, 0x1A (pair) and 0x67, 0x68 (Kazooie); the horizontal speed is `sqrtf` of x² + z² of the velocity | none | – | – | – |
| C2 | `bscrouch_entrypoint_1`, `bskazcrouch_entrypoint_2` (rows 0x07, 0xDD) | r timers 0, 1, 2, yaw, ideal yaw, stick distance, the controller; w target speed, yaw ideal, scratch word 0, timer 2, the controller | `count_down` ×2, `remap_clamped`, `puff_cycle` above 220, `play_slide_loop` above 160, C3; then `request_drone(Slide)` (pair: when `slip_requested`, Kazooie: when `sliding_on_steep`), pair only: `is_falling_far` → FALL (0x2F); the rider's move table (C4 or C5); the idle state (pair 1, Kazooie 0xBB) is dropped while timer 1 runs; in water SWIM (0x2D) or Kazooie's 0x15D | none | the phase word: 0 slide, 1 idle, 2 fidget, 3 turn end, 4 turning; other values: no arm (as the `switch`) | none | – | – | – |
| C3 | `func_80800000`, `_34`, `_68`, `_B4`, `_FC` of both TUs (C2) | w animation, scratch word 0, timer 2 | `play_loop_smooth`, `play_once_smooth`, `play_once_smooth_from`, `remap_clamped` (turn rate 0..180 to duration 0.5..0.2), `step_at_frame` ×2 | none | the animation ids and the fidget's duration differ by rider (code literals) | none | turn rate ≥ 0 | – | `_FC`'s result: none ([D] `int` without `return`, no caller reads it) |
| C4 | `bscrouch_entrypoint_4` (C2, 4d F1 `crouch_next_state`: S2's egg states, S1) and `func_808006A4` | r buttons, abilities, `pair_apart`, intents, eggs, `backpack_busy`, the pack's passenger | Z released: 1; then B: `attack_state(in_air: false)`, A: `jump_state` — returned. Banjo alone: C-buttons with abilities 0x21, 0x2A, 0x23, 0x27 → 0x16A, 0x163, 0x171, and 0x122 or the passenger's answer (`pick_passenger`: 1 → 0x129, 2 → 0x128 and the yaw ideal towards it); A → 0x6C. Together: wonderwing through `spend_item` (failure -1, success 0x1A, item 0x47, 1), trot 0x14, rear egg 0x0A and beak egg 9 (each with `can_fire_egg`), flap flip 0x12, beak barge 0x13: **the last that applies wins** | none | `next` returned unchanged when nothing applies | none | `next`: any state id (callers pass 0 or the state they decided) | – | – |
| C5 | `bskazcrouch_entrypoint_0` (C2, Kazooie's egg states) | r buttons, ability 0x28, intents, eggs | Z released: 0xBB, A: `kazooie_jump_state`; else B with ability 0x28 → 0xC5, A → `kazooie_jump_state`, rear egg 0x68, beak egg 0x67 (each with `can_fire_egg`); last wins | none | as C4 | none | as C4 | – | – |
| C6 | `bscrouch_entrypoint_2` (empty), `bskazcrouch_entrypoint_3`; getters `bscrouch_entrypoint_3`, `bskazcrouch_entrypoint_4` | – | Kazooie's exit: `leave_kazooie_state` | none | the tables' interrupt entries: pair `func_8009AB78`, Kazooie `func_80099B94` | none | script 0..3 | `Call::address_of` per arm (overlay symbols) | – |
| C7 | the four egg enters (`bsbeggass_entrypoint_0`, `bsbegghead_entrypoint_0`, `bskazeggass_entrypoint_0`, `bskazegghead_entrypoint_0`; rows 0x0A, 0x09, 0x68, 0x67) | w animation, modes, yaw speed, target speed, face, scratch words 0 (queued), 1 (played) := 1, word 2 := the selected egg kind; input intent disabled | Kazooie first `enter_kazooie_state`; `play_once`, `set_modes`, `set_bounded_speed`, `set_target_speed(0)`, rear: `set_beak_pose(1)`, beak: `set_expression(1)`; `EggSelection::selected`; `set_enabled(intent, false)` (rear `PoopEgg`, beak `ShootEgg`) | none | duration 1.0 (pair) or 0.75 (Kazooie) | none | – | – | – |
| C8 | the four egg updates (`…_entrypoint_1`) | r eggs, intents, the controller, scratch words 0 to 2; w words 0, 1, the controller | `egg_supply`; intent and `can_fire_egg` → queued := `min(queued + 1, burst(kind))`; with eggs: rear: at one mark `play_laying_sound` then `lay_egg(kind, height, distance)` and `use_ability(0x43)`; beak: three marks `play_launch_sound`, `play_kind_sound(kind)`, then `shoot_egg` and `use_ability(0x43)`; at the repeat mark while played < queued: restart from the repeat start (Kazooie's rear: the duration first), played += 1. Then far fall → FALL (pair 0x2F, Kazooie 0xDF); Z held: stopped → crouch (7 or 0xDD), past the threshold (rear 0.6, beak 0.65) → the move table (C4 or C5); Z not held: stopped → idle (1 or 0xBB) | none | marks, offsets and thresholds per variant are code literals | `queued + 1`: none (bounded by `burst`, a byte) | – | – | – |
| C9 | the four egg exits (`…_entrypoint_2`), getters (`…_entrypoint_3`) | w intent enabled, gravity default, face | `set_enabled(intent, true)`, `reset_gravity`, face 0; Kazooie last `leave_kazooie_state` | none | interrupt entry: pair `func_8009AB78`, Kazooie `func_80099B94` | none | script | `Call::address_of` | – |
| C10 | `bsbkflamethrower_entrypoint_0`, `bskazflamethrower_entrypoint_0` (4c-6 `update_flamethrower` through the ray source: `flame_ray`) | r pitch, yaw, position | `set_direction` (the negated pitch, the yaw, length 1), `set_length_into` (pair 40, Kazooie 17), `add_assign`, y + (pair 94, Kazooie 57) | none | – | none | – | the two out-vectors returned (O6) | – |
| C11 | `func_80800094_bsbkflamethrower`, `func_80800094_bskazflamethrower` (C12, C13) | w scratch word 0 := phase; animation; timers 0 (pair), 1, 2 | 1: `play_once_smooth`, `set_modes`, `set_bounded_speed(300, 1.6)`, `set_target_speed(0)`; pair also `set_expression(1)`, `play_squawk`, timer 0 := 0.24 if `ability_learned(0x32)` else 0; `start_flamethrower(source)`. 2: subrange, playback 4, timer 2 := 0.14, `fire_flamethrower`. 3: `end_flamethrower`, timer 1 := 0.05. 4: playback 1, `set_end(1)`. 0: `stop_flamethrower`; pair also `set_expression(0)` | none | phases 0..4 | none | phase: the five literals | – | – |
| C12 | `bsbkflamethrower_entrypoint_3`, `bskazflamethrower_entrypoint_3` (rows 0x18A, 0x18B) | r timers, buttons, the animation, word 0 | pair first: timer 0 not 0.0 and B pressed → BREEGULL_BASH (0x189), then `count_down(0)`; phase 1: voice at 0.2, phase 2 at 0.375 (Kazooie) or 0.4 (pair); 2: `count_down(2)`, timer 2 zero and B released → 3; 3: `count_down(1)` true → 4; 4: stopped → idle (1 or 0xBB), timer past 0.7 → `stand_next_state` / `kazooie_stand_next_state`; then `update_flamethrower` | none | – | none | – | – | – |
| C13 | enters `…_entrypoint_2` (word 0 := 0, then C11(1)), exits `…_entrypoint_1` (C11(0)), getters `…_entrypoint_4` | – | C11 | none | interrupt entry `func_80099B94` (both) | none | – | – | – |

Bugs and quirks: the pair crouch's `_FC` passes its two frames as integer
bit patterns to `step_at_frame` (K&R): the values are the floats 0.41
and 0.91, the same as Kazooie's (verified by the bits; duplicates).
`bskazcrouch_entrypoint_1` reads the velocity through three separate
locals laid out as one vector: x and z as the pair's (the porter confirms
the stack order from the assembly). `func_80800094_bsbkflamethrower`
calls `baanim_getAnimCtrlPtr` without the player (K&R; the register
holds it): passed explicitly (category D).

Exceptions: O6: C10 returns the origin and the direction. O7: the
flamethrower's set-up keeps the original's order (the chain timer before
`start_flamethrower`). O8, O9: none (no stop point).

## 3. State (ids T)

| Original | Class | Becomes |
|---|---|---|
| +0x15C word 0 | scratch (crouch phase; egg: queued; flame: phase) | views `crouch_phase`, `eggs_queued`, `flame_phase` (+ `_mut`) over `StateScratch::words[0]` [O3] |
| +0x160 word 1 | scratch (egg: played) | `eggs_played(_mut)` |
| +0x164 word 2 | scratch (egg: the kind, as `selected` gives it) | `egg_kind(_mut)` (raw `u32`; `EggKind` built at the call) |
| +0x16C float 0 | scratch (crouch: speed at entry) | `crouch_entry_speed(_mut)` over `floats[0]` |
| per-state timers 0, 1, 2 | 4c-3 `StateTimers` | as they are |

No `StateMemory` variant; no reader of another family's memory (Q-4d-7's
condition: none in S2's 340 functions).

## 4. Types (ids T)

As compiled in `workers/p4d/s2/src/crouch_cluster.rs`:

- **T1 `Rider { Pair, Kazooie }`** [fixed]: who performs a state of the
  cluster (Banjo with Kazooie on the back, or Kazooie alone). The
  parameter of every shared helper of this unit; `Rider::ray_source()`
  gives 4c-6's `FlameRaySource`.
- **T2 `EggEnd { Rear, Beak }`** [fixed]: §6.1's direction.
- **T3 `EggFire { rider: Rider, end: EggEnd }`** [fixed] with the four
  constants `PAIR_REAR`, `PAIR_BEAK`, `KAZOOIE_REAR`, `KAZOOIE_BEAK` and
  methods for the values the four TUs differ in (animation, duration,
  intent, the face call, the marks, the offsets, the repeat start, the
  states it goes to, the threshold). The values are the code's literals
  in the port's `match` arms (none here).
- **T4 `CrouchPhase { Slide, Idle, Fidget, TurnEnd, Turning }`**
  [preferred]: `from_word(i32) -> Option<CrouchPhase>`; `None` takes no
  arm (the `switch` without default). The word stays raw [O3].
- **T5 `FlamePhase { Stop, WindUp, Hold, Release, WindDown }`**
  [preferred]: the same form (`from_word`, `word`).

## 5. Functions (ids F)

| Id | Original(s) | Rust item | Kind | Contract | |
|---|---|---|---|---|---|
| F1 | `func_80800000_bscrouch`, `func_80800000_bskazcrouch` | `fn start_crouch_turn<W>(world, player, rider: Rider)` | merged: copies that differ (the animation); both aliases | C3 | fixed |
| F2 | `func_80800034_bscrouch`, `func_80800034_bskazcrouch` | `fn start_crouch_fidget<W>(…, rider)` | merged: copies that differ (animation, duration) | C3 | fixed |
| F3 | `func_80800068_bscrouch`, `func_80800068_bskazcrouch` | `fn resume_crouch_idle<W>(…, rider)` | merged: copies that differ (animation) | C3 | fixed |
| F4 | `func_808000B4_bscrouch`, `func_808000B4_bskazcrouch` | `fn set_turn_animation_speed<W>(world, player, turn_rate: f32)` (the original's controller argument is always the player's own: read from the animation block) | merged: duplicates | C3 | fixed |
| F5 | `func_808000FC_bscrouch`, `func_808000FC_bskazcrouch` | `fn crouch_steps<W>(world, player)` | merged: duplicates [D: `int` without `return`; the unused second parameter dropped] | C3 | fixed |
| F6 | `bscrouch_entrypoint_0`, `bskazcrouch_entrypoint_1` | `crouch_enter`, `kazooie::crouch::kazooie_crouch_enter` over `fn enter_crouch<W>(…, rider)` | ported: two entries over one helper (copies that differ: the session call, the animation, the late states and start) | C1 | fixed |
| F7 | `bscrouch_entrypoint_1`, `bskazcrouch_entrypoint_2` | `crouch_update`, `kazooie_crouch_update` over `fn update_crouch<W>(…, rider)` | ported: two entries over one helper (copies that differ: §2 C2) | C2 | fixed |
| F8 | `bscrouch_entrypoint_2` | `crouch_exit` (empty; the table names it) | ported | C6 | fixed |
| F9 | `bskazcrouch_entrypoint_3` | `kazooie_crouch_exit` | ported | C6 | fixed |
| F10 | `bscrouch_entrypoint_3`, `bskazcrouch_entrypoint_4` | `crouch_hook`, `kazooie_crouch_hook` | ported (getters) | C6 | fixed |
| F11 | `bscrouch_entrypoint_4` | `crouch_next_state<W>(world, player, next: PlayerStateId) -> PlayerStateId` (the World's `PlayerStatesWorld::crouch_next_state` forwards) | ported | C4 | fixed |
| F12 | `func_808006A4_bscrouch` | `fn pick_pack_passenger<W>(world, player) -> i32` | ported | C4 | fixed |
| F13 | `bskazcrouch_entrypoint_0` | `kazooie_crouch_next_state<W>(world, player, next) -> PlayerStateId` | ported (S2's callers call it directly) | C5 | fixed |
| F14 | `bsbeggass_entrypoint_0`, `bsbegghead_entrypoint_0`, `bskazeggass_entrypoint_0`, `bskazegghead_entrypoint_0` | `egg_ass_enter`, `egg_head_enter`, `kazooie_egg_ass_enter`, `kazooie_egg_head_enter` over `fn enter_egg_fire<W>(…, fire: EggFire)` | ported: four entries over one helper (copies that differ: T3) | C7 | fixed |
| F15 | the four `…_entrypoint_1` | `egg_ass_update`, … over `fn update_egg_fire<W>(…, fire)` | ported: four entries over one helper | C8 | fixed |
| F16 | the four `…_entrypoint_2` | `egg_ass_exit`, … over `fn exit_egg_fire<W>(…, fire)` | ported: four entries over one helper | C9 | fixed |
| F17 | the four `…_entrypoint_3` | `egg_ass_hook`, `egg_head_hook`, `kazooie_egg_ass_hook`, `kazooie_egg_head_hook` | ported (getters) | C9 | fixed |
| F18 | `bsbkflamethrower_entrypoint_0`, `bskazflamethrower_entrypoint_0` | `flame_ray_of<W>(world, player, source: FlameRaySource) -> (Vec3, Vec3)` (the World's `PlayerStatesWorld::flame_ray` forwards) | merged: copies that differ (the two offsets), one arm per source, both aliases | C10 | fixed |
| F19 | `func_80800094_bsbkflamethrower`, `func_80800094_bskazflamethrower` | `fn set_flame_phase<W>(…, rider, phase: FlamePhase)` | merged: copies that differ (pair's face, squawk and chain timer; animation; subrange) | C11 | fixed |
| F20 | `bsbkflamethrower_entrypoint_1`, `bskazflamethrower_entrypoint_1` | `flamethrower_exit`, `kazooie_flamethrower_exit` | ported (thin over F19) | C13 | fixed |
| F21 | `bsbkflamethrower_entrypoint_2`, `bskazflamethrower_entrypoint_2` | `flamethrower_enter`, `kazooie_flamethrower_enter` | ported (thin over F19) | C13 | fixed |
| F22 | `bsbkflamethrower_entrypoint_3`, `bskazflamethrower_entrypoint_3` | `flamethrower_update`, `kazooie_flamethrower_update` over `fn update_flame_state<W>(…, rider)` | ported: two entries over one helper (copies that differ: the chain, the states after) | C12 | fixed |
| F23 | `bsbkflamethrower_entrypoint_4`, `bskazflamethrower_entrypoint_4` | `flamethrower_hook`, `kazooie_flamethrower_hook` | ported (getters) | C13 | fixed |

49 functions: 39 ported (each its own entry or getter, F6 to F17, F20
to F23), 10 merged into 5 helpers (F1 to F5) and 4 merged into 2 (F18,
F19); none split, deferred or dropped. Planned helpers without an
original: `enter_crouch`, `update_crouch`, `enter_egg_fire`,
`update_egg_fire`, `exit_egg_fire`, `update_flame_state`. No caller in
the game: none.

Thin hooks for 4c's default answers: `crouch_interrupt`
(`answer_interrupt_carrying`, the table's `func_8009AB78`), and one per
other getter (`answer_interrupt`, `func_80099B94`); egg pair:
`func_8009AB78`, Kazooie and both flamethrowers: `func_80099B94`.

World: one bound bundle per module (`CrouchBounds`, `EggFireBounds`,
`FlamethrowerBounds`, and Kazooie's three): `PlayersState` +
`StateMachineWorld` + `PlayerInputWorld` + `PlayerStatesWorld` (the
Kazooie session, `stand_next_state`, `kazooie_jump_state`,
`kazooie_stand_next_state`) + 4c's movement, appearance, effects and
abilities services named in §2, + `ProgressWorld` (`use_ability`,
`ability_learned`).

## 6. The cut

Six files: `states/crouch.rs` (the pair's crouch, F1 to F8, F10 to F12,
and the shared helpers as `pub(super)`), `states/kazooie/crouch.rs` (F9,
F13 and Kazooie's entries and getter), `states/egg_fire.rs` (the pair's
eight functions and the three shared helpers; replaces the mapping's
`states::egg_ass` and `states::egg_head`, N2), `states/kazooie/egg_fire.rs`
(Kazooie's eight, calling `super::super::egg_fire`'s helpers),
`states/flamethrower.rs` (pair, F18, F19, F22's helper),
`states/kazooie/flamethrower.rs`. The longest function is `update_crouch`
(about 90 lines of C): the phase `match` (five arms) is one function,
the decision tail a second private one (`crouch_decision_tail`), so that
none passes 80 lines; `crouch_next_state`'s two branches (Banjo alone,
together) are two private functions (60 lines of C).

## 7. Idioms

- The decision chains: `let mut next = …;` then one `if` per test in
  the original's order; "the last that applies wins" is the order of the
  assignments, never an `else if` the original lacks. Banjo alone's
  C-button chain **is** an `else if` chain in the C (first wins): kept.
- `spend_item(world, &mut next.0, -1, 0x1A, 0x47, 1)`: 4c-6's
  out-parameter on a state word, as its plan fixes (R-up form).
- The egg queue: `min(queued + 1, burst)` on `i32` (`bt_core`'s
  `min_i32`); the burst is the byte 4c-6's `EggLists::burst` gives.
- The scratch views are the pattern's (§4.1); every word read through
  its view, never `scratch.words[i]` in a hook.

## 8. Names (ids N)

| Original | Name | |
|---|---|---|
| N1 `bs/crouch`, `bs/kaz/crouch` | `states::crouch`, `states::kazooie::crouch` | fixed (mapping) |
| N2 `bs/beggass`, `bs/begghead` | **one module `states::egg_fire`** (the mapping's `states::egg_ass` and `states::egg_head` are merged by §6.1; the porter updates the two mapping entries' `module`) | preferred |
| N3 `bs/kaz/eggass`, `bs/kaz/egghead` | `states::kazooie::egg_fire` (the mapping's) | fixed |
| N4 hooks | `<state>_<script>` with the states' words of the mapping (`egg_ass_update`, `kazooie_flamethrower_enter`) | fixed (§4.1) |
| N5 the decision | `crouch_next_state` (4d F1's), `kazooie_crouch_next_state` | fixed |
| N6 the states' constants (4c-3 declares; the group proposes, interface §7) | table below | preferred |

**The group's 60 states** (4c-3's constants; existing names kept, (P)
names of 4c-3 replaced where this group's read says what they are):

| Id | Name | Unit | Id | Name | Unit |
|---|---|---|---|---|---|
| 0x06 | `CLAW_SWIPE` (4c-3) | U4 | 0x5B | `THROW` | U5 |
| 0x07 | `CROUCH` | U1 | 0x67 | `KAZOOIE_EGG_HEAD` | U1 |
| 0x08 | `TALON_TROT_JUMP` | U2 | 0x68 | `KAZOOIE_EGG_ASS` | U1 |
| 0x09 | `EGG_HEAD` | U1 | 0x69 | `SPLIT_UP_RECOIL_FORWARD` | U6 |
| 0x0A | `EGG_ASS` | U1 | 0x6A | `SPLIT_UP_RECOIL_BACK` | U6 |
| 0x0D | `TIMEOUT_WAIT` | U6 | 0x71 | `TALON_TROT_FALL` | U2 |
| 0x0F | `BEAK_BUSTER` | U4 | 0x79 | `TALON_TROT_REST` | U3 |
| 0x10 | `FEATHERY_FLAP` | U5 | 0x7B | `TALON_TROT_KNOCKED` | U3 |
| 0x11 | `RAT_A_TAT_RAP` | U4 | 0x7C | `RIDE` (4c-3's `RIDE_CHUFFY` (P) renamed: the generic ride whose animation follows the vehicle's speed) | U6 |
| 0x12 | `FLAP_FLIP` (4c-3) | U5 | 0x95 | `CLAW_CLAMBER_JUMP` | U3 |
| 0x13 | `BEAK_BARGE` (4c-3) | U4 | 0x9A | `TALON_TROT_DRONE` | U3 |
| 0x14 | `TALON_TROT` (4c-3) | U2 | 0x9C | `SPRINGY_STEP_JUMP` | U3 |
| 0x15 | `TALON_TROT_IDLE` | U2 | 0x9F | `CARRY_WALK` | U5 |
| 0x16 | `TALON_TROT_WALK` | U2 | 0xA0 | `CARRY_REST` | U5 |
| 0x17 | `TALON_TROT_END` | U2 | 0xA4 | `WONDERWING_DRONE` | U3 |
| 0x1A | `WONDERWING_START` | U3 | 0xA5 | `WONDERWING_REST` | U3 |
| 0x1B | `WONDERWING_IDLE` | U3 | 0xB6 | `BILL_DRILL` | U4 |
| 0x1C | `WONDERWING_WALK` | U3 | 0xB7 | `RIDE_HAND_CART` (4c-3's `RIDE` renamed) | U6 |
| 0x1D | `WONDERWING_JUMP` | U3 | 0xB8 | `SPLIT_UP_HANDOVER` | U6 |
| 0x1E | `WONDERWING_END` | U3 | 0xB9 | `SPLIT_UP_BANJO` | U6 |
| 0x21 | `SHOCK_JUMP_CHARGE` | U5 | 0xBA | `SPLIT_UP_KAZOOIE` | U6 |
| 0x22 | `SHOCK_JUMP` | U5 | 0xDD | `KAZOOIE_CROUCH` | U1 |
| 0x34 | `JIGGY_DANCE` (4c-3) | U6 | 0x12A | `RIDE_SCRIPTED` (4c-3's `RIDE_THIRD` (P) renamed: the animation chosen by interrupts) | U6 |
| 0x3A | `CARRY_IDLE` | U5 | 0x12B | `RIDE_FLYING_SAUCER` (4c-3's `RIDE_FOURTH` (P) renamed) | U6 |
| 0x3B | `CARRY_RUN` | U5 | 0x17B | `CLAW_CLAMBER_IDLE` | U3 |
| 0x3C | `TALK` (4c-3) | U6 | 0x17C | `CLAW_CLAMBER_WALK` | U3 |
| 0x40 | `CARRY_DRONE` | U5 | 0x189 | `BREEGULL_BASH` | U4 |
| 0x42 | `SILO_WAIT` (4c-3) | U6 | 0x18A | `FLAMETHROWER` (4c-3) | U1 |
| 0x44 | `JIGGY_DANCE_HELD` (4c-3 (P), kept: the dance with the jigsaw actor) | U6 | 0x18B | `KAZOOIE_FLAMETHROWER` | U1 |
| 0x45 | `TALON_TROT_SLIDE` | U2 | 0x53 | `TIMEOUT` (4c-3) | U6 |

## 9. For the specification and the adapter

- Stubs (one each): the Kazooie session (`enter_kazooie_state`,
  `leave_kazooie_state`), `kazooie_jump_state`, `stand_next_state`,
  `kazooie_stand_next_state`, `request_drone`, `attack_state`,
  `jump_state`, `spend_item` (I16 out-parameter: the state word in and
  out), `pick_passenger` (its two vectors), the 4c-6 egg and flame
  functions (`lay_egg`, `shoot_egg`, the three sounds,
  `start_flamethrower` with the source, `fire_`, `end_`, `stop_`,
  `update_flamethrower`), `use_ability`, `ability_learned`,
  `can_fire_egg`, `egg_supply`, `burst`, `selected`.
- Threshold bands (VERIFICATION §4): the animation marks of each egg
  variant (±1 ulp around each `is_at`), the crouch-table thresholds 0.6
  and 0.65, the flame's 0.7; speeds 140, 160, 220 (±1 ulp); turn rate 0
  and the smallest positive; timer 1 zero / non-zero; queued = burst,
  burst − 1.
- Special values: `next` 0 and 1 into C4 and C5; each button alone and
  the C-buttons together (C4's `else if` order); abilities learned / not;
  `backpack_busy`; the passenger's answers 0, 1, 2 and 3 (none).
- Getters: `Call::address_of` of the overlay symbols (`check`,
  `run_candidate_with`); the four egg getters and the two flame getters
  name their own TU's symbols.
- `flame_ray`: the two arms against the two originals called directly
  (their out-vectors are the oracle's two outputs).

## 10. Considered and rejected

- **One module for the crouch pair (Q-4d-6 (b)):** the decisions and the
  enters' session calls differ; three of eleven functions would need a
  rider test inside. Separate modules over five merged helpers and two
  shared bodies.
- **Four egg modules with copied bodies:** §6.1 fixes the merge.
- **The ray source as a function pointer (Q-4c6-11 (b)):** 4c-6's
  recommendation (a) holds; S2 adds nothing to `Flamethrower`.
- **`CrouchPhase` stored as an enum in the scratch:** O3 keeps the words
  raw; the enum is read through `from_word`.

## 11. Open questions (the group's)

- **Q-4dS2-1. Byte views of the scratch** (against §4.1's fixed form
  `fn <state>_<word>_mut(scratch) -> &mut T`). The beak buster, the bill
  drill and the shock jump keep bytes inside the scratch words
  (big-endian: byte 0 is the word's high byte); a `&mut u8` into a
  `u32` needs `unsafe`. Options: (a) a getter and a setter
  (`<state>_<byte>(scratch) -> u8`, `set_<state>_<byte>(scratch, u8)`) by
  shift and mask, in the family's module; (b) 4c-3 adds
  `StateScratch::byte(index)`, `set_byte(index, value)`; (c) the bytes as
  whole words. Recommendation (a): no change to 4c-3, the byte order is
  written once per view. Assumed (a) (U4, U5).
  **Answered (2026-11-18, P1-02):** (b), against the planner; 4c-3 adds
  `StateScratch::byte(index)` and `set_byte(index, value)` with the
  original's byte order written once there, and S2's views (U4 T1, U5's
  shock source) name the bytes through them; (a) moves to U4 §10.
- **Q-4dS2-2. Handles in the scratch** (a light in the bill drill's and
  the wonderwing's word, the ridden vehicle's marker, a sound source in
  the shock jump's byte). Options: (a) the views hand out `Option<LightId>`
  (the light list's ids are 1-based: 0 is none, the word holds the id as
  it is), `Option<MarkerId>` (the word holds the marker's number plus 1, 0
  none; the adapter maps the original's marker pointer to it) and
  `SourceId` (the byte as it is); (b) raw words at the call sites.
  Recommendation (a). Assumed (a).
  **Answered (2026-11-18, P2-146):** (a), typed views (`Option<LightId>`,
  `Option<MarkerId>`, `SourceId`); the adapter maps the words.
- **Q-4dS2-3. The egg states' module** (N2): `states::egg_fire` for the
  pair's two (merging two mapping modules). Options: (a) `egg_fire`; (b)
  keep `egg_ass` as the home and `egg_head` as thin entries. Recommendation
  (a). Assumed (a).
  **Answered (2026-11-18, P2-172):** (a), `states::egg_fire`, merging the
  two mapping modules (the mapping is edited when the unit is ported).
- **Q-4dS2-4. 4c-2's name `Player::first_person_requested`**
  (`func_8008E148`: state timer 5 running or slip 1.0): S2's three
  callers (the crouch, the wonderwing twice) take a **slide** drone
  request on it. A demand on 4c-2 to rename it (`slip_requested`
  proposed). Not blocking; S2 uses 4c-2's name until it changes.
  **Answered (2026-11-18, P1-07):** 4c-2 renames it `slip_requested`; S2
  calls it by that name (C2, U3's C21, C22).
- **Q-4dS2-5. Q-4c6-11 answered:** (a) accepted. `flame_ray`'s arms are
  `bsbkflamethrower_entrypoint_0` and `bskazflamethrower_entrypoint_0`
  (the functions whose address the phase setter hands to
  `start_flamethrower`), not `func_80800094_*` as 4c-6's §5 note says:
  those are the phase setters (F19). 4c-6 corrects its note.
  **Settled (2026-11-18, P3-06):** (a); S2 ports the two arms through
  `PlayerStatesWorld::flame_ray`, and 4c-6 corrects its §5 note.

**Demands of the group** (R-up; each also in the unit that needs it):

- **On the 4d interface (F1 `PlayerStatesWorld`), added by S2:**
  `flame_ray(&mut self, player, source: FlameRaySource) -> (Vec3, Vec3)`
  (U1 F18; 4c-6's Q-4c6-11), `jiggy_dance_cancel(&mut self, player)`
  (U6, 4c-3's demand: `bsjig_entrypoint_4`), `crouch_next_state` (exists).
- **On 4c-3:** the state constants of §8 N6 (names; the four renames of
  (P) names).
- **On 4c-2:** Q-4dS2-4.
- **On 4c-6:** Q-4dS2-5 (the note's correction only).
- **On S1:** none new (`drone_*`, `enter_rest`, `update_rest`,
  `leave_rest`, `enter_rest_pose`, `state_after_rest`, `stand_next_state`,
  `apply_walk_speed` as §5.2.1 declares them).
- **On S4:** none new (`enter_kazooie_state`, `leave_kazooie_state`,
  `kazooie_jump_state`, `kazooie_stand_next_state`).
- **On L1, L3, L5 (callees of 4b roots named by 4b group plans):**
  `set_state_camera`, `force_camera`, `clear_forced_camera`,
  `player_pane`, `dynamic_camera_of` (4b-3), `set_death_camera_height`
  (L1, §5.2.1), `show_first_time_text` (L3), `fade_out_light`,
  `spawn_smoke_puff` (L5 F14; 4c-5 calls it `smoke_emitter`), `map_light_state` (4b-1), `spawn_player_sparkle`
  (4b-4): as named; nothing new.
- **On wave 5 (up-calls declared by S2 in the core, interface §5.2.4):**
  `MinigameWorld::hand_cart_pump_time(vehicle: MarkerId) -> f32`
  (`chhandcart_entrypoint_1`), `MinigameWorld::steer_flying_saucer(vehicle:
  MarkerId, animation_time: f32)` (`chflysaucer_entrypoint_0`),
  `CollectiblesWorld::signal_jiggy_dance(jiggy: ActorIndex, signal: i32)`
  (`chjigsawdance_entrypoint_1`, wave 5's `collectibles::jiggy::dance`),
  `CollectiblesWorld::collected_in_world(category: i32, world: i32) -> i32`
  (`func_800D0018`, a core function of `collectibles` no plan names yet;
  L4 calls it too). All (P) in their parameters' names; U6 §11.
- **On the 4a kit (group 3):** `first_of_id` (`subaddiefind_entrypoint_2`,
  U6) and `actors_of_id_within` (`_5`, U6) as named.
- **On 4a (group 1, the framework's `LifecycleFlags`):** Q-4dS2-13 (U5):
  a setter of the held actor's bit set by the throw (bit 22 of +0x64).
- **On 4c-1:** none new; U6 calls the by-slot wrapper `func_800F817C` by
  4c-5's name `set_shown_in_own_view` (4c-1's demand on 4c-5, answered).
- **Collected from the units:** Q-4dS2-6 (U2: ten ch descriptors' words,
  wave 5), Q-4dS2-7 (U2: interrupt codes, 4c-3; U5 and U6 add theirs),
  Q-4dS2-8 (U3: 4c-6's wall walk pair), Q-4dS2-9 (U3: the ROM tables'
  types; U4 and U6 add theirs), Q-4dS2-10 (U2: sessions over a trait,
  the interface's §5.3 note), Q-4dS2-11 (U4: rumble, 4c-2), Q-4dS2-12
  (U4: flag names, 4c-2; U6 adds 0x07, 0x0F, 0x1A, 0x24, 0x2E),
  Q-4dS2-13 (U5: 4a).

## 12. Checks

- [x] All 49 functions of the eight TU parts read in full; each in one §5
      row (F1 to F23; the counts in §5 add up).
- [x] Every callee's name taken from its owner's plan (4c group plans'
      §5, 4b group plans, 4d §5.2.1); none invented except the R-up
      methods listed in §11.
- [x] Near copies stated per function (duplicates or copies that differ,
      and what differs).
- [x] No stop point, no wrap, no random draw in the unit.
- [x] No quoted C, no values of initialised data, no ROM bytes.
- [x] Declarations compile (`workers/p4d/s2`, `cargo check`).
- [ ] Not checked: the stack order of `bskazcrouch_entrypoint_1`'s three
      velocity locals (the porter's assembly review).
