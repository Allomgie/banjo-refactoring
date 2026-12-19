//! Tests of the inventory: the clamp, the capacities, the HUD calls and the save section.

use super::inventory::*;
use crate::subsystems::progress::SaveDataWorld;
use crate::subsystems::ui::HudItem;

/// The HUD of item `0x40 + n` is counter `0x100 + n`.
fn inventory() -> Inventory {
    Inventory {
        counts: [0; ItemId::COUNT],
        capacities: [50; ItemId::COUNT],
        hud_items: std::array::from_fn(|n| HudItem(0x100 + n as u32)),
    }
}

#[derive(Debug, PartialEq)]
enum Call {
    Set(u32, i32, i32),
    Now(u32, i32),
    Show(u32, u32, u32),
}

#[derive(Default)]
struct World {
    inventory: Inventory,
    calls: Vec<Call>,
    section: Option<(usize, usize)>,
}

impl World {
    fn new() -> Self {
        World {
            inventory: inventory(),
            ..World::default()
        }
    }
}

impl InventoryState for World {
    fn inventory(&self) -> &Inventory {
        &self.inventory
    }
    fn inventory_mut(&mut self) -> &mut Inventory {
        &mut self.inventory
    }
}

impl InventoryServices for World {
    fn set_counter(&mut self, item: HudItem, value: i32, extra: i32) {
        self.calls.push(Call::Set(item.0, value, extra));
    }
    fn set_counter_now(&mut self, item: HudItem, value: i32) {
        self.calls.push(Call::Now(item.0, value));
    }
    fn show_counter(&mut self, item: HudItem, value: u32, extra: u32) {
        self.calls.push(Call::Show(item.0, value, extra));
    }
}

impl SaveDataWorld for World {
    fn save_section(&mut self, _save: &[u8], section: i32) -> Option<(usize, usize)> {
        assert_eq!(section, 4);
        self.section
    }
}

#[test]
fn adding_clamps_at_zero_and_the_cap() {
    let mut world = World::new();
    add_items(&mut world, 0x40, 49);
    add_items(&mut world, 0x40, 1);
    add_items(&mut world, 0x40, 1);
    assert_eq!(world.inventory.counts[0], 50);
    add_items(&mut world, 0x40, -51);
    add_items(&mut world, 0x40, -1);
    assert_eq!(world.inventory.counts[0], 0);
    assert_eq!(world.calls.len(), 5);
    assert_eq!(world.calls[2], Call::Set(0x100, 50, 0));
    assert_eq!(world.calls[4], Call::Set(0x100, 0, 0));
}

#[test]
fn the_infinite_capacity_counts_999() {
    let mut world = World::new();
    world.inventory.capacities[3] = ItemId::INFINITE;
    add_items(&mut world, 0x43, 1);
    assert_eq!(world.inventory.counts[3], 999);
    assert_eq!(world.inventory.count(0x43), 999);
    assert_eq!(world.inventory.capacity(0x43), 999);
    assert!(!world.inventory.has_no_items(0x43));
}

#[test]
fn the_default_capacity_is_fifty_and_does_not_clamp() {
    let mut inventory = inventory();
    inventory.capacities[1] = ItemId::DEFAULT_CAPACITY;
    assert_eq!(inventory.capacity(0x41), 50);
    inventory.store(1, 70);
    assert_eq!(inventory.counts[1], 70);
    inventory.store(1, -5);
    assert_eq!(inventory.counts[1], 0);
    assert!(inventory.has_no_items(0x41));
}

#[test]
fn setting_a_count_shows_or_sets_it() {
    let mut world = World::new();
    set_item_count(&mut world, 0x45, 60, true);
    set_item_count(&mut world, 0x45, 7, false);
    assert_eq!(
        world.calls,
        [Call::Show(0x105, 50, 50), Call::Now(0x105, 7)]
    );
}

#[test]
fn refreshing_stores_the_count_it_reads() {
    let mut world = World::new();
    world.inventory.capacities[2] = ItemId::INFINITE;
    refresh_item(&mut world, 0x42, 2);
    assert_eq!(world.calls, [Call::Show(0x102, 999, 0xFFFF_FFFE)]);
    refresh_all_items(&mut world);
    assert_eq!(world.calls.len(), 1 + ItemId::COUNT);
    assert_eq!(world.calls[3], Call::Now(0x102, 999));
}

