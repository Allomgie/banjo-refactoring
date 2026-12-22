# Plan: `actors::bosses::mingy_jongo::{spell, arena_prop, flash}` (from `ch/evilmumbo.c`, targets 2 to 4; decomp `dd255b2`)

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

> **Plan check 5b-5 (2026-12-22):** names aligned to main at `3c78a01` (record `claude-workspace/wave5/coord/plancheck/PC_5b-5.md` §4): the light calls as services methods (`LightServices`' names), `CollectiblesWorld::is_spawned` for "jiggy collected", the flag views (`kind_latch_2`, `visible`, `fading`, `kind_value`), the narrow services (§5). `VISIBILITY_QUERY` (0x1C) is not yet in the catalogue on main (M5); `impl KindState for Motion` comes with 5b-1 U1 (M1). Port with or right after `mingy_jongo.md` (the kinds read the boss's block, R-other). PC_5b-5 §7.

Read with `klungo.md` §0 and `mingy_jongo.md`.

## 1. Summary

The three kinds Mingy Jongo spawns at `AFTER_LOOP` (each with his
marker as its partner, +0x3C):

- **spell** (0x37D): a homing bolt with a point light. It flies at the
  boss's target point (the sensed player, 100 up), turning by a share of
  the angle each frame; the share halves once its homing time is out,
  and after 720° of turning it fades out. A wall hit or a shot bursts it;
  it dies after 2.5 s. Faster and sharper below five parts. It answers
  `VISIBILITY_QUERY` with 2 when the boss's retry flag is set, else 1.
- **arena_prop** (0x37E): a platform that lowers from its raised place
  to the origin over 2.5 s when flag 0xA33 is set and rises over 3 s
  when flag 0xA32 is set, each move ending with a one-shot.
- **flash** (0x380): a short flash at the boss's hand: grows in
  (0.3 s), flickers (0.15 s), fades (0.2 s), deleted.

## 2. Contract (ids C…)

