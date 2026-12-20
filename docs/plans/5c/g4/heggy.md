# Plan: `actors::npc::heggy` (from `ch/heggy.c`, decomp `dd255b2`)

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

Group conventions: `chuffy.md` §0 (5c-4). 13 functions of 16 (the
split-up cover's three, `chheggy_entrypoint_1`, `808019CC`, `80801A00`,
are 5a-3's); 585 lines.

## 1. Summary

Heggy the hen in Heggy's Egg Shed (kind 0x514, `chheggy_entrypoint_0`):
she greets the player, takes the Stop 'n' Swop eggs (blue 0x515 and pink
0x516; flags 0x3E3, 0x3E5), walks the player and herself to the
incubator, hatches each egg (flags 0x3E4, 0x3E6) and gives the rewards
(a cheat page and an ability). Her helpers move the player (4c's drone
walk), run her own pod shots and play her footsteps.

**Shared TU** (5-0 §7.2): `heggy.c` also holds 5a-3's split-up cover.
The cover uses only its own tables (two particle scripts, its
descriptor); no variable or table is used by both parts.

## 2. Contract (ids C)

Local block: the shot phase (word 4, +0x28) and the egg's kind (word 7,
+0x34). Data block 0 (0x7C, `HeggyPaths`, T1): five points (+0x00), the
start point (+0x3C), seven words (+0x48: paths 0..4, the eggs' markers 5
and 6), two lerp ends (+0x64, +0x70). Data block 1 (0x14) is the kit's
carried item (4a g3, allocated in state 8). The phase helpers C5 to C8
are **not** 5c-5's `dialog_shot` shape (§0.5): Heggy's numbers are 1
framed, 2 node shot, 3 fixed shot.

