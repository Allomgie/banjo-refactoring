# Plan: player::states::swim (from bs/swim.c, decomp FORK)

## 1. Summary

Banjo and Kazooie on the water's surface: treading water (SWIM 0x2D), paddling
(0x2E), resting in water (0x77) and the drone in water (0x96). The states share the
"in water" set-up (gravity, terminal velocity, the stick's zones, the collision mode,
the backpack pose), kept between states that carry the state trait 1. Treading cycles
through a ROM table of ten animations. Shape: one module of hooks and helpers, four
getters; the rest and the drone wrap S1's shared states.

## 2. Contract

| Id | Original/callers | Reads/writes | Calls | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | F5, F6 (every hook's water set-up) | the state table (trait 1 of previous/next) | 4c-3 `previous_has`/`next_has`; gravity, terminal velocity, `Stick::set_zone_max`/`reset_zones`, `set_collision_mode`, `apart_and_backpack_free`, `set_backpack_pose` | none | F5's K&R words are floats (§7) | none | trait a literal | – | – |
| C2 | F1 (tread, paddle) | – | `is_split_up` | none | none | none | – | – | the `| 0` |
| C3 | F2 (tread) | – | `water_found`, `Rng::next_unit`, `model_point` (mouth or beak), 4b `spawn_player_air_bubbles`, emitter velocity box and spawn | none | none | none | – | – | – |
| C4 | F3 (tread) | +0x15C (T2) | the tread table T1; controller index, timer, start | none | none | the index restarts at 10 (unsigned compare) | index 0 to 9 [O5: own counter] | T1 load | – |
| C5 | tread F7 | +0x15C; the dive cooldown | `previous`, `state_has(.., UNDERWATER)`, `air_fraction`, sounds, controller, `set_modes`, rates, `force_camera(8)`; S1 none; `request_drone(Look)`, `wants(Dive)`, `wants(EnterFirstPerson)`, `clamped`, flags 6, 0x14 | none (the volume's float-to-int conversion is in range: §9) | none | none | – | – | – |
| C6 | paddle F4, F8 | – | splashes (4b `spawn_player_splash`), sounds, `Stick::zone`/`zone_position`, `lerp`, collision `contact`, `can_dive`, `contact_normal`, `water_height`, `Position::y`, `TurnControl::set_mode`, `set_physics_mode(2)` | none | none | none | – | – | – |
| C7 | rest F9, drone F10, getters F12 | – | S1 `enter_rest`, `update_rest`, `leave_rest`, `state_after_rest`, drone hooks; `looks_on_land` | none | none | none | `StateScript` | address (Q-4d-3) | – |

Exceptions: none (O6, O7).

## 3. State

| Id | Storage | Owner | Here |
|---|---|---|---|
| T1 | the tread table (ROM, 10 halfwords) | S3 (content of `bs/swim.c`) | `TreadAnimations`, the field `tread_animations` of the states root's `StateTables` (Q-4dS3-7, P1-03) |
| T2 | scratch +0x15C (4c-3 T30 words[0]) | 4c-3 | view `tread_index` |

## 4. Types

- **T1 [fixed O14]** `TreadAnimations([i16; 10])` (alias `D_80800B90_bsswim`): ROM
  content; held as `StateTables::tread_animations` (the one block of the 4d families'
  ROM tables, owned by the root `actors::player::states`, loaded by `bt_game`'s loader;
  `s1/drone.md` T11), read through `StateTablesWorld::state_tables` (Q-4dS3-7, P1-03).
- **T2 [fixed O3, O5]** `tread_index` view (+0x15C): 0 at the tread's start, stepped
  by F3, back to 0 at 10.
- **N2 (to 4c-3)** `StateTraits::IN_WATER` (1), `UNDERWATER` (2) (P), declared in
  `swim.rs` as proposals.
Looked for existing: 4c-3 `decl.rs` (traits 0x8, 0x40, 0x200, 0x400, 0x4000 only),
4c-5 `EffectsData` (no swim table).

## 5. Functions

Declarations: `workers/p4d/s3/src/states/swim.rs`. Hooks as fly.md §5.

| Id | Original(s) | Rust item | Kind | Contract row | |
|---|---|---|---|---|---|
| F1 | `func_80800000_bsswim` | `dive_state -> PlayerStateId` | helper | C2 | fixed |
| F2 | `func_80800030_bsswim` (and Mumbo's `func_80800000_bsmumswim`, the same code: kazooie_swim.md) | `spawn_breath_bubble` | helper | C3 | fixed |
| F3 | `func_808000E0_bsswim` | `step_tread_animation` | helper | C4 | fixed |
| F4 | `func_80800178_bsswim` | `set_paddle_speed` | helper | C6 | fixed |
| F5 | `func_808001DC_bsswim` | `enter_water` | session | C1 | fixed |
| F6 | `func_80800270_bsswim` | `leave_water` | session | C1 | fixed |
| F7 | `808002E0`, `808004C4`, `80800688` | `tread_enter`, `tread_update`, `tread_exit` | hooks | C5 | fixed |
| F8 | `808006C4`, `808007F8`, `808009F0` | `paddle_enter`, `paddle_update`, `paddle_exit` | hooks | C6 | fixed |
| F9 | `80800A24`, `80800A4C`, `80800A74` | `swim_rest_exit`, `_enter`, `_update` | hooks | C7 | fixed |
| F10 | `80800AC8`, `80800AF0`, `80800B34` | `swim_drone_enter`, `_update`, `_exit` | hooks | C7 | fixed |
| F11 | (table entries) | `swim_drone_interrupt`, `answer_interrupt_hook` | thin hooks | C7 | fixed |
| F12 | `bsswim_entrypoint_0` to `_3` | `tread_hook`, `paddle_hook`, `swim_rest_hook`, `swim_drone_hook` | getters | C7 | fixed |

Count: 22 originals, 22 planned; none merged, split, deferred or dropped. Interrupt
arms: the default answer, the drone S1's.

One-line contracts:
- F7 enter: the water set-up first; the blend 0.8 after the plunge, else 0.5; coming
  from under water: the surfacing sound (at full volume after drowning, else by the
  air left; none after the plunge) and the dive cooldown armed; the tread animation
  kept (only its duration set) when it already runs and the previous state was not
  the plunge.
- F7 update, in order: ripple, bubble, the voice, the tread step; then the next
  state by stick zone 1 (paddle), out of water (state 1), first person (the drone's
  look), dive (F1), clamped with A (JUMP), the time-up flags (state 0xD): the last
  that holds wins.
- F8 update: the dive by contact needs a contact, `can_dive`, a normal below -0.7 in
  y and more than 90 between the water's height and the player.

## 6. The cut

One file, `actors/player/states/swim.rs`. No function over 50 lines; no repeated
block (the rest and drone wrappers are one line each).

## 7. Idioms

- K&R: F1 is declared without parameters and calls `is_split_up` without arguments;
  the callers pass the player, which stays in `$a0`. `paddle_exit`, `tread_exit`,
  the rest and drone hooks call F5, F6, `leave_rest`, `update_rest`,
  `drone_exit` without arguments as their first call. Rust passes the player [D].
- F5's arguments are float bit patterns (gravity, terminal velocity, two zone
  limits) in integer registers: the callee reads floats.
- F6 is declared `int` with no `return`: no caller reads a result. Rust: `()`.

## 8. Names

| Id | Original | Rust |
|---|---|---|
| N1 | states 0x2E, 0x77, 0x96 | `SWIM_PADDLE`, `SWIM_REST`, `SWIM_DRONE` (`common.rs`); 0x2D is 4c-3's `SWIM` |
| N2 | traits 1, 2 | `StateTraits::IN_WATER`, `UNDERWATER` (P, to 4c-3) |
| N3 | foreign states 1, 5, 0xD, 0x30, 0x4C, 0x54, 0x6D | the owners' names (S1/S2 for 1 and 0xD; 4c-3 `JUMP`, `DROWN`; S3's `DIVE`, `DIVE_PLUNGE`, `BANJO_DIVE`) |
| N4 | `unk15C` | `tread_index` |
| N5 | flags 6, 0x14 | 4c-3's `TIME_UP_PENDING`, `TIME_UP_AGAIN_PENDING` |

## 9. For the specification and the adapter

- **Thresholds:** random `> 0.5` picks the mouth (equal: the beak); tread's two
  draws `< 0.5`; the frame mask 7 equal to 0. Paddle: normal y `< -0.7`, height
  difference `> 90`; stick zone 0 and 1. Animation points 0.01, 0.4348 (tread),
  0.2, 0.38, 0.7, 0.88 (paddle).
- **Random draws, in order:** tread update draws only on frames whose mask is 0:
  first the ripple's, then the bubble's, then F2's own (only when water was found).
- **The volume conversion:** the clamped remap of the air left lies within 8000 to
  30000, so the float-to-int conversion is exact truncation in both (no stop).
- **Adapter:** T2 at +0x15C; T1 loaded from the overlay's data into
  `StateTables::tread_animations` (Q-4dS3-7, P1-03).
- **DEVIATIONS [D]:** the K&R calls of §7.

## 10. Considered and rejected

- **The tread table as a Rust `const`**: initialised data is ROM content (R-1.10).
  Rejected.
- **The tread table as a field of 4c's `Players`** (Q-4dS3-7 (a)): rejected by P1-03
  (the states root owns the families' tables).
- **Merging the four drone and rest wrappers with other families'**: they wrap the
  water set-up of this TU, not the session of another. Rejected.

## 11. Open questions

- **Q-4dS3-6 (demand on 4c-3; conflict with S4).** Name the state traits 1, 2 and
  4 (`IN_WATER`, `UNDERWATER`, `HIDDEN_FROM_ACTORS`). S4's talon_torpedo.md N3
  proposes `TALON_TORPEDO` for trait 2; S3 reads trait 2 on any state the tread is
  entered from under water, and 4c-5's sounds test it on the current state, so the
  bit marks more than the torpedo. Options: (a) `UNDERWATER`; (b) S4's name.
  Recommendation: (a) (P); 4c-3 decides.
  **Answered (2026-11-18, P1-06):** (a), trait 2 is `UNDERWATER`; S4's `TALON_TORPEDO`
  yields. `IN_WATER` and `HIDDEN_FROM_ACTORS` go into 4c-3's `StateTraits` as (P)
  (P1-05).
- **Q-4dS3-7 (demand on 4c and S1, placement of ROM tables).** Where the 4d
  families' ROM tables live (the tread animations here; Kazooie's and Mumbo's swim
  have none). Options: (a) a field of `Players` loaded by `bt_game`'s loader, as
  4c-5's `Players::effects: EffectsData`; (b) a `StatesData` block of 4d's own,
  loaded the same way. Recommendation: (b), one block for all 4d state tables,
  with this table as its first field. Assumption: (b).
  **Answered (2026-11-18, P1-03):** S1's (a), which is this plan's (b) under S1's name: one
  `StateTables` block owned by the root `actors::player::states`, loaded by `bt_game`'s
  loader, read through `StateTablesWorld`, one field per family; S3's `StatesData` is
  that block, and the tread table is its field `tread_animations` (T1).

## 12. Checks

- [x] The C of all 22 functions read in full; each once in §5.
- [x] Contract complete; stop points and wraps filled.
- [x] Thresholds, draws, the conversion §9.
- [x] Table pointer: T1 (O14).
- [x] Closed sets: T2 (O5), traits (O2 constants).
- [x] No `&mut` output.
- [x] No duplicate type (4c-3 `decl.rs`, 4c-5 effects).
- [x] One representation per concept.
- [x] No function over 80 lines; no signature over seven parameters.
- [x] No repeated block.
- [x] Glossary; no placeholder name.
- [x] Initialised data named (T1), no values.
- [x] No body, formula or quoted C.
- [x] Decisions with ids; rejected forms.
- [x] Questions with options and a recommendation.
- [x] Declarations compile.
