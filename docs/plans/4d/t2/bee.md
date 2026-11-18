# Plan: `actors::transformations::bee` and `::bee::stinger` (from `ba/bee.c`, `ba/buzz.c`, `ch/stinger.c`, decomp `dd255b2`)

Group decisions G1 to G7 and the questions Q-4dT2-…: `clockwork_kazooie.md` §0, §11.

## 1. Summary

The bee's two blocks — the sting (`BeeForm`, +0x1C: a stack of two settings, a
cooldown) and the wing buzz (`BeeBuzz`, +0x34: a looping sound gliding to a pitch and a
volume) — and the stinger, actor kind 0x16F: a homing projectile (L9's `Homing`) that
hits walls, markers and, in maps where players hit players, the nearest other player.

## 2. Contract (ids C)

Stop points: C7 (the volume's conversion back to `i32`), C10 (the `s16` velocity
conversions of the impact burst). Wraps: C2 (`index` as `u8`). Draws: C10 (the burst's
random speed). Panics: C3 (an index beyond 1), C4 (empty slot), C11 (no actor).

| C | Original | Reads / writes | Calls | Stop points | Raw values | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|
| C1 | `babee` ep4 | index 0, cooldown 0, entry 0 := range 3000, cooldown 0.5, speed 1500 (this order) | – | – | – | – | – | entry 1 untouched (Q-4dT2-11) |
| C2 | `babee` ep5, ep6, ep7, ep8 | index ∓1 (wrap); the current entry; cooldown − frame time while > 0 | – | – | – | speed, cooldown, range: literals (U5) | – | – |
| C3 | `BeeForm::current` | – | – | – | – | index 0, 1; beyond: panic "bee sting: settings index beyond the stack" | – | the original reads past the stack |
| C4 | `babee` ep1 (deferred), `80800008` | – | lock-on (4c-5's `bone_position` `func_80092CDC`, `PlayerModel::shown_in_own_view` `func_80092EB0`, the old `byte_18`; P4-12): pitch 0 when stable, the anchor 5 (`PlayerWorld::anchor_position(player, AnchorId(5))`, `func_800F3BD0`; P4-12), the direction by pitch, yaw and speed, puff at 0; else 4c-6 `shot_ray`, the direction scaled (100, then the speed), the cursor flash, puff at 80; then `spawn_stinger(muzzle, aim, direction, range, slot)` | – | – | word 0 a slot | – | – |
| C5 | `babee` ep2 | cooldown | not above 0: += the setting's, sound 0xB at the player, `fire_stinger` queued (4a deferred) with the slot | – | – | – | – | – |
| C6 | `babuzz` ep2, ep1 | `BeeBuzz` | new source; pitch and target 1.0, volume and target 8000; sound 0x49B, policy 2, pitch, volume; time 0. Stop: finish, source 0 | – | – | – | – | – |
| C7 | `babuzz` ep3, `80800008`, `80800074` | time, pitch, volume | time += dt; pitch towards target at 0.3/s; volume through `f32` at 100/s back to `i32`; source pitch + wobble (period 0.7, ±0.02); volume; refresh | volume conversion | – | – | frame time read once (Q-4dT2-14) | – |
| C8 | `babuzz` ep4, ep5 | targets | – | – | – | ep5: no caller | – | – |
| C9 | stinger ep0 (spawn) | `StingerLife`, `Motion` | 30 ahead of the muzzle; a wall between `origin` and it (4b-2 `segment_hit`, mask 0x20020) → pulled back by 1; spawn 0x16F; `vertical` 0, velocity := direction; face; distance 0, last position, age 0; marker on; homing reset, searcher := owner, map option `SPLIT_SCREEN` (0x20) → `set_track_player(1)`, else `track_actors(−1)`; search (4500, 1200); `FLYING`; returns its marker | – | 4500, 1200 as raw bits | `range` not read (D) | – | the result unused by the caller |
| C10 | `80800000`, `8080015C`, `80800218` | phase, `skip_move` | phase changes only: `FLYING` → skip; `IMPACT` → area hit (radius 120, `func_80109BEC`, the stinger's marker) then the effect: when drawn (+0x7C bit 12) burst 0x1B with random speed (−200..−400) as `s16`, puff 25 behind, emitter 8; face: pitch −a, yaw b from the velocity | `s16` conversions | – | – | – | – |
| C11 | `80800420` (update), `80800264`, `808003B0` | life, `Motion`, rotation, position | `FLYING`: skip once, else steer (L9) and `move_actor` (4b-2, word 0x100004); 0x20 → wall effect; face; roll += 1200·dt (normalised); marker sync; sweep (4b-2 `first_marker_on_sweep`, 80); impact on wall, marker or > 5000 flown; then players (option 0x4000): nearest present non-owner in the cone (55, 120) → 4c-3 `shoot(target, owner, 1, 3, dir)` → impact. `IMPACT`: delete. Then age, distance, last position | – | – | – | – | – |
| C12 | `80800774` (on_message), `8080025C`, ep1 | – | 0x95 → ignore hit source 16, 1; else 0; on_remove empty; descriptor | – | – | – | – | – |

## 3. State

| Original | Becomes |
|---|---|
| +0x1C `BaBee` (0x20) | T1 `BeeForm` with `StingSettings` (interface T2, as written) |
| +0x34 `BaBuzz` (0x18) | T3 `BeeBuzz` (interface T3, as written) |
| stinger data block 0 (0x2C) | T5 `StingerLife { homing, age, last_position, distance, skip_move }` (R-block) |
| stinger local block | 4b-2 `Motion` (`velocity` +0x28, `vertical` +0x34) (L1: the bytes named) |
| actor +0x44, +0x48, roll, +0x7C bit 12 | 4a `rotation` (pitch, yaw, roll), activity "drawn this frame" |
| stinger `kind_state` | T4 `StingerPhase` |

## 4. Types

Declared in `bee.rs`, `bee/stinger.rs`.

- **T1, T2, T3 [fixed, interface]** `BeeForm`, `StingSettings`, `BeeBuzz`.
- **T4 [fixed O2]** `StingerPhase(u8)`: `FLYING` 2, `IMPACT` 3.
- **T5 [fixed]** `StingerLife` (`skip_move: bool`, O1).
- Bundles `StingBounds`, `BuzzBounds`, `StingerBounds`.

## 5. Functions

| F | Originals | Rust | Kind | C |
|---|---|---|---|---|
| F1 | `babee_entrypoint_0`, `babuzz_entrypoint_0` | (aliases on T1, T3) | dropped (G2) | – |
| F2 | `babee_entrypoint_4`–`_8` | `BeeForm::reset_sting`, `pop_sting`, `push_sting`, `set_sting`, `update(frame_time)` (+ `current`) | block methods | C1–C3 |
| F3 | `babee_entrypoint_1`, `func_80800008_babee` | `fire_stinger` (`DeferredHook`), `spawn_muzzle_puff` | world fns | C4 |
| F4 | `babee_entrypoint_2`, `_3` | `sting`, `end_sting` (empty, G3) | world fns | C5 |
| F5 | `babuzz_entrypoint_1`, `_2`, `_3` | `stop_buzz`, `start_buzz`, `update_buzz` | world fns | C6, C7 |
| F6 | `func_80800008_babuzz`, `func_80800074_babuzz` | `buzz_wobble`, `approach(…, frame_time)` | pure fns | C7 |
| F7 | `babuzz_entrypoint_4`, `_5` | `BeeBuzz::set_target_pitch`, `set_target_volume` ("No caller in the game") | block methods | C8 |
| F8 | `chstinger_entrypoint_0` | `spawn_stinger -> MarkerId` | kind API | C9 |
| F9 | `func_80800000_chstinger`, `_8080015C`, `_80800218` | `spawn_impact_effect`, `set_stinger_phase`, `face_velocity` [D: K&R] | private | C10 |
| F10 | `func_80800264`, `_808003B0`, `_80800420` | `find_target_player -> Option<(PlayerSlot, Vec3)>` (O6: the out-parameter returned), `hit_players`, `stinger_update` | kind | C11 |
| F11 | `func_80800774`, `func_8080025C`, `chstinger_entrypoint_1` | `stinger_on_message`, `stinger_on_remove` (empty), `stinger_entry` | kind hooks, descriptor | C12 |

28 originals: 26 planned, merged 0, split 0, deferred 0, dropped 2 (sizes). O6: F10's
`find_target_player` (the direction out-parameter is returned; the rule: one result per
fn). O7: none.

## 6. The cut

`bee.rs` (~170 lines) and `bee/stinger.rs` (~250).

## 7. Idioms

- `fire_stinger`: `let slot = PlayerSlot(arguments[0] as u8)`; the player's `BeeForm`
  read once, the settings copied (`*bee.current()`), then the world calls.
- The stinger's update: `let mut life = *world.block_mut::<StingerLife>(actor, 0)` …
  stored back before `set_stinger_phase` (which reads `skip_move`), R-local.
- `approach` is pure; `update_buzz` reads the frame time once.

## 8. Names

| N | Original | Name |
|---|---|---|
| N1 | actor 0x16F | `STINGER_ACTOR` |
| N2 | map options 0x20, 0x4000 | `SPLIT_SCREEN`, `PLAYERS_HIT_PLAYERS` (Q-4dT2-2) |
| N3 | `unk0`, `unk8`, `cooldown_time` | `speed`, `range`, `cooldown` (interface) |
| N4 | life +0x14, +0x18, +0x24, +0x28 | `age`, `last_position`, `distance`, `skip_move` |

## 9. For the specification and the adapter

- Specs `babee`, `babuzz`, `chstinger`; L9's and 4b-2's calls stubs; `[[layout]]` of
  `StingerLife` and the local block (`Motion`).
- DEVIATIONS (P1-22): the panic rows (C3, C4, C11) marked glitch candidates, with the case
  check's reachability: the index beyond 1 and the stinger's spawn without an actor not
  reached as traced, the deferred hook's empty slot (C4) unsettled (`clockwork_kazooie.md` §9).
- Bands: cooldown 0 and ±ε; index 0, 1, 2, 255 (panic); volume glide across the target;
  distance 5000 ±; the cone limits 55, 120.
- Draws: C10's speed (one draw per burst).

## 10. Considered and rejected

- `Vec<StingSettings>` push/pop (mapping's note): the block is two entries and a byte
  that wraps; a `Vec` loses the bytes and the wrap.
- `Option<SourceId>` for the buzz: the stop frees without a test (O4 fails).

## 11. Open questions

Q-4dT2-10, -11, -14, -15 (in `clockwork_kazooie.md` §11); all answered 2026-11-18 there.

## 12. Checks

- [x] The C of all 28 functions read; each once in §5; alias check passes.
- [x] Stop points C7, C10; wrap C2; draws C10.
- [x] L1: the stinger's local-block and actor bytes named (§3).
- [x] O6 applied (F10).
- [x] Types: `BeeForm`, `BeeBuzz` as written in the interface; `StingerLife` new.
