# Plan: `player::states::first_person::combat` (from `overlays/bs/firstp.c`, decomp `dd255b2`)

Group S5, unit 4 of 6. Progress note, group decisions and group questions:
`first_person.md`. Declarations: `workers/p4d/s5/src/first_person/combat.rs`.

## 1. Summary

Firing: the fire state (ready, held, cooling, locked, disabled), the
shot request (held, pressed), ammunition (single player: 4c-6's egg
supply; multiplayer: the deathmatch ammo), the shot's row per egg, the
deferred egg spawn (`fire_egg`, a 4c-6 `DeferredHook`) with the ray from
the cursor; the freeze egg's hook; the player's three hit spheres and
their anchor hook; contact with other players; taking a hit (health or
the match's rules, a rumble, the message to the match); dying's start;
knockback. Wave 5's two match tables (E3, E4, E5). 35 functions, 664
lines of C.

## 2. Contract (ids C) [fixed]

| Id | Original | Reads / writes | Calls | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `_27A8`, E3, E4, E5 (wave 5 `multiplayer_fps`) | ROM rows | `DeathmatchAmmo::set_ammo`, `init_deathmatch_health`, `set_health` | none | E3: nibble fields of halfwords | E5: the index `row*5 + column - 0x92` (i32) | `_27A8` egg 0 reads before the table (G-2); E3 a state other than 0x164..0x166 leaves the record unset (G-3: panic "first_person: aim record of an unknown state"); E5 column, row from wave 5's callers (literals there, [A]) | E3: the record is a copy (O14 not needed) | – |
| C2 | `_2BE8`, `_2C30`, `_2C6C`, `_2C90`, `_2CD8`, `_2D14` | r `deathmatch` (`is_some`, +0x158) | `set_unlimited_eggs` / `set_deathmatch_unlimited`, `EggSelection::selected` / `DeathmatchAmmo::shown_egg`, `start_track_at(15)`, `egg_supply` / `deathmatch_count`, `spend_egg` / `change_ammo(…, -1)`, `cycle_egg` / `cycle_deathmatch_egg` | none | – | none | – | `_2D14` has no `return`: the callee's result in `$v0` [D] | `_2C6C`'s argument (unread) |
| C3 | `_2D50`, `_2E7C`, `_2ED4`, `_2F00`, `_2F20`, `_30E0`, `_3124` | rw `fire_*`, `shot_request`, `previous_request`, `empty_clicked`, `egg`, `refire_time`, `rapid_time` | C2, `current_has(0x10000)`, `button_pressed`, `button_held` (1), `unclamped_delta`, `countdown_step` | none | – | none | the row's kind 0, 1 (ROM; another leaves the state unset: G-6, panic) | `_2D50`: O6, `Option<PlayerStateId>` for the out-pointer | `_3124`'s argument |
| C4 | E10 (`DeferredHook`), `_35EC` | r `egg`, `side[2]` (strafe speed) | `Players::get`, `EggCursor::position`, `scale_to_viewport`, `unproject_from_screen`, `player_view_position`, 4c-4 `func_8009C15C`, vec3 ops, `set_positional`, `play_reaction`, `pulse_egg_cursor`, `set_alpha_limits`, `spawn_now`, `spend_ammo` | `_35EC`: division by the direction's length (zero only for a ray of length 0) | – | none | `words[0]`: the player's slot (4c-6's `defer_spawn_hook`); the memory not the first person's when the queue runs: panic "first_person: egg shot queued past the session" (glitch candidate, DEVIATIONS row; APPLY_DECISIONS #1) | – | – |
| C5 | E12, E13, `_3A84`, `_3B04`, `_3B58`, `_3B68` | w `freeze_marker`, `lean` | `Players::get`, `current`, `freeze_player`, `position`, sfx `play(7, …)`, `StepTimers::set(0, 5)`, `PlayerFlags::is_set(0x3B)`, `current_has(0x20)`, vec3 ops, `Pitch::get`, yaw, `HitSpheres` anchor set | none | – | none | E13 mode 1..3; E12 (a deferred hook): the memory not the first person's when the queue runs: panic "first_person: freeze hit queued past the session" (glitch candidate, DEVIATIONS row; APPLY_DECISIONS #1) | E13 is the anchor hook `fn(&mut W, PlayerSlot, i16) -> Vec3` (4c T29) | – |
| C6 | E14 (`player::collision`) | – | `HitSpheres` anchor and radius, `slot_count`, `in_use`, `distance_squared`, `send_interrupt_with_word(i, 0x6D, slot)` | none | – | none | – (no access to the memory by `first_person.md` §3's check; P2-80's glitch-candidate row is dropped if the porter's `oracle_build/us` read confirms: APPLY_DECISIONS #2) | – | – |
| C7 | `_3CD4` | w `hit_code`, `hit_value`, `hit_damage`, `hit_direction` | `state_has(current, 4)`, `Invulnerability::state`, wave 5 `mode`, `game_kind`, `designated_player`, `change_health`, `health`, `send_to_actor_id(0x2C4, Message::PLAYER_HIT, …)` (P2-18), `remap_clamped`, `rumble` | none | – | the message word `slot << 4 \| value` (i32) | – | – | – |
| C8 | `_4104`, `_8F38`, `_90D8`, `_911C`, `_9198` | rw `knockback_*`, `applied_cursor_aim`; r `hit_*` | C2 of the view model, `play_once_smooth`, `start_track_at(11)`, `play_reaction`, `play_step_cycle`, `fade_in`, `set_target_speed`, `announce_death`, `map_has(8)`, `become_transformation`, collidable bit, `set_input_frozen_of`, `unlock_clockwork_input`, `yaw_towards_point`, physics setters, `set_modes`, `Yaw::apply_ideal`, `set_walk_targets` | none | – | none | knockback variant 0..5 | `_8F38`: the variant computed in a local; `_9198` reads `knockback_variant`, which no C stores (Q-4dS5-6) [D] | – |

## 3. State

Memory: the fire block (+0xD4 to +0xE8), the hit block (+0xEC to
+0x103), the knockback block (+0x104 to +0x10C), `lean`,
`freeze_marker`, `applied_cursor_aim` (`_90D8` stores −1). Scratch
+0x15C (`_4104` stores 0: the dying phase).

## 4. Types (ids T)

- **T1 `CombatTables`** [fixed ROM]: egg shots, aim records, match rows,
  knockback rows, the freeze sound, the three sphere points.
- **T2 `EggShot`** [preferred]: kind, speed, refire, rapid.
- **T3 `HitOutcome`** [preferred, O2]: ignored, hurt, killed.

## 5. Functions (ids F)

| Id | Original | Rust item | Kind | Row | f/p |
|---|---|---|---|---|---|
| F1 | `func_808026AC`, `_2700`, `_2754` | `FirstPersonTables::animation_pair` (with core's three) | merged | C1 | preferred |
| F2 | `func_808027A8` | `FirstPersonTables::egg_shot` | ported (O14) | C1 | preferred |
| F3 | `bsfirstp_entrypoint_3` | `FirstPersonTables::aim_record_field` | ported | C1 | preferred |
| F4 | `bsfirstp_entrypoint_4`, `_5` | `apply_match_ammo`, `apply_match_health` | ported | C1 | preferred |
| F5 | `func_80802BE8`, `_2C30`, `_2C6C`, `_2C90`, `_2CD8`, `_2D14` | `set_unlimited_ammo`, `selected_egg`, `play_empty_click`, `has_ammo`, `spend_ammo`, `cycle_ammo` | ported | C2 | preferred |
| F6 | `func_80802D50` | `take_fire_request -> Option<PlayerStateId>` | ported, O6 | C3 | preferred |
| F7 | `func_80802E7C` | `FirstPersonMemory::begin_shot` | ported (block method) | C3 | preferred |
| F8 | `func_80802ED4`, `_2F00` | `reset_fire` | merged (wrapper) | C3 | preferred |
| F9 | `func_80802F20`, `_30E0`, `_3124` | `update_fire`, `request_shot`, `clear_fire_state` | ported | C3 | preferred |
| F10 | `bsfirstp_entrypoint_10`, `func_808035EC` | `fire_egg`, `aim_ray -> (Vec3, Vec3)` | ported, O6 | C4 | preferred |
| F11 | `bsfirstp_entrypoint_12` | `freeze_hit` | ported | C5 | preferred |
| F12 | `bsfirstp_entrypoint_13` | `hit_sphere_anchor -> Vec3` | ported, O6 | C5 | preferred |
| F13 | `func_80803A84`, `_3B04`, `_3B58`, `_3B68` | `install_hit_spheres`, `remove_hit_spheres`, `set_lean`, `lean` | ported | C5 | preferred |
| F14 | `bsfirstp_entrypoint_14` | `touch_other_players` | ported | C6 | fixed |
| F15 | `func_80803CD4` | `take_hit -> HitOutcome` | ported | C7 | preferred |
| F16 | `func_80804104` | `start_dying` | ported | C8 | preferred |
| F17 | `func_80808F38`, `_90D8`, `_911C`, `_9198` | `start_knockback`, `end_knockback`, `set_knockback_phase`, `update_knockback` | ported | C8 | preferred |

35 originals: 35 planned; merged 3 into F1 (with core's three) and 2
into 1 (F8); split 0; deferred 0; dropped 0.

## 6. The cut

One file `combat.rs`. No function over 80 lines (`_2D50` 53, `_8F38`
52, `_3CD4` 52).

## 7. Idioms

- Single player against multiplayer: `deathmatch.is_some()` decides
  (the original tests +0x158 for zero).
- E10 and E12 receive the slot as `words[0]` and fetch the player
  through `Players::get` (the C calls `func_800F53D0` with the hook's
  argument still in `$a0`) [D].
- The two hit spheres' anchor is a hook value (4c T29); the third
  sphere's is cleared.

## 8. Names (ids N)

N1 fire state; N2 shot request; N3 rapid and refire times; N4 lean
(the dash's tilt of sphere 3); N5 knockback.

## 9. For the specification and the adapter

ROM tables from the developer's ROM. [D]: `_2D14`'s missing return,
`_8F38`/`_9198`'s variant (Q-4dS5-6), E10/E12's argumentless lookup.
DEVIATIONS: E10 and E12 each a glitch-candidate row with C4's and C5's
panic (the memory read after the queue, APPLY_DECISIONS #1; the porter
first checks 4a's queue timing, P4-01: the end of the same frame); E14's
row of P2-80 only if the assembly shows an access (APPLY_DECISIONS #2).

## 10. Considered and rejected

- `take_hit` returning `i32`: the three outcomes are closed (O2).
- Keeping the knockback variant only in a local: `_9198` reads the
  memory; the field stays (Q-4dS5-6).

## 11. Open questions

- **Q-4dS5-6**, **Q-4dS5-7**, **Q-4dS5-12** (group, `first_person.md`).
  **Answered (2026-11-18, P2-01; P2-80):** Q-4dS5-6 and Q-4dS5-12: per site in `oracle_build/us`; Q-4dS5-7: the split after E28, E2 and E14 glitch candidates.
  **Answered (2026-11-18, APPLY_DECISIONS #1, #2):** E10 and E12 are glitch candidates with a DEVIATIONS row and a unique panic each (C4, C5); E14's row is dropped if the porter's `oracle_build/us` read confirms no access (C6).

## 12. Checks

- [x] Every original planned once.
- [x] Wraps and the message packing named.
- [x] Declarations compile.
- [ ] Not checked: [D] items; wave 5's call sites of E3 to E5 beyond
  their argument kinds.
