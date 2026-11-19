//! The registry of kinds: which actor id has which kind
//! (`ge/markersDll.c`, entry point 0): wave 4a, group 2 (`registry.md`).
//! **Step K0-D declares [`KindRegistry`]**, its bounds and the two
//! constructors; `kind_of` (`gemarkersDll_entrypoint_0`) is the unit's.
//! The table's content is `bt_game`'s (D-27: the core does not know the
//! kinds; wave 5 fills it).

use super::kind::{ActorId, KindRef};

/// The table that gives an actor id its kind (`D_80800090_gemarkersDll`).
/// The set of ids is open (mods add kinds, R-8.4) and entries can be NULL,
/// so an id stays an [`ActorId`] and a lookup answers `Option<KindRef>` (O4).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KindRegistry {
    /// One entry per actor id from [`FIRST`](KindRegistry::FIRST) to
    /// [`END`](KindRegistry::END) - 1; `None` where the original's table
    /// holds NULL. Invariant: [`LEN`](KindRegistry::LEN) entries. The field
    /// is public for the adapter (O11); production code registers kinds with
    /// [`register`](KindRegistry::register).
    pub kinds: Vec<Option<KindRef>>,
}

impl KindRegistry {
    /// The first actor id the table knows (the range check's literal).
    pub const FIRST: ActorId = ActorId(0xB6);
    /// The actor id behind the last one the table knows.
    pub const END: ActorId = ActorId(0x546);
    /// The table's length.
    pub const LEN: usize = (Self::END.0 - Self::FIRST.0) as usize;

    /// A table without kinds.
    pub fn new() -> KindRegistry {
        KindRegistry {
            kinds: vec![None; Self::LEN],
        }
    }

    /// Enters the kind of an actor id (`bt_game` fills the table in wave 5).
    ///
    /// # Panics
    ///
    /// If the actor id is outside the table.
    pub fn register(&mut self, actor_id: ActorId, kind: KindRef) {
        let index = actor_id
            .0
            .checked_sub(Self::FIRST.0)
            .map(usize::from)
            .filter(|&index| index < Self::LEN)
            .expect("a registered actor id lies inside the registry's range");
        self.kinds[index] = Some(kind);
    }
}

impl Default for KindRegistry {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_new_table_has_a_slot_per_id_and_no_kind() {
        let registry = KindRegistry::new();
        assert_eq!(registry.kinds.len(), KindRegistry::LEN);
        assert_eq!(KindRegistry::LEN, 0x546 - 0xB6);
        assert!(registry.kinds.iter().all(Option::is_none));
        assert_eq!(KindRegistry::default(), registry);
    }

    #[test]
    fn a_kind_goes_to_the_slot_of_its_id() {
        let mut registry = KindRegistry::new();
        registry.register(KindRegistry::FIRST, KindRef(1));
        registry.register(ActorId(0x243), KindRef(2));
        registry.register(ActorId(KindRegistry::END.0 - 1), KindRef(3));
        assert_eq!(registry.kinds[0], Some(KindRef(1)));
        assert_eq!(registry.kinds[0x243 - 0xB6], Some(KindRef(2)));
        assert_eq!(registry.kinds[KindRegistry::LEN - 1], Some(KindRef(3)));
        assert_eq!(registry.kinds.iter().flatten().count(), 3);
    }

    #[test]
    #[should_panic(expected = "a registered actor id lies inside the registry's range")]
    fn an_id_before_the_table_cannot_be_registered() {
        KindRegistry::new().register(ActorId(0xB5), KindRef(1));
    }

    #[test]
    #[should_panic(expected = "a registered actor id lies inside the registry's range")]
    fn an_id_at_the_end_cannot_be_registered() {
        KindRegistry::new().register(KindRegistry::END, KindRef(1));
    }
}
