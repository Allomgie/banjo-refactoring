//! `su/baddie/store.c` (the snapshot's kit entry points): wave 4a, group 2
//! (`autospawn_snapshot.md`). The rest step ports the snapshot's type
//! ([`Snapshot`]), its lookup ([`Snapshot::find`]), the taking
//! ([`take_snapshot`] with its two helper passes, [`count_entries`] and
//! [`save_placement`]), the test that a saved actor has no live counterpart
//! ([`has_no_live_actor`]) and the extra data test ([`Actor::has_local_data`]);
//! the policy, the saving of one record and the restoring are
//! [`snapshot`](crate::actors::framework::snapshot) (the mapping's second
//! target, which also carries the equivalence decisions of the blob).
//!
//! - **\[E\] Dropped:** `func_80800FD0_subaddiestore` walks the blob from one
//!   record to the next; the records are a `Vec` (D-20). The first pass's byte
//!   count (the size `func_808003AC_subaddiestore` returns, with the sizes
//!   of the extra data blocks it asks the handle table for) has no use: the
//!   original's blob size is not a state of the port.
//! - **\[E\] The three passes stay three** ([`take_snapshot`]): the policy runs
//!   in each of them (it makes calls for a cutscene-only actor and for the
//!   kind's descriptor), and a single pass would log another sequence.

use crate::actors::framework::array::{Actor, ActorCursor, ActorIndex};
use crate::actors::framework::snapshot::{ActorRecord, StorePolicy, save_record, store_policy};
use crate::actors::framework::world::{
    ActorWorld, AnimationWorld, CutsceneWorld, ManagerWorld, PathWorld,
};

/// The saved state of a map's actors: the actors saved in full, in the
/// order of the array's backward walk, and the placement numbers of the
/// actors saved by number only (N27; the original's byte blob, whose counts
/// are the two vectors' lengths).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Snapshot {
    /// The actors saved in full.
    pub records: Vec<ActorRecord>,
    /// The placement numbers (11 bits) of the actors saved by number only.
    pub placements: Vec<u32>,
}

/// What a snapshot holds for a placement number
/// ([`Snapshot::find`]; the original's 1 and 2).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SnapshotEntry {
    /// A full record: its index in [`Snapshot::records`].
    Record(usize),
    /// The placement number alone.
    PlacementOnly,
}

impl Snapshot {
    /// What the snapshot holds for a placement number
    /// (`func_80801054_subaddiestore`): the first record whose actor has the
    /// number, else the number among the placement entries, else `None`. The
    /// records win over a placement entry with the same number.
    #[doc(alias = "func_80801054_subaddiestore")]
    pub fn find(&self, placement: u32) -> Option<SnapshotEntry> {
        if let Some(index) = self
            .records
            .iter()
            .position(|record| record.actor.ids.placement() == placement)
        {
            return Some(SnapshotEntry::Record(index));
        }
        self.placements
            .contains(&placement)
            .then_some(SnapshotEntry::PlacementOnly)
    }
}

impl Actor {
    /// Whether the actor has any extra data block (any of the original's three
    /// handles at +0x82 is set; `func_80800F98_subaddiestore`).
    #[doc(alias = "func_80800F98_subaddiestore")]
    pub fn has_local_data(&self) -> bool {
        self.local_data.iter().any(|block| !block.is_empty())
    }
}

/// Counts the actors the snapshot saves in full and the ones it saves by
/// number (`func_808003AC_subaddiestore`, without the blob's byte count): one
/// walk over the actors, last to first, asking the policy of each.
///
/// # Panics
///
/// As [`store_policy`].
#[doc(alias = "func_808003AC_subaddiestore")]
pub fn count_entries<W>(world: &mut W) -> (usize, usize)
where
    W: ActorWorld + CutsceneWorld + ManagerWorld,
{
    let (mut records, mut placements) = (0, 0);
    let mut cursor = ActorCursor::default();
    let mut next = world.actors().last(&mut cursor);
    while let Some(actor) = next {
        match store_policy(world, actor) {
            StorePolicy::Skip => {}
            StorePolicy::Full => records += 1,
            StorePolicy::PlacementOnly => placements += 1,
        }
        next = world.actors().previous(&mut cursor);
    }
    (records, placements)
}

/// Saves an actor's placement number (`func_80800AD8_subaddiestore`): does
/// nothing unless the policy is [`StorePolicy::PlacementOnly`] (asked again
/// here, as the original does).
///
/// # Panics
///
/// As [`store_policy`].
#[doc(alias = "func_80800AD8_subaddiestore")]
pub fn save_placement<W>(world: &mut W, actor: ActorIndex, snapshot: &mut Snapshot)
where
    W: ActorWorld + CutsceneWorld + ManagerWorld,
{
    if store_policy(world, actor) != StorePolicy::PlacementOnly {
        return;
    }
    snapshot
        .placements
        .push(world.actors().get(actor).ids.placement());
}

