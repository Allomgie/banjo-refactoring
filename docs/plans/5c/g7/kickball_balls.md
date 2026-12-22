# Plan: `kickball::{ball, mayan::ball, colosseum::ball}` (from `ch/stoneballcontrol.c`, `ch/collballcontrol.c`: the balls; decomp `dd255b2`)

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

> **Plan check 5c-7 (2026-12-22):** aligned to main `29b3c97`; §2 names every original in full. This unit ports 50 originals (its 51 mapping rows less the Mayan blast, which `kickball_controllers.md` declares; §0.1 of `kickball.md`). It is the last of the group (D-W5-93); it fills `ball::states` if the kickers added the stub, and moves its 24 shared rows to `kickball::ball` (§11, Q-PC7-2..4). Main's names: §5 and §0.7 of `kickball.md`. Record: `claude-workspace/wave5/coord/plancheck/PC_5c-7.md`.

Group 5c-7, unit 3 of 4. The group's conventions, flag views, messages,
the twins' comparison and the demand are §0 of `kickball.md`.

## 1. Summary

The three ball kinds of each game (scoring, penalty, bursting; the
Colosseum's scoring and penalty balls also come big, lifecycle bit 19):
a ball rises out of the floor, lies loose until the nearest free slot
picks it up, is carried by a player (attached, the attach events kick or
drop it) or a kicker, rolls when kicked, bumps other balls, players and
kickers, and scores, bursts or fades at a goal or a wall. 51 originals:
24 rows are the 12 functions of the shared `kickball::ball` (§0.2), the
Mayan blast's row is `controller::blast` (`kickball_controllers.md`
C-F12), 20 are each game's own (10 + 10), 6 descriptors. The draw of all
six kinds is `kickball::draw_ball` (`kickball.md` F2).

## 2. Contract table

Shared (`kickball::ball`, R-param over `&KickballGame`):

