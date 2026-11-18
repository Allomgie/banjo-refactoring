# Plan: player::states::fly (from bs/bfly.c, decomp FORK)

> **Progress note (group S3, kept current).**
> Cut into units: fly (bfly.c 52 fn), kazooie_fly (kaz/fly.c 51), kazooie_glide (24),
> swim (22), swim_underwater (wim.c, 16 modules, 65), banjo_swim (22), kazooie_swim
> (kaz/paddle.c 28 + mum/swim.c 24), wading_boots (42), kazooie_wading_boots (38) = 368.
> Read in full: all ten TUs of the group. Mapping entries read: all ten TUs.
> §3 documents read: the stage F record in full (§0 to §11); 4d INTERFACE in full (§1
> to §12); QUESTIONS_W4_W5 parts A to C, E, E2; 4c machine.md, movement_flight.md;
> VERIFICATION §3, §4; PORTING_GUIDE §3, §6 to §8 and the cited RULES; ARCHITECTURE §4.2,
> §4.13 and the decision log; REVIEW_CRITERIA §4, §5; the crates and
> `mapping/types.toml` grepped per concept. After the resume: the 4d leaf L1's
> modes.md (the camera calls of this group).
> Done: all nine plans and their declarations (`workers/p4d/s3/src`, `cargo check`
> clean; each of the 368 functions has exactly one `doc(alias)`); CALLEES.md (the
> group's callees with their Rust items, regenerated after the last unit); `common.rs`
> (the world bound, the state, interrupt and flag names); `decl_stand_in.rs` (4c-3's
> constants). Questions Q-4dS3-1 to Q-4dS3-11.
> Next: nothing in scope; the final report.
> Answers applied (2026-11-18): Q-4dS3-1 (P2-89), -2 and -4 (P1-05), -3 (P1-04), -5
> (P1-02: 4c-3's `StateScratch::byte` / `set_byte`), -6 (P1-06: `UNDERWATER`), -7 (P1-03:
> `StatesData` becomes the one `StateTables`), -8 (P2-90: no `SwimStroke::of`), -9 (P4-08),
> -10 (P3-02), -11 (P1-07: `slip_requested`); P4-26 (§9: the K&R sites confirmed against
> `oracle_build/us`); Q-4d-7's evidence (§3). Open: none.
> Round 2 (2026-11-18): part B's request (P2-90: `SwimStroke` declared by 4c-4) was
> already in `swim_underwater.md` T1 and the crate's stand-in; the crate's interface
> copies brought to the interface's new forms (S3's own `FlightMemory` kept). Open: none.

## 1. Summary

The flight of Banjo and Kazooie: the take-off from a flight pad, the fly state, the
beak bomb, its recovery, crash and bonk, the knocked and bounced flight, the locked
flight and the drone. Ten states share one session (class 9) that holds the 0x20-byte
flight memory (4c-3 `StateMemory::Flight`). The physics are 4c-4's `movement::flight`
(called directly; they run for real in the oracle). Shape: one module of hooks and
getters (§4.1 of the 4d interface), plus the flight families' shared part: the
session, the helpers the two families share with literals as a `FlightProfile`, and
the hooks the two TUs have byte for byte. `kazooie::fly` (unit kazooie_fly) calls
that part (Q-4d-6, option a).

