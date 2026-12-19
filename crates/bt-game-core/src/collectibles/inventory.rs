//! The inventory: the counters of the 21 items `0x40..=0x54` (eggs, feathers,
//! Glowbos, ...), their capacities and their HUD counters (`core2/1EAAD80.c`,
//! plan `5a/g5/collectibles_inventory.md`).
//!
//! Each item has a count and a capacity: `-2` is infinite (shown and counted
//! as 999), `-1` the default cap of 50, anything else the cap itself. Storing
//! a count clamps it to `0..=capacity`; the functions that change a count
//! refresh the item's HUD counter.
//!
//! # Equivalence decisions
//!
//! - **\[D\] Plain counts.** The original keeps the counts XORed with words of
//!   its own code, on a heap block it moves between the heap's sides every 512
//!   frames (anti-cheat). Neither is game state: [`Inventory`] holds plain
//!   values, and the four heap functions (`func_800D1510`, `D154C`, `D15CC`,
//!   `D1604`) are replaced by the language's allocation. The oracle's adapter
//!   applies the XOR.
//! - **\[D\] The four fixed-delta forms** `func_800D1804`, `D1824` and `D1844`
//!   are [`add_items`] with -1, 0 and 1.
//! - **\[E\]** An item outside `0x40..=0x54` makes the original read and write
//!   beside its arrays; the port panics (glitch candidate, DEVIATIONS N-1).
//! - **\[D\]** `func_800D1960` calls `func_800D16C4` without its argument (the
//!   register still holds the item).
//! - **\[E\]** `func_800D1F34` reads one halfword past the section for the item
//!   just past it; kept (the save image is the caller's slice).

use crate::subsystems::progress::SaveDataWorld;
use crate::subsystems::ui::HudItem;
use std::ops::RangeInclusive;

/// An item the counters count (`0x40..=0x54`): the eggs, the feathers, the
/// collectibles that have a HUD counter.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ItemId(pub i32);

impl ItemId {
    pub const BLUE_EGGS: ItemId = ItemId(0x40);
    pub const FIRE_EGGS: ItemId = ItemId(0x41);
    pub const ICE_EGGS: ItemId = ItemId(0x42);
    pub const GRENADE_EGGS: ItemId = ItemId(0x43);
    pub const CLOCKWORK_EGGS: ItemId = ItemId(0x44);
    pub const RED_FEATHERS: ItemId = ItemId(0x46);
    pub const GOLD_FEATHERS: ItemId = ItemId(0x47);
    pub const GLOWBOS: ItemId = ItemId(0x48);
    pub const EMPTY_HONEYCOMBS: ItemId = ItemId(0x49);
    pub const CHEATO_PAGES: ItemId = ItemId(0x4A);
    pub const BURGERS: ItemId = ItemId(0x4B);
    pub const FRIES: ItemId = ItemId(0x4C);
    pub const BIG_TOP_TICKETS: ItemId = ItemId(0x4D);
    pub const DOUBLOONS: ItemId = ItemId(0x4E);
    pub const BEANS: ItemId = ItemId(0x50);
    pub const FISH: ItemId = ItemId(0x51);
    pub const SECRET_EGGS: ItemId = ItemId(0x52);
    pub const ICE_KEY: ItemId = ItemId(0x53);
    pub const MEGA_GLOWBOS: ItemId = ItemId(0x54);

    /// The five egg items.
    pub const EGGS: [ItemId; 5] = [
        Self::BLUE_EGGS,
        Self::FIRE_EGGS,
        Self::ICE_EGGS,
        Self::GRENADE_EGGS,
        Self::CLOCKWORK_EGGS,
    ];

    /// The first item of the table.
    pub const FIRST: i32 = 0x40;
    /// How many items the table holds.
    pub const COUNT: usize = 21;
    /// What an item's count shows and counts as when its capacity is infinite.
    pub const INFINITE_COUNT: i32 = 999;
    /// The capacity that stands for "infinite".
    pub const INFINITE: i16 = -2;
    /// The capacity that stands for "the default cap".
    pub const DEFAULT_CAPACITY: i16 = -1;
    /// The cap that capacity -1 means.
    pub const DEFAULT_CAP: i32 = 50;

    /// The items of the table.
    pub const fn items() -> RangeInclusive<i32> {
        Self::FIRST..=Self::FIRST + Self::COUNT as i32 - 1
    }
}

/// The inventory's state: the counts, the capacities and the HUD counter of
/// each item (the last is ROM content, read by `bt_game`'s loader).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Inventory {
    /// `D_8012B250.counts`: the counts, plain (O10).
    pub counts: [i16; ItemId::COUNT],
    /// `D_8011AF52`: the capacities (-2 infinite, -1 the default cap); the
    /// ROM's values until `func_800D1960` changes one.
    pub capacities: [i16; ItemId::COUNT],
    /// `D_8011AF50`: the HUD counter of each item.
    pub hud_items: [HudItem; ItemId::COUNT],
}

