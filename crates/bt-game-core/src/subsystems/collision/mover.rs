//! The collision mover: a sphere moved along a segment in up to five passes,
//! sliding along what it hits, snapped to the tracked ground (`func_800D4584`
//! and its neighbours of `core2/1EADCF0.c`; plan `g2/collision_resolve.md`,
//! F19 to F29).
//!
//! | Original | Rust |
//! |---|---|
//! | `func_800D4400` | [`snap_to_tracked_ground`] (F19) |
//! | `func_800D4534` | [`contact_vertices`] (F20) |
//! | `func_800D4564` | [`store_contact_vertices`] (F21) |
//! | `func_800D4584` | [`resolve_move`] (F22) with the helpers F23 to F28 |
//! | `func_800D4D5C` | [`refresh_tracker`] (F29) |
//!
//! The records are the plan's T6 [`MoverState`] (the mover's state, 0x58 bytes
//! in the original), T7 [`MoverPass`] (one pass, a local array of five in the
//! original) and T9 [`MoverAt`] (where the state lives: the player's collision
//! block, reached through [`MovementWorld`], or a move step's local state).
//! The game flag that switches the mover off (T8) is
//! [`GameFlag::MOVER_OFF`]. The original's globals are none: the mover's
//! only state is the record the caller owns (`CollisionStateD4584`).
//!
//! The mover calls the collision queries of its own module directly
//! ([`queries`](super::queries): the margin segment, the push-out, the slide,
//! the sweeps; [`cube_props`](super::cube_props): the providers' sweep and the
//! marker-hit hook), the map's last hit through [`GeometryWorld`], the
//! tracker's six calls through [`MovementWorld`] (4c's, by handle) and the
//! progress flag through [`ProgressWorld`] (R-reach).
//!
//! Equivalence decisions:
//!
//! * **The state of the player** lives in its collision block, which the
//!   hooks and the tracker's calls reach through the world: each function
//!   that gets [`MoverAt::Player`] reads the state at its start
//!   ([`MovementWorld::mover_state`]) into a working copy, writes it back
//!   before every call that can reach the block (the two hooks and the
//!   tracker's calls) and reads it again after the tracker's calls, and writes
//!   it back at its end (T9). A [`MoverAt::Local`] state is copied the same
//!   way, so the code is one.
//! * **`previous` is written.** `func_800D4584` pushes the previous position out
//!   of the geometry (`func_800FAE44` moves it, and snaps it to the ground)
//!   and starts every pass from it, so the caller's buffer holds the pushed
//!   position after the call; the port takes `previous` as `&mut` (the
//!   plan's signature has a shared reference: a deviation, see the report).
//! * The sweeps' triangles are compared by [`TriangleHit`] equality where the
//!   original compares the pointers (O14): the index in the list and the
//!   record.
//! * A hit hook (`on_hit`) is passed to the collision as the hook with the
//!   state's `hook_argument` where the original passes the state's address
//!   (Q-4b2-9: the player's slot); a state without a ground tracker or without a
//!   refresh hook panics where the original calls through NULL.
//! * The pass records are locals of the original; the five of them are an array
//!   of [`MoverPass`], the sweeps' scratch (`raised_to`, `raised_from`) stays in
//!   them because the slide reads the end the sweep moved.
//! * `contact_count` is a byte: it wraps at 256 (C13).

use super::MarkerHitHook;
use super::cube_props::{CollisionEnv, clear_marker_hit_hook, set_marker_hit_hook, sweep_hit};
use super::queries::{
    push_out_from, raised_segment_hit_with_margin, raised_sweep_hit, slide_along,
};
use crate::actors::framework::markers::MarkerId;
use crate::actors::player::PlayerSlot;
use crate::actors::player::movement::{GroundTrackerRef, MovementWorld};
use crate::subsystems::progress::{GameFlag, ProgressWorld};
use crate::world::spatial::{GeometryWorld, SurfaceFlags, TriangleHit};
use bt_core::math::geometry::{
    closest_point_on_triangle_edges, project_onto_triangle_plane, ray_plane_intersection,
};
use bt_core::math::scalar::abs_f32;
use bt_core::math::vec3::{self, Vec3};

