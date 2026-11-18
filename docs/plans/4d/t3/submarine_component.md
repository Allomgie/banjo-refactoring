# Plan: actors::transformations::submarine::component (from ba/sub.c, decomp dd255b2)

Group conventions G1 to G8 and the group questions: `stony.md` §1, §11.
The states that call this block: `submarine_states.md` (U4).

## 1. Summary

The submarine's block of the player (+0x130, 0x6C bytes; the interface's
T7, whose fields this plan names, L1) and its 24 functions: the boost
(a speed cap for a time, B in the arena), the sonar's cooldown and the
deferred ping (U7), the engine's looping sound (its pitch from the
states), the propeller's spin and the fins' angle as bone overrides of
the player's model, the list of up to ten live torpedoes (U6) with a
message to all of them, and the torpedo burst: Z queues shots (a window
of 0.35 s), a sequencer fires a burst of three (six in the minisub
challenge) at an interval, each shot deferred through 4a's queue and
launched from the lock-on bone or along the egg aim's ray.

Shape (4d §4.2): `SubmarineForm` is a plain struct; the functions that
touch only the block are **block methods** (`track_torpedo`,
`boost_speed`, the setters); the others are **world functions**; the
three callbacks (`spawn_ping_later`, `fire_torpedo` for 4a's deferred
queue, `torpedo_gone` for the torpedo) have the hook's signature
(R-hook). The size function is dropped (D-20).

## 2. Contract (ids C…)

"G4" as in `trex.md` §2. Stop points: none. Wraps: C2 (`shots_left`
and `queued` are bytes: `queued - 1` in C9 when nothing is queued and a
deferred shot arrives wraps to 255, as the original; `burst_size - 1`
cannot wrap with the literals 3 and 6). Draws: none. Panics: none of
its own.

