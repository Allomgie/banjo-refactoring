//! Tests of `bt_assets::cache` that need no ROM: the cases the oracle test
//! cannot build (queues that hold entries, a stream slot that is done) and the
//! behaviours the module doc states.

use bt_assets::cache::aged::{AgedCache, EMPTY_ID, Entry, kind};
use bt_assets::cache::slots::{Release, SLOT_CAPACITY, Slot, SlotTable};
use bt_assets::cache::stream::{StreamLoader, StreamSlot, StreamState};
use bt_assets::cache::{AnimatedTextures, AssetCache, AssetData, Eviction};
use bt_core::time::FrameCounter;

fn asset(tag: u8) -> AssetData {
    AssetData::from_vec(vec![tag])
}

fn table_with(assets: &[(&AssetData, u8, i16)]) -> SlotTable {
    let mut table = SlotTable::new();
    for (i, (a, refcount, id)) in assets.iter().enumerate() {
        table.slots[i] = Slot {
            asset: Some((*a).clone()),
            refcount: *refcount,
            id: *id,
        };
    }
    table.count = assets.len() as u8;
    table
}

#[test]
fn release_counts_down_and_the_last_one_moves_the_last_slot_in() {
    let (a, b, c) = (asset(1), asset(2), asset(3));
    let mut table = table_with(&[(&a, 2, 10), (&b, 1, 11), (&c, 1, 12)]);
    assert_eq!(table.release(Some(&a)).code(), 1);
    assert_eq!(table.slots[0].refcount, 1);
    assert!(matches!(table.release(Some(&a)), Release::Freed(_)));
    // The last slot (c) took the place of a, and its old place keeps c.
    assert_eq!(table.count, 2);
    assert_eq!(table.slots[0].id, 12);
    assert_eq!(table.slots[2].id, 12);
    assert_eq!(table.release(Some(&a)).code(), 2);
    assert_eq!(table.release(None).code(), 3);
    assert_eq!(table.last_slot, 0);
}

#[test]
fn a_full_table_has_no_slot_for_an_asset_that_is_not_in_it() {
    let mut table = SlotTable::new();
    table.count = SLOT_CAPACITY as u8;
    for (i, slot) in table.slots.iter_mut().enumerate() {
        slot.id = i as i16;
    }
    assert_eq!(table.find_slot(5), Some(5));
    assert_eq!(table.find_slot(1000), None);
    assert_eq!(table.last_slot, SLOT_CAPACITY as u8);
}

#[test]
fn a_deferred_release_goes_at_the_second_flush() {
    let a = asset(1);
    let mut table = table_with(&[(&a, 2, 10)]);
    table.defer_release(Some(&a));
    table.defer_release(Some(&a));
    assert!(table.is_release_deferred(Some(&a)));
    assert_eq!(table.queues[table.current].len(), 1);
    assert_eq!(table.queues[table.current][0].count, 2);
    // The first flush switches to the other (empty) queue, the second one
    // releases what the first one held: two references, so the asset is freed.
    assert!(table.flush_deferred().is_empty());
    assert!(table.is_release_deferred(Some(&a)));
    let freed = table.flush_deferred();
    assert_eq!(freed.len(), 1);
    assert!(freed[0].ptr_eq(&a));
    assert_eq!(table.count, 0);
    assert!(!table.is_release_deferred(Some(&a)));
}

#[test]
fn flush_all_waits_for_the_graphics_first() {
    let mut table = SlotTable::new();
    let mut waited = false;
    table.flush_all_deferred(|| waited = true);
    assert!(waited);
}

#[test]
fn queuing_through_a_reference_clears_it() {
    let a = asset(1);
    let mut table = table_with(&[(&a, 1, 3)]);
    let mut reference = Some(a.clone());
    table.defer_release_and_clear(&mut reference);
    assert!(reference.is_none());
    assert!(table.is_release_deferred(Some(&a)));
    // A NULL can be queued too, and counts up.
    table.defer_release(None);
    table.defer_release(None);
    assert!(table.is_release_deferred(None));
}

