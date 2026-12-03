//! Unit tests of the option menu that the oracle cannot reach (the handlers need the whole game on the original's
//! side): the defaults of a reset, the toggle and forwarding handlers, the scrolling of the window, the pick of
//! random portraits and the answer a string table marks.

use bt_assets::cache::AssetData;
use bt_audio::sfx::{ListenerMode, ReleasePolicy, SourceId};
use bt_core::math::vec3::ShortVec3;

use super::{
    ActorIndex, MarkerId, MenuFlags, OptionEvent, OptionHandler, OptionMenu, OptionMenuAt,
    OptionMenuServices, OptionMenuState, OptionMode, forward_others, pick_random_portraits,
    reset_option_menu, toggle_then_forward, update_option_menu,
};
use crate::subsystems::dialog::zoombox::frame::{
    ZoomboxButtons, ZoomboxListenerWorld, ZoomboxWorld,
};
use crate::subsystems::dialog::zoombox::record::{TextRef, Zoombox};
use crate::subsystems::dialog::zoombox::tables::ZoomboxTables;
use crate::subsystems::dialog::zoombox_data::{
    PortraitEntry, PortraitTable, VoicePoint, ZoomboxDataWorld,
};
use crate::subsystems::dialog::{Dialog, DialogState, MarkerQuery, Portrait, ZoomboxStatus};

const AT: OptionMenuAt = OptionMenuAt::Block {
    owner: ActorIndex(0),
    block: 0,
};

struct World {
    dialog: Dialog<World>,
    table: PortraitTable,
    tables: ZoomboxTables,
    menu: OptionMenu,
    /// The events the pause menu's handler (the inner handler of the tests) got: index and event.
    inner: Vec<(i32, OptionEvent)>,
    /// The tracks started.
    started: Vec<i32>,
    /// The numbers `random_in` hands out, in order.
    randoms: std::collections::VecDeque<i32>,
    /// The old strings word and the id of each `acquire_strings`.
    acquired: Vec<i16>,
    language: i32,
    /// The face and C buttons' hold frames, and the stick, that the pad hands out.
    buttons: [i32; 6],
    stick: [f32; 2],
    /// A state the handler's owner puts the menu into when it gets the event.
    on_event: Option<(OptionEvent, OptionMenuState)>,
}

impl World {
    fn new() -> World {
        World {
            dialog: Dialog::default(),
            table: PortraitTable {
                rows: vec![PortraitEntry::default(); 212],
            },
            tables: ZoomboxTables::default(),
            menu: OptionMenu::default(),
            inner: Vec::new(),
            started: Vec::new(),
            randoms: std::collections::VecDeque::new(),
            acquired: Vec::new(),
            language: 0,
            buttons: [0; 6],
            stick: [0.0; 2],
            on_event: None,
        }
    }
}

impl DialogState for World {
    fn dialog(&self) -> &Dialog<World> {
        &self.dialog
    }
    fn dialog_mut(&mut self) -> &mut Dialog<World> {
        &mut self.dialog
    }
}

impl MarkerQuery for World {
    fn marker_id(&self, _marker: MarkerId) -> i32 {
        0
    }
}

impl ZoomboxListenerWorld for World {
    fn conversation_box_status(&mut self, _portrait: Portrait, _status: ZoomboxStatus) {}
    fn extra_box_status(&mut self, _portrait: Portrait, _status: ZoomboxStatus) {}
}

impl ZoomboxDataWorld for World {
    fn portrait_table(&self) -> &PortraitTable {
        &self.table
    }
    fn asset_type(&mut self, _asset: u16) -> u32 {
        0
    }
    fn is_track_playing(&mut self, _track: i32) -> bool {
        false
    }
    fn start_track_if_free(&mut self, track: i32) {
        self.started.push(track);
    }
    fn random_secondary_int(&mut self, low: i32, _high: i32) -> i32 {
        low
    }
    fn random_secondary_float(&mut self, low: f32, _high: f32) -> f32 {
        low
    }
    fn allocate_source(&mut self) -> SourceId {
        SourceId(0)
    }
    fn set_source_sound(&mut self, _source: SourceId, _sound: i32) {}
    fn set_source_volume(&mut self, _source: SourceId, _volume: u32) {}
    fn set_source_pitch(&mut self, _source: SourceId, _pitch: f32) {}
    fn set_source_release_policy(&mut self, _source: SourceId, _policy: ReleasePolicy) {}
    fn set_listener_mode(&mut self, _source: SourceId, _mode: ListenerMode) {}
    fn set_source_ducked(&mut self, _source: SourceId, _ducked: bool) {}
    fn is_sustained_sound(&mut self, _sound: i32) -> bool {
        false
    }
    fn start_source_envelope(&mut self, _source: SourceId, _a: f32, _h: f32, _d: f32) {}
    fn play_source(&mut self, _source: SourceId) {}
}

