use super::*;
use std::collections::BTreeMap;

/// A made-up table: row `i` costs `3 * i + 1` jiggies; the hidden cutscene value of row `i` is the packed offset `4 * i`.
fn table() -> WorldTable {
    WorldTable {
        rows: (0..11u8)
            .map(|i| WorldRow {
                cost: 3 * i + 1,
                cutscene: HiddenRomValue(4 * u32::from(i)),
                ..WorldRow::default()
            })
            .collect(),
    }
}

/// A made-up ROM: the word at offset `o` (aligned) is `o` in both halves plus one in the high half.
struct Rom {
    words: std::cell::RefCell<Vec<u32>>,
}

impl RomSource for Rom {
    fn read(&self, _: u32, _: &mut [u8]) {
        unreachable!("only words are read")
    }
    fn read_word(&self, offset: u32) -> u32 {
        self.words.borrow_mut().push(offset);
        ((offset + 1) << 16) | (offset & 0xFFFF)
    }
}

#[derive(Debug, PartialEq)]
enum Call {
    Flag(u16),
    SetFlag(u16),
    Counter(u16, i32),
    Collected(i32),
    Start(i32, i32),
    Keeping(i32, Option<i32>, Option<i32>),
    Runs(i32),
}

struct World {
    table: WorldTable,
    rom: Rom,
    flags: BTreeMap<u16, bool>,
    opened: i32,
    jiggies: i32,
    running: bool,
    log: Vec<Call>,
}

impl World {
    fn new() -> World {
        World {
            table: table(),
            rom: Rom {
                words: Default::default(),
            },
            flags: BTreeMap::new(),
            opened: 0,
            jiggies: 0,
            running: false,
            log: Vec::new(),
        }
    }
}

impl WorldUnlockServices for World {
    fn world_table(&self) -> &WorldTable {
        &self.table
    }
    fn rom_source(&self) -> &dyn RomSource {
        &self.rom
    }
    fn progress_flag(&mut self, flag: GameFlag) -> bool {
        self.log.push(Call::Flag(flag.0));
        self.flags.get(&flag.0).copied().unwrap_or(false)
    }
    fn set_progress_flag(&mut self, flag: GameFlag) {
        self.log.push(Call::SetFlag(flag.0));
        self.flags.insert(flag.0, true);
    }
    fn progress_counter(&mut self, first: GameFlag, bits: i32) -> i32 {
        self.log.push(Call::Counter(first.0, bits));
        self.opened
    }
    fn collected_count(&mut self, category: i32) -> i32 {
        self.log.push(Call::Collected(category));
        self.jiggies
    }
    fn start_cutscene(&mut self, map: i32, cutscene: i32) {
        self.log.push(Call::Start(map, cutscene));
    }
    fn start_cutscene_keeping_music(
        &mut self,
        map: i32,
        return_map: Option<i32>,
        cutscene: Option<i32>,
    ) {
        self.log.push(Call::Keeping(map, return_map, cutscene));
    }
    fn cutscene_runs(&mut self, cutscene: i32) -> bool {
        self.log.push(Call::Runs(cutscene));
        self.running
    }
}

#[test]
fn a_hidden_value_with_an_aligned_low_offset_reads_the_low_half() {
    let rom = Rom {
        words: Default::default(),
    };
    assert_eq!(HiddenRomValue(0x100).read(&rom), 0x100 + 0xA0);
    assert_eq!(*rom.words.borrow(), [0x100]);
}

#[test]
fn a_hidden_value_with_bit_one_reads_the_high_half_of_the_aligned_word() {
    let rom = Rom {
        words: Default::default(),
    };
    assert_eq!(HiddenRomValue(0x102).read(&rom), 0x101 + 0xA0);
    assert_eq!(*rom.words.borrow(), [0x100]);
}

#[test]
fn a_second_offset_adds_its_halfword() {
    let rom = Rom {
        words: Default::default(),
    };
    assert_eq!(HiddenRomValue(0x0008_0100).read(&rom), 0x100 + 0x8 + 0xA0);
    assert_eq!(*rom.words.borrow(), [0x100, 0x8]);
    rom.words.borrow_mut().clear();
    assert_eq!(HiddenRomValue(0x000A_0102).read(&rom), 0x101 + 9 + 0xA0);
    assert_eq!(*rom.words.borrow(), [0x100, 0x8]);
}

#[test]
fn an_odd_low_offset_without_bit_one_reads_at_the_offset_itself() {
    let rom = Rom {
        words: Default::default(),
    };
    HiddenRomValue(0x101).read(&rom);
    assert_eq!(*rom.words.borrow(), [0x101]);
}

#[test]
fn the_row_of_a_world_and_the_beyond() {
    assert_eq!(table().row(WorldIndex(3)).cost, 10);
    assert_eq!(table().row(WorldIndex(10)).cost, 31);
}

