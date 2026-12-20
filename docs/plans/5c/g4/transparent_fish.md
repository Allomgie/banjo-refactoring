# Plan: `actors::npc::transparent_fish` (from `ch/transparentfish.c`, decomp `dd255b2`)

> **Erratum (2026-12-19, wave-6 answers):** Bottles' revenge (6-3) is the only sender of messages 1, 2 and 0x97, so they are global `Message` constants (P1-01, Q-63-1, Q-63-3): `RESUME` → `Message::POSSESSED` (1); `RESPAWN` → `Message::RELEASED` (2). The provisional module constants are not declared; the first porter who needs one adds it to 4a's `impl Message` under the global name.

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

Group conventions: `chuffy.md` §0 (5c-4). 12 functions; 459 lines.

## 1. Summary

The see-through fish of Jolly Roger's Lagoon (kind 0x295,
`chtransparentfish_entrypoint_0`; the decomp's comment says "probably
Seemee"): each fish carries an item inside its body (a collectible or an
actor), assigned once per save by a seeded shuffle over the fish markers
(flags 0x6C0, 0x6C1; 0x9F4 marks the shuffle done for the map visit). A
fish wanders its territory volume or is steered (lifecycle bit 29), blows
bubbles and pushes the player away unless the player attacks with move
0x14. The item follows the fish's bone 4 while the fish is drawn.

## 2. Contract (ids C)