impl ZoomboxWorld for World {
    fn zoombox_buttons(&mut self, _menu_input: bool) -> ZoomboxButtons {
        ZoomboxButtons::default()
    }
    fn frame_delta(&mut self) -> f32 {
        0.5
    }
    fn unclamped_frame_delta(&mut self) -> f32 {
        0.5
    }
    fn intro_frame_delta(&mut self) -> f32 {
        0.5
    }
    fn frame_count(&mut self) -> i32 {
        0
    }
    fn sound_channel_ready(&mut self, _channel: i32) -> bool {
        false
    }
    fn play_box_sound(&mut self, _kind: i32, _set: i16) {}
    fn random_unit(&mut self) -> f32 {
        0.5
    }
    fn animation_mode_flag(&mut self) -> bool {
        false
    }
    fn marker_position(&mut self, _marker: MarkerId) -> ShortVec3 {
        ShortVec3::default()
    }
    fn speaker_expression_offset(&mut self, _portrait: Portrait) -> f32 {
        0.0
    }
    fn broadcast_message(&mut self, _message: i32, _argument: i32) {}
    fn glyph_width(&mut self, _font: i32, _ch: i32) -> i32 {
        8
    }
    fn game_mode(&mut self) -> i32 {
        0
    }
    fn frame_sub_mode(&mut self) -> i32 {
        0
    }
    fn progress_flag(&mut self, _flag: i32) -> bool {
        false
    }
    fn portrait_frame_count(&mut self, _asset: u16) -> u8 {
        14
    }
    fn new_voice_source(&mut self, _sound: i32, _priority: i32) -> SourceId {
        SourceId(1)
    }
    fn set_source_reverb(&mut self, _source: SourceId, _reverb: i32) {}
    fn release_source(&mut self, _source: SourceId) {}
    fn is_source_playing(&mut self, _source: SourceId) -> bool {
        false
    }
    fn stop_source(&mut self, _source: SourceId) {}
    fn set_source_falloff(&mut self, _source: SourceId, _falloff: i32) {}
    fn set_source_effect(&mut self, _source: SourceId, _effect: i32) {}
    fn stop_track(&mut self, _track: i32) {}
    fn zoombox_tables(&self) -> &ZoomboxTables {
        &self.tables
    }
}

impl OptionMenuServices for World {
    fn option_menu(&mut self, _at: OptionMenuAt) -> &mut OptionMenu {
        &mut self.menu
    }
    fn allocate_option_block(&mut self, _owner: ActorIndex, _block: i16) {}
    fn locate_option_menu(&mut self, _owner: ActorIndex, _block: i16) -> OptionMenuAt {
        AT
    }
    fn release_option_block(&mut self, _owner: ActorIndex, _block: i16) {}
    fn owner_marker(&mut self, _owner: ActorIndex) -> Option<MarkerId> {
        Some(MarkerId(7))
    }
    fn face_hold_frames(&mut self, _pad: usize) -> [i32; 6] {
        self.buttons
    }
    fn stick(&mut self, _pad: usize) -> [f32; 2] {
        self.stick
    }
    fn random_in(&mut self, _low: i32, _high: i32) -> i32 {
        self.randoms.pop_front().expect("a random number")
    }
    fn language(&mut self) -> i32 {
        self.language
    }
    fn acquire_strings(&mut self, asset: i16) -> Option<AssetData> {
        self.acquired.push(asset);
        Some(AssetData::from_vec(vec![1, 2, 3]))
    }
    fn find_menu_string(&mut self, _table: &AssetData, _id: i16) -> Option<TextRef> {
        None
    }
    fn release_strings(&mut self, _asset: i16) {}
    fn send_option_event(
        &mut self,
        _owner: Option<MarkerId>,
        _reply: OptionMenuAt,
        _index: i32,
        _event: OptionEvent,
    ) {
    }
    fn free_zoombox_block(&mut self, _zoombox: Box<Zoombox>) {}
    fn pause_menu_option_event(
        &mut self,
        _at: OptionMenuAt,
        _context: Option<MarkerId>,
        index: i32,
        event: OptionEvent,
    ) {
        self.inner.push((index, event));
        if let Some((on, state)) = self.on_event
            && on == event
        {
            self.menu.state = state;
        }
    }
    fn mole_training_option_event(
        &mut self,
        _at: OptionMenuAt,
        _context: Option<MarkerId>,
        _index: i32,
        _event: OptionEvent,
    ) {
    }
}

