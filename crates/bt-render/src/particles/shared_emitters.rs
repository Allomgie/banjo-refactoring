//! The cache of shared particle emitters: slots that callers reserve for a
//! kind of effect, an emitter that is created on first use and freed when it
//! has been empty for a second, and the groups of slots the move states and
//! the debris effect keep.
//!
//! Ported from `core2/1E8EFC0.c` (9 functions), `core2/1E8DCD0.c` (the two
//! slot functions `func_800B43E0` and `func_800B4428`) and the three slot
//! functions of `core2/1E8F430.c` (`func_800B5B40`, `func_800B5B88`,
//! `func_800B5BE4`), decomp `dd255b2`. `func_800B4470` of `core2/1E8DCD0.c` is
//! `bt_game::subsystems::effects`; `func_800B5A6C` defrags the cached
//! emitters and is not ported (`none::replaced_by_std`, ARCHITECTURE §5).
//!
//! # What the original does
//!
//! `D_80127F28` holds 44 slots (index 0 is unused), each `{keepalive,
//! emitter, in_use, capacity}`. A caller reserves a slot with the number of
//! particles its emitter will have ([`SharedEmitterCache::reserve`]) and gets
//! the slot's number, a byte it keeps. Asking for the slot's emitter creates
//! it if it does not exist and rewinds the slot's keepalive to one second
//! ([`SharedEmitterCache::emitter`]). Each frame the keepalive of every
//! empty, stopped emitter counts down, and the emitter is freed when it
//! reaches zero ([`SharedEmitterCache::update`]). The emitters of the cache
//! are not freed by the manager when they have run out (the creation clears
//! their flag).
//!
//! Three groups of slot numbers are kept in globals: the three of the debris
//! effect (`D_80127F00`) and the forty of the move states (`D_80128150`,
//! numbered from 1), the latter reserved with the particle counts of a table
//! of the game (`D_8011A5C2`, [`MoveSlotCapacities`]).
//!
//! # Shape of the port
//!
//! | Original global | Rust |
//! |---|---|
//! | `D_80127F28[45]` | [`SharedEmitterCache::slots`] |
//! | `D_80127F20` | [`SharedEmitterCache::creating_slot`] |
//! | `D_80127F00[3]` | [`SharedEmitterCache::debris_slots`] |
//! | `D_80128150[41]` | [`SharedEmitterCache::move_slots`] |
//!
//! | Original | Rust |
//! |---|---|
//! | `func_800B43E0` | [`SharedEmitterCache::reserve_debris_slots`] |
//! | `func_800B4428` | [`SharedEmitterCache::release_debris_slots`] |
//! | `func_800B56D0` | [`SharedEmitterCache::emitter`] |
//! | `func_800B5758` | [`SharedEmitterCache::reserve`] |
//! | `func_800B5824` | [`SharedEmitterCache::release_all_in_use`] |
//! | `func_800B5884` | [`SharedEmitterCache::clear_in_use_flags`] |
//! | `func_800B58D4` | [`SharedEmitterCache::release`] |
//! | `func_800B592C` | [`SharedEmitterCache::update`] |
//! | `func_800B59E0` | [`SharedEmitterCache::free_all_emitters`] |
//! | `func_800B5AD4` | [`SharedEmitterCache::group_init`] |
//! | `func_800B5B04` | [`SharedEmitterCache::group_free`] |
//! | `func_800B5B40` | [`SharedEmitterCache::release_move_slots`] |
//! | `func_800B5B88` | [`SharedEmitterCache::reserve_move_slots`] |
//! | `func_800B5BE4` | [`SharedEmitterCache::move_slot_emitter`] |
//!
//! # Equivalence decisions
//!
//! - **Fixed capacities** (R-4.11). The cache has [`SHARED_SLOT_COUNT`] slots;
//!   a reservation with every slot taken returns [`SlotId::NONE`] (0), as the
//!   original does. The move group has [`MOVE_SLOT_COUNT`] entries.
//! - **Slot 0.** The number 0 is no slot, yet the original indexes the
//!   table's unused entry 0 with it: the groups release their forgotten
//!   entries, and asking for the emitter of slot 0 creates one there. A
//!   [`SlotId`] is therefore a number like the others, [`SlotId::NONE`]
//!   included.
//! - **The emitter of a released slot.** `func_800B58D4` frees the emitter
//!   but leaves its pointer in the slot, which is stale until the slot is
//!   reserved again (`func_800B5758` sets it to NULL). The port keeps the
//!   stale [`EmitterId`] likewise; nothing reads it for a slot that is not in
//!   use. Asking for the emitter of a slot that was released but not
//!   reserved again would use the stale pointer in the original and creates
//!   nothing; the port returns the stale id.
//! - **`sprite_id` is the particle capacity.** The decomp names the 10-bit
//!   field of a slot `sprite_id`, but its only reader hands it to
//!   `func_800B53A4` as the number of particles of the new emitter
//!   (category D of the report).
//! - **Bit fields.** `in_use`, `capacity` and a 21-bit remainder are one word
//!   filled from the top bit down. The remainder is kept
//!   ([`SharedEmitterSlot::remainder`]) so that the word is the original's.
//! - **The table** `D_8011A5C2` is initialised data (ROM content, R-1.10): it
//!   is a [`MoveSlotCapacities`] the caller reads from the ROM.
//! - **Overlays.** `func_800B5AD4` and `func_800B5B04` call the entry points
//!   of the sparkle overlay ([`CacheEnvironment`]).
//! - **Heap and delta time.** The emitters are owned by the manager; the
//!   frame time is an argument ([`EmitterManager::update`] has the same
//!   argument).
//! - **K&R functions.** `func_800B5BE4` has no `return`; its caller reads the
//!   result, which is `func_800B56D0`'s, so it is returned. `func_800B5AD4` and
//!   `func_800B5B04` are declared `int` without a `return`: nothing reads the
//!   value.

