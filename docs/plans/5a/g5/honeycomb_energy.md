# Plan: `collectibles::honeycomb_energy` (from `ch/honey.c`; decomp `3b88d22`)

> **Decision round 5a (2026-12-19, provisional):** the decisions in the
> section "Decision round 5a" at the end of this plan override its text
> where the two differ (`claude-workspace/wave5/coord/plancheck/DECISIONS_5A_DRAFT.md`).

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

The group's progress note and group-wide questions are in `collectibles.md`.

## 1. Summary

| Kind (actor id, marker) | What |
|---|---|
| the placed honeycomb (0x229, 0x55) | on `TOUCHED` (the player may collect): a delayed first-time dialog, the player's health refilled, a track, deleted |
| the two drops (0x196 / 0x22B, 0x197 / 0x22C) | dropped by enemies; their step time depends on the level byte (`D_8012762C`, the value row). Twinkle; while the player has health the HUD shows near them. On `TOUCHED`: a track, a first-time line once, then the player is locked and the health HUD runs: drop 1 rolls it at random, drop 2 counts it up, until the timer or a held button; it blinks ten times and counts from 0 up to the health, then the lock ends and the drop is deleted. Fade after 20 seconds when not touched |
| all three | count themselves in the live drops (`D_80127194`) on `ACTIVATED`; at 11 the oldest one is sparkled away; the on-remove hook counts down. The counter moves from stage F's `Framework::honey_drops` to this module (5-0 §3.7, Q-F9) |

## 2. Contract (ids C)

