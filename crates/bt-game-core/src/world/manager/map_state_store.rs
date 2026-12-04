//! `world::manager::map_state_store` (TU `co/sectionstor.c`, overlay
//! `cosectionstor`): what a map keeps while the player is elsewhere in the
//! level. When a map from 0xA0 on is left, its progress word, its
//! collectibles and a snapshot of its actors are stored in the map's slot;
//! when it is entered again they are restored and the slot is emptied.
//! Entering a level clears the slots, leaving it frees them.
//!
//! All five functions of the TU are assembly in the decomp (no C); the port
//! follows the assembly of the oracle build.
//!
//! | Original | Rust |
//! |---|---|
//! | `cosectionstor_entrypoint_0` | [`MapStateStore::clear`] |
//! | `cosectionstor_entrypoint_1` | [`MapStateStore::free_all`] |
//! | `cosectionstor_entrypoint_2` | dropped (D-20): the defragmentation of every slot's block |
//! | `cosectionstor_entrypoint_3` | [`store_map_state`] |
//! | `cosectionstor_entrypoint_4` | [`restore_map_state`] |
//!
//! Original globals: the slots are the words 1 to 0x10A of `D_80127194`
//! ([`MapStateStore::slots`], one per map from 0xA0 to 0x1A9); word 0 and the
//! words behind the slots (the warp lock of another leaf) are not touched by
//! this TU.
//!
//! Equivalence decisions:
//!
//! * A slot's heap block (16 bytes at first, grown by the owners of the
//!   collectibles and of the actors' snapshot) is a [`MapSnapshot`] (D-20):
//!   the progress word and the bytes the two owners wrote in their own
//!   layout. The owners append to and read from the bytes through
//!   [`MapStoreServices`]; the split between the collectibles' and the actors'
//!   bytes is the owners': the collectibles' restore returns how many bytes
//!   it read.
//! * The functions take the world through one narrow trait,
//!   [`MapStoreServices`], which names every call of the leaf to another
//!   module.
//! * `cosectionstor_entrypoint_3` passes the slot's index to the remove
//!   hooks, which take no argument ([`MapStoreServices::run_remove_hooks`]
//!   has none).
//! * A map past 0x1A9 would write beyond the slots, into the warp lock of
//!   another leaf (G-L7-4); the port panics "map state store: map {map} has
//!   no slot". No such map exists in the game.
//! * `clear` replaces the slots without dropping them in a way the game
//!   sees: the original leaks the blocks, which is not observable.

use super::{ManagerState, MapId};

/// The first map with a slot.
pub const FIRST_STORED_MAP: MapId = MapId(0xA0);
/// The number of slots (maps 0xA0 to 0x1A9).
pub const SLOT_COUNT: usize = 0x10A;

/// T10 \[fixed\]. What a map keeps (the original's heap block: word 0 is the
/// progress word, the collectibles come from word 1, the actors from the
/// next 16-byte boundary).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MapSnapshot {
    /// The progress word (`func_800DAA1C`).
    pub progress_word: u32,
    /// The rest of the block: written and read by the collectibles' and the
    /// actors' owners in their own layout.
    pub data: Vec<u8>,
}

/// T9 \[fixed\]. One slot per map from [`FIRST_STORED_MAP`] (R-4.11).
#[derive(Clone, Debug, PartialEq, Eq)]
#[doc(alias = "D_80127194")]
pub struct MapStateStore {
    /// The slots, [`SLOT_COUNT`] of them.
    pub slots: Vec<Option<MapSnapshot>>,
}

impl Default for MapStateStore {
    fn default() -> Self {
        MapStateStore {
            slots: vec![None; SLOT_COUNT],
        }
    }
}

impl MapStateStore {
    /// F1. Empties every slot (a snapshot in a slot is dropped, as the
    /// original forgets its block).
    #[doc(alias = "cosectionstor_entrypoint_0")]
    pub fn clear(&mut self) {
        self.slots = vec![None; SLOT_COUNT];
    }

    /// F2. Frees every snapshot, in slot order, and empties the slots.
    #[doc(alias = "cosectionstor_entrypoint_1")]
    pub fn free_all(&mut self) {
        for slot in &mut self.slots {
            *slot = None;
        }
    }