use bt_core::math::rng::Rng;

use super::manager::{EmitterId, EmitterManager};

/// The number of slots the cache holds (the table has an unused entry 0).
pub const SHARED_SLOT_COUNT: usize = 44;

/// The number of entries of the cache's table, with the unused entry 0.
const TABLE_LEN: usize = SHARED_SLOT_COUNT + 1;

/// The number of slots of the debris effect.
pub const DEBRIS_SLOT_COUNT: usize = 3;

/// The number of slots of the move states.
pub const MOVE_SLOT_COUNT: usize = 40;

/// The particle capacity of a debris emitter (the original passes `0x20`).
pub const DEBRIS_EMITTER_CAPACITY: i32 = 0x20;

/// The time an emitter stays when it is empty and stopped, in seconds.
pub const KEEPALIVE_SECONDS: f32 = 1.0;

/// The bits of the capacity field of a slot.
const CAPACITY_MASK: u16 = 0x3FF;

/// The number of a slot of the cache: the byte a caller keeps.
///
/// Every method that takes one panics for a number above
/// [`SHARED_SLOT_COUNT`] (the original reads past the table).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct SlotId(u8);

impl SlotId {
    /// No slot: a full cache's answer and a forgotten group entry. It still
    /// names the table's unused entry 0.
    pub const NONE: SlotId = SlotId(0);

    /// The slot with the number `number`.
    pub const fn from_number(number: u8) -> SlotId {
        SlotId(number)
    }

    /// The slot's number.
    pub const fn number(self) -> u8 {
        self.0
    }

    fn index(self) -> usize {
        usize::from(self.0)
    }
}

/// One slot of the cache (`{f32 keepalive, s32 emitter, u32 in_use : 1,
/// sprite_id : 10, unk_8 : 21}`).
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct SharedEmitterSlot {
    /// The seconds the emitter stays while it is empty and stopped.
    pub keepalive: f32,
    /// The emitter, if it exists (it is stale after a release).
    pub emitter: Option<EmitterId>,
    /// Whether the slot is reserved.
    pub in_use: bool,
    /// The number of particles the emitter gets (10 bits).
    pub capacity: u16,
    /// The 21 bits after the capacity, which nothing uses.
    pub remainder: u32,
}

/// The particle counts of the move states' emitters: the odd bytes of the
/// game's table `D_8011A5C2`, read from the ROM by the caller.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MoveSlotCapacities {
    /// One count per slot of the move group.
    pub capacities: [u8; MOVE_SLOT_COUNT],
}