| Id | Original | Reads / writes | Calls, in order | Raw values | Domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|
| C1 | `chheggy_entrypoint_0` | – | – | the descriptor (`heggy_info`); update and alternative update are the same hook | – | the registry's row | – |
| C2 | `80800000` (walk the player) | – | `walk_main_player_to(marker, point i, 500)` (the drone calls, 5c-5's stand-in; arrival `forward_player_notice`) | – | i 0..4 | – | – |
| C3 | `8080006C` (eggs handed over) → `i32` | – | 0x3E3 + 0x3E5 as 0/1 each | – | 0..2 | – | – |
| C4 | `808000C0` (walk the spline) → `bool` | rotation, target yaw | saved := yaw; `set_path_speed(sample_curve(timer, curve, 6) × 500)` [`func_800F3780`]; `follow_path`; `target_yaw` := yaw; yaw := saved; `turn_yaw_damped(0.1, 0.1, 6)`; `at_path_end` | – | – | – | – |
| C5 | `808006C4` (node shot) | phase | 0 → `main_enter_pod(marker, 0x28, 0)`; 0, 1, 3 → phase 2; all → `main_start_node_camera(marker, node, flags)` | – | phases 0..3, other (nothing) | – | – |
| C6 | `80800750` (fixed shot) | phase | 0 → enter pod; 0..2 → phase 3; all → `main_start_fixed_camera(marker, node, flags)` [`_capod_entrypoint_20`] | – | 0..3, other | – | – |
| C7 | `808007D4` (frame for dialog) | phase | 0 → enter pod; 0, 2, 3 → phase 1, `main_set_pod_camera_kind(1)`, shot := 2, variant := 1 (the arguments replaced), `focus_on_marker(marker)` [`_gcdialogcamera_entrypoint_6`], `place_at_player`; all → `main_set_dialog_shot(shot, variant)` | – | 0..3, other | – | – |
| C8 | `8080087C` (end the shot) | phase | phase ≠ 0 and flag 0x64B → `main_leave_pod(false)`, phase 0 | – | – | – | – |
| C9 | `808008C4` (first update: the paths) | block 0 | props 0x299 (up to 6): point (variant − 50) := its position [G1]; props 0x511 (up to 5): path (variant − 50) := `path_near(its position)` [G1]; start := position | – | the props' variants | – | – |
| C10 | `8080015C` (footsteps) | – | by `animation_id`: 0x4A5: s2 := passed 0 or 0.8, s1 := 0.35, s0 := 0.45, 0.5 or 0.56; 0x4A7: s0 := 0.4 or 0.9; passed 0 → bone 0x2F's point, emit; else 0.5 → bone 0x2C; 0x4A6: s2 0.07, s1 0.88, s0 0.46/0.54/0.6; 0.035 or else 0.92 → the position, emit. Emit: emitters 2 and 3 (`new_emitter`); `xz_vector(10, yaw − 180, 50)`, `(25, yaw − 180, 150)` as velocity ranges (`i16` truncations of the first); both × −0.5 as acceleration ranges with y −200 / −400; `run_script(emitter, point, None, 1, script 2 or 3)`, `emit(emitter, 2 / 3)`; `play_packed_at(the dust word, position, range)`. No dialog open: s0 → a footstep (random_float < 0.5 picks one of two), s1, s2 → their words | the packed words are code literals; the `i16` casts | each animation | `random_float` | – |
| C11 | `808009DC` (update) | state, timer, block, latch, `kind_latch_2`, partner | 7: `step_timer_or_expire` → C12(8). 8: egg := `find_actor_of_id(kind, 0)` [`_subaddiefind_entrypoint_2`]; egg and partner → the partner's yaw := the egg's; `CarriedItem::hand_over(point 3 or 4)` [`_subaddieitem_entrypoint_3`] done → blue: set 0x3E3, latch; pink held → C12(6) else C12(9); pink: set 0x3E5, `kind_latch_2`, C12(9). 10: timer → C12(11). 12: C4 → 13. 13: t := `timer`: < 0.035 → 0; ≤ 0.16 → `remap_clamped(t, 0.035, 0.16, 0, 1)`; else 1 and C12(14); position := `lerp(from, to, t)`. 14: `has_passed(0.84)` → 15. 15: ≤ 0.92 → remap(0.84, 0.92); else 1, C12(16); lerp; `add_items(0x52, -1)` (the use form, P2-01). 16: timer → 17; `turn_yaw_damped(0.2, 0.1, 8)`. 18: C4 → 19. 19: `push_out(position, height, 0, radius × 0.8, 0xE)` [`_sudeflect_entrypoint_1`]; `can_talk_face_to_face(position, yaw as i32, 600, 60, 0)` → text by the hatched flags (none 0x1546; both: 0x3E7 → 0x1549 else 0x1548; one 0x1547), `say(text, 0xE, position, 0xCB)`. Last: C10; not both hatched and no ending cutscene → `add_items(0x52, 0)` (the show form, P2-01) | the yaw truncated to `i32` | states 3, 7, 8, 10, 12..16, 18..20, other | – | – |
| C12 | `80800ECC` (set state) | state, block, partner, timers | current 8 → the egg found → `mark_for_deletion(its marker)`; the partner's actor `visible := true` [G3]. By the new state: 1: C2(0), set 0x3E8, C6(8, 0x40). 3, 4, 5: texts 0x153C; 0x153E or 0x153D (a hatched egg); 0x153F. 6: kind := 0x515 when 0x3E3 is set, else 0x516; C2(1 or 2); C6(3 or 1, 0x40). 7: `set_main_player_control_lock_at(2, point 3 or 4)`, timer 0.5. 8: block 1 := `CarriedItem` (`allocate_block(1, 0x14)`), `set_main_player_control_lock(0)`, `init(kind, 0x3E8, 2)`, `start`, `defer_message(0)`. 9: C2(0). 10: lock at point 1 or 2, timer 0.5. 11: lock 0, `say(0x1540, …)`. 12: `set_control_lock(main, 2)`; latch: blue hatched → partner := word 6, `start_path(path 4, 500, true)`, latch := 0, C6(2, 0x11); else partner := word 5, path 0, C6(3, 0x11); else `kind_latch_2` → partner := word 6, path 2, C6(2, 0x11); `set_snap_to_floor`. 13: `release_path_follower`; timer 1; from := position; to := the partner's position; C5(4 or 6, 0x30). 15: `send_to_marker(partner, HATCH, 0)`; timer 1; from := position; to := `path_position(path 1 or 3, 0)`. 16: timer 2; `target_yaw := yaw_to_player_of(main)`. 17: `set_control_lock(main, 0)`; latch: set 0x3E4, `unlock_cheat_page(0xC)` [`func_800D3EF4`], `say(0x1541)`; else set 0x3E6, `learn_ability(0x32, 1)` [`func_800C7074`], `say(0x1542)`. 18: latch → 0, path 1, C6(3, 0x11); `kind_latch_2` → 0, path 3, C6(1, 0x11); snap. 19: C8. Then `play_animation(state)` | – | states 1..19 | – | – |
| C13 | `80801570` (message hook) | state, block, partner | `ACTIVATED`: ending cutscene → C12(20); 0x3E8: an egg acquired → C12(1) else C12(19); else C12(1); 1. `PLAYER_NOTICE`: state 1 → C7(2, 0), `say(0x153B or 0x153A by 0x3E8)`; 6 → C12(7); 9 → C12(10); 1. `DIALOG_ENDED` (the dialog half): 0x153A, 0x153B → C3: 0 → 3, 1 → 4, 2 → 5; 0x153D..F → 6; 0x1540 → 12; 0x1541 → 12 (`kind_latch_2`) or 18, `unlock_cheat_page(0xC)`; 0x1542 → 18, `learn_ability(0x32, 1)`; 0x1543 → set 0xC0B; 0x153C → 19; 1. `AFTER_LOOP`: `spawn_at_point(EGG 0x517, point 3 or 4, 0)` [G2]; partner := its marker; its `visible := false`; blue: word 5 := its marker, `set_model(0x975, Heggy's animation word)`; pink: word 6, 0x974; `play_animation(egg, 1)`; 1. `HATCH`: argument ≠ 0 → `say(0x1543)`; 1. `DIALOG_CAMERA`: `set_shot_position(position)`, `set_shot_scaled(framing, scale)`; 3. `DIALOG_SHOT`: lo, hi (unsigned) → `dialog_camera_takes` → C7(lo, hi), 2; else 1. Others 0 | the rewards of 0x1541/0x1542 also run in C12(17) [kept: the C rewards twice] | each message | – | – |

G rows: **G1** C9 a prop's variant outside 50..54 (points) or 50..56
(words): "heggy: path prop outside the table"; **G2** C13 egg not
spawned: "heggy: no egg spawned"; **G3** C12 leaving state 8 without a
partner: "heggy: no egg partner".

Exceptions: none to O6/O7. O9: no stop points.

## 3. State (ids T)

- **T2 `HeggyData`** (ROM): the speed curve (12 floats), the two
  particle scripts, the framing. The cover's two scripts are 5a-3's.

## 4. Types (ids T)

```rust
/// T1. Data block 0 (0x7C bytes).
pub struct HeggyPaths { pub points: [Vec3; 5], pub start: Vec3,
    pub words: [i32; 7] /* paths 0..4, egg markers 5, 6 (Q-5c4-5) */,
    pub from: Vec3, pub to: Vec3 }
/// The local block: the shot phase (word 4) and the egg kind (word 7).
pub struct HeggyLocal { pub unread_18: [u32; 4], pub shot: i32, pub unread_2c: [u32; 2], pub egg: i32 }
pub mod states { /* GREETING 1, NO_EGGS 3, ONE_EGG 4, TWO_EGGS 5, TO_EGG 6,
    TAKING 7, CARRYING 8, BACK 9, TO_INCUBATOR 10, AT_INCUBATOR 11,
    WALKING 12, LIFTING 13, LIFTED 14, HATCHING 15, TURNING 16, REWARD 17,
    RETURNING 18, IDLE 19, CUTSCENE 20 */ }
```

## 5. Functions (ids F)

| Id | Original(s) | Rust item | Kind | Row | |
|---|---|---|---|---|---|
| F1 | `chheggy_entrypoint_0` | `heggy_entry`, `heggy_info` | ported | C1 | fixed |
| F2 | `80800000` | `walk_player_to(world, actor, point: usize)` | ported | C2 | fixed |
| F3 | `8080006C` | `eggs_handed_over(world) -> i32` | ported | C3 | fixed |
| F4 | `808000C0` | `walk_spline(world, actor) -> bool` | ported | C4 | fixed |
| F5 | `808006C4`, `80800750`, `808007D4`, `8080087C` | `node_shot`, `fixed_shot`, `frame_for_dialog`, `end_shot` (private helpers; phase in the local block) | ported | C5–C8 | fixed |
| F6 | `808008C4` | `first_update` | ported | C9 | fixed |
| F7 | `8080015C` | `footsteps` | ported | C10 | fixed |
| F8 | `808009DC` | `update` (both slots) | ported | C11 | fixed |
| F9 | `80800ECC` | `set_state` | ported | C12 | fixed |
| F10 | `80801570` | `on_message` | ported | C13 | fixed |

13 originals, all ported. Bundle `HeggyWorld`: ActorWorld, ContentWorld,
ProgressWorld, CutsceneWorld, PlayerWorld, TalkWorld, PodWorld,
DialogCameraWorld, SpatialWorld, CollectiblesWorld, SoundWorld,
RenderWorld, FrameworkWorld, EngineWorld, ItemCarryWorld,
PathFollowWorld.

## 6. The cut

`heggy.rs`; the cover's module is 5a-3's.

## 7. Idioms

- C5 to C7's fall-through switches as `if` chains on the phase, the
  stores before the pod call (the C's order).
- `HeggyPaths::words` mixes path ids and markers (O3: one storage, two
  uses): views `path(i) -> PathId` (0..4) and `egg_marker(i)` (5, 6).

## 8. Names (ids N)

N1 actors/items `BLUE_EGG` (0x515), `PINK_EGG` (0x516), `HATCHING_EGG`
(0x517); models 0x974, 0x975; the item 0x52 (the egg counter). N2 flags
0x3E3..0x3E8, 0x64B, 0xC0B. N3 texts 0x153A..0x1549. N4 pod owner 0x28.
N5 props 0x299 (points), 0x511 (paths).

## 9. For the specification and the adapter

- C10: the random footstep draw.
- C12/C13: the doubled rewards (two calls each).
- G1 to G3: their inputs.

## 10. Considered and rejected

- Merging C5 to C8 into 5c-5's `dialog_shot`: other phase numbers, another
  dialog-camera call and a flag-gated end (as 5c-2's mother); P1-04 keeps
  the "heggy shape" a copy.

## 11. Open questions

- **Q-5c4-5**: `HeggyPaths::words` holds path ids (0..4) and markers (5,
  6) in one array, and the partner takes a marker from it; planned as one
  `[i32; 7]` with two views (O3). Alternative: two fields (the original's
  storage split). Recommendation: as planned.
  **Answered (2026-12-12, P2-08):** as planned: one array with two O3
  views (`path(i)`, `egg_marker(i)`), the owner's storage kept.
