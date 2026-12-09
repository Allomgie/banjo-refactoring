//! Unit tests of `ui::infobar`: what the oracle cannot reach (the glitch panics, the closed sets of the record), and
//! the decisions between two calls of one service, with a small world that logs every call.

use super::counter_text::{
    BIG, CounterText, SMALL, WIDE, draw_fraction, draw_number, draw_number_or_lots, fraction_text,
    number_text, number_width, text_width,
};
use super::icon_row::{
    air_meter_width, draw_air_meter, draw_growing_row, draw_icon_row, fade_in, icon_offset,
    icon_row_width,
};
use super::*;

/// A world with a small invented icon table that logs every service call.
struct TestWorld {
    log: Vec<String>,
    tables: Rc<InfobarTables>,
    seconds: f32,
    counter: i32,
    air: (i32, i32),
    next_animator: u8,
    frame: i32,
}

fn row(icon: i16, scale: u16, keys: Option<u32>) -> InfobarIconRow {
    InfobarIconRow {
        icon,
        offset: [3, -4],
        draw_scale: 0,
        mirrored: false,
        animation_scale: scale,
        keys: keys.map(InfobarAnimationKeysRef),
    }
}

impl TestWorld {
    fn new() -> TestWorld {
        let mut icons: Vec<InfobarIconRow> = (0..99).map(|i| row(0x100 + i, 0, None)).collect();
        icons[5] = row(0x205, 0x100, Some(0xABC));
        icons[6] = row(0x206, 0x80, None);
        icons[7] = InfobarIconRow {
            draw_scale: 512,
            mirrored: true,
            ..row(0x207, 0, None)
        };
        let tables = InfobarTables {
            icons,
            style_scales: [1.0, 1.5, 0.5, 0.75, 2.0, 1.25, 0.25, 3.0, 4.0],
            lots_text: b"LOTS".to_vec(),
        };
        TestWorld {
            log: Vec::new(),
            tables: Rc::new(tables),
            seconds: 0.25,
            counter: 0,
            air: (0, 0),
            next_animator: 9,
            frame: 7,
        }
    }
    fn take(&mut self) -> Vec<String> {
        std::mem::take(&mut self.log)
    }
}

impl InfobarServices for TestWorld {
    fn infobar_tables(&mut self) -> Rc<InfobarTables> {
        Rc::clone(&self.tables)
    }
    fn frame_seconds(&mut self) -> f32 {
        self.seconds
    }
    fn frame_counter(&mut self) -> i32 {
        self.counter
    }
    fn animator_create(&mut self, sprite: i32) -> AnimatorId {
        self.log.push(format!("create {sprite:#x}"));
        self.next_animator = self.next_animator.wrapping_add(1);
        self.next_animator
    }
    fn animator_set_keys(&mut self, id: AnimatorId, keys: InfobarAnimationKeysRef) {
        self.log.push(format!("keys {id} {:#x}", keys.0));
    }
    fn animator_set_duration(&mut self, id: AnimatorId, duration: f32) {
        self.log.push(format!("duration {id} {duration}"));
    }
    fn animator_destroy(&mut self, id: AnimatorId) {
        self.log.push(format!("destroy {id}"));
    }
    fn animator_frame(&mut self, id: AnimatorId) -> i32 {
        self.log.push(format!("frame {id}"));
        self.frame
    }
    fn dialog_reset_placement(&mut self) {
        self.log.push("reset".into());
    }
    fn dialog_set_origin(&mut self, x: i32, y: i32) {
        self.log.push(format!("origin {x} {y}"));
    }
    fn dialog_set_scale(&mut self, scale: f32) {
        self.log.push(format!("scale {scale}"));
    }
    fn dialog_draw_model(&mut self, _gfx: &mut DisplayList, width: f32, turns: i32, alpha: i32) {
        self.log.push(format!("model {width} {turns} {alpha}"));
    }
    fn dialog_draw_sprite(
        &mut self,
        _gfx: &mut DisplayList,
        sprite: i32,
        frame: i32,
        dx: f32,
        dy: f32,
        alpha: i32,
        flip: bool,
    ) {
        self.log.push(format!(
            "sprite {sprite:#x} {frame} {dx} {dy} {alpha} {flip}"
        ));
    }
    fn text_reset(&mut self) {
        self.log.push("text_reset".into());
    }
    fn text_set_font(&mut self, font: i32) {
        self.log.push(format!("font {font}"));
    }
    fn text_set_gradient(&mut self, asset: i32) {
        self.log.push(format!("gradient {asset:#x}"));
    }
    fn text_set_colour(&mut self, red: u8, green: u8, blue: u8) {
        self.log.push(format!("colour {red} {green} {blue}"));
    }
    fn text_set_alpha(&mut self, alpha: i32) {
        self.log.push(format!("alpha {alpha}"));
    }
    fn text_begin(&mut self, _gfx: &mut DisplayList) {
        self.log.push("begin".into());
    }
    fn text_draw_glyph(&mut self, _gfx: &mut DisplayList, x: i32, y: i32, glyph: u8) {
        self.log
            .push(format!("glyph {x} {y} {}", char::from(glyph)));
    }
    fn text_end(&mut self, _gfx: &mut DisplayList) {
        self.log.push("end".into());
    }
    fn sprite_asset(&mut self, id: i32) -> AssetRef {
        self.log.push(format!("asset {id:#x}"));
        AssetRef(id as u32)
    }
    fn sprite_set_alpha(&mut self, alpha: i32) {
        self.log.push(format!("sprite_alpha {alpha}"));
    }
    fn sprite_set_scale(&mut self, scale: f32) {
        self.log.push(format!("sprite_scale {scale}"));
    }
    fn sprite_set_colour(&mut self, red: i32, green: i32, blue: i32) {
        self.log.push(format!("sprite_colour {red} {green} {blue}"));
    }
    fn sprite_draw(&mut self, _gfx: &mut DisplayList, sprite: AssetRef, frame: i32, xy: [i32; 2]) {
        self.log.push(format!(
            "sprite_draw {:#x} {frame} {} {}",
            sprite.0, xy[0], xy[1]
        ));
    }
    fn air_remaining(&mut self) -> i32 {
        self.air.0
    }
    fn air_capacity(&mut self) -> i32 {
        self.air.1
    }
}