    /// The slot of `map`: `None` below [`FIRST_STORED_MAP`].
    ///
    /// # Panics
    ///
    /// "map state store: map {map} has no slot" beyond the last map (G-L7-4).
    fn slot_mut(&mut self, map: MapId) -> Option<&mut Option<MapSnapshot>> {
        let index = usize::from(map.0.checked_sub(FIRST_STORED_MAP.0)?);
        Some(
            self.slots
                .get_mut(index)
                .unwrap_or_else(|| panic!("map state store: map {} has no slot", map.0)),
        )
    }
}

/// Every call of the leaf to another module.
pub trait MapStoreServices {
    /// `func_800FF44C`: the actors' remove hooks run.
    fn run_remove_hooks(&mut self);
    /// `func_800DAA1C`: the progress word.
    fn progress_word(&mut self) -> i32;
    /// `func_800DAA28`: replaces the progress word.
    fn set_progress_word(&mut self, word: i32);
    /// `_gccollectDll_entrypoint_6`: appends the map's collectibles to `data`.
    fn store_map_collectibles(&mut self, map: MapId, data: &mut Vec<u8>);
    /// `_gccollectDll_entrypoint_7`: restores the collectibles from the start
    /// of `data` and returns how many bytes it read.
    fn restore_map_collectibles(&mut self, map: MapId, data: &[u8]) -> usize;
    /// `_subaddiestore_entrypoint_0`: appends the actors' snapshot to `data`.
    fn store_actors(&mut self, data: &mut Vec<u8>);
    /// `_subaddiestore_entrypoint_1`: restores the actors from `data`.
    fn restore_actors(&mut self, data: &[u8]);
}

/// The bound of the two hooks: the manager's state (the slots) and the
/// services.
pub trait MapStoreWorld: ManagerState + MapStoreServices {}
impl<W: ManagerState + MapStoreServices> MapStoreWorld for W {}

/// F4 \[fixed\]. Stores the state of `map`, the map being left: the remove
/// hooks run, the map's old snapshot is dropped, and the progress word, the
/// collectibles and the actors are stored in its slot, in that order. A map
/// below 0xA0 keeps nothing.
///
/// # Panics
///
/// "map state store: map {map} has no slot" past 0x1A9 (G-L7-4).
#[doc(alias = "cosectionstor_entrypoint_3")]
pub fn store_map_state<W: MapStoreWorld>(world: &mut W, map: MapId) {
    if map.0 < FIRST_STORED_MAP.0 {
        return;
    }
    world.run_remove_hooks();
    let progress_word = world.progress_word() as u32;
    let mut data = Vec::new();
    world.store_map_collectibles(map, &mut data);
    world.store_actors(&mut data);
    let snapshot = MapSnapshot {
        progress_word,
        data,
    };
    if let Some(slot) = world.manager_mut().map_states.slot_mut(map) {
        *slot = Some(snapshot);
    }
}