/// A menu whose inner handler is the pause menu's (the stand-in that records its events).
fn world_with_inner() -> World {
    let mut world = World::new();
    world.menu.inner = Some(OptionHandler::PauseMenu);
    world
}

#[test]
fn a_reset_sets_the_defaults_and_keeps_the_flags_it_does_not_clear() {
    let mut world = World::new();
    world.language = 3;
    world.menu.flags.set(MenuFlags::MOVING, true);
    world.menu.flags.set(MenuFlags::NO_TITLE, true);
    world.menu.mode = 2;
    reset_option_menu(
        &mut world,
        AT,
        OptionHandler::MessageOwner,
        Some(OptionHandler::ForwardOthers),
        7,
        Some(MarkerId(9)),
    );
    let menu = &world.menu;
    assert_eq!(world.acquired, [7]);
    assert_eq!(menu.strings_id, 7);
    assert_eq!(menu.language, 3);
    assert_eq!(menu.handler, Some(OptionHandler::MessageOwner));
    assert_eq!(menu.inner, Some(OptionHandler::ForwardOthers));
    assert_eq!(menu.context, Some(MarkerId(9)));
    assert_eq!((menu.box_x, menu.box_y), (0x2C, 0x1C));
    assert_eq!(menu.spacing, 50.0);
    assert_eq!((menu.box_scale, menu.box_open_extent), (1.0, 1.0));
    assert_eq!(menu.controller, 0);
    assert_eq!(menu.title_portrait, Portrait(13));
    assert!(menu.flags.contains(MenuFlags::MOVING), "not cleared");
    assert!(!menu.flags.contains(MenuFlags::NO_TITLE), "cleared");
    assert!(menu.mode_is(OptionMode::Confirm), "the mode stays");
    for option in &menu.options {
        assert_eq!(option.value, 0);
        assert_eq!(option.text, -1);
        assert_eq!(option.colour, [255; 3]);
        assert_eq!(option.portrait, Portrait(12));
    }
}

#[test]
fn the_toggle_handler_flips_a_value_and_tells_the_inner_handler() {
    let mut world = world_with_inner();
    world.menu.options[3].value = 0;
    toggle_then_forward(&mut world, AT, None, 3, OptionEvent::Toggled);
    assert_eq!(world.menu.options[3].value, 1);
    toggle_then_forward(&mut world, AT, None, 3, OptionEvent::Toggled);
    assert_eq!(world.menu.options[3].value, 0);
    assert_eq!(
        world.inner,
        [(3, OptionEvent::Toggled), (3, OptionEvent::Toggled)]
    );
    assert_eq!(world.started, [0x97, 0x96], "on, then off");
}

#[test]
fn a_toggle_of_an_option_that_cannot_be_selected_tells_the_inner_handler_and_keeps_the_value() {
    let mut world = world_with_inner();
    world.menu.options[1].value = -1;
    toggle_then_forward(&mut world, AT, None, 1, OptionEvent::Toggled);
    assert_eq!(world.menu.options[1].value, -1);
    assert_eq!(world.inner, [(1, OptionEvent::Toggled)]);
    assert_eq!(world.started, [0xF]);
}

