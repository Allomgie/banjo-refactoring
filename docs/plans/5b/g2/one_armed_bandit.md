# Plan: `actors::enemies::{one_armed_bandit, one_armed_bandit::projectile}` (from `ch/onearmbandit.c`; decomp `dd255b2`)

> **Erratum (2026-12-19, wave-6 answers):** Bottles' revenge (6-3) is the only sender of messages 1, 2 and 0x97, so they are global `Message` constants (P1-01, Q-63-1, Q-63-3): `LEFT_BEHIND` → `Message::RELEASED` (2). The provisional module constants are not declared; the first porter who needs one adds it to 4a's `impl Message` under the global name.

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

> **Plan check 5b-2 (2026-12-22):** aligned to main as checked out in worker w7 (the names below are main's) and to 5b-1's checked API; the changes (old → new), the items main lacks (M1…) and the open points (PC-5b2-…) are in `claude-workspace/wave5/coord/plancheck/PC_5b-2.md`.

Read `minjo.md` §0 first (the group's pattern, flag views, messages).

## 1. Summary

The **one-armed bandit** is Witchyworld's slot machine baddie.
- It idles until the player comes within the wake distance, then turns
  to face them.
- Facing them, it fires a spinning **projectile** (actor 0x35B) from its
  arm bone.
- It hops after the player when they are close, and hops away from the
  van (transformation 0x10).
- Struck, it reels. Beaten, it explodes and either spawns its ticket
  collectible (category 8, slot by variant) or drops a bouncing reward.
- Driven by a player, its buttons hop and fire.

The projectile spins as it flies. It bursts on a wall or an actor, or
fades out after its time.

5-0 K2: the module with its projectile in `::projectile`.

## 2. Contract (ids C…)

No stop, no wrap, no draw unless said. `o:` rows are the bandit's, `p:`
the projectile's.

| Id | Original; callers | Reads / writes | Calls, in order | Stops, draws | Domain; adapter |
|---|---|---|---|---|---|
| C1 | `chonearmbandit_entrypoint_0`, `chonearmbandit_entrypoint_1` | – | – | – | the descriptors (§6.1) |
| C2 | o `func_80800018`; first update | speed | speed := the hop speed; C3 | – | [D] C3 is called without its argument (the actor passes in the register) |
| C3 | o `func_80800040`; C2 | block 1 | `SteerResult::reset` (block 1), `acquire_route` | – | – |
| C4 | o `func_8080007C`; update | §6.2 | §6.2 | C8's, C10's | all 64 states |
| C5 | o `func_80800520`; message | §6.3 | §6.3 | – | – |
| C6 | o `func_8080063C`; draw | – | the part selectors; `set_standard_draw` (or the draw with message set-up) | – | – |
| C7 | o `func_80800680`; C4, C9 | `timer` | `play_animation(state)`; FIRE: `play_one_shot` (fire), `timer` := the driven or the AI reload | – | every state |
| C8 | o `func_808006F8`; C5 (`STRUCK`) | state | not suspended and not STRUCK → C7(STRUCK) | – | – |
| C9 | o `func_80800740`; C10, FACE | target yaw, yaw, block 1 | driven: the stick (both options), `turn_yaw`, nothing more. Else the main player's predicted point (`predicted_position`); CHASE, HOP, FLEE: on a turn frame target yaw := wrap(`yaw_towards(point)` + offset), `steer(block 1, …)` (no anchor); other states: target yaw directly; then the yaw eased (`bt_core`'s angle ease) with the clamps | – | – |
| C10 | o `func_808008E0`; CHASE, HOP, FLEE | speed | speed := the hop curve × scale × the hop speed (driven: × the stick); C9(offset); `move_actor(DRIVEN_STEPS or HOP_STEPS)`; speed restored | – | – |
| C11 | o `func_80800A14`; HOP | `drawn_this_frame` | `has_passed(time)` and drawn: dust at bone 5's drawn point (`drawn_point`) | – | – |
| C12 | o `func_80800AB8`; C5 (`AFTER_LOOP`) | – | the arm bone's drawn point (or a point above the actor); `spawn_at_point(PROJECTILE_ID, …)`; **the bandit looked up again** (K5); the aim's yaw clamped to the fire cone, the pitch clamped; `copy_lighting_options(projectile, bandit)` | – | a refused spawn panics "one-armed bandit: projectile spawn failed" (P1-11's answer to Q-5b2-12: the standard constructor never returns null; the porter confirms 0x35B's descriptor names it; §9's DEVIATIONS row) |
| C13 | o `func_80800D00`; C5 (`EXPLODED`) | – | the exploder's settings; its tint from the bandit's; `play_one_shot`; `rumble`; `alert` cleared; C14's slot: not spawned → `CollectiblesWorld::spawn_collectible(CollectibleRef::new(slot, TICKET), Some(&position), …)`; else `drops_reward` → the bouncing reward deferred (`HitWorld::queue_reward_spawn`: the first word, the centre, a drawn angle; PC-5b2-6); `set_respawn_state(3)` else `mark_for_deletion` | **Draw:** the reward angle | – |
| C14 | o `func_80800E78`; C13 | variant | slot := `placement_value` − the first variant; `CollectiblesWorld::is_spawned(CollectibleRef::new(slot, TICKET))` (`func_800D0A9C`) | – | a variant below the first gives a negative slot (O5; planned as the C; main's `CollectibleRef::index` is `u32`, so the slot goes in as its bits: PC-5b2-5) |
| C15 | p `func_80800EBC`; update | `timer`, `fading`, target yaw | the timer ran out (the reporting step), not drawn and not fading: `set_collidable(false)`, `start_fade_out_and_delete`, `fading` set; target yaw += dt × spin; every other frame C21; FLY: C22 | – | – |
| C16 | p `func_80800F80`; first update | spin, `timer`, speed | spin := ±`next_float_in` (a drawn sign and size; `Rng`); `timer` := the life; speed := the flight speed | **Draw:** two | – |
| C17 | p `func_80801008`; message | – | `SHOT` → C19, the burst sound, `mark_for_deletion`; reply 1; other 0 | – | – |
| C18 | p `func_80801040`; draw | – | the model draw with its pre-draw hook (`prepare_model_override`); the plan did not name the sound script the draw plays at the projectile's position: `SoundWorld::play_sound_script(Some(&position), Some(script))` (`func_800C4AF0`, a datum of the kind's data; the plan check) | – | – |
| C19 | p `func_808010AC`; C17, C22 | – | the burst particles at the position | – | – |
| C21 | p `func_80801114`; C15 | – | one trail particle at the position at the scale | – | [D] the scale passes as an `s32 *` |
| C22 | p `func_80801154`; C15 | `fading` | `move_actor(fading ? the plain word : the word with the wall-hit row)`; the result has `HIT_WALL` or row 4 → the hit flash (`EffectsWorld::spawn_hit_flash_only`, `func_801096C8`; a services method), C19, true; else false | – | **row 4 never answers** (P2-157); the mask keeps both bits as a named constant (Q-5b2-17) |

(C20 is not assigned.)

Exceptions: none of O6, O7, O9. O13: C22's result is read only as
"burst".

## 3. State

| Original | Class | Becomes |
|---|---|---|
| bandit data block 1 (0xC) | game state | `OneArmedBandit { steer }` |
| bandit `Motion` | game state | the hop |
| projectile `velocity.x` | game state | the **spin** (O3 view) |
| projectile lifecycle 20 | game state | `fading` (private view over `kind_latch`) |
| `D_808012BC` and the projectile's descriptor; tables | initialised data | the descriptors' data |
| `D_808011F0`, `D_8080134C`, `D_80801354`, `D_80801280` (ice), `D_808013E8` (trail), the hop curve, the burst and death data | initialised data | `OneArmedBanditData::{hop_sound, fire_sound, fire_voice, ice_chunks: IceChunksRef, trail, hop_curve, burst, death_sound, …}` |

## 4. Types

Declarations: `workers/p5/g5b2/src/bandit.rs` (compiled).

- **T1 `OneArmedBandit`** (block 1, 0xC): `steer: SteerResult`. Block 0
  is empty.
- **T2 states.** `one_armed_bandit::state::{IDLE 1, CHASE 2, HOP 3, FACE
  4, FIRE 5, FLEE 6, STRUCK 7}`; `projectile::state::{FLY 1}`.
- **T3 constants:** `WAKE_DISTANCE`, `HOP_DISTANCE`, `FACING_TOLERANCE`,
  `VAN` (transformation), `FIRE_TIME`, `RELOAD_DRIVEN`, `RELOAD_AI`,
  `HOP_SPEED`, `FLEE_OFFSET` (half a turn), `ARM_BONE`, `DUST_BONE`,
  `FIRE_CONE`, `PITCH_LIMIT`, `PROJECTILE_ID`, `TICKET` (category 8),
  `FIRST_VARIANT`, the reward ids; the projectile's `LIFE`,
  `FLIGHT_SPEED`, `SPIN_MIN/MAX`, `FLY_STEPS`, `BURST_MASK` (`HIT_WALL` |
  row 4).

## 5. Functions (ids F…)

`<W>` is `OneArmedBanditWorld` (K3; adds `CollectiblesWorld`). Fixed
unless (p).

| Id | Original | Rust item | Kind | Row |
|---|---|---|---|---|
| F1 | `chonearmbandit_entrypoint_0` | `one_armed_bandit::info` (and `entry`) | ported | C1 |
| F2 | `func_80800018_chonearmbandit` | `one_armed_bandit::first_update` | ported | C2 |
| F3 | `func_80800040_chonearmbandit` | `one_armed_bandit::start_route` | ported | C3 |
| F4 | `func_8080007C_chonearmbandit` | `one_armed_bandit::update` | ported | C4 |
| F5 | `func_80800520_chonearmbandit` | `one_armed_bandit::on_message` | ported | C5 |
| F6 | `func_8080063C_chonearmbandit` | `one_armed_bandit::draw` | ported | C6 |
| F7 | `func_80800680_chonearmbandit` | `one_armed_bandit::enter_state` | ported | C7 |
| F8 | `func_808006F8_chonearmbandit` | `one_armed_bandit::on_struck` | ported | C8 |
| F9 | `func_80800740_chonearmbandit` | `one_armed_bandit::turn<W>(world, actor, offset: f32)` | ported | C9 |
| F10 | `func_808008E0_chonearmbandit` | `one_armed_bandit::hop<W>(world, actor, offset: f32)` | ported | C10 |
| F11 | `func_80800A14_chonearmbandit` | `one_armed_bandit::emit_dust<W>(world, actor, time: f32)` | ported | C11 |
| F12 | `func_80800AB8_chonearmbandit` | `one_armed_bandit::fire` | ported | C12 |
| F13 | `func_80800D00_chonearmbandit` | `one_armed_bandit::explode` | ported | C13 |
| F14 | `func_80800E78_chonearmbandit` | `one_armed_bandit::ticket_slot -> (i32, bool)` | ported | C14 |
| F15 | `chonearmbandit_entrypoint_1` | `one_armed_bandit::projectile::info` (and `entry`) | ported | C1 |
| F16 | `func_80800EBC_chonearmbandit` | `projectile::update` | ported | C15 |
| F17 | `func_80800F80_chonearmbandit` | `projectile::first_update` | ported | C16 |
| F18 | `func_80801008_chonearmbandit` | `projectile::on_message` | ported | C17 |
| F19 | `func_80801040_chonearmbandit` | `projectile::draw` | ported | C18 |
| F20 | `func_808010AC_chonearmbandit` | `projectile::burst` | ported | C19 |
| F21 | `func_80801114_chonearmbandit` | `projectile::emit_trail` | ported | C21 |
| F22 | `func_80801154_chonearmbandit` | `projectile::fly -> bool` | ported | C22 |

22 originals: 22 ported; no helper (the update is 112 lines of short
arms: the porter keeps them in one `match`, §6.2).

## 6. The cut

### 6.1 The descriptors

| Kind | update | alt. | draw | remove | handlers | first update | message | data |
|---|---|---|---|---|---|---|---|---|
| bandit | F4 | std | F6 | – | std | F2 | F5 | block 1 `OneArmedBandit` (0xC) |
| projectile (0x35B) | F16 | std | F19 | – | – | F17 | F18 | – |

### 6.2 The bandit's update (F4)

Nothing while suspended. "Near" is within the hop distance; "awake"
within the wake distance; "van" is `transformation() == VAN`.

- IDLE: driven → F7(CHASE), the frame ends; awake → F7(FACE).
- CHASE: the hop sound at its time (played → `rumble`); F10(0). Driven:
  button 1 → HOP, button 0 → FIRE. Not driven → HOP.
- HOP: the hop sound (→ `rumble`); F11; F10(0); at the end: driven
  without button 1 → CHASE; else not near → FACE.
- FACE: the hop sound. At the end:
  - driven → CHASE;
  - not awake → IDLE;
  - near → van ? FLEE : CHASE;
  - in each case the frame ends.

  Else F9(0); awake: `facing_target(tolerance)` → FIRE; not awake →
  IDLE.
- FIRE: the fire sound; at the fire time `defer_message` (F12 runs in
  `AFTER_LOOP`). Stopped: `timer` −= dt; below 0:
  - driven → CHASE;
  - else near ? (van ? FLEE : CHASE) : FACE.
- FLEE: the hop sound; at the end: driven → CHASE; not near → FACE;
  F10(the flee offset).
- STRUCK: stopped → IDLE.

### 6.3 The message hooks

| Message | Bandit (F5) |
|---|---|
| `STRUCK` | F8 |
| `SHOT` | `explode_at(the argument's position, 4)` (D4) |
| `AFTER_LOOP` | not `in_cycle` → F12 |
| `EXPLODED` | F13 |
| `RELEASED` (0x02; sender: Bottles' revenge, §0.4 of `minjo.md`) | state above 0 and not refreshed → `set_respawn_state(1)` |
| `ACTIVATED` | `acquire_route` |
| `ICE_CHUNKS` | `set_pointer(Some(ReplyRef::IceChunks(OneArmedBanditData::ice_chunks)))`; reply its count |

The projectile's hook: §2 C17.

## 7. Idioms

- F9's yaw ease is `bt_core::math::angle::turn_towards_damped`; the clamps are the code's constants.
- The projectile's `fading` latch keeps the fade from starting twice.
- The bouncing reward is deferred through `HitWorld::queue_reward_spawn` as 5b-1 does.

## 8. Names

| Original | Name |
|---|---|
| `BanditBits::unk64_29`, `OneArmBanditFlags::local_0` | `player_driven` |
| actor 0x35B | the bandit's **projectile** (p: a coin or a token; not in the code) |
| category 8 | **ticket** (p: the mapping's guess, Big Top tickets) |
| states | T2 (FLEE: from the van) |

## 9. For the specification and the adapter

- **State:** block 1; `Motion`; `timer`; lifecycle 20, 24, 29;
  presentation 2; activity 12 (the projectile).
- **Cases:** every state, driven and not, near and far, with and without
  the van; the ticket collected and not; the reward drawn and not; the
  projectile's three ends (wall, time, shot).
- **Draws:** C13, C16.
- **Stubs:** `move_actor`'s result for C22 with `HIT_WALL` and with row
  4's bit (which the real step never sets).
- **DEVIATIONS row (the unit adds; P1-11 as for Q-5b2-12):** F12's
  failed projectile spawn panics where the console writes through null
  (a TLB-miss crash); unreachable while 0x35B's descriptor has the
  standard constructor, which never returns null (`P1-11_CHECKS.md` §1).
  A guard never hit.

## 10. Considered and rejected

- **The projectile as its own module:** 5-0 K2 (a kind's projectile
  beside it).
- **Dropping row 4's bit from C22's mask** (it never answers): the stub
  can set it; the constant keeps the original's mask.

## 11. Open questions

- **Q-5b2-17. C22's mask includes row 4's bit**, which `move_actor`
  never reports (P2-157). Planned: keep the mask as a named constant
  (`BURST_MASK`); the author may drop the dead bit.
  **Answered (2026-12-12, P2-11):** keep the mask with the dead bit
  (O1), as planned.

## 12. Checks

- [x] All 22 functions read in full; each once in §5.
- [x] Draws C13, C16; no stops; O5, O13 cited.
- [x] F4 (112 lines) stays one `match` of short arms; no other function
      over 80 lines.
- [x] Declarations compile (scratch crate).
- [ ] Not checked: C2's argument-less call and C21's parameter type
      against the assembly.
