# Plan: `actors::npc::mole::{hill, body}` (from `overlays/ch/mole/hill.c`, `overlays/ch/mole/y.c`; decomp `dd255b2`)

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

Unit U2 of group 5c-1. The group's conventions, flag views, messages and
demand are in `jamjars.md` §0; this plan uses them and adds only its own.

## 1. Summary

The molehill (actor 0x247) stands at a spot, walks the player in front of
itself, spawns the mole's body (actor 0x18F) on demand and runs the shared
state number; Jamjars' lesson (U1) drives it through `set_mode`. The body
plays the animation of the same state number, reports finished animations
back to the hill, forwards the dialog messages to the spot, says the
goodbye line and plays the mole's music in state 5.

Shape: two K2 kind modules, `mole::hill` and `mole::body`, over one bundle
`MoleWorld` (K3/K4); the state number shared in `mole::state` (one
meaning, the hill forwards it verbatim: Q-5c1-11); the mode (presentation
23..20) as `MoleMode` [O2]; the hill's local word as `HillLocal`, its data
block 0 as `HillBlock { spot }` (R-local); the sound tables and the
body's framing row as `MoleData` in `Content::npc` (K6).

## 2. Contract

| Id | Original | Reads/writes | Calls | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C-M1 | hill `func_80800000` | r position, yaw | `player_within(position, 0x87)`; yaw to player; signed angle difference | none | answers 0/1 | – | – | bool | – |
| C-M2 | hill `func_80800088` | r lifecycle 20 | player sense position; yaw between points; signed normalise; clamp ±15; point 150 along; `main_player_retarget_walk` | none | – | – | – | – | – |
| C-M3 | hill `func_80800160` (update) | w lifecycle 19; r/w mode; r state, partner; r controller (+0x8C) | C-M2, C-M1, `main_player_reset_drone_walk`, C-M6, C-M7; `animation_id`, `has_passed`, `first_passed`, the controller's playback type; `play_one_shot` (three scripts) | none | – | – | mode 0, 1, 3, 4, 7 handled, others nothing | – | the step sound's flag (a local of the call) |
| C-M4 | hill `ep0` (deferred, words: the hill's marker) | w both partners | `spawn_at_actor(0x18F, hill)`, `copy_lighting_options(body, hill)`, C-M12 | the spawn's (4a C5) | **[D]** K&R: the marker reaches the resolver through the argument register; no return value | – | a live marker | a `DeferredHook` | the return register |
| C-M5 | hill `func_8080058C` | w lifecycle 20 | C-M1; as C-M2 for the point; drone walk: reset, byte 04 := 1, byte 05 := 1, on arrival (4a's notice hook, own marker), `walk_to(point, 300)` | none | – | – | – | – | – |
| C-M6 | hill `ep1` | w mode; w state bits (mode 7, no animation) | `defer(C-M4, own marker)` for 1, 3, 7; C-M5 for 1, 3; partner → C-M11 | none | – | – | any mode (stored as 4 bits) | – | – |
| C-M7 | hill `ep2` | r/w state, partner | `play_animation`; state 1 with partner: `mark_marker_for_deletion(partner)`, partner := none; partner → C-M12 | none | – | – | – | – | – |
| C-M8 | hill `ep3` | r state | – | none | 1 for 2, 4, 5, 6, 10, else 0 | – | – | bool | – |
| C-M9 | hill `ep4`, `ep5` | w/r data block 0 (the spot's marker) | – | none | the word holds a marker | – | – | `Option<MarkerId>` | – |
| C-M10 | hill `func_80800884`, `func_808009A0` (message) | r/w local word 4 (+0x28), behaviour 30; r behaviour 29 | 0x32 → C-M5; 0x1F → standard pre-draw, texture step (frame delta, clamp to [0, 8.49]), `texture_slot_of(model)`, `set_frame` of entries 0 and 1, `set_model_part(3, 2 or 1)` (`in_cutscene`) | the height converted to the frame (truncation, O9) | answers 1 handled / 0 | – | – | – | – |
| C-M11 | body `ep0` | w mode | – | none | – | – | – | – | – |
| C-M12 | body `ep1` | r/w state; w lifecycle 16 | leaving 5: `fade_track(0x3A, 0, 0x7D0)`, `stop_track_at_zero(0x3A)`; `play_animation`; 5: `fade_track(0x3A, -1, 0x7D0)`; 1 → invisible, else visible | none | – | – | – | – | – |
| C-M13 | body `func_80800000` (message) | r lifecycle 17 | 0x2E..0x30: `send_to_marker(hill.spot, …)`; 0x52: `set_shot_scaled(row, 1.0)` | none | the forwarded reply; 1 / 0 | – | – | – | – |
| C-M14 | body `func_808000AC` (draw) | r lifecycle 20, 19 | `set_model_part` 3..8; `set_standard_draw` | none | – | – | – | – | – |
| C-M15 | body `func_80800190` | w lifecycle 19 | the controller (**[D]**: called without the argument, the register still holds the actor), `animation_id`, `has_passed`, `is_stopped` | none | 1 done / 0 | – | – | bool | – |
| C-M16 | body `func_80800274` (update) | r mode, state, partner; w lifecycle 20, 19 | `update_expression(own marker)`; C-M15; `hill::set_mode(body, 0)` (**Q-5c1-10**); C-M7 on the hill; `start_dialog(own marker, 0xDBD, 4, position, 0x6F)`; `chance(…)`; sound cues by animation (`animation_timer`, `update_loop_sound`, `play_one_shot`, `play_one_shot_at`, `first_passed`) | none | – | – | – | – | the three copied time lists (locals) |
| C-M17 | body `func_8080088C`, `func_808008C0` | w scale; data block 1 | `release_expression(1)` if the block exists; `acquire_expression(1, 0x6F)`, `set_look_limits(0, 0)` | none | – | – | – | – | – |
| C-M18 | `chmolehill_entrypoint_6`, `chmoley_entrypoint_2` (descriptors) | – | – | – | the descriptors' words (ROM) | – | – | `ActorInfo<W>` (K2) | – |

## 3. State

Per actor: the state number (territory 15..10), the mode (presentation
23..20), lifecycle 20/19/17/16, behaviour 30/29, `partner`, `scale`; the
hill's local word 4 (`HillLocal::texture_height`, f32) and data block 0
(`HillBlock`); the body's data block 1 (the expression, 4a's type).
Static: `MoleData` (ROM, read-only).

## 4. Types

| Id | Rust | Notes |
|---|---|---|
| T-M1 | `mole::state` (`AnimationIndex` constants 1..11, 13) | `DOWN`, `RISING`, `SINKING_AFTER_GOODBYE`, `FIDGETING`, `TEACHING`, `GOODBYE`, `RISING_FOR_REPLY`, `SINKING`, `UP_FOR_REPLY`, `UP`, `WAVING_DOWN`, `HIDDEN` (provisional names, preferred) |
| T-M2 | `MoleMode(u8)` [O2] | `IDLE` 0, `WALK_IN_AND_RISE` 1, `GOODBYE_AFTER_ANIMATION` 2, `WALK_IN_FOR_REPLY` 3, `SINK` 4, `TEACH_AFTER_ANIMATION` 5, `UP_AFTER_ANIMATION` 6, `HIDE` 7 |
| T-M3 | `HillLocal { texture_height: f32 }` | R-local, local word 4; L1: words 0..3 `unknown_0x18`.. not touched |
| T-M4 | `HillBlock { spot: Option<MarkerId> }` | data block 0 (one word) |
| T-M5 | `MoleData { hill_sounds: [SoundScriptRef; 3], hill_step_times: Vec<f32>, body_sounds: [SoundScriptRef; 9], body_cue_times: [Vec<f32>; 3], body_framing: [f32; 4] }` | ROM; the time lists without their end mark (4a F31) |

## 5. Functions

| Id | Original(s) | Rust item | Kind | Contract row | fixed/preferred |
|---|---|---|---|---|---|
| F-M1 | hill `func_80800000` | `hill::player_at_viewing_spot` (private) | ported | C-M1 | preferred |
| F-M2 | hill `func_80800088`, `func_8080058C` | `hill::viewing_spot` (private, the repeated point), `hill::steer_walk`, `hill::start_forced_walk` | ported; the point repeated → one helper (§7) | C-M2, C-M5 | preferred |
| F-M3 | hill `func_80800160` | `hill::update` (hook) + private `hill_sound_cues` | ported | C-M3 | fixed |
| F-M4 | hill `ep0` | `hill::spawn_body(world, words)` (`DeferredHook<W>`) | ported | C-M4 | fixed |
| F-M5 | hill `ep1`, `ep2` | `hill::set_mode(world, actor, MoleMode)`, `hill::set_state(world, actor, AnimationIndex)` | ported | C-M6, C-M7 | fixed |
| F-M6 | hill `ep3` | `hill::mole_out(world, hill) -> bool` | ported | C-M8 | preferred |
| F-M7 | hill `ep4`, `ep5` | `hill::set_spot`, `hill::spot -> Option<MarkerId>` | ported | C-M9 | fixed |
| F-M8 | hill `func_80800884`, `func_808009A0` | private `hill::step_texture`; `hill::on_message` (hook) | ported | C-M10 | fixed |
| F-M9 | `chmolehill_entrypoint_6` | `hill::mole_hill_entry`, `mole_hill_info` | K2 | C-M18 | fixed |
| F-M10 | body `ep0`, `ep1` | `body::set_mode`, `body::set_state` | ported | C-M11, C-M12 | fixed |
| F-M11 | body `func_80800000`, `func_808000AC` | `body::on_message`, `body::draw` (hooks) | ported | C-M13, C-M14 | fixed |
| F-M12 | body `func_80800190`, `func_80800274` | private `body::animation_done`; `body::update` (hook) + private `body_sound_cues` | ported | C-M15, C-M16 | fixed |
| F-M13 | body `func_8080088C`, `func_808008C0` | `body::on_remove`, `body::first_update` (hooks) | ported | C-M17 | fixed |
| F-M14 | `chmoley_entrypoint_2` | `body::mole_body_entry`, `mole_body_info` | K2 | C-M18 | fixed |

13 + 9 = 22 functions. The alternative update (`func_80105834`), the
standard draw with message setup (`func_801018A4`) and the constructor
(`func_80107C2C`) are 4a's, named in the descriptors.

## 6. The cut

One plan, two modules: the hill and the body call each other's entry
points both ways and share the state number and the mode field. `mole.rs`
holds `state`, `MoleMode`, `MoleData` and the bundle; `hill.rs`, `body.rs`
the kinds; `spots` (U3) and `training` (U4) are siblings.

## 7. Idioms

- Read-call-write (K5) around every hill ↔ body call: each entry point
  takes the target's `ActorIndex` and resolves the partner itself
  (`partner` → `of_marker`), as the original does per call.
- The viewing-spot point is the same statements in C-M2 and C-M5: one
  private helper returning the point (PORTING_GUIDE §6.7).
- Sound cues: `match animation_id` with an arm per animation id and a
  do-nothing last arm; the step sound as a local bool as in the C.
- The mode-7 path writes the state number without `play_animation`
  (the original's direct field store): a `set_kind_state` write, kept.

## 8. Names

Animation ids, dialog 0xDBD, track 0x3A, actor ids 0x247 and 0x18F, the
expression model 0x6F and the radius 0x87 as module constants
(`MOLE_HILL`, `MOLE_BODY`, `GOODBYE_DIALOG`, `MOLE_TRACK`, …). Flag
views: hill `walk_started` (lifecycle 20), `ready` (19), `texture_rising`
(behaviour 30), `ability_known` (behaviour 29, D3); body `upper_parts`
(20), `lower_parts` (19, over `kind_latch_2`), `muted` (17, over 4a's
`lifecycle_bit_17`; P1-17, Q-5c1-3).

## 9. Spec & adapter

Equivalence by the actor-state comparison of 5-0 (the flag words, the
state, the partner, the local word, the deferred call queue, the drone
walk calls and the sound calls in order). Adapter: the data block 0 word
↔ `HillBlock` (0 ↔ `None`); the deferred hook's word ↔ the marker; the
time lists without the end mark; the reply of C-M13 as the forwarded
`i32`.

## 10. Considered and rejected

- Two state modules (hill and body): rejected, one number travels
  between them (Q-5c1-11 records the choice).
- Rewriting C-M16's `hill::set_mode(body, IDLE)` as two stores: rejected
  (Q-5c1-10, P1-13: the call is reproduced).
- Merging the two `ep4`/`ep5` accessors into a field on the hill's
  `HillLocal`: rejected, the original keeps the word in data block 0,
  which the descriptor sizes (R-local).

## 11. Open questions

- **Q-5c1-10** (C-M16, [G]): when the body's mode-driven animation ends,
  the body calls the hill's `set_mode` **with itself** and mode 0: the
  call writes the body's mode, then through the body's partner (the
  hill) the body's `set_mode` writes the hill's mode. The effect is "both
  modes 0", the evident intent. Options: (a) keep the call as written
  (`hill::set_mode(world, body, MoleMode::IDLE)`, valid because both
  kinds keep the mode in the same field); (b) two explicit stores.
  Recommendation (a), same calls in the same order; the plan assumes (a)
  with a comment at the call.
  **Answered (2026-12-12, P1-13):** (a): the crossed `set_mode` call is
  kept as written, with the comment at the call.
- **Q-5c1-11** (T-M1): one `mole::state` for both kinds (the hill forwards
  its number to the body verbatim, `ep0` and C-M7) versus a module per
  kind. Recommendation and assumption: one module; the animation tables
  stay per kind.
  **Answered (2026-12-12, P2-04):** one `mole::state` for both kinds; the
  animation tables stay per kind.

## 12. Checks

- Every mode and state of C-M3, C-M6, C-M7, C-M12 and C-M16, including
  the do-nothing arms and the mode-7 store without animation.
- C-M1's boundaries (radius band of 4a C4; the 5-degree band) and C-M2's
  ±15 clamp; C-M10's clamp at both ends and the frame truncation.
- C-M15 without a controller; C-M16's sound cues at each listed time and
  the loop-sound window ends (0.6, 0.7).
- C-M4 on a stale marker (4a's deferred-hook rule: panic) and the
  partners' cross-link; C-M7's deletion of the body on state 1.
- C-M13 with lifecycle 17 set (0) and each forwarded message's reply.
