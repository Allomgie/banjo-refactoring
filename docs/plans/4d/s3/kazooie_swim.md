# Plan: states::kazooie::swim, transformations::mumbo::states::swim (from bs/kaz/paddle.c, bs/mum/swim.c, decomp FORK)

## 1. Summary

Kazooie alone and Mumbo on the water's surface. Kazooie: the entry from above
(0x160), the idle (0x15D), the paddle (0x15E), a one-shot animation on B (0x15F),
the rest in water (0x65) and the drone in water (0x66). Mumbo: the entry (0xF4), the
idle (0xF0), the paddle (0xF1), the rest (0xF2) and the drone (0xF3). Both TUs keep
the "in water" set-up between states with the state trait 1, as `swim` does, around
their own session (Kazooie's per-state entry and exit of S4; Mumbo's session of T2,
reached through `TransformationsWorld::enter_mumbo_session`/`leave_mumbo_session`).

Q-4d-6 decision for this pair (about 60 percent copied): two modules, as §3.2 maps
them, with the copied parts written once. The entry's set-up and its frame (the same
code in both TUs, only the animation and the next states differ) become two helpers
with those as parameters; the paddle's speed (the same code) is one function; the
entry's exit is one function that Mumbo's entry exit calls before his session's end.
Mumbo's breath bubble is `swim`'s (the same code). The idle and paddle hooks differ
in what they spawn and where they go, so they stay apart (§10). Shape: two modules of
hooks, four session functions, five shared helpers, eleven getters.

## 2. Contract

| Id | Original/callers | Reads/writes | Calls | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | Kazooie's water session F1, F2 (every Kazooie hook but the entry's) | the state table (trait 1 of previous/next) | 4c-3 `previous_has`/`next_has`; gravity, terminal velocity (set and reset), `Stick::set_zone_max`, `Stick::set_three_zones`, `set_collision_mode`, `push_depths`/`pop_depths`; S4 `enter_kazooie_state`/`leave_kazooie_state` | none | the float literals are written as doubles in the C and passed through prototypes (no K&R word) | none | trait 1 (S3's `IN_WATER`, Q-4dS3-6) | – | – |
| C2 | Mumbo's water session M1, M2 (every Mumbo hook but the entry's) | the state table (trait 1) | T2 `enter_mumbo_session` (first, always) / `leave_mumbo_session` (last, always); the same set-up as C1 without the depths and without S4's calls; `Stick::set_three_zones_wide` | none | none | none | trait 1 | – | – |
| C3 | paddle speed F3 (both paddles) | – | `Stick::zone`, `zone_position`, `lerp`, `set_target_horizontal_speed` | none | none | none | – | – | the integer zero converted to 0.0 (`set_target_horizontal_speed` takes a float) |
| C4 | the entries F5 to F8, M3 | scratch floats[0] (+0x16C, T1) | `reset_fall_limits`, `set_collision_mode`; gravity, terminal velocity, rate 2.0, `cancel_held_jiggy_dance`, `height_above_water`, `remap_clamped`, the controller (reset, index, playback, duration, start, start), vertical speed, `set_modes`; per frame `player_own_position`, an emitter (spawn, velocity box, count 1), `max_f32`, `stable`, `in_water`, vertical speed | none | none | none | – | T1 | – |
| C5 | Kazooie's paddle, idle, one-shot F9 to F12, F4 | – | C1, `play_loop_smooth`/`play_once_smooth`, `set_update_mode`, duration range, speed scale, turn mode and bounded rate, `set_physics_mode`; `model_point` (beak, mouth) and F4's emitter; sounds (`play_voice_random_pitch`); `Stick::zone`; `in_water`; `wants` (first person); key B; `clamped` with key A; ripple (`spawn_player_ripple`) on masked frames with a draw; `force_camera(8)` / its clear | none | none | none | stick zones 0, 1 | – | – |
| C6 | Mumbo's idle and paddle M4, M5 | – | C2, the controller (reset, blend by previous state, index, duration or start, playback, start), `set_modes`, the bounded rate, ripple and `swim` F2 on masked frames with draws, `play_voice_random` at five points, splashes (`spawn_player_splash`) at two points, sounds, F3, `wants`, `clamped` with key A, `force_camera(8)` / its clear | none | none | none | stick zones 0, 1 | – | – |
| C7 | rest F13/M6, drone F14/M7 | – | C1 or C2; S1 `enter_rest`, `update_rest`, `leave_rest`, `state_after_rest` (Kazooie only); drone hooks; `looks_on_land` | none | none | none | – | – | – |
| C8 | getters F16/M9; thin hooks F15/M8 | – | 4c-3 `answer_interrupt`, S1 `drone_interrupt`, T2's interrupt answer (Q-4dS3-10) | none | none | none | `StateScript` | address (Q-4d-3) | – |