/// T6 \[fixed; the owner of the record is this unit, 4c embeds it\]. The
/// mover's state (`CollisionStateD4584`, 0x58 bytes). The player's state
/// lives in its collision block in the world and is reached by the
/// handle `GroundTrackerRef` (the owning slot; P1-12, Q-4b2-10); the field
/// names of +0x18, +0x50 and +0x57 are 4c-4's (`4c/g4/collision.md` T1).
pub struct MoverState<W> {
    /// +0x00 \[O4: one test, non-NULL\]: the handle of the player's tracker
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
    /// +0x1C \[O4\].
    pub contact: Option<TriangleHit>,
    /// +0x20.
    pub contact_vertices: [Vec3; 3],
    /// +0x44.
    pub contact_normal: Vec3,
    /// +0x50 \[O4\]: the marker the player stands on, written by 4c's hooks
    /// (`record_standing_on`, `clear_standing_on`; not touched here).
    pub standing_on: Option<MarkerId>,
    /// +0x54 \[O1: a byte; 4c's getters hand it out as a byte\]. This unit
    /// stores only 1.
    pub stuck: u8,
    /// +0x55: wraps (C13).
    pub contact_count: u8,
    /// +0x56 \[O1 as `stuck`\].
    pub on_ground: u8,
    /// The word the hit hook gets (P2-38, Q-4b2-9): the player's slot,
    /// set by the owner (the original's register holds the state's
    /// address; the slot is its handle form). +0x57 is padding (O10).
    pub hook_argument: i32,
}

impl<W> Clone for MoverState<W> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<W> Copy for MoverState<W> {}

impl<W> Default for MoverState<W> {
    fn default() -> Self {
        MoverState {
            ground_tracker: None,
            lift: 0.0,
            radius: 0.0,
            on_hit: None,
            refresh: None,
            skip: SurfaceFlags::default(),
            was_on_ground: 0,
            contact: None,
            contact_vertices: [Vec3::ZERO; 3],
            contact_normal: Vec3::ZERO,
            standing_on: None,
            stuck: 0,
            contact_count: 0,
            on_ground: 0,
            hook_argument: 0,
        }
    }
}

/// T7 \[preferred\]. One pass of the mover (`CollisionRecordD4584`, a local).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct MoverPass {
    /// +0x00 (`dest`): where the pass ends.
    pub to: Vec3,
    /// +0x0C (`start`): where the pass starts.
    pub from: Vec3,
    /// +0x18 (`tri`): the triangle the pass's sweep hit.
    pub contact: Option<TriangleHit>,
    /// +0x1C: the sweep's normal.
    pub normal: Vec3,
    /// +0x28 (`raised_dest`): `to` raised by the lift, moved by the sweep.
    pub raised_to: Vec3,
    /// +0x34 (`raised_start`): `from` raised by the lift.
    pub raised_from: Vec3,
    /// +0x40 (`pre_hit`): the long move's early test.
    pub early_hit: Option<TriangleHit>,
    /// +0x44 (`pre_data`, row 0): the early test's normal.
    pub early_normal: Vec3,
    /// +0x68 (`tri_verts`): the contact triangle's vertices.
    pub contact_vertices: [Vec3; 3],
    /// +0x8C: the state's `on_ground` after the pass's snap.
    pub on_ground: u8,
}

/// T8. The game flag that switches the mover off (`0x664`; Q-4b2-12, P4-07):
/// 4b-4's [`GameFlag::MOVER_OFF`], used under that name.
pub const MOVER_OFF_FLAG: GameFlag = GameFlag::MOVER_OFF;

/// T9 \[fixed: APPLY_DECISIONS #8, P1-12's open part\]. Where the mover's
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

impl<W> MoverAt<'_, W> {
    /// The same place again, for a second call (`MoverAt::Local` holds a
    /// unique borrow, which a call would otherwise move).
    pub fn reborrow(&mut self) -> MoverAt<'_, W> {
        match self {
            MoverAt::Player(slot) => MoverAt::Player(*slot),
            MoverAt::Local(state) => MoverAt::Local(&mut **state),
        }
    }
}

