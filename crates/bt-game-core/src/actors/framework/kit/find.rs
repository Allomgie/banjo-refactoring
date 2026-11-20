//! `su/baddie/find.c` (searches over the actors by id, number, instance and
//! placement): wave 4a, group 3 (`search_links.md`, rows C1 to C12).
//!
//! The kit's searches over the actor array: the nearest actor of an id to a
//! point or to another actor, the first and the next actor of an id, the
//! actors of an id (within a radius, or of a list of ids), the actor of a
//! marker number, the number of actors of an id, the actor of an instance
//! number or of a placement number, the actors in the cubes around a point,
//! and the two that make an actor's `target` (`Actor::partner`, +0x3C) the
//! marker of what they find.
//!
//! Every loop over the actors runs from the last actor to the first and skips
//! the actors marked for deletion (lifecycle bit 17): [`live_actors`], which
//! every search but the two with the caller's cursor ([`first_of_id`],
//! [`next_of_id`]) filters.
//!
//! **Which original is which.** `subaddiefind_entrypoint_N` is the plan's
//! `fN`: 0 [`nearest_to_point`], 1 [`nearest_to_actor`], 2 [`first_of_id`],
//! 3 [`next_of_id`], 4 [`actors_of_id`], 5 [`actors_of_id_within`], 6
//! [`actors_of_ids`], 7 [`target_nearest`], 8 [`actor_by_marker_number`], 9
//! [`count_of_id`], 10 [`target_instance`], 11 [`actor_by_instance`], 12
//! [`actor_by_placement`], 13 [`actors_near`].
//!
//! **Original global to field.** `D_80136D10`, the static list of 30 words
//! `subaddiefind_entrypoint_13` fills and returns through `func_8010413C`
//! (its one user), is the `Vec` [`actors_near`] returns.
//!
//! **Equivalence decisions.**
//!
//! - The original returns lists through the caller's array and counts them;
//!   the port returns a `Vec` (O6). The list's terminator (-1 in the input of
//!   [`actors_of_ids`], NULL in the output of [`actors_near`]) is the
//!   adapter's.
//! - **Limits.** The collecting searches stop when the count **equals** the
//!   limit, so a limit of 0 never stops ([`actors_of_id`] pushes first and
//!   then compares, it does not `take`). A negative limit of the original is
//!   not representable (`usize`): every caller passes a constant (the
//!   kinds' 20 and 40), \[A\] never a negative one.
//! - **Ids.** A negative `id` of the nearest searches means "any actor"
//!   ([`Option::None`], one test as the original); the other searches
//!   compare the raw argument with the actor's twelve-bit id, so an
//!   argument that is no actor id matches nothing.
//! - **Excluded state.** The nearest searches skip the actors whose kind
//!   state (territory bits 15 to 10) equals the argument; the kinds pass -1
//!   for none, which the port reads as `None` (every negative value matches
//!   no state).
//! - **Glitch candidate** (DEVIATIONS §1, latent): [`actor_by_marker_number`]
//!   reads the marker of every actor it visits; the original reads through
//!   the NULL pointer of an actor without one, the port panics with
//!   "kit::find::actor_by_marker_number: an actor has no marker". \[A\] Every
//!   actor of the array has one.
//! - **Glitch candidate** (DEVIATIONS §1, latent): [`actors_near`] fills the
//!   static list of 30 words and ends it with NULL, so 30 or more actors
//!   write past the block (R-4.11). The port panics with "kit::find::
//!   actors_near: the list of 30 or more actors does not fit the original's
//!   static list". \[A\] The cubes around a point hold fewer.
//! - \[A\] A prop of a cube that is a marker's has a marker (the original reads
//!   through the NULL pointer otherwise; the port panics in
//!   `CubeProp::marker`).
//! - \[D\] `subaddiefind_entrypoint_7` returns the distance as an integer
//!   only through the C's `?:` of two floats; the result is the distance
//!   truncated (a distance of 2^31 or more stops, as the conversion does), or
//!   -1 for no target.

use crate::actors::framework::array::{Actor, ActorCursor, ActorIndex};
use crate::actors::framework::kind::ActorId;
use crate::actors::framework::manager::KEEPS_LINKED_ACTOR;
use crate::actors::framework::markers::MarkerId;
use crate::actors::framework::props::CubePropRef;
use crate::actors::framework::world::{
    ActorWorld, CubeRef, Framework, PendingFramework, SpatialWorld,
};
use bt_core::math::float::truncate_to_i32;
use bt_core::math::vec3::{Vec3, distance, distance_squared};

