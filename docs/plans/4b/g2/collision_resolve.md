# Plan: bt_game::subsystems::collision, queries and the mover (from core2/1ED4440.c, 1EADCF0.c, the probe of 1E9F060.c, `func_800C84B0` of 1EA1DA0.c; decomp FORK HEAD)

Group-wide questions: `collision.md` §11.

## 1. Summary

Helpers over the registry (`collision.md`): a segment with a margin and
its raised form, the ground snap, sphere push-outs, two wall slides, a
line of sight, a vertical probe split into steps of 500, a short sweep,
a raised sweep, the copy of a triangle, the surface kind of a triangle's
flags; and the mover: the move-and-slide of a character (up to five
passes of a swept sphere from the previous position, sliding along the
contact, snapped to the tracked ground). Shape: free functions generic
over the world; the mover's state is a struct the caller owns
(`MoverState`, the player's component or a step's local).

## 2. Contract (ids C)

| Id | Original | Reads / writes | Calls | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `func_800FAB50` [D], `func_800FABF4` | w `to` on a hit | `segment_hit` | none | – | none | any | – | – |
| C2 | `func_800FACA0` | w `position.y` | `segment_hit` | none | – | none | the unused second argument | – | – |
| C3 | `func_800FAD68`, `func_800FAE44` | w position (and the copy) | `sphere_hit`, C2 | none | – | none | any | – | – |
| C4 | `func_800FAF78` [D], `func_800FB040` | w `to`; FB040 rw `slide_side` | – | none | – | none | any | – | – |
| C5 | `func_800FB1B0`, `func_800FB1EC` [D] | – | `segment_hit`, `spline_path::position` | none | – | none | a path of 2 points or more | – | – |
| C6 | `func_800FB2AC`, `func_800FB338`, `func_800FB350` | w position, `height` | g1 `map_segment_hit` | none | the result 0 of FB338 and FB350 | none | any | – | – |
| C7 | `func_800FB3C0` [D], `func_800FB434` | w `to` | `sweep_hit` | none | – | none | any | – | – |
| C8 | `func_800FB508` | – | – | none | – | none | – | – | – |
| C9 | `func_800C5BE4`, `func_800C5CC0` | w the probe record | g1 `map_segment_hit` or `segment_hit`, `hit_owner` | none | – | none | any | – | the record's +0x16 |
| C10 | `func_800C84B0` | r `SurfaceKinds` (ROM) | – | none | kinds as the table gives | none | any | the table from ROM | – |
| C11 | `func_800D4400` | rw `on_ground`; w position.y | C14, tracker floor height and normal | none | – | none | – | – | – |
| C12 | `func_800D4534`, `func_800D4564` [D] | w the contact's vertices | g1 `last_hit_vertices` | none | – | none | – | – | – |
| C13 | `func_800D4584` | rw `MoverState`; w position | `progress_flag`, C3, C1, C7, C11, C12, C4, `sweep_hit`, `tracker_step_height`, bt_core geometry | none | – | **`contact_count` wraps at 256** | – | – | the five pass records (locals) |
| C14 | `func_800D4D5C` [D] | – | `set_marker_hit_hook`, the state's refresh hook, the tracker's three set-up calls, `clear_marker_hit_hook` | none | – | none | – | hook values (adapter table) | – |

**Exceptions to O6.** C11 and C13 write the caller's position and the
mover state through `&mut`: the position is the caller's (an actor's or
the player's), read and written between calls of stubs (O6's stop-point
rule does not apply; the "pointer passed on" rule does: C13 hands the
position to C11, which hands it to the tracker; preferred). C1, C3, C4,
C6, C7 keep `&mut` because the callers pass a part of a bigger record
(the mover's pass, an actor's position): returning would make every
caller copy back (preferred, O6 allows it for an out-parameter that is
also read).

**G rows.** G4: `func_800FB338` and `func_800FB350` always answer 0
(no surface found) and never write the surface word: reproduced.

## 3. State (ids T)

| Id | Original | Rust | Rule |
|---|---|---|---|
| T1 | `D_801357C0` | `Collision::slide_side: f32` (a field added to S6) | the remembered side of `func_800FB040` |
| T2 | `D_8011A930` (17 pairs) | `Collision::surface_kinds: SurfaceKinds` | ROM content (D-18) |