| Id | Original; callers | Reads / writes | Calls, in order | Stops, draws | Domain; adapter |
|---|---|---|---|---|---|
| C1 | s `chevilmumbo_entrypoint_1` | – | – | – | descriptor (update C3, alt. `follow_path`, draw C7, remove C4, handlers, first update C5, spawn, message C6) |
| C2 | s `func_8080300C`; C3, C6 | light (ids 8..0) | a light → `fade_out_light(light, 1.4, 3)` stored back (nine bits); `create_from_script(12)`; a one-shot; collidable off; delete | – | the stored id is truncated (Q-5b5-15) |
| C3 | s `func_808030AC`; update | motion, rotation, light, timer | the boss (`of_marker(partner)`); `update_loop_sound`; roll += 500·dt; state 1: the light's radii (scale·400, ·1000), colour, position; jiggy 0x47 not collected (`CollectiblesWorld::is_spawned`, `func_800D0A9C`) → target := boss `target` + 100 up; target yaw, pitch; turn := share · difference; yaw += turn; pitch += share · its difference; not fading (`fading()`, presentation 17..16, zero) → turned += \|turn\|, > 720 → `start_fade_out_and_delete`; homing time > 0 → −= dt, else share × 0.5; velocity := `set_direction(pitch, yaw, speed)`; `move_actor(0x400007)` hit wall → C2; speed −= 200·dt; timer > 0 → −= dt, else delete | – | – |
| C4 | s `func_80803358`; on remove | light | a light → `reset_to_defaults(light)` | – | – |
| C5 | s `func_80803388`; first update | scale, light, motion, timer, rotation | the boss; scale 0.4; light := `allocate` (into nine bits); speed 1000; timer 2.5; homing time 0.5 (boss health < 5) or 0.25; share ≈0.8 or ≈0.4; yaw and pitch to the boss's target + 100 up | – | **the light id truncated to nine bits** (Q-5b5-15); the C's `if` with an empty else around the speed is dead (one store) |
| C6 | s `func_808034C8`; message | – | `SHOT` → C2; `VISIBILITY_QUERY` (0x1C; not yet in the catalogue on main, M5) → the boss's `retry_flag` → 2, else 1; `PRE_DRAW` → a bone pose (identity), `standard_pre_draw`, `set_bone_matrix_variant`, rotation (roll, 0, 0) as a quaternion on bone 0x2A; reply 1; others 0 | – | – |
| C7 | s `func_808035A8`; draw | pitch | pitch negated; draw distance; render mode 2; `draw(position, rotation, scale, model 0x69E)`; the standard draw; pitch restored | **Draw:** two models | **[D]**: `set_draw_distance_of` called without its argument |
| C8 | p `chevilmumbo_entrypoint_2` | – | – | – | descriptor |
| C9 | p `func_8080362C`; C10, C12 | state, bits 19, 16, flags, position, timer | `play_animation(state)`; 4: lifecycle 19 := 1; 2: visible, 19 := 1; 3: flag 0xA33 cleared, position := origin; 1: flag 0xA32 cleared, position := raised, not visible; timer 0 | – | – |
| C10 | p `func_80803700`; update | position, timer, bit 19 | 1: flag 0xA33 → C9(2); 2: **`slide`**(2.5, 1 → 0, …, 3); 3: flag 0xA32 → C9(4); 4: **`slide`**(3.0, 0 → 1, …, 1) | – | – |
| C11 | p `func_80803918`; on remove | – | – | – | empty |
| C12 | p `func_80803920`; first update | local | raised := (−130, 0, −430); C9(1) | – | **[D]**: no return |
| C13 | p `func_8080395C`; message | – | `SHOT_END` → 3; else 0 | – | – |
| C14 | f `chevilmumbo_entrypoint_3` | – | – | – | descriptor |
| C15 | f `func_8080398C`; draw | position | position := the boss's `hand`; pre-draw by message; `draw(position, zero rotation, scale, model_of(marker))` | **Draw:** one model | – |
| C16 | f `func_80803A24`; C17, C18 | local, scale, state | 2: timer 0.3, brightness 0; 3: brightness 1, scale 1, timer 0.15; 4: scale 1, timer := remap(brightness, 0..1 → 0..0.2), exactly 0 → +0.01; 5: brightness 0; the state bits := step (no animation) | – | – |
| C17 | f `func_80803B28`; first update | – | C16(2) | – | – |
| C18 | f `func_80803B50`; update | local, scale | 2: brightness := remap(timer, 0..0.3 → 1..0), `step_timer` → C16(3); 3: scale toggles 0.75/1.0, `step_timer` → C16(4); 4: brightness := remap(0..0.2 → 0..1), `step_timer` → C16(5); 5: delete | – | – |
| C19 | f `func_80803B48`; on remove | – | – | – | empty |
| C20 | f `func_80803C88`; message | – | `PRE_DRAW` → `set_env_alpha((i32) remap(brightness, 0..1 → 0..255))`, render mode 2, reply 1; else 0 | – | the alpha's conversion |

`slide` (p; C10's states 2 and 4, O7: the same calls in the same order,
the constants parameters): timer ≤ duration → position := raised ·
`remap_clamped(timer, 0, duration, from, to)`, timer += dt, the loop
sound at the ROM point; else bit 19 → the packed one-shot, bit 19 := 0;
C9(next).

Exceptions: [D] on C7, C12 (Q-5b5-5).

## 3. State

| Original | Class | Becomes |
|---|---|---|
| spell local block | game state | `Motion` with the views `roll`, `turned`, `homing_time`, `turn_share` (T1, R-motion) |
| spell ids 8..0 | game state | the light (Q-5b5-15), through main's `ActorIds::kind_value()` / `set_kind_value` |
| prop local words 0..2 | game state | `ArenaPropLocal { raised_at }` |
| prop lifecycle 19, 16 | game state | the move's one-shot pending (main's `LifecycleFlags::kind_latch_2()`, D1), `visible` |
| flash local words 4, 5 | game state | `FlashLocal { timer, brightness }` |
| the light colour, scripts, sounds, the ROM point | initialised data | the module's `MingyData` (K6) |

## 4. Types