fn entry(id: u16, kind: u8) -> Entry {
    Entry {
        id,
        kind,
        ..Entry::default()
    }
}

#[test]
fn a_new_entry_goes_where_its_id_sorts_and_a_removed_one_leaves_its_fields() {
    let mut cache = AgedCache::new();
    cache.reset();
    for (i, id) in [10u16, 20, 30].iter().enumerate() {
        cache.entries[i] = entry(*id, kind::MODEL);
    }
    cache.count = 3;
    assert_eq!(cache.open_gap(25), 2);
    cache.entries[2] = entry(25, kind::TYPE_6);
    cache.count += 1;
    let ids: Vec<u16> = cache.entries[..4].iter().map(|e| e.id).collect();
    assert_eq!(ids, [10, 20, 25, 30]);
    assert_eq!(cache.find(25), Some(2));
    assert_eq!(cache.find(26), None);
    // A gap at the front moves everything up.
    assert_eq!(cache.open_gap(5), 0);
    // Removing takes the entry out; the vacated last one keeps its fields.
    cache.entries[0] = entry(5, kind::MODEL);
    cache.count += 1;
    cache.remove(1);
    assert_eq!(cache.count, 4);
    assert_eq!(cache.entries[4].kind, 0);
    assert_eq!(cache.entries[4].id, EMPTY_ID);
    assert_eq!(cache.entries[1].id, 20);
}

#[test]
fn the_holder_counters_are_four_bits_wide() {
    let mut cache = AgedCache::new();
    cache.entries[0] = entry(1, kind::MODEL);
    cache.count = 1;
    for _ in 0..16 {
        cache.adjust_holds(0, true);
    }
    assert_eq!(cache.holds_of(1), Some(0));
    cache.adjust_holds(0, false);
    assert_eq!(cache.holds_of(1), Some(15));
    assert!(cache.adjust_pins_of(1, true));
    assert_eq!(cache.entries[0].pins, 1);
    assert_eq!(cache.holds_of(2), None);
}

struct NoTextures;

impl AnimatedTextures for NoTextures {
    fn allocate(&mut self) -> u8 {
        0
    }
    fn set_animation(&mut self, _slot: u8, _asset: &AssetData, _offset: i32) {}
    fn free(&mut self, _slot: u8) {}
}

#[test]
fn a_model_in_use_is_queued_and_a_stale_one_is_released() {
    let a = asset(1);
    let mut cache = AssetCache {
        slots: table_with(&[(&a, 1, 7)]),
        ..AssetCache::default()
    };
    cache.aged.entries[0] = Entry {
        age: 10,
        kind: kind::MODEL,
        asset: Some(a.clone()),
        id: 7,
        touched: true,
        ..Entry::default()
    };
    cache.aged.count = 1;
    // Asked for in the last frame: the release is queued and the entry goes.
    let frames = FrameCounter::from_frames(11);
    let result = cache.evict_by_age(0, &frames, &mut NoTextures);
    assert!(matches!(result, Eviction::Deferred));
    assert_eq!(cache.aged.count, 0);
    assert!(cache.slots.is_release_deferred(Some(&a)));

    // The same entry, long unused: released at once.
    let b = asset(2);
    cache.slots = table_with(&[(&b, 1, 8)]);
    cache.aged.entries[0] = Entry {
        age: 10,
        kind: kind::MODEL,
        asset: Some(b.clone()),
        id: 8,
        ..Entry::default()
    };
    cache.aged.count = 1;
    let frames = FrameCounter::from_frames(40);
    let result = cache.evict_by_age(0, &frames, &mut NoTextures);
    assert!(result.freed().is_some_and(|freed| freed.ptr_eq(&b)));
}