fn bar_in(world: &mut TestWorld, item: i16, style: InfobarStyleKind) -> Box<Infobar> {
    new_infobar(world, InfobarItem(item), 1, style)
}

fn shown(world: &mut TestWorld, item: i16, style: InfobarStyleKind) -> Box<Infobar> {
    let mut bar = bar_in(world, item, style);
    bar.state = BarState::Shown;
    bar.slide = 1.0;
    world.take();
    bar
}

#[test]
fn new_infobar_starts_hidden_with_the_style_scale_and_the_default_slide() {
    let mut world = TestWorld::new();
    let bar = new_infobar(&mut world, InfobarItem(3), 2, InfobarStyleKind::Fraction);
    assert_eq!(bar.state, BarState::Hidden);
    assert_eq!(bar.side, 2);
    assert_eq!(bar.item, InfobarItem(3));
    assert_eq!(bar.next_item, None);
    assert_eq!(bar.swap_after, None);
    assert_eq!(bar.scale, 1.5);
    assert_eq!(bar.slide_length, 0xD8);
    assert_eq!(bar.slide_speed, 250.0 / 216.0);
    assert_eq!((bar.value, bar.max, bar.extra), (0, 0, 0));
    assert_eq!(bar.icon, None);
    assert!(world.take().is_empty());
}

#[test]
fn start_icon_makes_an_animator_with_keys_and_the_duration_scale() {
    let mut world = TestWorld::new();
    let bar = new_infobar(&mut world, InfobarItem(5), 0, InfobarStyleKind::Number);
    assert_eq!(bar.icon, Some(10));
    assert_eq!(
        world.take(),
        ["create 0x205", "keys 10 0xabc", "duration 10 1"]
    );
    let bar = new_infobar(&mut world, InfobarItem(6), 0, InfobarStyleKind::Number);
    assert_eq!(bar.icon, Some(11));
    assert_eq!(world.take(), ["create 0x206", "duration 11 0.5"]);
}

#[test]
fn an_animator_with_id_zero_counts_as_none() {
    let mut world = TestWorld::new();
    world.next_animator = 255;
    let bar = new_infobar(&mut world, InfobarItem(5), 0, InfobarStyleKind::Number);
    assert_eq!(bar.icon, None);
    assert_eq!(
        world.take(),
        ["create 0x205", "keys 0 0xabc", "duration 0 1"]
    );
}

#[test]
fn free_infobar_destroys_only_an_existing_animator() {
    let mut world = TestWorld::new();
    let bar = new_infobar(&mut world, InfobarItem(5), 0, InfobarStyleKind::Number);
    world.take();
    free_infobar(&mut world, bar);
    assert_eq!(world.take(), ["destroy 10"]);
    let bar = new_infobar(&mut world, InfobarItem(1), 0, InfobarStyleKind::Number);
    free_infobar(&mut world, bar);
    assert!(world.take().is_empty());
}