Local block (T1): the bubble origin (words 0..2, bone 5's point), the
speed (3), the roll target (4), the section (5, an integer stored as a
float), the target speed (7). Data block 0 is the kit's `ActorLink` to
the item (4a g3). The shuffle table is Content state (T2, the C's BSS).

| Id | Original | Reads / writes | Calls, in order | Raw values | Domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|
| C1 | `chtransparentfish_entrypoint_0` | – | – | the descriptor (`transparent_fish_info`): update C4, `follow_path`, draw C5, on-remove C8, first update C3, message C6, the descriptor's extra table (T3) | – | the registry's row | – |
| C2 | `80800000` (wander) | target pitch, target yaw, timer, word 7 | v := `territory_volume(group − 1, volume − 1)` [`func_800CC63C`, 4b; the volume view, Q-5c4-3]; y ≥ v.y + v.half_height → clamped, `set_target_pitch(355)`; y ≤ v.y − half → clamped, `set_target_pitch(5)`; not `ahead_in_territory(actor, target yaw as i32, (scale × 3 × speed) as i32)` [`_subaddieDll_entrypoint_11`] → `set_target_yaw(yaw_towards(v's point))`, timer := `random_float(1, 3)`; else timer −= `frame_time()`; ≤ 0 → timer := random(1, 3); word 7 := random(105, 150); not clamped → `set_target_pitch(random(−8.333333, 8.333333))`; turn := random(−35, 35); `yaw_reached` → `set_target_yaw(yaw + turn)` | the `i32` truncations | – | `random_float` (the turn is drawn also when the yaw is not reached) | – |
| C3 | `808002B8` (first update) | flags, `kind_value`, words 3, 5, 7 | flag 0x9F4 clear → set it, C10; `kind_value := C12(the actor's marker id)` (ids +0x6C bits 31..21, Q-5c4-3); speed := 150; word 7 := 150; word 5 := `section_of(actor)` [`_subaddiesect_entrypoint_1`] as `f32` | C12's −1 (an unassigned row) stored in the 9-bit field | – | – | – |
| C4 | `80800348` (update) | local, timer, rotation, targets | `section_update(actor, word 5 as i32, 11)` [`_subaddiesect_entrypoint_0`]; C9(None, `frame_flag`); `attack_on(main, marker)` ≠ 0x14 → big := `func_800F690C(main)` (4c, provisional `is_large`); h := `height(actor)` [`func_80103EAC`]; p := (x, y + (0.5 if big else 0.25) × h, z); `push_out(p, 0, (0.75 or 0.5) × h, 30)` [`_sudeflect_entrypoint_0`]. `has_passed(0.01)` and `yaw_reached` → e := `new_emitter(10)`; `emitter_preset(e, words 0..2, None, scale, bubble script)`; `set_velocity_cone(e, pitch, yaw − 35, speed × 1.1, pitch, yaw + 35, speed + speed)`; `emit(e, 10)`. State 1: lifecycle bit 29 (Q-5c4-3) → C7, `set_duration(remap_clamped(speed, 0, 300, 3, 1.5))`; else C2, `turn_yaw_damped(0.05, 0.05, 4)`, `turn_pitch_damped(0.05, 0.01, 0.5)`, speed := `approach_value(speed, word 7, 2)`, `move_with_collision(actor, 0x26, 0x10)` [`func_8010BA80`, 4a, provisional] → target yaw += 10; word 4 := `clamp_abs(angle_diff(yaw, target yaw) × 0.5, 15)` [`func_800F1DCC`, `func_800F0DC0`]; roll := `approach_angle(roll, word 4, 0.01, 0.005, 0.1)` | the cone's `i16` and `i32` truncations (the C's casts) | state 1, other (nothing) | – | – |
| C5 | `80800690` (draw) | words 0..2 | `draw_standard`; `frame_flag` → `bone_point(drawn_model(), 5, &mut words 0..2)` [`func_800DBEFC`, `func_80104130`]; row := `kind_value`; the row's item (rows 1..12, else 0) ≠ 0 → `bone_point(…, 4, &mut p)`; p.y += the row's offset; C9(Some(p), true) | – | rows 0..12, other | – | – |
| C6 | `8080078C` (message hook) | the item, the link | `AFTER_LOOP`: by the row's item: 0x21F → `collected_state(0x26, 1)` [`func_800D0B68`, P1-24] → 0; else item := `actor_of(spawn_collectible_at(0x26, 1, position, 3, marker))` [`func_800D10D4`]; 0x136 → (0xB, 4); 0x220 → (0xA, 2); other ids → item := `spawn_at_point(id, position, 0)` [G1]; on the item: `marker_fixed`, behaviour bit 20, territory bit 16 and lifecycle bit 31 cleared (§0.3, Q-5c4-3); fish := `actor_of(marker)` (the re-read, §0.2); `link_set(block 0, item's marker)` [`_subaddielink_entrypoint_1`]; C9(fish position, false); item scale := the row's percent / 100 × fish scale (rows 1..12) else 0; 1. `RESUME` (1, provisional, Q-5c4-7; sender: Bottles' revenge (`ch/evilspirit.c`, wave 6, 6-3); names settled with 6-3 (P4-09)): `play_animation(1)`; 1. `RESPAWN` (2, provisional, as `RESUME`): `set_respawn_state(actor, 1)`; 1. `ACTIVATED`: `link_target(block 0)` [`_subaddielink_entrypoint_3`] none → `defer_message(0)`; 1. Others 0 | – | each message; rows | – | – |
| C7 | `80800204` (steered) | speed | t := `joystick_amount(actor)` [`_subaddiejoy_entrypoint_3`] × 300; `turn_yaw_damped(0.5, 0.5, 5)`; speed ≤ t → speed := t; else speed −= speed × 0.02, < 30 → 0; `move_with_collision(actor, 0x200006, 0x20)` (unread) | – | – | – | – |
| C8 | `80800B30` (on remove) | flag | `clear_progress_flag(0x9F4)` [`func_800DA524`] | – | – | – | the argument |
| C9 | `80800AC4` (move the item) | the item | item := `link_actor(block 0)` [`_subaddielink_entrypoint_4`]; some → position given → item position := it; item `visible := visible` | – | – | – | – |
| C10 | `80800B60` (shuffle) | T2, flags, the RNG | rows 0..19 := (0, −1, −1); n := `props_with_id(0x295, &mut markers, 20)` [`_gccubesearch_entrypoint_9`]; row i := (marker i's id, `prop_variant(marker i)` [`_gspropctrl_entrypoint_8`] − 50); the double loop swaps the marker ids only (the variants stay); seed := flag 0x6C0 → `progress_value(0x6C1, 8)` [`func_800DA564`]; else `random_int(0, 256)`, `set_progress_value(0x6C1, seed, 8)` [`func_800DA7A8`], set 0x6C0; saved := `rng_state()` [`func_800DC090`]; `seed_rng(seed)` [`func_800DC324`]; until C11(n): j := `random_int(0, n)`; row j's item unassigned → := row (next)'s variant, next += 1; `seed_rng(saved)` | – | n 0..20 | the RNG (seeded) | – |
| C11 | `80800E10` (all assigned) → `bool` | T2 | every row < n has an item ≠ −1 | – | n 0..20 | – | – |
| C12 | `80800EE0` (item of a marker) → `i32` | T2 | the first of the 20 rows whose marker equals the argument: its item; none → 0 | the C's unrolled scan (four rows a step) | – | – | – |

G rows: **G1** C6 the row's item is 0 or the spawn fails (the C writes
the item's bytes unchecked): "transparent_fish: no item spawned".

Exceptions: none to O6/O7. O9: no stop points.

## 3. State (ids T)

- **T2 `FishItemTable`** (Content state, the C's BSS; zero at boot): 20
  rows `{ marker: i32, variant: i32, item: i32 }`. Written by C10, read by
  C11 and C12; it survives the map visit (flag 0x9F4 guards the shuffle;
  C8 clears the flag on removal).
- **T3 `TransparentFishData`** (ROM): the item rows (13: index 0 empty,
  1..12 `{ item id, y offset, scale percent }`), the animation table, the
  bubble script, the descriptor's extra table.

## 4. Types (ids T)

```rust
/// T1. The local block.
pub struct FishLocal { pub bubble_origin: Vec3, pub speed: f32, pub roll_target: f32,
    pub section: f32, pub unread_30: u32, pub target_speed: f32 }
