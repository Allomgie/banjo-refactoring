# Plan: `actors::transformations::clockwork_kazooie` (from `ba/bykaz.c`, `bs/babykaz.c`, decomp `dd255b2`)

> **PROGRESS NOTE (group T2; keep current; a resumed run starts here)**
>
> - **Cut (final, 2026-11-17):** U1 `clockwork_kazooie` (`ba/bykaz.c` 15, `bs/babykaz.c` 47);
>   U2 `mumbo` (`ba/mum.c` 8, `ba/wandglow.c` 8, `ch/wandglow.c` 8, `ch/mumbo/healspell.c` 7);
>   U3 `mumbo_states` (`bs/mum.c` 41, `bs/mum/{cast,still,splat,move,attack}.c` 6, 11, 4, 11, 10);
>   U4 `bee` (`ba/bee.c` 10, `ba/buzz.c` 8, `ch/stinger.c` 10); U5 `bee_states` (`bs/bee.c` 3,
>   `bs/beefly.c` 26, `bs/beemain.c` 40). 273 functions.
> - **Done:** all five plans written (this file, `mumbo.md`, `mumbo_states.md`, `bee.md`,
>   `bee_states.md`); declarations in `workers/p4d/t2/src` compile (`cargo check`, no
>   warnings); `tools/alias_check.py` finds each of the 273 names once as a literal
>   `#[doc(alias)]`.
> - **Read:** the briefs; ARCHITECTURE (family patterns §4.1, §4.2, §4.12 to §4.14, decision
>   log); PORTING_GUIDE §3, §6 to §8 with the cited RULES; VERIFICATION §3 and §4;
>   REVIEW_CRITERIA §4 and §5; the stage F record; 4d INTERFACE §1 to §11;
>   QUESTIONS_W4_W5; the mapping entries of all 18 TUs; the C of all 273 functions;
>   4c-3 `machine.md` in full and `answers.md` §8; 4c-6 `egg_kinds.md` §1–2; 5-0 INTERFACE
>   (R-block, R-local, the fact table); L5 `mumbo_magic.md` and L9 `homing.md` (the parts
>   T2 calls); 4b-2 `physics_steps.md` §4 (`Motion`); S3 `kazooie_swim.md` (M-rows, §11);
>   S1 `state_hook.md` (Q-4dS1-13); the other 4c plans by grep for each callee.
> - **Next:** nothing; the final report follows.
> - **Answers applied (2026-11-18):** Q-4dT2-1 (P1-10), -2 (P1-05), -3 (P2-85), -4
>   (P4-18), -5 (P3-02), -6 (P2-84), -7 (P2-111), -8 (P2-169), -9 (P3-19), -10
>   (P1-22, with the case check's reachability per panic), -11 (P2-123), -12
>   (P2-152), -13 (P3-03), -14 (P2-153), -15 (P2-117), -16 (P2-154), -17 (P2-155).
>   Open: none.
> - **Round 2 (2026-11-18):** `mumbo.md` §1: the heal spell's registry id 0x4D8, its
>   marker kind 0x158 (APPLY_DECISIONS #11); `bee.md` C4: the anchor 5 and
>   `PlayerModel::shown_in_own_view` by their 4c names (part B's request, P4-12); the
>   crate's interface copies (`src/d4`) brought to the interface's new forms. Open: none.

Group sections (§0) are here; the units' plans refer to them.

## 0. For the whole group

### 0.1 Decisions (G…)

- **G1 (the cut).** Five units by family, the blocks and actors with their family; the
  Mumbo and bee states as one unit each, with the mapping's modules kept as inline
  modules (`mumbo::states::{common, die, …}`, `bee::states::{fly, ground}`; 4d §4.1
  allows one unit for a TU's states).
- **G2 (sizes).** The five size functions (`*_entrypoint_0` of `ba/bykaz`, `ba/mum`,
  `ba/bee`, `ba/buzz`, `ba/wandglow`) are dropped (D-20); the struct carries the alias.
- **G3 (empty functions that are called)** stay as empty items so the caller's call
  stays (stub log): `free_mumbo_form` (lifecycle), `end_sting` (bee session),
  `stinger_on_remove` (descriptor).
- **G4 (identical hooks merged).** Two states whose exit or update hooks are the same code
  share one item with both aliases (Mumbo `ow_exit`; bee `ow_exit`, `ow_update`); copies
  that differ in one literal share a private helper with the literal as a parameter
  (`ow_enter_with(mode)`), and copies that differ by one step share the decision helper
  (`knockback_next_state`). REVIEW_CRITERIA §5 "copies that differ".
- **G5 (K&R calls, D).** Many hooks call a session function or 4c's helper without an
  argument; the player is in `a0` from the caller (checked in each TU's assembly by the
  mapping's review). Planned with the player passed; marked [D] in the F tables.
- **G6 (thin hooks).** A table's interrupt entry that is another group's function
  (`func_80099B94`, `func_80099AA8`, `_bsdrone_entrypoint_3`, `_basudie_entrypoint_11`) is
  a thin hook of the family (4d §4.1 case 2).
- **G7 (phases).** A state's phase word (+0x15C) becomes an O2 newtype where the state
  has a phase setter (clockwork detonate, Mumbo die, jump, idle, cast, attack); the bee's
  phases without a setter stay words with named constants in the port (P); setters that store the phase before its start
  keep that order (O7).

### 0.2 Shared types

None across units: each block belongs to one unit. Used from other plans: 4c-3's
`StateScratch`, `StateScript`, `StateHook`, `PlayerStateId`, `StateTraits`, `StateClass`,
`InterruptId`, `InterruptReply`; L5's `MagicEffect` (heal spell); L9's `Homing` (stinger);
4b-2's `Motion` (stinger's local block); 5-0's `KindState`, `ActorInfo<W>`.

### 0.3 Names into other groups' blocks (R-bit)

| Block | Names |
|---|---|
| 4c-3 `PlayerStateId` (Q-4dS1-13 (a)) | clockwork 0x94, 0x132–0x138 (U1 §8); Mumbo 0xE5–0xEC, 0xEE, 0xEF, 0xF5–0xF7, 0xFF, 0x11E (U3 §8); bee 0x85–0x8D, 0x6B, 0x9D, 0xA3, 0xC0, 0x18C (U5 §8) |
| 4c-3 `StateTraits` | `CLOCKWORK_KAZOOIE` 0x20 (`BEE_FLYING` 0x4000 is 4c-3's) |
| 4c-3 `InterruptId` | `DETONATE_NOW` 0x86, `DETONATE` 0x87, `DETONATE_HARMLESS` 0x8E, `CAST_SPELL` 0x43, `BOOST` 0x18, `REVIVE` 0x83 (P) |
| 4b-1 `MapOptions` (Q-4dT2-2, P1-05: 4b-1 declares them) | 0x20 `SPLIT_SCREEN`, 0x40 `DEATHMATCH`, 0x400 `SHORT_FUSE`, 0x800 `MINIGAME`, 0x4000 `PLAYERS_HIT_PLAYERS` (P) |
| 4c-2 `PlayerFlagId` | `CLOCKWORK_LAUNCH` 0x34 kept as 4c-2 named it |

### 0.4 Demands

| On | What | Unit |
|---|---|---|
| 4c-1 (api, party) | `func_800F7180` (whether a slot's player is present: the launcher test); `func_800F9ADC`, `func_800F9B54`, `func_800F9BA4` (the party's end of the clockwork: hand back to the main player, three variants) — no plan names them | U1 |
| 4c-5 (appearance) | `func_80092864` (the model's scale), `func_80093230`, `func_80092C6C`, `func_800A0DA0` / `func_800A0DAC` (component show/hide pair of the cast) — no plan names them | U1, U3, U5 |
| 4c-2 (lifecycle) | `func_8009EA20` / `func_8009EAA0` (the cast-granted flag: test, set); the five steps `init_fuse`, `init_mumbo_form` (init), `release_fuse`, `free_mumbo_form` (free), `update_mumbo_form` (update) | U1–U3 |
| 4c-3 (drone) | `_badrone_entrypoint_28` (no plan names it) | U5 |
| 4c-6 (eggs) | `_baeggcursor_entrypoint_8` (the cursor's flash after a sting) | U4 |
| 4c-3 | the names of §0.3; `ClockworkInput::unlock_clockwork_input` for its `release_clockwork_controls` (Q-4dT2-3) | U1 |
| L5 / the interface | `apply_magic_tint(effect, gfx: &mut DisplayList)` if the callee `tint_active_scissor` writes the display list; the porter confirms it in `bt_render` (Q-4dT2-7, P2-111) | U2 |
| 4a g3 / 5-0 | 4a's neutral accessor of the ids word's low nine bits (the placement number) for the glow's owner (Q-4dT2-9 (a), P3-19) | U2 |
| wave 5 (5a-2, 5a-5) | R-up `MumboPadWorld::spell_target(pad) -> i32`, `GlowboWorld::queue_glowbo_reward()` (Q-4dT2-8) | U2 |
| S3 | `TransformationsWorld::answer_mumbo_interrupt` exists (Q-4dT2-5 answers Q-4dS3-10) | U3 |
| `TransformationsWorld` (interface §5.2) | the renames of Q-4dT2-1; `answer_mumbo_interrupt` | U1, U3 |

### 0.4b Family memory (Q-4d-7)

No family of T2 allocates a state or drone memory, and none reads one (2026-11-18:
the two pointers +0x188 and +0x18C are touched only by `bs/drone/xform.c`,
`bs/drone/vanish.c`, `bs/bfly.c`, `bs/kaz/fly.c`, `bs/van.c`, `bs/firstp.c` and the
allocation, free and clear in `ba/statemem.c`, `ba/dronemem.c`, `core2/1E72180.c`; no
T2 TU among them). No glitch candidate of another family's memory.

### 0.5 Group questions

Listed in §11 below (Q-4dT2-1 to Q-4dT2-17); the units refer to them.

## 1. Summary

The clockwork Kazooie: the fuse block (`ClockworkEggFuse`, +0x10) with its lifecycle
steps, the input lock, and the family's session, eight states and detonation
(`bs/babykaz.c`). S5 launches it (the fuse, the session); 4c-1, 4c-3 and 4c-6 read the
block and the fit test.

## 2. Contract (ids C)

Stop points: C5 (`whole_seconds_left`), C12 (two conversions: seconds for the HUD,
the depth test) after the timer and `detonation` are stored. Wraps: C3, C4 (`as u8`).
Draws: none. Raw values: C17 passes float literals as raw bits (`80800EC8`, D).

| C | Original | Reads / writes | Calls | Stop points | Raw values | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|
| C1 | `ba` ep3, ep4, ep7, ep10 | `detonation`, `launcher` | – | – | the byte (ep7, ep10 truncate) | any `i32` | block bytes | – |
| C2 | `ba` ep6 | fuse seconds → step timer `FUSE` | `remap_clamped` | – | – | – | – | – |
| C3 | `ba` ep13, ep14 | flag `CLOCKWORK_LAUNCH`; stick and button clockwork hold | 4c-2 `set_clockwork_hold` | – | – | – | – | – |
| C4 | `bs` ep13 | `set_detonation(1)` | – | – | – | – | – | – |
| C5 | `ba` ep12 | seconds | `truncate_to_i32` | the conversion | – | – | – | – |
| C6 | `ba` ep1 / ep2 (lifecycle free / init) | outside `SPLIT_SCREEN`: the seconds to / from the hand-over (0.0 in `SPLIT_SCREEN`); both bytes 0 (init) | 4b-1 `map_has`; 4c-2 hand-over | – | – | – | – | – |
| C7 | `ba` ep5 | – | 4c-1 party: split up → Kazooie, else the pair; parked in this map → slot, else `NONE` | – | – | the argument is not read (D) | – | the argument |
| C8 | `ba` ep8, ep9 | seconds := 20 | `MINIGAME`: the track, else the music mode; ep9 restores the mode outside `MINIGAME` | – | – | – | – | – |
| C9 | `ba` ep11, `fuse_can_tick` | timer, `detonation`, seconds | five hold tests in order (stop at the first true); timer step; runs out → `set_detonation(1)`; whole seconds stored; HUD; depth test → detonation | C5 | – | – | – | – |
| C10 | `bs` ep4 / ep3 / ep5 (session) | detonation 0, launcher −1, fuse timer, hit spheres, stick zones, key angle 0, +0x160 := 1, scale 0.3, collision mode; ep3 undoes; ep5: launcher gone (`func_800F7180`) or floor 0x14 while stable → `DETONATE`, then `turn_key`, `update_fuse` | 4c-2, 4c-4, 4c-5 | – | – | previous / next of trait 0x20 | – | – |
| C11 | `bs` ep0 (`explode_clockwork_kazooie`) | – | 4c-6 `clockwork::explode(at, yaw bits, launcher, +0x160)` | – | the yaw's bits | – | – | – |
| C12 | `bs` ep1 (interrupt of seven states) | +0x160, timer 0 | 16 hit codes → `DETONATE` state, `ACCEPTED`; 0x66 `IGNORED`; 0x87 → state, timer 0 := 0; 0x86 → `blow_up`; 0x8E → +0x160 := 0, then as 0x87; else 4c-3 `answer_interrupt` | – | – | the code | – | – |
| C13 | `808011EC` (0x94's interrupt) | stage, timer 0 | 0x87 → timer 0 := 0, `ACCEPTED`; 0x17 with `func_80099A58 == 1` → `func_800F9BA4`, `DONE`, `ACCEPTED`; 0x94 in `HANDED_BACK` → `func_800F9B54`, `DONE`, then the 0x86 arm's break | – | – | – | – | – |
| C14 | 0x94 enter / update / exit, `set_stage` | stage, timer 0 | enter: launcher slot stored, explode, music off, trait mask 0x20 pushed, stage `ALONE` or (main player set, unparked) `HANDED_BACK`; update: timer step (not `DONE`); unless held (control lock, cutscene, main player busy): `ALONE` done → position, map 0x18 → message 0x39 to 0x418, reply ≠ 1 → `func_800F9ADC`, `DONE`; `HANDED_BACK` done → message 0x39 near the position, `func_800F9ADC`, `DONE`; `set_stage`: timer 0 := 0.3 (`SHORT_FUSE`) or 2.0 | – | – | stages 1–3 | – | – |
| C15 | `bs` ep14 (`clockwork_fits_at`) | – | two segments and a sphere against the collision | – | – | a position | – | – |
| C16 | land, drone, fall, jump, rest, walk, idle (21 hooks) | +0x15C phase | session, animation, physics, `next_state_from_input`, `apply_stick_speed`, shared states (drone, rest) | – | – | – | – | – |
| C17 | `80800EC8` (walk update) | – | as C16 | – | float literals as raw bits (D) | – | – | – |

## 3. State

| Original | Becomes |
|---|---|
| `BaBabyKaz` (+0x10, 8 bytes) | T1 `ClockworkEggFuse` (owner T2; read by S5, 4c-1, 4c-3) |
| +0x15C | `detonation_stage` (0x94), `clockwork_phase_mut` (fall, jump) [O3] |
| +0x160 | `explosion_hurts_mut` (the session) |
| +0x170 | `key_angle_mut` (the session) |
| the eight getter tables | the getters' `match` (R-hook) |

## 4. Types

Declared in `workers/p4d/t2/src/clockwork_kazooie.rs` and `…/states.rs`.

- **T1 [fixed]** `ClockworkEggFuse { launcher: u8, detonation: u8, seconds_left: f32 }`
  (O1: both bytes numbers; O4 not applied: −1 is stored and read back as 255), the
  constant `FUSE_SECONDS`.
- **T2 [fixed]** `trait ClockworkInput` on `Player<W>` (level 2): the lock, the unlock,
  the detonation request.
- **T3** `FuseBounds`, `ClockworkBounds` (bundles).
- **T4 [fixed O2]** `DetonationStage(u32)`: `ALONE` 1, `HANDED_BACK` 2, `DONE` 3.

## 5. Functions

| F | Originals | Rust | Kind | C |
|---|---|---|---|---|
| F1 | `bababykaz_entrypoint_0` | (the type; alias on T1) | dropped (G2) | – |
| F2 | `_3`, `_4`, `_7`, `_10`, `_12` | `ClockworkEggFuse::detonation`, `launcher`, `set_detonation`, `set_launcher`, `whole_seconds_left` (+ `detonation_requested` for testers) | block methods | C1, C5 |
| F3 | `_6` | `Player::restore_fuse_timer` | player method | C2 |
| F4 | `_13`, `_14`, `bsbabykaz_entrypoint_13` | `ClockworkInput::lock_clockwork_input`, `unlock_clockwork_input`, `request_clockwork_detonation` | player methods | C3, C4 |
| F5 | `_1`, `_2` | `release_fuse`, `init_fuse` | lifecycle steps | C6 |
| F6 | `_5` | `launcher_slot` | world fn | C7 |
| F7 | `_8`, `_9` | `start_fuse`, `stop_fuse_music` (Q-4dT2-1) | world fns | C8 |
| F8 | `_11` | `update_fuse` + private `fuse_can_tick` | world fn, split (helper) | C9 |
| F9 | `bsbabykaz_entrypoint_4`, `_3`, `_5` | `enter_clockwork_session`, `leave_clockwork_session`, `update_clockwork_session` | session | C10 |
| F10 | `func_80800050`, `_8080005C` | `reset_key_angle`, `turn_key` | private | C10 |
| F11 | `_entrypoint_0` | `explode_clockwork_kazooie` (Q-4dT2-1) | world fn | C11 |
| F12 | `func_808000F8`, `_80800134`, `_808001A8`, `_80800214` | `detonation_button`, `apply_stick_speed`, `next_state_from_input` [D: zone asked without argument], `blow_up` | private helpers | C16, C12 |
| F13 | `_entrypoint_1` | `clockwork_interrupt` (also the core2 trampoline's target) | interrupt hook | C12 |
| F14 | `_entrypoint_14` | `clockwork_fits_at` | world fn | C15 |
| F15 | `808003D0`/`3F0`/`438`, `_2` | `land_exit/enter/update`, `land_hook` | state 0x132 | C16 |
| F16 | `8080072C`/`754`/`77C`, `_6` | `drone_*`, `drone_hook` | state 0x138 | C16 |
| F17 | `808007EC`/`80C`/`864`, `_7` | `fall_*`, `fall_hook` | state 0x133 | C16 |
| F18 | `808009C4`/`9EC`/`B54`, `_8` | `jump_*`, `jump_hook` [D: `808009C4`'s `reset_gravity` without argument] | state 0x134 | C16 |
| F19 | `80800D18`/`D40`/`D68`, `_9` | `rest_*`, `rest_hook` [D: `leave_rest` without argument] | state 0x137 | C16 |
| F20 | `80800DD4`/`E0C`/`EC8`, `_10` | `walk_*`, `walk_hook` | state 0x135 | C16, C17 |
| F21 | `80801014`/`044`/`0AC`, `_11` | `idle_*`, `idle_hook` | state 0x136 | C16 |
| F22 | `80801134`, `808011EC`, `808012C4`/`2EC`/`1384`, `_12` | `set_stage` [D: K&R], `detonate_interrupt`, `detonate_exit/enter/update` [D: `808012C4`'s 4c call without argument], `detonate_hook` | state 0x94 | C13, C14 |

62 originals: 61 planned (helpers: `fuse_can_tick`, `detonation_requested`), merged 0,
split 1 (F8), deferred 0, dropped 1 (F1). O6/O7 exceptions: none (C14's enter stores the
launcher before the explosion reads it: the order is kept).

## 6. The cut

`actors/transformations/clockwork_kazooie.rs` (the block, steps, input; about 150 lines)
and `clockwork_kazooie/states.rs` (about 450 lines).

## 7. Idioms

- The getters: `match script { Exit => Some(land_exit::<W>), …, Interrupt =>
  Some(clockwork_interrupt::<W>) }`; 0x94's interrupt is `detonate_interrupt`.
- `update_fuse`'s five hold tests: one `fuse_can_tick` with early returns in the
  original's order.
- C13's fall-through from the 0x94 arm into the 0x86 arm's `break`: one arm that ends.

## 8. Names

| N | Original | Name |
|---|---|---|
| N1 | states 0x94, 0x132–0x138 | `CLOCKWORK_DETONATE`, `_LAND`, `_FALL`, `_JUMP`, `_WALK`, `_IDLE`, `_REST`, `_DRONE` |
| N2 | `byte_00`, `byte_01` (interface) | `launcher`, `detonation` (Q-4d-10) |
| N3 | interface `spawn_clockwork_shell`, `end_clockwork_fuse_counter` | `explode_clockwork_kazooie`, `stop_clockwork_fuse_music` (Q-4dT2-1) |
| N4 | +0x160, +0x170 | `explosion_hurts`, `key_angle` |

## 9. For the specification and the adapter

- Two specs: `bababykaz.toml` (the block; ep11 with the HUD and music stubs),
  `bsbabykaz.toml` (the states; 4c's calls are stubs, `explode` a stub).
- Bands: the seconds around 0 and 20, `whole_seconds_left` on large values (stop
  point); stages 1–3 and 0 / 4 (no arm); the interrupt codes of C12 and one beside each.
- Getters: `Call::address_of`; the interrupt slot is `_bsbabykaz_entrypoint_1`'s core2
  trampoline (4d §4.1). Merged hooks: both originals' addresses map to the one `fn`
  (Q-4dT2-16, P2-154).
- The frame time: the adapter lets the original's reads of it run (a state read, not
  a stub; Q-4dT2-14, P2-153).
- **DEVIATIONS (Q-4dT2-10, P1-22):** each of the group's five panics has its unique
  message and a DEVIATIONS row marked as a glitch candidate; the rows state the
  reachability of `CASE_CHECKS_W4.md`: (a) the heal spell's beam fade without the
  dinosaur, (b) `BeeForm`'s index beyond 1 and (c) the wand glow's and the stinger's
  spawn without an actor are not reached as traced; (d) an empty slot in the two
  deferred hooks (`bee.md` C4, `mumbo.md` C5) stays unsettled (a roster removal
  inside the actor loop was not traced).

## 10. Considered and rejected

- `Option<PlayerSlot>` for `launcher`: the byte is handed out as a number (C1), O4 fails.
- One enum for the detonation's stage and the other states' phases: they share the word
  only (O3), not a meaning.

## 11. Open questions (the group's)

- **Q-4dT2-1 (to the interface, Q-4d-10).** Rename `spawn_clockwork_shell` →
  `explode_clockwork_kazooie` (it calls 4c-6's explosion, spawns nothing) and
  `end_clockwork_fuse_counter` → `stop_clockwork_fuse_music` (it only restores the
  music mode). Callers in S5 and 4c-1 use the new names. Recommended: rename; assumed.
  **Answered (2026-11-18, P1-10):** renamed `explode_clockwork_kazooie` and `stop_clockwork_fuse_music`; S5 has the names, 4c-1 follows.
- **Q-4dT2-2 (to 4b-1, R-bit).** The `MapOptions` names of §0.3. Assumed.
  **Answered (2026-11-18, P1-05):** 4b-1 declares the `MapOptions` constants with T2's names as (P).
- **Q-4dT2-3 (answers 4c-3 `machine.md` 0.3).** `_bababykaz_entrypoint_14` is the player
  method `ClockworkInput::unlock_clockwork_input`; 4c-3 calls it on the player
  (level 2), not `TransformationsWorld::release_clockwork_controls`. Recommended; assumed.
  **Answered (2026-11-18, P2-85):** 4c-3 calls `ClockworkInput::unlock_clockwork_input` on the player (level 2).
- **Q-4dT2-4 (to wave 5).** `chloggo`'s descriptor shows `_bsbabykaz_entrypoint_11` as a
  hook: an address of chloggo's own overlay that the symbolizer named after T2's (the
  overlays share 0x80800000). Recommended: wave 5 treats it as chloggo's own function.
  **Answered (2026-11-18, P4-18):** wave 5 treats the `chloggo` word as `chloggo`'s own function; the index gains the missing functions.
- **Q-4dT2-5 (answers Q-4dS3-10).** Accept (a): `TransformationsWorld::answer_mumbo_interrupt(player)`
  forwards to U3's `mumbo_interrupt` (`_bsmum_entrypoint_0`); S3's M8 is its thin hook.
  **Settled (2026-11-18, P3-02):** T2 adds `TransformationsWorld::answer_mumbo_interrupt(player)`, forwarding to `mumbo_interrupt`; S3's M8 is its thin hook.
- **Q-4dT2-6 (to 4c-2).** `_bamum_entrypoint_1` (the free step) is empty: kept as
  `free_mumbo_form` (G3) so the free list's call stays. Option: drop the step.
  Recommended: keep.
  **Answered (2026-11-18, P2-84):** keep `free_mumbo_form` (G3).
- **Q-4dT2-7 (against L5 ep9).** The heal draw passes its display list cursor as ep9's
  argument: `apply_magic_tint(effect, gfx: &mut DisplayList)`. Recommended; assumed.
  **Answered (2026-11-18, P2-111):** `apply_magic_tint(effect, gfx: &mut DisplayList)` if `tint_active_scissor` writes the display list, which the porter confirms in `bt_render`; `set_tint(TintStrength, &IntRgb)`.
- **Q-4dT2-8 (demand on wave 5).** R-up `MumboPadWorld::spell_target(pad)` (5a-2,
  `_chmumbopad_entrypoint_0`) and `GlowboWorld::queue_glowbo_reward()` (5a-5,
  `_chglowbo_entrypoint_6`).
  **Answered (2026-11-18, P2-169):** wave 5 plans `MumboPadWorld::spell_target` and `GlowboWorld::queue_glowbo_reward` against this (R-up).
- **Q-4dT2-9 (against 4a / 5-0, R-field).** The wand glow keeps its player slot in the
  placement number (+0x6C low 9 bits): `glow_owner` reads it. Options: (a) a 4a accessor
  of the placement number; (b) a field of the glow's block (changes the bytes).
  Recommended (a).
  **Settled (2026-11-18, P3-19):** covered by §E Q-5c6-7 (a): the glow owner reads the placement number through 4a's neutral accessor (T2's (a)).
- **Q-4dT2-10 (glitch candidates).** Panics with unique messages, each a DEVIATIONS row:
  the heal spell's `BEAM_FADE` without the dinosaur; `BeeForm` index beyond 1; the wand
  glow's and the stinger's spawn without an actor; an empty slot in the two deferred
  hooks. Reachability unknown for all; recommended: panic (category: undefined read).
  **Answered (2026-11-18, P1-22):** panic with unique messages and DEVIATIONS rows marked glitch candidates; per the case check (a) to (c) are not reached as traced and (d) stays unsettled (§9).
- **Q-4dT2-11 (against the interface §4.1 sketch).** The sketch's `enter_bee_session`
  sets `p.bee = BeeForm::default()`; the original (`_babee_entrypoint_4`) resets the
  index, the cooldown and entry 0 only. Planned as the original.
  **Answered (2026-11-18, P2-123):** as the original: three fields reset, the others carry over.
- **Q-4dT2-12 (O10).** `MumboForm::unknown_00` has no reader or writer; kept for the
  block's comparison. Option: drop. Recommended: keep.
  **Answered (2026-11-18, P2-152):** keep `unknown_00` (the block's comparison needs the bytes).
- **Q-4dT2-13 (answers Q-4dS1-13).** (a): T2's 37 state names (§0.3) go into 4c-3's block
  with U1, U3 and U5.
  **Settled (2026-11-18, P3-03):** (a): T2's 37 names go into 4c-3's block with U1, U3 and U5.
- **Q-4dT2-14 (adapter).** `approach` and the buzz update take the frame time as a value
  (the interface's `BeeForm::update(frame_time)` form); the original reads it three
  times. Recommended: the adapter lets the frame-time read run (a state read, not a stub).
  **Answered (2026-11-18, P2-153):** the adapter lets the frame-time reads run (a state read, not a stub).
- **Q-4dT2-15 (accepts Q-4dL9-10, Q-4dL9-11).** The stinger uses `Homing::reset`, the
  velocity as `&Motion::velocity` of its local block, `set_searcher(PlayerSlot)`.
  **Answered (2026-11-18, P2-117):** (a), accepted: the 0x14-byte homing record and `set_searcher(PlayerSlot)`.
- **Q-4dT2-16 (G4, the getters' test).** Merged hooks make two getters return one `fn`;
  the adapter maps both originals' addresses to it. Recommended; assumed.
  **Answered (2026-11-18, P2-154):** the adapter maps both originals' addresses to the one `fn`.
- **Q-4dT2-17 (to S5 / 4c-1).** `launcher_slot` ignores its argument (C7); callers pass
  nothing. Recommended.
  **Answered (2026-11-18, P2-155):** no parameter; S5 and 4c-1 pass nothing.

## 12. Checks

- [x] The C of all 62 functions read; each once in §5; the alias check passes.
- [x] Stop points (C5, C9) and wraps (C1); the raw bits of C17.
- [x] Closed sets: `DetonationStage` (O2); bytes O1/O4 argued.
- [x] No `&mut` output; no table pointer.
- [x] Types grepped (`ClockworkEggFuse` only in the interface; no duplicate).
- [x] No long function after F8's split.
