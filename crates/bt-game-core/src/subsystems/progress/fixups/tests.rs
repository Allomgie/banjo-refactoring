use super::*;
use std::collections::BTreeSet;

#[derive(Debug, PartialEq)]
enum Call {
    Flag(u16),
    SetFlag(u16),
    Page(i32, i32),
    Collected(i32),
    Collect(i32),
    Found(i32),
    Total(i32),
    Item(i32, u32, bool),
}

#[derive(Default)]
struct World {
    flags: BTreeSet<u16>,
    page: bool,
    collected: BTreeSet<i32>,
    /// Per colour: found and total.
    jinjos: [(i32, i32); 9],
    log: Vec<Call>,
}

impl FixupServices for World {
    fn progress_flag(&mut self, flag: GameFlag) -> bool {
        self.log.push(Call::Flag(flag.0));
        self.flags.contains(&flag.0)
    }
    fn set_progress_flag(&mut self, flag: GameFlag) {
        self.log.push(Call::SetFlag(flag.0));
        self.flags.insert(flag.0);
    }
    fn cheato_page_spawned(&mut self, level: i32, page: i32) -> bool {
        self.log.push(Call::Page(level, page));
        self.page
    }
    fn jiggy_collected(&mut self, jiggy: i32) -> bool {
        self.log.push(Call::Collected(jiggy));
        self.collected.contains(&jiggy)
    }
    fn collect_jiggy(&mut self, jiggy: i32) {
        self.log.push(Call::Collect(jiggy));
        self.collected.insert(jiggy);
    }
    fn jinjos_found(&mut self, colour: i32) -> i32 {
        self.log.push(Call::Found(colour));
        self.jinjos[colour as usize].0
    }
    fn jinjos_total(&mut self, colour: i32) -> i32 {
        self.log.push(Call::Total(colour));
        self.jinjos[colour as usize].1
    }
    fn set_item_count(&mut self, item: i32, count: u32, show: bool) {
        self.log.push(Call::Item(item, count, show));
    }
}

#[test]
fn a_fresh_game_only_reads_and_zeroes_the_two_items() {
    let mut world = World::default();
    on_game_start(&mut world);
    assert_eq!(
        world.log,
        [
            Call::Flag(0x066),
            Call::Page(4, 4),
            Call::Flag(0x4FC),
            Call::Flag(0x4FF),
            Call::Flag(0x327),
            Call::Item(0x4B, 0, false),
            Call::Item(0x4C, 0, false),
        ]
    );
}

#[test]
fn canary_mary_freed_makes_her_ready_and_her_page_puts_her_in_the_land() {
    let mut world = World::default();
    world.flags.insert(0x066);
    canary_mary_flags(&mut world);
    assert_eq!(world.flags, BTreeSet::from([0x066, 0x507]));
    let mut world = World {
        page: true,
        ..World::default()
    };
    canary_mary_flags(&mut world);
    assert_eq!(world.flags, BTreeSet::from([0x504]));
}

#[test]
fn the_follow_up_flags_each_set_their_own() {
    let mut world = World::default();
    world.flags.insert(0x4FC);
    follow_up_flags(&mut world);
    assert_eq!(world.flags, BTreeSet::from([0x4FC, 0x4FD]));
    let mut world = World::default();
    world.flags.insert(0x4FF);
    follow_up_flags(&mut world);
    assert_eq!(world.flags, BTreeSet::from([0x4FF, 0x500]));
}

#[test]
fn dippy_gets_his_jiggy_only_when_watered_and_missing() {
    let mut world = World::default();
    dippy_jiggy(&mut world);
    assert!(world.collected.is_empty());
    assert_eq!(world.log, [Call::Flag(0x327)]);
    world.flags.insert(0x327);
    dippy_jiggy(&mut world);
    assert_eq!(world.collected, BTreeSet::from([0x2A]));
    world.log.clear();
    dippy_jiggy(&mut world);
    assert_eq!(world.log, [Call::Flag(0x327), Call::Collected(0x2A)]);
}

#[test]
fn a_family_whose_jinjos_are_all_found_gets_its_jiggy() {
    let mut world = World {
        jinjos: [(1, 2); 9],
        ..World::default()
    };
    world.jinjos[0] = (2, 2);
    world.jinjos[8] = (0, 0);
    award_jinjo_family_jiggies(&mut world);
    assert_eq!(world.collected, BTreeSet::from([0x51, 0x59]));
}

#[test]
fn a_family_jiggy_already_held_is_not_collected_again() {
    let mut world = World::default();
    world.collected.insert(0x53);
    world.jinjos[2] = (3, 3);
    world.jinjos[3] = (4, 4);
    award_jinjo_family_jiggies(&mut world);
    assert!(!world.log.contains(&Call::Collect(0x53)));
    assert!(world.log.contains(&Call::Collect(0x54)));
    assert_eq!(
        world.log[..2],
        [Call::Found(0), Call::Total(0)],
        "found is asked before the total"
    );
}