pub struct FishRow { pub marker: i32, pub variant: i32, pub item: i32 }
pub struct FishItemTable(pub [FishRow; 20]);
pub struct ItemRow { pub item: u32, pub y_offset: i32, pub scale_percent: i32 }
pub mod messages { /* RESUME 1, RESPAWN 2 (provisional, Q-5c4-7; sender: Bottles' revenge
    (`ch/evilspirit.c`, wave 6, 6-3); names settled with 6-3 (P4-09)) */ }
```

## 5. Functions (ids F)

| Id | Original | Rust item | Kind | Row | |
|---|---|---|---|---|---|
| F1 | `80800000` | `wander` | ported | C2 | fixed |
| F2 | `80800204` | `steered` | ported | C7 | fixed |
| F3 | `808002B8` | `first_update` | ported | C3 | fixed |
| F4 | `80800348` | `update` | ported | C4 | fixed |
| F5 | `80800690` | `draw` | ported | C5 | fixed |
| F6 | `8080078C` | `on_message` | ported | C6 | fixed |
| F7 | `80800AC4` | `move_item(world, actor, position: Option<Vec3>, visible: bool)` | ported | C9 | fixed |
| F8 | `80800B30` | `on_remove` | ported | C8 | fixed |
| F9 | `chtransparentfish_entrypoint_0` | `transparent_fish_entry`, `transparent_fish_info` | ported | C1 | fixed |
| F10 | `80800B60` | `shuffle_items(world)` | ported | C10 | fixed |
| F11 | `80800E10` | `all_assigned(table, count) -> bool` | ported | C11 | fixed |
| F12 | `80800EE0` | `item_of_marker(table, marker) -> i32` | ported | C12 | fixed |

12 originals, all ported. Bundle `TransparentFishWorld`: ActorWorld,
ContentWorld, ProgressWorld, PlayerWorld, SpatialWorld, CollectiblesWorld,
RenderWorld, FrameworkWorld, EngineWorld, LinkWorld, SectionSkipWorld.

## 6. The cut

`transparent_fish.rs`.

## 7. Idioms

- C12's unrolled scan as a loop over the 20 rows (the same result).
- C10's sort swaps only the marker ids (kept: the variants stay with
  their row index; a DEVIATIONS note candidate if the author wants the
  observation recorded).
- C6's item bits through 4a's neutral accessors by position (§0.3,
  P1-17).

## 8. Names (ids N)

N1 flags 0x9F4, 0x6C0, 0x6C1 (8 bits). N2 items 0x21F, 0x136, 0x220
and the collectibles (0x26, 1), (0xB, 4), (0xA, 2). N3 the attack 0x14
(the player's torpedo move, 4c). N4 the section count 11.

## 9. For the specification and the adapter

- C10: the seeded RNG and its restore; the sort's half-swap.
- C2: the random draws' order.
- G1: its input.

## 10. Considered and rejected

- Moving T2 into the actor: rejected (one table for all fish of the map,
  read by each fish's first update).

## 11. Open questions

- **Q-5c4-7**: the fish answer messages 1 and 2 (play animation 1; set
  the respawn state), but no sender is in this group. Planned as
  provisional per-receiver names `transparent_fish::messages::{RESUME,
  RESPAWN}` (5c-5 Q-5c5-4's form). For the coordinator: whoever sends
  them names them; recommendation: as planned until a sender is found.
  **Answered (2026-12-12, P1-03):** the fish's names stay module
  constants of the receiver, provisional, until the sender's plan names
  them. Sender: Bottles' revenge (`ch/evilspirit.c`, wave 6, 6-3); names
  settled with 6-3 (P4-09).