/// The two actor ids the nearest searches never find: the kind that keeps its
/// linked actor ([`KEEPS_LINKED_ACTOR`]) and a second one whose kind wave 5
/// names (Q-g3-24).
pub const NEVER_NEAREST: [ActorId; 2] = [ActorId(0x215), KEEPS_LINKED_ACTOR];

/// How many actors of an id [`actor_by_instance`] looks at.
pub const INSTANCE_SEARCH_LIMIT: usize = 20;

/// The room of the original's static list for [`actors_near`] (30 words:
/// the actors and the terminator; R-4.11).
pub const NEARBY_ROOM: usize = 29;

/// The distance of a nearest-actor search that found nothing, for
/// [`nearest_to_actor`] (the start value of the original's search).
const NO_ACTOR_DISTANCE: f32 = 1e10;

/// A nearest-actor search's answer.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Nearest {
    /// The nearest actor, `None` if the search found none.
    pub actor: Option<ActorIndex>,
    /// The distance to it. Without an actor it is the search's start value
    /// (0 for [`nearest_to_point`], 1e10 for [`nearest_to_actor`]); the
    /// original writes it into the caller's output all the same.
    pub distance: f32,
}

/// Every actor from the last to the first, live or not.
#[doc(alias = "func_801067C4")]
#[doc(alias = "func_8010682C")]
fn all_actors(framework: &Framework) -> impl Iterator<Item = ActorIndex> + '_ {
    let mut cursor = ActorCursor::default();
    let mut started = false;
    std::iter::from_fn(move || {
        if started {
            framework.actors.previous(&mut cursor)
        } else {
            started = true;
            framework.actors.last(&mut cursor)
        }
    })
}

/// The live actors (not marked for deletion), from the last to the first.
pub fn live_actors(framework: &Framework) -> impl Iterator<Item = ActorIndex> + '_ {
    all_actors(framework).filter(|&index| !framework.actors.get(index).lifecycle.pending_delete())
}

/// Whether the actor has the id the search is for.
fn has_id(actor: &Actor, id: i32) -> bool {
    i32::from(actor.ids.actor_id().0) == id
}

/// The test of the two nearest searches: the id (any for `None`), the
/// excluded kind state and the two ids that are never found. (Not the
/// actor's liveness: [`live_actors`] has taken care of it.)
fn is_candidate(actor: &Actor, id: Option<ActorId>, excluded_state: Option<u32>) -> bool {
    let actor_id = actor.ids.actor_id();
    id.is_none_or(|id| id == actor_id)
        && excluded_state != Some(actor.territory.kind_state())
        && !NEVER_NEAREST.contains(&actor_id)
}

/// The nearest live actor of an id to a point (`None`: any id), by the
/// squared distance, skipping the actors whose kind state is
/// `excluded_state`. The first candidate wins, a later one only when it is
/// strictly nearer. The distance is the root of the best squared distance;
/// without an actor it is the root of 0.
#[doc(alias = "subaddiefind_entrypoint_0")]
pub fn nearest_to_point(
    framework: &Framework,
    point: &Vec3,
    id: Option<ActorId>,
    excluded_state: Option<u32>,
) -> Nearest {
    let mut best: Option<(ActorIndex, f32)> = None;
    for index in live_actors(framework) {
        let actor = framework.actors.get(index);
        if !is_candidate(actor, id, excluded_state) {
            continue;
        }
        let squared = distance_squared(point, &actor.position);
        if best.is_none_or(|(_, best_squared)| squared < best_squared) {
            best = Some((index, squared));
        }
    }
    Nearest {
        actor: best.map(|(index, _)| index),
        distance: best.map_or(0.0, |(_, squared)| squared).sqrt(),
    }
}