/// The world the mover needs (the plan's `ResolveEnv`): the collision's
/// providers and map queries ([`CollisionEnv`]), the player's tracker and
/// mover state ([`MovementWorld`]) and the progress flags ([`ProgressWorld`]).
pub trait ResolveEnv: CollisionEnv + MovementWorld + ProgressWorld {}

impl<W: CollisionEnv + MovementWorld + ProgressWorld> ResolveEnv for W {}

/// The ground tracker's steepest floor the mover snaps to (a normal's y below
/// it is a wall for the snap).
const STEEPEST_FLOOR: f32 = 0.432;
/// The floor normal's y from which the snap reaches only 5 (a flat floor).
const FLAT_FLOOR: f32 = 0.9;
/// The snap's reach above a gentle floor, and above a flat one.
const GENTLE_SNAP: f32 = 30.0;
const FLAT_SNAP: f32 = 5.0;
/// The water bits that the mover's skip always has (`0x20020`).
const ALWAYS_SKIPPED: SurfaceFlags = SurfaceFlags::WATER;
/// A pass's move whose squared length is over this gets the early test.
const LONG_MOVE_SQUARED: f32 = 100.0;
/// The early test's normal y range that makes the pass keep its height.
const LEVEL_NORMAL_Y: f32 = 0.02;
/// A wall's normal y (|y| below it) that the falling mover slides off.
const WALL_NORMAL_Y: f32 = 0.01;
/// A slope's normal y (above it) that gets the correction.
const SLOPE_NORMAL_Y: f32 = 0.6;
/// How near the projection of the pass's end must be to the triangle's plane.
const PLANE_TOLERANCE: f32 = 0.01;
/// The sweeps' sub-steps.
const SWEEP_STEPS: i32 = 3;
/// The mover's passes.
const PASSES: usize = 5;

/// The working copy of a mover state and the place it lives in (T9).
struct StateCell<'a, W> {
    home: MoverAt<'a, W>,
    state: MoverState<W>,
}

impl<'a, W: ResolveEnv> StateCell<'a, W> {
    /// Reads the state from its home.
    fn open(world: &mut W, home: MoverAt<'a, W>) -> Self {
        let state = match &home {
            MoverAt::Player(slot) => world.mover_state(*slot),
            MoverAt::Local(local) => **local,
        };
        StateCell { home, state }
    }

    /// Writes the working copy back to its home.
    fn publish(&mut self, world: &mut W) {
        match &mut self.home {
            MoverAt::Player(slot) => world.set_mover_state(*slot, self.state),
            MoverAt::Local(local) => **local = self.state,
        }
    }

    /// Reads the state from its home again, after a call that can have
    /// changed it there.
    fn reload(&mut self, world: &mut W) {
        self.state = match &self.home {
            MoverAt::Player(slot) => world.mover_state(*slot),
            MoverAt::Local(local) => **local,
        };
    }
}

/// The tracker of a state.
///
/// # Panics
///
/// If the state has none (the original reads the tracker's calls through NULL).
fn tracker_of<W>(state: &MoverState<W>, caller: &str) -> GroundTrackerRef {
    state
        .ground_tracker
        .unwrap_or_else(|| panic!("{caller}: the mover state has no ground tracker"))
}

/// F19 \[fixed\]. Refreshes the tracker ([`refresh_tracker`]); not on ground;
/// then, unless the floor is steeper than the snap's limit (normal y below
/// 0.432), the position is put on the floor if it is not above it, or if it was
/// on ground and moves down (`motion.y < 0`) and is within the snap's reach
/// above the floor (30 on a floor with normal y below 0.9, 5 on a flatter one;
/// equality: not snapped). `on_ground` is 1 where the position is on the
/// floor.
///
/// # Panics
///
/// As [`refresh_tracker`].
#[doc(alias = "func_800D4400")]
pub fn snap_to_tracked_ground<W: ResolveEnv>(
    world: &mut W,
    mover: MoverAt<'_, W>,
    position: &mut Vec3,
    motion: &Vec3,
) {
    let mut cell = StateCell::open(world, mover);
    snap_in(world, &mut cell, position, motion);
    cell.publish(world);
}

