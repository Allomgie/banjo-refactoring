# Plan: `collectibles::pickups` (from `ch/pickups.c`; decomp `3b88d22`) and the N-15 helper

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
| C11 | `chpickups_entrypoint_0` … `_10` | – | – | – | – | unit tests (K2) |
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

`PickupsWorld`: the K3 bundle (`ActorWorld + LocalsWorld + ContentWorld
+ PlayerWorld + ProgressWorld + MusicWorld + ParticleWorld +
KitAudioWorld + PhysicsWorld + ViewWorld + RngWorld`: the doubloon's
spin projects through the camera and draws twinkles).
`CollectWorld`: `ActorWorld + CollectiblesWorld + DialogWorld +
MusicWorld + ParticleWorld + KitAudioWorld`.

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
