//! Unit tests of the pause menu that the oracle cannot reach: the handler of the option menu's events (the
//! harness has no interior pointer for it), the decisions between two calls of the same service, the panic
//! messages and the small tables.

use std::rc::Rc;

use bt_assets::cache::AssetData;
use bt_audio::sfx::{ListenerMode, ReleasePolicy, SourceId};
use bt_render::gfx::display_list::DisplayList;
use bt_render::sprite::frame_animator::AnimationKey;

use super::totals::{current_level_page, level_of_page};
use super::*;
use crate::actors::framework::array::ActorIndex;
use crate::actors::framework::markers::MarkerId;
use crate::subsystems::dialog::zoombox::frame::{
    ZoomboxButtons, ZoomboxListenerWorld, ZoomboxWorld,
};
use crate::subsystems::dialog::zoombox::record::{TextLine, Zoombox};
use crate::subsystems::dialog::zoombox::tables::ZoomboxTables;
use crate::subsystems::dialog::zoombox_data::{PortraitEntry, PortraitTable, ZoomboxDataWorld};
use crate::subsystems::dialog::{Dialog, DialogState, MarkerQuery};
use crate::subsystems::ui::option_menu::{OptionMenuServices, OptionMenuState};
use bt_core::math::vec3::ShortVec3;

/// A world that records the effects (as text) and answers the questions from fields.
struct World {
    dialog: Dialog<World>,
    table: PortraitTable,
    tables: ZoomboxTables,
    pause: PauseMenu,
    pause_tables: Rc<PauseTables>,
    log: Vec<String>,
    multiplayer: bool,
    replay: bool,
    panes: i32,
    players: i32,
    open_levels: Vec<i32>,
    abilities: Vec<i32>,
    items: [i32; 0x80],
    map: i32,
    chuffy: u32,
    entered: u8,
    animator: u8,
    stick: f32,
    slot_state: i32,
    counter_variant: i32,
    item_total: i32,
}

impl World {
    fn new() -> World {
        let row = |action: u8, page: u8, confirm: bool| PauseOptionRow {
            portrait: 3,
            text: 10 + action,
            action,
            page,
            confirm,
        };
        let tables = PauseTables {
            variants: vec![
                PauseVariantRow {
                    strings: 0x100,
                    header_motion: 2,
                    rows: vec![
                        row(0, 0, false),
                        row(1, 1, false),
                        row(2, 0, true),
                        row(3, 0, true),
                        row(4, 0, false),
                    ],
                };
                7
            ],
            ..PauseTables::default()
        };
        let mut tables = tables;
        tables.slide_steps = vec![0; SLIDE_STEPS];
        tables.variants[1].rows = vec![row(9, 0, false), row(1, 0xE, false)];
        tables.level_pages = vec![
            LevelPageRow { level: 3, page: 5 },
            LevelPageRow { level: 7, page: 9 },
            LevelPageRow { level: 0, page: 2 },
        ];
        World {
            dialog: Dialog::default(),
            table: PortraitTable {
                rows: vec![PortraitEntry::default(); 212],
            },
            tables: ZoomboxTables::default(),
            pause: PauseMenu::default(),
            pause_tables: Rc::new(tables),
            log: Vec::new(),
            multiplayer: false,
            replay: false,
            panes: 1,
            players: 2,
            open_levels: Vec::new(),
            abilities: Vec::new(),
            items: [0; 0x80],
            map: 0,
            chuffy: 0,
            entered: 0,
            animator: 1,
            stick: 0.0,
            slot_state: 0,
            counter_variant: 0,
            item_total: 0,
        }
    }