/// F19 on the working copy.
#[allow(clippy::neg_cmp_op_on_partial_ord)] // the original's `!(delta < 0)`
fn snap_in<W: ResolveEnv>(
    world: &mut W,
    cell: &mut StateCell<'_, W>,
    position: &mut Vec3,
    motion: &Vec3,
) {
    refresh_in(world, cell, position);
    let tracker = tracker_of(&cell.state, "snap_to_tracked_ground");
    let ground = world.tracker_floor_height(tracker);
    let normal = world.tracker_floor_normal(tracker);
    let was_on_ground = cell.state.on_ground;
    cell.state.on_ground = 0;
    if normal.y < STEEPEST_FLOOR {
        return;
    }
    if position.y <= ground {
        position.y = ground;
        cell.state.on_ground = 1;
        return;
    }
    if was_on_ground == 0 {
        return;
    }
    if !(motion.y < 0.0) {
        return;
    }
    let reach = if normal.y < FLAT_FLOOR {
        GENTLE_SNAP
    } else {
        FLAT_SNAP
    };
    if position.y < ground + reach {
        position.y = ground;
        cell.state.on_ground = 1;
    }
}

/// F20 \[fixed; O6: returned\]. The vertices of the last hit, if there is a
/// triangle (the original asks only then).
#[doc(alias = "func_800D4534")]
pub fn contact_vertices<W: GeometryWorld>(
    world: &mut W,
    triangle: Option<TriangleHit>,
) -> Option<[Vec3; 3]> {
    triangle?;
    Some(world.last_hit_vertices())
}

/// F21 \[fixed\]. The vertices of the last hit into the state. `\[D\]`: the
/// original is a K&R function without parameters that calls
/// `func_800AAD28` with the register that holds the state's vertices.
#[doc(alias = "func_800D4564")]
pub fn store_contact_vertices<W: ResolveEnv>(world: &mut W, mover: MoverAt<'_, W>) {
    let mut cell = StateCell::open(world, mover);
    cell.state.contact_vertices = world.last_hit_vertices();
    cell.publish(world);
}

/// F22 \[fixed\]. Unless the mover is off ([`MOVER_OFF_FLAG`]): the start is
/// pushed out of the geometry (`previous` is moved and snapped to the ground,
/// [`push_out_from`]), then up to five passes from it towards `position`; a
/// pass that hits nothing ends the move at its end, and after five passes the
/// move ends at the pushed start (and `stuck` is set if the mover fell against a
/// contact off the ground). A pass's end is checked by the early test for a long
/// move, snapped to the tracked ground, swept as a sphere raised by the lift, and
/// the contact is recorded in the state; the end then slides along the contact.
/// The moved position is written into `position`.
///
/// # Panics
///
/// As [`refresh_tracker`] and [`snap_to_tracked_ground`], when the state has a
/// tracker.
#[doc(alias = "func_800D4584")]
pub fn resolve_move<W: ResolveEnv>(
    world: &mut W,
    mover: MoverAt<'_, W>,
    previous: &mut Vec3,
    position: &mut Vec3,
    motion: &Vec3,
) {
    if world.progress_flag(MOVER_OFF_FLAG) {
        return;
    }
    let mut cell = StateCell::open(world, mover);
    resolve_in(world, &mut cell, previous, position, motion);
    cell.publish(world);
}

