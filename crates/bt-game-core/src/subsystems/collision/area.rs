//! The area hits: the markers inside a sphere or a cone around a point, with
//! the caller's filter, the target point of an actor and the line of sight
//! to one (`core2/1EE27C0.c`, wave 4b's rest of `g2/collision_volumes.md`:
//! F16 to F24).
//!
//! | Original | Rust |
//! |---|---|
//! | `func_801098D0` | [`marker_within`] (F16) |
//! | `func_801099D0`, `func_80109BEC` | [`hit_markers_in_radius`] (F17) |
//! | `func_80109C20` | [`hit_markers_in_radius_unaimed`] (F18) |
//! | `func_80109C4C` | [`hit_markers_in_radius_as`] (F19) |
//! | `func_80109CC4` | [`area_hit_other_kinds`] (F20) |
//! | `func_8010A01C` | [`nearest_marker_in_cone`] (F22) |
//! | `func_8010A2FC` | [`nearest_target_point`] (F23) |
//! | `func_8010A6B0` | [`player_sees_actor`] (F24) |
//!
//! The area queries walk the cubes around a point
//! ([`GridWorld::cubes_around_and_outside`]) and, in each, the props that are
//! enabled and a marker's (the cube's range is read when the cube is
//! reached, the props one by one as the walk gets to them). The markers that
//! are collidable, belong to an actor and have a model are the candidates
//! (`area_candidate`, F21); an actor that is marked for deletion or ignores
//! the collision's source (the querier's mode, as a bit of the actor's
//! ignored hit sources) is skipped.
//!
//! Original globals: none of its own; the querier's mode is read through
//! [`querier`] (`func_800CB854`).
//!
//! Equivalence decisions:
//!
//! - **`func_80109BEC` is [`hit_markers_in_radius`]**: it passes its arguments
//!   on and drops the answer. `func_80109C20` ([`hit_markers_in_radius_unaimed`])
//!   passes no filter word and no attacker; it has no caller in the game
//!   (decomp `dd255b2`).
//! - **The filter** of an area hit is a hook of the world's type
//!   ([`AreaFilter`]): the actor and the caller's word; a non-zero answer lets
//!   the actor through.
//! - **The marker's bits.** The original reads the marker's words through
//!   local bit fields: `enabled` is the marker's collidable bit (bit 9 of the
//!   packed word at +0x28), the "id" at +0x14 is the marker's model asset (0
//!   and 0xFFFF are none), "belongs to an actor" is bit 0 of the flags at
//!   +0x18, the kind is the marker's kind (the packed word's top ten bits),
//!   the part a custom hit test is asked for is bits 4 to 1 of the halfword
//!   at +0x1A, and the part it struck is stored in bits 4 to 1 of the
//!   halfword at +0x18 (`struck_part`, written by [`marker_within`]).
//! - **The actor's bits.** The actor is skipped when bit 17 of its flag word
//!   at +0x64 is set ([`LifecycleFlags::pending_delete`](crate::actors::framework::flags::LifecycleFlags::pending_delete)) or the word's low
//!   half has the querier's bit ([`LifecycleFlags::ignored_hit_sources_among`](crate::actors::framework::flags::LifecycleFlags::ignored_hit_sources_among)).
//!   The cone query also needs bit 17 of the word at +0x94 (`targetable`, N6 of
//!   the plan), and [`area_hit_other_kinds`] sets bit 1 of the word at +0x70
//!   (`area_hit`, N5: [`TerritoryFlags`], not the word at +0x6C that the plan
//!   names: the decompilation's local name `unk_6F` is followed by eleven
//!   bytes of padding, so the bit field is the byte at +0x73, the low byte of
//!   the territory word \[D\]). Neither view is on main (the plan demands them of
//!   4a, Q-4b2-7): the bits are named here, privately, until 4a's views exist.
//! - **The target points** of an actor are the reply to message 0xA2
//!   ([`FrameworkWorld::target_points`]): one method for the send and the read
//!   of the reply register; the actor's model centre stands in for an actor
//!   that offers none.
//! - **K&R.** `func_8010A01C` calls `func_800BE444` without an argument; the
//!   callee's argument register still holds the cone's origin, so the cubes are
//!   the ones around it (\[D\]). `func_800F0C68`'s first parameter (the cone's
//!   origin) is not read, and the port's [`normalize_axis_and_cone_cosine`]
//!   does not take it.

