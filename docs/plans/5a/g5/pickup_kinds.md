# Plan: `collectibles::doubloon`, `big_top_ticket`, `cheato_page`, `empty_honeycomb`, `invisibility_pot`, `bean_seed` (from `ch/doubloon.c`, `ch/bigtopticket.c`, `ch/eatopage.c`, `ch/honeycarrier.c`, `ch/transparencypot.c`, `ch/beanstalkseed.c` (the seed); decomp `3b88d22`)

> **Decision round 5a (2026-12-19, provisional):** the decisions in the
> section "Decision round 5a" at the end of this plan override its text
> where the two differ (`claude-workspace/wave5/coord/plancheck/DECISIONS_5A_DRAFT.md`).

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

The group's progress note and group-wide questions are in `collectibles.md`.
The collection's steps use the N-15 helper of `pickups.md` (D1).

## 1. Summary

| Module | Kind (actor id) | What |
|---|---|---|
| `doubloon` | 0x4E5 | spins (300 per second) with twinkles about a point seen from the camera; on `TOUCHED`: first-time dialog, category 7, item `DOUBLOONS`, quick sound, sparkle. Its spin is also the thrown doubloon's (`pickups`) |
| `big_top_ticket` | 0x3C6 | spins backwards (175 per second); on `TOUCHED`: first-time dialog, category 8, item `BIG_TOP_TICKETS`, fanfare, sparkle |
| `cheato_page` | 0x136 | spins; collectable unless flag 0x666; on `TOUCHED` (when the actor may be collected): sparkle, item, category 4, track; at the fifth page a line; the first page outside a one-row exclusion table flies to the player in a short cutscene |
| `empty_honeycomb` | 0x220 | spins ±200 at random, twinkles, may carry a light; on `TOUCHED` (the player may collect, flag 0x663 clear): light freed, category 2, track, a delayed first-time dialog, item, sparkle |
| `invisibility_pot` | 0x2BB | on `TOUCHED` sends the toucher interrupt 0x67 with its yaw (the duration), sparkle, sound; hides and comes back after yaw × a random 0.5..1 |
| `bean_seed` | 0x40D | the seed of `ch/beanstalkseed.c` (the planting patch, 0x480, is 5a-4's): walks with footstep sounds; on `TOUCHED` its flag (0x33D + variant), fanfare, item `BEANS`, a first-time line for one form |

## 2. Contract (ids C)

| Id | Original | Reads / writes | Calls | Stop points | Raw, wraps | Domain; adapter; not observable |
|---|---|---|---|---|---|---|
| C1 | `func_80800000_chdoubloon` (first update) | w pitch := 0 | – | none | – | – |
| C2 | `func_8080000C_chdoubloon` (update) | – | C4, `set_active(false)` (`func_80103110`) | none | – | [D] `s32` without a result |
| C3 | `chdoubloon_entrypoint_0` (draw) | r on screen (+0x7C bit 12) | the standard draw (`func_80101870`, [D] no arguments: they pass through); on screen → `set_active(true)` | none | – | display list |
| C4 | `chdoubloon_entrypoint_1` (`spin`) | r/w yaw | yaw += 300·dt; on screen: `camera_position` (`func_800E3980`), `angles_to` (`func_800F18FC`); 4 × (`random() < 0.015` → a point at the angles ±90 at random and distance 30 (`func_800EEC30`), + position, y + 30, `twinkle(point, 0x9E2)` (`_fxtwinkle_entrypoint_1`)) | none | – | K&R; random draws through the seed |
| C5 | `func_808001D4_chdoubloon` (message hook) | r/w the index (+0x54 as a word, T26) | `TOUCHED` → D1 [`FirstTimeDialog(0x165, 4)`, `MarkCollected(DOUBLOONS)`, `AddItem(DOUBLOONS)`, `QuickSound(row)`, `Sparkle(0x13)`, `Delete`], 1; `COLLECTIBLE_NUMBER` → index := argument, 1; else 0 | none | – | – |
| C6 | `chbigtopticket_entrypoint_0`, `chdoubloon_entrypoint_2`, `chcheatopage_entrypoint_0`, `chhoneycarrier_entrypoint_0`, `chtransparencypot_entrypoint_0`, `chbeanstalkseed_entrypoint_0` | – | – | – | – | unit tests (K2) |
| C7 | `func_8080000C_chbigtopticket` (first update) | – | – | none | – | empty |
| C8 | `func_80800014_chbigtopticket` (update) | r/w yaw (+0x48) | yaw −= dt × 175; `set_active(false)` | none | – | no wrap |
| C9 | `func_80800058_chbigtopticket` (draw) | r on screen | the standard draw [D]; `set_active(on screen)` | none | – | – |
| C10 | `func_8080008C_chbigtopticket` (message hook) | r/w the index (+0x54 as a word) | `TOUCHED` → D1 [`FirstTimeDialog(0x19F, 4)`, `MarkCollected(BIG_TOP_TICKETS)`, `AddItem(BIG_TOP_TICKETS)`, `Fanfare(0x73)`, `Sparkle(0x11)`, `NotCollidable`, `Delete`], 1; `COLLECTIBLE_NUMBER` → index; else 0 | none | – | – |
| C11 | `func_8080000C_chcheatopage` (first update) | r/w +0x64 bit 20 (`sparkles`) | `set_active(false)`; `set_collidable(!progress_flag(0x666))` (`func_8010A5B0`); bit 20 → `start_track(0x77)` (`func_800FC660`), clear | none | – | – |
| C12 | `func_80800070_chcheatopage` (update) | r/w yaw, `timer` | 1: yaw += 186·dt, `set_active(false)`; 2: `step_timer_or_expire(timer)` (`func_800D9078`) → `release_player(main_player, 0)` (`func_800F82D4`), `mark_for_deletion`, `start_cutscene(0xAD, 1)` (`glcutDll_6`) | none | – | – |
| C13 | `func_80800124_chcheatopage` (message hook) | w the index (+0x50 as a word), bit 20 | `TOUCHED` → C14 (the toucher from the record), 1; `COLLECTIBLE_NUMBER` → index; `COLLECTIBLE_SPARKLES` → bit 20; else 0 | none | – | – |
| C14 | `func_80800194_chcheatopage` (collect) | w `timer`, +0x64 bit 16, +0x74 bit 20 | `may_collect(actor, toucher)` (`func_8010A6B0`) → D1 [`Sparkle(0x14)`, `AddItem(CHEATO_PAGES)`, `MarkCollected(CHEATO_PAGES)`, `Track(0x72)`]; `collected_count(CHEATO_PAGES) == 5` → `talk(0x114A, 4, no position, 0)` (`_subaddiedialog_entrypoint_11`); C16 false and `replace_progress_flag(0x67, 1)` was clear → `request_player(main_player, 2)` (`func_800F82D4`), `set_collidable(false)`, `start_animation(2)`, timer 0.75, `set_active(true)`, bits clear; else `mark_for_deletion` | none | – | K&R |
| C15 | `func_808002A0_chcheatopage` (draw) | r on screen, state | the standard draw [D]; on screen and state 1 → `set_active(true)` | none | – | [D] `int` without a result |
| C16 | `func_808002F0_chcheatopage` | r the index; the exclusion row | – | none | – | one row [A]; K&R |
| C17 | `func_80800000_chhoneycarrier` (collect) | r light (ids bits 8..0), the index (+0x50 as a float) | `may_collect(toucher)` (`func_800F4B4C`) and `!progress_flag(0x663)` → light ≠ 0 → `free_light` (`func_800C8B84`); D1 [`MarkCollected(EMPTY_HONEYCOMBS)`, `TrackAt(9, 0x6D60)`, `LaterFirstTimeDialog(2.0, 0x32)`, `AddItem(EMPTY_HONEYCOMBS)`, `Sparkle(0)`, `DeleteByMarker`] | **the float-to-integer conversion of the index** | the index as a float | O9 (as `jiggy.md` C2) |
| C18 | `func_808000C4_chhoneycarrier` (message hook) | w +0x64 bit 19 (`falls`), index, light | `TOUCHED` → C17; `COLLECTIBLE_FALLS` → bit 19 := argument; `COLLECTIBLE_NUMBER` → index := argument as f32; `COLLECTIBLE_LIGHT` → `new_light` (`func_800C8A98`), at the position, radii row, colour row, then 150 above. Reply 1; else 0 | none | – | [D] an empty test of the argument |
| C19 | `func_80800210_chhoneycarrier` (first update) | w `timer` (the spin speed) | `random_chance(0.5)` → 200, else −200 | none | – | – |
| C20 | `func_80800260_chhoneycarrier` (update) | r/w yaw | yaw += dt × speed, `normalize_degrees`; on screen: 4 × (`random_chance(0.03)` → `model_centre` (`func_80103DFC`), a random direction 60 out (`func_800EF214`), `twinkle(point)` (`_fxtwinkle_entrypoint_0`)); `set_active(false)` | none | – | – |
| C21 | `func_80800380_chhoneycarrier` (draw) | r on screen | the standard draw; on screen → `set_active(true)` | none | – | – |
| C22 | `func_8080000C_chtransparencypot` (first update) | w scale := 0.5 | – | none | – | – |
| C23 | `func_8080001C_chtransparencypot` (`set_state`) | w +0x64 bit 16, `timer` | 1: bit 16 := 1, `set_collidable(true)`, `kit::fade::fade_in` (`subaddiefade_2`); 2: bit 16 := 0, `set_collidable(false)` ([D] no argument), timer := yaw × `random_in(0.5, 1)`; `start_animation(mode)` | none | – | K&R-free; modes 1, 2, other (only the animation) |
| C24 | `func_808000B8_chtransparencypot` (update) | r state, `timer` | state 2 and `step_timer_or_expire` → C23(1) | none | – | [D] extra arguments |
| C25 | `func_80800104_chtransparencypot` (message hook) | – | `TOUCHED` → C26(toucher), 1; else 0 | none | – | – |
| C26 | `func_80800148_chtransparencypot` | r yaw | `send_interrupt(toucher, 0x67, yaw)` (`func_800F7C0C`), `Sparkle(2)` (`_fxsparkle_entrypoint_1`), `play_script(position, row)` (`func_800C4AF0`), C23(2) | none | – | K&R |
| C27 | `func_80800000_chbeanstalkseed` (seed's first update) | r variant (+0x74 bits 15..7) | `progress_flag(0x33D + variant)` → `delete_by_marker` | none | – | – |
| C28 | `func_8080003C_chbeanstalkseed` (seed's update) | – | two footstep windows (5 and 3 animation marks, `in_animation_window` (`func_80101E4C`)) → `play_sound(id + random pitch 0.95..1.05 (`random_in`, × 1023 into bits 31..21), position, limits)` (`func_800C4140`) | none | the pitch's packing | – |
| C29 | `func_8080026C_chbeanstalkseed` (seed's message hook) | r variant | `TOUCHED` → D1 [`SetFlag(0x33D + variant)`, `Fanfare(0)`, `AddItem(BEANS)`]; `!progress_flag(0x6BE)` and `player_form(main_player) == 1` (`func_800F5410`) → `talk(0x1430, 6, at the actor, 0xC)`, `set_progress_flag(0x6BE)`; `DeleteByMarker`; 1; else 0 | none | – | – |

Exceptions: **O9:** C17. **O8:** none.

## 3. State (ids T)

| Original | Class | Becomes |
|---|---|---|
| doubloon, ticket: the index in `target_yaw` (+0x54) as a word | game state | `Actor::word_of(target_yaw)` (T26, R-field), local accessor `index()` (K5) |
| Cheato page: the index in `target_pitch` (+0x50) as a word; honeycomb: as a float | game state | as above (`target_pitch`); the honeycomb's `index()` converts (O9) |
| honeycomb: light in ids bits 8..0, spin speed in `timer` | game state | 4a's `ActorIds` light; `timer` (T25) |
| bits: +0x64 16, 19, 20; +0x74 20; +0x7C 12 | game state | 4a's views (R-view): `hidden_for_respawn`, `falls`, `sparkles`, `wants_attention`, `on_screen` |
| the seed's variant (+0x74 bits 15..7) | placement | N22 the variant (4a's view) |
| `D_80800290_chdoubloon` (quick row), `D_80800378_chcheatopage` (exclusion row), `D_808003E0`/`EC_chhoneycarrier` (light colour, radii), `D_808001F8_chtransparencypot` (sound script), the seed's `D_80800BD0` (animation table), `D_80800BE0`, `D_80800BF4` (footstep windows), and the six descriptors | initialised data | `DoubloonData`, `CheatoPageData`, `EmptyHoneycombData`, `InvisibilityPotData`, `BeanSeedData` (T1..T5); the descriptors are the `ActorInfo`s |
| the patch's `D_80800C48`, `D_80800C54` and functions `80800328`..`80800A0C`, `_entrypoint_1` of `ch/beanstalkseed.c` | – | 5a-4's (`beanstalk_patch`); no shared variable between seed and patch: the patch spawns the thrown bean (0x481, `pickups`) through the kit's item calls |
| flags 0x666, 0x663, 0x67, 0x6BE, 0x33D.. | game state in flags | `GameFlag` constants |

## 4. Types (ids T)

T1 `DoubloonData { collect_sound: SoundRowRef }`; T2 `CheatoPageData {
excluded: [u8; 1] }` (the row; [A] one row); T3 `EmptyHoneycombData {
light_colour: [u32; 3], light_radii: [f32; 2] }`; T4
`InvisibilityPotData { touch_sound: SoundScriptRef }`; T5 `BeanSeedData
{ animations: AnimationTableRef, step_windows: ([f32; 5], [f32; 3]) }`.
None of the kinds has a block of its own (no `KindState`).

## 5. Functions (ids F)

| Id | Original | Signature | Status |
|---|---|---|---|
| F1 | the six getters | `doubloon_entry`/`_info`, `big_top_ticket_entry`/`_info`, `cheato_page_entry`/`_info`, `empty_honeycomb_entry`/`_info`, `invisibility_pot_entry`/`_info`, `bean_seed_entry`/`_info` | ported |
| F2 | C4 | `doubloon::spin<W: DoubloonWorld>(world, actor)` (also `pickups`' C10) | ported |
| F3 | the hooks C1..C3, C5, C7..C15, C17..C29 | private hooks per module (`first_update`, `update`, `draw`, `on_message`); `cheato_page::collect(world, actor, toucher)`, `excluded(data, index) -> bool`; `empty_honeycomb::collect(world, actor, toucher)`; `invisibility_pot::set_state(world, actor, mode: u32)`, `touched(world, actor, toucher)` | ported |

Bundles: `DoubloonWorld` (`ActorWorld + ContentWorld + CollectWorld +
ViewWorld + EngineWorld + ParticleWorld`); the others `PickupKindsWorld`
(`ActorWorld + ContentWorld + CollectWorld + ProgressWorld +
PlayerWorld + CutsceneWorld + LightServices + EngineWorld + ParticleWorld
+ SoundWorld + AnimationWorld`). Plan check 2026-12-19 (main at `bc2b2fe`): `LightingWorld` → `LightServices` (`free_light`, `func_800C8B84`);
`RngWorld` → `EngineWorld`; `KitAudioWorld` → `SoundWorld +
AnimationWorld`.
`ContentWorld` is K0's (5-0 T4).

## 6. The cut

One unit of six small modules: all are simple collectibles of the N-15
pattern (the pot is a pickup with an effect, no collection) and each TU
is under 140 lines. The seed's four functions only (the brief: the
patch is 5a-4's); the whole TU was read.

## 7. Idioms

Each kind's collection is one call of D1's `run` with a `const` step
list (or a list on the stack where a flag depends on the variant). The
Cheato page's tutorial branch and the honeycomb's light stay in the
kind around the call, in the original's order.

## 8. Names (ids N)

N1 the six module names above; the Cheato page's TU is `eatopage.c` in
the decomp (module `cheato_page`). N2 messages: `COLLECTIBLE_FALLS`,
`COLLECTIBLE_NUMBER`, `COLLECTIBLE_SPARKLES`, `COLLECTIBLE_LIGHT` (the
demand of `collectibles.md`).

## 9. For the specification and the adapter

Adapter: the indexes in `target_pitch`/`target_yaw` as words (the
honeycomb's as a float); the honeycomb's light in the ids; the pot's
respawn time in the yaw; the seed's variant. The descriptor of the pot
has a word that the decomp writes as an address plus an offset (a plain
number in the image) [A].

## 10. Considered and rejected

R1 one module `simple_pickups` with the kinds as variants — rejected:
six descriptors, different hooks. R2 the seed with the patch in one
module — rejected by the brief (the patch is 5a-4's).

## 11. Open questions (ids Q)

None.

## 12. Checks

The brief's §10 list, ticked for this unit with what was not checked: `collectibles.md`, "Group report", G3.

Unit tests: C16 with the row's value and others; C14's branches (fifth
page, excluded, flag already set); C23's modes; D1's call order per
kind. Fuzz: C4 and C20 with random draws.

## 13. Main at `bc2b2fe` (plan check 2026-12-19)

The group's table of callee names and main's items is `collectibles.md`
§13; main's names hold. This unit's own points:

- `Actor::word_of(target_yaw)` → K0's `bt_game_content::kind::word_of`
  (5-0 T26).
- `request_player`, `release_player` → `PlayerWorld::set_control_lock`;
  `angles_to` → `bt_core::math::angle::pitch_and_yaw_between_points`;
  `free_light` → `LightServices::free_light`.
- `beanstalkseed`: the tool counts 4 of `ch/beanstalkseed.c`'s 10
  functions here (the other 6 are 5a-4's `beanstalk_patch`).

## Decision round 5a (2026-12-19, provisional)

Decided provisionally by the coordinator (the author's rule of 2026-12-19); rows in `claude-workspace/wave5/coord/plancheck/DECISIONS_5A_DRAFT.md`. Where this section and the text above differ, this section holds.

- **Order (D-W5-33).** Before this unit: `pickups`.
- **Flag names (D-W5-8, D-W5-9).** PS-1 (a pre-step before the group units) adds the neutral accessors by storage: lifecycle bit 20 `LifecycleFlags::kind_latch`, bit 19 `kind_latch_2` (main's `ambient_alternate` and `loop_volume_raised` become the effects kinds' private views), bit 24 `lifecycle_bit_24`, bits 28..27 the setter `set_controller`; ids bits 8..0 `ActorIds::kind_value` (no longer K0c's); presentation bits 23..20 `PresentationFlags::kind_index`, bit 2 `presentation_bit_2`; behaviour bit 29 `BehaviourFlags::kind_behaviour_bit_29`; the marker word +0x28 bits 12 and 13 `marker_bit_12`, `marker_bit_13`; the marker +0x18 bits 20..17 `contact_kind` (each with its setter). Where this plan calls one of them "not on main", "missing", "W-3" or "K0c adds it", PS-1 holds; each kind wraps the accessor in its private view by meaning. Bits main names after a framework decider keep main's name (territory 17 `cutscene_only`, behaviour 30 `talk_latched`, lifecycle 16 `visible`); the kind's view wraps them.
- **Message 0x0B (D-W5-10).** `Message::SHOT_END`, added by PS-1 (with `pod.rs`'s literal and `heal.rs`'s local `CANCEL` pointed at it). Where this plan says it is not in the catalogue, PS-1 holds.
- **Shared up-calls (D-W5-19).** PS-2 adds to the owner traits, with the stubs of every implementor: `SoundWorld::{set_default_sound, set_default_volume, set_default_pitch, play_sound_list, play_sound_with_pitch_and_volume, play_packed_sound, play_packed_positional_sound, play_sound_script, play_positional_sound_muffled, play_positional_sound_muffled_underwater, set_source_position, set_source_audible_range, stop_source}`, `ModelRenderWorld::{set_extra_scale, set_fade_color}`, `ViewWorld::{current_view_rotation, current_view_sees_sphere}`, `SessionWorld::unlock_frontend_entry`, and 5d-1's `tannoy::announce` with `TannoyWorld` (D-W5-20). Where this plan calls one of them missing, plans an R-up for it in this unit, or names it as if it were on main, PS-2 holds and this unit uses PS-2's name.