impl Inventory {
    /// The index of an item (`func_800D16C4`).
    ///
    /// # Panics
    ///
    /// "inventory: item outside 0x40..0x54" (the original reads and writes
    /// beside its arrays).
    #[doc(alias = "func_800D16C4")]
    pub fn slot(item: i32) -> usize {
        usize::try_from(item - ItemId::FIRST)
            .ok()
            .filter(|&slot| slot < ItemId::COUNT)
            .expect("inventory: item outside 0x40..0x54")
    }

    /// Sets every count to 0 (`func_800D1490`; the original sets each masked
    /// count to its key, which is a plain 0).
    #[doc(alias = "func_800D1490")]
    pub fn reset(&mut self) {
        self.counts = [0; ItemId::COUNT];
    }

    /// Stores a count in a slot, clamped to `0..=capacity`; an infinite
    /// capacity stores 999 (`func_800D16CC`). A negative capacity other than
    /// -2 (the default cap) does not clamp from above.
    #[doc(alias = "func_800D16CC")]
    pub fn store(&mut self, slot: usize, value: i32) {
        let capacity = self.capacities[slot];
        self.counts[slot] = if capacity == ItemId::INFINITE {
            ItemId::INFINITE_COUNT as i16
        } else {
            let value = value.max(0);
            (if capacity >= 0 {
                value.min(i32::from(capacity))
            } else {
                value
            }) as i16
        };
    }

    /// How many of an item the player has: 999 if its capacity is infinite
    /// (`func_800D1A04`).
    #[doc(alias = "func_800D1A04")]
    pub fn count(&self, item: i32) -> i32 {
        let slot = Self::slot(item);
        if self.capacities[slot] == ItemId::INFINITE {
            ItemId::INFINITE_COUNT
        } else {
            i32::from(self.counts[slot])
        }
    }

    /// The most of an item the player can hold: 999 if infinite, 50 for the
    /// default cap, else the capacity (`func_800D1A6C`).
    #[doc(alias = "func_800D1A6C")]
    pub fn capacity(&self, item: i32) -> i32 {
        match self.capacities[Self::slot(item)] {
            ItemId::INFINITE => ItemId::INFINITE_COUNT,
            ItemId::DEFAULT_CAPACITY => ItemId::DEFAULT_CAP,
            capacity => i32::from(capacity),
        }
    }

    /// Whether the player has none of an item (`func_800D1C38`).
    #[doc(alias = "func_800D1C38")]
    pub fn has_no_items(&self, item: i32) -> bool {
        self.count(item) == 0
    }

    /// The HUD counter of an item (`func_800D1C5C`).
    #[doc(alias = "func_800D1C5C")]
    pub fn hud_item(&self, item: i32) -> HudItem {
        self.hud_items[Self::slot(item)]
    }

    /// The bytes of the inventory's save section: 21 halfwords
    /// (`func_800D1C70`).
    #[doc(alias = "func_800D1C70")]
    pub const SAVE_LEN: usize = 2 * ItemId::COUNT;

    /// Reads the counts from a save section, big-endian; a short section sets
    /// the first counts only, the others are 0 (`func_800D1C78`). The counts
    /// are taken as saved, with no clamp.
    #[doc(alias = "func_800D1C78")]
    pub fn read_save(&mut self, data: &[u8]) {
        self.reset();
        for (count, bytes) in self.counts.iter_mut().zip(data.chunks_exact(2)) {
            *count = i16::from_be_bytes([bytes[0], bytes[1]]);
        }
    }

    /// Writes the counts into a save section, big-endian (`func_800D1DFC`).
    ///
    /// # Panics
    ///
    /// If `data` is shorter than [`Self::SAVE_LEN`].
    #[doc(alias = "func_800D1DFC")]
    pub fn write_save(&self, data: &mut [u8]) {
        for (at, count) in self.counts.iter().enumerate() {
            data[2 * at..2 * at + 2].copy_from_slice(&count.to_be_bytes());
        }
    }
}

/// The item a pickup's actor stands for, 0 for none (`func_800D1B34`).
#[doc(alias = "func_800D1B34")]
pub const fn item_for_actor(actor_id: i32) -> i32 {
    match actor_id {
        0x29F => 0x48,
        0x523 => 0x54,
        0x1D9 => 0x4F,
        0x3CA => 0x4B,
        0x3CB => 0x4C,
        0x40D | 0x481 => 0x50,
        0x4E2 => 0x4D,
        0x4E3 => 0x4A,
        0x4E4 => 0x4E,
        0x4BA | 0x4D7 => 0x51,
        0x515 | 0x516 => 0x52,
        0x4B7 => 0x49,
        _ => 0,
    }
}