/// F22 on the working copy.
fn resolve_in<W: ResolveEnv>(
    world: &mut W,
    cell: &mut StateCell<'_, W>,
    previous: &mut Vec3,
    position: &mut Vec3,
    motion: &Vec3,
) {
    let skip = SurfaceFlags(cell.state.skip.0 | ALWAYS_SKIPPED.0);
    let mut pushed = Vec3::ZERO;
    push_out_from(
        world,
        previous,
        &mut pushed,
        cell.state.radius,
        cell.state.lift,
        true,
        skip,
    );
    let mut passes = [MoverPass::default(); PASSES];
    let mut ended_at = PASSES;
    for index in 0..PASSES {
        begin_pass(&mut passes, index, previous, position);
        early_check(world, &cell.state, &mut passes[index], skip);
        if cell.state.ground_tracker.is_some() {
            snap_in(world, cell, &mut passes[index].to, motion);
        }
        passes[index].on_ground = cell.state.on_ground;
        let contact = sweep_pass(world, &mut cell.state, &mut passes[index], skip);
        if contact.is_none() {
            ended_at = index;
            break;
        }
        if index == 2 {
            repeated_contact(world, &cell.state, &mut passes, skip);
        }
        slide_off_wall(world, &cell.state, &mut passes[index], motion, skip);
        slope_correction(world, &cell.state, &mut passes[index], index, previous);
        let pass = &mut passes[index];
        if vec3::is_nonzero(&pass.normal) {
            slide_along(
                &pass.from,
                &mut pass.to,
                &pass.raised_from,
                &pass.raised_to,
                &pass.normal,
            );
        }
    }
    if ended_at == PASSES
        && cell.state.on_ground == 0
        && cell.state.contact.is_some()
        && position.y < previous.y
    {
        cell.state.stuck = 1;
    }
    if ended_at == PASSES {
        vec3::copy(position, &pushed);
        return;
    }
    vec3::copy(position, &passes[ended_at].to);
}

/// F23 \[preferred\]. The pass's ends from the last pass or the input: pass 0
/// goes from the (pushed) previous position to the new one, the others start
/// where the pass before ended its slide.
fn begin_pass(passes: &mut [MoverPass; PASSES], index: usize, previous: &Vec3, position: &Vec3) {
    if index != 0 {
        passes[index].to = passes[index - 1].to;
        passes[index].from = passes[index - 1].from;
    } else {
        passes[index].to = *position;
        passes[index].from = *previous;
    }
}

/// F24 \[preferred\]. The long move's early test: a move over 10 long (squared
/// length over 100) is first checked with the margin segment of the radius less
/// one, raised by the lift; a hit facing the move (the move's direction against
/// the hit's normal) is dropped and the end restored; a hit whose normal is level
/// (y in \[0, 0.02)) keeps the pass's height, and, with a tracker, is repeated if
/// the end's height moved at least the tracker's step height less one.
fn early_check<W: ResolveEnv>(
    world: &mut W,
    state: &MoverState<W>,
    pass: &mut MoverPass,
    skip: SurfaceFlags,
) {
    let saved_to = pass.to;
    let mut direction = Vec3::ZERO;
    vec3::subtract(&mut direction, &pass.to, &pass.from);
    let squared = direction.x * direction.x + direction.y * direction.y + direction.z * direction.z;
    if squared > LONG_MOVE_SQUARED {
        let mut saved_y = pass.to.y;
        let margin = state.radius - 1.0;
        pass.early_hit = raised_segment_hit_with_margin(
            world,
            &pass.from,
            &mut pass.to,
            &mut pass.early_normal,
            skip,
            margin,
            state.lift,
        );
        if pass.early_hit.is_some() {
            vec3::normalize(&mut direction);
            if vec3::dot(&direction, &pass.early_normal) > 0.0 {
                pass.early_hit = None;
                vec3::copy(&mut pass.to, &saved_to);
            }
        }
        if pass.early_hit.is_some()
            && pass.early_normal.y >= 0.0
            && pass.early_normal.y < LEVEL_NORMAL_Y
        {
            if let Some(tracker) = state.ground_tracker {
                let threshold = world.tracker_step_height(tracker) - 1.0;
                if threshold <= abs_f32(saved_y - pass.to.y) {
                    pass.early_hit = raised_segment_hit_with_margin(
                        world,
                        &pass.from,
                        &mut pass.to,
                        &mut pass.early_normal,
                        skip,
                        margin,
                        state.lift,
                    );
                    saved_y = pass.to.y;
                }
            }
            pass.to.y = saved_y;
        }
    } else {
        pass.early_hit = None;
    }
}

