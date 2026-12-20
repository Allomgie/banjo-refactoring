# Plan: `collectibles::pickups` (from `ch/pickups.c`; decomp `3b88d22`) and the N-15 helper

> **Decision round 5a (2026-12-19, provisional):** the decisions in the
> section "Decision round 5a" at the end of this plan override its text
> where the two differ (`claude-workspace/wave5/coord/plancheck/DECISIONS_5A_DRAFT.md`).

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

The group's progress note and group-wide questions are in `collectibles.md`.

## 1. Summary

| Module | Kinds (actor id) | What |
|---|---|---|
| `pickups` | 11 thrown pickups: 0x1D9, 0x3CA, 0x3CB, 0x481, 0x4E2, 0x4E3, 0x4E4, 0x4D7, 0x515, 0x516, 0x4B7 | an item that a character throws in a ballistic arc: it flies to a point, lands (a landing sound by kind), lies there, may be held by the player (it follows the player and is thrown again on a request bit), and on `TOUCHED` gives the player its item by actor id and is deleted. Kind 0x4E4 also spins as the doubloon; the kind with marker 0x1DD deflects |
| `pickups::collect` (N-15) | – | the helper of the simple pickups: the collection's steps as a list run in order (decision D1) |

The kinds share every hook; they differ in the descriptor (model, size,
flags) and in four `match`es on the actor id. One `ActorInfo` per kind,
one set of hooks (as `nests`).

## 2. Contract (ids C)

| Id | Original | Reads / writes | Calls | Stop points | Raw, wraps | Domain; adapter; not observable |
|---|---|---|---|---|---|---|
| C1 | `func_80800084_chpickups` (message hook) | r +0x64 bit 23 (`held_on_set_up`) | `TOUCHED` → C2, reply 1; `ACTIVATED` (0x95): bit 23 → `hold_item(main_player, 0, 0)` (`func_800F822C`), `start_animation(3)`; reply 1; else 0 | none | – | the argument is unused |
| C2 | `func_80800110_chpickups` (collect) | r state, actor id | states 1, 2 only: id 0x1D9 → `sparkle(position, 5)` (`_fxsparkle_entrypoint_1`), `play_fanfare(0xE)`; `give_carried(main_player, actor id)` (`func_800F6388`); `mark_for_deletion` | none | – | states 3..5: nothing |
| C3 | `func_808001A0_chpickups` (throw) | w block words 0..2 (`landing`), 3..5 (`velocity`), `timer`; r position | `actor_of_marker`; `to_whole(target)` (`func_800EE904`); ids other than 0x4E2, 0x4B7, 0x4E3, 0x4E4, 0x515, 0x516 → `note_thrown(id)` (`func_800900D0`); `start_animation(4)`; the frame count: from vy 28 down by 5 per frame until below the target and falling; horizontal speed = distance / frames; `scale_vec(velocity, 30)` (`func_800EF334`); `timer := frames × 30` | none (the loop ends: y falls without bound) | the target's whole-number copy | O8: the loop; the count is a float |
| C4 | `func_80800344_chpickups` | – | `start_animation(2)` | none | – | K&R |
| C5 | `func_80800364_chpickups` (flight) | r/w position, `velocity`, bits 22, 23 of +0x64 | `frame_delta`; vy −= 150 × 30 × dt; position += velocity × dt; below `landing.y` and falling: landing sound by id (0x481 its row, the seven ids 0x3CA, 0x3CB, 0x4B7, 0x4D7, 0x4E2..0x4E4 none, else the other row, `kit::audio_quick::play_row`); y := landing; state 4 and the marker's model 0x67 (the check against 0x37 is always true when 0x67) → `send_to_actor_id(0x4A5, 0x7D, 0)`, `mark_for_deletion`; bits 22, 23 := 0; `start_animation(2)` | none | – | [D] the first comparison is redundant |
| C6 | `func_80800528_chpickups` (held) | r bit 22 | `held_marker()` (`func_8008FDEC`) ≠ own marker → `lose_carried(main_player, id)` (`func_800F63E0`), `mark_for_deletion`; else bit 22 → `player_position(main_player)` (`func_800F5D44`), C3 to it | none | – | – |
| C7 | `func_808005B8_chpickups` (deflect) | r state | `set_collidable(on)` (`func_8010A5B0`); state 2 → `kit::deflect::check(position, radius, 0, height, 8 or 10)` (`_sudeflect_entrypoint_1`, `func_80103EF4`, `func_80103EAC`) | none | – | – |
| C8 | `func_80800638_chpickups` (update) | r bit 17, state, marker's id | not bit 17: 5 → C4, 1 and 4 → C5, 3 → C6; marker 0x1DD: `progress_flag(0x5A)` → C7(false); `player_is(BK, BANJO)` (`func_80090178`) → C7(true); else C7(false) | none | – | – |
| C9 | `func_80800734_chpickups` (first update of 0x4E4) | w pitch := 0 | – | none | – | – |
| C10 | `func_80800740_chpickups` (update of 0x4E4) | – | C8, `doubloon::spin` (`chdoubloon_entrypoint_1`) | none | – | K&R |
| C11 | `chpickups_entrypoint_0`, `chpickups_entrypoint_1`, `chpickups_entrypoint_2`, `chpickups_entrypoint_3`, `chpickups_entrypoint_4`, `chpickups_entrypoint_5`, `chpickups_entrypoint_6`, `chpickups_entrypoint_7`, `chpickups_entrypoint_8`, `chpickups_entrypoint_9`, `chpickups_entrypoint_10` | – | – | – | – | unit tests (K2) |
| C12 | N-15 helper (`collect`) | the steps' state | runs D1's steps in order | none | – | new code; each member's order is its original's |