#[test]
fn a_toggle_of_another_value_tells_no_one_and_plays_nothing() {
    let mut world = world_with_inner();
    world.menu.options[1].value = 2;
    toggle_then_forward(&mut world, AT, None, 1, OptionEvent::Toggled);
    assert_eq!(world.menu.options[1].value, 2);
    assert!(world.inner.is_empty());
    assert!(world.started.is_empty());
}

#[test]
fn the_toggle_handler_forwards_every_other_event_as_it_is() {
    let mut world = world_with_inner();
    toggle_then_forward(&mut world, AT, None, 2, OptionEvent::Chosen);
    assert_eq!(world.inner, [(2, OptionEvent::Chosen)]);
    assert!(world.started.is_empty());
}

#[test]
fn the_forwarding_handler_skips_the_toggle() {
    let mut world = world_with_inner();
    forward_others(&mut world, AT, None, 2, OptionEvent::Toggled);
    assert!(world.inner.is_empty());
    forward_others(&mut world, AT, None, 2, OptionEvent::Back);
    assert_eq!(world.inner, [(2, OptionEvent::Back)]);
}

/// Six options in a window of three.
fn windowed() -> OptionMenu {
    OptionMenu {
        visible_count: 3,
        option_count: 6,
        ..OptionMenu::default()
    }
}

#[test]
fn moving_down_past_the_window_scrolls_it_and_wraps_the_first_box() {
    let mut menu = windowed();
    for _ in 0..2 {
        assert!(menu.move_down());
    }
    assert_eq!(
        (menu.selected, menu.first_visible, menu.first_box),
        (2, 0, 0)
    );
    assert!(menu.move_down());
    assert_eq!(
        (menu.selected, menu.first_visible, menu.first_box),
        (3, 1, 1)
    );
    assert!(menu.move_down());
    assert!(menu.move_down());
    assert_eq!(
        (menu.selected, menu.first_visible, menu.first_box),
        (5, 3, 0)
    );
    assert!(!menu.move_down(), "the last option");
}

#[test]
fn moving_up_past_the_window_wraps_the_first_box_below_zero() {
    let mut menu = windowed();
    menu.selected = 1;
    menu.first_visible = 1;
    assert!(menu.move_up());
    assert_eq!(
        (menu.selected, menu.first_visible, menu.first_box),
        (0, 0, 2)
    );
    assert!(!menu.move_up(), "the first option");
}

#[test]
fn the_box_of_a_slot_wraps_once_in_both_directions() {
    let mut menu = windowed();
    menu.first_box = 2;
    assert_eq!(menu.box_index(0), 2);
    assert_eq!(menu.box_index(1), 0);
    assert_eq!(menu.box_index(2), 1);
    assert_eq!(menu.box_index(-3), 2);
    assert_eq!(
        menu.box_index(-6),
        -1,
        "past one wrap the original does not check"
    );
    menu.first_box = 0;
    assert_eq!(menu.box_index(-1), 2);
}

#[test]
fn an_option_outside_the_window_has_no_slot() {
    let mut menu = windowed();
    menu.first_visible = 2;
    assert_eq!(menu.slot_of_option(1), -1);
    assert_eq!(menu.slot_of_option(2), 0);
    assert_eq!(menu.slot_of_option(4), 2);
    assert_eq!(menu.slot_of_option(5), -1);
    assert_eq!(menu.option_of_slot(1), 3);
}

#[test]
fn the_setters_store_what_the_original_stores() {
    let mut menu = OptionMenu::default();
    menu.set_frozen(true);
    assert!(!menu.look.contains(super::MenuLook::FROZEN), "the inverse");
    menu.set_frozen(false);
    assert!(menu.look.contains(super::MenuLook::FROZEN));
    menu.set_right_side(true);
    assert!(menu.look.contains(super::MenuLook::RIGHT_SIDE));
    menu.set_mode(OptionMode::Display);
    assert!(menu.mode_is(OptionMode::Display));
    menu.set_option_count(4);
    assert_eq!(menu.option_count, 4);
}