/// F25 \[preferred\]. The raised ends and the sweep: both ends are raised by the
/// lift, the providers' sweep of the radius with three sub-steps moves the raised
/// end to the hit point, and a contact is recorded into the state in the
/// original's order (the vertices of the hit, the count, the triangle, the
/// normal; O7).
fn sweep_pass<W: ResolveEnv>(
    world: &mut W,
    state: &mut MoverState<W>,
    pass: &mut MoverPass,
    skip: SurfaceFlags,
) -> Option<TriangleHit> {
    pass.raised_from = Vec3::new(pass.from.x, pass.from.y + state.lift, pass.from.z);
    pass.raised_to = Vec3::new(pass.to.x, pass.to.y + state.lift, pass.to.z);
    pass.contact = sweep_hit(
        world,
        &pass.raised_from,
        &mut pass.raised_to,
        state.radius,
        &mut pass.normal,
        SWEEP_STEPS,
        skip,
    );
    if pass.contact.is_some() {
        state.contact_vertices = world.last_hit_vertices();
        state.contact_count = state.contact_count.wrapping_add(1);
        state.contact = pass.contact;
        vec3::copy(&mut state.contact_normal, &pass.normal);
    }
    pass.contact
}

/// F26 \[preferred\]. The third pass's repeated contact (the passes' index 2): a
/// contact that is the first pass's but not the second's takes the sum of the
/// second's and its own normal, normalised; a contact that is the first's and the
/// second's too is pushed out of its triangle: the pass's end is projected onto
/// the triangle's plane and moved away from it by the radius plus one, and the
/// raised sweep runs from there, unless the triangle is two-sided, where the end
/// is simply that point.
fn repeated_contact<W: ResolveEnv>(
    world: &mut W,
    state: &MoverState<W>,
    passes: &mut [MoverPass; PASSES],
    skip: SurfaceFlags,
) {
    combine_returning_normal(passes);
    if is_stuck_in_triangle(passes) {
        let pass = &mut passes[2];
        let Some(vertices) = contact_vertices(world, pass.contact) else {
            return;
        };
        pass.contact_vertices = vertices;
        let mut point = Vec3::ZERO;
        let mut push = Vec3::ZERO;
        project_onto_triangle_plane(&mut point, &pass.contact_vertices, &pass.to);
        vec3::subtract(&mut push, &pass.to, &point);
        vec3::set_length(&mut push, state.radius + 1.0);
        point.x += push.x;
        point.y += push.y;
        point.z += push.z;
        let two_sided = pass
            .contact
            .is_some_and(|hit| hit.triangle.flags.0 & SurfaceFlags::TWO_SIDED.0 != 0);
        if !two_sided {
            pass.contact = raised_sweep_hit(
                world,
                &point,
                &mut pass.to,
                state.lift,
                state.radius,
                &mut pass.normal,
                SWEEP_STEPS,
                skip,
            );
        } else {
            vec3::copy(&mut pass.to, &point);
        }
    }
}

/// F26's first half: the third pass's contact that is the first pass's but not
/// the second's takes the combined normal of the second's and its own.
fn combine_returning_normal(passes: &mut [MoverPass; PASSES]) {
    let first = passes[0].contact;
    let before = passes[1];
    let pass = &mut passes[2];
    if pass.contact == first && pass.contact != before.contact {
        pass.normal = combined_normal(&pass.normal, &before.normal);
    }
}

/// F26's second half is asked when the third pass's contact is the first's and
/// the second's.
fn is_stuck_in_triangle(passes: &[MoverPass; PASSES]) -> bool {
    passes[2].contact == passes[0].contact && passes[2].contact == passes[1].contact
}

/// The sum of two normals, normalised (F26's combined normal).
fn combined_normal(normal: &Vec3, before: &Vec3) -> Vec3 {
    let mut combined = Vec3::ZERO;
    vec3::add(&mut combined, normal, before);
    vec3::normalize(&mut combined);
    combined
}