/// The nearest live actor of an id to another actor, by the distance (not
/// squared), skipping the actors that share the asker's marker and, as
/// [`nearest_to_point`], the excluded kind state. The search starts at a
/// distance of 1e10: an actor at or beyond it is not found, and the answer
/// is then that distance.
#[doc(alias = "subaddiefind_entrypoint_1")]
pub fn nearest_to_actor(
    framework: &Framework,
    from: ActorIndex,
    id: Option<ActorId>,
    excluded_state: Option<u32>,
) -> Nearest {
    let asker = framework.actors.get(from);
    let mut best = Nearest {
        actor: None,
        distance: NO_ACTOR_DISTANCE,
    };
    for index in live_actors(framework) {
        let actor = framework.actors.get(index);
        if !is_candidate(actor, id, excluded_state) || actor.marker == asker.marker {
            continue;
        }
        let measured = distance(&asker.position, &actor.position);
        if measured < best.distance {
            best = Nearest {
                actor: Some(index),
                distance: measured,
            };
        }
    }
    best
}

/// The first live actor of an id (the last in the array), with the cursor
/// that [`next_of_id`] goes on from. The id is compared as it is: no "any".
#[doc(alias = "subaddiefind_entrypoint_2")]
pub fn first_of_id(framework: &Framework, id: i32) -> Option<(ActorIndex, ActorCursor)> {
    let mut cursor = ActorCursor::default();
    let mut next = framework.actors.last(&mut cursor);
    while let Some(index) = next {
        let actor = framework.actors.get(index);
        if has_id(actor, id) && !actor.lifecycle.pending_delete() {
            return Some((index, cursor));
        }
        next = framework.actors.previous(&mut cursor);
    }
    None
}

/// The next live actor of an id after the caller's cursor, which moves on
/// with each actor looked at (the cursor is the caller's loop position,
/// O6).
#[doc(alias = "subaddiefind_entrypoint_3")]
pub fn next_of_id(framework: &Framework, id: i32, cursor: &mut ActorCursor) -> Option<ActorIndex> {
    while let Some(index) = framework.actors.previous(cursor) {
        let actor = framework.actors.get(index);
        if has_id(actor, id) && !actor.lifecycle.pending_delete() {
            return Some(index);
        }
    }
    None
}

/// The live actors of an id, up to `limit`: the search stops when the count
/// equals the limit, so a limit of 0 collects them all.
#[doc(alias = "subaddiefind_entrypoint_4")]
pub fn actors_of_id(framework: &Framework, id: i32, limit: usize) -> Vec<ActorIndex> {
    let mut found = Vec::new();
    for index in live_actors(framework) {
        if has_id(framework.actors.get(index), id) {
            found.push(index);
            if found.len() == limit {
                break;
            }
        }
    }
    found
}

/// As [`actors_of_id`], only the actors within `radius` of `centre` by
/// `measure`, which is asked (centre first) for each live actor of the id and
/// is compared with the radius **squared**: it must give a squared distance.
#[doc(alias = "subaddiefind_entrypoint_5")]
pub fn actors_of_id_within(
    framework: &Framework,
    id: i32,
    limit: usize,
    centre: &Vec3,
    radius: f32,
    measure: impl Fn(&Vec3, &Vec3) -> f32,
) -> Vec<ActorIndex> {
    let squared = radius * radius;
    let mut found = Vec::new();
    for index in live_actors(framework) {
        let actor = framework.actors.get(index);
        if has_id(actor, id) && measure(centre, &actor.position) < squared {
            found.push(index);
            if found.len() == limit {
                break;
            }
        }
    }
    found
}

/// The live actors whose id is in the list, up to `limit`. An actor is added
/// once for every matching entry of the list, so an id listed twice adds it
/// twice. The list is the original's without its -1 terminator.
#[doc(alias = "subaddiefind_entrypoint_6")]
pub fn actors_of_ids(framework: &Framework, ids: &[i16], limit: usize) -> Vec<ActorIndex> {
    let mut found = Vec::new();
    for index in live_actors(framework) {
        let actor = framework.actors.get(index);
        for &id in ids {
            if has_id(actor, i32::from(id)) {
                found.push(index);
                if found.len() == limit {
                    return found;
                }
            }
        }
    }
    found
}

/// Makes the actor's target the marker of the nearest actor of an id (`None`:
/// any) within `max_distance`, or no target; returns the distance truncated
/// to an integer, or -1 without a target. The limit is an integer compared
/// as a float, strictly.
///
/// # Panics
///
/// For a distance that does not convert to an integer (2^31 or more: the
/// console stops), after the target is stored.
#[doc(alias = "subaddiefind_entrypoint_7")]
pub fn target_nearest(
    framework: &mut Framework,
    actor: ActorIndex,
    id: Option<ActorId>,
    max_distance: i32,
) -> i32 {
    let position = framework.actors.get(actor).position;
    let nearest = nearest_to_point(framework, &position, id, None);
    let found = nearest
        .actor
        .filter(|_| nearest.distance < max_distance as f32);
    let target = found.and_then(|found| framework.actors.get(found).marker);
    framework.actors.get_mut(actor).partner = target;
    if target.is_some() {
        truncate_to_i32(nearest.distance)
    } else {
        -1
    }
}