use super::CollisionState;
use super::cube_props::{CollisionEnv, querier, segment_hit};
use crate::actors::framework::array::ActorIndex;
use crate::actors::framework::flags::TerritoryFlags;
use crate::actors::framework::handlers::ContactSlot;
use crate::actors::framework::markers::{Marker, MarkerId, handlers};
use crate::actors::framework::props::CubePropRef;
use crate::actors::framework::world::{
    ActorWorld, FrameworkWorld, GridWorld, HandlerWorld, PlayerWorld,
};
use crate::actors::player::PlayerSlot;
use crate::subsystems::combat::CombatWorld;
use crate::world::spatial::SurfaceFlags;
use bt_core::math::geometry::{is_in_cone, normalize_axis_and_cone_cosine};
use bt_core::math::vec3::{Vec3, distance_squared, length_squared, subtract, subtract_assign};

/// T8 \[preferred\]. The filter of an area hit: the actor and the caller's word;
/// non-zero lets the actor through.
pub type AreaFilter<W> = fn(&mut W, ActorIndex, i32) -> i32;

/// N7 \[preferred\]. The surfaces a line of sight passes through (the literal
/// of `func_8010A6B0`; its bits: water, and three that group 1 names).
impl SurfaceFlags {
    /// The flags the player's line of sight to an actor skips.
    pub const SIGHT_SKIP: Self = Self(0x4A_0021);
}

/// Bit 1 of the actor's word at +0x70 (N5 `area_hit`, [`TerritoryFlags`]): set
/// by [`area_hit_other_kinds`] for each actor it hits.
const AREA_HIT: u32 = 1 << 1;
/// Bit 17 of the actor's word at +0x94 (N6 `targetable`): the actor may be a
/// target of the cone query.
const TARGETABLE: u32 = 1 << 17;
/// The model id that stands for none, besides 0.
const NO_MODEL: u16 = 0xFFFF;
/// The distance the nearest searches start from (squared).
const START_DISTANCE_SQUARED: f32 = 1e8;

/// The mask of ignored hit sources the querier's mode selects: the bit for
/// the mode minus one (the shift modulo 32), nothing for mode 0.
fn ignored_source<W: CollisionState>(world: &W) -> u32 {
    let mode = i32::from(querier(world).mode);
    if mode == 0 {
        0
    } else {
        1u32.wrapping_shl(mode.wrapping_sub(1) as u32)
    }
}

/// Whether a marker may be hit by an area query: collidable, belonging to an
/// actor, with a model (0 and 0xFFFF are none).
fn is_hittable(marker: &Marker) -> bool {
    marker.packed.collidable()
        && marker.has_actor()
        && marker.model != 0
        && marker.model != NO_MODEL
}

/// F21 \[preferred\]. The prop's marker and the marker's actor if F17 and F20
/// may test them: the prop is enabled and a marker's, the marker is not the
/// attacker, is hittable and (with `other_kind_than`) of another kind, and the
/// actor is neither marked for deletion nor ignoring the querier's source.
///
/// # Panics
///
/// If a marker's prop names no marker, and as the actor array's lookup.
fn area_candidate<W: ActorWorld>(
    world: &W,
    prop: CubePropRef,
    attacker: Option<MarkerId>,
    source: u32,
    other_kind_than: Option<u32>,
) -> Option<(MarkerId, ActorIndex)> {
    let prop = world.framework().props.prop(prop);
    if !prop.flags.enabled() || !prop.flags.is_marker() {
        return None;
    }
    let marker = prop
        .marker()
        .expect("a marker's prop in a cube holds its marker");
    let data = world.markers().get(marker);
    if Some(marker) == attacker || !is_hittable(data) {
        return None;
    }
    if other_kind_than == Some(data.packed.kind()) {
        return None;
    }
    let actor = world.actors().of_marker(world.markers(), marker);
    let flags = world.actors().get(actor).lifecycle;
    if flags.pending_delete() || flags.ignored_hit_sources_among(source) != 0 {
        return None;
    }
    Some((marker, actor))
}