/// What the cache asks of the sparkle overlay (`overlays/fx/sparkle.c`,
/// layer C).
pub trait CacheEnvironment {
    /// The overlay's entry point 2: the original's `_fxsparkle_entrypoint_2`.
    fn sparkle_init(&mut self);

    /// The overlay's entry point 3: the original's `_fxsparkle_entrypoint_3`.
    fn sparkle_free(&mut self);
}

/// The cache of shared emitters and the groups of slots.
#[derive(Debug, Clone, PartialEq)]
pub struct SharedEmitterCache {
    /// The slots, `[0]` unused.
    pub slots: [SharedEmitterSlot; TABLE_LEN],
    /// The slot whose emitter is being created, [`SlotId::NONE`] for none.
    pub creating_slot: SlotId,
    /// The slots of the debris effect.
    pub debris_slots: [SlotId; DEBRIS_SLOT_COUNT],
    /// The slots of the move states, `[0]` unused.
    pub move_slots: [SlotId; MOVE_SLOT_COUNT + 1],
}

impl Default for SharedEmitterCache {
    fn default() -> Self {
        SharedEmitterCache {
            slots: [SharedEmitterSlot::default(); TABLE_LEN],
            creating_slot: SlotId::NONE,
            debris_slots: [SlotId::NONE; DEBRIS_SLOT_COUNT],
            move_slots: [SlotId::NONE; MOVE_SLOT_COUNT + 1],
        }
    }
}

impl SharedEmitterCache {
    /// The state of the game's `.bss`: every slot free, every group empty.
    pub fn new() -> SharedEmitterCache {
        SharedEmitterCache::default()
    }

    /// The emitter of a slot: creates it first if the slot has none (an
    /// emitter with the slot's capacity that the manager does not free when
    /// it has run out), and rewinds the slot's keepalive to one second.
    #[doc(alias = "func_800B56D0")]
    pub fn emitter(
        &mut self,
        manager: &mut EmitterManager,
        slot: SlotId,
        rng: &mut Rng,
    ) -> EmitterId {
        let index = slot.index();
        if self.slots[index].emitter.is_none() {
            self.creating_slot = slot;
            let id = manager.add(i32::from(self.slots[index].capacity), rng);
            self.slots[index].emitter = Some(id);
            manager.keep_when_finished(id);
            self.creating_slot = SlotId::NONE;
        }
        self.slots[index].keepalive = KEEPALIVE_SECONDS;
        self.slots[index].emitter.expect("the slot has an emitter")
    }

    /// Reserves the first free slot for an emitter of `capacity` particles
    /// (10 bits); [`SlotId::NONE`] if every slot is taken.
    #[doc(alias = "func_800B5758")]
    pub fn reserve(&mut self, capacity: i32) -> SlotId {
        let free = self
            .slots
            .iter_mut()
            .enumerate()
            .skip(1)
            .find(|(_, slot)| !slot.in_use);
        let Some((index, slot)) = free else {
            return SlotId::NONE;
        };
        slot.in_use = true;
        slot.emitter = None;
        slot.capacity = (capacity as u16) & CAPACITY_MASK;
        SlotId(index as u8)
    }

    /// Releases every slot that is in use (and frees its emitter).
    #[doc(alias = "func_800B5824")]
    pub fn release_all_in_use(&mut self, manager: &mut EmitterManager) {
        for index in 1..TABLE_LEN {
            if self.slots[index].in_use {
                self.release(manager, SlotId(index as u8));
            }
        }
    }

    /// Clears the in-use flag of every slot without freeing the emitters.
    #[doc(alias = "func_800B5884")]
    pub fn clear_in_use_flags(&mut self) {
        for slot in &mut self.slots[1..] {
            slot.in_use = false;
        }
    }

    /// Releases one slot: frees its emitter if there is one and clears the
    /// in-use flag. The slot keeps the emitter's id.
    #[doc(alias = "func_800B58D4")]
    pub fn release(&mut self, manager: &mut EmitterManager, slot: SlotId) {
        let entry = &mut self.slots[slot.index()];
        if let Some(id) = entry.emitter {
            manager.remove(id);
        }
        entry.in_use = false;
    }