| Id | Original(s) (callers) | Reads / writes | Calls | Stop / wrap | Raw values; domain | Adapter |
|---|---|---|---|---|---|---|
| C1 | `basub_entrypoint_0` | – | the block's size (0x6C) | – | – | dropped (D-20) |
| C2 | `func_80800008` (C3, C4) | `burst_state`, `queued`, `burst_timer`, `shots_left` | `READY` from `FIRING`: `queued := 0`, `burst_timer := burst_delay − shot_interval`. `FIRING`: from `READY` `shots_left := burst_size − 1`, else `shots_left − 1`; `burst_timer += shot_interval`; C10. Then `burst_state := state` (any other value: only the store) | wrapping byte arithmetic | state: literals 1, 2 | – |
| C3 | `func_808000CC` (C11 enter) | the burst | `queue_window`, `queued`, `burst_timer`, `burst_state` := 0 in this order, then C2(`READY`) | – | – | – |
| C4 | `func_80800110` (C13 last) | the burst | `dt := frame_time()`; `queue_window > 0`: `−= dt`, ≤ 0 → `queued := 0`; `READY`: `burst_timer > 0` → `−= dt`; `burst_timer ≤ 0` and `queued ≠ 0` → C2(`FIRING`); `FIRING`: `burst_timer −= dt`; ≤ 0 → `shots_left ≠ 0` and `queued ≠ 0` ? C2(`FIRING`) : C2(`READY`); other states nothing | – | – | – |
| C5 | `func_80800254`, `_358`, `_4C8` | `torpedoes`, `torpedo_count` | track: the first `None` slot := the marker, count + 1; none free: nothing. Untrack: the first slot equal to the marker := `None`, count − 1; none: nothing. Clear: ten `None`, count 0 (this order) | – | the marker a live torpedo's (its callback) | – |
| C6 | `func_80800458` (C7 ep1, C11 leave) | `torpedoes` | for each slot in order: `Some(m)` → stage F `send_to_marker(m, message, slot as i32)` | – | the slot word (+0x184) is the player's slot | the replies dropped |
| C7 | `basub_entrypoint_1` (U4 C9) | – | C6 with `DETONATE` (5) | – | – | – |
| C8 | `basub_entrypoint_2`, `_3` (U4 C6, C9) | boost | `boost_speed()`: `boost_left > 0` ? `boost_speed` : 0. `start_boost(speed, duration)`: not `boost_left > 0` → `boost_speed := speed`, `boost_left := duration`, `boost_duration := boost_left` (the original reloads the block between: one value) | – | – | – |
| C9 | `basub_entrypoint_7` (deferred by C10), `basub_entrypoint_8` (U4 C9) | `queued`, `queue_window`, `torpedoes` | `queue_torpedo()`: `torpedo_count + queued < 10` → `queued + 1`, `queue_window := 0.35`; the caller's argument not read. `fire_torpedo(words)`: the player of `words[0]` (`Players::get`); `muzzle := bone_position(5)`, **[D] `found` := the muzzle is not the zero vector** (the callee is `void`; the caller tests the `$v0` its last callee, `func_800EEF24`, left: a component ≠ 0.0; −0.0 counts as zero; checked in the assembly), `PlayerModel::shown_in_own_view() ≠ 0` (4c-5, the old `byte_18`; P4-12); both → `aim := PlayerWorld::anchor_position(player, AnchorId(5))` (`func_800F3BD0`; P4-12), `velocity := set_direction(−Pitch::get(), Yaw::get(), torpedo_speed)`; else `(aim, velocity) := shot_ray()`, `set_length(velocity, 100)`, `muzzle := aim + velocity`, `set_length(velocity, torpedo_speed)`, `pulse_egg_cursor`; `queued − 1` (wrapping); `track_torpedo(U6 spawn_torpedo(muzzle, aim, velocity, Some(torpedo_gone), slot, water_height()))` | `queued − 1` wraps | `words[1]` not read; the slot word from C10 | the two `bone_position` paths |
| C10 | `func_80800834` (C2) | – | `pos[3] := 0`; the position; `play_pooled_sound(0xB, −1, position, LAUNCH_SOUND)`; `defer(fire_torpedo, [slot, 0])` (the float's bits) | – | – | `D_80800C24` by symbol |
| C11 | `basub_entrypoint_9` (U4 leave), `_10` (U4 enter) | all | leave: C6(`OWNER_GONE`, 0x2C), `finish_source(engine_source)`, `engine_source := 0`, `Wobble::clear`. Enter: `Wobble::stop` [G4], C3, `boost_speed := 0`, `boost_duration := 0`, `boost_left := boost_duration`, `engine_source := start_source(0, ENGINE_SOUND)` (4c-5, its result's low byte), `engine_pitch := 1`, `fin_target := 0`, `fin_angle := fin_target`, `ping_cooldown`, `propeller_angle`, `propeller_speed` := 0, C5's clear, C14(false) | the source's byte | – | `D_80800C30` by symbol |
| C12 | `basub_entrypoint_11`, `_12`, `_13` (U4 C6, C13) | `engine_pitch`, `fin_target`, `propeller_speed` | stores; `_12` [D] `int` without `return` (G5) | – | – | – |
| C13 | `basub_entrypoint_14` (U4 C12, every frame) | all but the torpedoes | `dt`; the model's bone overrides (4a `ModelRenderWorld::set_bone_override_weight`, `add_bone_override` on the `BoneOverridesRef`, P2-36): `set_weight(1)`; `countdown_step(&mut boost_left, dt)`; `ping_cooldown −= min(dt, ping_cooldown)`; `propeller_angle += propeller_speed × dt` (no normalisation); `add(0x2A, 1, (0, 0, propeller_angle))`; `fin_angle := approach(fin_angle, fin_target, 450 × dt)`; `add(0x41, 1, (fin_angle, 0, 0))`, `add(0x43, …)`; the position; source `set_position`, `set_positional_flag(0)`, `set_positional(0)`, `set_pitch(engine_pitch)`, `play`; C4 | – | – | the source calls by their stubs |
| C14 | `basub_entrypoint_15` (U4 C3 with `word(0) != 0`, C11 with false) | the burst's tuning | fast: `torpedo_speed := 3000`, `burst_size := 6`, `burst_delay := 0.8`, `shot_interval := 0.28`; else 1500, 3, 0.8, 0.28. [D] `int` without `return` | – | O5: the parameter is only tested `≠ 0`; the callers' values are a word and a literal | – |
| C15 | `basub_entrypoint_4` (deferred by C16), `_5` (U4 C9) | `ping_cooldown` | ping: `ping_cooldown == 0` → 3, `play_sound(0x52A, 1, 0x7FFF)`, `defer(spawn_ping_later, [slot])`. `spawn_ping_later(words)`: the player of `words[0]`, U7 `spawn_sonar_ping(its slot word)` (the result dropped) | – | the cooldown compared `== 0.0` (C13 lands on 0 exactly: `min`) | – |
| C16 | `basub_entrypoint_6` (U6's owner callback) | `torpedoes` | the player of `argument`; `DETONATE` → `marker_position(torpedo)` (4c `func_8008F880`, O6), `play_pooled_sound(6, −1, position, BLAST_SOUND)`; `RECALLED` (0x78) nothing; then `untrack_torpedo(torpedo)` for every message. [D] `int` without `return` | – | the message any | `D_80800C10` by symbol |

**Exceptions.** O6: none (C9's `bone_position` is the interface's
O6 form; the [D] flag is derived from its result). O7: none. O8: none.

## 3. State (ids T…)

| Original | Becomes |
|---|---|
| +0x130 (0x6C) | T2 `SubmarineForm` (fields in §4) |
| `SubmarineSequence`, `SubS`, `SubmarinePlayerView` (the TU's views) | the fields of T2; no separate structs |
| `D_80800C10`, `D_80800C24`, `D_80800C30` | ROM: the blast's and the launch's sound records, the engine's sound description; by symbol (O14) |

## 4. Types (ids T…)

```rust
/// T1 [O2, second form: written 1 and 2, the readers test 1 and 2; 0 before the first enter].
pub struct TorpedoBurst(pub u8);  // READY 1, FIRING 2
/// T2. +0x130, 0x6C bytes.
pub struct SubmarineForm {
    pub boost_speed: f32,                   // +0x00
    pub boost_left: f32,                    // +0x04
    pub boost_duration: f32,                // +0x08
    pub engine_source: SourceId,            // +0x0C (u8; +0x0D..+0x0F padding, O10)
    pub engine_pitch: f32,                  // +0x10
    pub fin_angle: f32,                     // +0x14
    pub fin_target: f32,                    // +0x18
    pub ping_cooldown: f32,                 // +0x1C
    pub propeller_angle: f32,               // +0x20
    pub propeller_speed: f32,               // +0x24
    pub torpedo_count: i32,                 // +0x28
    pub torpedoes: [Option<MarkerId>; 10],  // +0x2C [O4]
    pub burst_timer: f32,                   // +0x54
    pub queue_window: f32,                  // +0x58
    pub shots_left: u8,                     // +0x5C
    pub burst_state: TorpedoBurst,          // +0x5D
    pub queued: u8,                         // +0x5E
    pub burst_size: u8,                     // +0x5F
    pub burst_delay: f32,                   // +0x60
    pub shot_interval: f32,                 // +0x64
    pub torpedo_speed: f32,                 // +0x68
}
pub type TorpedoOwnerHook<W> = fn(&mut W, MarkerId, Message, i32);
pub trait SubmarineFormBounds: PlayersState + EngineWorld + SoundWorld + AppearanceWorld
    + PlayerEffectsWorld + AbilitiesWorld + DeferredWorld(4a) + ActorMessageWorld(stage F)
    + PooledSoundWorld(4b) + TorpedoBounds(U6) + PingBounds(U7) {}
```

`engine_source` is not an `Option`: the leave finishes it without a
test and the update uses it without one (O4 fails). The interface's
stand-in fields (`sequence_timer`, `unknown_58`, `shots_left`, …) are
replaced by these names (Q-4dT3-12).

## 5. Functions (ids F…)

| Id | Original(s) | Rust item | Kind | Row |
|---|---|---|---|---|
| F1 | `basub_entrypoint_0` | (alias on T2) | dropped (D-20) | C1 |
| F2 | `func_80800008`, `_0CC`, `_110` | `set_burst_state`, `reset_burst`, `update_burst` | world fns (private) | C2 to C4 |
| F3 | `func_80800458` | `message_torpedoes` | world fn (private) | C6 |
| F4 | `func_80800254`, `_358`, `_4C8` | `SubmarineForm::track_torpedo`, `untrack_torpedo`, `clear_torpedoes` | block methods | C5 |
| F5 | `basub_entrypoint_1` | `detonate_torpedoes` | world fn | C7 |
| F6 | `basub_entrypoint_2`, `_3` | `SubmarineForm::boost_speed`, `start_boost` | block methods | C8 |
| F7 | `basub_entrypoint_4`, `_5` | `spawn_ping_later` (`DeferredHook`), `ping` | world fns | C15 |
| F8 | `basub_entrypoint_6` | `torpedo_gone` (`TorpedoOwnerHook`) | world fn [D] | C16 |
| F9 | `basub_entrypoint_8` | `SubmarineForm::queue_torpedo` | block method | C9 |
| F10 | `basub_entrypoint_7`, `func_80800834` | `fire_torpedo` (`DeferredHook`), `launch_torpedo` | world fns | C9, C10 |
| F11 | `basub_entrypoint_9`, `_10` | `leave_submarine_form`, `enter_submarine_form` | world fns | C11 |
| F12 | `basub_entrypoint_11`, `_12`, `_13` | `SubmarineForm::set_engine_pitch`, `set_fin_target`, `set_propeller_speed` | block methods | C12 |
| F13 | `basub_entrypoint_14` | `update_submarine_form` | world fn | C13 |
| F14 | `basub_entrypoint_15` | `SubmarineForm::set_torpedo_mode(fast: bool)` | block method [D] | C14 |

24 originals: 23 planned, none merged, split or deferred, 1 dropped (the
size).

**Calls** (new against U4's table):

| Original | Rust | Level |
|---|---|---|
| `func_800F53D0` | `Players::get(slot)` (4c, without a range test) | 1 |
| `func_80092CDC`, `func_80092EB0`, `func_800F3BD0` | `bone_position` (4c `AppearanceWorld`), `PlayerModel::shown_in_own_view` (the old `byte_18`; `PlayerWorld::model_shown_in_own_view(player)` is the same byte through the api), `PlayerWorld::anchor_position(player, AnchorId(5))` (P4-12, part B's round 2) | 4 / 1 |
| `func_8009BFCC`, `yaw_get` | `Pitch::get`, `Yaw::get` | 1 |
| `_baeggfire_entrypoint_3`, `_baeggcursor_entrypoint_8` | `AbilitiesWorld::shot_ray`, `pulse_egg_cursor` (4c-6) | 4 |
| `_chtorpedo_entrypoint_0`, `_chping_entrypoint_0` | U6 `spawn_torpedo`, U7 `spawn_sonar_ping` | own |
| `func_8010114C`, `func_8008F880` | stage F `send_to_marker`; the marker's position (4c C15, O6) | 4 |
| `func_8010D930` | `SoundWorld::play_pooled_sound` (4b) | 4 |
| `_chbaddiesetup_entrypoint_1`, `_2` | `DeferredWorld::defer(hook, &[slot])`, `&[slot, 0]` (4a group 2) | 4 |
| `func_8009D454`, `func_8009DB04` | `start_source`, `play_sound` (4c-5) | 4 |
| `func_800C2FDC`, `func_800C35E8`, `func_800C33DC`, `func_800C368C`, `func_800C31DC`, `func_800C3BDC` | `bt_audio::sfx`: `finish`, `set_position`, `set_positional_flag`, `set_positional`, `set_pitch`, `play` (through 4a's `SoundWorld`; R-up for the methods it lacks) | 4 |
| `_bawobble_entrypoint_2`, `_3` | `Wobble::clear`, `stop` (4c-5 `pose.md` F9) | 1 |
| `func_80092AD8`, `func_800E0AF0`, `func_800E0AFC` | `model_bone_overrides` (4c-5); 4a's existing `ModelRenderWorld::set_bone_override_weight`, `add_bone_override` on the `BoneOverridesRef` (P2-36; part A's round 2) | 4 |
| `func_8009C128`, `func_800964DC` | `PlayerPosition::get`, `water_height` (4c-4) | 1 |
| `func_800D8FF8`, `func_800F1574`, `func_800F15F8`, `func_800EEC30`, `func_800EF368`, `func_800EE780` | `frame_time`; `bt_core`: `time::countdown_step`, `scalar::approach`, `vec3::set_direction`, `set_length`, `add` | 4 / – |

## 6. The cut

One file `submarine/component.rs`: T1, T2 with its block methods (F4,
F6, F9, F12, F14), the hook type, the bounds, then the world functions
in the original's order (F2, F3, F5, F7, F8, F10, F11, F13). No long
function (C13, 30 lines of C).

## 7. Idioms

- Every world function takes the player's block once
  (`world.player_mut(slot).submarine`) per stretch without a world call
  between (R-local); C13 copies the values it passes to the sound calls.
- `TorpedoBurst` in `set_burst_state` is a `match` with an empty `_` arm
  before the store.
- `fire_torpedo`'s `found` is computed from the returned vector:
  `muzzle.x != 0.0 || muzzle.y != 0.0 || muzzle.z != 0.0`.

## 8. Names (ids N…)

| Id | Original | Name |
|---|---|---|
| N1 | the block's fields | §4 (L1: the interface's placeholders replaced) |
| N2 | messages 5, 0x2C, 0x78 to the torpedo | U6 N3 (`DETONATE`, `OWNER_GONE`, `RECALLED`) |
| N3 | the module's vocabulary | **burst** (the sequencer's shots), **queue** (Z's shots waiting), **boost**, **ping**, **fins**, **propeller** |

## 9. For the specification and the adapter

- `basub.toml`; the `[[layout]]` of `SubmarineForm` (the padding
  +0x0D..+0x0F not compared).
- Specials: the burst at `READY` and `FIRING` with `queued` 0, 1, 255;
  `shots_left` 0 and 1; the timers at 0 and ±ε; ten torpedoes and the
  queue at the limit (count + queued = 9, 10); a muzzle of (0, 0, 0),
  (−0.0, 0, 0) and (ε, 0, 0) for C9's [D] flag; the cooldown at 0 and
  just above.
- The callbacks through the adapter's deferred queue and the torpedo's
  stub.

## 10. Considered and rejected

- **A `Vec<MarkerId>` for the torpedoes:** the count and the slots are
  separate stores the adapter compares; a slot keeps its index.
- **`engine_source: Option<SourceId>`:** O4 fails (no reader tests).
- **The burst as an enum with data:** the bytes are stored and read
  separately (the adapter compares them).

## 11. Open questions (ids Q-4dT3-…)

- **Q-4dT3-12 (to the interface plan 4d).** T7's stand-in names the
  bytes +0x54 to +0x68 differently (`sequence_timer`, `unknown_58`,
  `unknown_68`); this plan names all fields (L1). Recommended: the
  interface takes §4.
  **Answered (2026-11-18, P2-124):** the interface takes this plan's §4.
- **Q-4dT3-13 (to 4c-5, 4c api).** The player's point 5
  (`func_800F3BD0`) and `PlayerModel::byte_18` as callable methods for
  4d (bee T2 and this unit call them). Recommended: 4c adds them to
  `AppearanceWorld` if missing.
  **Answered (2026-11-18, P4-12):** 4c-5 adds point 5 and `PlayerModel::byte_18` to `AppearanceWorld` if missing.
  4c's names (part B, round 2): the point 5 is `PlayerWorld::anchor_position(player, AnchorId(5))`, the byte `PlayerModel::shown_in_own_view` (`PlayerWorld::model_shown_in_own_view` through the api); C9 and §5's calls table use them.

## 12. Checks

- [x] The C of all 24 functions read; each once in §5.
- [x] [D] forms: C9 (checked in the assembly), C12, C14, C16.
- [x] Wraps: C2, C9.
- [x] No initialised data in the source (ROM by symbol).
- [x] Declarations compile (`src/submarine/component.rs`; the interface
      copy's T7 re-exports it).