## 4. Types (ids T)

```rust
//! `bt_game::subsystems::collision`, the queries and the mover (plan `collision_resolve.md`).
use bt_core::math::vec3::Vec3;

use crate::collision::{CollisionEnv, MarkerHitHook};
use crate::standins2::*;

/// T3 [fixed, O2: the kinds come from a ROM table; the code names three].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct SurfaceKind(pub i32);
impl SurfaceKind {
    /// No material bits.
    pub const NONE: Self = Self(0);
    /// A material the table does not list.
    pub const UNLISTED: Self = Self(1);
    /// Flag bit 17 (water, N3).
    pub const WATER: Self = Self(4);
}

/// T4 [fixed: ROM content, R-1.10]. `D_8011A930`: material bits → kind.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SurfaceKinds(pub Vec<(u32, SurfaceKind)>);

/// T5 [fixed]. The result of a vertical probe (0x1C bytes, `GroundHit` of
/// `core2/1E9F060.c`): 4c's ground tracker holds several.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct GroundHit {
    /// +0x00.
    pub normal: Vec3,
    /// +0x0C: the hit point's y, or the end of the probe.
    pub height: f32,
    /// +0x10: the triangle's flags, empty without a hit.
    pub flags: SurfaceFlags,
    /// +0x14: cleared by every probe; no reader found (Q-4b2-12).
    pub reserved: u16,
    /// +0x16: not written by the probe; the tracker clears it (4c names it).
    pub spare: u16,
    /// +0x18 [O4].
    pub owner: Option<AssetRef>,
}

/// T6 [fixed; the owner of the record is this unit, 4c embeds it]. The
/// mover's state (`CollisionStateD4584`, 0x58 bytes). The player's state
/// lives in its collision block in the world and is reached by the
/// handle `GroundTrackerRef` (the owning slot; P1-12, Q-4b2-10); the field
/// names of +0x18, +0x50 and +0x57 are 4c-4's (`4c/g4/collision.md` T1).
pub struct MoverState<W> {
    /// +0x00 [O4: one test, non-NULL]: the handle of the player's tracker
    /// and state (`GroundTrackerRef(slot)`); `None` for a move step's state.
    pub ground_tracker: Option<GroundTrackerRef>,
    /// +0x04: the sweep's height above the position.
    pub lift: f32,
    /// +0x08.
    pub radius: f32,
    /// +0x0C: the hit hook for the tracker's probes (C14; Q-4b2-9). It
    /// writes into the player's block through the world (P1-12).
    pub on_hit: Option<MarkerHitHook<W>>,
    /// +0x10: called with the state before the tracker's probes (no null
    /// test: None panics there; the move steps' state has neither a
    /// tracker nor this hook, physics_steps.md F5).
    pub refresh: Option<fn(&mut W, &mut MoverState<W>)>,
    /// +0x14: the surfaces the mover skips (the water bits are added).
    pub skip: SurfaceFlags,
    /// +0x18: 4c's copy of `on_ground` (not touched by this unit; 4c-4 N).
    pub was_on_ground: u8,
    /// +0x1C [O4].
    pub contact: Option<TriangleHit>,
    /// +0x20.
    pub contact_vertices: [Vec3; 3],
    /// +0x44.
    pub contact_normal: Vec3,
    /// +0x50 [O4]: the marker the player stands on, written by 4c's hooks
    /// (`record_standing_on`, `clear_standing_on`; not touched here).
    pub standing_on: Option<MarkerId>,
    /// +0x54 [O1: a byte; 4c's getters hand it out as a byte]. This unit
    /// stores only 1.
    pub stuck: u8,
    /// +0x55: wraps (C13).
    pub contact_count: u8,
    /// +0x56 [O1 as `stuck`].
    pub on_ground: u8,
    /// The word the hit hook gets (P2-38, Q-4b2-9): the player's slot,
    /// set by the owner (the original's register holds the state's
    /// address; the slot is its handle form). +0x57 is padding (O10).
    pub hook_argument: i32,
}

/// T7 [preferred]. One pass of the mover (`CollisionRecordD4584`, a local).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct MoverPass {
    pub to: Vec3,
    pub from: Vec3,
    pub contact: Option<TriangleHit>,
    pub normal: Vec3,
    pub raised_to: Vec3,
    pub raised_from: Vec3,
    pub early_hit: Option<TriangleHit>,
    pub early_normal: Vec3,
    pub contact_vertices: [Vec3; 3],
    pub on_ground: u8,
}

/// T8. The game flag that switches the mover off (`0x664`; Q-4b2-12, P4-07):
/// 4b-4's `GameFlag::MOVER_OFF` (P), used under that name.
pub const MOVER_OFF_FLAG: GameFlag = GameFlag::MOVER_OFF;

/// T9 [fixed: APPLY_DECISIONS #8, P1-12's open part]. Where the mover's
/// state lives, as F19, F21, F22 and F29 take it: the player's state in
/// its collision block, reached by the handle through `MovementWorld`
/// (`mover_state` / `set_mover_state`, R-up on 4c-4, P), or a move step's
/// local state (`physics_steps.md` F5), which has no owner a handle could
/// name. For `Player`, the function reads the state at its start, hands
/// the helpers (F23 to F28) and the hooks that copy, writes it back
/// before every call that can reach the player's block (the hooks, the
/// tracker calls) and reads it again after, and writes it back at its
/// end.
pub enum MoverAt<'a, W> {
    Player(PlayerSlot),
    Local(&'a mut MoverState<W>),
}

/// N3 [fixed for group 1's flag word, §5.5 of the interface]. Bit 17 and
/// the material bits.
impl SurfaceFlags {
    /// Bit 17: the surface counts as water for the surface kind.
    pub const WATER_KIND: Self = Self(1 << 17);
    /// Bits 12..8, as stored: the key of the kind table.
    pub fn material(self) -> u32 { todo!() }
}
```