**Group-wide (S3).** The cut is §6's table. Callees outside the group, with their
Rust items: [CALLEES.md](CALLEES.md) (generated; plans cite it instead of repeating
it). The names S3 proposes for 4c-3's blocks (states, interrupts, flags) are in
`workers/p4d/s3/src/common.rs` (N1 to N3). Nobody outside the group calls an S3
function (the call graph; the getters are reached through 4c-3's state table).

## 2. Contract

| Id | Original/callers | Reads/writes | Calls | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | session F1 to F3; every hook of the class | the state table (class 9 of the previous/next state); flight memory held/released; flags 0x2F, 0x30 cleared | 4c-3 `previous_is`/`next_is`, `hold_state_memory`, `release_state_memory`; 4c-4 boost, `start_flight`, `stop_wing_sound`; movement, collision, appearance setters; 4b `clear_forced_camera` | none | the K&R words of F1 are the floats of its rates (§9) | none | class 9 a literal | memory block: T1 | the `| 0` copies (register moves) |
| C2 | take-off: F5, F6, F24, F31 | +0x15C, +0x160 (T3) | animation, physics, `play_voice`, 4b progress `use_ability` (exit) | none | none | none | – | – | – |
| C3 | fly: F7 to F11, F32 | +0x15C read and cleared, +0x160 climb; memory +0x00, +0x1C | 4c-4 flight (`steer_flight`, `pitch_by_stick`, `update_wing_sound`, `red_feathers`, boost, `flight_physics`, `can_land_from_flight`), `use_feather`, first person, `can_beak_bomb`, `wants(BeakBust)` | none | none | none | the climb word: T25 | – | – |
| C4 | beak bomb: F12 to F16, F33 | +0x160 phase; memory +0x04, +0x10; flag 0x1C; step timer 1 | `flight_aim`, `set_climb_bias`, camera F3 of 4d (L1 `dive::set_direction`, `fly::hook_5`), collision contact and floor, `change_health`, `health`, `set_hit_origin` | none | none | none | phase: T24, literals 0 to 3 [O5: every caller passes a literal] | – | the dead re-read of the squared distance (a pure call; kept, it is a stub call: §9) |
| C5 | recovery: F17, F18, F34 | memory +0x00 (hover time), +0x15C set, +0x160 | `about_to_land`, `refresh_footsteps`, sounds | none | none | none | phase T27 | – | – |
| C6 | crash: F19 to F23, F25, F35 | +0x160 phase; step timer 0 | `change_health`, `health`, `announce_death`, `trigger_death`, `party_byte_f9`, `play_death_music`, `set_state_camera`, L1 `death::set_height`, dust, rumble | none | none | none | phase T26 | – | – |
| C7 | knocked (bonk, hit): F36 | – | 4c-4 `crash_launch` (mode 0, 1), `flight_next_state`, `leave_flight` | none | the third K&R word is a float (§9) | none | mode literal | – | – |
| C8 | bounce: F26, F37 | +0x15C written through `landing_next_state` | 4c-4 `take_off`, `landing_next_state`, `end_launch` | none | none | none | – | – | – |
| C9 | locked: F27, F38 | – | `ControlLocks::top`, `face_control_lock_target`, `play_effect_random` | none | the K&R words of the sound are floats (§9) | none | – | – | – |
| C10 | interrupt: F29, F30, F32 (`fly_interrupt`) | reply; flag 7 | `StateMachine::interrupt`, `set_reply`, `cancel_held_jiggy_dance`, boost `start`, `answer_interrupt` | none | none | none | the code: N2 constants | – | `fly_interrupt`'s first, discarded read of the code (a pure getter) |
| C11 | drone: F28 | – | S1's `drone_enter/update/exit/interrupt`, `Drone::mode`, `set_physics_mode` | none | none | none | – | – | – |
| C12 | getters F40 | – | – | none | none | none | `StateScript` (closed) | address via `Call::address_of` (Q-4d-3) | – |

Exceptions: none to O6 and O7. `landing_next_state` (4c-4) returns its flag and the
caller stores +0x15C after the call, where the original stores it inside, before its
`set_state`: equivalent, because the state it enters (FLY) neither reads nor writes
+0x15C in its enter hook and the bounce's exit (F26) neither (C8, argument for 4c-4's
O6 form).

## 3. State

| Id | Storage | Owner | Here |
|---|---|---|---|
| T1 | flight memory, 0x20 bytes (4c-3 `StateMemory::Flight`, held by the session) | S3 (this plan names the fields) | `FlightMemory` (4c-3 stand-in `memory.rs`) |
| T2 | the state scratch +0x15C to +0x177 (4c-3 T30) | 4c-3 | views T3 |
| – | none of the module's own (the TU has no `.bss`) | – | – |