#[test]
#[should_panic(expected = "infobar item beyond the icon table")]
fn an_item_beside_the_icon_table_panics() {
    let mut world = TestWorld::new();
    let _ = new_infobar(&mut world, InfobarItem(99), 0, InfobarStyleKind::Number);
}

#[test]
#[should_panic(expected = "infobar item beyond the icon table")]
fn finishing_a_swap_to_no_item_panics() {
    let mut world = TestWorld::new();
    let mut bar = bar_in(&mut world, 1, InfobarStyleKind::Number);
    bar.swap_after = Some(BarState::Opening);
    finish_swap(&mut world, &mut bar);
}

#[test]
#[should_panic(expected = "infobar style beyond the style table")]
fn a_style_of_nine_panics() {
    let _ = InfobarStyleKind::from_raw(9);
}

#[test]
#[should_panic(expected = "infobar style beyond the style table")]
fn a_negative_style_panics() {
    let _ = InfobarStyleKind::from_raw(-1);
}

#[test]
#[should_panic(expected = "infobar tint beyond the three tints")]
fn a_tint_of_three_panics() {
    let _ = Tint::from_raw(3);
}

#[test]
#[should_panic(expected = "infobar state beyond the slide states")]
fn a_state_byte_beside_the_four_panics() {
    let _ = BarState::from_raw(0x68);
}

#[test]
fn the_raw_closed_sets_map_every_member() {
    for (raw, state) in [
        (0x64, BarState::Hidden),
        (0x65, BarState::Opening),
        (0x66, BarState::Shown),
        (0x67, BarState::Closing),
    ] {
        assert_eq!(BarState::from_raw(raw), state);
        assert_eq!(state as u8, raw);
    }
    for raw in 0..=2 {
        assert_eq!(Tint::from_raw(raw) as i32, raw);
    }
    for raw in 0..=8 {
        assert_eq!(InfobarStyleKind::from_raw(raw) as i32, raw);
    }
}

#[test]
fn set_style_while_a_swap_is_pending_keeps_the_style_and_scale() {
    let mut world = TestWorld::new();
    let tables = Rc::clone(&world.tables);
    let mut bar = bar_in(&mut world, 1, InfobarStyleKind::Number);
    bar.set_style(&tables, InfobarStyleKind::Clock);
    assert_eq!((bar.style, bar.scale), (InfobarStyleKind::Clock, 2.0));
    bar.swap_after = Some(BarState::Closing);
    bar.set_style(&tables, InfobarStyleKind::Fraction);
    assert_eq!((bar.style, bar.scale), (InfobarStyleKind::Clock, 2.0));
    assert_eq!(bar.deferred_style, InfobarStyleKind::Fraction);
}

#[test]
fn set_value_and_max_while_a_swap_is_pending_keep_16_bits_aside() {
    let mut bar = Infobar::default();
    bar.set_value(70000);
    bar.set_max(-5);
    assert_eq!((bar.value, bar.max), (70000, -5));
    bar.swap_after = Some(BarState::Opening);
    bar.set_value(70000);
    bar.set_max(-5);
    assert_eq!((bar.value, bar.max), (70000, -5));
    assert_eq!((bar.deferred_value, bar.deferred_max), (4464, -5));
    bar.clear_deferred();
    assert_eq!(
        (bar.deferred_value, bar.deferred_max, bar.deferred_style),
        (0, 0, InfobarStyleKind::Number)
    );
}

#[test]
fn swap_item_decides_the_direction_by_the_state() {
    for (state, expected) in [
        (BarState::Shown, BarState::Closing),
        (BarState::Opening, BarState::Closing),
        (BarState::Hidden, BarState::Opening),
        (BarState::Closing, BarState::Opening),
    ] {
        let mut bar = Infobar {
            state,
            item: InfobarItem(1),
            ..Infobar::default()
        };
        assert!(bar.swap_item(2));
        assert_eq!(bar.swap_after, Some(expected));
        assert_eq!(bar.next_item, Some(InfobarItem(2)));
        assert!(!bar.swap_item(3));
        assert_eq!(bar.next_item, Some(InfobarItem(2)));
    }
}