/// The cap an item starts with when the player first gets it
/// (`func_800D1ACC`); 0 for an item without one.
#[doc(alias = "func_800D1ACC")]
pub const fn base_capacity(item: i32) -> i32 {
    match item - ItemId::FIRST {
        0 | 6 => 100,
        1 | 2 => 50,
        3 => 25,
        4 | 7 => 10,
        _ => 0,
    }
}

/// What the inventory asks of the rest of the game, one method per original
/// callee that the oracle replaces by a stub (R-reach). `bt_game` forwards
/// them to the HUD and the save reader.
pub trait InventoryServices: InventoryState + Sized {
    /// `func_800D24E8`: sets the counter's target and its second number.
    fn set_counter(&mut self, item: HudItem, value: i32, extra: i32);
    /// `func_800D2770`: sets the counter at once.
    fn set_counter_now(&mut self, item: HudItem, value: i32);
    /// `func_800D2498`: shows the counter with its cap.
    fn show_counter(&mut self, item: HudItem, value: u32, extra: u32);
}

/// The inventory's state, as the world holds it (4b's module pattern).
pub trait InventoryState {
    /// The inventory.
    fn inventory(&self) -> &Inventory;
    /// The inventory, to change.
    fn inventory_mut(&mut self) -> &mut Inventory;
}

/// Refreshes the HUD counter of every item to its count (`func_800D162C`).
#[doc(alias = "func_800D162C")]
pub fn refresh_all_items<W: InventoryServices>(world: &mut W) {
    let inventory = *world.inventory();
    for (hud, count) in inventory.hud_items.into_iter().zip(inventory.counts) {
        world.set_counter_now(hud, i32::from(count));
    }
}

/// Adds to an item's count (`delta` may be negative; 0 only refreshes the
/// HUD) and shows the new count (`func_800D175C`; `func_800D1804`,
/// `D1824` and `D1844` are the calls with -1, 0 and 1).
#[doc(alias = "func_800D175C")]
#[doc(alias = "func_800D1804")]
#[doc(alias = "func_800D1824")]
#[doc(alias = "func_800D1844")]
pub fn add_items<W: InventoryServices>(world: &mut W, item: i32, delta: i32) {
    let slot = Inventory::slot(item);
    let inventory = world.inventory_mut();
    inventory.store(slot, i32::from(inventory.counts[slot]) + delta);
    let (hud, count) = (inventory.hud_items[slot], inventory.counts[slot]);
    world.set_counter(hud, i32::from(count), 0);
}

/// Sets an item's count and shows it: with `show`, with its cap on the
/// counter, else at once (`func_800D1864`).
#[doc(alias = "func_800D1864")]
pub fn set_item_count<W: InventoryServices>(world: &mut W, item: i32, count: u32, show: bool) {
    let slot = Inventory::slot(item);
    let inventory = world.inventory_mut();
    inventory.store(slot, count as i32);
    let (hud, count, capacity) = (
        inventory.hud_items[slot],
        inventory.counts[slot],
        inventory.capacities[slot],
    );
    if show {
        world.show_counter(hud, i32::from(count) as u32, i32::from(capacity) as u32);
    } else {
        world.set_counter_now(hud, i32::from(count));
    }
}

/// Stores an item's count again, as it reads (999 if infinite), and shows
/// it as `show` says (`func_800D192C`).
#[doc(alias = "func_800D192C")]
pub fn refresh_item<W: InventoryServices>(world: &mut W, item: i32, show: i32) {
    let count = world.inventory().count(item);
    set_item_count(world, item, count as u32, show != 0);
}

/// Sets an item's capacity (at least 1 unless -2) and stores its count
/// again: the new capacity if `fill` is not 0, else the count it had
/// (`func_800D1960`).
#[doc(alias = "func_800D1960")]
pub fn set_capacity<W: InventoryServices>(world: &mut W, item: i32, capacity: i32, fill: i32) {
    let slot = Inventory::slot(item);
    let capacity = if capacity > 0 || capacity == i32::from(ItemId::INFINITE) {
        capacity
    } else {
        1
    };
    let inventory = world.inventory_mut();
    inventory.capacities[slot] = capacity as i16;
    let count = if fill != 0 {
        inventory.capacity(item)
    } else {
        i32::from(inventory.counts[slot])
    };
    inventory.store(slot, count);
}

/// The count of an item in a save image, `None` if the image has no
/// inventory section or the item lies past it (`func_800D1F34`).
#[doc(alias = "func_800D1F34")]
pub fn saved_item_count<W: SaveDataWorld>(world: &mut W, save: &[u8], item: i32) -> Option<u16> {
    let (offset, len) = world.save_section(save, 4)?;
    let slot = item - ItemId::FIRST;
    if slot > (len >> 1) as i32 {
        return None;
    }
    let at = offset.wrapping_add_signed(2 * slot as isize);
    Some(u16::from_be_bytes([save[at], save[at + 1]]))
}