#[test]
fn random_portraits_differ_by_asset_from_the_title_the_exclusions_and_each_other() {
    let mut world = World::new();
    // Rows 12 to 20 have the assets 5, 5, 6, 7, 7, 8, 9, 10, 11 (the blank asset 1 is left out).
    for (row, asset) in [
        (12, 5),
        (13, 5),
        (14, 6),
        (15, 7),
        (16, 7),
        (17, 8),
        (18, 9),
        (19, 10),
    ] {
        world.table.rows[row].asset = asset;
    }
    world.menu.option_count = 3;
    world.menu.title_portrait = Portrait(12);
    // 13 is the title's asset, 14 is excluded, 15 is taken, then 16 has the asset of 15, 17 is free.
    world.randoms = [13, 14, 15, 16, 17, 18, 40].into();
    pick_random_portraits(
        &mut world,
        AT,
        Some(&[Portrait(14), Portrait(-1), Portrait(18)]),
    );
    let chosen: Vec<Portrait> = world.menu.options[..3].iter().map(|o| o.portrait).collect();
    // The exclusion list ends at the -1: 18 is not excluded.
    assert_eq!(chosen, [Portrait(15), Portrait(17), Portrait(18)]);
}

#[test]
fn the_marked_answer_is_the_digit_of_the_marked_record() {
    let mut menu = OptionMenu::default();
    // The records start at the fourth byte; the first is a record of two bytes, then the marked one 0x8D
    // with the text '3' (the original's pointer lies one byte into the asset).
    let table = vec![0, 0, 0, 0, 0x10, 2, 0, 0, 0x8D, 1, b'3'];
    menu.strings = Some(super::MenuStrings(AssetData::from_vec(table)));
    assert_eq!(menu.marked_answer(), 2);
}

#[test]
fn a_box_at_its_place_keeps_its_height_and_a_box_that_moves_is_set() {
    let mut world = World::new();
    world.menu.visible_count = 3;
    world.menu.spacing = 33.0;
    world.menu.box_y = 20;
    for slot in 0..3 {
        let zoombox = Zoombox {
            y: 7,
            ..Zoombox::default()
        };
        world.menu.boxes[slot].zoombox = Some(Box::new(zoombox));
        // Box 0 and 1 are at their places (33 and 66), box 2 is below its place (99).
        world.menu.boxes[slot].y = 33.0 * (slot as f32 + 1.0);
    }
    world.menu.boxes[2].y = 120.0;
    world.menu.slide_boxes();
    let heights: Vec<i16> = (0..3)
        .map(|slot| world.menu.boxes[slot].zoombox.as_ref().unwrap().y)
        .collect();
    // The two at their places are not set; the third moved four up and is set to the menu's y plus its own.
    assert_eq!(heights, [7, 7, 20 + 116]);
    assert!(world.menu.flags.contains(MenuFlags::MOVING));
}

/// A menu of three boxes at the heights `ys`, spacing 50, each box with the alpha `alphas`.
fn sliding_world(ys: [f32; 3], alphas: [i16; 3]) -> World {
    let mut world = World::new();
    world.menu.visible_count = 3;
    world.menu.spacing = 50.0;
    for slot in 0..3 {
        let zoombox = Zoombox {
            alpha: alphas[slot],
            ..Zoombox::default()
        };
        world.menu.boxes[slot].zoombox = Some(Box::new(zoombox));
        world.menu.boxes[slot].y = ys[slot];
    }
    world
}

fn alphas(world: &World) -> [i16; 3] {
    std::array::from_fn(|slot| world.menu.boxes[slot].zoombox.as_ref().unwrap().alpha())
}

#[test]
fn the_fade_steps_down_from_exactly_20_and_not_from_19() {
    // The boxes are at their places (50, 100, 150): only the fade and the alphas change.
    for (fade, expected) in [(20, 0), (19, 19), (40, 0)] {
        let mut world = sliding_world([50.0, 100.0, 150.0], [100; 3]);
        world.menu.fade = fade;
        world.menu.slide_boxes();
        assert_eq!(world.menu.fade, expected, "fade {fade}");
    }
}