#[test]
fn swap_item_to_the_shown_or_the_pending_item_does_nothing() {
    let mut bar = Infobar {
        item: InfobarItem(1),
        ..Infobar::default()
    };
    assert!(bar.swap_item(1));
    assert_eq!((bar.swap_after, bar.next_item), (None, None));
    bar.next_item = Some(InfobarItem(4));
    assert!(bar.swap_item(4));
    assert_eq!(bar.swap_after, None);
    bar.next_item = Some(InfobarItem(-3));
    assert!(bar.swap_item(-3));
    assert_eq!(bar.swap_after, None);
}

#[test]
fn swap_item_compares_the_whole_int() {
    let mut bar = Infobar {
        item: InfobarItem(5),
        ..Infobar::default()
    };
    assert!(bar.swap_item(65541));
    assert_eq!(bar.next_item, Some(InfobarItem(5)));
    assert!(bar.swap_after.is_some());
}

#[test]
fn set_slide_length_keeps_16_bits_and_divides_by_the_whole_int() {
    let mut bar = Infobar::default();
    bar.set_slide_length(65541);
    assert_eq!(bar.slide_length, 5);
    assert_eq!(bar.slide_speed, 250.0 / 65541.0);
    bar.slide = 0.5;
    bar.set_slide_length(100);
    assert_eq!(bar.slide_offset(), 50);
    assert_eq!(bar.slide_speed, 2.5);
}

#[test]
fn the_state_getters_and_the_extra_fraction() {
    let mut bar = Infobar::default();
    assert!(bar.is_hidden() && !bar.is_shown() && !bar.is_opening());
    bar.state = BarState::Shown;
    assert!(!bar.is_hidden() && bar.is_shown() && !bar.is_opening());
    bar.state = BarState::Opening;
    assert!(!bar.is_hidden() && !bar.is_shown() && bar.is_opening());
    bar.set_extra(0x3F00_0000);
    assert_eq!(bar.extra_fraction(), 0.5);
    bar.set_tint(Tint::Pulse);
    assert_eq!(bar.tint, Tint::Pulse);
}

#[test]
fn update_infobar_moves_the_slide_and_resets_the_tint() {
    let mut world = TestWorld::new();
    let mut bar = bar_in(&mut world, 1, InfobarStyleKind::Number);
    bar.set_tint(Tint::Grey);
    update_infobar(&mut world, &mut bar);
    assert_eq!(
        (bar.state, bar.slide, bar.tint),
        (BarState::Hidden, 0.0, Tint::None)
    );
    bar.state = BarState::Opening;
    bar.slide_speed = 2.0;
    update_infobar(&mut world, &mut bar);
    assert_eq!((bar.state, bar.slide), (BarState::Opening, 0.5));
    update_infobar(&mut world, &mut bar);
    assert_eq!((bar.state, bar.slide), (BarState::Opening, 1.0));
    update_infobar(&mut world, &mut bar);
    assert_eq!((bar.state, bar.slide), (BarState::Shown, 1.0));
    bar.state = BarState::Closing;
    bar.slide = 0.75;
    update_infobar(&mut world, &mut bar);
    assert_eq!((bar.state, bar.slide), (BarState::Closing, 0.25));
    update_infobar(&mut world, &mut bar);
    assert_eq!((bar.state, bar.slide), (BarState::Hidden, 0.0));
}

#[test]
fn show_infobar_opens_and_closes_unless_already_there() {
    let mut world = TestWorld::new();
    let mut bar = bar_in(&mut world, 1, InfobarStyleKind::Number);
    show_infobar(&mut world, &mut bar, false);
    assert_eq!(bar.state, BarState::Hidden);
    show_infobar(&mut world, &mut bar, true);
    assert_eq!(bar.state, BarState::Opening);
    assert_eq!(bar.slide_length, 44);
    show_infobar(&mut world, &mut bar, true);
    assert_eq!(bar.state, BarState::Opening);
    show_infobar(&mut world, &mut bar, false);
    assert_eq!(bar.state, BarState::Closing);
    show_infobar(&mut world, &mut bar, false);
    assert_eq!(bar.state, BarState::Closing);
    bar.state = BarState::Shown;
    show_infobar(&mut world, &mut bar, true);
    assert_eq!(bar.state, BarState::Shown);
}

#[test]
fn enter_state_sets_the_slide_ends_and_the_width_on_opening() {
    let mut world = TestWorld::new();
    let mut bar = bar_in(&mut world, 1, InfobarStyleKind::Number);
    bar.value = 12345;
    enter_state(&mut world, &mut bar, BarState::Opening);
    assert_eq!(bar.slide_length, 24 + 4 + 8 * 4);
    enter_state(&mut world, &mut bar, BarState::Shown);
    assert_eq!(bar.slide, 1.0);
    enter_state(&mut world, &mut bar, BarState::Closing);
    assert_eq!(bar.slide, 1.0);
    enter_state(&mut world, &mut bar, BarState::Hidden);
    assert_eq!(bar.slide, 0.0);
}