#[test]
fn the_resident_ids_stay_when_the_map_changes() {
    let mut cache = AssetCache::default();
    let ids = [0x10u16, 0x1DDC, 0x1DDD, 0x1ED7, 0x1ED8];
    for (i, id) in ids.iter().enumerate() {
        cache.aged.entries[i] = entry(*id, kind::KEPT);
    }
    cache.aged.count = ids.len() as i16;
    cache.evict_all_but_resident(&FrameCounter::from_frames(100), &mut NoTextures);
    let left: Vec<u16> = cache.aged.entries[..usize::try_from(cache.aged.count).unwrap()]
        .iter()
        .map(|e| e.id)
        .collect();
    assert_eq!(left, [0x1DDD, 0x1ED7]);
}

#[test]
fn a_done_stream_answers_at_once_and_a_free_slot_is_claimed_in_order() {
    let mut streams = StreamLoader::new();
    streams.slots[1] = Some(StreamSlot {
        state: StreamState::Done,
        id: 9,
        limit: 0x9C4,
        decoder: None,
    });
    streams.slots[2] = Some(StreamSlot {
        state: StreamState::Done,
        id: -1,
        limit: 0,
        decoder: None,
    });
    assert_eq!(streams.free_slot(), Some(0));
    assert_eq!(streams.find_slot(9), Some(1));
    assert!(streams.cancel(9));
    assert_eq!(streams.find_slot(9), None);
    assert!(!streams.cancel(9));
    streams.free_all();
    assert!(streams.slots.iter().all(Option::is_none));
}

#[test]
fn the_memory_policy_is_checked_with_the_heap_answer() {
    let mut cache = AssetCache::default();
    cache.budget.select_for_map(0);
    // The default threshold is 256,000 bytes; bt_core::memory answers 2.9 MB.
    assert!(
        cache
            .budget
            .has_free_memory(bt_core::memory::largest_free_block())
    );
}

#[test]
fn a_flush_releases_as_many_times_as_the_count_says() {
    let a = asset(1);
    let mut table = table_with(&[(&a, 3, 10)]);
    table.defer_release(Some(&a));
    table.defer_release(Some(&a));
    table.flush_deferred();
    // Two of the three references go; the asset stays.
    assert!(table.flush_deferred().is_empty());
    assert_eq!(table.count, 1);
    assert_eq!(table.slots[0].refcount, 1);
}

struct NoGldb;

impl bt_assets::cache::EncryptedAssetLoader for NoGldb {
    fn load(&mut self, _id: i32) -> (AssetData, i32) {
        unreachable!("not an encrypted asset");
    }
}

#[test]
fn an_odd_sized_asset_is_read_rounded_up_to_even() {
    use bt_rom::read::RomImage;
    use bt_rom::tables::{ASSET_DATA_ROM_OFFSET, ASSET_TABLE_ROM_OFFSET};
    // No asset of the ROM that is stored as it is has an odd size, so a ROM of
    // the test's own: asset 0 is type 6, uncompressed, 7 bytes; asset 1 starts
    // behind it.
    let mut bytes = vec![0u8; ASSET_DATA_ROM_OFFSET as usize + 64];
    let word = |offset: u32, kind: u32| (offset << 6) | kind;
    for (i, w) in [word(0, 6), word(7, 6)].iter().enumerate() {
        let at = ASSET_TABLE_ROM_OFFSET as usize + 4 * i;
        bytes[at..at + 4].copy_from_slice(&w.to_be_bytes());
    }
    for k in 0..9u8 {
        bytes[ASSET_DATA_ROM_OFFSET as usize + usize::from(k)] = 10 + k;
    }
    let rom = RomImage(&bytes);
    let mut slots = SlotTable::new();
    let mut streams = StreamLoader::new();
    let asset = slots.get(&rom, &mut streams, &mut NoGldb, 0).unwrap();
    assert_eq!(slots.last_size, 7);
    assert_eq!(asset.bytes().as_slice(), &[10, 11, 12, 13, 14, 15, 16, 17]);
    assert_eq!(slots.count, 1);
    assert_eq!(slots.slots[0].refcount, 1);
    // A second request for the same id is a hit.
    let again = slots.get(&rom, &mut streams, &mut NoGldb, 0).unwrap();
    assert!(again.ptr_eq(&asset));
    assert_eq!(slots.slots[0].refcount, 2);
}