`GroundTrackerRef` is 4c's (the player's tracker, `actors::player::movement`;
standins2). `GameFlag` is group 4's (interface T).

The six tracker calls (`tracker_floor_height`, `tracker_floor_normal`,
`tracker_step_height`, `set_tracker_position`, `set_tracker_skip`,
`update_tracker`) are 4c-4's `MovementWorld` methods taking
`GroundTrackerRef` (P1-12, Q-4c4-2 (a)); the scratch crate's stand-in
trait carries that name. R-up for 4c-4 (P4-05, Q-4c4-3): `CollisionWorld`
gets `probe(&mut self, position: &Vec3, from_y: f32, to_y: f32, skip:
SurfaceFlags) -> (Option<TriangleHit>, GroundHit)`, the same form for
`probe_in_steps`, and `copy_hit_triangle(&mut self, hit: TriangleHit) ->
CollisionTriangle` (F15 on the hit's record), beside `set_querier` and
`clear_querier` (`collision.md` F11, F13).

R-up for 4c-4 (APPLY_DECISIONS #8, T9; names P): `MovementWorld` gets
`mover_state(&mut self, player: PlayerSlot) -> MoverState<Self>` and
`set_mover_state(&mut self, player: PlayerSlot, state: MoverState<Self>)`,
the player's mover state in its collision block, read and written whole.
4c-4 calls F22 and F29 with `MoverAt::Player(slot)`; the move steps call
them with `MoverAt::Local(&mut state)`.

## 5. Functions (ids F)

| Id | Original(s) | Rust item | Kind | Contract | fixed/preferred |
|---|---|---|---|---|---|
| F1 | `func_800FAB50` | `segment_hit_with_margin` (`CollisionWorld`) | ported | C1 | fixed |
| F2 | `func_800FABF4` | `raised_segment_hit_with_margin` | ported | C1 | fixed |
| F3 | `func_800FACA0` | `snap_to_ground` | ported | C2 | fixed |
| F4 | `func_800FAD68` | `push_out` | ported (no caller in the game) | C3 | fixed |
| F5 | `func_800FAE44` | `push_out_from` | ported | C3 | fixed |
| F6 | `func_800FAF78` | `slide_along` | ported | C4 | fixed |
| F7 | `func_800FB040` | `slide_along_sideways` | ported (no caller in the game) | C4 | fixed |
| F8 | `func_800FB1B0` | `line_of_sight_hit` | ported | C5 | fixed |
| F9 | `func_800FB1EC` | `visible_path_parameter` | ported | C5 | fixed |
| F10 | `func_800FB2AC` | `snap_to_map` | ported | C6 | fixed |
| F11 | `func_800FB338` | `surface_below` | ported | C6 | fixed |
| F12 | `func_800FB350` | `surface_at` | ported | C6 | fixed |
| F13 | `func_800FB3C0` | `short_sweep_hit` (`CollisionWorld`) | ported | C7 | fixed |
| F14 | `func_800FB434` | `raised_sweep_hit` | ported | C7 | fixed |
| F15 | `func_800FB508` | `copy_triangle` | ported, O6: returned | C8 | fixed |
| F16 | `func_800C5BE4` | `probe` | ported | C9 | fixed |
| F17 | `func_800C5CC0` | `probe_in_steps` | ported | C9 | fixed |
| F18 | `func_800C84B0` | `surface_kind` | ported | C10 | fixed |
| F19 | `func_800D4400` | `snap_to_tracked_ground` | ported | C11 | fixed |
| F20 | `func_800D4534` | `contact_vertices` | ported, O6: returned | C12 | fixed |
| F21 | `func_800D4564` [D] | `store_contact_vertices` | ported | C12 | fixed |
| F22 | `func_800D4584` | `resolve_move` | split: F23 to F28 | C13 | fixed |
| F23 | – | `begin_pass` | helper: the pass's ends from the last pass or the input | C13 | preferred |
| F24 | – | `early_check` | helper: the long move's segment test and its rejection | C13 | preferred |
| F25 | – | `sweep_pass` | helper: the raised ends and the sweep; the contact recorded | C13 | preferred |
| F26 | – | `repeated_contact` | helper: the third pass's combined normal and push (i == 2) | C13 | preferred |
| F27 | – | `slide_off_wall` | helper: a steep wall while falling | C13 | preferred |
| F28 | – | `slope_correction` | helper: normal y above 0.6 | C13 | preferred |
| F29 | `func_800D4D5C` [D] | `refresh_tracker` | ported | C14 | fixed |

Counts: 23 originals; planned 23, merged 0, split 1 (into six helpers),
deferred 0, dropped 0.

```rust
/// 4c's tracker (`MovementWorld`, by handle: P1-12) and the progress
/// flags, as this unit calls them.
pub trait ResolveEnv: CollisionEnv + MovementWorld + ProgressCalls {}

/// F1. The segment with its end moved outwards by `margin`; on a hit `to`
/// is the hit point moved back by it. [D]: the copy of `to` is a K&R call
/// with one argument (the second register is `to`).
pub fn segment_hit_with_margin<W: ResolveEnv>(world: &mut W, from: &Vec3, to: &mut Vec3, normal: &mut Vec3, skip: SurfaceFlags, margin: f32) -> Option<TriangleHit> { todo!() }
/// F2. F1 with both ends raised by `lift`; `to` lowered back on a hit.
pub fn raised_segment_hit_with_margin<W: ResolveEnv>(world: &mut W, from: &Vec3, to: &mut Vec3, normal: &mut Vec3, skip: SurfaceFlags, margin: f32, lift: f32) -> Option<TriangleHit> { todo!() }
/// F3. The segment from 100 above to 500 below; a hit facing down that is
/// not two-sided is ignored; else the position is raised to the hit.
pub fn snap_to_ground<W: ResolveEnv>(world: &mut W, position: &mut Vec3, unused: f32, skip: SurfaceFlags) { todo!() }
/// F4. The sphere at the raised position; pushed out by 1.3 times the
/// answer, then F3 if `snap`. No caller in the game.
pub fn push_out<W: ResolveEnv>(world: &mut W, position: &mut Vec3, radius: f32, lift: f32, snap: bool, skip: SurfaceFlags) { todo!() }
/// F5. As F4 with twice the answer; `pushed` gets the position before the snap.
pub fn push_out_from<W: ResolveEnv>(world: &mut W, position: &mut Vec3, pushed: &mut Vec3, radius: f32, lift: f32, snap: bool, skip: SurfaceFlags) { todo!() }
/// F6. `to` moved along the normal by the difference of the two moves
/// against it, at least 5.
pub fn slide_along(from: &Vec3, to: &mut Vec3, raised_from: &Vec3, raised_to: &Vec3, normal: &Vec3) { todo!() }
/// F7. As F6 along the normal turned by 45 degrees times the move's dot,
/// to the side remembered (renewed if `renew_side`). No caller in the game.
pub fn slide_along_sideways<W: ResolveEnv>(world: &mut W, from: &Vec3, to: &mut Vec3, raised_from: &Vec3, raised_to: &Vec3, normal: &Vec3, renew_side: bool) { todo!() }
/// F8. The first hit between the points, `None` when the way is clear.
pub fn line_of_sight_hit<W: ResolveEnv>(world: &mut W, from: &Vec3, to: &Vec3, skip: SurfaceFlags) -> Option<TriangleHit> { todo!() }
/// F9. The first of `t`, 1 and 0 whose point of the path is visible from
/// `from`; `t` if none is.
pub fn visible_path_parameter<W: ResolveEnv>(world: &mut W, subtype: u8, points: &[Vec3], t: f32, from: &Vec3, skip: SurfaceFlags) -> f32 { todo!() }
/// F10. The map's segment `height` above to below the position, skipping
/// every material; on a hit the position moves there.
pub fn snap_to_map<W: ResolveEnv>(world: &mut W, position: &mut Vec3, height: f32) -> Option<TriangleHit> { todo!() }
/// F11. Always `false`; `height` gets the point's y (G4).
pub fn surface_below(point: &Vec3, height: &mut f32) -> bool { todo!() }
/// F12. The surface word cleared, `height` the position's y, then F10 20
/// either way and F11 on a hit; always `false` (G4).
pub fn surface_at<W: ResolveEnv>(world: &mut W, position: &Vec3, surface: &mut i32, height: &mut f32) -> bool { todo!() }
/// F13. `None` when the points lie farther apart than the radius; else
/// the providers' sweep. [D]: the distance is a K&R call without arguments.
pub fn short_sweep_hit<W: ResolveEnv>(world: &mut W, from: &Vec3, to: &mut Vec3, radius: f32, normal: &mut Vec3, steps: i32, skip: SurfaceFlags) -> Option<TriangleHit> { todo!() }
/// F14. The sweep with both ends raised by `lift`; `to` lowered back on a hit.
pub fn raised_sweep_hit<W: ResolveEnv>(world: &mut W, from: &Vec3, to: &mut Vec3, lift: f32, radius: f32, normal: &mut Vec3, steps: i32, skip: SurfaceFlags) -> Option<TriangleHit> { todo!() }
/// F15. A copy of the triangle record (all twelve bytes).
pub fn copy_triangle(triangle: &CollisionTriangle) -> CollisionTriangle { todo!() }
/// F16. The vertical segment from `from_y` to `to_y` over the position:
/// the map alone when every material is skipped, else every provider.
pub fn probe<W: ResolveEnv>(world: &mut W, position: &Vec3, from_y: f32, to_y: f32, skip: SurfaceFlags, hit: &mut GroundHit) -> Option<TriangleHit> { todo!() }
/// F17. F16 in two parts when the span exceeds 500 (the second starts one
/// unit back into the first).
pub fn probe_in_steps<W: ResolveEnv>(world: &mut W, position: &Vec3, from_y: f32, to_y: f32, skip: SurfaceFlags, hit: &mut GroundHit) -> Option<TriangleHit> { todo!() }
/// F18. Water (bit 17) first, none for no material, the table's kind, or unlisted.
pub fn surface_kind<W: ResolveEnv>(world: &W, flags: SurfaceFlags) -> SurfaceKind { todo!() }
/// F19. Refreshes the tracker (F29); not on ground; then, unless the
/// floor is steeper than the snap's limit, the position is put on the
/// floor if below it, or if it was on ground and moves down and is within
/// the snap's reach (30 on a gentle floor, 5 on a flat one).
pub fn snap_to_tracked_ground<W: ResolveEnv>(world: &mut W, mover: MoverAt<'_, W>, position: &mut Vec3, motion: &Vec3) { todo!() }
/// F20. The vertices of the last hit, if there is a triangle.
pub fn contact_vertices<W: ResolveEnv>(world: &mut W, triangle: Option<TriangleHit>) -> Option<[Vec3; 3]> { todo!() }
/// F21. The vertices of the last hit into the state.
pub fn store_contact_vertices<W: ResolveEnv>(world: &mut W, mover: MoverAt<'_, W>) { todo!() }
/// F22. Unless the mover is off: the start pushed out, then up to five
/// passes; after five, the pushed start (and `stuck` if falling against a
/// contact off the ground); else the last pass's end.
pub fn resolve_move<W: ResolveEnv>(world: &mut W, mover: MoverAt<'_, W>, previous: &Vec3, position: &mut Vec3, motion: &Vec3) { todo!() }
fn begin_pass(passes: &mut [MoverPass; 5], index: usize, previous: &Vec3, position: &Vec3) { todo!() }
fn early_check<W: ResolveEnv>(world: &mut W, state: &MoverState<W>, pass: &mut MoverPass, skip: SurfaceFlags) { todo!() }
fn sweep_pass<W: ResolveEnv>(world: &mut W, state: &mut MoverState<W>, pass: &mut MoverPass, skip: SurfaceFlags) -> Option<TriangleHit> { todo!() }
fn repeated_contact<W: ResolveEnv>(world: &mut W, state: &MoverState<W>, passes: &mut [MoverPass; 5], skip: SurfaceFlags) { todo!() }
fn slide_off_wall<W: ResolveEnv>(world: &mut W, state: &MoverState<W>, pass: &mut MoverPass, motion: &Vec3, skip: SurfaceFlags) { todo!() }
fn slope_correction<W: ResolveEnv>(world: &mut W, state: &MoverState<W>, pass: &mut MoverPass, index: usize, previous: &Vec3) { todo!() }
/// F29. The state's hook set as the collision's hit hook (argument Q-4b2-9),
/// the state's refresh hook, the tracker's position, skip set and update,
/// the hit hook cleared.
pub fn refresh_tracker<W: ResolveEnv>(world: &mut W, position: &Vec3, mover: MoverAt<'_, W>) { todo!() }
```

## 6. The cut

File `subsystems/collision/queries.rs` (F1 to F18) and
`subsystems/collision/mover.rs` (T6, T7, T9, F19 to F29). `func_800D4584`
(197 lines) becomes the five-pass loop with F23 to F28; the pass records
are a local array (T7). O7: F25 records the contact into the state in the
original's order (count, triangle, normal after the vertices).

## 7. Idioms

- `func_800FB1EC` hands a single word as the three-float point buffer
  (the padding beside it takes the rest): the port uses a `Vec3`.
- `func_800FB508` stores the five fields out of order; nothing observes
  the order (no stop point): returned as a value.
- `func_800D4584`'s "outward-facing hit" rejection restores the pass's
  end from the copy made before the test; F24 keeps that copy.
- The repeated-contact branch of the third pass reads the second pass
  (`passes[1]`) as "the previous" and the first as "the first".

## 8. Names (ids N)

| Id | Name | Original |
|---|---|---|
| N1 | mover, pass | `func_800D4584`, its five records |
| N2 | lift | the state's +0x04 (the sweep's height above the feet) |
| N3 | `WATER_KIND` | flag bit 17 |
| N4 | slide side | `D_801357C0` |
| N5 | surface kind | `func_800C84B0`'s answer |
| N6 | probe, ground hit | `func_800C5BE4`, `GroundHit` |

## 9. For the specification and the adapter

- Thresholds: F19 (floor normal y against 0.432 and 0.9; position within
  30 or 5 above the floor; equality: not snapped), F13 (`radius² <
  distance²`: equality sweeps), F6/F7 (the slide at least 5), F17 (span
  500: equality is one probe), F24 (move² > 100; normal y in [0, 0.02);
  the step height minus 1 against the y change), F27 (|normal y| < 0.01),
  F28 (normal y > 0.6; |dy| < 0.01), F3 (normal y < 0).
- `contact_count`: the specification includes 255 before a contact.
- The mover's state as the adapter's `MoverState` (0x58 bytes); the
  pass records are not observable.
- Stubs in order for F29: `set_marker_hit_hook`, the refresh hook, the
  tracker's position, skip set, update, `clear_marker_hit_hook`.

## 10. Considered and rejected

- Returning the moved position from `resolve_move`: the position is
  written in the middle of a pass by F19 and read by the next call.
- Merging F1 and F2, F13 and F14 with an optional lift: four entry
  points, four contracts.
- `bool` for `stuck` and `on_ground`: O1 needs the 4c writers.

## 11. Open questions

- **Q-4b2-9 (demand on 4c; group-wide with `collision.md`).** `func_800D4D5C`
  hands the collision's hit hook the mover state's address as its
  argument (assembly: the second register still holds it). Options:
  (a) the state carries a word the owner sets (`hook_argument`, the
  player's slot); (b) a hook type that takes the mover state. Recommended
  (a). Assumed (a).
  **Answered (2026-11-18, P2-38):** (a): `MoverState::hook_argument`
  holds the player's slot, set by its owner (4c-4); the slot is the
  handle form of the state's address and fits P1-12.
- **Q-4b2-10 (demand on 4c).** The mover state is this unit's record
  (T6); the player's collision component embeds it. 4c names
  `unknown_18`, `unknown_50`, `unknown_57`, `spare` and decides O1 for
  `stuck` and `on_ground`. The tracker's id type (`GroundTrackerRef`) is
  4c's.
  **Answered (2026-11-18, P1-12):** (a), handles, not borrows: the six
  tracker calls are `MovementWorld` methods taking `GroundTrackerRef`
  (the owning slot); the mover reaches the player's state by the same
  handle; the hit hook writes through the world; 4c-4's names are in T6
  (`was_on_ground`, `standing_on`, +0x57 padding; `stuck` and
  `on_ground` stay bytes). The signature form of F19, F21, F22 and F29
  that serves both holders was left open (the move step's local state of
  `physics_steps.md` F5 has no owner a handle could name).
  **Answered (2026-11-18, APPLY_DECISIONS #8):** the enum `MoverAt {
  Player(slot), Local(&mut state) }` (T9) is the argument of F19, F21,
  F22 and F29; the player's arm reaches its block through
  `MovementWorld::mover_state` and `set_mover_state` (R-up on 4c-4, P).
- **Q-4b2-11.** `func_800FB338` and `func_800FB350` never find a surface
  (both return 0; `fx/ripple` and `fx/splash25d` test the answer).
  Reproduced (G4); recommended to keep.
  **Answered (2026-11-18, P1-23):** reproduced with the G row G4
  (defined but wrong behaviour of the original).
- **Q-4b2-12 (names).** The flag 0x664 that switches the mover off, and
  the probe record's +0x14 (`reserved`). Recommended: the flag's name from
  group 4's flag list when it is planned.
  **Answered (2026-11-18, P4-07):** 4b-4 names the flag
  `GameFlag::MOVER_OFF` (P) (`4b/g4/progress.md`); T8 uses it. `reserved`
  keeps its name (4c-4 reads it as `floor_reserved`).

## 12. Checks

- [x] The C of all 23 functions read in full (`func_800D4D5C` from the
      source; the extractor's list missed it); each appears once in §5.
- [x] Contract complete; no stop point; the one wrap is `contact_count`.
- [x] Thresholds with specials (§9); no random context.
- [x] Pointers into tables: the kind table (ROM content), the tracker (4c's id).
- [x] Closed sets: `SurfaceKind` O2; `ground_tracker`, `contact`, `owner` O4.
- [x] `&mut` outputs: §2's exceptions with their reasons.
- [x] No duplicate type (grepped: `GroundHit`, `MoverState`, `SurfaceKind`).
- [x] One representation per concept.
- [x] `func_800D4584` has helpers; signatures at most seven parameters but
      the interface's sweep forms (eight).
- [x] Repeated blocks: the raised ends (F2, F14, F25 use the same form).
- [x] No placeholder names but the `unknown_` fields 4c names (L1: this
      unit does not touch them).
- [x] Initialised data: T2 ROM content, no values.
- [x] No body, formula or quoted C.
- [x] Ids and fixed/preferred; rejected forms listed.
- [x] Questions have options and a recommendation.
- [x] Declarations compile (scratch crate).