#[test]
fn opening_during_a_swap_measures_the_deferred_style() {
    let mut world = TestWorld::new();
    let mut bar = bar_in(&mut world, 1, InfobarStyleKind::Number);
    bar.swap_after = Some(BarState::Closing);
    bar.next_item = Some(InfobarItem(2));
    bar.deferred_style = InfobarStyleKind::IconRow;
    bar.max = 4;
    enter_state(&mut world, &mut bar, BarState::Opening);
    assert_eq!(bar.slide_length, 3 * 20 + 40);
}

#[test]
fn leaving_the_awaited_state_completes_the_swap() {
    let mut world = TestWorld::new();
    let mut bar = shown(&mut world, 1, InfobarStyleKind::Number);
    bar.swap_item(5);
    bar.set_value(8);
    bar.set_max(9);
    bar.set_style(&Rc::clone(&world.tables), InfobarStyleKind::Fraction);
    enter_state(&mut world, &mut bar, BarState::Closing);
    assert_eq!(bar.state, BarState::Closing);
    assert_eq!(bar.swap_after, Some(BarState::Closing));
    enter_state(&mut world, &mut bar, BarState::Hidden);
    assert_eq!(bar.item, InfobarItem(5));
    assert_eq!((bar.next_item, bar.swap_after), (None, None));
    assert_eq!(
        (bar.value, bar.max, bar.style, bar.scale),
        (8, 9, InfobarStyleKind::Fraction, 1.5)
    );
    assert_eq!((bar.deferred_value, bar.deferred_max), (0, 0));
    assert_eq!(bar.icon, Some(10));
    assert_eq!(
        world.take(),
        ["create 0x205", "keys 10 0xabc", "duration 10 1"]
    );
}

#[test]
fn finish_swap_destroys_the_old_animator_first() {
    let mut world = TestWorld::new();
    let mut bar = bar_in(&mut world, 5, InfobarStyleKind::Number);
    world.take();
    bar.next_item = Some(InfobarItem(6));
    bar.swap_after = Some(BarState::Opening);
    bar.deferred_value = 3;
    bar.deferred_max = 4;
    bar.deferred_style = InfobarStyleKind::Clock;
    finish_swap(&mut world, &mut bar);
    assert_eq!(
        world.take(),
        ["destroy 10", "create 0x206", "duration 11 0.5"]
    );
    assert_eq!(
        (bar.value, bar.max, bar.style),
        (3, 4, InfobarStyleKind::Clock)
    );
}

#[test]
fn draw_frame_places_scales_and_draws_the_model() {
    let mut world = TestWorld::new();
    let mut bar = bar_in(&mut world, 1, InfobarStyleKind::Number);
    bar.slide = 0.5;
    bar.slide_length = 100;
    draw_frame(&mut world, &mut DisplayList::new(), &bar, 7, 9);
    assert_eq!(
        world.take(),
        ["reset", "origin 7 9", "scale 1", "model 50 1 255"]
    );
}

#[test]
fn draw_icon_skips_items_outside_one_to_ninety_nine() {
    let mut world = TestWorld::new();
    for item in [-1, 0, 100, 5000] {
        draw_icon(
            &mut world,
            &mut DisplayList::new(),
            InfobarItem(item),
            255,
            None,
        );
    }
    assert!(world.take().is_empty());
    draw_icon(
        &mut world,
        &mut DisplayList::new(),
        InfobarItem(1),
        255,
        None,
    );
    assert_eq!(world.take(), ["sprite 0x101 0 3 -4 255 false"]);
    draw_icon(
        &mut world,
        &mut DisplayList::new(),
        InfobarItem(7),
        100,
        Some(4),
    );
    assert_eq!(
        world.take(),
        ["scale 2", "frame 4", "sprite 0x207 7 3 -4 100 true"]
    );
}

#[test]
#[should_panic(expected = "infobar item beyond the icon table")]
fn draw_icon_of_item_ninety_nine_panics() {
    let mut world = TestWorld::new();
    draw_icon(
        &mut world,
        &mut DisplayList::new(),
        InfobarItem(99),
        255,
        None,
    );
}