**Q-4d-7 evidence (the family's memory as an enum; checked against the C 2026-11-18,
`workers/apply/D/memreaders.py`, `fndefs.py`).** The flight memory (+0x188,
`StateMemory::Flight`) is allocated by the session's start (`bs/bfly.c:118` in
`func_80800128_bsbfly`, F1; `bs/kaz/fly.c:32` in `func_80800128_bskazfly`) only when the
previous state is not of class 9, and freed by the session's end (`bs/bfly.c:131`,
`bs/kaz/fly.c:45`) only when the next state is not of class 9. Its readers, all hooks of
class-9 states or helpers they call:
- `bs/bfly.c`: the fly enter `func_8080050C` (:227; reads after its session start at :242)
  and update `func_80800624` (:249); `mark_dive_impact` `func_808009D0` (:339, called from
  the beak bomb's contact test :444, :448); `set_dive_phase` `func_80800A24` (:352, called
  from the beak bomb enter :416 after its session start :414, update :476, :494, and exit
  :522 before its session end :523); `steer_dive` `func_80800C38` (:394; :480, :503);
  `dive_contact_state` `func_80800D80` (:419; :500, :515); the beak bomb update
  `func_80800F10` (:460); the recovery enter `func_80801208` (:552; after :565) and update
  `func_80801334` (:579).
- `bs/kaz/fly.c`: the fly enter `func_8080042C` (:114; after :134) and update
  `func_80800540` (:141); `func_80800974` (:245; :359, :363); `func_808009C8` (:256; :326
  after :324, :394, :410, :439 before :440); `func_80800BDC` (:301; :398, :419);
  `func_80800D24` (:330; :416, :431); the beak bomb update `func_80800EB4` (:380); the
  recovery enter `func_8080111C` (:448; after :461) and update `func_80801248` (:475).