| Id | Original | Reads / writes | Calls | Stop points | Raw, wraps | Domain; adapter; not observable |
|---|---|---|---|---|---|---|
| C1 | `func_80800000_chhoney` | r the level byte | – | none | – | levels 15, 16, 18..26 their value; others 0 |
| C2 | `func_808000C4_chhoney` (`enter`) | r/w state, inline word 3 (`blinks`), `timer`, ids bits 8..0 (`target_health`) | old state 2 or 3 → blinks := 0; `start_animation(state)`; 7 / 8 → `talk(0xCE6 / 0xCE7, 12, at, 0)`; 2, 3 → `set_main_player_control_lock(2)`, `start_timer(6, 10.0, 10)` (`func_800CE8D8`), `enable_timer(6, true)` (`func_800CE88C`, 4b group 2's F11, P4-01), `set_hud_extra(0, 1)` (`func_800FA9F4`), timer := inline word 5 (`step`); 5, 6 → timer 0; 4 → `set_hud_extra(0, 0)`, target_health := `shown_health()` (`func_8008FC00`), `set_shown_health(0)` (`func_8008FC70`), timer 0.2 | none | – | K&R |
| C3 | `func_80800244_chhoney` (first update) | w +0x54 (spawn time as a word), word 4 (`lifetime`) := 20, scale 0.5, variant (+0x79 bits 7..4), `step` | `frame_counter()` (`func_8001211C`); `clear_activity_radius(actor, !disabled)` (`subaddieDll_4`; 4a's `kit::util`, P2-25); marker 0x55 → variant 0; 0x22C → 2, `step := C1`; 0x22B → 1, `step := C1`; `set_collidable(progress_flag(0x64C))` | none | the time as a word | [A] markers of this TU only |
| C4 | `func_80800328_chhoney` (collect) | w +0x64 bit 16, +0x74 bit 20 | `may_collect(toucher)` (`func_800F4B4C`) → variant 0: `schedule(0.75, first_time_dialog, 0x2F)` (`func_800C9E20`), `refill_health` (`func_8008FC50`), `start_track(8)`, `mark_for_deletion`; 2: `start_track(0x81)`, `replace_progress_flag(0x40E, 1)` was clear → C2(8), else C2(3); 1: `start_track(0x80)`, 0x40D → C2(7) / C2(2); then `sparkle(position, 1)`, `set_collidable(false)`, bit 16 := 0, bit 20 := 0 | none | – | the deleted placed honeycomb still runs the last four calls (as the original) |
| C5 | `func_8080046C_chhoney` (message hook) | r/w +0x78 bits 16, 17, 3, 5; +0x64 bits 19, 20; the live drops | `TOUCHED`: bits 16, 17 of +0x78 := 0, C4. 0x2E (dialog reply): 0xCE6 → C2(2), 0xCE7 → C2(3). `PRE_DRAW`: `apply_shared(actor, bit 3 ? 2 : 3, model)` (4a F43); not marker 0x55 → `set_part_selector(3, variant)`. `ACTIVATED`: bit 19 := 0, bit 20 := 1 − bit 3; `set_target_class(0x44)`; the three markers and not `disabled` (bit 5) → live drops += 1; ≥ 11 → C7. Reply 1; else 0 | none | – | – |
| C6 | `func_80800634_chhoney` (on remove) | r/w the live drops; r +0x64 bits 19, 20 | live drops −= 1; bit 19 → `release_shared(bit 20 ? 2 : 3)` (4a F42) | none | – | counts down also for a disabled one (as the original) |
| C7 | `func_80800688_chhoney` (the cap) | r the found actors' +0x54 and +0x64 bit 16 | `find_all(the id row, 14)` (`subaddiefind_6`); the oldest (spawn time ≤ the oldest so far, from now) of the others with bit 16; none → the first found; `sparkle(its position, 0)`, `delete_by_marker(it)` | none | – | [A] at least one found (the caller is live); ties: the later in the list |
| C8 | `func_80800754_chhoney` (twinkles) | r marker, on screen | drops only, on screen: 4 × (`random_chance(0.03)` → `kit::skeleton::point(actor, 1)` (`subaddieskeleton_0`), a random direction 50 out, `twinkle(point)`) | none | – | – |
| C9 | `func_80800870_chhoney` (tick) | r/w inline word 6 (`tick`) | tick ≤ 0 → `set_sound_pitch(remap(health, 1, 10, 0.8, 1.5))` (`func_800C4B64`), quick sound, tick := 0.1 | none | – | K&R |
| C10 | `func_808008F8_chhoney` (roll) | r/w `timer`, tick | timer, tick −= dt; timer ≤ 0 → max := `max_health() + 1` (`func_8008FC28`); new := `random_int(1, max)` (`func_800DC128`) until ≠ `shown_health()`; `set_shown_health(new)`, C9(new), timer := step | **the redraw loop** when one value only is possible | – | O8: the loop ends while the range holds two values [A: a drop is collected only with health, C11 state 1]; [D] a second float argument unused |
| C11 | `func_80800A5C_chhoney` (update) | r/w as above | C13; bit 20 ≠ bit 3 of +0x78 → release the old shared animation if bit 19, acquire the other (`acquire_shared`, F41), bit 20 := bit 3, bit 19 := 1. By state: 1: `set_collidable(max_health() ≠ 0)`; drops within 500 of the player and max ≠ 0 → `show_health_hud(true)` (`func_8008FBE0`); C8. 7, 8: show. 2 / 3: show; C10 / C12; `skip_allowed()` (`func_80090080`) and `hold_frames(0, 1)` → `enable_timer(6, false)`, C2(5), return; `timer_expired(6)` (`func_800CEAD0`) → C2(5). 5: show; `set_hud_extra(0, 1)`; timer += 4·dt; above 0.2 → blinks += 1; above 10 → C2(4), else C2(6); `kit::audio::update_loop_sound(actor, position, 1, row)`. 6: as 5 with extra 2, above 0.2 → C2(5). 4: show; timer −= dt; ≤ 0 → health := shown + 1, timer 0.2, `play_with_pitch_and_volume(0x66C, remap(health, 1, 10, 0.8, 1.5), 0x3E80)` (`func_800C3FC0`), `set_shown_health(health)`; = target_health → `set_main_player_control_lock(0)`, `mark_for_deletion` | none | – | – |
| C12 | `func_808009BC_chhoney` (count up) | r/w `timer`, tick | timer, tick −= dt; ≤ 0 → health := shown + 1, above max → 1; set; C9; timer := step | none | – | – |
| C13 | `func_80800EB0_chhoney` (lifetime) | r disabled, +0x64 bits 17, 16; r/w lifetime | disabled or bit 17 → 0; `map_flag(2)` (`func_800EA068`) → 0; `step_timer_or_expire(lifetime)` and bit 16 → `kit::fade::fade_out`, 1; else 0 | none | – | – |
| C14 | `chhoney_entrypoint_0`, `chhoney_entrypoint_1`, `chhoney_entrypoint_2` | – | – | – | – | unit tests (K2) |

Exceptions: **O8:** C10. **O9:** none.

## 3. State (ids T)

| Original | Class | Becomes |
|---|---|---|
| `D_80127194` (the live drops; stage F's `Framework::honey_drops`) | game state | `HoneycombEnergy::live_drops: i32` in `Content::collectibles` (T1, 5-0 §3.7); the framework's `free` resets it through **`CollectiblesWorld::reset_honey_drops(&mut self)`** (R-up, D1) |
| inline block +0x18 words 3 (`blinks`), 4 (`lifetime`), 5 (`step`), 6 (`tick`); words 0..2, 7 not touched | game state | `HoneyDrop { blinks: f32, lifetime: f32, step: f32, tick: f32 }` (T2; `unused_0_2`, `unused_7`: L1) |
| +0x54 the spawn time (a word) | game state | `Actor::word_of(target_yaw)` (T26) |
| ids bits 8..0: the target health | game state | 4a's `ActorIds` low bits (R-field) |
| +0x79 bits 7..4 (variant 0..2) | game state | 4a's byte view (as the Jinjo's turn count) |
| +0x78 bits 3 (`shared_slot`), 5 (`disabled`), 16, 17; +0x64 bits 16, 17, 19 (`shared_held`), 20 (`shared_is_2`); +0x74 bit 20 | game state | 4a's views (R-view) |
| `D_80801020` (the find row), `D_80801028` (tick sound), `D_80801038` (loop sound), three descriptors; C1's value row (code) | initialised data | `HoneycombEnergyData` (T3); C1 stays a `match` (code literals) |
| flags 0x40D, 0x40E, 0x64C, 0x2F (a first-time topic) | game state in flags | `GameFlag` constants |

## 4. Types (ids T)

T1 `HoneycombEnergy { live_drops: i32 }` (a field of `CollectibleKinds`);
T2 `HoneyDrop` (`impl KindState`); T3 `HoneycombEnergyData { found_ids:
[ActorId; 3], tick_sound: SoundRowRef, loop_sound: SoundRowRef }`.
`HoneyVariant { Placed, Roll, Count }` from the marker.

## 5. Functions (ids F)

| Id | Original | Signature | Status |
|---|---|---|---|
| F1 | ep0..ep2 | `placed_honeycomb_entry`/`_info`, `honey_drop_entry`/`_info`, `big_honey_drop_entry`/`_info` | ported |
| F2 | C1 | `step_for_level(level: u8) -> f32` (pure) | ported |
| F3 | C2..C13 | hooks; `enter(world, actor, state: u32)`, `collect(world, actor, toucher)`, `cap(world, actor)`, `twinkle`, `tick(world, actor, health: i32)`, `roll`, `count_up`, `lifetime_over(world, actor) -> bool` | ported |
| F4 | – | `CollectiblesWorld::reset_honey_drops(&mut self)` (R-up; `framework::manager::free` calls it instead of writing `Framework::honey_drops`, which goes) | new (D1) |

`HoneyWorld`: K3 bundle (`ActorWorld + ContentWorld + CollectiblesWorld +
ProgressWorld + PlayerWorld + UiWorld + DialogWorld + MusicWorld +
ParticleWorld + SoundWorld + AnimationWorld + SessionWorld + EngineWorld +
ManagerWorld`). Plan check 2026-12-19 (main at `bc2b2fe`): `LocalsWorld` dropped (K0's
free accessors `local`, `local_mut`, `block`, `block_mut` in
`actors::framework::local`, bounded by `ActorWorld`); `KitAudioWorld` → `SoundWorld + AnimationWorld` (the bounds of
`kit::audio::play_one_shot` and `play_one_shot_at`); `RngWorld` →
`EngineWorld`; `ManagerWorld` added for `map_has` (C's `map_flag`).
`ContentWorld` is K0's (5-0 T4).

## 6. The cut

One unit; the stage F change (the field and `free`'s line) goes with it.

## 7. Idioms

C1 a `match` on the level. C7 compares `ActorIndex`es where the C
compares pointers.

## 8. Names (ids N)

N1 module `honeycomb_energy` (the TU's `honey`: the honeycomb that
restores energy); kinds `placed_honeycomb`, `honey_drop` (the roll),
`big_honey_drop` (the count) [A: by the variant's behaviour]. N2 the
up-call `reset_honey_drops`.

## 9. For the specification and the adapter

Adapter: the live drops at `D_80127194`; the inline words 3..6; the
spawn time in +0x54; the bits as listed.

## 10. Considered and rejected

R1 the counter stays in `Framework` — rejected by 5-0 §3.7. R2 the
up-call as a defaulted method of `ActorWorld` (no new bound on `free`)
— rejected: 4a's trait would know a content counter; `free` has no
caller yet, so its bound costs nothing.

## 11. Open questions (ids Q)

- **Q-5a5-13 (to the coordinator, stage F record Q-F9).** The port of
  this unit edits stage F's `framework::manager::free` (adds the bound
  `CollectiblesWorld`, calls `reset_honey_drops`) and removes
  `Framework::honey_drops`. Recommended: so, in this unit's port.
  **Answered (2026-12-12, P2-33):** as planned, in this unit's port
  (stage F record Q-F9; work item W-17).

## 12. Checks

The brief's §10 list, ticked for this unit with what was not checked: `collectibles.md`, "Group report", G3.

Unit tests: C1 per level; C7 with ties and with none flagged; C10's
redraw; the counter over spawn, cap and free. Fuzz: C11's states.

## 13. Main at `bc2b2fe` (plan check 2026-12-19)

The group's table of callee names and main's items is `collectibles.md`
§13; main's names hold. This unit's own points:

- `Framework::honey_drops` is still on main (`actors::framework::world`,
  `manager`): W-17 is this unit's (Q-5a5-13 answered).
- `Actor::word_of(target_yaw)` → K0's `kind::word_of` (T26).
- `shown_health` … `refill_health` → `actors::player::api::main_player`
  (`main_player_health`, `set_main_player_health`, `show_health_display`,
  `main_player_gain_health`); `set_hud_extra` (`func_800FA9F4`) →
  `UiWorld::set_slot_option`; `map_flag` → `ManagerWorld::map_has`;
  `clear_activity_radius` → `kit::util::reset_activity_radius`.
- `unused_0_2`, `unused_7`: Q-PC5-6 (L1).

## Decision round 5a (2026-12-19, provisional)

Decided provisionally by the coordinator (the author's rule of 2026-12-19); rows in `claude-workspace/wave5/coord/plancheck/DECISIONS_5A_DRAFT.md`. Where this section and the text above differ, this section holds.

- **Order (D-W5-33).** Before this unit: K0a, `collectibles`.
- **Q-PC5-6.** Settled by L1: no `unused_*` fields; the adapter passes the words through.
- **Flag names (D-W5-8, D-W5-9).** PS-1 (a pre-step before the group units) adds the neutral accessors by storage: lifecycle bit 20 `LifecycleFlags::kind_latch`, bit 19 `kind_latch_2` (main's `ambient_alternate` and `loop_volume_raised` become the effects kinds' private views), bit 24 `lifecycle_bit_24`, bits 28..27 the setter `set_controller`; ids bits 8..0 `ActorIds::kind_value` (no longer K0c's); presentation bits 23..20 `PresentationFlags::kind_index`, bit 2 `presentation_bit_2`; behaviour bit 29 `BehaviourFlags::kind_behaviour_bit_29`; the marker word +0x28 bits 12 and 13 `marker_bit_12`, `marker_bit_13`; the marker +0x18 bits 20..17 `contact_kind` (each with its setter). Where this plan calls one of them "not on main", "missing", "W-3" or "K0c adds it", PS-1 holds; each kind wraps the accessor in its private view by meaning. Bits main names after a framework decider keep main's name (territory 17 `cutscene_only`, behaviour 30 `talk_latched`, lifecycle 16 `visible`); the kind's view wraps them.
- **Message 0x0B (D-W5-10).** `Message::SHOT_END`, added by PS-1 (with `pod.rs`'s literal and `heal.rs`'s local `CANCEL` pointed at it). Where this plan says it is not in the catalogue, PS-1 holds.
- **Shared up-calls (D-W5-19).** PS-2 adds to the owner traits, with the stubs of every implementor: `SoundWorld::{set_default_sound, set_default_volume, set_default_pitch, play_sound_list, play_sound_with_pitch_and_volume, play_packed_sound, play_packed_positional_sound, play_sound_script, play_positional_sound_muffled, play_positional_sound_muffled_underwater, set_source_position, set_source_audible_range, stop_source}`, `ModelRenderWorld::{set_extra_scale, set_fade_color}`, `ViewWorld::{current_view_rotation, current_view_sees_sphere}`, `SessionWorld::unlock_frontend_entry`, and 5d-1's `tannoy::announce` with `TannoyWorld` (D-W5-20). Where this plan calls one of them missing, plans an R-up for it in this unit, or names it as if it were on main, PS-2 holds and this unit uses PS-2's name.