    /// The frame's update: counts the keepalive of every slot in use whose
    /// emitter has run out (no live particle, stopped) down by `delta`
    /// seconds and frees the emitter at zero.
    ///
    /// # Panics
    ///
    /// If a slot in use names an emitter the manager no longer has (freed by
    /// [`EmitterManager::free_all`] or [`EmitterManager::remove`] without
    /// [`SharedEmitterCache::clear_in_use_flags`] or
    /// [`SharedEmitterCache::free_all_emitters`] first): the original then
    /// reads the freed emitter. [`SharedEmitterCache::emitter`] returns such
    /// an id unread, as the original returns the pointer.
    #[doc(alias = "func_800B592C")]
    pub fn update(&mut self, manager: &mut EmitterManager, delta: f32) {
        for slot in &mut self.slots[1..] {
            if slot.in_use
                && let Some(id) = slot.emitter
            {
                let finished = manager
                    .get(id)
                    .expect("the emitter of a slot in use exists")
                    .is_finished();
                if finished {
                    slot.keepalive -= delta;
                    if slot.keepalive <= 0.0 {
                        manager.remove(id);
                        slot.emitter = None;
                    }
                }
            }
        }
    }

    /// Frees the emitter of every slot in use except the one that is being
    /// created.
    #[doc(alias = "func_800B59E0")]
    pub fn free_all_emitters(&mut self, manager: &mut EmitterManager) {
        let creating = self.creating_slot;
        for (index, slot) in self.slots.iter_mut().enumerate().skip(1) {
            if slot.in_use
                && let Some(id) = slot.emitter
                && index != creating.index()
            {
                manager.remove(id);
                slot.emitter = None;
            }
        }
    }

    /// The group initialisation: starts the sparkle overlay, releases the
    /// debris slots and the move slots.
    #[doc(alias = "func_800B5AD4")]
    pub fn group_init(
        &mut self,
        manager: &mut EmitterManager,
        environment: &mut impl CacheEnvironment,
    ) {
        environment.sparkle_init();
        self.release_debris_slots(manager);
        self.release_move_slots(manager);
    }

    /// The group teardown: reserves the move slots, stops the sparkle
    /// overlay and reserves the debris slots.
    #[doc(alias = "func_800B5B04")]
    pub fn group_free(
        &mut self,
        environment: &mut impl CacheEnvironment,
        table: &MoveSlotCapacities,
    ) {
        self.reserve_move_slots(table);
        environment.sparkle_free();
        self.reserve_debris_slots();
    }

    /// Reserves the three slots of the debris effect.
    #[doc(alias = "func_800B43E0")]
    pub fn reserve_debris_slots(&mut self) {
        for i in 0..DEBRIS_SLOT_COUNT {
            self.debris_slots[i] = self.reserve(DEBRIS_EMITTER_CAPACITY);
        }
    }

    /// Releases the three slots of the debris effect.
    #[doc(alias = "func_800B4428")]
    pub fn release_debris_slots(&mut self, manager: &mut EmitterManager) {
        for i in 0..DEBRIS_SLOT_COUNT {
            self.release(manager, self.debris_slots[i]);
        }
    }

    /// Releases the forty slots of the move states and forgets their numbers.
    #[doc(alias = "func_800B5B40")]
    pub fn release_move_slots(&mut self, manager: &mut EmitterManager) {
        for i in 1..=MOVE_SLOT_COUNT {
            self.release(manager, self.move_slots[i]);
            self.move_slots[i] = SlotId::NONE;
        }
    }

    /// Reserves the forty slots of the move states, with the capacities of
    /// the game's table.
    #[doc(alias = "func_800B5B88")]
    pub fn reserve_move_slots(&mut self, table: &MoveSlotCapacities) {
        for i in 1..=MOVE_SLOT_COUNT {
            self.move_slots[i] = self.reserve(i32::from(table.capacities[i - 1]));
        }
    }