No exit reads the memory after its session end, no enter reads it before its session start,
and no function outside the two TUs reads +0x188 as the flight layout (the other readers of
+0x188 are the vanish's, the first person's and the van's own TUs). Both families' states are
class 9 and share the one layout, so a Banjo-to-Kazooie change inside the class keeps a block
of the same variant. No read of another family's memory: Q-4d-7's condition holds for S3.

## 4. Types

- **T1 [fixed]** `FlightMemory { countdown: f32 (+0x00) [O3: two views,
  beak-bomb cooldown and recovery hover time], dive_start: Vec3 (+0x04), dive_direction:
  Vec3 (+0x10), flap_queued: u8 (+0x1C) [O1: writers store 0 and 1] }`, +0x1D to +0x1F
  padding [O10]. The allocation leaves the block uninitialised; every reader in the
  class runs after a writer (fly enter writes +0x00 and +0x1C, the beak bomb's aiming
  writes +0x04 and +0x10, recovery enter +0x00), so `Default` stands for it [A].
  Readers: fly, beak bomb, recovery (all class 9); take-off and crash read none.
- **T3 [fixed O3]** scratch views: `boost_pending` = words[0] (+0x15C), `phase_word` =
  words[1] (+0x160).
- **T21 [preferred]** `FlightProfile`: the literals in which the two families'
  shared helpers differ (animations, states, sounds, sparkle script, tuning, the
  beak bomb's ends). Two consts: `FlightProfile::BANJO_KAZOOIE` here and
  `kazooie::fly::KAZOOIE` (code literals, not data: R-1.10 does not apply).
- **T22 [preferred]** `FlightTuning { speed, terminal_velocity, boost_lift }`.
- **T23 [preferred]** `DiveEnds { recovery, plunge, bounce, bonk, knocked_out, crash }`.
- **T24 [fixed O2]** `DivePhase { Ending 0, Aiming 1, Diving 2, Holding 3 }`, `of(u32)
  -> Option` (the update has no arm for other words).
- **T25 [fixed O2]** `ClimbPhase { Gliding 0, Climbing 1 }`.
- **T26 [fixed O2]** `CrashPhase { Tumbling 0, GettingUp 1, Dying 2 }`.
- **T27 [fixed O2]** `RecoveryPhase { Falling 0, Landing 1 }`.
- **T28 [fixed O14]** `FLIGHT_SPARKLE: ParticleScriptRef` (alias `D_80801D20_bsbfly`):
  ROM content, the number 4a group 1's registry's.

Looked for existing types: 4c-3 `types.rs` (state, class, scratch, memory), 4c-4
`movement_flight.md` (no profile or phase type), bt_core.

## 5. Functions

Hooks: `pub fn x<W: FlightBounds>(world: &mut W, player: PlayerSlot)`; `FlightBounds`
= the S3 world bound (`common.rs`). Declarations: `workers/p4d/s3/src/states/fly.rs`.

| Id | Original(s) | Rust item | Kind | Contract row | |
|---|---|---|---|---|---|
| F1 | `func_808000AC_bsbfly` + kaz `808000AC` | `set_up_flight_movement` | merged (identical) | C1 | fixed |
| F2 | `func_80800128_bsbfly` + kaz `80800128` | `enter_flight_session` | merged | C1 | fixed |
| F3 | `func_80800188_bsbfly` + kaz `80800188` | `leave_flight_session` | merged | C1 | fixed |
| F4 | `func_80800000_bsbfly` + kaz `80800000` | `spawn_flight_sparkle(script)` | merged, script a parameter | C3, C4 | fixed |
| F5 | (body of `80800248`) | `begin_take_off(profile)` | helper | C2 | preferred |
| F6 | (body of `80800320`) | `take_off_step(profile)` | helper | C2 | preferred |
| F7 | (body of `8080050C`) | `begin_fly(profile)` | helper | C3 | preferred |
| F8 | (part of `80800624`) | `use_queued_flap -> i32` (the boost) | helper | C3 | preferred |
| F9 | (part of `80800624`) | `climb_and_fly(boost, tuning)` | helper | C3 | preferred |
| F10 | (part of `80800624`) | `beak_bomb_requested -> bool` | helper | C3 | preferred |
| F11 | (body of `80800454`) | `leave_fly(profile)` | helper | C3 | preferred |
| F12 | `func_808009D0_bsbfly` + kaz `80800974` | `mark_dive_impact` | merged | C4 | fixed |
| F13 | `func_80800A24_bsbfly` + kaz `808009C8` | `set_dive_phase(phase, profile)` | merged | C4 | fixed |
| F14 | `func_80800C38_bsbfly` + kaz `80800BDC` | `steer_dive` | merged | C4 | fixed |
| F15 | `func_80800D80_bsbfly` + kaz `80800D24` | `dive_contact_state(next, ends) -> PlayerStateId` | merged | C4 | fixed |
| F16 | (body of `80800F10`) | `beak_bomb_step(profile)` | helper | C4 | preferred |
| F17 | (body of `80801208`) | `begin_recovery(profile)` | helper | C5 | preferred |
| F18 | (body of `80801178`) | `leave_recovery(profile)` | helper | C5 | preferred |
| F19 | `func_8080145C_bsbfly` + kaz `808013BC` | `crash_dust_ring` | merged | C6 | fixed |
| F20 | (head of `808014E8`) | `begin_crash(profile)` | helper | C6 | preferred |
| F21 | (tail of `808014E8`) | `finish_crash_enter` | helper | C6 | preferred |
| F22 | `func_808015C4_bsbfly` + kaz `80801550` | `crash_sounds(second_thud)` | merged | C6 | fixed |
| F23 | (phases 0 and 2 of `808016B4`) | `crash_tumble(profile)`, `crash_dying` | helpers | C6 | preferred |
| F24 | `func_808003E0_bsbfly` + kaz | `take_off_exit` | merged | C2 | fixed |
| F25 | `func_8080183C_bsbfly` + kaz `808017B0` | `crash_exit` | merged | C6 | fixed |
| F26 | `func_80801A44_bsbfly` + kaz `8080198C` | `flight_bounce_exit` | merged | C8 | fixed |
| F27 | `func_80801B80_bsbfly` + kaz `80801ABC` | `flight_locked_exit` | merged | C9 | fixed |
| F28 | `func_80801C58/80801C9C/80801CBC_bsbfly` + kaz `80801B50/80801B94/80801BB4` | `flight_drone_enter/update/exit`; `flight_drone_interrupt` (thin, S1's `drone_interrupt`) | merged | C11 | fixed |
| F29 | (case 9 of `80801BB4`, kaz `80801AF0`) | `take_jiggy_dance_request` | helper | C10 | preferred |
| F30 | `func_80801BB4_bsbfly` | `flight_interrupt` | hook | C10 | fixed |
| F31 | `80800248`, `80800320` | `take_off_enter`, `take_off_update` | hooks | C2 | fixed |
| F32 | `80800454`, `8080050C`, `80800624`, `8080042C` | `fly_exit`, `fly_enter`, `fly_update`, `fly_interrupt` | hooks | C3, C10 | fixed |
| F33 | `80801138`, `80800D50`, `80800F10` | `beak_bomb_exit`, `beak_bomb_enter`, `beak_bomb_update` | hooks | C4 | fixed |
| F34 | `80801178`, `80801208`, `80801334` | `recovery_exit`, `recovery_enter`, `recovery_update` | hooks | C5 | fixed |
| F35 | `808014E8`, `808016B4` | `crash_enter`, `crash_update` | hooks | C6 | fixed |
| F36 | `8080188C`, `8080193C`; `808018D0` + `80801980`; `808018F4` + `808019A4` | `bonk_enter`, `flight_hit_enter`; `knocked_update`; `knocked_exit` | hooks; the two update and the two exit pairs merged (identical) | C7 | fixed |
| F37 | `808019EC`, `80801A1C` | `flight_bounce_enter`, `flight_bounce_update` | hooks | C8 | fixed |
| F38 | `80801A80`, `80801AEC` | `flight_locked_enter`, `flight_locked_update` | hooks | C9 | fixed |
| F39 | (the table entries `func_80099AA8`, `func_80099B94`) | `answer_interrupt_later_hook`, `answer_interrupt_hook` | thin hooks (4d §4.1) | C10 | fixed |
| F40 | `bsbfly_entrypoint_0` to `_9` | `take_off_hook`, `fly_hook`, `beak_bomb_hook`, `recovery_hook`, `crash_hook`, `bonk_hook`, `flight_hit_hook`, `flight_bounce_hook`, `flight_locked_hook`, `flight_drone_hook` | getters (a `match`, Q-4d-3) | C12 | fixed |

Count: 52 originals: 50 planned as their own item, 2 merged inside the TU (the
knocked pairs), 0 split, deferred or dropped; 17 items are shared with kaz/fly.c
(both aliases); 15 helpers are new (bodies the families share, F5 to F11, F16 to
F18, F20, F21, F23's two, F29). The
interrupt arms of the getters: crash answers later (F39), bounce and locked the
default (F39), drone S1's (F28), the rest F30 (`fly_interrupt` for the fly state).

One-line contracts beyond the declarations' docs:
- F2/F3 test the class with the state table before anything; F3 ends with flags 0x2F
  and 0x30 cleared.
- F8: A queues a flap; a queued flap is taken on frames divisible by 3 and uses a red
  feather; a used feather or a pending boost starts the boost (pending: the short
  one, and +0x15C cleared). Returns the boost's count after.
- F10 keeps the original's `&&` order: cooldown zero, B pressed, `can_beak_bomb`,
  then the feather (consumed only when the rest hold).
- F15 returns `next` unless there is contact; the water test runs first and its
  state can be overwritten by a contact.
- F30: code 9 → F29; code 0x18 only in the FLY state → boost start and accepted
  (in other states nothing, no default answer); other codes → `answer_interrupt`.

## 6. The cut

Files: `actors/player/states/fly.rs` (this unit). Group S3:

| Unit | Rust modules | Functions | Lines of C (function bodies) |
|---|---|---|---|
| fly | `states::fly` | 52 | 730 |
| kazooie_fly | `states::kazooie::fly` | 51 | 723 |
| kazooie_glide | `states::kazooie::glide` | 24 | 274 |
| swim | `states::swim` | 22 | 296 |
| swim_underwater | `states::swim_underwater` and its 15 submodules | 65 | 845 |
| banjo_swim | `states::banjo::swim` | 22 | 327 |
| kazooie_swim | `states::kazooie::swim`, `transformations::mumbo::states::swim` | 52 | 553 |
| wading_boots | `states::wading_boots` | 42 | 528 |
| kazooie_wading_boots | `states::kazooie::wading_boots` | 38 | 471 |
| total | | 368 | 4,747 (5,781 with the TUs' declarations and data) |

Helpers of long functions: `fly_update` (84 lines) → F8, F9, F10. Repeated blocks:
the two families' copies → F1 to F28 (O7 checked: every merged helper keeps its
original's order; the profile only replaces literals). Within bfly the two knocked
states' update and exit are identical → one hook each, both aliases.

## 7. Idioms

- K&R calls without arguments (`F2()` in the beak bomb, bounce, locked and drone
  enter; `F3()` in locked exit; `_bsdrone_entrypoint_2()`, `_bafly_entrypoint_18()`,
  `baanim_getAnimCtrlPtr()`, `func_8009E6EC()`): each is the hook's first call, so
  `$a0` still holds the player. Rust passes the player [D, §9].
- The raw words in K&R calls (F1's rates and the collision size; the knocked
  enter's duration; the locked update's sound) are float bit patterns passed in
  integer registers: the callee reads floats. Rust passes the floats.
- The crash's phase-0 branch tests the animation at 0.2 first and the 0.92 test is
  its `else`: the death check runs only on the frame the animation passes 0.2.

## 8. Names

| Id | Original | Rust |
|---|---|---|
| N1 | states 0x18, 0x2A, 0x57, 0x58, 0x59, 0x76, 0x91, 0x99 (and S3's others) | `common.rs` `PlayerStateId` constants (proposal to 4c-3) |
| N2 | interrupt 9, 0x18 | `InterruptId::JIGGY_DANCE_REQUEST`, `UPDRAFT` (P) |
| N3 | flags 0x1C, 8, 9; 0x2F, 0x30 | `PlayerFlagId::BEAK_BOMB_DIVING`, `DIVE_BOUNCE` (P), `FLY_STILL` (P) (proposal to 4c-2); 0x2F and 0x30 are 4c-3's placeholders `FLAG_2F`, `FLAG_30` (answers.md §8, named by the first person's group): S3 proposes `AIM_EGGS_IN_FLIGHT`, `AIM_EGGS_ZOOMED` |
| N8 | class 9, states 0x23, 0x24, 0x2D, 0x41 | 4c-3's `StateClass::FLY`, `PlayerStateId::TAKE_OFF`, `FLY`, `SWIM`; 0x41 and the other foreign states by their owners' names (S1, S2) |
| N4 | `unk15C`, `unk160` | `boost_pending`, `phase_word` |
| N5 | `kazfly` (the memory pointer) | `FlightMemory` (both families use it) |
| N6 | `FlyState561.cooldown` | `countdown` (two views) |
| N7 | the bonk and the hit (both `crash_launch`) | "knocked" |

## 9. For the specification and the adapter

- **Thresholds (band and specials):** take-off launch at the animation point (F6);
  vertical velocity `< 0` ends it (0 stays). Climb pitch window: strictly between 80
  and 300 after the wrap is raised to 300 (80 and 300 themselves stay). Cooldown
  test `== 0.0` after the clamp at 0. Beak bomb: distance squared `> 1.6e7` (equal
  stays); the climb bias is the clamped remap of that distance over 0 to 1.6e7.
  Contact: `|dot| > 0.4` (equal: no bonk), floor `normal.y < 0.65` (equal: crash);
  flag 8 or floor flag 0x80 first. Recovery: hover time `< 0` (0 stays one frame
  more); `about_to_land(90)`. Crash: animation points 0.2, 0.92, 0.63.
- **Random draws:** F4 draws three floats in x, y, z order before the script call.
- **Stop points:** none. `normalize_degrees` stops past about 7.7e11 degrees; its
  argument is the pitch ideal minus 30, which 4c-4 keeps within a turn (not
  reachable).
- **Stubs, in order:** each hook's calls as in C2 to C11; F10's short circuit; the
  dead second `length_squared` in F16 stays (it is a ported bt_core call, no stub,
  so it is not observable either way).
- **Adapter:** T1 at the memory's offsets (0x20 bytes; padding derived); T3 at
  +0x15C/+0x160. `landing_next_state`'s pointer argument: the adapter writes the
  flag to +0x15C (C8). L1's `dive::set_direction` takes the memory's direction
  (Q-4dL1-42); `fly::hook_5` takes 1 (Q-4dL1-44).
- **DEVIATIONS rows [D]:** the K&R calls of §7 (player passed explicitly); the
  ignored extra argument of `fly::hook_5`'s callers is no longer extra (L1 types it).
- **The K&R argument passing (P4-26):** the group read the register passing of its
  K&R calls (§7, and the same notes of the other S3 units) from the decomp's build
  objects; the porter confirms each site against `oracle_build/us` before porting
  (the pinned-input rule) and ports what the oracle shows (P2-01).

## 10. Considered and rejected

- **One generic flight module for both TUs** (option b of Q-4d-6): the hooks that
  differ in structure (fly update, recovery update, crash enter and update, locked,
  interrupt) would need flags in the profile that switch control flow. Rejected.
- **The profile as a trait with associated consts**: no state, two values; a const
  struct is plainer. Rejected.
- **Splitting `set_dive_phase` into an end and a start**: the original is one switch
  with one store; the exits pass their own profile (the end reads none of it).
  Rejected.
- **`flight_aim` returning `(Vec3, i32)`** as 4c-4 plans: the original writes a vector
  of angles; see Q-4dS3-1 (P2-89: `(Vec3, Vec3)`).

## 11. Open questions

- **Q-4dS3-1 (against 4c-4 F2, `flight_aim`).** The callers read two angles of the
  second output (pitch and yaw). Options: (a) return `(Vec3, Vec3)`; (b) keep
  `(Vec3, i32)`. Recommendation: (a). Assumption: (a).
  **Answered (2026-11-18, P2-89):** (a); 4c-4's `flight_aim` returns `(Vec3, Vec3)`, the
  second the two angles the callers read.
- **Q-4dS3-2 (demand on 4c-2 and the first person's group, names).** Flags 0x1C,
  8, 9, 3, 0xE (4c-2; 3 and 0xE from wading_boots N3) and 0x2F, 0x30 (the first person's group, 4c-3's placeholders) as N3.
  Options: (a) the proposed names; (b) the owners' own. Recommendation: (a) as a
  proposal; the owners keep the last word.
  **Answered (2026-11-18, P1-05):** the owners declare the constants (4c-2's
  `PlayerFlagId`; 0x2F, 0x30 in the same block) with S3's names as (P); a bit another
  group writes takes the writer's name.
- **Q-4dS3-3 (demand on 4c-3, names).** The state constants of `common.rs` and the
  interrupt names N2. Recommendation: as proposed.
  **Answered (2026-11-18, P1-04):** accepted as provisional (P); they go into 4c-3's
  `StateId` / `InterruptId` block with S3's first ported unit.
- **Q-4dS3-4 (demand on 4c-4).** Named `PlayerPhysicsMode` constants for 2, 3, 6, 7
  and 8 (the modes S3 sets). Recommendation: 4c-4 names them; S3 uses the names.
  **Answered (2026-11-18, P1-05):** 4c-4 declares the `PlayerPhysicsMode` constants, with
  S3's proposed names as (P) where S3 gave one; S3 uses them, no literal.

## 12. Checks

- [x] The C of all 52 functions read in full; every one appears once in §5.
- [x] Contract complete; stop points and wraps "none" filled.
- [x] Thresholds with bands (§9); no random value reaches a threshold.
- [x] Table pointer: the sparkle script O14 (T28); the getters' tables are code.
- [x] Closed sets: phases T24 to T27 (O2), flags (O1), the climb (O2).
- [x] No `&mut` output of the module's own; the 4c-4 out-parameter case argued (C8).
- [x] No duplicate type (looked in the 4c stand-ins, movement_flight.md, bt_core).
- [x] One representation of the memory (T1) for both families.
- [x] `fly_update` has its helpers; no signature over seven parameters.
- [x] Repeated blocks: one helper each, O7 checked.
- [x] Glossary §8; no placeholder name left (L1: `unk15C`, `unk160`, `kazfly`).
- [x] Initialised data: the sparkle script and the hook tables named, no values.
- [x] No body, formula or quoted C.
- [x] Decisions with ids, fixed or preferred; rejected forms §10.
- [x] Questions with options and a recommendation.
- [x] Declarations compile (`cargo check` in `workers/p4d/s3`).