Exceptions: **O8:** C3's loop (always ends). **O9:** none.

## 3. State (ids T)

| Original | Class | Becomes |
|---|---|---|
| block +0x18 words 0..2, 3..5 (`PickupsData`), words 6, 7 (not touched) | game state | `ThrownPickup { landing: Vec3, velocity: Vec3 }` (T1; words 6, 7 named `unused_6`, `unused_7`: L1) |
| +0x64 bits 22 (`throw_requested`), 23 (`held_on_set_up`), 17 | game state | views of 4a's `LifecycleFlags` (R-view) |
| `timer` (+0x58) | game state | T25 |
| `D_80800AA8`, `D_80800AB8` (landing rows), the 11 descriptors | initialised data | `PickupsData { landing_rows: [SoundRowRef; 2] }` (T2); the descriptors are the `ActorInfo`s |

## 4. Types (ids T)

T1 `ThrownPickup`; T2 `PickupsData`; T3 the N-15 step:

```rust
pub enum CollectStep {
    FirstTimeDialog { topic: GameFlag, mode: u32 },          // sudialog_0
    LaterFirstTimeDialog { delay: f32, topic: GameFlag },    // schedule (func_800C9E20) of sudialog_0
    Talk { text: TextId, mode: u32, at_actor: bool, extra: u32 }, // subaddiedialog_11
    SetFlag(GameFlag),                                       // func_800DA544
    MarkCollected(CollectibleCategory),                      // D0BD4, with the caller's index
    AddItem(ItemId),                                         // D1844 (add_items(item, 1))
    Fanfare(i32),                                            // func_800FC6B0
    Track(i32),                                              // func_800FC660
    TrackAt { track: i32, volume: i32 },                     // func_800FC63C
    Burst(ParticleScriptRef),                                // func_800BBCB8 at the position
    QuickSound(SoundRowRef),                                 // subaddieaudioquick_2
    Sparkle(u32),                                            // fxsparkle_1
    NotCollidable,                                           // func_8010A570
    Delete,                                                  // func_800FFAB0
    DeleteByMarker,                                          // func_800FFA88
}
```

## 5. Functions (ids F)

| Id | Original | Signature | Status |
|---|---|---|---|
| F1 | `chpickups_entrypoint_0` … `_10` | `<kind>_entry<W: PickupsWorld>() -> KindEntry<W>`, `<kind>_info<W>() -> ActorInfo<W>` for the 11 kinds (N1) | ported |
| F2 | C1, C8, C9, C10 | hooks `on_message`, `update`, `first_update_spinning`, `update_spinning` | ported |
| F3 | C2 | `collect<W>(world, actor)` | ported |
| F4 | C3 | `throw_to<W>(world, actor, target: &Vec3)` (the original takes the marker: the caller's `actor_of_marker`) | ported |
| F5 | C4 to C7 | `rest`, `fly`, `follow_holder`, `deflect(world, actor, on: bool)` | ported |
| F6 | C12 | `pickups::collect::run<W: CollectWorld>(world, actor, index: u32, steps: &[CollectStep])` | new (D1) |

`PickupsWorld`: the K3 bundle (`ActorWorld + ContentWorld + PlayerWorld +
ProgressWorld + MusicWorld + ParticleWorld + SoundWorld + AnimationWorld +
PhysicsWorld + ViewWorld + EngineWorld`: the doubloon's spin projects
through the camera and draws twinkles).
`CollectWorld`: `ActorWorld + CollectiblesWorld + DialogWorld +
MusicWorld + ParticleWorld + SoundWorld + AnimationWorld`. Plan check 2026-12-19 (main at `bc2b2fe`): `LocalsWorld` dropped (K0's
free accessors `local`, `local_mut`, `block`, `block_mut` in
`actors::framework::local`, bounded by `ActorWorld`); `KitAudioWorld` → `SoundWorld + AnimationWorld` (the bounds of
`kit::audio::play_one_shot` and `play_one_shot_at`); `RngWorld` →
`EngineWorld`.
`ContentWorld` is K0's (5-0 T4).

## 6. The cut

One unit: one TU, the 11 kinds share all hooks. The N-15 helper lives
here as 5-0 says (`collectibles::pickups`), in a submodule.

## 7. Idioms

The four `match`es on the actor id stay `match`es over `ActorId`
constants (N1). C3's frame count stays the original's loop (O8 note).

## 8. Names (ids N)

N1 kinds by their model's thing where known, else by actor id:
`thrown_ticket` (0x4E2), `thrown_cheato_page` (0x4E3),
`thrown_doubloon` (0x4E4), `thrown_honeycomb` (0x4B7), `thrown_bean`
(0x481), `thrown_blue_egg` (0x515), `thrown_pink_egg` (0x516); the
others `thrown_1d9`, `thrown_3ca`, `thrown_3cb`, `thrown_4d7` (their
models are not named in the decomp). N2 the block's words `landing`,
`velocity`; bits 22, 23 `throw_requested`, `held_on_set_up`.

## 9. For the specification and the adapter

Adapter: the block at +0x18 words 0..5 as floats; bits 17, 22, 23 of
+0x64; `timer`. The throw's target as a whole-number vector.

## 10. Considered and rejected

R1 a helper with a fixed order (dialog, registry, item, sound, sparkle,
delete: the doubloon's and the ticket's order) — rejected: the Cheato
page, the empty honeycomb, the ice key, the eggs and the glowbo call
the same steps in other orders, and the order reaches the particle list
and the sound voices. R2 the motion (spin, sink) in the helper —
rejected: the spins differ in rate, normalisation and the twinkles'
source (camera projection, skeleton point, random point); each kind
keeps its own. R3 one `ActorInfo` with the id as a variant — rejected:
11 descriptors.

## 11. Open questions (ids Q)

None of its own. D1 (the N-15 helper) is this group's decision (5-0
N-15): **D1 (preferred)** `CollectStep` list, run in order.

