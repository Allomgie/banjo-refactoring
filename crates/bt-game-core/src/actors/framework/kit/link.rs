//! `su/baddie/link.c` (the tracked actor, N23): wave 4a, group 3
//! (`search_links.md`). **Step K0-D declares [`TrackedActor`]**, which other
//! units hold in their own state (group 2's homing record, 4d); its methods
//! (`clear`, `track`, `validate`, `rebind`, `actor`, `copy_to`) are the
//! unit's.
//!
//! **Step K0-g3 ports two of the six:** [`TrackedActor::clear`]
//! (`subaddielink_entrypoint_0`) and [`TrackedActor::validate`]
//! (`subaddielink_entrypoint_2`). **Step K1 ports** [`TrackedActor::track`]
//! (`subaddielink_entrypoint_1`) and [`TrackedActor::actor`]
//! (`subaddielink_entrypoint_4`). **The rest ports** [`TrackedActor::rebind`]
//! (`subaddielink_entrypoint_3`) and [`TrackedActor::copy_to`]
//! (`subaddielink_entrypoint_5`).
//!
//! **Equivalence decisions.**
//!
//! - The original's `{marker pointer, id}` pair is [`TrackedActor`]: the
//!   marker is a [`MarkerId`] (the pool's slot) and the stored id the
//!   marker's running number. A cleared link is the pair `(None, 0)`.
//! - **Glitch candidate** (DEVIATIONS §1): `validate` reads the marker's actor
//!   through
//!   [`Actors::of_marker`](crate::actors::framework::array::Actors::of_marker),
//!   which trusts the index the marker holds. The original reads the memory
//!   behind the vector if the index lies outside the array; the port panics
//!   with "kit::link::validate: the marker's actor index lies outside the
//!   actor array". \[A\] Every marker that passes the running-number test
//!   belongs to an actor of the array (the number is the marker's own and
//!   the marker is freed with its actor), so the panic is unreachable in
//!   play.

use crate::actors::framework::array::ActorIndex;
use crate::actors::framework::kit::find::actor_by_marker_number;
use crate::actors::framework::markers::MarkerId;
use crate::actors::framework::world::Framework;

/// A weak reference to another actor, 8 bytes in the original: the marker
/// and the running number the marker had when it was tracked (decision A1:
/// a marker has no generation, the running number tells a reused slot).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TrackedActor {
    /// The tracked actor's marker (+0x00); `None` for none.
    pub marker: Option<MarkerId>,
    /// The marker's running number (15 bits) as a word (+0x04); 0 with no
    /// marker.
    pub number: i32,
}

impl TrackedActor {
    /// Clears the link: no marker, number 0.
    #[doc(alias = "subaddielink_entrypoint_0")]
    pub fn clear(&mut self) {
        self.number = 0;
        self.marker = None;
    }

    /// Tracks the actor of a marker: the marker and its running number (the
    /// marker's stamp without its lowest bit); no marker clears the link.
    #[doc(alias = "subaddielink_entrypoint_1")]
    pub fn track(&mut self, framework: &Framework, marker: Option<MarkerId>) {
        match marker {
            Some(marker) => {
                self.marker = Some(marker);
                self.number = i32::from(framework.markers.get(marker).stamp.number());
            }
            None => self.clear(),
        }
    }

    /// The tracked actor: the actor of the marker if the link is still valid
    /// ([`validate`](Self::validate), which clears a stale link); `None`
    /// otherwise.
    ///
    /// # Panics
    ///
    /// As [`validate`](Self::validate).
    #[doc(alias = "subaddielink_entrypoint_4")]
    pub fn actor(&mut self, framework: &Framework) -> Option<ActorIndex> {
        if !self.validate(framework) {
            return None;
        }
        let marker = self.marker.expect("a valid link has a marker");
        Some(framework.actors.of_marker(&framework.markers, marker))
    }

    /// Whether the link still holds the actor it was made for: a marker is
    /// held, the marker still has the running number the link stored, and
    /// its actor is not marked for deletion. Otherwise the link is cleared
    /// (when it held a marker) and the answer is false.
    ///
    /// # Panics
    ///
    /// If the marker's number matches and the actor array does not exist or
    /// does not hold the index the marker stores (a glitch candidate, see
    /// the module's documentation).
    #[doc(alias = "subaddielink_entrypoint_2")]
    pub fn validate(&mut self, framework: &Framework) -> bool {
        let Some(marker) = self.marker else {
            return false;
        };
        let number = i32::from(framework.markers.get(marker).stamp.number());
        if self.number == number {
            let actor = framework.actors.of_marker(&framework.markers, marker);
            assert!(
                actor.0 < framework.actors.count(),
                "kit::link::validate: the marker's actor index lies outside the actor array"
            );
            if !framework.actors.get(actor).lifecycle.pending_delete() {
                return true;
            }
        }
        self.clear();
        false
    }