#[test]
fn draw_infobar_draws_frame_value_and_icon_in_order() {
    let mut world = TestWorld::new();
    let mut bar = shown(&mut world, 1, InfobarStyleKind::Number);
    bar.value = 5;
    draw_infobar(&mut world, &mut DisplayList::new(), &mut bar, 10, 20);
    let log = world.take();
    assert_eq!(
        log[..4],
        ["reset", "origin 10 20", "scale 1", "model 216 1 255"]
    );
    assert_eq!(glyphs(&log), ["38 20 5"]);
    assert_eq!(log.last().unwrap(), "sprite 0x101 0 3 -4 255 false");
}

#[test]
fn a_hidden_bar_draws_no_value() {
    let mut world = TestWorld::new();
    let mut bar = bar_in(&mut world, 1, InfobarStyleKind::Number);
    draw_infobar(&mut world, &mut DisplayList::new(), &mut bar, 0, 0);
    assert!(!world.take().iter().any(|l| l.starts_with("glyph")));
}

#[test]
fn a_cross_fade_draws_the_current_icon_then_the_next() {
    let mut world = TestWorld::new();
    let mut bar = shown(&mut world, 1, InfobarStyleKind::Number);
    bar.swap_after = Some(BarState::Shown);
    bar.next_item = Some(InfobarItem(2));
    bar.slide = 0.5;
    draw_infobar(&mut world, &mut DisplayList::new(), &mut bar, 0, 0);
    let log = world.take();
    let sprites: Vec<&String> = log.iter().filter(|l| l.starts_with("sprite ")).collect();
    assert_eq!(
        sprites,
        [
            "sprite 0x101 0 3 -4 127 false",
            "sprite 0x102 0 3 -4 128 false"
        ]
    );
    bar.swap_after = Some(BarState::Opening);
    bar.state = BarState::Opening;
    draw_infobar(&mut world, &mut DisplayList::new(), &mut bar, 0, 0);
    let log = world.take();
    let sprites: Vec<&String> = log.iter().filter(|l| l.starts_with("sprite ")).collect();
    assert_eq!(
        sprites,
        [
            "sprite 0x101 0 3 -4 128 false",
            "sprite 0x102 0 3 -4 127 false"
        ]
    );
}

#[test]
fn a_cross_fade_to_no_item_draws_nothing_for_it() {
    let mut world = TestWorld::new();
    let mut bar = shown(&mut world, 1, InfobarStyleKind::Number);
    bar.swap_after = Some(BarState::Shown);
    draw_infobar(&mut world, &mut DisplayList::new(), &mut bar, 0, 0);
    let log = world.take();
    assert_eq!(log.iter().filter(|l| l.starts_with("sprite ")).count(), 1);
}

fn glyphs(log: &[String]) -> Vec<&str> {
    log.iter()
        .filter(|l| l.starts_with("glyph "))
        .map(|l| &l[6..])
        .collect()
}

#[test]
fn number_text_and_the_fixed_text() {
    let mut world = TestWorld::new();
    let mut bar = shown(&mut world, 1, InfobarStyleKind::NumberOrLots);
    bar.value = 42;
    draw_number_or_lots(&mut world, &mut DisplayList::new(), &bar, 0, 0);
    assert_eq!(glyphs(&world.take()).len(), 2);
    bar.value = 999;
    draw_number_or_lots(&mut world, &mut DisplayList::new(), &bar, 0, 0);
    assert_eq!(glyphs(&world.take()).len(), 4);
    assert_eq!(number_width(&mut world, &bar), 96 + 4 + 16);
    assert_eq!(
        super::counter_text::number_or_lots_width(&mut world, &bar),
        96 + 4 + 30
    );
    bar.value = 1000;
    assert_eq!(
        super::counter_text::number_or_lots_width(&mut world, &bar),
        96 + 4 + 24
    );
}

#[test]
fn glyphs_are_drawn_from_the_last_and_mirrored_for_side_two() {
    let mut world = TestWorld::new();
    let mut bar = shown(&mut world, 1, InfobarStyleKind::Number);
    bar.value = 123;
    draw_number(&mut world, &mut DisplayList::new(), &bar, 100, 5);
    assert_eq!(glyphs(&world.take()), ["144 5 3", "136 5 2", "128 5 1"]);
    bar.side = 2;
    draw_number(&mut world, &mut DisplayList::new(), &bar, 100, 5);
    assert_eq!(glyphs(&world.take()), ["56 5 1", "64 5 2", "72 5 3"]);
}

#[test]
fn glyphs_slide_in_and_fade_with_the_box() {
    let mut world = TestWorld::new();
    let mut bar = shown(&mut world, 1, InfobarStyleKind::Number);
    bar.value = 12;
    bar.slide = 0.5;
    bar.slide_length = 14;
    draw_number(&mut world, &mut DisplayList::new(), &bar, 0, 0);
    let log = world.take();
    assert!(log.contains(&"alpha 63".to_string()));
    assert_eq!(glyphs(&log), ["7 0 2", "7 0 1"]);
}

