# Plan: `collectibles::jiggy`, `jiggy::collect`, `jiggy::dance`, `jiggy::bits`, `jiggy::unlock_notice`, `collectibles::dummy_jiggy` (from `ch/jigsaw.c`, `ch/jigsaw/collect.c`, `ch/jigsaw/dance.c`, `ch/jigsaw/bitcont.c`, `ch/dummyjigsaw.c`; decomp `3b88d22`)

> **Decision round 5a (2026-12-19, provisional):** the decisions in the
> section "Decision round 5a" at the end of this plan override its text
> where the two differ (`claude-workspace/wave5/coord/plancheck/DECISIONS_5A_DRAFT.md`).

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

The group's progress note and group-wide questions are in `collectibles.md`.

## 1. Summary

| Module | Kinds (actor id) | What |
|---|---|---|
| `jiggy` | the jiggy (0x21F) | spins, twinkles, may fall to the floor or follow the registry's movable slot, carries a light; collected on `TOUCHED` (registry, autobaddies notice) and on `AFTER_LOOP` (0x3D, D-W5-25; starts `collect`, deletes itself) |
| `jiggy::collect` | the collect sequence (0x4EF) | the jiggy circles above the player on a rising arc with rising-pitch sounds, then spins up and vanishes in sparkles; jingle, music restored. Owns 5-0 §5.2's `start` |
| `jiggy::dance` | the dance jiggy (0x22C) | follows the player's hand and animation during the jiggy dance; driven by `bs/jig.c` (4d S2: `signal_jiggy_dance`) |
| `jiggy::bits` | the container (0x180), the piece (0x17F) | a jiggy in pieces: the container spawns the missing pieces at three markers, each piece bounces and is picked up near; the last gives the jiggy |
| `jiggy::unlock_notice` | the notice (0x524) | shows a text once and unlocks a replay entry; deleted in replay mode |
| `dummy_jiggy` | the dummy (0x298) | spins and twinkles; deleted on `TOUCHED` when bit 20 is set |

## 2. Contract (ids C)

