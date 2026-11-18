# Plan: `actors::player::collision`, the collision block (from `core2/1E6F080.c`; decomp `dd255b2`)

Read `movement_pose.md` §0 first (the group's cut, how its functions are
reached, Q-4c4-1). The ground tracker is `movement_ground.md`'s.

## 1. Summary

The player's collision block (+0x94, 0xAC bytes): 4b-2's mover state
(the first 0x58 bytes), the ground tracker it owns, the size the sweep
uses and the size it grows toward, the position before and after the
frame's move, the collision mode, the medium (air, ground, water, a
special ground), and flags the states read (clamped at the surface,
below the water, stable, hit three frames running). Each frame the
update moves the player through the mover by mode, settles the medium
and the vertical speed, and tells the actor it stands on.

Shape: a block with accessors (level 1) and the update as a world
function cut into five helpers. Thirty getters forward to the tracker.
The mode setter calls the ledge grab's and the hit spline's enter and
leave (`collision_contact.md`).

## 2. Contract (ids C…)

Stop points: none (comparisons, additions; no division, no float
conversion). Wraps: none (`hit_count` is bounded by `min_i32(n + 1, 3)`).
No random draw.

| Id | Original, callers | Reads / writes | Calls | Raw values, order | Domain, specials |
|---|---|---|---|---|---|
| C1 | `func_80095AD0` (the lifecycle) | the whole block | C2's size, the medium 1, `probe_top` 56 (C4), `set_mode(1)` (C5), `PlayerFlags::clear` 1 and 2 (group 2), the tracker's `new` | the original's order: the five flag bytes 0, the skip mask, the tracker, four vectors cleared, the contact none, `keep_position` 0, the size, the medium, the tracker's top, the mode 0 then 1, the flags, the two hooks, `active` 0 | – |
| C2 | `func_800959C8` (8, 4d), `func_80095A40` (C1) | the size and its target | – | target := argument, current := target, for each of the two in turn | – |
| C3 | `func_80095C94` (the lifecycle) | the block; the position (`Position`), the vertical velocity (`Physics`), the floor (tracker) | in order: `ControlMaskStack::allows(4)`, `PlayerInputWorld::may_move`, 4b-1 `section_value_at`, the tracker's `set_fixed_water`, 4b-2 `set_querier(1, slot)`; by mode: the mover (`resolve_move` with `MoverAt::Player(slot)`, APPLY_DECISIONS #8), C11 (mode 5), the ledge grab's update (mode 7), C12 (mode 8), the hit spline's update (mode 10); then C9's medium, 4b-2 `clear_querier`, `copy_triangle`, `PlayerFlags::clear` 1 and 2, `Player::is_stable`, 4a `send_to_marker(marker, 0x91, slot)` | **stops early** (after `active` := 1 and `standing_on` := none) when the control mask or `may_move` says no; the size moves 1 per frame toward its target (C6); modes 1, 3, 4, 9: the sweep from the previous to the current position (mode 3: first held below the surface by the water state's `float_depth`, the vertical velocity 1.0); 2, 6, 10: `stuck`, `contact_count`, `on_ground` 0; other values: nothing (no default); the contact triangle is copied into the block and the contact then refers to the copy (O8, below) | each mode 0 to 10 and one outside; position exactly at the clamped height; `hit_count` 2 and 3 |
| C4 | `func_8009590C` (8: 4d, C1) | the tracker's `probe_top` | – | 0.0 means the default 56 | 0.0 and -0.0 (equal to 0: the default) |
| C5 | `func_800961AC` (60, 4d; C1) | `mode` | leave of the old mode (7: ledge grab, 10: hit spline), enter of the new (7, 10) | the store between leave and enter; no test of "same mode" (unlike the physics) | old and new 7 and 10; 7 to 7 |
| C6 | `func_80095C34` (C3) | – | `min_f32`, `max_f32` | approach by `step`, not past the target | current equal to target |
| C7 | `func_800959FC` (C1), `func_80095A08` (C8), `func_80095964` (none), `func_80095A74` (4, 4d) | the mover's skip mask | `WorldCore::map` (4a) for `95A74` | `95964`: bit 3 set and bit 2 clear, or the reverse; `95A74`: only in the map 0xB8, bit 3 by the argument | the map 0xB8 and another |
| C8 | `func_80095A64`, `func_80095A6C` (hooks of the mover state, set by C1) | `standing_on` (the mover state's +0x50) | – | the refresh hook clears it, the hit hook stores the marker hit | – |
| C9 | `func_80096254` (C1, C3, C10), `func_80096260` (C3) | `medium` | 4b-2 `surface_kind` | the kind 0x18 is the special ground (4) | kind 0x18 and another |
| C10 | `func_800958A4` (4d) | – | `CollisionWorld::sphere_hit` | the position raised by `lift`, the mover's skip mask; true on a hit | – |
| C11 | `func_80095798` (C3, mode 5) | the collision's position (y clamped between the climb target's ends), the yaw | `yaw_towards_point` (bt_core, 0.0 when none) | the yaw is set and applied only when it differs by more than 1 | difference exactly 1 |
| C12 | `func_80096768` (C3, mode 8) | the position | 4b-2 `refresh_tracker` | – | – |
| C13 | getters `func_80095870`, `9588C`, `95898`, `96388`, `96394`, `963C0`, `96434`, `96440`, `9646C`, `964D0`, `96500`, `9650C`, `96518`, `96524`, `96530`, `965C8`, `965D4` | read the block | – | the bytes as they are; `96530`: `hit_count` is 3 | – |
| C14 | forwards to the tracker `func_800962B0`, `962D4`, `9630C`, `96364`, `963E4`, `964DC`, `96544`, `96568`, `9659C`, `965E0`, `96604`, `96628`, `9664C`, `96670`, `96694`, `966BC`, `966E0`, `96704`, `9679C` | the tracker | `963E4`: bt_core `arccos_degrees` of the floor normal's y; `96694`: 4b-2 `surface_kind` | `9630C`: the height above the higher of floor and water; `96568`: the material bits equal the argument | – |
| C15 | `func_800961A0` (8, 4d's drone) | `keep_position` | – | the low byte as it comes (one caller passes a word of the player) | 0, 1, 2 |
| C16 | `func_8009640C` (2) | `was_on_ground`, `on_ground` | – | was not on ground: whether it is now; was: the assembly's register value [D] (the porter reads it from the assembly, the oracle checks) | both |
| C17 | `func_80095C10` (the lifecycle's free), `func_80096728` (defragmentation) | – | – | – | – |

**O8 (C3, fixed).** After the update, a contact triangle is copied into
`contact_copy` and the mover state's `contact` then points at that copy,
inside the same block. The Rust form: `contact` is 4b-2's
`Option<TriangleHit>`, and the block gets `contact_is_copy: bool`
(adapter-derived pointer: the copy's address when true) [Q-4c4-8].

O6, O7: no exception. O9: none.

## 3. State (ids T…)

| Original | Class | Becomes |
|---|---|---|
| block +0x94 (`LocalCollision`, 0xAC) | game state | `PlayerCollision<W>` (T1) |
| its first word: the tracker's address | ownership | the field `tracker` and the mover's `GroundTrackerRef` |
| the locals of C3 (the saved position) | scratch | locals |

## 4. Types (ids T…)

```rust
/// T1. The collision block (+0x94).
pub struct PlayerCollision<W> {
    /// +0x00..+0x57: 4b-2's T6. Its `ground_tracker` is `Some(GroundTrackerRef(own slot))`
    /// from the set-up on; `lift` (+0x04) and `radius` (+0x08) are the sweep's size
    /// (4c's `size()`: Q-4c4-9); `unknown_18` named `was_on_ground` (u8, the copy of
    /// `on_ground` C3 makes); `unknown_50` named `standing_on` (`Option<MarkerId>`, C8);
    /// `unknown_57` padding [O10]; `stuck` (+0x54) and `on_ground` (+0x56) stay `u8`
    /// [O1: 4c's getters hand them out as bytes] (answers Q-4b2-10).
    pub mover: MoverState<W>,
    /// The tracker (the heap block of the original's first word).
    pub tracker: GroundTracker,
    pub motion: Vec3,                    // +0x58, this frame's move for the sweep
    pub target_lift: f32,                // +0x64
    pub target_radius: f32,              // +0x68
    pub contact_copy: CollisionTriangle, // +0x6C (4c's `word_74` is its flags: N2)
    pub position: Vec3,                  // +0x78
    pub previous_position: Vec3,         // +0x84
    pub displacement: Vec3,              // +0x90, the frame's whole move (4c's `displacement`)
    pub mode: CollisionMode,             // +0x9C [O2 newtype: any value stored, no default]
    pub below_water: bool,               // +0xA0 [O1: init 0, a comparison]
    pub clamped: bool,                   // +0xA1 [O1: literals]
    pub keep_position: u8,               // +0xA2 [O1: the setter stores a word's low byte]
    pub hit_count: u8,                   // +0xA3, 0 to 3
    pub active: bool,                    // +0xA4 [O1: literals]
    pub medium: Medium,                  // +0xA8 [O2: closed, below]
    /// Not a byte of the original: whether `mover.contact` refers to `contact_copy` (O8, Q-4c4-8).
    pub contact_is_copy: bool,
}                                        // +0xA5..+0xA7 padding [O10]

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CollisionMode(pub i32);
// SWEEP 1, NONE_2 (P: `HELD`), SWEEP_IN_WATER 3, SWEEP_4 (P: `SWEEP_FLYING`), CLIMB 5, HELD_6 (P),
// LEDGE 7, TRACKER_ONLY 8, SWEEP_9 (P), HIT_SPLINE 10 — the states pass 1, 3, 4, 5, 6, 7, 8, 9, 10
// (`argdist.py`); 2 by none. Q-4c4-10 for the names marked P.

/// The medium (+0xA8) [O2: the one setter's callers pass the literals 1 to 4].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum Medium { Air = 1, Ground = 2, Water = 3, SpecialGround = 4 }
```

`SpecialGround`: the floor's surface kind 0x18 (4b-2's `SurfaceKind`
table); named by the kind's meaning once 4b-2's table names it. The
traction (`movement_physics.md`) indexes its five slots by `Medium as
usize` (0 unused). Catalogue: `PlayerCollision` (origin
`LocalCollision`), `CollisionMode`, `Medium`.

## 5. Functions (ids F…)

All fixed unless P. Block methods `&self` unless shown.

| Id | Original(s) | Rust item | Kind | Row |
|---|---|---|---|---|
| F1 | `func_80095790`, `func_80095C10`, `func_80096728` | – | dropped (size, free of the tracker, defragmentation; §3) | C17 |
| F2 | `func_80095AD0` | `reset_collision<W: CollisionBounds>(world: &mut W, player: PlayerSlot)` | ported (a lifecycle step) | C1 |
| F3 | `func_800959C8`, `func_80095A40` | `PlayerCollision::set_size(&mut self, lift: f32, radius: f32)`, `reset_size(&mut self)` | ported | C2 |
| F4 | `func_80095C94` | `update_collision<W: CollisionBounds>(world: &mut W, player: PlayerSlot)` with the private helpers `begin_update` (the two tests, the fixed water, the querier, the size) → `bool`, `move_by_mode`, `settle_medium`, `finish_update` (the restore, the hit count, the displacement, the contact copy, the flags, the message) | split | C3 |
| F5 | `func_80095C34` | `approach(target: f32, current: f32, step: f32) -> f32` (private) | ported | C6 |
| F6 | `func_8009590C` | `PlayerCollision::set_probe_top(&mut self, height: f32)` | ported | C4 |
| F7 | `func_800961AC` | `set_collision_mode<W: CollisionBounds>(world: &mut W, player: PlayerSlot, mode: CollisionMode)` | ported; 4d calls it through `PlayerCollisionWorld::set_collision_mode` (R-up) | C5 |
| F8 | `func_800959FC`, `func_80095A08`, `func_80095964` | `set_skip(&mut self, skip: SurfaceFlags)`, `set_skip_bits(&mut self, bits: SurfaceFlags, on: bool)`, `skip_water_surfaces(&mut self, on: bool)` (P) | ported; `on` only tested [O1] | C7 |
| F9 | `func_80095A74` | `skip_in_map_b8<W: PlayersState + WorldCoreAccess>(world, player, on: bool)` (P; Q-4c4-10) | ported | C7 |
| F10 | `func_80095A64`, `func_80095A6C` | `clear_standing_on(world: &mut W, player: PlayerSlot)`, `record_standing_on(world: &mut W, marker: Option<MarkerId>, player: PlayerSlot)`: both write `standing_on` through the world; the slot is the mover state's hook argument (P1-12, 4b-2's `hook_argument`) | ported (hook values) | C8 |
| F11 | `func_80096254`, `func_80096260` | `set_medium(&mut self, medium: Medium)`, `set_ground_medium<W: CollisionBounds>(world, player)` | ported | C9 |
| F12 | `func_800958A4` | `touches_wall<W: PlayersState + CollisionWorld>(world, player, raise: f32, radius: f32) -> bool` (P) | ported; 4d through `PlayerCollisionWorld` (R-up) | C10 |
| F13 | `func_80095798` | `hold_on_climb_target(&mut self)` on `Player<W>` (level 2: collision, climb target, yaw) | ported | C11 |
| F14 | `func_80096768` | `refresh_tracker_only<W: CollisionBounds>(world, player)` (private) | ported | C12 |
| F15 | `func_800961A0` | `set_keep_position(&mut self, value: u8)` | ported | C15 |
| F16 | `func_80095870` | `size() -> (f32, f32)` (4c §5.4.1; the pair is `(lift, radius)`, Q-4c4-9) | ported, O6 | C13 |
| F17 | `func_8009588C`, `func_80095898`, `func_80096388`, `func_80096394`, `func_80096434` | `skip() -> SurfaceFlags`, `keep_position() -> u8`, `mode() -> CollisionMode`, `displacement() -> Vec3` (4c), `contact_flags() -> SurfaceFlags` (4c's `word_74`, N2) | ported | C13 |
| F18 | `func_80096440`, `func_8009646C` | `contact_normal() -> Vec3`, `contact_vertices() -> [Vec3; 3]` | ported, O6 | C13 |
| F19 | `func_800964D0`, `func_80096500`, `func_8009650C`, `func_80096518`, `func_80096524`, `func_80096530`, `func_800965C8`, `func_800965D4` | `medium() -> Medium`, `clamped() -> bool`, `contact() -> u8`, `stable() -> u8` (4c), `below_water() -> bool`, `hit_three_times() -> bool`, `active() -> bool`, `standing_on() -> Option<MarkerId>` (4c) | ported | C13 |
| F20 | `func_8009640C` | `just_landed() -> bool` (4c) | ported; one path from the assembly [D] | C16 |
| F21 | `func_80096364`, `func_800963C0`, `func_800964DC`, `func_80096544`, `func_80096568`, `func_8009659C`, `func_80096628`, `func_800966BC` | `floor_height`, `floor_normal`, `water_height`, `water_found`, `floor_material_is`, `floor_has`, `floor_flags`, `water_flags` (4c §5.4.1) | ported (forwards to the tracker) | C14 |
| F22 | `func_800962D4`, `func_8009630C`, `func_800963E4` | `height_above_floor() -> f32`, `height_above_floor_or_water() -> f32`, `floor_slope() -> f32` (4c §5.4.3 left it to group 4) | ported; `963E4` is declared `int` and returns the arccosine's float [D] | C14 |
| F23 | `func_800962B0`, `func_80096704`, `func_8009679C` | `set_wading_floor(&mut self, value: u8)`, `restart_tracker(&mut self)`, `search_again(&mut self)` | ported | C14 |
| F24 | `func_800965E0`, `func_80096604`, `func_8009664C`, `func_80096670`, `func_800966E0` | `floor_colours() -> [[u8; 4]; 3]`, `floor_vertices() -> [Vec3; 3]`, `floor_reserved() -> u16`, `floor_owner() -> Option<AssetRef>` (4c's `tracker_value_c8`), `water_triangle() -> CollisionTriangle` (4c's `tracker_value_e8`, Q-4c4-7) | ported | C14 |
| F25 | `func_80096694` | `surface_kind<W: PlayersState + CollisionWorld>(world, player) -> SurfaceKind` | ported (4c's `PlayerCollisionWorld::surface_kind`) | C14 |

59 originals: 55 ported (`func_80095C94` split into five), 4 dropped
(F1's three; `func_80095A40` is ported). Bound: `CollisionBounds` =
`PlayersState + CollisionWorld + SceneWorld (4b-1) + PlayerInputWorld +
ActorWorld (4a, `send_to_marker`) + LedgeBounds (collision_contact) +
MovementWorld`.

Steps: init `reset_collision`; update `update_collision`.

R-up (§0.3): `PlayerCollisionWorld::set_collision_mode(player, mode)`,
`touches_wall(player, raise, radius) -> bool`, `skip_in_map_b8(player,
on)`; to 4b-2: `CollisionWorld::resolve_move`, `refresh_tracker`,
`set_querier`, `clear_querier` as world methods (Q-4c4-3); the mover
reaches its state in this block through the player's handle
(`GroundTrackerRef`), not a borrow (P1-12): 4c-4 calls `resolve_move` and
`refresh_tracker` with `MoverAt::Player(slot)` (4b-2's T9, APPLY_DECISIONS
#8), and adds `MovementWorld::mover_state(&mut self, player: PlayerSlot) ->
MoverState<Self>` and `set_mover_state(&mut self, player: PlayerSlot, state:
MoverState<Self>)` (P): the mover state of this block, read and written
whole.

## 6. The cut

`collision.rs` (F2 to F12, F14: the block and its update),
`collision/queries.rs` (F13, F15 to F25: the getters). F4's helpers in
the original's order: `begin_update` returns false at the early stop
(C3); `move_by_mode` holds the `match` on the mode; `settle_medium` the
three-way test of the medium; `finish_update` the rest.

## 7. Idioms

- F4: the `match` on `CollisionMode` lists the sweep modes 1, 3, 4, 9 in
  one arm, 5, 7, 8, 10 apart (10 runs the spline's update and then the
  arm of 2 and 6, the original's fall-through), and a last arm for every
  other value with the comment that the original has no default.
- The vertical speed is written through `Physics`'s block setters
  (direct, same group).

## 8. Names (ids N…)

| Id | Original | Name |
|---|---|---|
| N1 | `LocalCollision.radius`, `.height` | 4b-2's `lift`, `radius` (Q-4c4-9) |
| N2 | +0x74 (4c's `word_74`) | `contact_flags` (the copied triangle's flags) |
| N3 | `hit`, `unk_55`, `stable`, `prev_stable` | 4b-2's `stuck`, `contact_count`, `on_ground`; `was_on_ground` |
| N4 | `restore` | `keep_position` |
| N5 | `sweep_delta`, `frame_delta` | `motion`, `displacement` |
| N6 | `func_800958A4` | `touches_wall` (P) |

## 9. For the specification and the adapter

- The adapter maps the mover state's bytes from `mover`, the tracker
  into a heap block whose address is the first word, `contact` as the
  address of `contact_copy` when `contact_is_copy`, else of the
  triangle the `TriangleHit` names.
- Raw values: `mode` 0 to 11 and -1; `keep_position` 0, 1, 2;
  `hit_count` 0 to 3; `stuck` and `on_ground` 0, 1 and 2.
- Stubs in C3's order. Specials: the clamp height ±1 ulp; the size equal
  to its target and 1 away; the map 0xB8 (C7).
- Unit tests: the hooks of C8 as values (the adapter's hook table).

## 10. Considered and rejected

- A `bool` for `stuck` and `on_ground`: 4c's getters (`contact`,
  `stable`) hand the bytes out as numbers [O1].
- An enum for `CollisionMode`: the setter stores any value and the
  update has no default [O2].
- The tracker behind a `Box`: owned inline (§3).
- The mover state taken out of the world for the call, the hook writing
  `standing_on` into the block and C3 merging it back (the plan's meanwhile
  form for Q-4c4-8): replaced by handles (P1-12).

## 11. Open questions (ids Q…)

- **Q-4c4-8 (against 4b-2's `collision_resolve.md` T6, F22, F29).** The
  mover state is embedded in the player's block; 4b-2's `resolve_move`
  and `refresh_tracker` take it as `&mut MoverState<W>` beside `&mut W`,
  so the player must take it out of the world for the call. Two writes
  conflict with that: the hit hook (C8) stores the marker in the state
  through its argument while the mover runs, and the contact refers to
  a copy inside the player's block (O8). Options: (a) the mover reaches
  its state through a handle (the player's slot, as the tracker,
  Q-4c4-2), the hook writes through the world; (b) the state is taken
  out and the hook gets `&mut MoverState<W>` from the mover. Recommended:
  (a).
  **Answered (2026-11-18, P1-12):** (a): the mover reaches its state through the handle (the owning slot), and the hook writes `standing_on` through the world (F10); the take-out-and-merge is gone (§10).
  **Answered (2026-11-18, APPLY_DECISIONS #8):** the handle is 4b-2's `MoverAt::Player(slot)` (`collision_resolve.md` T9); 4c-4 adds `MovementWorld::mover_state` / `set_mover_state` (P), and 4b-2's F22 reads the state at its start and writes it back around every call that can reach the player's block.
- **Q-4c4-9 (against 4c §5.4.1).** `PlayerCollision::size()` is
  documented as radius and height (the decomp's names); 4b-2 read the
  mover's use and names +0x04 the sweep's lift and +0x08 its radius.
  Planned with 4b-2's names; the pair keeps its order.
  **Answered (2026-11-18, P2-67):** 4b-2's reading: the pair is `(lift, radius)` (F16, N1).
- **Q-4c4-10.** Names marked P: the collision modes 2, 4, 6, 9 (the
  code treats 1, 3, 4, 9 alike apart from 3's clamp), and the map 0xB8
  of `func_80095A74` (4b's map ids name it).
  **Answered (2026-11-18, P2-87):** accepted as (P); 4b's map ids name the map (F9 takes 4b-1's name for 0xB8 when it exists).

## 12. Checks

The list of the planner brief's §10:

- [x] The C of every function was read in full (`1E6F080.c`); every function
      of the mapping for this unit appears once in §5 (checked against
      `scripts/g4fns.py tu`).
- [x] The contract table is complete; stop points and wraps are stated
      for the unit (none where none).
- [x] Thresholds have their bands and specials in the last column.
- [x] Pointers into tables cite O14 or O8 (none; the contact copy is O8).
- [x] Closed sets, flags and sentinels cite O1, O2, O4 or O5.
- [x] `&mut` outputs cite O6 (the exceptions listed under §2).
- [x] No duplicate type: grepped the interface declarations
      (`workers/p4c/scratch/src`), the committed `bt-core` and
      `bt-game-core` crates and the written plans of 4a, 4b and 4c.
- [x] One representation per concept.
- [x] Functions over about 80 lines have helpers (`func_80095C94` into five); no signature
      over about seven parameters.
- [x] Repeated blocks: the eight tracker forwards are one-liners, no helper.
- [x] No positional names left; the P names are listed in §11.
- [x] Initialised data named as ROM content; no values.
- [x] No body, formula or quoted C.
- [x] Every decision has an id; rejected forms in §10.
- [x] Open questions carry the proposal followed ("Planned so").
- [x] The declarations compile (`workers/p4c/g4/src/collision.rs`, `cargo
      check`, 2026-11-17).

Not checked: 4b-2's final form of `MoverState` (Q-4c4-8); its place is
fixed by 4b-2's T9 (`MoverAt`, APPLY_DECISIONS #8).