| C | Original | Reads / writes | Calls | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `func_80801944_chstoneballcontrol` / `func_80801764_chcollballcontrol` (state change) | r state, holder, kind; w phase, step | leaving `CARRIED`: a player holder → `detach(slot, marker)`, F13; `ROLLING` → `CARRIED` of a bursting ball: phase 20, step 2, `start_fade_out_and_delete`, B-F4, the new state `SINKING`; `start_animation(new)`; `OUT` → B-F4, fade, `EffectsWorld::spawn_debris` (was `spawn_dust_cloud`), B-F5 by kind (scoring 1, penalty 2) | none | – | – | states 0 to 6 | – | – |
| C2 | `func_80801B00_chstoneballcontrol` / `func_80801920_chcollballcontrol` | w holder `NO_HOLDER`, charge, cooldown, speed 0 | – | none | – | – | – | – | – |
| C3 | `func_80802418_chstoneballcontrol` / `func_808020F4_chcollballcontrol` (sinking) | r/w y, alpha, scale | y −5; alpha := `(alpha as f32 × 0.7)` as `u32` then `u8`; scale × 0.95 | the float-to-`u32` (`truncate_to_u32`) | the alpha byte | – | – | – | – |
| C4 | `func_808024F8_chstoneballcontrol` / `func_808021D4_chcollballcontrol` (burst) | r kind, partner | bursting only: B-F7 at the ball, B-F9, `play_one_shot(burst record)`, fade, B-F1(`SINKING`), `controller::blast(controller, position)` | the speed's compare only | – | – | – | – | – |
| C5 | `func_80802588_chstoneballcontrol` / `func_80802264_chcollballcontrol` | – | `ParticleWorld::run_particle_script(…, position, 1, record)` (was `emitter_from_script`), the asset type `set_emitter_asset_type_from(emitter, variant 1 ? first : second)` (`func_800BA670`, services method; was `set_emitter_asset`), `ParticleWorld::spawn_particles(emitter, 10)` (was `release_emitter(10)`), `kit::audio::play_one_shot(record)` | none | – | – | variants 1, 2 | – | – |
| C6 | `func_80802614_chstoneballcontrol` / `func_808022F0_chcollballcontrol` [D: K&R] | – | `ParticleWorld::create_from_script(at, 1, 2, record)` | none | – | – | – | – | – |
| C7 | `func_80802648_chstoneballcontrol` / `func_80802324_chcollballcontrol` | – | `create_from_script` twice (10, 5) | none | – | – | – | – | – |
| C8 | `func_80802C30_chstoneballcontrol` / `func_80802764_chcollballcontrol` (contacts) | r the markers around | `GridWorld::cubes_around(position)` with `CubeProps::in_range` (was `markers_around(position, false)`) in order: the game's ball markers (not itself) → the game's bump-ball; marker kind 0 (a player) → bump-player(slot from the marker's player bits); the game's kicker marker → bump-kicker | none | the marker's kind field | – | – | the bumps as `fn` arguments (I1) | – |
| C9 | `func_80802F14_chstoneballcontrol` / `func_80802A50_chcollballcontrol` (release) | r/w holder, cooldown | holder set: player → `detach`; F13; holder `NO_HOLDER`; cooldown the code's "never" (1e7) | none | – | – | – | – | – |
| C10 | `chstoneballcontrol_entrypoint_1`, `chcollballcontrol_entrypoint_1` (both; attach hook) | r the ball by marker | event 3 → B-F1(`LOOSE`); event 1 → charge := frame time × value, the game's kick | none | – | – | events 1, 3; others nothing | the hook's four arguments (I17) | – |
| C11 | `func_80803148_chstoneballcontrol` / `func_80802CE0_chcollballcontrol` (pick-up) | r controller state, cooldown, slots, positions; w holder, cooldown, speed | in `PLAYING` or `FREE_PLAY`, cooldown 0 or `LOOSE`: per slot below the count but the holder, not holding: a player that `PlayerWorld::is_stable` and a Stony (`transformation_of`) within the reach → its distance; a kicker → its distance; the least (ROM start distances); release the old holder; holder, cooldown 1.5; player → `PlayerAttach::attach(id, the game's hook)` (`AttachHook<W>`); kicker → its kick request off; F12 with the kind; B-F1(`CARRIED`); speed 0 | none | – | – | – | – | – |
| C12 | `func_8080367C_chstoneballcontrol` / `func_80803208_chcollballcontrol` (on-remove) | – | B-F1(`GONE`) | none | – | – | – | – | – |

Mayan (`kickball::mayan::ball`) and Colosseum (`kickball::colosseum::ball`):

| C | Original | Reads / writes | Calls | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C13 | `func_80800DB4_chstoneballcontrol` (Mayan; mapping target `mayan::ball`) | → `controller::blast` | – | – | – | – | – | – | – |
| C14 | `func_80801B44_chstoneballcontrol` / `func_80801964_chcollballcontrol` (first update) | w behaviour bit 17 (`set_in_snapshot(false)`), scale, rotation x/z, block 0; Colosseum: big → phase 20, step 8; alpha 0 | `markers::set_collidable(world, ball, true)`, `next_float_in(0, 45)` twice, B-F2; y below the floor (Mayan: the temple's own depth) | none | – | – | – | – | – |
| C15 | `func_80801BE0_chstoneballcontrol` / `func_80801A20_chcollballcontrol` (update) | everything of the ball | Mayan first: not a Stony (`main_player_has_transformation_in`) → `PlayerWorld::push_main_player_out_of_sphere(position, 0, 25)`; by state: `RISING` up by 5 to the floor (the Mayan's temple floor), alpha +15 below 240 then `LOOSE` and 255; `LOOSE` B-F11, B-F8, the goal test; `CARRIED` follow the holder (a player: position, yaw, the offset, the speed from `PartyWorld::velocity_of` (D2); a kicker: its position, yaw), dust (`spawn_debris`) when moved far and `next_unit` below 0.1, the cooldown step, B-F11, a kicker with its kick request → the game's kick, its timer 0, request off; the goal test; `ROLLING` B-F8, the step along the yaw, the speed's decay, a bursting ball slow → phase, step; stopped → B-F1(`LOOSE`), B-F4; B-F11, dust, the goal test; `SINKING` B-F3; `OUT` speed −15, fade; then the roll's tilt from the speed (`sin_cos_degrees`, `SinCos`); a bursting (Colosseum: and big) ball's phase; sparkles when drawn and `next_unit` below 0.1; the contact cooldown | the alpha's float-to-`u32` (twice, `truncate_to_u32`) | the alpha byte | – | – | – | – |
| C16 | `func_808023AC_chstoneballcontrol` / `func_808020B0_chcollballcontrol` [Colosseum D: the goal side's actor passed in the register] | w y | the goal side; y the floor (Mayan: the temple's); a side → the game's at-goal | none | – | – | – | the [D] call passes the ball explicitly (PORTING_GUIDE §6.5) | – |
| C17 | `func_808026A0_chstoneballcontrol` / `func_8080237C_chcollballcontrol` [Colosseum D: K&R, reads the actor as a float array] | r position | Mayan temple: four edges, the six ROM points within 100 → side 1, else none; both: ±675 per axis → 2, 0, 3, 1, else none | none | – | – | – | – | – |
| C18 | `func_8080282C_chstoneballcontrol` / `func_808023FC_chcollballcontrol` (at goal) | r/w position, speed, state | per side: inside the mouth (±183): not `SINKING` and past 720 → the game's score; past 801 → at 846, speed 0; outside: at 720, speed 0, B-F1(`OUT`); Mayan temple: outside the box → speed 0, `OUT` | none | – | – | sides 0 to 3 | – | – |
| C19 | `func_80802D9C_chstoneballcontrol` / `func_808028D0_chcollballcontrol` (bump ball) | r/w both positions, contact cooldown | F15 at 60; when apart and cooldown ≤ 0: Mayan `SoundWorld::play_packed_positional_sound(sound, position, range)` (was `play_packed_at`), Colosseum `kit::audio::play_one_shot(record)`; cooldown 0.75 | none | the packed sound | – | – | – | – |
| C20 | `func_80802E30_chstoneballcontrol` / `func_80802964_chcollballcontrol` (bump player) | r state, the player's holding | not `CARRIED` and the slot holds a ball → F15(player's position, ball, 60; Colosseum the code's 63) | none | – | – | slot 0 to 3 | – | – |
| C21 | `func_80802EA0_chstoneballcontrol` / `func_808029D8_chcollballcontrol` (bump kicker) | as C20 with the kicker's slot (`kicker::slot_of`) and position | | none | – | – | – | – | – |
| C22 | `func_80802FBC_chstoneballcontrol` / `func_80802AF8_chcollballcontrol` (score) | r kind, the ROM team of the goal | B-F9; F11(team, event by kind; Colosseum big: 5 or 4); state `SINKING` (raw); fade | none | – | – | goal 0 to 3 [O5: the ROM row] | – | – |
| C23 | `func_80803538_chstoneballcontrol` / `func_808030D0_chcollballcontrol` (kick) | r holder; w yaw, speed, holder, cooldown, state | a player: its yaw, speed `remap_clamped(charge, 0, 1, 450, 900)`, `detach`, F13; a kicker: its yaw, speed from its timer (8 to 16), its timer 0, F13; state `ROLLING` (raw); `NO_HOLDER`; cooldown 0; the sound (Mayan packed, Colosseum record) | none | – | – | – | – | – |
| C24 to C29 | `chstoneballcontrol_entrypoint_2`, `chcollballcontrol_entrypoint_2`, `chstoneballcontrol_entrypoint_3`, `chcollballcontrol_entrypoint_3`, `chstoneballcontrol_entrypoint_4`, `chcollballcontrol_entrypoint_4` (both) | – | descriptors (K2): update C15, alternative `follow_path`, draw `draw_ball`, on-remove C12's hook, first update C14, spawn hook | – | – | – | – | registry rows | – |

## 3. State

A ball's data block 0 is `BallState` (T-B1: pick-up cooldown, kick
charge, the model point, phase and step, contact cooldown, holder);
the local block is `Motion` (its speed); `target_pitch` holds the
squared carry speed, `target_yaw` the roll's yaw. No `Content` state.

## 4. Types

`ball::states` (T-B2 [fixed, Q-5-9]: `GONE` 0, `LOOSE` 1, `CARRIED` 2,
`ROLLING` 3, `SINKING` 4, `RISING` 5, `OUT` 6); `BallState` (T-B1
[fixed, R-block]); `NO_HOLDER` (the holder byte's none); the Colosseum's
`big()` view of bit 19 (`kind_latch_2`, P1-17; Q-5c7-4).

## 5. Functions

| F | Original | Rust | Status | C | Decision |
|---|---|---|---|---|---|
| B-F1 | `func_80801944_chstoneballcontrol`, `func_80801764_chcollballcontrol` | `ball::set_state` | merged (R-param) | C1 | preferred (Q-5c7-1) |
| B-F2 | `func_80801B00_…`, `func_80801920_…` | `ball::reset` | merged | C2 | fixed |
| B-F3 | `func_80802418_…`, `func_808020F4_…` | `ball::sink_step` | merged | C3 | fixed |
| B-F4 | `func_808024F8_…`, `func_808021D4_…` | `ball::burst` | merged (R-param) | C4 | preferred |
| B-F5 | `func_80802588_…`, `func_80802264_…` | `ball::out_emitter` | merged | C5 | fixed |
| B-F6 | `func_80802614_…`, `func_808022F0_…` | `ball::sparkle` | merged | C6 | fixed |
| B-F7 | `func_80802648_…`, `func_80802324_…` | `ball::burst_sparkles` | merged | C7 | fixed |
| B-F8 | `func_80802C30_…`, `func_80802764_…` | `ball::collide` | merged (R-param) | C8 | preferred |
| B-F9 | `func_80802F14_…`, `func_80802A50_…` | `ball::release` | merged | C9 | fixed |
| B-F10 | `chstoneballcontrol_entrypoint_1`, `chcollballcontrol_entrypoint_1` | `ball::on_attach_event` (+ per-game hooks) | merged | C10 | fixed |
| B-F11 | `func_80803148_…`, `func_80802CE0_…` | `ball::pick_up` | merged (R-param) | C11 | preferred |
| B-F12 | `func_8080367C_…`, `func_80803208_…` | `ball::on_remove` (+ per-game hooks) | merged | C12 | fixed |
| – | `func_80800DB4_chstoneballcontrol` | `controller::blast` | merged (`kickball_controllers.md` C-F12) | C13 | fixed |
| MB-F1, CB-F1 | `func_80801B44_…`, `func_80801964_…` | `{mayan,colosseum}::ball::first_update` | ported | C14 | fixed |
| MB-F2, CB-F2 | `func_80801BE0_…`, `func_80801A20_…` | `…::update` | ported | C15 | fixed |
| MB-F3, CB-F3 | `func_808023AC_…`, `func_808020B0_…` | `…::check_goal` | ported | C16 | fixed |
| MB-F4, CB-F4 | `func_808026A0_…`, `func_8080237C_…` | `…::goal_side -> Option<Goal>` | ported | C17 | fixed |
| MB-F5, CB-F5 | `func_8080282C_…`, `func_808023FC_…` | `…::at_goal` | ported | C18 | fixed |
| MB-F6, CB-F6 | `func_80802D9C_…`, `func_808028D0_…` | `…::bump_ball` | ported | C19 | fixed |
| MB-F7, CB-F7 | `func_80802E30_…`, `func_80802964_…` | `…::bump_player` | ported | C20 | fixed |
| MB-F8, CB-F8 | `func_80802EA0_…`, `func_808029D8_…` | `…::bump_kicker` | ported | C21 | fixed |
| MB-F9, CB-F9 | `func_80802FBC_…`, `func_80802AF8_…` | `…::score` | ported | C22 | fixed |
| MB-F10, CB-F10 | `func_80803538_…`, `func_808030D0_…` | `…::kick` | ported | C23 | fixed |
| MB-F14 to MB-F16, CB-F14 to CB-F16 | `entrypoint_2`, `_3`, `_4` of each TU | `scoring_info`, `bursting_info`, `penalty_info` (+ entries) | ported | C24 to C29 | fixed |

(`…` is the TU's suffix: `_chstoneballcontrol` for the first name,
`_chcollballcontrol` for the second.) Rows: Mayan 26, Colosseum 25.
Bound (plan check 5c-7): `KickballBallServices: KickballServices` plus
the bounds of `controller::blast` and `kicker::slot_of` (was the bundle
`ControllerWorld`; the balls reach the controller's block through their
partner, `actor_of_marker`). What the code reaches beyond U1's:
`ParticleWorld`, `EffectsWorld`, `PlayersState` (the attach),
`PartyWorld`, `GridWorld`. Methods: `set_emitter_asset_type_from(&mut self,
emitter: EmitterId, sprite: u16)` (`func_800BA670`; main has the callee in
three local traits under three names; this is `subsystems::effects::
egg_effects`' existing name, D-W5-93, Q-PC7-2), `actor_of_marker`. Main's names: `kickball.md`
§0.7.

## 6. Cut

`kickball/ball.rs` (B-F1 to B-F12, `states`, `BallState`; about 130
lines), `kickball/mayan/ball.rs` and `kickball/colosseum/ball.rs` (the
ten own functions, three descriptors, the thin hooks; about 170 each).

## 7. Idioms

- I1 [preferred, Q-5c7-1]: `collide` takes the game's three bumps,
  `on_attach_event` the game's kick, `pick_up` the game's attach hook as
  `fn` arguments; the thin per-game hooks pass them.
- I2 [fixed]: the controller is `actor_of_marker(partner)` (looked up again after
  any call that can change the world, D-27).
- I3 [fixed]: the alpha's conversions are the oracle's stop points
  (`truncate_to_u32`, then `as u8`).
- I4 [fixed]: the Colosseum's [D] goal test is called with the ball
  (PORTING_GUIDE §6.5; the register the C leaves is the ball).

## 8. Names

`ball`, `holder`, `pick_up`, `release`, `kick`, `collide`, `bump_*`,
`check_goal`, `goal_side`, `at_goal`, `score`, `burst`, `sink_step`,
the states as in §4; "big" for the Colosseum's bit-19 balls.

## 9. Spec / adapter

- The update by state, each with a ball and its controller (blocks set);
  the carry with a player stub and with a kicker actor.
- Stubs: attach and detach, the particles, sounds, `cubes_around`
  (fed in the original's order), `next_unit`.
- DEVIATIONS rows: none beyond the shared ROM-row panics.

## 10. Rejected

- One ball update over both games (they differ: the main player's push,
  the temple, the big balls; 5-0 §10).
- A typed enum of the ball's states with `match` that panics on the
  others (Q-5-9: the do-nothing arm).

## 11. Open questions

- **Q-5c7-9 (as read; for the porter).** (1) The Mayan count (M-F8)
  zeroes counts 0 to 2 but increments count 3 from the ROM start row
  (`GameTables::count_start`): kept. (2) The Colosseum's goal test
  `8080237C` is called without an argument and reads the ball's position
  as a float array from the register (C16, C17): ported with the ball
  passed. Neither needs a decision unless the author wants the first as
  a DEVIATIONS row.
  **Answered (2026-12-12, P1-13):** both reproduced as planned (the
  Mayan count from the ROM start row, the goal test with the ball
  passed); no DEVIATIONS row.
- **Q-PC7-2 (plan check 5c-7; `func_800BA670`).** Main has the
  emitter's asset type in three local traits under three names
  (`subsystems::effects::egg_effects`' `set_emitter_asset_type_from`, the
  eggs' explosion's `set_emitter_asset_type`, the submarine's
  `set_asset_type_from`). Recommended: the owner module's name.
  **Answered (provisional, D-W5-93, 2026-12-22):** the balls' services method is `subsystems::effects`' existing
  `set_emitter_asset_type_from(&mut self, emitter: EmitterId, sprite:
  u16)`.
- **Q-PC7-3 (plan check 5c-7; P2-34's mapping move).** Which unit
  moves which of the merged rows. Recommended: each unit its own.
  **Answered (provisional, D-W5-93, 2026-12-22):** each unit moves the mapping rows of the shared functions it
  declares, in its own commit (`kickball_controllers.md` 23 rows to
  `kickball::controller`, `kickball_balls.md` 24 to `kickball::ball`,
  `kickball_kickers.md` 38 to `kickball::kicker`, 8 of them from
  `colosseum`).
- **Q-PC7-4 (plan check 5c-7; the order of U2 to U4).** The three
  units call each other (U2 → U4's `set_state`, `knock`, `set_slot`; U3 →
  U2's `blast`, U4's `slot_of`; U4 → U3's `ball::states`).
  **Answered (provisional, D-W5-93, 2026-12-22):** order `kickball.md` → `kickball_kickers.md` →
  `kickball_controllers.md` → `kickball_balls.md`; the first of the
  kickers and the balls to land adds `kickball/ball.rs` with only
  `pub mod states` (D-W5-78), the balls fill it.

## 12. Checks

- [x] 51 rows (26 + 25); aliases on the shared and own functions
      (`cargo check`: `src/kickball/ball.rs`, `mayan/ball.rs`,
      `colosseum/ball.rs`).
- [x] Stop points: C3, C15 (the alpha's conversions).
- [x] [D] marks: C6, C16, C17.