#[test]
fn the_alpha_of_a_box_in_the_window_rises_to_the_limit_and_the_alpha_outside_falls() {
    // In the window: 235 rises to 255, 236 stays.
    let mut world = sliding_world([50.0, 100.0, 150.0], [235, 236, 0]);
    world.menu.slide_boxes();
    assert_eq!(alphas(&world), [255, 236, 20]);
    // Outside (the box at 0 is below the window): 20 falls to 0, 19 stays.
    let mut world = sliding_world([0.0, 20.0, 190.0], [20, 19, 100]);
    world.menu.slide_boxes();
    assert_eq!(alphas(&world), [0, 19, 80]);
}

#[test]
fn a_box_exactly_on_the_edge_of_the_window_is_outside_it() {
    let low = 50.0 * 0.66_f32;
    let high = (3.0_f32 + 0.66) * 50.0;
    let mut world = sliding_world([low, high, 100.0], [100, 100, 100]);
    // The third box is at 100 with its place at 150: it is in the window.
    world.menu.slide_boxes();
    assert_eq!(alphas(&world), [80, 80, 120]);
}

#[test]
fn a_box_that_arrives_at_its_place_in_the_step_does_not_set_the_moving_flag() {
    // 54 and 46 are one step of 4 from their places (50 and 100 are the others'): arriving is not moving.
    let mut world = sliding_world([54.0, 100.0, 150.0], [100; 3]);
    world.menu.slide_boxes();
    assert!(!world.menu.flags.contains(MenuFlags::MOVING));
    assert_eq!(world.menu.boxes[0].y, 50.0);
    let mut world = sliding_world([46.0, 100.0, 150.0], [100; 3]);
    world.menu.slide_boxes();
    assert!(!world.menu.flags.contains(MenuFlags::MOVING));
    assert_eq!(world.menu.boxes[0].y, 50.0);
    // Five away is still moving.
    let mut world = sliding_world([55.0, 100.0, 150.0], [100; 3]);
    world.menu.slide_boxes();
    assert!(world.menu.flags.contains(MenuFlags::MOVING));
}

#[test]
fn a_box_is_refreshed_when_any_one_of_its_four_shown_things_differs() {
    fn world_with(change: impl Fn(&mut World)) -> World {
        let mut world = World::new();
        world.menu.visible_count = 3;
        world.menu.language = 1;
        world.language = 1;
        let option = &mut world.menu.options[0];
        option.text = 5;
        option.colour = [9, 8, 7];
        option.portrait = Portrait(7);
        world.menu.strings = Some(super::MenuStrings(AssetData::from_vec(vec![0; 4])));
        for row in [7, 8] {
            world.table.rows[row].voices = Some(vec![VoicePoint::default()]);
        }
        world.menu.boxes[0].zoombox = Some(Box::new(Zoombox::default()));
        world.menu.boxes[0].shown_text = 5;
        world.menu.boxes[0].shown_colour = [9, 8, 7];
        world.menu.boxes[0].shown_portrait = 7;
        change(&mut world);
        world
    }
    let refreshed = |world: &mut World| {
        super::boxes::refresh_box(world, AT, 0);
        world.menu.boxes[0].zoombox.as_ref().unwrap().color != Zoombox::default().color
    };
    assert!(!refreshed(&mut world_with(|_| {})), "nothing differs");
    assert!(
        refreshed(&mut world_with(|w| w.menu.boxes[0].shown_text = 4)),
        "the text"
    );
    assert!(
        refreshed(&mut world_with(|w| w.menu.boxes[0].shown_colour[2] = 0)),
        "the colour"
    );
    assert!(
        refreshed(&mut world_with(|w| w.menu.boxes[0].shown_portrait = 8)),
        "the portrait"
    );
    assert!(
        refreshed(&mut world_with(|w| w.language = 2)),
        "the language"
    );
}

#[test]
fn the_title_cycle_wraps_only_past_its_last_text() {
    let mut world = World::new();
    world.menu.title = Some(Box::new(Zoombox::default()));
    world.menu.title_first = 1;
    world.menu.title_last = 3;
    world.menu.title_period = 2.0;
    world.menu.strings = Some(super::MenuStrings(AssetData::from_vec(vec![0; 4])));
    // From 2 to 3 (the last, not past it), then past it to the one before the first.
    world.menu.title_text = 2;
    super::boxes::cycle_title(&mut world, AT);
    assert_eq!(world.menu.title_text, 3);
    world.menu.title_timer = 0.0;
    super::boxes::cycle_title(&mut world, AT);
    assert_eq!(world.menu.title_text, 0);
}

