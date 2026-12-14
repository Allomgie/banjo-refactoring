use super::*;

/// A made-up table: row `i` is flag `10 + i`, dialog `100 + i`.
fn texts() -> FirstTimeTexts {
    FirstTimeTexts {
        rows: (0..4)
            .map(|i| FirstTimeText {
                flag: 10 + i,
                dialog: 100 + i,
            })
            .collect(),
    }
}

#[derive(Debug, PartialEq)]
enum Call {
    Flag(u16),
    SetFlag(u16),
    Start(i16, i32),
}

struct World {
    texts: FirstTimeTexts,
    set: Vec<u16>,
    /// Whether `func_800C05B8` starts the dialog.
    starts: bool,
    log: Vec<Call>,
}

impl World {
    fn new() -> World {
        World {
            texts: texts(),
            set: Vec::new(),
            starts: true,
            log: Vec::new(),
        }
    }
}

impl FirstTimeWorld for World {
    fn first_time_texts(&self) -> &FirstTimeTexts {
        &self.texts
    }
    fn progress_flag(&mut self, flag: GameFlag) -> bool {
        self.log.push(Call::Flag(flag.0));
        self.set.contains(&flag.0)
    }
    fn set_progress_flag(&mut self, flag: GameFlag) {
        self.log.push(Call::SetFlag(flag.0));
        self.set.push(flag.0);
    }
    fn start_plain_dialog(&mut self, dialog: i16, options: i32) -> bool {
        self.log.push(Call::Start(dialog, options));
        self.starts
    }
}

#[test]
fn find_answers_the_first_row_of_the_flag() {
    let mut table = texts();
    table.rows.push(FirstTimeText {
        flag: 11,
        dialog: 999,
    });
    assert_eq!(
        table.find(GameFlag(11)),
        Some(&FirstTimeText {
            flag: 11,
            dialog: 101
        })
    );
    assert_eq!(table.find(GameFlag(13)).map(|row| row.dialog), Some(103));
    assert_eq!(table.find(GameFlag(10)).map(|row| row.dialog), Some(100));
}

#[test]
fn find_answers_none_beside_the_table() {
    assert_eq!(texts().find(GameFlag(9)), None);
    assert_eq!(texts().find(GameFlag(14)), None);
    assert_eq!(FirstTimeTexts::default().find(GameFlag(0)), None);
}

#[test]
fn a_flag_that_is_set_shows_nothing() {
    let mut world = World::new();
    world.set.push(11);
    assert!(!show_first_time_text(&mut world, GameFlag(11), 4));
    assert_eq!(world.log, [Call::Flag(11)]);
}

#[test]
fn a_flag_without_a_text_shows_nothing_and_stays_clear() {
    let mut world = World::new();
    assert!(!show_first_time_text(&mut world, GameFlag(99), 4));
    assert_eq!(world.log, [Call::Flag(99)]);
    assert!(world.set.is_empty());
}

#[test]
fn a_text_that_starts_sets_the_flag_and_answers_it() {
    let mut world = World::new();
    assert!(show_first_time_text(&mut world, GameFlag(12), 7));
    assert_eq!(
        world.log,
        [
            Call::Flag(12),
            Call::Start(102, 7),
            Call::SetFlag(12),
            Call::Flag(12)
        ]
    );
}

#[test]
fn a_text_that_does_not_start_leaves_the_flag_and_answers_it_clear() {
    let mut world = World::new();
    world.starts = false;
    assert!(!show_first_time_text(&mut world, GameFlag(12), 7));
    assert_eq!(
        world.log,
        [Call::Flag(12), Call::Start(102, 7), Call::Flag(12)]
    );
    assert!(world.set.is_empty());
}

#[test]
fn the_dialog_is_passed_as_the_signed_half_word() {
    let mut world = World::new();
    world.texts.rows[0].dialog = -5;
    show_first_time_text(&mut world, GameFlag(10), 0);
    assert_eq!(world.log[1], Call::Start(-5, 0));
}