/// F16 \[fixed\]. Whether the marker lies within `radius` of the point: its custom
/// hit test (asked with the marker's part; a non-zero answer is stored as
/// the part struck, and counts as a hit) if its table of custom hits has one,
/// else its bounds (the centre's distance below the sum of the radii).
///
/// # Panics
///
/// As the markers' lookups.
#[doc(alias = "func_801098D0")]
pub fn marker_within<W>(world: &mut W, point: &Vec3, radius: f32, marker: MarkerId) -> bool
where
    W: ActorWorld + HandlerWorld + FrameworkWorld,
{
    let data = world.markers().get(marker);
    let (table, part) = (data.custom_hits, u32::from((data.actor_slot >> 1) & 0xF));
    if let Some(table) = table
        && let Some(hit_test) = world.custom_hits(table).hit_test
    {
        let mut hit_point = Vec3::ZERO;
        let answer = hit_test(world, marker, point, radius, &mut hit_point, part);
        if answer == 0 {
            return false;
        }
        let flags = &mut world.markers_mut().get_mut(marker).flags;
        *flags = (*flags & !0x1E) | ((answer as u16 & 0xF) << 1);
        return true;
    }
    let (bounds_radius, mut centre) = world.marker_bounds(marker);
    let reach = bounds_radius + radius;
    subtract_assign(&mut centre, point);
    length_squared(&centre) < reach * reach
}

/// F17 \[fixed\]. Every marker within the radius of the point that the filter
/// and its handlers accept gets the contact `kind`, unless the hit table
/// matches the pair of attacker and marker (then the table delivers the hit);
/// whether any marker was found. Also `func_80109BEC`, which passes its
/// arguments on.
///
/// The attacker (`None` for the original's NULL) is skipped itself.
///
/// # Panics
///
/// As the lookups of `area_candidate` and [`marker_within`], and if a marker
/// in use has no getter of its handlers.
#[doc(alias = "func_801099D0")]
#[doc(alias = "func_80109BEC")]
pub fn hit_markers_in_radius<W>(
    world: &mut W,
    point: &Vec3,
    radius: f32,
    kind: ContactSlot,
    filter: Option<AreaFilter<W>>,
    filter_word: i32,
    attacker: Option<MarkerId>,
) -> bool
where
    W: ActorWorld + HandlerWorld + GridWorld + CollisionState + FrameworkWorld + CombatWorld,
{
    let cubes = world.cubes_around_and_outside(point);
    let source = ignored_source(world);
    let mut hit_any = false;
    for cube in cubes {
        let range = world.prop_range(cube);
        for prop in world.framework().props.in_range(range) {
            let Some((marker, actor)) = area_candidate(world, prop, attacker, source, None) else {
                continue;
            };
            if let Some(filter) = filter
                && filter(world, actor, filter_word) == 0
            {
                continue;
            }
            if !marker_within(world, point, radius, marker) {
                continue;
            }
            if let Some(accepts_hit) = handlers(world, marker).accepts_hit
                && accepts_hit(world, marker, attacker) == 0
            {
                continue;
            }
            hit_any = true;
            if !world.resolve_hit(attacker, marker) {
                world.dispatch_contact(marker, attacker, kind);
            }
        }
    }
    hit_any
}

/// F18 \[fixed\]. [`hit_markers_in_radius`] without a filter word and without an
/// attacker; the answer is dropped. No caller in the game (decomp `dd255b2`).
#[doc(alias = "func_80109C20")]
pub fn hit_markers_in_radius_unaimed<W>(
    world: &mut W,
    point: &Vec3,
    radius: f32,
    kind: ContactSlot,
    filter: Option<AreaFilter<W>>,
) where
    W: ActorWorld + HandlerWorld + GridWorld + CollisionState + FrameworkWorld + CombatWorld,
{
    hit_markers_in_radius(world, point, radius, kind, filter, 0, None);
}