    /// The emitter of the move group's slot `index` (1 to 40).
    #[doc(alias = "func_800B5BE4")]
    pub fn move_slot_emitter(
        &mut self,
        manager: &mut EmitterManager,
        index: usize,
        rng: &mut Rng,
    ) -> EmitterId {
        let slot = self.move_slots[index];
        self.emitter(manager, slot, rng)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Overlays {
        calls: Vec<&'static str>,
    }

    impl CacheEnvironment for Overlays {
        fn sparkle_init(&mut self) {
            self.calls.push("init");
        }

        fn sparkle_free(&mut self) {
            self.calls.push("free");
        }
    }

    #[test]
    fn slots_are_reserved_in_order_and_run_out_at_44() {
        let mut cache = SharedEmitterCache::new();
        for expected in 1..=SHARED_SLOT_COUNT {
            assert_eq!(cache.reserve(0x20).number(), expected as u8);
        }
        assert_eq!(cache.reserve(0x20), SlotId::NONE);
        let mut manager = EmitterManager::new();
        manager.create_list();
        cache.release(&mut manager, SlotId::from_number(5));
        assert_eq!(cache.reserve(0x20), SlotId::from_number(5));
    }

    #[test]
    fn the_capacity_has_ten_bits() {
        let mut cache = SharedEmitterCache::new();
        let slot = cache.reserve(0x401);
        assert_eq!(cache.slots[slot.index()].capacity, 1);
    }

    #[test]
    fn an_emitter_is_created_on_first_use_kept_and_freed_after_a_second() {
        let mut rng = Rng::new();
        let mut manager = EmitterManager::new();
        manager.create_list();
        let mut cache = SharedEmitterCache::new();
        let slot = cache.reserve(2);
        let id = cache.emitter(&mut manager, slot, &mut rng);
        assert!(!manager.get(id).unwrap().settings.free_when_finished);
        assert_eq!(manager.get(id).unwrap().particles.len(), 2);
        assert_eq!(cache.emitter(&mut manager, slot, &mut rng), id);
        // The emitter has run out (stopped, empty): the keepalive counts down.
        cache.update(&mut manager, 0.6);
        assert!(manager.get(id).is_some());
        cache.update(&mut manager, 0.6);
        assert!(manager.get(id).is_none());
        assert_eq!(cache.slots[slot.index()].emitter, None);
    }

    #[test]
    fn the_emitter_being_created_is_not_freed_by_free_all_emitters() {
        let mut rng = Rng::new();
        let mut manager = EmitterManager::new();
        manager.create_list();
        let mut cache = SharedEmitterCache::new();
        let (a, b) = (cache.reserve(1), cache.reserve(1));
        let (id_a, id_b) = (
            cache.emitter(&mut manager, a, &mut rng),
            cache.emitter(&mut manager, b, &mut rng),
        );
        cache.creating_slot = b;
        cache.free_all_emitters(&mut manager);
        assert!(manager.get(id_a).is_none());
        assert!(manager.get(id_b).is_some());
        assert_eq!(cache.slots[a.index()].emitter, None);
    }

    #[test]
    fn releasing_a_slot_frees_the_emitter_but_keeps_its_stale_id() {
        let mut rng = Rng::new();
        let mut manager = EmitterManager::new();
        manager.create_list();
        let mut cache = SharedEmitterCache::new();
        let slot = cache.reserve(1);
        let id = cache.emitter(&mut manager, slot, &mut rng);
        cache.release(&mut manager, slot);
        assert!(manager.get(id).is_none());
        assert_eq!(cache.slots[slot.index()].emitter, Some(id));
        assert!(!cache.slots[slot.index()].in_use);
    }

    #[test]
    fn the_groups_reserve_and_release_in_the_originals_order() {
        let mut manager = EmitterManager::new();
        manager.create_list();
        let mut cache = SharedEmitterCache::new();
        let table = MoveSlotCapacities {
            capacities: [9; MOVE_SLOT_COUNT],
        };
        let mut overlays = Overlays { calls: Vec::new() };
        cache.group_free(&mut overlays, &table);
        assert_eq!(overlays.calls, vec!["free"]);
        assert_eq!(cache.move_slots[1].number(), 1);
        assert_eq!(
            cache.move_slots[MOVE_SLOT_COUNT].number(),
            MOVE_SLOT_COUNT as u8
        );
        assert_eq!(cache.debris_slots.map(SlotId::number), [41, 42, 43]);
        assert_eq!(cache.slots[1].capacity, 9);
        assert_eq!(cache.slots[41].capacity, DEBRIS_EMITTER_CAPACITY as u16);
        cache.group_init(&mut manager, &mut overlays);
        assert_eq!(overlays.calls, vec!["free", "init"]);
        assert!(cache.move_slots.iter().all(|slot| *slot == SlotId::NONE));
        assert!(!cache.slots[1].in_use);
    }
}