Declarations: `workers/p5/g5b5/src/mingy_jongo_parts.rs` (compiled):
`spell::SpellMotion` (T1), `arena_prop::ArenaPropLocal` (T2) with
`state::{RAISED, LOWERING, LOWERED, RAISING}`, `flash::FlashLocal` (T3)
with `state::{GROWING 2, FLICKERING 3, FADING 4, DONE 5}`.

## 5. Functions (ids F…)

`<W>` is the narrow `MingyServices: ActorWorld + ContentWorld` of
`mingy_jongo.md` §5 (or one trait per module; 5-0 §3.5, amendment
2026-12-20); what it reaches is the stand-ins' list `BossWorld` +
`LightingWorld` + `PhysicsWorld` + `MingyViews` + `KindValue`
(`KindValue` is main's `ActorIds::kind_value`, `MingyViews` private views;
the light calls are services methods named as
`subsystems::effects::lights::LightServices` names them). F*n* ↔ C*n*;
all fixed.

| Id | Original | Rust item |
|---|---|---|
| F1 | `chevilmumbo_entrypoint_1` | `spell::info` |
| F2 | `func_8080300C` | `spell::burst` |
| F3 | `func_808030AC` | `spell::update` |
| F4 | `func_80803358` | `spell::on_remove` |
| F5 | `func_80803388` | `spell::first_update` |
| F6 | `func_808034C8` | `spell::on_message` |
| F7 | `func_808035A8` | `spell::draw` |
| F8 | `chevilmumbo_entrypoint_2` | `arena_prop::info` |
| F9 | `func_8080362C` | `arena_prop::enter_state` |
| F10 | `func_80803700` | `arena_prop::update` (helper `slide`, p) |
| F11 | `func_80803918` | `arena_prop::on_remove` (empty) |
| F12 | `func_80803920` | `arena_prop::first_update` |
| F13 | `func_8080395C` | `arena_prop::on_message` |
| F14 | `chevilmumbo_entrypoint_3` | `flash::info` |
| F15 | `func_8080398C` | `flash::draw` |
| F16 | `func_80803A24` | `flash::set_step` |
| F17 | `func_80803B28` | `flash::first_update` |
| F18 | `func_80803B50` | `flash::update` |
| F19 | `func_80803B48` | `flash::on_remove` (empty) |
| F20 | `func_80803C88` | `flash::on_message` |

20 originals, all ported.

## 6. The cut

Three files under `actors/bosses/mingy_jongo/` (`spell.rs`,
`arena_prop.rs`, `flash.rs`); one helper (`slide`).

## 7. Idioms

- **The spell's light lives in the nine id bits**: store and read through
  `kind_value` with the truncation (Q-5b5-15).
- **The flash sets its state bits without an animation** (5-0's state
  setter, not `play_animation`).
- **The flash's timer is nudged off exactly zero** (C16, step 4).

## 8. Names

`SpellMotion::{roll, turned, homing_time, turn_share}`; `spell::burst`;
`ArenaPropLocal::raised_at`; the prop's and the flash's states (all p).

## 9. For the specification and the adapter

The adapter maps the spell's `Motion` words (the anchor words as the
views), its ids bits; the prop's words 0..2 and bits 19, 16; the flash's
words 4, 5. Callback stubs: the flash's pre-draw by message.

## 10. Considered and rejected

- **The spell's light as a field of its own**: the oracle compares the
  ids bits (Q-5b5-15).
- **The prop's two moves as copies**: the same calls in the same order
  (O7), one helper.

## 11. Open questions (ids Q…)

- **Q-5b5-15 (against 4a's light list and 5-0's nine bits). The spell
  keeps its light id in nine bits.** An id above 511 loses its high bits
  and the spell then fades or frees another light. The light list's ids
  are small in practice. Recommendation: faithful (`LightId` from the
  truncated value; DEVIATIONS notes it); planned so.
  **Answered (2026-12-12, P1-13):** reproduce as planned: the light id
  keeps nine bits (`LightId` from the truncated value).

## 12. Checks

- [x] 20 functions; contract rows; [D] named.
- [x] Declarations compiled.
- [ ] Not checked: the [D] items' assembly; the ROM values.
