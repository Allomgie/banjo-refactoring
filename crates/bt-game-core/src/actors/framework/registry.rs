//! The registry of kinds: which actor id has which kind
//! (`ge/markersDll.c`, entry point 0): wave 4a, group 2 (`registry.md`).
//! **Step K0-D declares [`KindRegistry`]**, its bounds and the two
//! constructors; **step K0-g2 ports** `kind_of`
//! (`gemarkersDll_entrypoint_0`). The table's content is `bt_game`'s (D-27:
//! the core does not know the kinds; wave 5 fills it).
//!
//! - **\[E\]** The original takes the id as an `int` and gives NULL below the
//!   first id and from the end id on; the id is an [`ActorId`] (16 bits) in
//!   the port, so a negative id or one above 0xFFFF cannot be asked (Q-g2-30).
//!   The callers store ids in 12 and 16 bits.

use super::kind::{ActorId, ActorInfo, KindData, KindDataRef, KindEntry, KindPointers, KindRef};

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

    /// The kind of an actor id: `None` for an id outside `FIRST..END`, and for
    /// an id inside whose entry is empty (the original's NULL).
    #[doc(alias = "gemarkersDll_entrypoint_0")]
    pub fn kind_of(&self, actor_id: ActorId) -> Option<KindRef> {
        let index = actor_id.0.checked_sub(Self::FIRST.0)?;
        self.kinds.get(usize::from(index)).copied().flatten()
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

/// Reads descriptors' data from the ROM (the loader of `bt_game`
/// implements it; the oracle tests feed it from the developer's build).
pub trait KindDataSource {
    /// The data words of the descriptor at `place`.
    fn kind_data(&mut self, place: KindDataRef) -> KindData;
}

/// The table of descriptors behind [`KindRef`] with the registry in front of
/// it (D-W5-2): the world's [`ActorWorld::kind_info`](super::world::ActorWorld::kind_info)
/// is [`KindTable::info`] and its `kind_of` is [`KindTable::kind_of`].
///
/// The families' lists of kinds are walked in an order the caller fixes
/// ([`KindTable::register_all`]): the order decides the numbers of the
/// [`KindRef`]s, which no game code may depend on (R-4.10).
pub struct KindTable<W> {
    infos: Vec<ActorInfo<W>>,
    registry: KindRegistry,
}

impl<W> KindTable<W> {
    /// A table without kinds.
    pub fn new() -> KindTable<W> {
        KindTable {
            infos: Vec::new(),
            registry: KindRegistry::new(),
        }
    }

    /// Adds a descriptor under an actor id and gives it its [`KindRef`]. An id
    /// that has a kind already gets this one: the original's table has one
    /// getter per id, the last entry wins.
    ///
    /// # Panics
    ///
    /// If the id is outside [`KindRegistry`]'s range, or the table holds
    /// 65 536 kinds.
    pub fn add(&mut self, actor_id: ActorId, info: ActorInfo<W>) -> KindRef {
        let kind = KindRef(u16::try_from(self.infos.len()).expect("the table holds fewer kinds"));
        self.registry.register(actor_id, kind);
        self.infos.push(info);
        kind
    }

    /// Walks a family's list of kinds: each entry's descriptor gets its data
    /// from `source` (addresses mapped by `pointers`) and goes into the table
    /// under the entry's actor id.
    ///
    /// # Panics
    ///
    /// As [`KindTable::add`].
    pub fn register_all(
        &mut self,
        kinds: impl IntoIterator<Item = (ActorId, KindEntry<W>)>,
        source: &mut impl KindDataSource,
        pointers: &impl KindPointers,
    ) {
        for (actor_id, entry) in kinds {
            let data = source.kind_data(entry.data);
            self.add(actor_id, (entry.info)().with_data(&data, pointers));
        }
    }

    /// The descriptor of a kind.
    ///
    /// # Panics
    ///
    /// If the kind is not in the table.
    pub fn info(&self, kind: KindRef) -> &ActorInfo<W> {
        &self.infos[usize::from(kind.0)]
    }

    /// The kind of an actor id ([`KindRegistry::kind_of`]).
    pub fn kind_of(&self, actor_id: ActorId) -> Option<KindRef> {
        self.registry.kind_of(actor_id)
    }

    /// The number of kinds in the table.
    pub fn len(&self) -> usize {
        self.infos.len()
    }

    /// Whether the table holds no kind.
    pub fn is_empty(&self) -> bool {
        self.infos.is_empty()
    }
}

impl<W> Default for KindTable<W> {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::actors::framework::kind::{AnimationTableRef, KindDataRef, OverlayRef};
    use crate::actors::framework::markers::HandlersRef;
    use crate::actors::framework::respawn::RespawnTableRef;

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
    fn the_kind_of_an_id_is_what_was_registered_inside_the_range() {
        let mut registry = KindRegistry::new();
        registry.register(KindRegistry::FIRST, KindRef(1));
        registry.register(ActorId(0xB7), KindRef(2));
        registry.register(ActorId(KindRegistry::END.0 - 1), KindRef(3));
        assert_eq!(registry.kind_of(KindRegistry::FIRST), Some(KindRef(1)));
        assert_eq!(registry.kind_of(ActorId(0xB7)), Some(KindRef(2)));
        assert_eq!(
            registry.kind_of(ActorId(KindRegistry::END.0 - 1)),
            Some(KindRef(3))
        );
        assert_eq!(registry.kind_of(ActorId(0xB8)), None, "an empty entry");
    }

    #[test]
    fn an_id_outside_the_range_has_no_kind() {
        let mut registry = KindRegistry::new();
        // Fill the whole table: the ends still answer for themselves.
        for id in KindRegistry::FIRST.0..KindRegistry::END.0 {
            registry.register(ActorId(id), KindRef(id));
        }
        assert_eq!(registry.kind_of(ActorId(KindRegistry::FIRST.0 - 1)), None);
        assert_eq!(registry.kind_of(KindRegistry::END), None);
        assert_eq!(registry.kind_of(ActorId(KindRegistry::END.0 + 1)), None);
        assert_eq!(registry.kind_of(ActorId(0)), None);
        assert_eq!(registry.kind_of(ActorId(u16::MAX)), None);
        assert_eq!(
            registry.kind_of(ActorId(KindRegistry::END.0 - 1)),
            Some(KindRef(KindRegistry::END.0 - 1))
        );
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

    struct Source(Vec<u8>);

    impl KindDataSource for Source {
        fn kind_data(&mut self, place: KindDataRef) -> KindData {
            KindData::parse(&self.0[place.offset as usize..])
        }
    }

    struct Pointers;

    impl KindPointers for Pointers {
        fn animation_table(&self, address: u32) -> Option<AnimationTableRef> {
            Some(AnimationTableRef(address as u16))
        }

        fn handlers(&self, address: u32) -> Option<HandlersRef> {
            Some(HandlersRef(address as u16))
        }

        fn respawn_table(&self, address: u32) -> Option<RespawnTableRef> {
            Some(RespawnTableRef(address as u16))
        }
    }

    fn descriptor(actor_id: u16, animations: u32) -> Vec<u8> {
        let mut bytes = vec![0; KindData::SIZE];
        bytes[2..4].copy_from_slice(&actor_id.to_be_bytes());
        bytes[8..12].copy_from_slice(&animations.to_be_bytes());
        bytes
    }

    fn hooks() -> ActorInfo<()> {
        ActorInfo {
            update: Some(|_, _| {}),
            ..ActorInfo::default()
        }
    }

    #[test]
    fn the_walk_numbers_the_kinds_in_order_and_registers_their_ids() {
        let mut rom = descriptor(0x100, 0);
        rom.extend(descriptor(0x200, 7));
        let entry = |offset| KindEntry {
            data: KindDataRef {
                overlay: OverlayRef(1),
                offset,
            },
            info: hooks,
        };
        let mut table = KindTable::<()>::new();
        assert!(table.is_empty());
        table.register_all(
            [
                (ActorId(0x100), entry(0)),
                (ActorId(0x200), entry(KindData::SIZE as u32)),
            ],
            &mut Source(rom),
            &Pointers,
        );
        assert_eq!(table.len(), 2);
        assert_eq!(table.kind_of(ActorId(0x100)), Some(KindRef(0)));
        assert_eq!(table.kind_of(ActorId(0x200)), Some(KindRef(1)));
        assert_eq!(table.kind_of(ActorId(0x300)), None);
        // The hooks are the entry's, the data the ROM's.
        assert!(table.info(KindRef(1)).update.is_some());
        assert_eq!(table.info(KindRef(1)).actor_id, ActorId(0x200));
        assert_eq!(table.info(KindRef(0)).animations, None);
        assert_eq!(
            table.info(KindRef(1)).animations,
            Some(AnimationTableRef(7))
        );
    }

    #[test]
    fn the_last_kind_of_an_id_wins() {
        let mut table = KindTable::<()>::new();
        table.add(ActorId(0x100), ActorInfo::default());
        let second = table.add(ActorId(0x100), ActorInfo::default());
        assert_eq!(table.kind_of(ActorId(0x100)), Some(second));
        assert_eq!(table.len(), 2);
    }
}