## 12. Checks

The brief's §10 list, ticked for this unit with what was not checked: `collectibles.md`, "Group report", G3.

Unit tests: C3's frame count for targets above, level with and below the
start; C5's landing rows per id; D1's `run` against each member's
sequence (call order recorded). Fuzz: C5, C6 with random positions.

## 13. Main at `bc2b2fe` (plan check 2026-12-19)

The group's table of callee names and main's items is `collectibles.md`
§13; main's names hold. This unit's own points:

- `give_carried`, `lose_carried`, `note_thrown`: main's
  `actors::player::abilities::item_word`, `show_item` (`func_800F6388`,
  `func_800F63E0`; 4c's names, Q-PC5-2) and
  `PlayerWorld::main_player_use_held_item`.
- `unused_6`, `unused_7` (T1): 5-0 §4.2 (L1) says bytes no code reads are
  not fields; Q-PC5-6.
- §2 C11 names `chdoubloon_entrypoint_1`, a callee of `pickup_kinds`
  (the tool lists it as "of another TU"; it is not this unit's).

## Decision round 5a (2026-12-19, provisional)

Decided provisionally by the coordinator (the author's rule of 2026-12-19); rows in `claude-workspace/wave5/coord/plancheck/DECISIONS_5A_DRAFT.md`. Where this section and the text above differ, this section holds.

- **Order (D-W5-33).** Before this unit: K0a, `collectibles`.
- **Q-PC5-6.** Settled by L1: no `unused_*` fields; the adapter passes the words through.
- **Flag names (D-W5-8, D-W5-9).** PS-1 (a pre-step before the group units) adds the neutral accessors by storage: lifecycle bit 20 `LifecycleFlags::kind_latch`, bit 19 `kind_latch_2` (main's `ambient_alternate` and `loop_volume_raised` become the effects kinds' private views), bit 24 `lifecycle_bit_24`, bits 28..27 the setter `set_controller`; ids bits 8..0 `ActorIds::kind_value` (no longer K0c's); presentation bits 23..20 `PresentationFlags::kind_index`, bit 2 `presentation_bit_2`; behaviour bit 29 `BehaviourFlags::kind_behaviour_bit_29`; the marker word +0x28 bits 12 and 13 `marker_bit_12`, `marker_bit_13`; the marker +0x18 bits 20..17 `contact_kind` (each with its setter). Where this plan calls one of them "not on main", "missing", "W-3" or "K0c adds it", PS-1 holds; each kind wraps the accessor in its private view by meaning. Bits main names after a framework decider keep main's name (territory 17 `cutscene_only`, behaviour 30 `talk_latched`, lifecycle 16 `visible`); the kind's view wraps them.
- **Message 0x0B (D-W5-10).** `Message::SHOT_END`, added by PS-1 (with `pod.rs`'s literal and `heal.rs`'s local `CANCEL` pointed at it). Where this plan says it is not in the catalogue, PS-1 holds.
- **Shared up-calls (D-W5-19).** PS-2 adds to the owner traits, with the stubs of every implementor: `SoundWorld::{set_default_sound, set_default_volume, set_default_pitch, play_sound_list, play_sound_with_pitch_and_volume, play_packed_sound, play_packed_positional_sound, play_sound_script, play_positional_sound_muffled, play_positional_sound_muffled_underwater, set_source_position, set_source_audible_range, stop_source}`, `ModelRenderWorld::{set_extra_scale, set_fade_color}`, `ViewWorld::{current_view_rotation, current_view_sees_sphere}`, `SessionWorld::unlock_frontend_entry`, and 5d-1's `tannoy::announce` with `TannoyWorld` (D-W5-20). Where this plan calls one of them missing, plans an R-up for it in this unit, or names it as if it were on main, PS-2 holds and this unit uses PS-2's name.