    /// Finds the marker again from the stored number, after the marker was
    /// lost: the marker is cleared first, then (for a number other than 0)
    /// the live actor whose marker has that number gives its marker
    /// ([`actor_by_marker_number`]; the number stays). Whether the link has a
    /// marker now.
    ///
    /// # Panics
    ///
    /// As [`actor_by_marker_number`].
    #[doc(alias = "subaddielink_entrypoint_3")]
    pub fn rebind(&mut self, framework: &Framework) -> bool {
        self.marker = None;
        if self.number != 0
            && let Some(actor) = actor_by_marker_number(framework, self.number)
        {
            self.marker = framework.actors.get(actor).marker;
        }
        self.marker.is_some()
    }

    /// Copies the link into another.
    #[doc(alias = "subaddielink_entrypoint_5")]
    pub fn copy_to(&self, other: &mut TrackedActor) {
        *other = *self;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::actors::framework::array::Actor;
    use crate::actors::framework::array::Actors;

    /// A framework with one actor, whose marker is slot 3 with the number
    /// 0x123.
    fn one_actor() -> (Framework, MarkerId) {
        let marker = MarkerId(3);
        let mut framework = Framework::default();
        framework.markers.get_mut(marker).stamp.set_number(0x123);
        framework
            .markers
            .get_mut(marker)
            .set_actor_index(crate::actors::framework::array::ActorIndex(0));
        framework.actors = Actors::from_actors(vec![Actor::default()]);
        (framework, marker)
    }

    #[test]
    fn a_link_is_valid_while_marker_number_and_actor_hold() {
        let (framework, marker) = one_actor();
        let mut link = TrackedActor {
            marker: Some(marker),
            number: 0x123,
        };
        assert!(link.validate(&framework));
        assert_eq!(link.marker, Some(marker));
        assert_eq!(link.number, 0x123);
    }

    #[test]
    fn a_reused_marker_or_a_dying_actor_clears_the_link() {
        let (mut framework, marker) = one_actor();
        // Another number: the slot was reused.
        let mut link = TrackedActor {
            marker: Some(marker),
            number: 0x124,
        };
        assert!(!link.validate(&framework));
        assert_eq!(link, TrackedActor::default());
        // The actor is marked for deletion.
        framework
            .actors
            .get_mut(crate::actors::framework::array::ActorIndex(0))
            .lifecycle
            .set_pending_delete(true);
        let mut link = TrackedActor {
            marker: Some(marker),
            number: 0x123,
        };
        assert!(!link.validate(&framework));
        assert_eq!(link, TrackedActor::default());
    }

    #[test]
    #[should_panic(expected = "the marker's actor index lies outside the actor array")]
    fn a_marker_whose_actor_index_lies_outside_the_array_panics() {
        let (mut framework, marker) = one_actor();
        framework
            .markers
            .get_mut(marker)
            .set_actor_index(crate::actors::framework::array::ActorIndex(1));
        let mut link = TrackedActor {
            marker: Some(marker),
            number: 0x123,
        };
        link.validate(&framework);
    }

    #[test]
    fn a_link_without_a_marker_stays_as_it_is() {
        let (framework, _) = one_actor();
        let mut link = TrackedActor {
            marker: None,
            number: 77,
        };
        assert!(!link.validate(&framework));
        assert_eq!(link.number, 77);
        link.clear();
        assert_eq!(link, TrackedActor::default());
    }
}

#[cfg(test)]
mod k1_tests {
    use super::*;

    use crate::actors::framework::array::{Actor, ActorIndex, Actors};

    fn world_with_marker() -> (Framework, MarkerId) {
        let marker = MarkerId(2);
        let mut framework = Framework::default();
        framework.markers.get_mut(marker).stamp.set_number(0x55);
        framework
            .markers
            .get_mut(marker)
            .set_actor_index(ActorIndex(0));
        framework.actors = Actors::from_actors(vec![Actor::default()]);
        (framework, marker)
    }

    #[test]
    fn tracking_a_marker_keeps_its_number_and_tracking_none_clears() {
        let (framework, marker) = world_with_marker();
        let mut link = TrackedActor::default();
        link.track(&framework, Some(marker));
        assert_eq!(
            link,
            TrackedActor {
                marker: Some(marker),
                number: 0x55
            }
        );
        link.track(&framework, None);
        assert_eq!(link, TrackedActor::default());
    }

    #[test]
    fn the_tracked_actor_is_found_only_while_the_link_is_valid() {
        let (mut framework, marker) = world_with_marker();
        let mut link = TrackedActor::default();
        assert_eq!(link.actor(&framework), None);
        link.track(&framework, Some(marker));
        assert_eq!(link.actor(&framework), Some(ActorIndex(0)));
        framework
            .actors
            .get_mut(ActorIndex(0))
            .lifecycle
            .set_pending_delete(true);
        assert_eq!(link.actor(&framework), None);
        assert_eq!(link, TrackedActor::default(), "a stale link is cleared");
    }
}