/// F19 \[fixed\]. [`hit_markers_in_radius`] with the attacker marker's kind
/// replaced for the query (the handlers of the markers hit read it, O8): the
/// kind is stored (its low ten bits), the query made and the old kind
/// restored; the answer is dropped.
///
/// # Panics
///
/// As [`hit_markers_in_radius`].
#[doc(alias = "func_80109C4C")]
#[allow(clippy::too_many_arguments)]
pub fn hit_markers_in_radius_as<W>(
    world: &mut W,
    point: &Vec3,
    radius: f32,
    kind: ContactSlot,
    filter: Option<AreaFilter<W>>,
    filter_word: i32,
    attacker: MarkerId,
    as_kind: u16,
) where
    W: ActorWorld + HandlerWorld + GridWorld + CollisionState + FrameworkWorld + CombatWorld,
{
    let old_kind = world.markers().get(attacker).packed.kind();
    world
        .markers_mut()
        .get_mut(attacker)
        .packed
        .set_kind(u32::from(as_kind));
    hit_markers_in_radius(
        world,
        point,
        radius,
        kind,
        filter,
        filter_word,
        Some(attacker),
    );
    world
        .markers_mut()
        .get_mut(attacker)
        .packed
        .set_kind(old_kind);
}

/// F20 \[fixed\]. [`hit_markers_in_radius`] without a filter, for the markers
/// of another kind than the attacker's; each actor hit gets its `area_hit`
/// bit set; the contact is [`ContactSlot::STRIKE`]. Whether any marker was
/// found.
///
/// # Panics
///
/// As [`hit_markers_in_radius`].
#[doc(alias = "func_80109CC4")]
pub fn area_hit_other_kinds<W>(world: &mut W, point: &Vec3, radius: f32, attacker: MarkerId) -> bool
where
    W: ActorWorld + HandlerWorld + GridWorld + CollisionState + FrameworkWorld + CombatWorld,
{
    let attacker_kind = world.markers().get(attacker).packed.kind();
    let cubes = world.cubes_around_and_outside(point);
    let source = ignored_source(world);
    let mut hit_any = false;
    for cube in cubes {
        let range = world.prop_range(cube);
        for prop in world.framework().props.in_range(range) {
            let Some((marker, actor)) =
                area_candidate(world, prop, Some(attacker), source, Some(attacker_kind))
            else {
                continue;
            };
            if !marker_within(world, point, radius, marker) {
                continue;
            }
            if let Some(accepts_hit) = handlers(world, marker).accepts_hit
                && accepts_hit(world, marker, Some(attacker)) == 0
            {
                continue;
            }
            hit_any = true;
            let territory: &mut TerritoryFlags = &mut world.actors_mut().get_mut(actor).territory;
            territory.0 |= AREA_HIT;
            if !world.resolve_hit(Some(attacker), marker) {
                world.dispatch_contact(marker, Some(attacker), ContactSlot::STRIKE);
            }
        }
    }
    hit_any
}