    fn record(&mut self, text: impl Into<String>) {
        self.log.push(text.into());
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
    fn start_track_if_free(&mut self, _track: i32) {}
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
        &mut self.pause.options
    }
    fn allocate_option_block(&mut self, _owner: ActorIndex, _block: i16) {}
    fn locate_option_menu(&mut self, _owner: ActorIndex, _block: i16) -> OptionMenuAt {
        AT
    }
    fn release_option_block(&mut self, _owner: ActorIndex, _block: i16) {}
    fn owner_marker(&mut self, _owner: ActorIndex) -> Option<MarkerId> {
        None
    }
    fn face_hold_frames(&mut self, _pad: usize) -> [i32; 6] {
        [0; 6]
    }
    fn stick(&mut self, _pad: usize) -> [f32; 2] {
        [0.0; 2]
    }
    fn random_in(&mut self, low: i32, _high: i32) -> i32 {
        low
    }
    fn language(&mut self) -> i32 {
        0
    }
    fn acquire_strings(&mut self, asset: i16) -> Option<AssetData> {
        self.record(format!("acquire_strings({asset})"));
        Some(AssetData::from_vec(vec![1, 2, 3]))
    }
    fn find_menu_string(&mut self, _table: &AssetData, _id: i16) -> Option<TextRef> {
        None
    }
    fn release_strings(&mut self, asset: i16) {
        self.record(format!("release_strings({asset})"));
    }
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
        _index: i32,
        _event: OptionEvent,
    ) {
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

impl ZoomboxDrawWorld for World {
    fn reset_dialog_picture_placement(&mut self) {}
    fn set_dialog_picture_origin(&mut self, _x: i32, _y: i32) {}
    fn set_dialog_picture_scale(&mut self, _scale: f32) {}
    fn draw_dialog_model(&mut self, _gfx: &mut DisplayList, _w: f32, _mirror: i32, _alpha: i32) {}
    fn draw_dialog_sprite(
        &mut self,
        _gfx: &mut DisplayList,
        _portrait: i32,
        _frame: i32,
        _dx: f32,
        _dy: f32,
        _alpha: i32,
        _mirror: i32,
    ) {
    }
    fn printer_reset(&mut self) {}
    fn printer_color(&mut self, _r: i32, _g: i32, _b: i32) {}
    fn printer_alpha(&mut self, _alpha: i32) {}
    fn printer_font(&mut self, _font: i32) {}
    fn printer_clip(&mut self, _clip: i32) {}
    fn print_line(&mut self, _x: i32, _y: i32, _slot: usize, _line: &TextLine) {}
    fn append_icon(&mut self, _line: &mut TextLine, _sprite: i16, _size: i32) {}
}

impl PauseMenuServices for World {
    fn pause_menu(&mut self) -> &mut PauseMenu {
        &mut self.pause
    }
    fn pause_tables(&mut self) -> Rc<PauseTables> {
        Rc::clone(&self.pause_tables)
    }
    fn update_counters(&mut self) {}
    fn update_dialog_frame(&mut self) {}
    fn advance_animators(&mut self) {}
    fn start_hold_frames(&mut self, _pad: u8) -> i32 {
        0
    }
    fn b_hold_frames(&mut self, _pad: u8) -> i32 {
        0
    }
    fn pad_stick(&mut self, _pad: u8) -> [f32; 2] {
        [self.stick, 0.0]
    }
    fn step_timer(&mut self, _timer: &mut f32) -> bool {
        false
    }
    fn frame_seconds(&mut self) -> f32 {
        0.5
    }
    fn play_sound_list(&mut self, sound: i32) {
        self.record(format!("play_sound_list({sound})"));
    }
    fn play_sound_set(&mut self, sound: i32, volume: i32) {
        self.record(format!("play_sound_set({sound}, {volume:#x})"));
    }
    fn fade_non_theme_tracks(&mut self, track: i32, time: i32, mode: i32) {
        self.record(format!("fade_non_theme_tracks({track}, {time:#x}, {mode})"));
    }
    fn add_duck(&mut self, request: u32) {
        self.record(format!("add_duck({request})"));
    }
    fn remove_duck(&mut self, request: u32) {
        self.record(format!("remove_duck({request})"));
    }
    fn play_dedicated_track(&mut self, track: i32) {
        self.record(format!("play_dedicated_track({track:#x})"));
    }
    fn stop_dedicated_track(&mut self) {
        self.record("stop_dedicated_track");
    }
    fn stop_theme(&mut self) {
        self.record("stop_theme");
    }
    fn fade_track(&mut self, track: i32, from: i32, time: i32) {
        self.record(format!("fade_track({track:#x}, {from}, {time:#x})"));
    }
    fn stop_track_at_zero(&mut self, track: i32) {
        self.record(format!("stop_track_at_zero({track:#x})"));
    }
    fn start_track_at(&mut self, track: i32) {
        self.record(format!("start_track_at({track:#x})"));
    }
    fn start_track_when_free(&mut self, track: i32) {
        self.record(format!("start_track_when_free({track:#x})"));
    }
    fn set_default_pitch(&mut self, pitch: f32) {
        self.record(format!("set_default_pitch({pitch})"));
    }
    fn play_sound_script(&mut self, _script: &PauseSoundScript) {
        self.record("play_sound_script");
    }
    fn dialog_next_page(&mut self) {
        self.record("dialog_next_page");
    }
    fn dialog_previous_page(&mut self) {
        self.record("dialog_previous_page");
    }
    fn stop_rumble(&mut self) {
        self.record("stop_rumble");
    }
    fn quit_to_menu(&mut self) {
        self.record("quit_to_menu");
    }
    fn restart_game(&mut self) {
        self.record("restart_game");
    }
    fn game_over_done(&mut self) {
        self.record("game_over_done");
    }
    fn in_replay_mode(&mut self) -> bool {
        self.replay
    }
    fn in_multiplayer(&mut self) -> bool {
        self.multiplayer
    }
    fn player_count(&mut self) -> i32 {
        self.players
    }
    fn camera_pane_count(&mut self) -> i32 {
        self.panes
    }
    fn begin_save_write(&mut self) {
        self.record("begin_save_write");
    }
    fn set_warp_transition(&mut self, transition: i32, entry: i32) {
        self.record(format!("set_warp_transition({transition}, {entry})"));
    }
    fn current_map(&mut self) -> i32 {
        self.map
    }
    fn chuffy_level(&mut self) -> u32 {
        self.chuffy
    }
    fn last_entered_level(&mut self) -> u8 {
        self.entered
    }
    fn level_open(&mut self, level: i32) -> bool {
        self.open_levels.contains(&level)
    }
    fn ability_learned(&mut self, ability: i32) -> bool {
        self.abilities.contains(&ability)
    }
    fn item_count(&mut self, item: i32) -> i32 {
        self.items[item as usize & 0x7F]
    }
    fn item_counter(&mut self, _item: i32) -> i32 {
        0
    }
    fn item_total(&mut self, _item: i32) -> i32 {
        self.item_total
    }
    fn counter_style(&mut self, _counter: i32) -> i32 {
        0
    }
    fn counter_variant(&mut self, _counter: i32) -> i32 {
        self.counter_variant
    }
    fn jinjo_count(&mut self, _colour: i32) -> i32 {
        0
    }
    fn jinjo_total(&mut self, _colour: i32) -> i32 {
        0
    }
    fn collected_in_level(&mut self, _item_type: i32, _level: i32) -> i32 {
        0
    }
    fn level_capacity(&mut self, _item_type: i32, _level: i32) -> i32 {
        0
    }
    fn collected_total(&mut self, _item_type: i32) -> i32 {
        0
    }
    fn level_seconds(&mut self, _level: i32) -> i32 {
        0
    }
    fn total_seconds(&mut self) -> i32 {
        0
    }
    fn show_health_display(&mut self, shown: i32) {
        self.record(format!("show_health_display({shown})"));
    }
    fn show_air_meter(&mut self, shown: i32) {
        self.record(format!("show_air_meter({shown})"));
    }
    fn show_counter(&mut self, item: i32, value: i32, extra: i32) {
        self.record(format!("show_counter({item:#x}, {value}, {extra})"));
    }
    fn hide_counter(&mut self, item: i32) {
        self.record(format!("hide_counter({item:#x})"));
    }
    fn show_in_slot(&mut self, value: i32, slot: i32, style: i32, variant: i32) {
        self.record(format!("show_in_slot({value}, {slot}, {style}, {variant})"));
    }
    fn set_slot_extra(&mut self, slot: i32, extra: i32) {
        self.record(format!("set_slot_extra({slot}, {extra})"));
    }
    fn restyle_slot(&mut self, slot: i32, style: i32) {
        self.record(format!("restyle_slot({slot}, {style})"));
    }
    fn slide_out_slot(&mut self, _slot: i32, _style: i32) {}
    fn slot_state(&mut self, _slot: i32, _style: i32) -> i32 {
        self.slot_state
    }
    fn slot_settled(&mut self, _slot: i32, _style: i32) -> i32 {
        0
    }
    fn create_animator(&mut self, _asset: i32) -> u8 {
        self.animator
    }
    fn set_animator_duration(&mut self, _animator: u8, _duration: f32) {}
    fn set_animator_keys(&mut self, _animator: u8, _keys: &[AnimationKey], _count: i32) {}
    fn animator_frame(&mut self, _animator: u8) -> i32 {
        0
    }
    fn destroy_animator(&mut self, _animator: u8) {}
    fn sprite_image(&mut self, _asset: i32) -> PauseImage {
        PauseImage::default()
    }
    fn set_sprite_size(&mut self, _width: i32, _height: i32) {}
    fn draw_sprite(
        &mut self,
        _gfx: &mut DisplayList,
        _image: &PauseImage,
        _frame: i32,
        _x: i32,
        _y: i32,
    ) {
    }
    fn begin_kerned_text(&mut self) {}
    fn set_gradient_asset(&mut self, _asset: i32) {}
    fn draw_kerned_text(&mut self, _gfx: &mut DisplayList, _y: i32, _text: Option<TextRef>) {}
    fn set_env_alpha(&mut self, alpha: i32) {
        self.record(format!("set_env_alpha({alpha})"));
    }
    fn draw_screen_image(
        &mut self,
        _gfx: &mut DisplayList,
        _position: [f32; 2],
        _angle: f32,
        _scale: f32,
        _image: &PauseImage,
    ) {
    }
}

/// A world with the options page open and the menu choosing.
fn choosing() -> World {
    let mut world = World::new();
    world.pause.page = PausePage::Main;
    world.pause.confirm_first = 5;
    world.pause.confirm_jingle = 6;
    world.pause.confirm_end = 7;
    world.pause.options.state = OptionMenuState::Choosing;
    world.pause.options.visible_count = 5;
    world.pause.options.option_count = 5;
    world
}

// ---------------------------------------------------------------- the small enums

#[test]
fn the_numbers_name_the_pages_the_exits_the_variants_and_the_actions() {
    for number in 0..=5 {
        assert_eq!(
            PausePage::from_number(number).map(|p| p as u8),
            Some(number)
        );
    }
    assert_eq!(PausePage::from_number(6), None);
    for number in 0..=4 {
        assert_eq!(
            PauseExit::from_number(number).map(|e| e as u8),
            Some(number)
        );
    }
    assert_eq!(PauseExit::from_number(5), None);
    for number in 0..=6 {
        assert_eq!(
            PauseVariant::from_number(number).map(|v| v as i8),
            Some(number)
        );
        assert_eq!(
            PauseVariant::from_number(number).map(PauseVariant::index),
            Some(number as usize)
        );
    }
    assert_eq!(PauseVariant::from_number(7), None);
    assert_eq!(PauseVariant::from_number(-1), None);
    assert_eq!(PauseAction::from_byte(0), Some(PauseAction::Resume));
    assert_eq!(PauseAction::from_byte(1), Some(PauseAction::ShowTotals));
    assert_eq!(PauseAction::from_byte(2), Some(PauseAction::GameOver));
    assert_eq!(PauseAction::from_byte(3), Some(PauseAction::Quit));
    assert_eq!(PauseAction::from_byte(4), Some(PauseAction::Restart));
    assert_eq!(PauseAction::from_byte(5), None);
}

#[test]
fn the_slide_distance_sums_the_first_ten_steps_and_wraps() {
    let mut tables = PauseTables {
        slide_steps: (1..=12).collect(),
        ..PauseTables::default()
    };
    assert_eq!(tables.slide_distance(), 55);
    tables.slide_steps = vec![100, 100];
    assert_eq!(
        tables.slide_distance(),
        -56,
        "the sum wraps like a signed byte"
    );
}

// ---------------------------------------------------------------- the game-over fade

#[test]
fn the_game_over_fade_runs_at_200_per_second_and_stops_at_the_ends() {
    let mut menu = PauseMenu::default();
    menu.start_game_over_fade();
    assert_eq!((menu.game_over_alpha, menu.game_over_fading_in), (0, true));
    menu.fade_game_over(0.25);
    assert_eq!(menu.game_over_alpha, 50);
    menu.fade_game_over(0.75);
    assert_eq!(menu.game_over_alpha, 200);
    menu.fade_game_over(0.5);
    assert_eq!(menu.game_over_alpha, 255, "past the end it stops at 255");
    menu.game_over_alpha = 0;
    menu.fade_game_over(1.0);
    assert_eq!(menu.game_over_alpha, 200, "exactly 200 a second");
    menu.game_over_alpha = 255;
    menu.fade_game_over(0.5);
    assert_eq!(menu.game_over_alpha, 255, "a full alpha stays");
    menu.game_over_fading_in = false;
    menu.fade_game_over(0.25);
    assert_eq!(menu.game_over_alpha, 205);
    menu.game_over_alpha = 255;
    menu.fade_game_over(1.0);
    assert_eq!(menu.game_over_alpha, 55, "exactly 200 a second out");
    menu.fade_game_over(10.0);
    assert_eq!(menu.game_over_alpha, 0, "out stops at 0");
    menu.fade_game_over(1.0);
    assert_eq!(menu.game_over_alpha, 0);
}

#[test]
fn a_fade_at_its_end_does_not_step_even_with_a_huge_frame_time() {
    // A step of 200 a second over 200 seconds wraps the 16-bit alpha: only the guard keeps the end value.
    let mut menu = PauseMenu::default();
    menu.start_game_over_fade();
    menu.game_over_alpha = 0xFF;
    menu.fade_game_over(200.0);
    assert_eq!(menu.game_over_alpha, 0xFF);
    menu.game_over_fading_in = false;
    menu.game_over_alpha = 0;
    menu.fade_game_over(200.0);
    assert_eq!(menu.game_over_alpha, 0);
}

#[test]
fn the_game_over_fade_in_does_not_start_above_255() {
    let mut menu = PauseMenu {
        game_over_fading_in: true,
        game_over_alpha: 0x100,
        ..PauseMenu::default()
    };
    menu.fade_game_over(1.0);
    assert_eq!(menu.game_over_alpha, 0xFF, "0x100 and above clamp");
    menu.game_over_alpha = 0xFF;
    menu.fade_game_over(1.0);
    assert_eq!(menu.game_over_alpha, 0xFF);
}

#[test]
fn the_arrows_keep_the_animators_that_were_made_and_forget_the_zero() {
    let mut world = World::new();
    world.animator = 1;
    header::create_arrows(&mut world);
    assert_eq!(
        (world.pause.b_arrow, world.pause.stick_arrows),
        (Some(1), Some(1))
    );
    world.animator = 0;
    header::create_arrows(&mut world);
    assert_eq!(
        (world.pause.b_arrow, world.pause.stick_arrows),
        (None, None)
    );
    world.animator = 9;
    world.pause.slide_distance = 40;
    header::create_arrows(&mut world);
    assert_eq!(
        (world.pause.b_arrow, world.pause.stick_arrows),
        (Some(9), Some(9))
    );
    assert_eq!(world.pause.left.position, -40);
    assert_eq!(world.pause.right, world.pause.left);
    assert_eq!(world.pause.b, world.pause.left);
}

// ---------------------------------------------------------------- the option menu's events

#[test]
fn the_opened_event_fills_the_texts_and_selects_the_chosen_option() {
    let mut world = choosing();
    world.pause.chosen = 2;
    on_option_event(&mut world, 0, OptionEvent::Opened);
    let options = &world.pause.options;
    for (index, row) in world
        .pause_tables
        .variant(PauseVariant::Plain)
        .rows
        .iter()
        .enumerate()
    {
        assert_eq!(options.options[index].text, i16::from(row.text));
    }
    assert_eq!(options.selected, 2);
}

#[test]
fn the_chosen_event_runs_the_options_action() {
    let mut world = choosing();
    on_option_event(&mut world, 0, OptionEvent::Chosen);
    assert_eq!(world.pause.exit, PauseExit::Resume);
    assert_eq!(world.pause.chosen, 0);
    on_option_event(&mut world, 3, OptionEvent::Chosen);
    assert_eq!(world.pause.exit, PauseExit::Quit);
    assert_eq!(world.log, ["quit_to_menu"]);
    assert_eq!(world.pause.chosen, 3);
    on_option_event(&mut world, 4, OptionEvent::Chosen);
    assert_eq!(world.pause.exit, PauseExit::Restart);
    assert_eq!(world.log, ["quit_to_menu", "restart_game"]);
    assert_eq!(world.pause.chosen, 4);
}

#[test]
fn an_unknown_action_changes_nothing_but_the_remembered_option() {
    let mut world = choosing();
    world.pause.variant = PauseVariant::WithItems;
    choose(&mut world, 0);
    assert_eq!(world.pause.exit, PauseExit::None);
    assert_eq!(world.pause.page, PausePage::Main);
    assert!(world.log.is_empty());
    assert_eq!(world.pause.chosen, 0);
}

#[test]
fn the_totals_action_opens_the_totals_page_of_the_row_or_of_the_level() {
    let mut world = World::new();
    world.pause.page = PausePage::Opening;
    choose(&mut world, 1);
    assert_eq!(world.pause.totals_page, TotalsPage(1));
    assert_eq!(world.pause.page, PausePage::Totals);
    assert_eq!(world.pause.header_motion, 1);
    assert_eq!(world.pause.timer, 0.2);
    assert_eq!(world.pause.sound_delay, 0xB);
    assert!(world.log.contains(&"play_sound_set(4, 0x4650)".to_string()));
    assert_eq!(world.pause.chosen, 1);
}

#[test]
fn a_totals_row_beyond_the_pages_opens_the_page_of_the_current_level() {
    let mut world = World::new();
    world.pause.page = PausePage::Opening;
    world.pause.variant = PauseVariant::WithItems;
    world.entered = 7;
    choose(&mut world, 1);
    assert_eq!(world.pause.page, PausePage::Totals);
    assert_eq!(world.pause.totals_page, TotalsPage(9));
    assert_eq!(world.pause.chosen, 1);
}

#[test]
fn the_current_levels_page_follows_the_map() {
    let mut world = World::new();
    world.entered = 3;
    assert_eq!(current_level_page(&mut world), 5);
    world.entered = 7;
    assert_eq!(current_level_page(&mut world), 9);
    world.entered = 8;
    assert_eq!(
        current_level_page(&mut world),
        2,
        "the terminator matches any level"
    );
    world.chuffy = 3;
    assert_eq!(
        current_level_page(&mut world),
        2,
        "elsewhere Chuffy's level is not used"
    );
    for map in [0xD0, 0x121] {
        world.map = map;
        assert_eq!(current_level_page(&mut world), 5, "map {map:#x}");
    }
    world.map = 0xD1;
    assert_eq!(current_level_page(&mut world), 2);
    world.map = 0x120;
    assert_eq!(current_level_page(&mut world), 2);
}

#[test]
fn the_level_of_a_page_stops_at_the_terminator() {
    let world = World::new();
    let tables = &world.pause_tables;
    assert_eq!(level_of_page(tables, 5), 3);
    assert_eq!(level_of_page(tables, 9), 7);
    assert_eq!(level_of_page(tables, 4), 0);
}

#[test]
#[should_panic(expected = "pause menu: the level pages' table has no rows")]
fn an_empty_level_page_table_panics() {
    let mut world = World::new();
    let mut tables = (*world.pause_tables).clone();
    tables.level_pages.clear();
    world.pause_tables = Rc::new(tables);
    current_level_page(&mut world);
}

#[test]
fn the_game_over_action_enters_the_game_over_page_with_its_music() {
    let mut world = World::new();
    world.pause.page = PausePage::Opening;
    choose(&mut world, 2);
    assert_eq!(world.pause.page, PausePage::GameOver);
    assert_eq!(world.pause.timer, 5.0);
    assert_eq!(world.pause.game_over_alpha, 0);
    assert!(world.pause.game_over_fading_in);
    assert_eq!(
        world.log,
        [
            "fade_track(0x24, 0, 0x7d0)",
            "stop_track_at_zero(0x24)",
            "start_track_at(0x12)"
        ]
    );
}

#[test]
#[should_panic(expected = "pause menu: an option index beside the variant's rows")]
fn an_option_beside_the_rows_panics() {
    let mut world = choosing();
    choose(&mut world, 5);
}

#[test]
#[should_panic(expected = "pause menu: an option index beside the variant's rows")]
fn a_negative_option_panics() {
    let mut world = choosing();
    choose(&mut world, -1);
}

#[test]
fn the_cancelled_event_resumes() {
    let mut world = choosing();
    on_option_event(&mut world, 0, OptionEvent::Cancelled);
    assert_eq!(world.pause.exit, PauseExit::Resume);
}

#[test]
fn the_other_events_do_nothing() {
    let mut world = choosing();
    on_option_event(&mut world, 0, OptionEvent::Toggled);
    assert_eq!(world.pause.exit, PauseExit::None);
    assert!(world.log.is_empty());
}

#[test]
fn a_confirmed_row_without_confirmation_closes_the_menu() {
    let mut world = choosing();
    world.pause.header_motion = 3;
    on_option_event(&mut world, 0, OptionEvent::Confirmed);
    assert_eq!(world.pause.options.state, OptionMenuState::Closing);
    assert_eq!(world.pause.header_motion, 0);
    assert_eq!(world.pause.confirm_text, 0);
    assert!(
        world.log.is_empty(),
        "no jingle: the text is not the jingle's"
    );
    assert!(
        !world
            .pause
            .options
            .flags
            .contains(super::super::option_menu::MenuFlags::CANCELLED),
        "a confirmed option closes the menu as chosen"
    );
}

#[test]
fn closing_in_the_jingle_text_plays_the_jingle() {
    let mut world = choosing();
    world.pause.confirm_text = 6;
    on_option_event(&mut world, 2, OptionEvent::Confirmed);
    assert_eq!(world.pause.options.state, OptionMenuState::Closing);
    assert_eq!(world.log, ["play_sound_list(6)"]);
    assert_eq!(world.pause.confirm_text, 0);
}

#[test]
fn a_closed_menu_keeps_the_confirmation() {
    let mut world = choosing();
    world.pause.options.state = OptionMenuState::Closing;
    world.pause.header_motion = 3;
    world.pause.confirm_text = 6;
    on_option_event(&mut world, 2, OptionEvent::Confirmed);
    assert_eq!(world.pause.header_motion, 3);
    assert_eq!(world.pause.confirm_text, 6);
    assert!(world.log.is_empty());
}

#[test]
fn a_confirmed_row_that_asks_hides_the_others_and_starts_the_confirmation() {
    let mut world = choosing();
    world.pause.options.selected = 3;
    on_option_event(&mut world, 3, OptionEvent::Confirmed);
    assert_eq!(world.pause.options.state, OptionMenuState::HidingOthers);
    assert_eq!(world.pause.chosen, 3);
    assert_eq!(world.pause.confirm_text, 5, "7 wraps to the first text, 5");
    assert_eq!(world.pause.timer, 1.5);
    assert_eq!(world.pause.options.options[3].text, 5);
    assert!(world.log.is_empty(), "only the game over saves");
}

#[test]
fn the_confirmation_starts_one_past_the_seventh_text() {
    let mut world = choosing();
    world.pause.confirm_end = 12;
    world.pause.options.selected = 3;
    on_option_event(&mut world, 3, OptionEvent::Confirmed);
    assert_eq!(world.pause.confirm_text, 8);
    assert_eq!(world.pause.options.options[3].text, 8);
}

#[test]
fn asking_for_the_game_over_saves_and_starts_its_music() {
    let mut world = choosing();
    world.pause.options.selected = 2;
    on_option_event(&mut world, 2, OptionEvent::Confirmed);
    assert_eq!(
        world.log,
        ["start_track_when_free(0xe)", "begin_save_write"]
    );
    assert_eq!(world.pause.chosen, 2);
}

#[test]
fn the_confirmation_texts_wrap_at_the_end() {
    let mut world = choosing();
    world.pause.chosen = 2;
    world.pause.confirm_text = 5;
    next_confirm_text(&mut world);
    assert_eq!(world.pause.confirm_text, 6);
    assert_eq!(world.pause.options.options[2].text, 6);
    next_confirm_text(&mut world);
    assert_eq!(
        world.pause.confirm_text, 5,
        "7 is the end: back to the first"
    );
    assert_eq!(world.pause.options.options[2].text, 5);
    assert_eq!(world.pause.timer, 1.5);
}

#[test]
fn backing_out_without_a_confirmation_closes_the_menu_as_cancelled() {
    let mut world = choosing();
    world.pause.header_motion = 3;
    on_option_event(&mut world, 0, OptionEvent::Back);
    assert_eq!(world.pause.options.state, OptionMenuState::Closing);
    assert!(
        world
            .pause
            .options
            .flags
            .contains(super::super::option_menu::MenuFlags::CANCELLED)
    );
    assert_eq!(world.pause.header_motion, 0);
}

#[test]
fn backing_out_of_the_confirmation_shows_the_others_again() {
    let mut world = choosing();
    world.pause.confirm_text = 6;
    world.pause.options.selected = 3;
    let slot = world
        .pause
        .options
        .box_of_slot(world.pause.options.slot_of_option(3));
    world.pause.options.boxes[slot].zoombox = Some(Box::new(Zoombox::default()));
    on_option_event(&mut world, 3, OptionEvent::Back);
    assert_eq!(world.pause.options.state, OptionMenuState::ShowingOthers);
    assert_eq!(world.pause.confirm_text, 0);
    assert_eq!(world.log, ["play_sound_list(7)"]);
    assert_eq!(
        world.pause.options.options[3].text, 13,
        "the row's own text again"
    );
}

#[test]
fn backing_out_of_another_confirmation_text_plays_nothing() {
    let mut world = choosing();
    world.pause.confirm_text = 5;
    world.pause.options.selected = 3;
    let slot = world
        .pause
        .options
        .box_of_slot(world.pause.options.slot_of_option(3));
    world.pause.options.boxes[slot].zoombox = Some(Box::new(Zoombox::default()));
    on_option_event(&mut world, 3, OptionEvent::Back);
    assert_eq!(world.pause.confirm_text, 0);
    assert!(world.log.is_empty());
}

#[test]
fn a_menu_that_cannot_show_the_others_keeps_the_confirmation() {
    let mut world = choosing();
    world.pause.options.state = OptionMenuState::Closing;
    world.pause.confirm_text = 6;
    on_option_event(&mut world, 3, OptionEvent::Back);
    assert_eq!(world.pause.confirm_text, 6);
    assert!(world.log.is_empty());
}

// ---------------------------------------------------------------- the pages

#[test]
fn entering_the_page_one_is_on_does_nothing() {
    let mut world = choosing();
    enter_page(&mut world, PausePage::Main);
    assert!(world.log.is_empty());
    assert_eq!(world.pause.options.state, OptionMenuState::Choosing);
}

#[test]
fn the_opening_page_picks_the_variant_by_the_mode() {
    let mut world = World::new();
    enter_page(&mut world, PausePage::Opening);
    assert_eq!(world.pause.variant, PauseVariant::Plain);
    assert_eq!(world.pause.page, PausePage::Opening);
    assert_eq!(
        world.log,
        [
            "fade_non_theme_tracks(0, 0x7d0, 2)",
            "add_duck(1)",
            "play_dedicated_track(0x24)",
            "set_default_pitch(1.1)",
            "play_sound_script",
            "dialog_next_page",
            "stop_rumble"
        ]
    );
    let mut world = World::new();
    world.replay = true;
    world.multiplayer = true;
    assert_eq!(begin_opening(&mut world), PauseVariant::Replay);
    world.replay = false;
    assert_eq!(begin_opening(&mut world), PauseVariant::MultiplayerShared);
    world.panes = 2;
    assert_eq!(begin_opening(&mut world), PauseVariant::MultiplayerSplit);
    world.multiplayer = false;
    assert_eq!(begin_opening(&mut world), PauseVariant::Plain);
}

#[test]
fn leaving_the_menu_plays_the_music_of_the_way_it_ends() {
    for (exit, expected) in [
        (
            PauseExit::Resume,
            &[
                "remove_duck(1)",
                "dialog_previous_page",
                "set_default_pitch(0.9)",
                "play_sound_script",
                "fade_non_theme_tracks(-1, 0x7d0, 2)",
                "stop_dedicated_track",
            ][..],
        ),
        (
            PauseExit::GameOverDone,
            &[
                "remove_duck(1)",
                "fade_non_theme_tracks(-1, 0x7d0, 2)",
                "stop_dedicated_track",
                "stop_theme",
            ][..],
        ),
        (
            PauseExit::Quit,
            &[
                "remove_duck(1)",
                "fade_non_theme_tracks(-1, 0x7d0, 2)",
                "stop_dedicated_track",
                "stop_theme",
            ][..],
        ),
        (
            PauseExit::Restart,
            &[
                "remove_duck(1)",
                "fade_non_theme_tracks(-1, 0x7d0, 2)",
                "stop_dedicated_track",
                "stop_theme",
            ][..],
        ),
        (PauseExit::None, &["remove_duck(1)"][..]),
    ] {
        let mut world = World::new();
        world.pause.page = PausePage::Opening;
        world.pause.exit = exit;
        enter_page(&mut world, PausePage::Leaving);
        assert_eq!(world.log, expected, "{exit:?}");
        assert_eq!(world.pause.page, PausePage::Leaving);
    }
}

#[test]
fn the_options_page_is_made_from_the_variants_row() {
    let mut world = World::new();
    world.pause.page = PausePage::Opening;
    enter_page(&mut world, PausePage::Main);
    assert_eq!(world.pause.page, PausePage::Main);
    assert_eq!(world.pause.header_motion, 2);
    let menu = &world.pause.options;
    assert_eq!(menu.handler, Some(OptionHandler::PauseMenu));
    assert_eq!((menu.visible_count, menu.option_count), (5, 5));
    assert_eq!(menu.controller, 0);
    assert!(menu.mode_is(OptionMode::Confirm));
    assert_eq!(menu.options[0].portrait, Portrait(3));
    assert_eq!((menu.box_x, menu.box_y), (0x3C, 0x25));
    assert_eq!(menu.spacing, 26.0);
    assert_eq!((menu.box_scale, menu.box_open_extent), (0.65, 0.99));
    assert_eq!(menu.open_delay, 0.1);
    assert_eq!(world.log, ["acquire_strings(256)"]);
    let pause = &world.pause;
    assert_eq!(
        (pause.confirm_first, pause.confirm_jingle, pause.confirm_end),
        (5, 6, 7)
    );
}

#[test]
fn the_split_variant_takes_its_layout_from_the_controller_and_the_players() {
    let mut tables = (*World::new().pause_tables).clone();
    tables.split_layouts = vec![
        SplitLayout {
            x: 1,
            y: 2,
            right: 0,
        },
        SplitLayout {
            x: 3,
            y: 4,
            right: 1,
        },
    ];
    tables.split_layout_index = vec![0, 0, 0, 0, 1, 0, 0, 0, 0];
    let mut world = World::new();
    world.pause_tables = Rc::new(tables);
    world.pause.variant = PauseVariant::MultiplayerSplit;
    world.pause.controller = 1;
    world.players = 3;
    open_options(&mut world);
    let menu = &world.pause.options;
    assert_eq!((menu.box_x, menu.box_y), (3, 4));
    assert_eq!(menu.spacing, 20.0);
    assert_eq!((menu.box_scale, menu.box_open_extent), (0.6, 0.6));
    assert!(
        menu.look
            .contains(super::super::option_menu::MenuLook::RIGHT_SIDE)
    );
    let pause = &world.pause;
    assert_eq!(
        (pause.confirm_first, pause.confirm_jingle, pause.confirm_end),
        (5, 5, 8)
    );
    assert_eq!(menu.controller, 1);
}

#[test]
#[should_panic(expected = "pause menu: the controller and player count name no split layout")]
fn a_split_menu_beside_the_layout_table_panics() {
    let mut world = World::new();
    world.pause.variant = PauseVariant::MultiplayerSplit;
    open_options(&mut world);
}

#[test]
fn leaving_the_totals_page_lets_its_strings_go() {
    let mut world = World::new();
    world.pause.page = PausePage::Totals;
    enter_page(&mut world, PausePage::Opening);
    assert!(world.log.contains(&"release_strings(6244)".to_string()));
    assert!(world.pause.strings.is_none());
}

#[test]
fn leaving_the_options_page_hides_the_counters_and_frees_the_menu() {
    let mut world = choosing();
    enter_page(&mut world, PausePage::Leaving);
    assert!(world.log.contains(&"show_health_display(0)".to_string()));
    assert!(world.log.contains(&"show_air_meter(0)".to_string()));
    assert_eq!(world.pause.page, PausePage::Leaving);
}

// ---------------------------------------------------------------- the music

#[test]
fn ducking_sets_the_pitch_and_plays_the_script() {
    let mut world = World::new();
    duck_music(&mut world, 0.5);
    assert_eq!(world.log, ["set_default_pitch(0.5)", "play_sound_script"]);
}

#[test]
fn the_game_over_picture_is_drawn_at_the_fades_alpha() {
    let mut world = World::new();
    world.pause.game_over_alpha = 77;
    draw_game_over(&mut world, &mut DisplayList::new());
    assert_eq!(world.log, ["set_env_alpha(77)"]);
}

// ---------------------------------------------------------------- the totals pages

use super::totals::{item_slots, slide_count, slide_count_with_total};

/// A world on the items page, ready to take the stick: idle, open, both arrows lit, the timer at 0.
fn totals_ready(stick: f32) -> World {
    let mut world = World::new();
    world.pause.page = PausePage::Totals;
    world.pause.header_motion = 1;
    world.pause.can_left = true;
    world.pause.can_right = true;
    world.stick = stick;
    world.pause.header.step = 3;
    world
}

#[test]
fn the_stick_turns_the_page_only_beyond_the_threshold() {
    for (stick, turn) in [(-0.8, -1), (0.8, 1), (-0.75, 0), (0.75, 0), (0.0, 0)] {
        let mut world = totals_ready(stick);
        update_totals(&mut world);
        let sound = format!("play_sound_set({}, {SOUND_VOLUME:#x})", sounds::CLOSE);
        assert_eq!(world.log.contains(&sound), turn != 0, "stick {stick}");
        // The header is still sliding out, so the frame ends before it takes the turn.
        assert_eq!(world.pause.page_turn, turn, "stick {stick}");
    }
}

#[test]
fn the_stick_waits_for_its_arrow_and_the_timer() {
    let mut world = totals_ready(-0.8);
    world.pause.can_left = false;
    update_totals(&mut world);
    assert!(
        !world
            .log
            .iter()
            .any(|line| line.starts_with("play_sound_set"))
    );
    let mut world = totals_ready(0.8);
    world.pause.can_right = false;
    update_totals(&mut world);
    assert!(
        !world
            .log
            .iter()
            .any(|line| line.starts_with("play_sound_set"))
    );
    let mut world = totals_ready(0.8);
    world.pause.timer = 0.1;
    update_totals(&mut world);
    assert!(
        !world
            .log
            .iter()
            .any(|line| line.starts_with("play_sound_set"))
    );
    let mut world = totals_ready(-0.8);
    world.pause.timer = 0.1;
    update_totals(&mut world);
    assert!(
        !world
            .log
            .iter()
            .any(|line| line.starts_with("play_sound_set"))
    );
}

#[test]
fn a_closing_page_that_shows_nothing_ends_its_motion_and_stays() {
    let mut world = totals_ready(0.0);
    world.pause.header_motion = -1;
    update_totals(&mut world);
    assert_eq!(world.pause.header_motion, 0);
    assert!(!world.pause.can_left && !world.pause.can_right);
    assert_eq!(world.pause.page, PausePage::Totals);
    let sound = format!("play_sound_set({}, {SOUND_VOLUME:#x})", sounds::GONE);
    assert!(world.log.contains(&sound));
}

/// A world whose items table has one row of item 5 in slot 7 that needs no ability.
fn one_item(variant: i32, total: i32) -> World {
    let mut world = World::new();
    let tables = PauseTables {
        items: vec![ItemSlotRow {
            item: 5,
            slot: 7,
            ability: 0x3C,
        }],
        ..PauseTables::default()
    };
    world.pause_tables = Rc::new(tables);
    world.items[5] = 3;
    world.counter_variant = variant;
    world.item_total = total;
    world
}

#[test]
fn an_item_with_a_total_slides_in_with_the_total_and_variant_one() {
    let mut world = one_item(1, 9);
    assert!(item_slots(&mut world, 0, 1, 1, true));
    assert_eq!(
        world.log,
        ["set_slot_extra(7, 9)", "show_in_slot(3, 7, 0, 1)"]
    );
}

#[test]
fn an_item_of_another_variant_slides_in_with_that_variant() {
    let mut world = one_item(2, 9);
    assert!(item_slots(&mut world, 0, 1, 1, true));
    assert_eq!(world.log, ["show_in_slot(3, 7, 0, 2)"]);
}

#[test]
fn a_count_that_slides_out_is_done_when_its_slot_is_free() {
    for state in [0, 1] {
        let mut world = World::new();
        world.slot_state = state;
        assert_eq!(slide_count(&mut world, 4, 2, 0, 0, -1), state == 0);
        let mut world = World::new();
        world.slot_state = state;
        assert_eq!(
            slide_count_with_total(&mut world, 4, 6, 2, 0, 1, -1),
            state == 0
        );
    }
}