/// Takes the snapshot of the live actors (`subaddiestore_entrypoint_0`):
/// counts the entries ([`count_entries`]), then saves the records of the
/// actors saved in full ([`save_record`]) and the placement numbers of the
/// actors saved by number ([`save_placement`]), each in a walk of its own over
/// the actors, last to first. The original appends the result behind the
/// caller's bytes; the port returns it.
///
/// # Panics
///
/// As [`store_policy`] and [`save_record`].
#[doc(alias = "subaddiestore_entrypoint_0")]
pub fn take_snapshot<W>(world: &mut W) -> Snapshot
where
    W: ActorWorld + AnimationWorld + CutsceneWorld + ManagerWorld + PathWorld,
{
    let (records, placements) = count_entries(world);
    let mut snapshot = Snapshot {
        records: Vec::with_capacity(records),
        placements: Vec::with_capacity(placements),
    };
    let mut cursor = ActorCursor::default();
    let mut next = world.actors().last(&mut cursor);
    while let Some(actor) = next {
        save_record(world, actor, &mut snapshot);
        next = world.actors().previous(&mut cursor);
    }
    let mut next = world.actors().last(&mut cursor);
    while let Some(actor) = next {
        save_placement(world, actor, &mut snapshot);
        next = world.actors().previous(&mut cursor);
    }
    snapshot
}

/// Whether a saved actor has no live counterpart
/// (`func_80800330_subaddiestore`): its placement number is 0 (no live actor
/// matches that, always) or no live actor has it.
#[doc(alias = "func_80800330_subaddiestore")]
pub fn has_no_live_actor<W: ActorWorld>(world: &W, record: &Actor) -> bool {
    let placement = record.ids.placement();
    if placement == 0 {
        return true;
    }
    let mut cursor = ActorCursor::default();
    let mut next = world.actors().last(&mut cursor);
    while let Some(actor) = next {
        if world.actors().get(actor).ids.placement() == placement {
            return false;
        }
        next = world.actors().previous(&mut cursor);
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::actors::framework::flags::ActorIds;
    use crate::actors::framework::local::KindBlock;
    use crate::actors::framework::snapshot::test_world::{kept, world_of};
    use crate::actors::framework::snapshot::{ActorRecord, MarkerRecord};

    fn record(placement: u32) -> ActorRecord {
        let actor = Actor {
            ids: ActorIds(placement << 21),
            ..Actor::default()
        };
        ActorRecord {
            actor,
            marker: MarkerRecord::default(),
            animation: None,
            path_follower: None,
            respawn: None,
        }
    }

    #[test]
    fn a_record_wins_over_a_placement_entry_and_the_first_record_over_the_others() {
        let snapshot = Snapshot {
            records: vec![record(5), record(9), record(5)],
            placements: vec![9, 4, 5],
        };
        assert_eq!(snapshot.find(5), Some(SnapshotEntry::Record(0)));
        assert_eq!(snapshot.find(9), Some(SnapshotEntry::Record(1)));
        assert_eq!(snapshot.find(4), Some(SnapshotEntry::PlacementOnly));
        assert_eq!(snapshot.find(6), None);
        assert_eq!(Snapshot::default().find(0), None);
        let zero = Snapshot {
            records: vec![record(0)],
            placements: vec![0],
        };
        assert_eq!(zero.find(0), Some(SnapshotEntry::Record(0)));
    }

    #[test]
    fn extra_data_is_any_block() {
        let mut actor = Actor::default();
        assert!(!actor.has_local_data());
        for slot in 0..3 {
            actor.local_data = Default::default();
            actor.local_data[slot] = KindBlock::raw(&[0; 4]);
            assert!(actor.has_local_data(), "slot {slot}");
        }
    }

    #[test]
    fn a_saved_actor_has_no_live_counterpart_if_its_number_is_0_or_unused() {
        let world = world_of(vec![kept(3), kept(0), kept(7)], vec![0]);
        let saved = |placement| record(placement).actor;
        assert!(has_no_live_actor(&world, &saved(0)), "0 never matches");
        assert!(has_no_live_actor(&world, &saved(4)));
        assert!(!has_no_live_actor(&world, &saved(3)));
        assert!(!has_no_live_actor(&world, &saved(7)));
        let empty = world_of(Vec::new(), vec![0]);
        assert!(has_no_live_actor(&empty, &saved(3)));
    }
}