/// F27 \[preferred\]. A steep wall while falling: a mover off the ground whose
/// motion goes down against a contact whose normal is nearly horizontal
/// (|y| < 0.01) is moved off the wall: the end is projected onto the triangle's
/// plane, a point the radius plus one away along the normal sweeps back, and the
/// end keeps the projection's horizontal position.
fn slide_off_wall<W: ResolveEnv>(
    world: &mut W,
    state: &MoverState<W>,
    pass: &mut MoverPass,
    motion: &Vec3,
    skip: SurfaceFlags,
) {
    if pass.on_ground == 0
        && pass.contact.is_some()
        && motion.y < 0.0
        && abs_f32(pass.normal.y) < WALL_NORMAL_Y
    {
        let Some(vertices) = contact_vertices(world, pass.contact) else {
            return;
        };
        pass.contact_vertices = vertices;
        let mut projected = Vec3::ZERO;
        let mut push = Vec3::ZERO;
        let mut away = Vec3::ZERO;
        project_onto_triangle_plane(&mut projected, &pass.contact_vertices, &pass.to);
        vec3::scale_into(&mut push, &pass.normal, state.radius + 1.0);
        vec3::add(&mut away, &projected, &push);
        pass.contact = raised_sweep_hit(
            world,
            &away,
            &mut projected,
            state.lift,
            state.radius,
            &mut pass.normal,
            SWEEP_STEPS,
            skip,
        );
        pass.to.x = projected.x;
        pass.to.z = projected.z;
    }
}

/// F28 \[preferred\]. The slope correction (normal y above 0.6) of a mover whose
/// radius is not its lift: if the vertical line through the end meets the
/// triangle's plane within 0.01 of the end's height, nothing is done; else the
/// end is pushed horizontally away from the triangle's nearest edge point by
/// twice the square of the pass's number (from 1), the pass restarts from the
/// pushed previous position, and the slide uses the push's direction as its
/// normal.
fn slope_correction<W: ResolveEnv>(
    world: &mut W,
    state: &MoverState<W>,
    pass: &mut MoverPass,
    index: usize,
    previous: &Vec3,
) {
    if SLOPE_NORMAL_Y < pass.normal.y && state.radius != state.lift {
        let Some(vertices) = contact_vertices(world, pass.contact) else {
            return;
        };
        pass.contact_vertices = vertices;
        let mut needs_push = true;
        let mut probe = pass.to;
        let up = Vec3::new(0.0, 1.0, 0.0);
        if ray_plane_intersection(&mut probe, &up, &pass.contact_vertices[0], &pass.normal)
            && abs_f32(pass.to.y - probe.y) < PLANE_TOLERANCE
        {
            needs_push = false;
        }
        if needs_push {
            let start = pass.from;
            let mut nearest = Vec3::ZERO;
            let mut direction = Vec3::ZERO;
            closest_point_on_triangle_edges(&mut nearest, &pass.contact_vertices, &pass.raised_to);
            vec3::subtract(&mut direction, &start, &nearest);
            direction.y = 0.0;
            vec3::normalize(&mut direction);
            if vec3::is_nonzero(&direction) {
                vec3::copy(&mut pass.normal, &direction);
                vec3::copy(&mut pass.from, previous);
                let number = (index + 1) as f32;
                vec3::set_length(&mut direction, number * number * 2.0);
                vec3::add_assign(&mut pass.to, &direction);
                vec3::add_assign(&mut pass.raised_to, &direction);
            }
        }
    }
}

/// F29 \[fixed\]. The state's hit hook set as the collision's hit hook (with the
/// state's `hook_argument`: Q-4b2-9), the state's refresh hook called with the
/// state, the tracker's position, skip flags and update, and the hit hook
/// cleared. `[D]`: the hook's argument is the second register of the
/// original's caller, which holds the state's address.
///
/// # Panics
///
/// If the state has no refresh hook or no ground tracker (the original calls
/// through NULL).
#[doc(alias = "func_800D4D5C")]
pub fn refresh_tracker<W: ResolveEnv>(world: &mut W, position: &Vec3, mover: MoverAt<'_, W>) {
    let mut cell = StateCell::open(world, mover);
    refresh_in(world, &mut cell, position);
    cell.publish(world);
}