/// A menu in the choosing state whose input is ready, with the pause menu's handler and a title whose page is done
/// (so that the end of the update reports it, unless the update returns before).
fn choosing_world() -> World {
    let mut world = World::new();
    world.menu.state = OptionMenuState::Choosing;
    world.menu.visible_count = 3;
    world.menu.handler = Some(OptionHandler::PauseMenu);
    world.menu.controller = 0;
    world.menu.strings = Some(super::MenuStrings(AssetData::from_vec(vec![0; 4])));
    for slot in 0..3 {
        world.menu.boxes[slot].zoombox = Some(Box::new(Zoombox::default()));
        world.menu.boxes[slot].y = 50.0 * (slot as f32 + 1.0);
    }
    let title = Zoombox {
        status: ZoomboxStatus::PAGE_DONE,
        ..Zoombox::default()
    };
    world.menu.title = Some(Box::new(title));
    world
}

fn events(world: &World) -> Vec<OptionEvent> {
    world.inner.iter().map(|(_, event)| *event).collect()
}

#[test]
fn a_chosen_option_the_handler_takes_ends_the_update_before_the_title_is_reported() {
    let mut world = choosing_world();
    world.menu.set_mode(OptionMode::Pick);
    world.menu.options[0].value = -1;
    world.buttons[0] = 1;
    update_option_menu(&mut world, AT);
    assert_eq!(events(&world), [OptionEvent::Chosen]);
}

#[test]
fn a_state_the_handler_sets_during_the_buttons_still_reports_the_title() {
    let mut world = choosing_world();
    world.menu.set_mode(OptionMode::Confirm);
    world.buttons[1] = 1;
    world.on_event = Some((OptionEvent::Back, OptionMenuState::ShowingOthers));
    update_option_menu(&mut world, AT);
    assert_eq!(events(&world), [OptionEvent::Back, OptionEvent::TitleShown]);
}

#[test]
fn the_title_is_reported_once_while_choosing() {
    let mut world = choosing_world();
    world.menu.input_delay = 1.0;
    update_option_menu(&mut world, AT);
    assert_eq!(events(&world), [OptionEvent::TitleShown]);
}

#[test]
fn the_stick_at_exactly_the_threshold_neither_releases_nor_moves() {
    // Held at exactly 0.8 stays held; released only below it.
    let mut world = choosing_world();
    world.menu.set_mode(OptionMode::Confirm);
    world.menu.set_others_hidden(true);
    world.menu.flags.set(MenuFlags::STICK_HELD, true);
    world.stick = [0.8, 0.0];
    update_option_menu(&mut world, AT);
    assert!(world.menu.flags.contains(MenuFlags::STICK_HELD));
    world.stick = [0.79, 0.0];
    update_option_menu(&mut world, AT);
    assert!(!world.menu.flags.contains(MenuFlags::STICK_HELD));
    // At -0.8 nothing is sent, at -0.81 the left event is.
    let mut world = choosing_world();
    world.menu.set_mode(OptionMode::Confirm);
    world.menu.set_others_hidden(true);
    world.stick = [-0.8, 0.0];
    update_option_menu(&mut world, AT);
    assert!(!events(&world).contains(&OptionEvent::Left));
    world.stick = [-0.81, 0.0];
    update_option_menu(&mut world, AT);
    assert!(events(&world).contains(&OptionEvent::Left));
}

#[test]
fn a_menu_without_a_ready_pad_counts_its_delay_down_only_while_it_is_positive() {
    let mut world = choosing_world();
    world.menu.controller = -1;
    world.menu.input_delay = 0.0;
    update_option_menu(&mut world, AT);
    assert_eq!(world.menu.input_delay, 0.0);
    world.menu.input_delay = 1.0;
    update_option_menu(&mut world, AT);
    assert_eq!(world.menu.input_delay, 0.5);
}