/// F22 \[fixed\]. The marker of `kind` (−1: any) with a target point nearest the
/// origin whose offset lies inside the cone (its axis `direction`, its length
/// and its radius at the end); the first of equal distances wins. The markers
/// are those of the cubes around the origin that are collidable, belong to an
/// actor with a model and are targetable, and whose actor neither is marked
/// for deletion nor ignores the querier's source. An actor with no target
/// points offers its model centre.
///
/// # Panics
///
/// As `area_candidate` and the framework's lookups.
#[doc(alias = "func_8010A01C")]
pub fn nearest_marker_in_cone<W>(
    world: &mut W,
    origin: &Vec3,
    direction: &Vec3,
    length: f32,
    radius: f32,
    kind: i32,
) -> Option<MarkerId>
where
    W: ActorWorld + GridWorld + CollisionState + FrameworkWorld,
{
    let cubes = world.cubes_around_and_outside(origin);
    let source = ignored_source(world);
    let mut axis = *direction;
    let cosine = normalize_axis_and_cone_cosine(&mut axis, length, radius);
    let mut best_distance_squared = START_DISTANCE_SQUARED;
    let mut best = None;
    for cube in cubes {
        let range = world.prop_range(cube);
        for prop in world.framework().props.in_range(range) {
            let prop = world.framework().props.prop(prop);
            if !prop.flags.enabled() || !prop.flags.is_marker() {
                continue;
            }
            let marker = prop
                .marker()
                .expect("a marker's prop in a cube holds its marker");
            let data = world.markers().get(marker);
            if !(kind.wrapping_add(1) == 0 || kind == data.packed.kind() as i32)
                || !is_hittable(data)
            {
                continue;
            }
            let actor = world.actors().of_marker(world.markers(), marker);
            let this = world.actors().get(actor);
            if this.components.0 & TARGETABLE == 0
                || this.lifecycle.pending_delete()
                || this.lifecycle.ignored_hit_sources_among(source) != 0
            {
                continue;
            }
            let mut points = world.target_points(actor);
            if points.is_empty() {
                points.push(world.model_centre(actor));
            }
            for point in points {
                let mut offset = Vec3::ZERO;
                subtract(&mut offset, &point, origin);
                let distance_squared = length_squared(&offset);
                if distance_squared < best_distance_squared
                    && is_in_cone(&offset, &axis, length, cosine)
                {
                    best_distance_squared = distance_squared;
                    best = Some(marker);
                }
            }
        }
    }
    best
}

/// F23 \[fixed, O6\]. The target point of the actor nearest `reference`, or
/// the centre of its marker's bounds when it offers none; `None` when no
/// point is nearer than the limit (the squared distance 1e8).
///
/// # Panics
///
/// If the actor has no marker.
#[doc(alias = "func_8010A2FC")]
pub fn nearest_target_point<W>(world: &mut W, actor: ActorIndex, reference: &Vec3) -> Option<Vec3>
where
    W: ActorWorld + FrameworkWorld,
{
    let points = world.target_points(actor);
    if points.is_empty() {
        let marker = world
            .actors()
            .get(actor)
            .marker
            .expect("the actor has a marker");
        return Some(world.marker_bounds(marker).1);
    }
    let mut best_distance_squared = START_DISTANCE_SQUARED;
    let mut nearest = None;
    for point in points {
        let squared = distance_squared(&point, reference);
        if squared < best_distance_squared {
            nearest = Some(point);
            best_distance_squared = squared;
        }
    }
    nearest
}

/// F24 \[fixed\]. Whether the player sees the actor's centre: the player's state
/// lacks the trait 0x200000 and the segment from the player's first hit sphere
/// to the actor's model centre meets no surface but those that
/// [`SurfaceFlags::SIGHT_SKIP`] names.
#[doc(alias = "func_8010A6B0")]
pub fn player_sees_actor<W>(world: &mut W, actor: ActorIndex, player: PlayerSlot) -> bool
where
    W: CollisionEnv + PlayerWorld + FrameworkWorld,
{
    if !world.state_lacks_trait_200000(player) {
        return false;
    }
    let (player_position, _) = world.first_hit_sphere(player);
    let mut actor_position = world.model_centre(actor);
    let mut hit_normal = Vec3::ZERO;
    segment_hit(
        world,
        &player_position,
        &mut actor_position,
        &mut hit_normal,
        SurfaceFlags::SIGHT_SKIP,
    )
    .is_none()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_sight_skip_is_the_literal_of_the_original() {
        assert_eq!(SurfaceFlags::SIGHT_SKIP.0, 0x4A_0021);
    }

    #[test]
    fn the_private_bits_sit_where_the_plan_puts_them() {
        assert_eq!(AREA_HIT, 2);
        assert_eq!(TARGETABLE, 0x2_0000);
    }
}