/// F29 on the working copy.
fn refresh_in<W: ResolveEnv>(world: &mut W, cell: &mut StateCell<'_, W>, position: &Vec3) {
    set_marker_hit_hook(world, cell.state.on_hit, cell.state.hook_argument);
    cell.publish(world);
    let refresh = cell
        .state
        .refresh
        .expect("refresh_tracker: the mover state has no refresh hook");
    refresh(world, &mut cell.state);
    cell.publish(world);
    let tracker = tracker_of(&cell.state, "refresh_tracker");
    world.set_tracker_position(tracker, position);
    world.set_tracker_skip(tracker, cell.state.skip);
    world.update_tracker(tracker);
    clear_marker_hit_hook(world);
    cell.reload(world);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The oracle's stubs hand out one triangle per case, so the third pass's
    /// combined normal (a contact that is the first pass's but not the
    /// second's) is seen here only.
    #[test]
    fn the_combined_normal_is_the_normalised_sum() {
        let n = combined_normal(&Vec3::new(0.0, 3.0, 0.0), &Vec3::new(1.0, 0.0, 0.0));
        let length = 10.0f32.sqrt();
        assert_eq!(
            n,
            Vec3::new(1.0 * (1.0 / length), 3.0 * (1.0 / length), 0.0)
        );
        assert_eq!(
            combined_normal(&Vec3::new(1.0, 0.0, 0.0), &Vec3::new(-1.0, 0.0, 0.0)),
            Vec3::ZERO
        );
    }

    #[test]
    fn a_contact_that_returns_after_another_takes_the_combined_normal() {
        let hit = |index| {
            Some(TriangleHit {
                index,
                triangle: crate::world::spatial::CollisionTriangle::default(),
            })
        };
        let mut passes = [MoverPass::default(); PASSES];
        passes[0].contact = hit(1);
        passes[1].contact = hit(2);
        passes[1].normal = Vec3::new(1.0, 0.0, 0.0);
        passes[2].contact = hit(1);
        passes[2].normal = Vec3::new(0.0, 3.0, 0.0);
        assert!(!is_stuck_in_triangle(&passes));
        combine_returning_normal(&mut passes);
        assert_eq!(
            passes[2].normal,
            combined_normal(&Vec3::new(0.0, 3.0, 0.0), &Vec3::new(1.0, 0.0, 0.0))
        );
        // The same contact twice, or a new one: the normal stays.
        passes[2].normal = Vec3::new(0.0, 3.0, 0.0);
        passes[1].contact = hit(1);
        assert!(is_stuck_in_triangle(&passes));
        combine_returning_normal(&mut passes);
        assert_eq!(passes[2].normal, Vec3::new(0.0, 3.0, 0.0));
        passes[1].contact = hit(2);
        passes[2].contact = hit(3);
        assert!(!is_stuck_in_triangle(&passes));
        combine_returning_normal(&mut passes);
        assert_eq!(passes[2].normal, Vec3::new(0.0, 3.0, 0.0));
    }

    #[test]
    fn a_pass_starts_where_the_last_one_ended_or_at_the_input() {
        let mut passes = [MoverPass::default(); PASSES];
        let (previous, position) = (Vec3::new(1.0, 2.0, 3.0), Vec3::new(4.0, 5.0, 6.0));
        begin_pass(&mut passes, 0, &previous, &position);
        assert_eq!((passes[0].from, passes[0].to), (previous, position));
        passes[0].to = Vec3::new(9.0, 9.0, 9.0);
        begin_pass(&mut passes, 1, &Vec3::ZERO, &Vec3::ZERO);
        assert_eq!((passes[1].from, passes[1].to), (previous, passes[0].to));
    }

    #[test]
    fn the_state_is_a_value_and_the_contact_count_wraps() {
        let mut state = MoverState::<()> {
            contact_count: 255,
            ..MoverState::default()
        };
        let copy = state;
        state.contact_count = state.contact_count.wrapping_add(1);
        assert_eq!((copy.contact_count, state.contact_count), (255, 0));
        assert_eq!(MOVER_OFF_FLAG, GameFlag(0x664));
    }
}
