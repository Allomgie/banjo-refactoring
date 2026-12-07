//! `subsystems::ui::pause_menu::totals` (TU `gc/newpause.c`): the totals pages: the items, the Jinjos, the
//! totals and one page per level. A page shows counters in the slots of the hud ([`super::PauseMenuServices`]'s
//! slot calls); the functions slide them in or out and report whether a counter is still moving.

use super::{PauseMenuWorld, PauseTables, TotalsPage};

/// The map ids of Chuffy's cab and wagon (the level then is Chuffy's own).
const CHUFFYS_CAB: i32 = 0xD0;
const INSIDE_CHUFFY_WAGON: i32 = 0x121;
/// The ability that marks an item shown without one.
const NO_ABILITY: u8 = 0x3C;
/// The Jinjo colours.
const JINJO_COLOURS: i32 = 9;
/// The items shown on the main page's top counters, and the key items.
const TOP_ITEMS: (usize, usize) = (0xC, 7);
const KEY_ITEMS: (usize, usize) = (0, 0xC);
/// The item whose count the items page shows besides the table's.
const EXTRA_ITEM: i32 = 0x54;
/// The slot of the items page's extra count.
const EXTRA_SLOT: i32 = 0x2F;
/// The slot of the play time, and its style, on the totals and level pages.
const TIME_SLOT: i32 = 0x22;
const TIME_STYLE: i32 = 0x1B;
/// The slot of the learned moves, and its style.
const MOVES_SLOT: i32 = 0x21;
const MOVES_STYLE: i32 = 0x1E;
/// The first page of the levels, and the page after the last.
const FIRST_LEVEL_PAGE: i32 = 3;
const LEVEL_PAGE_END: i32 = 0xE;
/// The first Jinjo style's counter, and its slot.
const JINJO_COUNTER: i32 = 0xE1;
const JINJO_SLOT: i32 = 0x11;
/// The counters of the main page's top row (health and air are shown with them).
const TOP_COUNTERS: [(i32, i32); 2] = [(0xD6, 1), (0xD0, 6)];

/// How a count moves: in, out, or settled (any other number).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CountMotion {
    /// 1: the count slides in.
    In,
    /// -1: the count slides out.
    Out,
    /// Any other number: the count is asked if it settled.
    Settled,
}

impl CountMotion {
    /// The motion of the original's number.
    #[must_use]
    pub fn from_number(number: i32) -> Self {
        match number {
            1 => Self::In,
            -1 => Self::Out,
            _ => Self::Settled,
        }
    }
}

// ---------------------------------------------------------------- F9

/// F9, `func_80800E10`: shows (any motion but 0) or hides the main page's top counters and the health and
/// air displays.
#[doc(alias = "func_80800E10")]
pub fn show_top_counters<W: PauseMenuWorld>(world: &mut W, motion: i32) {
    item_slots(world, TOP_ITEMS.0, TOP_ITEMS.1, motion, false);
    world.show_health_display(motion);
    world.show_air_meter(motion);
    if motion != 0 {
        for (counter, category) in TOP_COUNTERS {
            let value = world.collected_total(category);
            world.show_counter(counter, value, 0);
        }
    } else {
        for (counter, _) in TOP_COUNTERS {
            world.hide_counter(counter);
        }
    }
}

// ---------------------------------------------------------------- F10

/// F10, `func_80800F2C`: the counters of a totals page; `true` while one is still moving.
#[doc(alias = "func_80800F2C")]
pub fn show_page_counts<W: PauseMenuWorld>(world: &mut W, page: TotalsPage, motion: i32) -> bool {
    match page {
        TotalsPage::ITEMS => items_page(world, motion),
        TotalsPage::JINJOS => jinjos_page(world, motion),
        TotalsPage::TOTALS => totals_page(world, motion),
        TotalsPage(page) => {
            let level = level_of_page(&world.pause_tables(), i32::from(page));
            level_page(world, level, motion)
        }
    }
}

#[doc(alias = "func_80800EA8")]
/// `func_80800EA8`: the items the player holds and the extra count.
pub fn items_page<W: PauseMenuWorld>(world: &mut W, motion: i32) -> bool {
    let mut moved = item_slots(world, KEY_ITEMS.0, KEY_ITEMS.1, motion, true);
    let count = world.item_count(EXTRA_ITEM);
    if count != 0 {
        let counter = world.item_counter(EXTRA_ITEM);
        let style = world.counter_style(counter);
        if slide_count(world, count, EXTRA_SLOT, style, 5, motion) {
            moved = true;
        }
    }
    moved
}

#[doc(alias = "func_80800FA8")]
/// `func_80800FA8`: the Jinjos of every colour.
pub fn jinjos_page<W: PauseMenuWorld>(world: &mut W, motion: i32) -> bool {
    let mut moved = false;
    for colour in 0..JINJO_COLOURS {
        let count = world.jinjo_count(colour);
        if count != 0 {
            let style = world.counter_style(colour + JINJO_COUNTER);
            let total = world.jinjo_total(colour);
            if slide_count_with_total(world, count, total, colour + JINJO_SLOT, style, 1, motion) {
                moved = true;
            }
        }
    }
    moved
}