#[test]
#[should_panic(expected = "world beyond the world table")]
fn a_world_beside_the_table_panics() {
    table().row(WorldIndex(11));
}

#[test]
fn the_opened_count_is_the_four_bit_counter_of_flag_35c() {
    let mut world = World::new();
    world.opened = 7;
    assert_eq!(opened_worlds(&mut world), 7);
    assert_eq!(world.log, [Call::Counter(0x35C, 4)]);
}

#[test]
fn the_first_opening_keeps_the_music_and_sets_the_flag() {
    let mut world = World::new();
    play_opening_cutscene(&mut world, WorldIndex(2), false);
    assert_eq!(
        world.log,
        [
            Call::Flag(0x58A),
            Call::SetFlag(0x58A),
            Call::Keeping(8 + 0xA0, Some(0x151), Some(0x7A + 2)),
        ]
    );
}

#[test]
fn the_short_opening_before_the_first_plays_a_fixed_cutscene() {
    let mut world = World::new();
    play_opening_cutscene(&mut world, WorldIndex(2), true);
    assert_eq!(world.log, [Call::Flag(0x58A), Call::Start(0x14F, 0x67)]);
    assert!(world.rom.words.borrow().is_empty());
}

#[test]
fn after_the_first_opening_every_world_plays_its_own_plain_opening() {
    for short in [false, true] {
        let mut world = World::new();
        world.flags.insert(0x58A, true);
        play_opening_cutscene(&mut world, WorldIndex(5), short);
        assert_eq!(
            world.log,
            [Call::Flag(0x58A), Call::Start(20 + 0xA0, 0x7A + 5)]
        );
    }
}

#[test]
#[should_panic(expected = "world beyond the world table")]
fn an_opening_beside_the_table_panics() {
    play_opening_cutscene(&mut World::new(), WorldIndex(11), false);
}

#[test]
fn the_jiggies_needed_are_the_next_cost_less_the_held() {
    let mut world = World::new();
    world.opened = 2;
    world.jiggies = 4;
    assert_eq!(jiggies_needed(&mut world), 3);
    assert_eq!(world.log, [Call::Counter(0x35C, 4), Call::Collected(1)]);
    world.jiggies = 7;
    assert_eq!(jiggies_needed(&mut world), 0);
    world.jiggies = 100;
    assert_eq!(jiggies_needed(&mut world), 0);
}

#[test]
fn every_world_open_needs_nothing_and_asks_no_jiggies() {
    let mut world = World::new();
    world.opened = 11;
    world.jiggies = 1;
    assert_eq!(jiggies_needed(&mut world), 0);
    assert_eq!(enough_jiggies(&mut world), None);
    assert!(!world.log.contains(&Call::Collected(1)));
}

#[test]
fn enough_jiggies_holds_at_equality() {
    let mut world = World::new();
    world.opened = 2;
    world.jiggies = 7;
    assert_eq!(enough_jiggies(&mut world), Some(true));
    world.jiggies = 6;
    assert_eq!(enough_jiggies(&mut world), Some(false));
    world.jiggies = 8;
    assert_eq!(enough_jiggies(&mut world), Some(true));
}

#[test]
#[should_panic(expected = "world beyond the world table")]
fn a_crafted_opened_count_beside_the_table_panics_in_the_needed_count() {
    let mut world = World::new();
    world.opened = 12;
    jiggies_needed(&mut world);
}

#[test]
#[should_panic(expected = "world beyond the world table")]
fn a_crafted_opened_count_beside_the_table_panics_in_the_check() {
    let mut world = World::new();
    world.opened = 15;
    enough_jiggies(&mut world);
}

#[test]
fn an_entrance_may_open_when_its_cutscene_is_idle_the_world_opened_and_its_flag_clear() {
    let mut world = World::new();
    world.opened = 4;
    assert!(entrance_may_open(&mut world, WorldIndex(3)));
    assert_eq!(
        world.log,
        [
            Call::Runs(0x7A + 3),
            Call::Counter(0x35C, 4),
            Call::Flag(0x392 + 3)
        ]
    );
}

#[test]
fn an_entrance_stops_at_the_first_reason_it_cannot_open() {
    let mut world = World::new();
    world.opened = 4;
    world.running = true;
    assert!(!entrance_may_open(&mut world, WorldIndex(3)));
    assert_eq!(world.log, [Call::Runs(0x7A + 3)]);

    let mut world = World::new();
    world.opened = 3;
    assert!(!entrance_may_open(&mut world, WorldIndex(3)));
    assert_eq!(world.log.len(), 2);

    let mut world = World::new();
    world.opened = 4;
    world.flags.insert(0x392 + 3, true);
    assert!(!entrance_may_open(&mut world, WorldIndex(3)));
}