/// The live actor whose marker has this running number.
///
/// # Panics
///
/// If an actor has no marker (a glitch candidate, see the module's
/// documentation).
#[doc(alias = "subaddiefind_entrypoint_8")]
pub fn actor_by_marker_number(framework: &Framework, number: i32) -> Option<ActorIndex> {
    all_actors(framework).find(|&index| {
        let marker = framework
            .actors
            .get(index)
            .marker
            .expect("kit::find::actor_by_marker_number: an actor has no marker");
        i32::from(framework.markers.get(marker).stamp.number()) == number
            && !framework.actors.get(index).lifecycle.pending_delete()
    })
}

/// The number of live actors of an id.
#[doc(alias = "subaddiefind_entrypoint_9")]
pub fn count_of_id(framework: &Framework, id: i32) -> i32 {
    live_actors(framework)
        .filter(|&index| has_id(framework.actors.get(index), id))
        .count() as i32
}

/// Makes the actor's target the marker of the actor of an id with an
/// instance number ([`actor_by_instance`]), or none; whether it has one now.
#[doc(alias = "subaddiefind_entrypoint_10")]
pub fn target_instance(
    framework: &mut Framework,
    actor: ActorIndex,
    id: i32,
    instance: i32,
) -> bool {
    let target = actor_by_instance(framework, id, instance)
        .and_then(|found| framework.actors.get(found).marker);
    framework.actors.get_mut(actor).partner = target;
    target.is_some()
}

/// The live actor of an id with an instance number, among the first
/// [`INSTANCE_SEARCH_LIMIT`] of the id (an instance behind the 20th actor of
/// its id is not found).
#[doc(alias = "subaddiefind_entrypoint_11")]
pub fn actor_by_instance(framework: &Framework, id: i32, instance: i32) -> Option<ActorIndex> {
    actors_of_id(framework, id, INSTANCE_SEARCH_LIMIT)
        .into_iter()
        .find(|&index| {
            i32::try_from(framework.actors.get(index).behaviour.instance_number())
                .is_ok_and(|number| number == instance)
        })
}

/// The live actor with a placement number (ids 31 to 21 of its id word).
#[doc(alias = "subaddiefind_entrypoint_12")]
pub fn actor_by_placement(framework: &Framework, placement: i32) -> Option<ActorIndex> {
    live_actors(framework).find(|&index| {
        u32::try_from(placement)
            .is_ok_and(|placement| framework.actors.get(index).ids.placement() == placement)
    })
}

/// The markers of a cube's props that are a marker's (prop flag bit 0) and
/// whose marker belongs to an actor, in the prop array's order. The prop
/// range is asked once, before the props are read.
///
/// # Panics
///
/// If the cube prop array does not exist, or a marker's prop has no marker.
pub(crate) fn markers_in_cube<W>(world: &mut W, cube: CubeRef) -> Vec<MarkerId>
where
    W: ActorWorld + SpatialWorld + PendingFramework,
{
    let range = world.prop_range(cube);
    let props: Vec<CubePropRef> = world.framework().props.in_range(range).collect();
    props
        .into_iter()
        .filter_map(|prop| {
            let prop = world.cube_prop(prop);
            if !prop.flags.is_marker() {
                return None;
            }
            let marker = prop.marker().expect("a marker's prop has a marker");
            world.markers().get(marker).has_actor().then_some(marker)
        })
        .collect()
}