#[doc(alias = "func_8080105C")]
/// `func_8080105C`: the items of a range of the table: the ones whose ability is learned (or needs none),
/// and with `only_held` the ones the player holds.
pub fn item_slots<W: PauseMenuWorld>(
    world: &mut W,
    first: usize,
    count: usize,
    motion: i32,
    only_held: bool,
) -> bool {
    let tables = world.pause_tables();
    let mut moved = false;
    for row in tables.items.iter().skip(first).take(count) {
        if row.ability != NO_ABILITY && !world.ability_learned(i32::from(row.ability)) {
            continue;
        }
        let held = world.item_count(i32::from(row.item));
        if only_held && held == 0 {
            continue;
        }
        let slot = i32::from(row.slot);
        let counter = world.item_counter(i32::from(row.item));
        let style = world.counter_style(counter);
        let variant = world.counter_variant(counter);
        let shown = if variant == 1 {
            let total = world.item_total(i32::from(row.item));
            slide_count_with_total(world, held, total, slot, style, 1, motion)
        } else {
            slide_count(world, held, slot, style, variant, motion)
        };
        if shown {
            moved = true;
        }
    }
    moved
}

#[doc(alias = "func_80801AF8")]
/// `func_80801AF8`: the totals page: the collectibles found in all, the play time and the moves learned.
pub fn totals_page<W: PauseMenuWorld>(world: &mut W, motion: i32) -> bool {
    let tables = world.pause_tables();
    let mut moved = false;
    for row in &tables.counts {
        let value = world.collected_total(i32::from(row.item_type));
        if value != 0
            && slide_count(
                world,
                value,
                i32::from(row.slot),
                i32::from(row.icon),
                5,
                motion,
            )
        {
            moved = true;
        }
    }
    let seconds = world.total_seconds();
    if slide_count(world, seconds, TIME_SLOT, TIME_STYLE, 4, motion) {
        moved = true;
    }
    let moves = known_move_count(world, 0);
    if moves != 0 && slide_count(world, moves, MOVES_SLOT, MOVES_STYLE, 5, motion) {
        moved = true;
    }
    moved
}

#[doc(alias = "func_808019A4")]
/// `func_808019A4`: a level's page: the collectibles found in it, the play time and the moves.
pub fn level_page<W: PauseMenuWorld>(world: &mut W, level: i32, motion: i32) -> bool {
    let tables = world.pause_tables();
    let mut moved = false;
    for row in &tables.counts {
        let found = world.collected_in_level(i32::from(row.item_type), level);
        let capacity = world.level_capacity(i32::from(row.item_type), level);
        if (motion != 1 || found != 0)
            && slide_count_with_total(
                world,
                found,
                capacity,
                i32::from(row.slot),
                i32::from(row.icon),
                6,
                motion,
            )
        {
            moved = true;
        }
    }
    let seconds = world.level_seconds(level);
    if slide_count(world, seconds, TIME_SLOT, TIME_STYLE, 4, motion) {
        moved = true;
    }
    let known = known_move_count(world, level);
    let total = move_count(&tables, level);
    if (motion != 1 || known != 0)
        && slide_count_with_total(world, known, total, MOVES_SLOT, MOVES_STYLE, 6, motion)
    {
        moved = true;
    }
    moved
}

// ---------------------------------------------------------------- F11

/// F11, `func_80801844`: moves a count that has a total (a slot's extra): in (the extra, then the value, or
/// just the style when it has no total), out, or asks if it settled. `true` while it moves.
#[doc(alias = "func_80801844")]
pub fn slide_count_with_total<W: PauseMenuWorld>(
    world: &mut W,
    value: i32,
    total: i32,
    slot: i32,
    style: i32,
    variant: i32,
    motion: i32,
) -> bool {
    match CountMotion::from_number(motion) {
        CountMotion::In => {
            if total != 0 {
                world.set_slot_extra(slot, total);
                world.show_in_slot(value, slot, style, variant);
            } else {
                world.restyle_slot(slot, style);
            }
            true
        }
        CountMotion::Out => {
            world.restyle_slot(slot, style);
            world.slot_state(slot, style) == 0
        }
        CountMotion::Settled => {
            world.slide_out_slot(slot, style);
            world.slot_settled(slot, style) == 1
        }
    }
}

/// F11, `func_8080190C`: moves a count without a total.
#[doc(alias = "func_8080190C")]
pub fn slide_count<W: PauseMenuWorld>(
    world: &mut W,
    value: i32,
    slot: i32,
    style: i32,
    variant: i32,
    motion: i32,
) -> bool {
    match CountMotion::from_number(motion) {
        CountMotion::In => {
            world.show_in_slot(value, slot, style, variant);
            true
        }
        CountMotion::Out => {
            world.restyle_slot(slot, style);
            world.slot_state(slot, style) == 0
        }
        CountMotion::Settled => {
            world.slide_out_slot(slot, style);
            world.slot_settled(slot, style) == 1
        }
    }
}

// ---------------------------------------------------------------- F12