Exceptions: none (O6, O7).

## 3. State

| Id | Storage | Owner | Here |
|---|---|---|---|
| T1 | scratch +0x16C (4c-3 T30 floats[0]) in the two entry states | 4c-3 | view `sink_speed` (the vertical speed the entry lets rise to 0) |

No ROM table of its own (the getters' tables only).

## 4. Types

- **T1 [fixed O3]** `sink_speed` / `sink_speed_mut` views (+0x16C): set by the entry
  from the height above water, raised each frame while below 0.
- No new type. The state ids are `common.rs` constants (N1, N2). Looked for existing:
  4c-3 `decl.rs`, swim_underwater's views (other offsets), S4's Kazooie plans (no
  water state).

## 5. Functions

Declarations: `workers/p4d/s3/src/states/kazooie/swim.rs` (Kazooie, F) and
`workers/p4d/s3/src/mumbo_swim.rs` (Mumbo, M; the scratch crate keeps it flat, the
port's path is `actors/transformations/mumbo/states/swim.rs`). Hooks as fly.md §5.

| Id | Original(s) | Rust item | Kind | Contract row | |
|---|---|---|---|---|---|
| F1 | `func_80800000_bskazpaddle` | `leave_water` | session | C1 | fixed |
| F2 | `func_80800068_bskazpaddle` | `enter_water` | session | C1 | fixed |
| F3 | `func_80800100_bskazpaddle`, `func_808000B0_bsmumswim` | `set_paddle_speed` | helper; merged (the same code) | C3 | fixed |
| F4 | `func_808003F4_bskazpaddle` | `spawn_paddle_bubble(position)` | helper | C5 | fixed |
| F5 | `func_80800164_bskazpaddle` | `entry_exit` | hook; Mumbo's M3 exit calls it | C4 | fixed |
| F6 | (bodies of the two entry enters) | `begin_entry(animation)` | helper | C4 | preferred |
| F7 | (bodies of the two entry updates) | `entry_step(settled, on_land)` | helper | C4 | preferred |
| F8 | `80800190`, `808002A0` | `entry_enter` (F6), `entry_update` (F7: idle, state 0xBB) | hooks | C4 | fixed |
| F9 | `80800448`, `80800818` | `water_exit` | hook; merged (both only F1) | C1 | fixed |
| F10 | `80800468`, `80800518` | `paddle_enter`, `paddle_update` | hooks | C5 | fixed |
| F11 | `80800664`, `8080068C`, `8080070C` | `idle_exit`, `idle_enter`, `idle_update` | hooks | C5 | fixed |
| F12 | `80800838`, `80800894` | `one_shot_enter`, `one_shot_update` | hooks | C5 | fixed |
| F13 | `808008EC`, `80800914`, `8080093C` | `rest_exit`, `rest_enter`, `rest_update` | hooks | C7 | fixed |
| F14 | `80800990`, `808009B8`, `808009FC` | `drone_enter`, `drone_update`, `drone_exit` | hooks | C7 | fixed |
| F15 | (table entries) | `drone_interrupt`, `answer_interrupt_hook` | thin hooks | C8 | fixed |
| F16 | `bskazpaddle_entrypoint_0` to `_5` | `entry_hook`, `paddle_hook`, `idle_hook`, `one_shot_hook`, `rest_hook`, `drone_hook` | getters | C8 | fixed |
| – | `func_80800000_bsmumswim` | `swim` F2 `spawn_breath_bubble` | merged there (the same code) | C6 | fixed |
| M1 | `func_80800114_bsmumswim` | `enter_water` | session | C2 | fixed |
| M2 | `func_80800198_bsmumswim` | `leave_water` | session | C2 | fixed |
| M3 | `bsmumswim_entrypoint_0` to `_2` | `entry_exit` (F5, then the session's end), `entry_enter` (the session, then F6), `entry_update` (F7: idle 0xF0, state 0xE5) | hooks | C4 | fixed |
| M4 | `80800498`, `8080056C`, `80800714` | `idle_enter`, `idle_update`, `idle_exit` | hooks | C6 | fixed |
| M5 | `80800750`, `80800870`, `808009A0` | `paddle_enter`, `paddle_update`, `paddle_exit` | hooks | C6 | fixed |
| M6 | `808009D4`, `808009FC`, `80800A24` | `rest_exit`, `rest_enter`, `rest_update` | hooks | C7 | fixed |
| M7 | `80800A70`, `80800A98`, `80800ADC` | `drone_enter`, `drone_update`, `drone_exit` | hooks | C7 | fixed |
| M8 | (table entry `_bsmum_entrypoint_0`) | `mumbo_interrupt` | thin hook of `TransformationsWorld::answer_mumbo_interrupt` | C8 | fixed (Q-4dS3-10, P3-02) |
| M9 | `bsmumswim_entrypoint_3` to `_7` | `entry_hook`, `idle_hook`, `paddle_hook`, `rest_hook`, `drone_hook` | getters | C8 | fixed |

Count: 52 originals (28 Kazooie, 24 Mumbo). Merged: 1 inside the Kazooie TU (F9),
1 across the unit's TUs (F3), 1 into `swim` (the breath bubble). 49 planned here;
none split, deferred or dropped. New helpers: F6, F7. Interrupt arms: Kazooie's
states 4c-3's default answer, the drones S1's, Mumbo's states T2's (M8).

One-line contracts:
- F6: gravity 0, a terminal speed, collision 3, rate 2, the held dance cancelled,
  the height above water read, the given animation started from a fixed point, T1
  from the height (remapped and clamped), the vertical speed set to T1, the modes.
- F7, in order: a bubble emitter above the player, T1 raised towards 0 while below 0
  (and the vertical speed set to it); then the next state by stable (`settled`), out
  of water (`on_land`), vertical speed not below 0 (`settled`): the last that holds
  wins.
- F10 update, in order: bubbles at the beak and the mouth, two strokes' sounds, F3;
  then stick zone 0 (idle), out of water (0xBB), B (one-shot), clamped with A
  (0xBD).
- F11 update: the ripple on masked frames with a draw; then zone 1 (paddle), out of
  water, first person (the drone's look), B (one-shot), clamped with A.
- M4 update: the ripple and the breath bubble on masked frames, each with its own
  draw; the voice at five points; then zone 1 (paddle), out of water (0xE5), first
  person, clamped with A (0xE8).
- M5 enter: the blend 0.8 after the idle, else 0.2; M4 enter: the blend 0.8 only
  after the paddle.
- F13 update: at the rest's end S1's `state_after_rest`; M6 update: the idle.

## 6. The cut

Two files, `actors/player/states/kazooie/swim.rs` (F) and
`actors/transformations/mumbo/states/swim.rs` (M), the second using F3, F5, F6, F7
from the first. No function over 40 lines (F10 update is the longest).

## 7. Idioms

- Kazooie's float literals are double constants in the C (no `f` suffix), passed
  through prototypes: the callees receive floats; the same values as Mumbo's.
- Kazooie's B in the idle is the key number of the paddle's `BUTTON_B`: one key.
- The entry's two hooks of Mumbo are table entries named like getters
  (`bsmumswim_entrypoint_0` to `_2`, linked as `_bsmumswim_…`): hooks, aliases kept.
- No K&R call in either TU.

## 8. Names

| Id | Original | Rust |
|---|---|---|
| N1 | Kazooie 0x15D, 0x15E, 0x15F, 0x160, 0x65, 0x66 | `KAZOOIE_SWIM_IDLE`, `_PADDLE`, `_ONE_SHOT`, `_ENTRY`, `_REST`, `_DRONE` (`common.rs`) |
| N2 | Mumbo 0xF0 to 0xF4 | `MUMBO_SWIM_IDLE`, `_PADDLE`, `_REST`, `_DRONE`, `_ENTRY` (`common.rs`) |
| N3 | foreign 0xBB, 0xBD, 0xE5, 0xE8 | S4's Kazooie walk and jump, T2's Mumbo walk and jump (the owners' names) |
| N4 | `unk16C` | `sink_speed` |
| N5 | `_bsmum_entrypoint_0` | Mumbo's interrupt answer (T2; Q-4dS3-10) |

## 9. For the specification and the adapter

- **Thresholds:** stick zones 0 and 1; T1 below 0; vertical speed not below 0;
  animation points 0.2, 0.7 (sounds), 0.38, 0.88 (Mumbo's splashes), 0.01, 0.2, 0.4,
  0.6, 0.8 (Mumbo's voice), 0.9 (the one-shot's end); the frame mask 7 equal to 0;
  draws `< 0.5`.
- **Random draws, in order:** Kazooie's idle: one per masked frame (the ripple).
  Mumbo's idle: per masked frame, the ripple's, then the breath bubble's, then
  `swim` F2's own (only when water was found). The voices' pitch draws are 4c-5's.
- **Stop points:** none.
- **Adapter:** T1 at +0x16C.
- **DEVIATIONS:** none.

## 10. Considered and rejected

- **One parameterised module for both TUs** (as `fly`): the idle and paddle hooks
  differ in what they spawn (bubbles at two points against splashes and voices), in
  their keys (B only for Kazooie) and in their animation set-up (a smooth loop
  against controller calls with blends); a profile would carry more switches than
  shared code. Rejected; the copied parts are shared helpers instead.
- **Keeping Mumbo's copy of the breath bubble and of the paddle speed**: the same
  code; two copies would drift. Rejected.
- **Merging Kazooie's water session with `swim`'s**: Kazooie's adds S4's state
  entry and exit and the depth stack, and has no backpack pose. Rejected.

## 11. Open questions

- **Q-4dS3-10 (demand on T2 and the interface).** Mumbo's states answer interrupts
  with `_bsmum_entrypoint_0`, which neither the interface (§5.2) nor a T2 plan lists.
  Options: (a) T2 adds `TransformationsWorld::answer_mumbo_interrupt(player)` (by
  R-up), and M8 is its thin hook; (b) S3 reads the answer from T2's getter table.
  Recommendation: (a). Assumption: (a), the name provisional.
  **Settled (2026-11-18, P3-02):** T2 accepted (a): T2 adds
  `TransformationsWorld::answer_mumbo_interrupt(player)`, which forwards to T2's
  `mumbo_interrupt`, and M8 is its thin hook.

Q-4dS3-6 applies to trait 1 (answered by P1-06; trait 1 is `IN_WATER` (P)).

## 12. Checks

- [x] The C of all 52 functions read in full; each once in §5.
- [x] Contract complete; stop points and wraps filled.
- [x] Thresholds and draws §9.
- [x] No table pointer of its own.
- [x] Closed sets: stick zones (4c-2's), state ids (constants).
- [x] No `&mut` output.
- [x] No duplicate type.
- [x] One representation per concept (T1 one view).
- [x] No function over 80 lines; no signature over seven parameters.
- [x] Repeated blocks: F3, F6, F7, F9, the bubble; O7 checked (the entry's order is
  the same in both TUs).
- [x] Glossary; no placeholder name (the one-shot named by its behaviour).
- [x] No initialised data of its own besides the getters' tables.
- [x] No body, formula or quoted C.
- [x] Decisions with ids; rejected forms.
- [x] Questions with options and a recommendation.
- [x] Declarations compile.