| Id | Original | Reads / writes | Calls | Stop points | Raw, wraps | Domain; adapter; not observable |
|---|---|---|---|---|---|---|
| C1 | `func_80800000_chjigsaw` (the touch arm) | r `jiggy_index` | `may_collect(actor, toucher)` (`func_8010A6B0`, the toucher from the argument's record +0x1A >> 5); `!progress_flag(0x665)` → `defer_message(0)`, `mark_collected(jiggy)`, `autobaddies_notice` (`_suautobaddies_entrypoint_3`) | none | the record's halfword | A: the touch argument is a record (4a g3's `TOUCHED`) |
| C2 | `func_80800070_chjigsaw` (first update) | r `jiggy_index`, `timer` | `collected_state` (P1-24) → `mark_for_deletion`; else `set_jiggy_marker`, `timer ≠ 0` → `play_fanfare(0x18)` (`func_800FC6B0`), `set_jiggy_position` | **the float-to-integer conversion of `target_pitch`** | `target_pitch` holds the number as a float | O9: a stored float beyond the word range (not reachable: written from the registry's numbers) |
| C3 | `func_8080011C_chjigsaw` | r/w `target_yaw` | `frame_delta` | none | – | wraps once at 360 |
| C4 | `func_8080017C_chjigsaw` (on remove) | r `light` (ids bits 8..0) | `set_jiggy_marker(None)`; light ≠ 0 → `free_light` | as C2 | – | [D] declared `int` without a result |
| C5 | `func_808001D0_chjigsaw` (second update) | – | `update_animation` (`func_80105834`), C3 | none | – | – |
| C6 | `func_808001F8_chjigsaw` (update) | r/w position, `timer`; r movable bit (+0x78 bit 3), `falls` (+0x64 bit 19), on-screen (+0x7C bit 12), state, light, local word 7 | movable: `set_jiggy_position`; else falls: floor probe ±100 (`func_800BEF00`) → snap or fall by local word 7 × dt; on screen: 4 × (`random < 0.015` → twinkle at a random point 40 from the centre); `timer > 0`: `random` against two thirds of it → emitter with the generic list, `timer -= dt`; state 1: the light above, C3 | none | – | the random draws: compared through the seed |
| C7 | `func_808004A0_chjigsaw` (draw) | r `target_yaw`, scale | the standard pre-draw, `set_pre_draw_hook(func_801015D0)`, `draw_model(position, (0, spin, 0), scale, model_of(marker))` | none | – | display list |
| C8 | `func_80800518_chjigsaw` (message hook) | w `falls`, `target_pitch`, `timer`, light | `TOUCHED` C1; `COLLECTIBLE_FALLS` (0x12) `falls := argument`; `COLLECTIBLE_NUMBER` (0x13) `target_pitch := argument as f32`; `COLLECTIBLE_SPARKLES` (0x14) `timer := 3 or 0`; `AFTER_LOOP` (0x3D, D-W5-25) `collect::start(self, jiggy, territory bit 0)`, `mark_for_deletion`; `COLLECTIBLE_LIGHT` (0x55) `light := new_light`, `set_up_light`, the light above. Reply 1; else 0 | none | – | – |
| C9 | `func_808006CC_chjigsaw` (notice update) | – | `in_replay_mode` → delete; else `dialog_free` (`subaddiedialog_16`), `show_text(0xD0A at the position)` (`_11`) → `unlock_replay(0x85)` (`gcfrontend_9`), delete | none | – | – |
| C10 | `func_8080000C_chjigsawcollect` (first update) | w `JiggyCollect` | `light_row(jiggy)` → `new_light`, `set_up_light`, light at the position; else light 0; angles; `start_track(0x1C)`, `start_track(5)`; bit 20 | none | – | K&R |
| C11 | `func_808000CC_chjigsawcollect` (update) | r/w `JiggyCollect`, yaw, position | the player's position +120; state 1: orbit += 600·dt, arc += 60·dt; arc ≥ 90: `start_animation(2)`, bit 20 → `fade_track(0x1C)`, `restore_track`; quick sound; else a zero crossing of the orbit's sine below arc 70 → `set_sound_pitch(remap(…))`, quick sound; normalised angles; yaw to the player; C15 at a twinkle point. State 2: `approach(spin, 1600, dt·1000)`, yaw += dt·spin, 4 twinkle draws; every fourth frame C15; spin at 1600: sparkle burst, light fades (`chlightfader_1`), delete. Always: the position on the arc around the player, the light above | none | – | the frame counter's low bits (`func_8001210C(3)`) |
| C12 | `func_80800524_chjigsawcollect` (on remove) | w light, bit 20 | `free_light`; bit 20 → `fade_track(0x1C)`, `restore_track` | none | – | – |
| C13 | `func_808005A4_chjigsawcollect` (message hook) | – | – | none | reply 0 | – |
| C14 | `chjigsawcollect_entrypoint_1` (`collect::start`) | w the new actor's territory bit 0, its block's jiggy | `spawn_at_actor(0x4EF, spawner)` (`func_80108528`) | none | – | the spawn never fails in the original (it writes through the result) |
| C15 | `func_808005B8_chjigsawcollect` | – | `emit_preset(point, …, row)` (`func_800BBCB8`) | none | – | [D] `int` without a result |
| C16 | `func_80800000_chjigsawdance` (first update) | w light | as C10's light part on `target_pitch` | as C2 | – | – |
| C17 | `func_808000AC_chjigsawdance` (on remove) | w light | `free_light`; light := 0 | none | – | [D] no result |
| C18 | `func_808000F0_chjigsawdance` (update) | r/w light, position, yaw | light: animation progress > 0.85 → `free_light`; else the player's anchor 7; states 2, 4: `player_sense_position`, `player_yaw`; 2: index, 2..4: start time from the player's animation, duration 1000, start | none | – | – |
| C19 | `chjigsawdance_entrypoint_0` | w `target_pitch` | – | none | the number as a float | [D] `s32` without a result |
| C20 | `chjigsawdance_entrypoint_1` (`signal_jiggy_dance`) | as C18 | 3 (in state 1): `start_animation(2)`, playback once; 2: state 3; 1: state 4; 4: as C18's state 4 once; 5: light freed, `delete_by_marker` | none | – | signals 1..5 and others (nothing) |
| C21 | `func_80800000_chjigsawbitcont` | r the row's flag | `start_animation` [D: no arguments]; mode 2 and `!progress_flag(row.done)` → `set_progress_flag`, `defer_message(0)` | none | – | [D] the first call's arguments pass through |
| C22 | `func_80800084_chjigsawbitcont` (container's message hook) | r/w `JiggyBits::collected` | `AFTER_LOOP` (0x3D; provisional, D-W5-25): argument -1 → `collect::start(self, row.jiggy, false)`; else per piece: flag set → count, else C30(piece, argument). 0xA: `!` bit 21 of +0x74 → `func_80100120`; argument = variant and `!progress_flag(row.seen)` → C21(2). Reply 1; else 0 | none | – | K&R; [A] variant 0 only (one row) |
| C23 | `func_80800214_chjigsawbitcont` (container update) | r/w local word 4 (the cue), bit 20 | cue -= dt; below 0: 0, bit 20 clear, missing pieces and `track_playing(5)` → `fade_track(5)`, `restore_track(5)` | none | – | – |
| C24 | `func_808002E4_chjigsawbitcont` (container first update) | w the variant, `JiggyBits` | variant − 50 ≠ 0 → delete; `collected_state(row.jiggy)` → delete; count 0; `find_markers(0x312, 3)` → the points; `progress_flag(row.seen)` → `defer_message(1)` | none | – | [D] `D0B68` gets a third argument; [A] one row |
| C25 | `func_8080040C_chjigsawbitcont` (piece collected) | r/w the container's count, cue, bit 20 | `actor_of_marker(partner)`; `set_progress_flag(row.pieces + number)`; last: `mark_collected`, `start_track(5)`, `defer_message(container, -1)`; else the cue from the ratio, `start_track(5)` or `set_track_volume(5, max, 8000)` | none | – | – |
| C26 | `func_80800570_chjigsawbitcont` (piece state) | w bounce count (+0x79 bits 7..4), local word 3, position | `start_animation(state)`; 2: 3 bounces, a random height, `kit::bounce::start`, bit 16; 3: home, `clear_activity_radius(false)` (P2-25); 4: home, bit 16 | none | – | – |
| C27 | `func_80800634_chjigsawbitcont` | – | in view within 50 and every fourth frame and `random < 0.1` → `emit_preset`; `player_within(position, 50)` (`func_8010C9B0`) → C25, delete | none | – | K&R |
| C28 | `func_808006D8_chjigsawbitcont` (piece update) | r/w `timer`, +0x65 bit 0, bounce count, rotation | 1: bit clear, wait `timer`, then C26(2); 2: C27, bounces ≥ 3: `kit::bounce::landed` → 2, sound; spin; else `kit::bounce::step` → count down, at 0 C26(3); sound; 3, 4: C27 | none | – | – |
| C29 | `func_80800868_chjigsawbitcont` (piece first update) | w scale, local words 7 and 3 (the bounce's gravity and speed) | – | none | – | – |
| C30 | `func_80800890_chjigsawbitcont` (spawn a piece) | w the piece's number, home, partner, `timer` | `spawn_at_actor(0x17F, container)`; `random_in(row.delay)`; mode 0: `clear_activity_radius(true)`; 1: C26(4) | none | – | modes 0, 1, other (nothing) |
| C31 | `func_80800000_chdummyjigsaw` (update) | r/w yaw | on screen: 4 twinkle draws (sprite 0x9E2); yaw += 230·dt, `normalize_degrees` | none | – | – |
| C32 | `func_80800128_chdummyjigsaw` (message hook) | r bit 20 | `TOUCHED` and bit 20 → `delete_by_marker`; 1; else 0 | none | – | – |
| C33 | the getters (`chjigsaw_entrypoint_0`, `chjigsaw_entrypoint_1`, `chjigsawcollect_entrypoint_0`, `chjigsawdance_entrypoint_2`, `chjigsawbitcont_entrypoint_0`, `chjigsawbitcont_entrypoint_1`, `chdummyjigsaw_entrypoint_0`) | – | – | – | – | unit tests (K2) |

Exceptions: **O9:** C2, C16 (the index's conversion; the actor exists,
nothing else written). **O8:** none.

## 3. State (ids T)

| Original | Class | Becomes |
|---|---|---|
| +0x50 (`target_pitch`) of the jiggy and the dance jiggy | game state | the jiggy's number as a float; view `jiggy_number(actor) -> u32` (R-view; 5-0 T26's kin, a value conversion, not the word) |
| +0x54 (`target_yaw`) of the jiggy | game state | the spin; view `spin` |
| +0x58 | game state | T25 `Actor::timer` (the sparkle time; the piece's delay) |
| +0x64 bits 19, 20; +0x78 bit 3; +0x6C bits 8..0 | game state | views `falls`, `tracked` (4a's +0x64 bit 20 view where it has one), `movable`, `light: Option<LightId>` |
| the collect sequence's block 0 (0x14) | game state | `JiggyCollect { arc, orbit, spin, jiggy: u32, light: Option<LightId> }` (T1) |
| the container's block 0 (three points, +0x24 count) | game state | `JiggyBits { points: [Vec3; 3], collected: i16 }` (T2) |
| the container's local word 4 | game state | `JiggyBitsCue { cue: f32 }` (T3, the actor's local block) |
| the jiggy's local words 4..6 and 7 | game state | `JiggyLocal { travel_step: Vec3, fall_speed: f32 }` (T7, P2-17): words 4..6 the travel step that 5c-5's Ssslumber writes and reads through `local_mut` (the jiggy does not read it); word 7 the fall speed (C6) |
| the piece's local words 0..2, 3, 7 | game state | `JiggyPiece { home: Vec3, height: f32, … }` embedding 4a's bounce state (`Embeds<Bounce>`) (T4) |
| the descriptors, `D_808006B8`/`C4` (sound rows), `D_808006D0` (emitter preset), `D_808009A0`, `D_80800A00`, `D_808009A8` (one row) | initialised data | `JiggyData`: `collect_sounds`, `collect_sparkle`, `bits_rows: Vec<JiggyBitsRow>` (T5) |

## 4. Types (ids T)

T1 to T4 as above (`Clone, Debug, Default, PartialEq`, pub fields, O11).
T5 `JiggyBitsRow { jiggy: u32, pieces: i16, delay: (f32, f32), seen:
GameFlag, first_piece_flag: GameFlag }`. T6 the signal of the dance:
`DanceSignal(pub i32)` with `START`, `HOLD`, `RAISE`, `FOLLOW`, `END`
(1..5; O2, other values do nothing). T7 `JiggyLocal` (§3, P2-17).

## 5. Functions (ids F)

| Id | Original | Signature | Status |
|---|---|---|---|
| F1 | `chjigsaw_entrypoint_0` | `jiggy_entry<W>() -> KindEntry<W>`, `jiggy_info<W>() -> ActorInfo<W>` | ported |
| F2–F8 | C1 to C8 | private hooks `on_touch`, `first_update`, `spin`, `on_remove`, `second_update`, `update`, `draw`, `on_message` (`fn(&mut W, ActorIndex, …)`) | ported |
| F9 | `chjigsaw_entrypoint_1`, `func_808006CC_chjigsaw` | `unlock_notice::notice_entry`, `_info`, hook `update` | ported |
| F10 | `chjigsawcollect_entrypoint_1` | **`collect::start<W: JiggyWorld>(world: &mut W, spawner: ActorIndex, jiggy: CollectibleRef, territory_bit0: bool)`** (5-0 §5.2) | ported; fixed |
| F11 | C10 to C13, C15, `_entrypoint_0` | `collect_entry`, `_info`, hooks; `sparkle_at(world, point)` | ported |
| F12 | `chjigsawdance_entrypoint_0` | `dance::set_jiggy(world, actor: ActorIndex, jiggy: u32)` | ported |
| F13 | `chjigsawdance_entrypoint_1` | **`dance::signal(world, actor: ActorIndex, signal: DanceSignal)`**; 4d S2 calls it as `JiggyDanceServices::signal_jiggy_dance(jiggy: ActorIndex, signal: i32)` (on main in `actors::player::states::jiggy_dance`; was `CollectiblesWorldS2::signal_jiggy_dance`, plan check 2026-12-19); bt_game's impl forwards to this with `DanceSignal(signal)` | fixed |
| F14 | C16 to C18, `_entrypoint_2` | `dance_entry`, `_info`, hooks | ported |
| F15 | C21 to C30, the two getters | `bits::container_entry`, `piece_entry`, hooks; `piece_collected(world, piece)`, `set_piece_state(world, piece, state)`, `spawn_piece(world, container, number, mode)`, `try_pick_up(world, piece)`, `set_container_state(world, container, mode)` | ported |
| F16 | C31, C32, getter | `dummy_jiggy_entry`, `_info`, hooks | ported |

`JiggyWorld`: `ActorWorld + ContentWorld + CollectiblesWorld +
ProgressWorld + MusicWorld + LightServices + ParticleWorld + PlayerWorld +
FrameworkWorld + EngineWorld + SessionWorld + DialogWorld + EffectsWorld`
(K3 bundle, blanket impl). Plan check 2026-12-19 (main at `bc2b2fe`): `LocalsWorld` dropped (K0's
free accessors `local`, `local_mut`, `block`, `block_mut` in
`actors::framework::local`, bounded by `ActorWorld`); `LightingWorld` → `LightServices` (`subsystems::effects::lights`, the point
lights; `chlightfader_1` is `EffectsWorld::fade_out_light`); `EngineWorld`
(random, frame time), `SessionWorld` (`in_replay_mode`) and `DialogWorld`
(`kit::talk`) added.
`ContentWorld` is K0's (5-0 T4).

## 6. The cut

One unit: the five TUs are one family (the jiggy, its sequence, its
dance double, its pieces, a dummy); the notice is the jigsaw TU's second
kind and stays beside it (mapping: `jiggy::unlock_notice`).

## 7. Idioms

The light's "claim, set up, place above" (C8, C10, C16) is one helper
`attach_light(world, actor, jiggy) -> Option<LightId>`; the four twinkle
draws (C6, C11, C31) are `twinkle_around(world, actor, chance, radius,
sprite)` (R-helper, the draws in the original's order).

## 8. Names (ids N)

N1 message constants (demand on `impl Message`, 4a N33):
`COLLECTIBLE_FALLS` 0x12, `COLLECTIBLE_NUMBER` 0x13,
`COLLECTIBLE_SPARKLES` 0x14, 0x3D `Message::AFTER_LOOP` (no alias
`COLLECT`; provisional, D-W5-25), `COLLECTIBLE_LIGHT` 0x55,
`COLLECTIBLE_COLLECTED` 0xB7 (the registry's broadcast). N2 `DanceSignal`.
N3 actor ids `JIGGY`, `JIGGY_COLLECT`, `JIGGY_PIECE` in `actor_ids`.

## 9. For the specification and the adapter

Adapter: the collect block and the container's points (block 0), the
light ids by number, the dance signal by value. `territory_bit0` is
written into the sequence's +0x73 bit 0 and read by no function of the
TU [A]. Not observable: the emitter and twinkle handles.

## 10. Considered and rejected

R1 one kind with a variant for the dummy (rejected: a different
descriptor and no registry). R2 `start` returning the actor (rejected: no
caller uses it; O6 applies to results the original has).

## 11. Open questions (ids Q)

- **Q-5a5-7 (to 5d-3, `ch/oildrill.c`).** `collect::start` is called
  with the oil drill's actor as the spawner and `territory_bit0 = false`.
  Recommended: so.
  **Settled (2026-12-12, P3-05):** answered by 5d-3 (`oil_drill.md`):
  agreed.

## 12. Checks

The brief's §10 list, ticked for this unit with what was not checked: `collectibles.md`, "Group report", G3.

Unit tests: the getters' descriptors; `DanceSignal` 1..5 and 6. Fuzz:
the sequence's update over (state 1, 2) × arc and orbit near the marks;
the piece's bounce counts 0..3.

## 13. Main at `bc2b2fe` (plan check 2026-12-19)

The group's table of callee names and main's items is `collectibles.md`
§13; main's names hold. This unit's own points:

- F13: main's `JiggyDanceServices::signal_jiggy_dance(jiggy:
  ActorIndex, signal: i32)` and `collected_in_world(category: i32, world:
  i32)` (`actors::player::states::jiggy_dance`), forwarded by bt_game.
- Messages: 0x12, 0x13, 0x14, 0x55, 0xB7 are not in main's catalogue;
  the registry (`collectibles.md`, the first unit that sends them) adds
  them to `impl Message`. 0x3D: main's `Message::AFTER_LOOP`, no alias
  (Q-PC5-5; provisional, D-W5-25).
- `_gcfrontend_entrypoint_9` (C9's unlock): no game up-call on main (only
  `TickerServices::unlock_in_frontend` of the intro ticker): one method in
  `JiggyWorld` (record M-5).
- K0: `KindEntry`, `Embeds<Bounce>` (`Bounce` is
  `subsystems::physics::bounce::Bounce` on main), the local accessors.

## Decision round 5a (2026-12-19, provisional)

Decided provisionally by the coordinator (the author's rule of 2026-12-19); rows in `claude-workspace/wave5/coord/plancheck/DECISIONS_5A_DRAFT.md`. Where this section and the text above differ, this section holds.

- **Order (D-W5-33).** Before this unit: K0a, `collectibles`, PS-2.
- **M-5 (D-W5-19).** The unlock notice is PS-2's `SessionWorld::unlock_frontend_entry`; the bundle names `SessionWorld`.
- **Q-PC5-5 (D-W5-25).** 0x3D is `Message::AFTER_LOOP`, no alias.
- **Flag names (D-W5-8, D-W5-9).** PS-1 (a pre-step before the group units) adds the neutral accessors by storage: lifecycle bit 20 `LifecycleFlags::kind_latch`, bit 19 `kind_latch_2` (main's `ambient_alternate` and `loop_volume_raised` become the effects kinds' private views), bit 24 `lifecycle_bit_24`, bits 28..27 the setter `set_controller`; ids bits 8..0 `ActorIds::kind_value` (no longer K0c's); presentation bits 23..20 `PresentationFlags::kind_index`, bit 2 `presentation_bit_2`; behaviour bit 29 `BehaviourFlags::kind_behaviour_bit_29`; the marker word +0x28 bits 12 and 13 `marker_bit_12`, `marker_bit_13`; the marker +0x18 bits 20..17 `contact_kind` (each with its setter). Where this plan calls one of them "not on main", "missing", "W-3" or "K0c adds it", PS-1 holds; each kind wraps the accessor in its private view by meaning. Bits main names after a framework decider keep main's name (territory 17 `cutscene_only`, behaviour 30 `talk_latched`, lifecycle 16 `visible`); the kind's view wraps them.
- **Message 0x0B (D-W5-10).** `Message::SHOT_END`, added by PS-1 (with `pod.rs`'s literal and `heal.rs`'s local `CANCEL` pointed at it). Where this plan says it is not in the catalogue, PS-1 holds.
- **Shared up-calls (D-W5-19).** PS-2 adds to the owner traits, with the stubs of every implementor: `SoundWorld::{set_default_sound, set_default_volume, set_default_pitch, play_sound_list, play_sound_with_pitch_and_volume, play_packed_sound, play_packed_positional_sound, play_sound_script, play_positional_sound_muffled, play_positional_sound_muffled_underwater, set_source_position, set_source_audible_range, stop_source}`, `ModelRenderWorld::{set_extra_scale, set_fade_color}`, `ViewWorld::{current_view_rotation, current_view_sees_sphere}`, `SessionWorld::unlock_frontend_entry`, and 5d-1's `tannoy::announce` with `TannoyWorld` (D-W5-20). Where this plan calls one of them missing, plans an R-up for it in this unit, or names it as if it were on main, PS-2 holds and this unit uses PS-2's name.