/// The live actors of the markers in the cubes around a point, cube by cube.
///
/// # Panics
///
/// For 30 or more actors (a glitch candidate, see the module's
/// documentation), and as `markers_in_cube`.
#[doc(alias = "subaddiefind_entrypoint_13")]
pub fn actors_near<W>(world: &mut W, point: &Vec3) -> Vec<ActorIndex>
where
    W: ActorWorld + SpatialWorld + PendingFramework,
{
    let mut list = Vec::new();
    for cube in world.cubes_around(point) {
        for marker in markers_in_cube(world, cube) {
            let actor = world.actors().of_marker(world.markers(), marker);
            if !world.actors().get(actor).lifecycle.pending_delete() {
                list.push(actor);
            }
        }
    }
    assert!(
        list.len() <= NEARBY_ROOM,
        "kit::find::actors_near: the list of 30 or more actors does not fit the original's static list"
    );
    list
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::actors::framework::array::Actors;

    /// An actor with an id, a kind state and a position.
    fn actor(id: u16, state: u32, x: f32) -> Actor {
        let mut actor = Actor::default();
        actor.ids.set_actor_id(ActorId(id));
        actor.territory.set_kind_state(state);
        actor.position = Vec3::new(x, 0.0, 0.0);
        actor
    }

    fn framework(actors: Vec<Actor>) -> Framework {
        let mut framework = Framework::default();
        for slot in 0..actors.len() {
            framework
                .markers
                .get_mut(MarkerId(slot as u8))
                .stamp
                .set_number(10 + slot as i32);
        }
        let mut actors = actors;
        for (slot, actor) in actors.iter_mut().enumerate() {
            actor.marker = Some(MarkerId(slot as u8));
        }
        framework.actors = Actors::from_actors(actors);
        framework
    }

    #[test]
    fn the_nearest_actor_wins_and_an_earlier_one_keeps_a_tie() {
        // The walk is from the last actor: index 2 is first.
        let f = framework(vec![actor(7, 0, 5.0), actor(7, 0, 9.0), actor(7, 0, 5.0)]);
        let nearest = nearest_to_point(&f, &Vec3::default(), Some(ActorId(7)), None);
        assert_eq!(nearest.actor, Some(ActorIndex(2)));
        assert_eq!(nearest.distance, 5.0);
        let none = nearest_to_point(&f, &Vec3::default(), Some(ActorId(8)), None);
        assert_eq!((none.actor, none.distance), (None, 0.0));
    }

    #[test]
    fn any_id_the_excluded_state_the_dead_and_the_never_ids_are_skipped() {
        let mut f = framework(vec![
            actor(0x215, 0, 1.0),
            actor(0x243, 0, 1.0),
            actor(3, 5, 2.0),
            actor(4, 6, 3.0),
            actor(5, 0, 4.0),
        ]);
        let found =
            |f: &Framework, excluded| nearest_to_point(f, &Vec3::default(), None, excluded).actor;
        assert_eq!(found(&f, None), Some(ActorIndex(2)));
        assert_eq!(found(&f, Some(5)), Some(ActorIndex(3)));
        f.actors
            .get_mut(ActorIndex(2))
            .lifecycle
            .set_pending_delete(true);
        assert_eq!(found(&f, None), Some(ActorIndex(3)));
    }

    #[test]
    fn the_nearest_to_an_actor_skips_the_asker_s_marker_and_starts_at_1e10() {
        let mut f = framework(vec![actor(7, 0, 0.0), actor(7, 0, 3.0), actor(7, 0, -2.0)]);
        let near = nearest_to_actor(&f, ActorIndex(0), Some(ActorId(7)), None);
        assert_eq!((near.actor, near.distance), (Some(ActorIndex(2)), 2.0));
        // Sharing the asker's marker: skipped.
        f.actors.get_mut(ActorIndex(2)).marker = f.actors.get(ActorIndex(0)).marker;
        let near = nearest_to_actor(&f, ActorIndex(0), Some(ActorId(7)), None);
        assert_eq!((near.actor, near.distance), (Some(ActorIndex(1)), 3.0));
        let far = framework(vec![actor(7, 0, 0.0), actor(7, 0, 1e10)]);
        let far = nearest_to_actor(&far, ActorIndex(0), None, None);
        assert_eq!((far.actor, far.distance), (None, 1e10));
    }

    #[test]
    fn the_first_and_the_next_actor_of_an_id_walk_the_array_backwards() {
        let f = framework(vec![actor(7, 0, 0.0), actor(8, 0, 0.0), actor(7, 0, 0.0)]);
        let (first, mut cursor) = first_of_id(&f, 7).unwrap();
        assert_eq!((first, cursor), (ActorIndex(2), ActorCursor(2)));
        assert_eq!(next_of_id(&f, 7, &mut cursor), Some(ActorIndex(0)));
        assert_eq!(next_of_id(&f, 7, &mut cursor), None);
        assert!(first_of_id(&f, 9).is_none());
    }

    #[test]
    fn a_limit_stops_at_the_count_and_a_limit_of_zero_never_stops() {
        let f = framework(vec![actor(7, 0, 0.0); 4]);
        assert_eq!(actors_of_id(&f, 7, 1), [ActorIndex(3)]);
        assert_eq!(actors_of_id(&f, 7, 4).len(), 4);
        assert_eq!(actors_of_id(&f, 7, 0).len(), 4);
        assert_eq!(actors_of_id(&f, 7, 9).len(), 4);
        assert_eq!(count_of_id(&f, 7), 4);
    }

    #[test]
    fn an_id_listed_twice_adds_the_actor_twice() {
        let f = framework(vec![actor(7, 0, 0.0), actor(8, 0, 0.0)]);
        assert_eq!(
            actors_of_ids(&f, &[8, 7, 8], 0),
            [ActorIndex(1), ActorIndex(1), ActorIndex(0)]
        );
        assert_eq!(actors_of_ids(&f, &[8, 7, 8], 2).len(), 2);
    }

    #[test]
    fn the_radius_is_squared_before_the_measure_is_compared() {
        let f = framework(vec![actor(7, 0, 3.0), actor(7, 0, 4.0)]);
        let within = |radius| {
            actors_of_id_within(&f, 7, 0, &Vec3::default(), radius, distance_squared).len()
        };
        assert_eq!((within(3.0), within(3.5), within(4.5)), (0, 1, 2));
    }

    #[test]
    fn a_target_is_the_marker_of_the_nearest_within_the_limit() {
        let mut f = framework(vec![actor(1, 0, 0.0), actor(7, 0, 5.5)]);
        // The asker has id 1; the nearest of id 7 is 5.5 away.
        assert_eq!(
            target_nearest(&mut f, ActorIndex(0), Some(ActorId(7)), 6),
            5
        );
        assert_eq!(f.actors.get(ActorIndex(0)).partner, Some(MarkerId(1)));
        assert_eq!(
            target_nearest(&mut f, ActorIndex(0), Some(ActorId(7)), 5),
            -1
        );
        assert_eq!(f.actors.get(ActorIndex(0)).partner, None);
    }

    #[test]
    fn the_number_the_instance_and_the_placement_find_their_actor() {
        let mut f = framework(vec![actor(7, 0, 0.0), actor(7, 0, 0.0)]);
        assert_eq!(actor_by_marker_number(&f, 11), Some(ActorIndex(1)));
        assert_eq!(actor_by_marker_number(&f, 12), None);
        f.actors
            .get_mut(ActorIndex(0))
            .behaviour
            .set_placement_value(9);
        f.actors.get_mut(ActorIndex(0)).ids.set_placement(300);
        assert_eq!(actor_by_instance(&f, 7, 9), Some(ActorIndex(0)));
        assert_eq!(actor_by_instance(&f, 7, 10), None);
        assert_eq!(actor_by_placement(&f, 300), Some(ActorIndex(0)));
        assert_eq!(actor_by_placement(&f, -1), None);
        assert!(target_instance(&mut f, ActorIndex(1), 7, 9));
        assert_eq!(f.actors.get(ActorIndex(1)).partner, Some(MarkerId(0)));
        assert!(!target_instance(&mut f, ActorIndex(1), 7, 10));
        assert_eq!(f.actors.get(ActorIndex(1)).partner, None);
    }

    #[test]
    fn an_instance_behind_the_twentieth_actor_of_its_id_is_not_found() {
        let mut f = framework(vec![actor(7, 0, 0.0); 21]);
        // The walk is from the last: index 0 is the 21st actor.
        f.actors
            .get_mut(ActorIndex(0))
            .behaviour
            .set_placement_value(5);
        assert_eq!(actor_by_instance(&f, 7, 5), None);
        f.actors
            .get_mut(ActorIndex(1))
            .behaviour
            .set_placement_value(5);
        assert_eq!(actor_by_instance(&f, 7, 5), Some(ActorIndex(1)));
    }

    #[test]
    #[should_panic(expected = "an actor has no marker")]
    fn an_actor_without_a_marker_stops_the_number_search() {
        let mut f = framework(vec![actor(7, 0, 0.0)]);
        f.actors.get_mut(ActorIndex(0)).marker = None;
        actor_by_marker_number(&f, 1);
    }
}