#[test]
fn the_tint_sets_the_text_colour() {
    let mut world = TestWorld::new();
    let mut bar = shown(&mut world, 1, InfobarStyleKind::Number);
    bar.tint = Tint::Grey;
    draw_number(&mut world, &mut DisplayList::new(), &bar, 0, 0);
    assert!(world.take().contains(&"colour 128 128 128".to_string()));
    bar.tint = Tint::Pulse;
    for (counter, level) in [
        (0, 127),
        (4, 127 + 64),
        (8, 127 + 128),
        (12, 127 + 64),
        (16, 127),
    ] {
        world.counter = counter;
        draw_number(&mut world, &mut DisplayList::new(), &bar, 0, 0);
        let want = format!("colour {level} {level} {level}");
        assert!(world.take().contains(&want), "counter {counter}");
    }
    bar.tint = Tint::None;
    draw_number(&mut world, &mut DisplayList::new(), &bar, 0, 0);
    assert!(!world.take().iter().any(|l| l.starts_with("colour")));
}

#[test]
fn the_big_font_ignores_the_tint() {
    let mut world = TestWorld::new();
    let mut bar = shown(&mut world, 1, InfobarStyleKind::BigNumber);
    bar.tint = Tint::Grey;
    super::counter_text::draw_big_number(&mut world, &mut DisplayList::new(), &bar, 0, 0);
    let log = world.take();
    assert!(log.contains(&"font 1".to_string()) && log.contains(&"gradient 0xc26".to_string()));
    assert!(!log.iter().any(|l| l.starts_with("colour")));
}

#[test]
fn a_full_fraction_turns_grey() {
    let mut world = TestWorld::new();
    let mut bar = shown(&mut world, 1, InfobarStyleKind::Fraction);
    bar.value = 3;
    bar.max = 3;
    draw_fraction(&mut world, &mut DisplayList::new(), &mut bar, 0, 0);
    assert_eq!(bar.tint, Tint::Grey);
    assert_eq!(glyphs(&world.take()).len(), 3);
    bar.tint = Tint::None;
    bar.max = 4;
    draw_fraction(&mut world, &mut DisplayList::new(), &mut bar, 0, 0);
    assert_eq!(bar.tint, Tint::None);
}

#[test]
fn fraction_clock_and_width_texts() {
    let mut bar = Infobar {
        value: 7,
        max: -12,
        ..Infobar::default()
    };
    assert_eq!(fraction_text(&bar), CounterText(b"7/-12".to_vec()));
    assert_eq!(number_text(&bar), CounterText(b"7".to_vec()));
    bar.value = 3661;
    assert_eq!(super::counter_text::clock_text(&bar).0, b"1:01:01");
    bar.scale = 1.0;
    assert_eq!(text_width(&bar, b"1", SMALL), 24 + 4 + 16);
    assert_eq!(text_width(&bar, b"12345", SMALL), 24 + 4 + 32);
    assert_eq!(text_width(&bar, b"12345", WIDE), 24 + 4 + 40);
    assert_eq!(text_width(&bar, b"1", BIG), 24 + 8 + 16);
    assert_eq!(text_width(&bar, b"123", BIG), 24 + 8 + 32);
}

#[test]
#[should_panic(expected = "counter text beyond its 16-byte buffer")]
fn a_fraction_of_two_long_numbers_overflows_the_buffer() {
    let bar = Infobar {
        value: i32::MIN + 1,
        max: i32::MAX,
        ..Infobar::default()
    };
    let _ = fraction_text(&bar);
}

#[test]
fn fifteen_characters_fit_the_buffer() {
    let bar = Infobar {
        value: 9_999_999,
        max: 9_999_999,
        ..Infobar::default()
    };
    assert_eq!(fraction_text(&bar).0.len(), 15);
}

#[test]
fn icon_row_helpers() {
    assert_eq!(fade_in(10, 20), 128);
    assert_eq!(fade_in(20, 20), 0x100);
    assert_eq!(fade_in(30, 20), 0x100);
    assert_eq!(icon_offset(0, 1.0), 40);
    assert_eq!(icon_offset(3, 0.5), 50);
}

fn sprite_draws(log: &[String]) -> Vec<&str> {
    log.iter()
        .filter(|l| l.starts_with("sprite_draw"))
        .map(|l| &l[12..])
        .collect()
}