/// F5 \[fixed\]. Restores the state of `map`, the map being entered, if its
/// slot holds a snapshot, and empties the slot: the progress word, the
/// collectibles, the actors, in that order. A map below 0xA0 restores
/// nothing.
///
/// # Panics
///
/// "map state store: map {map} has no slot" past 0x1A9 (G-L7-4).
#[doc(alias = "cosectionstor_entrypoint_4")]
pub fn restore_map_state<W: MapStoreWorld>(world: &mut W, map: MapId) {
    let Some(slot) = world.manager_mut().map_states.slot_mut(map) else {
        return;
    };
    let Some(snapshot) = slot.take() else {
        return;
    };
    world.set_progress_word(snapshot.progress_word as i32);
    let read = world.restore_map_collectibles(map, &snapshot.data);
    world.restore_actors(&snapshot.data[read.min(snapshot.data.len())..]);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::manager::WorldManager;

    #[derive(Default)]
    struct Fake {
        manager: WorldManager,
        log: Vec<String>,
        progress: i32,
        collectible_read: usize,
    }

    impl ManagerState for Fake {
        fn manager(&self) -> &WorldManager {
            &self.manager
        }
        fn manager_mut(&mut self) -> &mut WorldManager {
            &mut self.manager
        }
    }

    impl MapStoreServices for Fake {
        fn run_remove_hooks(&mut self) {
            self.log.push("hooks".into());
        }
        fn progress_word(&mut self) -> i32 {
            self.log.push("progress".into());
            self.progress
        }
        fn set_progress_word(&mut self, word: i32) {
            self.log.push(format!("set {word}"));
        }
        fn store_map_collectibles(&mut self, map: MapId, data: &mut Vec<u8>) {
            self.log.push(format!("collect {}", map.0));
            data.extend_from_slice(&[1, 2]);
        }
        fn restore_map_collectibles(&mut self, map: MapId, data: &[u8]) -> usize {
            self.log.push(format!("recollect {} {data:?}", map.0));
            self.collectible_read
        }
        fn store_actors(&mut self, data: &mut Vec<u8>) {
            self.log.push("actors".into());
            data.extend_from_slice(&[3]);
        }
        fn restore_actors(&mut self, data: &[u8]) {
            self.log.push(format!("reactors {data:?}"));
        }
    }

    #[test]
    fn store_then_restore_round_trip() {
        let mut w = Fake {
            progress: -5,
            collectible_read: 2,
            ..Fake::default()
        };
        store_map_state(&mut w, MapId(0xA1));
        assert_eq!(w.log, ["hooks", "progress", "collect 161", "actors"]);
        let slot = &w.manager.map_states.slots[1];
        assert_eq!(
            slot,
            &Some(MapSnapshot {
                progress_word: -5i32 as u32,
                data: vec![1, 2, 3]
            })
        );
        w.log.clear();
        restore_map_state(&mut w, MapId(0xA1));
        assert_eq!(w.log, ["set -5", "recollect 161 [1, 2, 3]", "reactors [3]"]);
        assert_eq!(w.manager.map_states.slots[1], None);
        w.log.clear();
        restore_map_state(&mut w, MapId(0xA1));
        assert!(w.log.is_empty());
    }

    #[test]
    fn low_maps_keep_nothing() {
        let mut w = Fake::default();
        store_map_state(&mut w, MapId(0x9F));
        restore_map_state(&mut w, MapId(0x9F));
        assert!(w.log.is_empty());
    }

    #[test]
    fn store_replaces_old_snapshot_and_last_slot_works() {
        let mut w = Fake::default();
        w.manager.map_states.slots[SLOT_COUNT - 1] = Some(MapSnapshot {
            progress_word: 9,
            data: vec![7],
        });
        store_map_state(&mut w, MapId(0x1A9));
        let s = w.manager.map_states.slots[SLOT_COUNT - 1].as_ref().unwrap();
        assert_eq!((s.progress_word, s.data.as_slice()), (0, &[1, 2, 3][..]));
    }

    #[test]
    #[should_panic(expected = "map state store: map 426 has no slot")]
    fn past_last_map_panics() {
        store_map_state(&mut Fake::default(), MapId(0x1AA));
    }

    #[test]
    fn an_owner_reading_past_the_snapshot_leaves_the_actors_nothing() {
        let mut w = Fake {
            collectible_read: 10,
            ..Fake::default()
        };
        store_map_state(&mut w, MapId(0xA0));
        w.log.clear();
        restore_map_state(&mut w, MapId(0xA0));
        assert_eq!(w.log.last().unwrap(), "reactors []");
    }

    #[test]
    fn the_default_store_has_every_slot_empty() {
        let s = MapStateStore::default();
        assert_eq!(s.slots.len(), SLOT_COUNT);
        assert!(s.slots.iter().all(Option::is_none));
    }

    #[test]
    fn clear_and_free_all_empty_every_slot() {
        let mut s = MapStateStore::default();
        s.slots[3] = Some(MapSnapshot::default());
        s.free_all();
        assert!(s.slots.iter().all(Option::is_none));
        s.slots[0] = Some(MapSnapshot::default());
        s.clear();
        assert!(s.slots.iter().all(Option::is_none));
        assert_eq!(s.slots.len(), SLOT_COUNT);
    }
}