#[test]
fn a_capacity_is_at_least_one_unless_infinite() {
    let mut world = World::new();
    world.inventory.counts[0] = 40;
    set_capacity(&mut world, 0x40, 0, 0);
    assert_eq!(world.inventory.capacities[0], 1);
    assert_eq!(world.inventory.counts[0], 1);
    set_capacity(&mut world, 0x40, -5, 1);
    assert_eq!(world.inventory.capacities[0], 1);
    set_capacity(&mut world, 0x40, 30, 1);
    assert_eq!(world.inventory.counts[0], 30);
    set_capacity(&mut world, 0x40, 20, 0);
    assert_eq!(world.inventory.counts[0], 20);
    set_capacity(&mut world, 0x40, -2, 0);
    assert_eq!(world.inventory.capacities[0], -2);
    assert_eq!(world.inventory.counts[0], 999);
}

#[test]
fn the_tables() {
    assert_eq!(base_capacity(0x40), 100);
    assert_eq!(base_capacity(0x45), 0);
    assert_eq!(base_capacity(0x47), 10);
    assert_eq!(item_for_actor(0x4D7), 0x51);
    assert_eq!(item_for_actor(1), 0);
    assert_eq!(inventory().hud_item(0x44), HudItem(0x104));
}

#[test]
#[should_panic(expected = "inventory: item outside 0x40..0x54")]
fn an_item_outside_the_table_panics() {
    inventory().count(0x55);
}

#[test]
fn the_save_section_round_trips() {
    let mut saved = inventory();
    saved.counts[0] = 0x0102;
    saved.counts[20] = -2;
    let mut bytes = [0u8; Inventory::SAVE_LEN];
    saved.write_save(&mut bytes);
    assert_eq!(bytes[..2], [1, 2]);
    assert_eq!(bytes[40..], [0xFF, 0xFE]);
    let mut loaded = inventory();
    loaded.counts = [9; ItemId::COUNT];
    loaded.read_save(&bytes);
    assert_eq!(loaded.counts, saved.counts);
    // A short section sets the first counts only; a long one stops at 21.
    loaded.read_save(&bytes[..3]);
    assert_eq!(loaded.counts[0], 0x0102);
    assert_eq!(loaded.counts[20], 0);
    let long = [0u8; 44];
    loaded.counts = [9; ItemId::COUNT];
    loaded.read_save(&long);
    assert_eq!(loaded.counts, [0; ItemId::COUNT]);
}

#[test]
fn a_saved_count_is_read_from_the_section() {
    let mut world = World::new();
    let mut save = [0u8; 64];
    save[10 + 2 * 3] = 0x12;
    save[10 + 2 * 3 + 1] = 0x34;
    world.section = Some((10, 42));
    assert_eq!(saved_item_count(&mut world, &save, 0x43), Some(0x1234));
    assert_eq!(saved_item_count(&mut world, &save, 0x40 + 21), Some(0));
    assert_eq!(saved_item_count(&mut world, &save, 0x40 + 22), None);
    world.section = None;
    assert_eq!(saved_item_count(&mut world, &save, 0x43), None);
}

#[test]
fn the_item_constants_are_the_originals_numbers() {
    let named = [
        (ItemId::BLUE_EGGS, 0x40),
        (ItemId::FIRE_EGGS, 0x41),
        (ItemId::ICE_EGGS, 0x42),
        (ItemId::GRENADE_EGGS, 0x43),
        (ItemId::CLOCKWORK_EGGS, 0x44),
        (ItemId::RED_FEATHERS, 0x46),
        (ItemId::GOLD_FEATHERS, 0x47),
        (ItemId::GLOWBOS, 0x48),
        (ItemId::EMPTY_HONEYCOMBS, 0x49),
        (ItemId::CHEATO_PAGES, 0x4A),
        (ItemId::BURGERS, 0x4B),
        (ItemId::FRIES, 0x4C),
        (ItemId::BIG_TOP_TICKETS, 0x4D),
        (ItemId::DOUBLOONS, 0x4E),
        (ItemId::BEANS, 0x50),
        (ItemId::FISH, 0x51),
        (ItemId::SECRET_EGGS, 0x52),
        (ItemId::ICE_KEY, 0x53),
        (ItemId::MEGA_GLOWBOS, 0x54),
    ];
    for (item, number) in named {
        assert_eq!(item.0, number);
    }
    assert_eq!(
        ItemId::EGGS.map(|egg| egg.0),
        [0x40, 0x41, 0x42, 0x43, 0x44]
    );
    assert_eq!(ItemId::items(), 0x40..=0x54);
}

#[test]
fn a_capacity_of_one_stays_one() {
    let mut world = World::new();
    set_capacity(&mut world, 0x40, 1, 0);
    assert_eq!(world.inventory.capacities[0], 1);
    set_capacity(&mut world, 0x40, 2, 0);
    assert_eq!(world.inventory.capacities[0], 2);
    set_capacity(&mut world, 0x40, 0, 0);
    assert_eq!(world.inventory.capacities[0], 1);
}