fn row_bar(world: &mut TestWorld, style: InfobarStyleKind, value: i32, max: i32) -> Box<Infobar> {
    let mut bar = shown(world, 1, style);
    bar.scale = 1.0;
    bar.slide_length = 400;
    bar.value = value;
    bar.max = max;
    bar
}

#[test]
fn the_icon_row_lights_the_value_and_dims_the_rest() {
    let mut world = TestWorld::new();
    let mut bar = row_bar(&mut world, InfobarStyleKind::IconRow, 2, 3);
    draw_icon_row(&mut world, &mut DisplayList::new(), &bar, 10, 5);
    let log = world.take();
    assert_eq!(log[0], "asset 0xb4d");
    let alphas: Vec<&String> = log
        .iter()
        .filter(|l| l.starts_with("sprite_alpha"))
        .collect();
    assert_eq!(
        alphas,
        ["sprite_alpha 120", "sprite_alpha 255", "sprite_alpha 255"]
    );
    assert_eq!(
        sprite_draws(&log),
        ["0xb4d 0 360 20", "0xb4d 0 280 20", "0xb4d 0 200 20"]
    );
    bar.extra = 1;
    draw_icon_row(&mut world, &mut DisplayList::new(), &bar, 10, 5);
    let alphas: Vec<String> = world
        .take()
        .into_iter()
        .filter(|l| l.starts_with("sprite_alpha"))
        .collect();
    assert_eq!(
        alphas,
        ["sprite_alpha 120", "sprite_alpha 255", "sprite_alpha 120"]
    );
    bar.extra = 2;
    draw_icon_row(&mut world, &mut DisplayList::new(), &bar, 10, 5);
    let alphas: Vec<String> = world
        .take()
        .into_iter()
        .filter(|l| l.starts_with("sprite_alpha"))
        .collect();
    assert_eq!(alphas, ["sprite_alpha 120"; 3]);
}

#[test]
fn the_air_meter_lights_the_remaining_air_in_blue() {
    let mut world = TestWorld::new();
    world.air = (1, 3);
    let bar = row_bar(&mut world, InfobarStyleKind::AirMeter, 0, 0);
    draw_air_meter(&mut world, &mut DisplayList::new(), &bar, 10, 5);
    let log = world.take();
    assert_eq!(log[0], "asset 0x9da");
    assert_eq!(
        log.iter()
            .filter(|l| l.starts_with("sprite_colour"))
            .count(),
        1
    );
    let draws = sprite_draws(&log);
    assert_eq!(
        draws,
        ["0x9da 0 40 340", "0x9da 0 40 260", "0x9da 0 40 180"]
    );
    assert_eq!(air_meter_width(&mut world, &bar), 80);
    assert_eq!(
        icon_row_width(&Infobar {
            max: 3,
            scale: 2.0,
            ..Infobar::default()
        }),
        160
    );
}

#[test]
fn honey_bs_row_draws_only_lit_icons_and_slides_the_last() {
    let mut world = TestWorld::new();
    let mut bar = row_bar(&mut world, InfobarStyleKind::GrowingIconRow, 2, 4);
    bar.extra = 0x3F00_0000;
    draw_growing_row(&mut world, &mut DisplayList::new(), &bar, 0, 0);
    let log = world.take();
    assert_eq!(sprite_draws(&log).len(), 2);
    assert_eq!(sprite_draws(&log)[0], "0xb4d 0 200 0");
    bar.extra = 0x3F80_0000;
    draw_growing_row(&mut world, &mut DisplayList::new(), &bar, 0, 0);
    assert_eq!(sprite_draws(&world.take())[0], "0xb4d 0 240 0");
}

#[test]
fn a_counter_text_of_fifteen_characters_fits_its_buffer() {
    let text = super::counter_text::CounterText::from_buffer(vec![b'1'; 15]);
    assert_eq!(text.0.len(), 15);
}

#[test]
#[should_panic(expected = "counter text beyond its 16-byte buffer")]
fn a_counter_text_of_sixteen_characters_overflows_its_buffer() {
    let _ = super::counter_text::CounterText::from_buffer(vec![b'1'; 16]);
}

#[test]
fn the_fade_in_is_full_when_the_slide_reaches_the_length() {
    assert_eq!(fade_in(0, 0), 0x100);
    assert_eq!(fade_in(5, 5), 0x100);
    assert_eq!(fade_in(6, 5), 0x100);
    assert_eq!(fade_in(0, 4), 0);
    assert_eq!(fade_in(2, 4), 0x80);
}