/// F12, `func_80801BF0`: how many moves a level shows (all of them for level 0).
#[doc(alias = "func_80801BF0")]
#[must_use]
pub fn move_count(tables: &PauseTables, level: i32) -> i32 {
    tables
        .moves
        .iter()
        .filter(|row| level == 0 || i32::from(row.level) == level)
        .count() as i32
}

/// F12, `func_80801C3C`: how many of them the player learned.
#[doc(alias = "func_80801C3C")]
pub fn known_move_count<W: PauseMenuWorld>(world: &mut W, level: i32) -> i32 {
    let tables = world.pause_tables();
    let mut known = 0;
    for row in &tables.moves {
        if (level == 0 || i32::from(row.level) == level)
            && world.ability_learned(i32::from(row.ability))
        {
            known += 1;
        }
    }
    known
}

// ---------------------------------------------------------------- F13

/// `func_80801E80`: whether an item of a range of the table is held.
pub fn any_held_in<W: PauseMenuWorld>(world: &mut W, first: usize, count: usize) -> bool {
    let tables = world.pause_tables();
    for row in tables.items.iter().skip(first).take(count) {
        if world.item_count(i32::from(row.item)) != 0 {
            return true;
        }
    }
    false
}

/// F13, `func_80801EF0`: whether a key item is held.
#[doc(alias = "func_80801E80")]
#[doc(alias = "func_80801EF0")]
pub fn any_key_item_held<W: PauseMenuWorld>(world: &mut W) -> bool {
    any_held_in(world, KEY_ITEMS.0, KEY_ITEMS.1)
}

/// F13, `func_80801F18`: whether a Jinjo was found.
#[doc(alias = "func_80801F18")]
pub fn any_jinjo_found<W: PauseMenuWorld>(world: &mut W) -> bool {
    (0..JINJO_COLOURS).any(|colour| world.jinjo_count(colour) != 0)
}

// ---------------------------------------------------------------- F14

/// F14, `func_808011BC`: the totals page of the level the player is in (the terminating row's page when the
/// level is not in the table). In Chuffy's maps the level is Chuffy's; elsewhere it is the level entered
/// last, a byte compared with the table's halfword.
#[doc(alias = "func_808011BC")]
pub fn current_level_page<W: PauseMenuWorld>(world: &mut W) -> i32 {
    let map = world.current_map();
    let level = if map == CHUFFYS_CAB || map == INSIDE_CHUFFY_WAGON {
        world.chuffy_level()
    } else {
        u32::from(world.last_entered_level())
    };
    let tables = world.pause_tables();
    let row = tables
        .level_pages
        .iter()
        .find(|row| row.level == 0 || level == i32::from(row.level) as u32)
        .or(tables.level_pages.last())
        .expect("pause menu: the level pages' table has no rows");
    i32::from(row.page)
}

/// F14, `func_808016A4`: the level a totals page shows (0 for a page without one).
#[doc(alias = "func_808016A4")]
#[must_use]
pub fn level_of_page(tables: &PauseTables, page: i32) -> i32 {
    let row = tables
        .level_pages
        .iter()
        .find(|row| row.level == 0 || i32::from(row.page) == page)
        .or(tables.level_pages.last())
        .expect("pause menu: the level pages' table has no rows");
    i32::from(row.level)
}

/// F14, `func_808016F0`: whether the level of a totals page was visited (is open).
#[doc(alias = "func_808016F0")]
pub fn page_visited<W: PauseMenuWorld>(world: &mut W, page: i32) -> bool {
    let level = level_of_page(&world.pause_tables(), page);
    world.level_open(level)
}

/// F14, `func_80801718`: the page after (`direction` above 0) or before (below 0) one that was visited; the
/// same page when there is none. Going down stops at page 2 when no level page before is visited (the loop
/// ends at 2, which is not below 2): the page turns to the totals.
#[doc(alias = "func_80801718")]
pub fn next_page<W: PauseMenuWorld>(world: &mut W, page: TotalsPage, direction: i32) -> i32 {
    let page = i32::from(page.0);
    let mut found = page + direction;
    if direction < 0 {
        while found >= FIRST_LEVEL_PAGE {
            if page_visited(world, found) {
                break;
            }
            found -= 1;
        }
        if found < 2 {
            found = page;
        }
    } else if direction > 0 {
        while found < LEVEL_PAGE_END {
            if page_visited(world, found) {
                break;
            }
            found += 1;
        }
        if found == LEVEL_PAGE_END {
            found = page;
        }
    }
    found
}

/// F14, `func_808017C8`: shows a totals page: whether the stick may turn to a page before and after it.
#[doc(alias = "func_808017C8")]
pub fn set_totals_page<W: PauseMenuWorld>(world: &mut W, page: i32) {
    let page = TotalsPage(page as u8);
    world.pause_menu().totals_page = page;
    let (left, right) = if page == TotalsPage::ITEMS || page == TotalsPage::JINJOS {
        (false, false)
    } else {
        (
            next_page(world, page, -1) != i32::from(page.0),
            next_page(world, page, 1) != i32::from(page.0),
        )
    };
    let menu = world.pause_menu();
    menu.can_left = left;
    menu.can_right = right;
}
