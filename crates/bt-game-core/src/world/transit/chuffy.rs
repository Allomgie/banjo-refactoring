//! `world::transit::chuffy` (TUs `ch/uffy.c` (part), `ch/uffycont.c`; plan `4d/l8/chuffy.md`, F1 to F17 and F29 to
//! F31): the leaves of the transit root around Chuffy's train.
//!
//! | Original | Item |
//! |---|---|
//! | `func_8080000C_chchuffy`, `func_80800110_chchuffy` | [`station_map`], [`station_index`] |
//! | `func_808001DC_chchuffy`, `func_80800264_chchuffy` | [`arrive_at_current_station`], [`sent_elsewhere`] |
//! | `func_80800000_chchuffycont` | [`set_controls_state`] |
//! | `func_808001F8_chchuffycont`, `func_808002C4_chchuffycont` | [`controls_message`], [`controls_update`] |
//! | `func_80800440_chchuffycont`, `func_8080046C_chchuffycont` | [`controls_first_update`], [`set_menu_title`] |
//! | `func_80800494_chchuffycont`, `func_80800540_chchuffycont` | [`fill_station_menu`], [`send_to_station`] |
//! | `func_80800620_chchuffycont`, `func_808006A4_chchuffycont` | [`send_to_selection`], [`station_reachable`] |
//! | `func_8080070C_chchuffycont`, `func_80800768_chchuffycont` | [`reachable_count`], [`controls_draw`] |
//! | `chchuffycont_entrypoint_0`, `_1` | [`cab_exit`], [`wagon_exit`] |
//! | `func_80800A7C_chchuffycont` | [`engine_sound`] |
//! | `chchuffycont_entrypoint_2`, `_3` | [`controls_kind`], [`chuffy_level`] |
//!
//! The timetable boards (`ch/timetable.c`) are [`timetable`].
//!
//! - The station tables are ROM content (R-1.10): [`ChuffyTables`], a field of the transit root's state, is
//!   filled by `bt_game`'s loader; no value is written here.
//! - **\[D\]** The station table of the engine (`ch/uffy.c`) decodes each station's map from the ROM at every call
//!   (ARCHITECTURE 4.9): [`station_map`] makes the original's word reads through [`StationServices::rom_word`], so
//!   that the addresses it asks for are the original's.
//! - **\[D\]** The descriptor of the controls ([`controls_kind`]) sets the hooks the unit ports; its data words
//!   (the actor's id, the model, the flags, the generic hooks) are initialised data of the build and the loader's.
//! - **\[D\]** The exits of the cab and the wagon return their target ([`ChuffyExit`]) instead of writing a map and
//!   an exit through pointers (O6).
//! - **Glitch candidates (G1 to G3):** where no station has Chuffy's here flag (or no station has the current map)
//!   the original reads an eighth row behind the table; the port panics with a message of its own.

pub mod timetable;

use super::TransitState;
use crate::actors::framework::array::ActorIndex;
use crate::actors::framework::kind::ActorInfo;
use crate::actors::framework::markers::MarkerId;
use crate::actors::framework::messages::Message;
use crate::actors::framework::world::ActorWorld;
use crate::subsystems::progress::GameFlag;
use crate::subsystems::ui::option_menu::{OptionEvent, OptionHandler, OptionMenuAt};
use crate::world::manager::{LevelId, MapId};
use bt_core::math::vec3::Vec3;
use bt_render::gfx::display_list::DisplayList;

/// The stations of Chuffy's line: the rows of every table (the code's loop bound).
pub const STATION_COUNT: usize = 7;

/// `MAP_D0_CHUFFYS_CAB`.
pub const CHUFFYS_CAB: MapId = MapId(0xD0);
/// `MAP_121_CHUFFY_WAGON`.
pub const CHUFFY_WAGON: MapId = MapId(0x121);
/// `MAP_D7_GGM_TRAIN_STATION`.
pub const GGM_TRAIN_STATION: MapId = MapId(0xD7);
/// `MAP_EC_WW_TRAIN_STATION`.
pub const WW_TRAIN_STATION: MapId = MapId(0xEC);
/// `MAP_12A_ICE_TRAIN_STATION`.
pub const ICE_TRAIN_STATION: MapId = MapId(0x12A);

/// `FLAG_86_OLD_KING_COAL_DEFEATED`: Chuffy can be used.
pub const OLD_KING_COAL_DEFEATED: GameFlag = GameFlag(0x86);
/// The flag the wagon's exit and the boards read: Chuffy has been raised (named by its use).
pub const CHUFFY_RAISED: GameFlag = GameFlag(0x95);
/// The ice station is open only once Chuffy's engine is cooled (named by its use).
pub const CHUFFYS_ENGINE_COOLED: GameFlag = GameFlag(0x171);
/// Set when the cab's exit is to reload the level (named by its use).
pub const RELOAD_LEVEL_FROM_CAB: GameFlag = GameFlag(0x66B);
/// Set once the controls have spoken their first line (named by its use).
pub const CONTROLS_INTRODUCED: GameFlag = GameFlag(0x66D);
/// Set when Chuffy is sent from the witchyworld station (named by its use).
pub const SENT_FROM_WW_STATION: GameFlag = GameFlag(0x6E7);

/// The cab's menu lives in this data block of the controls' actor.
const MENU_BLOCK: i16 = 1;
/// The option menu's text table the controls ask for.
const MENU_STRINGS: i32 = 0x184B;
/// The portrait of the menu's title.
const MENU_PORTRAIT: i16 = 0x42;
/// The voice of every line the controls and the boards speak.
pub const LINE_VOICE: i16 = 0x42;
/// The options of a line spoken by the controls.
const LINE_OPTIONS: u32 = 0xE;
/// The line when Chuffy cannot be used yet.
const LINE_NOT_YET: u32 = 0xF96;
/// The line when no station can be offered.
const LINE_NO_STATION: u32 = 0xD80;
/// The line when the ice station is not open.
const LINE_ENGINE_TOO_HOT: u32 = 0x12C5;
/// The line of the first visit.
const LINE_FIRST_VISIT: u32 = 0xFAC;
/// The range within which the first visit's line is spoken.
const FIRST_VISIT_RANGE: u32 = 250;
/// The range within which the talk button works.
const TALK_RANGE: i32 = 100;
/// The cutscene the controls start: from Chuffy's station into the cab.
const SEND_CUTSCENE: i32 = 0x6F;
/// The most boxes the menu shows.
const MENU_BOXES: i32 = 5;
/// The value of the first station in the menu (the station's index plus this).
const MENU_VALUE_BASE: i32 = 10;
/// The target classes while the controls are idle or have just closed their menu.
const CLASSES_IDLE: u32 = 2;
/// The target classes while the menu is open.
const CLASSES_MENU: u32 = 10;
/// The scale of the controls.
const CONTROLS_SCALE: f32 = 0.5;
/// The talk request: the controls' lifecycle bit 19 (the message 0x91 sets it, the update clears it).
const TALK_REQUEST: u32 = 1 << 19;
/// The message that asks the controls to talk.
const MESSAGE_TALK: Message = Message(0x91);
/// The message of an option menu's event.
const MESSAGE_OPTION: Message = Message(0x20);

/// T1 \[fixed; R-1.10\]. A station of the controls' table (`D_80800B20_chchuffycont`, ten bytes, seven rows).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[doc(alias = "D_80800B20_chchuffycont")]
pub struct ChuffyStation {
    /// +0x00.
    pub map: MapId,
    /// +0x02: set while Chuffy stands at the station.
    pub here_flag: GameFlag,
    /// +0x04: set when Chuffy is sent there.
    pub destination_flag: GameFlag,
    /// +0x06: needed for the station to be offered; the ROM's -1 is `None` (decoded at load).
    pub unlock_flag: Option<GameFlag>,
    /// +0x08: the station's text in the menu.
    pub menu_text: i16,
}

/// T2 \[fixed; R-1.10\]. A station of the engine's table (`D_8080247C_chchuffy`, four halfwords, seven rows).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[doc(alias = "D_8080247C_chchuffy")]
pub struct StationFlags {
    /// +0x00: set while Chuffy stands at the station.
    pub here_flag: GameFlag,
    /// +0x02: set when Chuffy is sent there.
    pub destination_flag: GameFlag,
    /// +0x04, +0x06: the camera pods of the station's arrival, read by wave 5's chuffy only.
    pub camera_pods: [i16; 2],
}

/// T3 \[fixed; R-1.10\]. A row of the boards' table (`D_80800730_chtimetable`, five words, eleven rows
/// where the table has seven).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[doc(alias = "D_80800730_chtimetable")]
pub struct TimetableRow {
    /// +0x00.
    pub map: MapId,
    /// +0x04: set while Chuffy stands at the station.
    pub here_flag: GameFlag,
    /// +0x08: the board's line about the station.
    pub dialog: i32,
    /// +0x0C: set when Chuffy is called there.
    pub destination_flag: GameFlag,
    /// +0x10: needed for the train to be called; the ROM's -1 is `None` (decoded at load).
    pub unlock_flag: Option<GameFlag>,
}

/// T4 \[fixed; R-1.10\]. The leaves' ROM tables, filled by `bt_game`'s loader.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ChuffyTables {
    /// `D_80800B20_chchuffycont`: seven rows.
    pub stations: Vec<ChuffyStation>,
    /// `D_8080247C_chchuffy`: seven rows.
    pub station_flags: Vec<StationFlags>,
    /// `D_808024B4_chchuffy`: per station two halfword offsets into the first 64 KiB of the ROM (the low and the
    /// high halfword of a word).
    pub station_map_offsets: Vec<u32>,
    /// `D_80800730_chtimetable` to `D_808007BB`: seven rows.
    pub timetable: Vec<TimetableRow>,
    /// `D_808007BC_chtimetable`: the boards' dialog camera (four floats).
    pub board_camera: [f32; 4],
    /// `D_80800B78_chchuffycont`: the engine's sound position.
    pub engine_sound_position: Vec3,
    /// `D_80800B68_chchuffycont`: the engine's loop sound (four words).
    pub engine_sound: [u32; 4],
}

/// T5 \[fixed; O5: the callers in `ch/uffy.c` pass 0, 1 and 4 only\]. How [`station_index`] searches.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StationSearch {
    /// 0: the first station whose here flag is set.
    Here,
    /// 1: the first station whose destination flag is set.
    Destination,
    /// 4: the first station whose map is the current map.
    CurrentMap,
}

/// T6 \[fixed newtype\]. The controls' state: the actor's kind state (the animation entry it plays).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ControlsState(pub i32);

impl ControlsState {
    /// Waiting for the talk button.
    pub const IDLE: ControlsState = ControlsState(1);
    /// Chuffy cannot be used yet.
    pub const NOT_YET: ControlsState = ControlsState(2);
    /// No station can be offered.
    pub const NO_STATION: ControlsState = ControlsState(3);
    /// The station menu is open.
    pub const MENU: ControlsState = ControlsState(5);
    /// The ice station is not open.
    pub const ENGINE_TOO_HOT: ControlsState = ControlsState(6);
}

/// Where a map exit of the cab or the wagon leads (O6: the original writes the map and the exit through two
/// pointers and returns whether it did).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ChuffyExit {
    /// The map the exit leads to.
    pub map: MapId,
    /// The exit of that map.
    pub exit: i32,
}

/// What the station functions ask of the rest of the game, one method per original callee that the oracle
/// replaces by a stub (R-reach).
pub trait StationServices: TransitState {
    /// `rom_read_word`. The big-endian word at an address of the cartridge's space (0xB000_0000 plus an offset);
    /// the original reads one word per call and takes the half it needs (ARCHITECTURE 4.9).
    fn rom_word(&mut self, address: u32) -> u32;
    /// `func_800EA05C`. The map the world is in.
    fn current_map(&mut self) -> MapId;
    /// `func_800DA298`. A game flag's value.
    fn progress_flag(&mut self, flag: GameFlag) -> bool;
    /// `func_800DA544`. Sets a game flag.
    fn set_progress_flag(&mut self, flag: GameFlag);
    /// `func_800DA524`. Clears a game flag.
    fn clear_progress_flag(&mut self, flag: GameFlag);
    /// `func_800DA3B8`. Stores a value into a game flag.
    fn store_progress_flag(&mut self, flag: GameFlag, value: i32);
    /// `_gcsectionDll_entrypoint_4`. A map's level.
    fn map_level(&mut self, map: MapId) -> LevelId;
    /// `D_8012762C`. The level the world is in (state, not a call).
    fn current_level(&self) -> LevelId;
    /// `func_800A7A5C`. The next warp reloads the level.
    fn reload_level_on_next_warp(&mut self);
    /// `func_800A8230`. The next change of map keeps the level.
    fn set_keep_level(&mut self);
}

/// What the controls and the boards ask of the rest of the game, one method per original callee that the oracle
/// replaces by a stub (R-reach). The actors' own fields are read and written through [`ActorWorld`].
pub trait ChuffyServices: StationServices + ActorWorld {
    /// `_subaddiedialog_entrypoint_11`. Starts a dialog spoken by a marker, with the camera looking at a point
    /// (none: no target); the last argument is the voice.
    fn start_dialog(
        &mut self,
        owner: Option<MarkerId>,
        dialog: u32,
        options: u32,
        camera_target: Option<&Vec3>,
        voice: i16,
    );
    /// `_subaddiedialog_entrypoint_4`. The talk button's word when the player is in range of the point.
    fn talk_button(&mut self, point: &Vec3, range: i32, classes: u32) -> i32;
    /// `_subaddiedialog_entrypoint_5`. As `talk_button`, and the player must face the point.
    fn talk_button_facing(&mut self, point: &Vec3, range: i32, angle: i32, classes: u32) -> i32;
    /// `func_8010CAC0`. Whether the player is within a distance of a point.
    fn player_within(&mut self, point: &Vec3, radius: u32) -> bool;
    /// `func_8010D254`. Where the main player is.
    fn player_position(&mut self) -> Vec3;
    /// `func_8010A828`. Sets the draw layers an actor is a target of.
    fn set_target_classes(&mut self, actor: ActorIndex, classes: u32);
    /// `func_80102424`. Sets the actor's state: starts the animation of that index.
    fn set_actor_state(&mut self, actor: ActorIndex, state: i32);
    /// `func_80102FDC`. Sets an actor's scale.
    fn set_actor_scale(&mut self, actor: ActorIndex, scale: f32);
    /// `func_80090708`. Locks the main player's control.
    fn set_main_player_control_lock(&mut self, lock: i32);
    /// `_gcnewoption_entrypoint_4`. Makes an option menu in a block of an actor.
    fn create_option_menu(
        &mut self,
        owner: ActorIndex,
        block: i16,
        handler: OptionHandler,
        inner: Option<OptionHandler>,
        strings: i32,
    );
    /// `_gcnewoption_entrypoint_6`. Destroys the option menu in a block of an actor.
    fn destroy_option_menu(&mut self, owner: ActorIndex, block: i16);
    /// `func_80100094`. The place of the menu in a block of an actor; `None` for no block.
    fn option_menu_at(&mut self, owner: ActorIndex, block: i16) -> Option<OptionMenuAt>;
    /// `func_80101080`. The menu the message 0x20 replies with.
    fn reply_menu(&mut self) -> OptionMenuAt;
    /// `_gcnewoption_entrypoint_0`. A frame of an option menu.
    fn update_option_menu(&mut self, at: OptionMenuAt);
    /// `_gcnewoption_entrypoint_1`. Draws an option menu.
    fn draw_option_menu(&mut self, at: OptionMenuAt, gfx: &mut DisplayList);
    /// `_gcnewoption_entrypoint_8`. The number of boxes the menu shows.
    fn set_menu_visible_count(&mut self, at: OptionMenuAt, count: i32);
    /// `_gcnewoption_entrypoint_9`. The number of options of the menu.
    fn set_menu_option_count(&mut self, at: OptionMenuAt, count: i32);
    /// `_gcnewoption_entrypoint_10`. The menu's mode.
    fn set_menu_mode(&mut self, at: OptionMenuAt, mode: i32);
    /// `_gcnewoption_entrypoint_32`. The title's portrait.
    fn set_menu_title_portrait(&mut self, at: OptionMenuAt, portrait: i32);
    /// `_gcnewoption_entrypoint_14`. The title's text cycle: the text, the first and last of the cycle and the
    /// seconds each stays.
    fn set_menu_title_cycle(
        &mut self,
        at: OptionMenuAt,
        text: i32,
        first: i32,
        last: i32,
        period: f32,
    );
    /// `_gcnewoption_entrypoint_40`. The boxes' place, spacing, scale and open extent.
    fn set_menu_box_layout(
        &mut self,
        at: OptionMenuAt,
        x: i32,
        y: i32,
        spacing: i32,
        scale: f32,
        open_extent: f32,
    );
    /// `_gcnewoption_entrypoint_42`. The delay before the menu opens.
    fn set_menu_open_delay(&mut self, at: OptionMenuAt, delay: f32);
    /// `_gcnewoption_entrypoint_11`. Starts the menu.
    fn start_menu(&mut self, at: OptionMenuAt);
    /// `_gcnewoption_entrypoint_12`. An option's text.
    fn set_menu_option_text(&mut self, at: OptionMenuAt, index: i32, text: i32);
    /// `_gcnewoption_entrypoint_31`. An option's portrait.
    fn set_menu_option_portrait(&mut self, at: OptionMenuAt, index: i32, portrait: i32);
    /// `func_800EB854`. The draw layer being drawn.
    fn current_draw_layer(&mut self) -> i32;
    /// `func_80101870`. The standard draw of an actor.
    fn standard_draw(&mut self, actor: ActorIndex, gfx: &mut DisplayList);
    /// `_subaddieaudioloop_entrypoint_4`. Starts, keeps or stops the actor's loop sound at a position; returns
    /// whether the actor has a sound afterwards.
    fn update_loop_sound(
        &mut self,
        actor: ActorIndex,
        position: &Vec3,
        enable: bool,
        sound: &[u32; 4],
    ) -> bool;
    /// `_glcutDll_entrypoint_0`. Resets the cutscene director.
    fn reset_cutscene_director(&mut self);
    /// `_glcutDll_entrypoint_7`. The map the cutscene plays in.
    fn set_cutscene_map(&mut self, map: MapId);
    /// `_glcutDll_entrypoint_10`. The map the cutscene returns to.
    fn set_cutscene_return_map(&mut self, map: MapId);
    /// `_glcutDll_entrypoint_22`. The cutscene's id.
    fn set_cutscene_id(&mut self, cutscene: i32);
    /// `_glcutDll_entrypoint_16`. Requests the cutscene's map.
    fn request_cutscene_map(&mut self);
    /// `_gccubesearch_entrypoint_1`. The first node prop with an id, near a position; `None` for none.
    fn first_prop_with_id_near(
        &mut self,
        id: i32,
        position: &Vec3,
    ) -> Option<crate::actors::framework::props::node::NodePropRef>;
    /// `_gspropctrl_entrypoint_11`. The position of a node prop.
    fn prop_position(&mut self, prop: crate::actors::framework::props::node::NodePropRef) -> Vec3;
    /// `func_800C0850`. Clears the dialog's choice.
    fn clear_dialog_choice(&mut self);
    /// `_gcdialogcamera_entrypoint_3`. Places the dialog camera's shot from a descriptor of four floats and a
    /// scale.
    fn set_dialog_camera(&mut self, shot: &[f32; 4], scale: f32);
}

// ------------------------------------------------------------------ the engine's station table (ch/uffy.c)

/// The halfword the original's word read gives at a ROM offset: the word at the aligned address, its high half
/// for an offset with bit 1 set, its low half otherwise.
fn rom_halfword<W: StationServices>(world: &mut W, offset: u32) -> u32 {
    let address = offset.wrapping_add(0xB000_0000);
    if address & 2 != 0 {
        world.rom_word((address >> 2) << 2) >> 16
    } else {
        world.rom_word(address) & 0xFFFF
    }
}

/// F1. The map of a station: the sum of one or two halfwords of the ROM's first 64 KiB (the second only when its
/// offset is not 0) plus 0xA0, in 32 bits (the decode of ARCHITECTURE 4.9).
///
/// # Panics
///
/// If `station` is beyond the offsets' table.
#[doc(alias = "func_8080000C_chchuffy")]
pub fn station_map<W: StationServices>(world: &mut W, station: usize) -> i32 {
    let offsets = world.transit().chuffy_tables.station_map_offsets[station];
    let (first, second) = (offsets & 0xFFFF, offsets >> 16);
    let mut sum = rom_halfword(world, first);
    if second != 0 {
        sum = sum.wrapping_add(rom_halfword(world, second));
    }
    sum.wrapping_add(0xA0) as i32
}

/// F2. A station's index by a search: by the here flags, the destination flags or the current map, the first
/// that matches; `None` for none (the original's -1).
///
/// # Panics
///
/// If the table of a column holds fewer than seven rows.
#[doc(alias = "func_80800110_chchuffy")]
pub fn station_index<W: StationServices>(world: &mut W, search: StationSearch) -> Option<usize> {
    match search {
        StationSearch::CurrentMap => {
            let map = i32::from(world.current_map().0);
            (0..STATION_COUNT).find(|&station| station_map(world, station) == map)
        }
        StationSearch::Here | StationSearch::Destination => (0..STATION_COUNT).find(|&station| {
            let row = world.transit().chuffy_tables.station_flags[station];
            let flag = if search == StationSearch::Here {
                row.here_flag
            } else {
                row.destination_flag
            };
            world.progress_flag(flag)
        }),
    }
}

/// F3. The station of the current map gets its here flag set and its destination flag cleared; every other
/// station's here flag is cleared.
#[doc(alias = "func_808001DC_chchuffy")]
pub fn arrive_at_current_station<W: StationServices>(world: &mut W) {
    let map = i32::from(world.current_map().0);
    for station in 0..STATION_COUNT {
        let row = world.transit().chuffy_tables.station_flags[station];
        if station_map(world, station) == map {
            world.set_progress_flag(row.here_flag);
            world.clear_progress_flag(row.destination_flag);
        } else {
            world.clear_progress_flag(row.here_flag);
        }
    }
}

/// F4. Whether a station other than the current map's has its destination flag set.
#[doc(alias = "func_80800264_chchuffy")]
pub fn sent_elsewhere<W: StationServices>(world: &mut W) -> bool {
    let map = i32::from(world.current_map().0);
    for station in 0..STATION_COUNT {
        if station_map(world, station) != map {
            let flag = world.transit().chuffy_tables.station_flags[station].destination_flag;
            if world.progress_flag(flag) {
                return true;
            }
        }
    }
    false
}

// ------------------------------------------------------------------ the cab's controls (ch/uffycont.c)

/// The controls' state: the kind state of the actor.
fn controls_state<W: ActorWorld>(world: &W, actor: ActorIndex) -> ControlsState {
    ControlsState(world.actors().get(actor).territory.kind_state() as i32)
}

/// F5. Leaves the menu state (the menu destroyed, the main player's control lock 0, the target classes 2), sets
/// the state and then, by the state the actor has: a line for 2, 3 and 6; for 5 the station menu (the count of
/// the stations offered, the menu in block 1, the main player's control lock 2, the box and option counts, the
/// mode, the title, the layout and the delay), then the target classes 10.
///
/// # Panics
///
/// "chuffy controls: no menu in block 1" if the menu is not there after its creation.
#[doc(alias = "func_80800000_chchuffycont")]
pub fn set_controls_state<W: ChuffyServices>(
    world: &mut W,
    actor: ActorIndex,
    state: ControlsState,
) {
    if controls_state(world, actor) == ControlsState::MENU {
        world.destroy_option_menu(actor, MENU_BLOCK);
        world.set_main_player_control_lock(0);
        world.set_target_classes(actor, CLASSES_IDLE);
    }
    world.set_actor_state(actor, state.0);
    let (marker, position) = {
        let this = world.actors().get(actor);
        (this.marker, this.position)
    };
    match controls_state(world, actor) {
        ControlsState::NOT_YET => {
            world.start_dialog(
                marker,
                LINE_NOT_YET,
                LINE_OPTIONS,
                Some(&position),
                LINE_VOICE,
            );
        }
        ControlsState::NO_STATION => {
            world.start_dialog(
                marker,
                LINE_NO_STATION,
                LINE_OPTIONS,
                Some(&position),
                LINE_VOICE,
            );
        }
        ControlsState::ENGINE_TOO_HOT => {
            world.start_dialog(
                marker,
                LINE_ENGINE_TOO_HOT,
                LINE_OPTIONS,
                Some(&position),
                LINE_VOICE,
            );
        }
        ControlsState::MENU => {
            let count = reachable_count(world);
            world.create_option_menu(
                actor,
                MENU_BLOCK,
                OptionHandler::MessageOwner,
                None,
                MENU_STRINGS,
            );
            let menu = world
                .option_menu_at(actor, MENU_BLOCK)
                .expect("chuffy controls: no menu in block 1");
            world.set_main_player_control_lock(2);
            world.set_menu_visible_count(menu, count.min(MENU_BOXES));
            world.set_menu_option_count(menu, count);
            world.set_menu_mode(menu, 0);
            set_menu_title(world, actor, menu);
            world.set_menu_title_cycle(menu, 0, 1, 3, 4.0);
            world.set_menu_box_layout(menu, 0x41, 0x22, 0x20, 0.8, 1.0);
            world.set_menu_open_delay(menu, 0.1);
            world.start_menu(menu);
            world.set_target_classes(actor, CLASSES_MENU);
        }
        _ => {}
    }
}

/// F6. The controls' message hook. 0x91: the talk request. 0x20 (an option menu's event: the high half the
/// option, the low half the event): chosen, travel to that option's station and idle; opened, fill the menu with
/// the stations offered; cancelled, idle. 0x2E (a dialog ended): idle. Returns 1 for these, else 0.
#[doc(alias = "func_808001F8_chchuffycont")]
pub fn controls_message<W: ChuffyServices>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    argument: i32,
) -> i32 {
    match message {
        MESSAGE_TALK => world.actors_mut().get_mut(actor).lifecycle.0 |= TALK_REQUEST,
        MESSAGE_OPTION => {
            let menu = world.reply_menu();
            let option = i32::from((argument >> 16) as i16);
            match OptionEvent::from_number(i32::from(argument as i16)) {
                Some(OptionEvent::Chosen) => {
                    send_to_selection(world, actor, option);
                    set_controls_state(world, actor, ControlsState::IDLE);
                }
                Some(OptionEvent::Opened) => fill_station_menu(world, actor, menu),
                Some(OptionEvent::Cancelled) => {
                    set_controls_state(world, actor, ControlsState::IDLE);
                }
                _ => {}
            }
        }
        Message::DIALOG_ENDED => set_controls_state(world, actor, ControlsState::IDLE),
        _ => return 0,
    }
    1
}

/// F7. The controls' update. The engine's sound first. Idle: while neither the first-visit flag nor Chuffy's
/// flag is set and the player is near, the first line (no camera target) and the flag; with the talk request and
/// the talk button, the state 2 without Chuffy's flag, 3 with no station to offer (both with the talk latch
/// cleared), else the menu. Menu: a frame of the menu. The talk request is cleared.
///
/// # Panics
///
/// "chuffy controls: no menu in block 1" in the menu state without a menu.
#[doc(alias = "func_808002C4_chchuffycont")]
pub fn controls_update<W: ChuffyServices>(world: &mut W, actor: ActorIndex) {
    engine_sound(world, actor);
    match controls_state(world, actor) {
        ControlsState::IDLE => {
            let (marker, position) = {
                let this = world.actors().get(actor);
                (this.marker, this.position)
            };
            if !world.progress_flag(CONTROLS_INTRODUCED)
                && !world.progress_flag(OLD_KING_COAL_DEFEATED)
                && world.player_within(&position, FIRST_VISIT_RANGE)
            {
                world.start_dialog(marker, LINE_FIRST_VISIT, LINE_OPTIONS, None, LINE_VOICE);
                world.set_progress_flag(CONTROLS_INTRODUCED);
            }
            let requested = world.actors().get(actor).lifecycle.0 & TALK_REQUEST != 0;
            let position = world.actors().get(actor).position;
            if requested && world.talk_button(&position, TALK_RANGE, 0) != 0 {
                if !world.progress_flag(OLD_KING_COAL_DEFEATED) {
                    world
                        .actors_mut()
                        .get_mut(actor)
                        .behaviour
                        .set_talk_latched(false);
                    set_controls_state(world, actor, ControlsState::NOT_YET);
                } else if reachable_count(world) <= 0 {
                    world
                        .actors_mut()
                        .get_mut(actor)
                        .behaviour
                        .set_talk_latched(false);
                    set_controls_state(world, actor, ControlsState::NO_STATION);
                } else {
                    set_controls_state(world, actor, ControlsState::MENU);
                }
            }
        }
        ControlsState::MENU => {
            let menu = world
                .option_menu_at(actor, MENU_BLOCK)
                .expect("chuffy controls: no menu in block 1");
            world.update_option_menu(menu);
        }
        _ => {}
    }
    world.actors_mut().get_mut(actor).lifecycle.0 &= !TALK_REQUEST;
}

/// F8. The controls' first update: the scale 0.5 and the target classes 2.
#[doc(alias = "func_80800440_chchuffycont")]
pub fn controls_first_update<W: ChuffyServices>(world: &mut W, actor: ActorIndex) {
    world.actors_mut().get_mut(actor).scale = CONTROLS_SCALE;
    world.set_target_classes(actor, CLASSES_IDLE);
}

/// F9. The menu's title portrait (\[D: the original is declared with a result it never returns\]).
#[doc(alias = "func_8080046C_chchuffycont")]
pub fn set_menu_title<W: ChuffyServices>(world: &mut W, _actor: ActorIndex, menu: OptionMenuAt) {
    world.set_menu_title_portrait(menu, i32::from(MENU_PORTRAIT));
}

/// F29. The options of the station menu: for each station that can be offered, its value (its index plus 10) as
/// the option's text and its menu text as the option's portrait, in the order of the stations.
#[doc(alias = "func_80800494_chchuffycont")]
pub fn fill_station_menu<W: ChuffyServices>(world: &mut W, _actor: ActorIndex, menu: OptionMenuAt) {
    let mut item = 0;
    for station in 0..STATION_COUNT {
        if station_reachable(world, station) {
            let value = (station as i32 + MENU_VALUE_BASE) as i16;
            world.set_menu_option_text(menu, item, i32::from(value));
            let text = world.transit().chuffy_tables.stations[station].menu_text;
            world.set_menu_option_portrait(menu, item, i32::from(text));
            item += 1;
        }
    }
}

/// F10. Sends Chuffy to a station: the ice station while Chuffy's engine is not cooled only says so (the state 6);
/// otherwise the station's destination flag is set, the flag of the witchyworld station's departure where Chuffy
/// stands there, and the cutscene from Chuffy's station into the cab starts.
///
/// # Panics
///
/// "chuffy controls: no station has Chuffy (glitch candidate G1)" if no station has its here flag set (the original
/// reads an eighth row behind the table), and if `station` is beyond the table.
#[doc(alias = "func_80800540_chchuffycont")]
pub fn send_to_station<W: ChuffyServices>(world: &mut W, actor: ActorIndex, station: usize) {
    let record = world.transit().chuffy_tables.stations[station];
    if record.map == ICE_TRAIN_STATION && !world.progress_flag(CHUFFYS_ENGINE_COOLED) {
        set_controls_state(world, actor, ControlsState::ENGINE_TOO_HOT);
        return;
    }
    world.set_progress_flag(record.destination_flag);
    let here = (0..STATION_COUNT).find(|&index| {
        let flag = world.transit().chuffy_tables.stations[index].here_flag;
        world.progress_flag(flag)
    });
    let here = here.expect("chuffy controls: no station has Chuffy (glitch candidate G1)");
    let map = world.transit().chuffy_tables.stations[here].map;
    if map == WW_TRAIN_STATION {
        world.set_progress_flag(SENT_FROM_WW_STATION);
    }
    world.reset_cutscene_director();
    world.set_cutscene_map(map);
    world.set_cutscene_return_map(CHUFFYS_CAB);
    world.set_cutscene_id(SEND_CUTSCENE);
    world.request_cutscene_map();
}

/// F11. [`send_to_station`] for the `selection`-th station that can be offered; for none, nothing.
#[doc(alias = "func_80800620_chchuffycont")]
pub fn send_to_selection<W: ChuffyServices>(world: &mut W, actor: ActorIndex, selection: i32) {
    let mut count = 0;
    for station in 0..STATION_COUNT {
        if station_reachable(world, station) {
            if count == selection {
                send_to_station(world, actor, station);
                return;
            }
            count += 1;
        }
    }
}

/// F12. Whether a station can be offered: unlocked (no unlock flag, or it is set) and Chuffy not there.
#[doc(alias = "func_808006A4_chchuffycont")]
pub fn station_reachable<W: StationServices>(world: &mut W, station: usize) -> bool {
    let record = world.transit().chuffy_tables.stations[station];
    let unlocked = match record.unlock_flag {
        None => true,
        Some(flag) => world.progress_flag(flag),
    };
    unlocked && !world.progress_flag(record.here_flag)
}

/// F30. How many stations can be offered.
#[doc(alias = "func_8080070C_chchuffycont")]
pub fn reachable_count<W: StationServices>(world: &mut W) -> i32 {
    let mut count = 0;
    for station in 0..STATION_COUNT {
        if station_reachable(world, station) {
            count += 1;
        }
    }
    count
}

/// The draw layer in which the menu is drawn.
const MENU_DRAW_LAYER: i32 = 3;

/// F13. The controls' draw hook: in draw layer 3 the menu (if the actor has one), otherwise the standard draw.
#[doc(alias = "func_80800768_chchuffycont")]
pub fn controls_draw<W: ChuffyServices>(world: &mut W, actor: ActorIndex, gfx: &mut DisplayList) {
    if world.current_draw_layer() == MENU_DRAW_LAYER {
        if let Some(menu) = world.option_menu_at(actor, MENU_BLOCK) {
            world.draw_option_menu(menu, gfx);
        }
    } else {
        world.standard_draw(actor, gfx);
    }
}

/// The first station whose here flag is set; panics with `message` where none is.
fn station_with_chuffy<W: StationServices>(world: &mut W, message: &str) -> usize {
    (0..STATION_COUNT)
        .find(|&station| {
            let flag = world.transit().chuffy_tables.stations[station].here_flag;
            world.progress_flag(flag)
        })
        .unwrap_or_else(|| panic!("{message}"))
}

/// F14. The map exit condition 1 (U7): leaving the cab goes to the station where Chuffy is, by the exit 2 (the
/// level is reloaded on the next warp if the flag 0x66B is set, else kept when the station's level is not the
/// cab's; the flag is stored as 0); a station goes into the cab, by the exit 1, if Chuffy is there (the level kept
/// when it is not the cab's). Otherwise `None`.
///
/// # Panics
///
/// "chuffy cab exit: no station has Chuffy (glitch candidate G2)" in the cab with no here flag set, and
/// "chuffy cab exit: no station has this map (glitch candidate G2)" at a map that is no station.
#[doc(alias = "chchuffycont_entrypoint_0")]
#[doc(alias = "_chchuffycont_entrypoint_0")]
pub fn cab_exit<W: StationServices>(world: &mut W) -> Option<ChuffyExit> {
    if world.current_map() == CHUFFYS_CAB {
        let station = station_with_chuffy(
            world,
            "chuffy cab exit: no station has Chuffy (glitch candidate G2)",
        );
        let map = world.transit().chuffy_tables.stations[station].map;
        if world.progress_flag(RELOAD_LEVEL_FROM_CAB) {
            world.reload_level_on_next_warp();
        } else {
            let destination = world.map_level(map);
            if world.map_level(CHUFFYS_CAB) != destination {
                world.set_keep_level();
            }
        }
        world.store_progress_flag(RELOAD_LEVEL_FROM_CAB, 0);
        return Some(ChuffyExit { map, exit: 2 });
    }
    let current = world.current_map();
    let station = (0..STATION_COUNT)
        .find(|&station| world.transit().chuffy_tables.stations[station].map == current)
        .expect("chuffy cab exit: no station has this map (glitch candidate G2)");
    let here_flag = world.transit().chuffy_tables.stations[station].here_flag;
    if world.progress_flag(here_flag) {
        if world.map_level(CHUFFYS_CAB) != world.current_level() {
            world.set_keep_level();
        }
        return Some(ChuffyExit {
            map: CHUFFYS_CAB,
            exit: 1,
        });
    }
    None
}

/// F31. The map exit condition 2 (U7): leaving the wagon goes (by the exit 3) to the first station with Chuffy's
/// here flag, or to the station map 0xD7 while the flag 0x95 is clear, keeping the level when the target's is not
/// the wagon's; another map goes into the wagon, by the exit 1, if the station of the map has Chuffy (or the map is
/// the station 0xD7 while the flag 0x95 is clear), keeping the level when the wagon's is not the current one.
/// Otherwise `None`.
///
/// # Panics
///
/// "chuffy wagon exit: no station has Chuffy (glitch candidate G3)" in the wagon with the flag 0x95 set and no here
/// flag set, and "chuffy wagon exit: no station has this map (glitch candidate G3)" at a map that is no station.
#[doc(alias = "chchuffycont_entrypoint_1")]
#[doc(alias = "_chchuffycont_entrypoint_1")]
pub fn wagon_exit<W: StationServices>(world: &mut W) -> Option<ChuffyExit> {
    let current = world.current_map();
    if current == CHUFFY_WAGON {
        let map = if !world.progress_flag(CHUFFY_RAISED) {
            GGM_TRAIN_STATION
        } else {
            let station = station_with_chuffy(
                world,
                "chuffy wagon exit: no station has Chuffy (glitch candidate G3)",
            );
            world.transit().chuffy_tables.stations[station].map
        };
        let destination = world.map_level(map);
        if world.map_level(CHUFFY_WAGON) != destination {
            world.set_keep_level();
        }
        return Some(ChuffyExit { map, exit: 3 });
    }
    let station = (0..STATION_COUNT)
        .find(|&station| world.transit().chuffy_tables.stations[station].map == current)
        .expect("chuffy wagon exit: no station has this map (glitch candidate G3)");
    let here_flag = world.transit().chuffy_tables.stations[station].here_flag;
    if world.progress_flag(here_flag)
        || (current == GGM_TRAIN_STATION && !world.progress_flag(CHUFFY_RAISED))
    {
        if world.map_level(CHUFFY_WAGON) != world.current_level() {
            world.set_keep_level();
        }
        return Some(ChuffyExit {
            map: CHUFFY_WAGON,
            exit: 1,
        });
    }
    None
}

/// F15. The engine's loop sound, on, at the engine's position.
#[doc(alias = "func_80800A7C_chchuffycont")]
pub fn engine_sound<W: ChuffyServices>(world: &mut W, actor: ActorIndex) {
    let tables = &world.transit().chuffy_tables;
    let (position, sound) = (tables.engine_sound_position, tables.engine_sound);
    world.update_loop_sound(actor, &position, true, &sound);
}

/// F16. The controls' descriptor: the hooks the unit ports (the update, the draw, the first update and the message
/// hook); the rest of the descriptor is initialised data of the build.
#[doc(alias = "chchuffycont_entrypoint_2")]
#[doc(alias = "_chchuffycont_entrypoint_2")]
pub fn controls_kind<W: ChuffyServices>() -> ActorInfo<W> {
    ActorInfo {
        update: Some(controls_update::<W>),
        draw: Some(controls_draw::<W>),
        first_update: Some(controls_first_update::<W>),
        on_message: Some(controls_message::<W>),
        ..ActorInfo::default()
    }
}

/// F17. The level of the map Chuffy stands in (the pause menu's hook).
///
/// # Panics
///
/// "chuffy level: no station has Chuffy (glitch candidate G1)" where no here flag is set.
#[doc(alias = "chchuffycont_entrypoint_3")]
#[doc(alias = "_chchuffycont_entrypoint_3")]
pub fn chuffy_level<W: StationServices>(world: &mut W) -> LevelId {
    let station = station_with_chuffy(
        world,
        "chuffy level: no station has Chuffy (glitch candidate G1)",
    );
    let map = world.transit().chuffy_tables.stations[station].map;
    world.map_level(map)
}

#[cfg(test)]
mod probe;

#[cfg(test)]
mod tests {
    use super::probe::{MAIN, Probe, destination_of, here_of, level_of, station_map_of, unlock_of};
    use super::*;
    use crate::actors::framework::kind::{ActorHook, MessageHook};
    use std::ptr::fn_addr_eq;

    fn log(world: &mut Probe) -> Vec<String> {
        world.take_log()
    }

    fn panics_with(message: &str, f: impl FnOnce() + std::panic::UnwindSafe) {
        let error = std::panic::catch_unwind(f).expect_err("it panics");
        let text = error
            .downcast_ref::<String>()
            .cloned()
            .or_else(|| error.downcast_ref::<&str>().map(|s| (*s).to_string()))
            .unwrap_or_default();
        assert!(text.contains(message), "{text}");
    }

    #[test]
    fn a_station_map_adds_the_halfwords_and_the_offset() {
        let mut world = Probe::new();
        // The low half 0x10 (bit 1 clear): the word at the address, its low half; the high half 0x22 (bit 1 set):
        // the aligned word, its high half.
        world.transit.chuffy_tables.station_map_offsets[0] = 0x0022_0010;
        world.rom.insert(0xB000_0010, 0x0001_0003);
        world.rom.insert(0xB000_0020, 0x0007_0001);
        assert_eq!(station_map(&mut world, 0), 3 + 7 + 0xA0);
        assert_eq!(log(&mut world), ["rom 0xb0000010", "rom 0xb0000020"]);
    }

    #[test]
    fn a_station_map_without_a_second_offset_reads_once() {
        let mut world = Probe::new();
        world.transit.chuffy_tables.station_map_offsets[1] = 0x0000_0012;
        world.rom.insert(0xB000_0010, 0x0005_0009);
        assert_eq!(station_map(&mut world, 1), 5 + 0xA0);
        assert_eq!(log(&mut world), ["rom 0xb0000010"]);
        // A word of high bits only: the sum wraps in 32 bits.
        world.transit.chuffy_tables.station_map_offsets[2] = 0x0000_0020;
        world.rom.insert(0xB000_0020, 0x0000_FFFF);
        assert_eq!(station_map(&mut world, 2), 0xFFFF + 0xA0);
    }

    #[test]
    fn the_station_search_by_flags_takes_the_first() {
        let mut world = Probe::new().with_flags(&[here_of(4), here_of(2), destination_of(5)]);
        assert_eq!(station_index(&mut world, StationSearch::Here), Some(2));
        assert_eq!(
            station_index(&mut world, StationSearch::Destination),
            Some(5)
        );
        let mut empty = Probe::new();
        assert_eq!(station_index(&mut empty, StationSearch::Here), None);
        assert_eq!(station_index(&mut empty, StationSearch::Destination), None);
    }

    #[test]
    fn the_station_search_by_map_compares_the_decoded_maps() {
        let mut world = Probe::new();
        for station in 0..STATION_COUNT {
            world.transit.chuffy_tables.station_map_offsets[station] = 0x10 + 4 * station as u32;
        }
        world.map = MapId(0xA0);
        assert_eq!(
            station_index(&mut world, StationSearch::CurrentMap),
            Some(0)
        );
        world.rom.insert(0xB000_0018, 5);
        world.map = MapId(0xA0 + 5);
        assert_eq!(
            station_index(&mut world, StationSearch::CurrentMap),
            Some(2)
        );
        world.map = MapId(7);
        assert_eq!(station_index(&mut world, StationSearch::CurrentMap), None);
    }

    #[test]
    fn arriving_sets_the_here_flag_and_clears_the_destination() {
        let mut world = Probe::new().with_flags(&[here_of(0), here_of(3), destination_of(3)]);
        for station in 0..STATION_COUNT {
            world.transit.chuffy_tables.station_map_offsets[station] = 0x10 + 4 * station as u32;
            world
                .rom
                .insert(0xB000_0010 + 4 * station as u32, station as u32);
        }
        world.map = MapId(0xA0 + 3);
        arrive_at_current_station(&mut world);
        let log = log(&mut world);
        assert_eq!(log.iter().filter(|line| line.starts_with("set")).count(), 1);
        assert!(log.contains(&format!("set {:#x}", here_of(3).0)));
        assert!(log.contains(&format!("clear {:#x}", destination_of(3).0)));
        assert!(log.contains(&format!("clear {:#x}", here_of(0).0)));
        assert!(!world.flags.contains(&here_of(0).0));
        assert!(world.flags.contains(&here_of(3).0));
        assert!(!world.flags.contains(&destination_of(3).0));
    }

    #[test]
    fn being_sent_elsewhere_ignores_the_current_stations_flag() {
        let mut world = Probe::new().with_flags(&[destination_of(3)]);
        for station in 0..STATION_COUNT {
            world.transit.chuffy_tables.station_map_offsets[station] = 0x10 + 4 * station as u32;
            world
                .rom
                .insert(0xB000_0010 + 4 * station as u32, station as u32);
        }
        world.map = MapId(0xA0 + 3);
        assert!(!sent_elsewhere(&mut world));
        world.map = MapId(0xA0 + 4);
        assert!(sent_elsewhere(&mut world));
        world.flags.clear();
        assert!(!sent_elsewhere(&mut world));
    }

    #[test]
    fn a_station_is_reachable_when_unlocked_and_chuffy_is_elsewhere() {
        let mut world = Probe::new();
        assert!(station_reachable(&mut world, 0));
        assert!(!station_reachable(&mut world, 2));
        world.flags.insert(unlock_of(2).unwrap().0);
        assert!(station_reachable(&mut world, 2));
        world.flags.insert(here_of(2).0);
        assert!(!station_reachable(&mut world, 2));
        world.flags.insert(here_of(0).0);
        assert!(!station_reachable(&mut world, 0));
        assert_eq!(reachable_count(&mut world), 1);
    }

    #[test]
    fn the_idle_state_closes_nothing_and_a_line_state_speaks() {
        let mut world = Probe::new();
        world.set_state(1);
        set_controls_state(&mut world, MAIN, ControlsState::NOT_YET);
        assert_eq!(
            log(&mut world),
            [
                "state 2",
                "dialog 3 0xf96 0xe Some((10.0, 20.0, 30.0)) 0x42"
            ]
        );
        set_controls_state(&mut world, MAIN, ControlsState::NO_STATION);
        assert_eq!(
            log(&mut world),
            [
                "state 3",
                "dialog 3 0xd80 0xe Some((10.0, 20.0, 30.0)) 0x42"
            ]
        );
        set_controls_state(&mut world, MAIN, ControlsState::ENGINE_TOO_HOT);
        assert_eq!(
            log(&mut world),
            [
                "state 6",
                "dialog 3 0x12c5 0xe Some((10.0, 20.0, 30.0)) 0x42"
            ]
        );
        set_controls_state(&mut world, MAIN, ControlsState::IDLE);
        assert_eq!(log(&mut world), ["state 1"]);
    }

    #[test]
    fn the_menu_state_opens_the_station_menu() {
        let mut world = Probe::new();
        // Two stations are reachable without a flag; the others need their unlock flags.
        set_controls_state(&mut world, MAIN, ControlsState::MENU);
        assert_eq!(
            log(&mut world),
            [
                "state 5",
                "create 1 MessageOwner None 0x184b",
                "lock 2",
                "visible 2",
                "options 2",
                "mode 0",
                "portrait 0x42",
                "cycle 0 1 3 4",
                "layout 0x41 0x22 0x20 0.8 1",
                "delay 0.1",
                "start",
                "classes 10",
            ]
        );
    }

    #[test]
    fn the_menu_shows_at_most_five_boxes() {
        let mut world = Probe::new();
        for row in 2..STATION_COUNT {
            world.flags.insert(unlock_of(row).unwrap().0);
        }
        set_controls_state(&mut world, MAIN, ControlsState::MENU);
        let log = log(&mut world);
        assert!(log.contains(&"visible 5".to_string()));
        assert!(log.contains(&"options 7".to_string()));
        let mut six = Probe::new();
        for row in 2..STATION_COUNT - 1 {
            six.flags.insert(unlock_of(row).unwrap().0);
        }
        set_controls_state(&mut six, MAIN, ControlsState::MENU);
        let log = six.take_log();
        assert!(log.contains(&"visible 5".to_string()));
        assert!(log.contains(&"options 6".to_string()));
        let mut five = Probe::new();
        for row in 2..STATION_COUNT - 2 {
            five.flags.insert(unlock_of(row).unwrap().0);
        }
        set_controls_state(&mut five, MAIN, ControlsState::MENU);
        assert!(five.take_log().contains(&"visible 5".to_string()));
        let mut four = Probe::new();
        for row in 2..STATION_COUNT - 3 {
            four.flags.insert(unlock_of(row).unwrap().0);
        }
        set_controls_state(&mut four, MAIN, ControlsState::MENU);
        assert!(four.take_log().contains(&"visible 4".to_string()));
    }

    #[test]
    fn leaving_the_menu_state_closes_the_menu() {
        let mut world = Probe::new();
        world.set_state(5);
        set_controls_state(&mut world, MAIN, ControlsState::IDLE);
        assert_eq!(
            log(&mut world),
            ["destroy 1", "lock 0", "classes 2", "state 1"]
        );
    }

    #[test]
    #[should_panic(expected = "no menu in block 1")]
    fn the_menu_state_without_a_menu_panics() {
        let mut world = Probe::new();
        world.menu = false;
        set_controls_state(&mut world, MAIN, ControlsState::MENU);
    }

    #[test]
    fn the_message_hook_answers_its_messages() {
        let mut world = Probe::new();
        assert_eq!(controls_message(&mut world, MAIN, Message(0x91), 0), 1);
        assert_eq!(world.actor().lifecycle.0 & TALK_REQUEST, TALK_REQUEST);
        assert_eq!(
            controls_message(&mut world, MAIN, Message::DIALOG_ENDED, 0),
            1
        );
        assert_eq!(log(&mut world), ["state 1"]);
        assert_eq!(controls_message(&mut world, MAIN, Message(0x20), -65535), 1);
        assert_eq!(controls_message(&mut world, MAIN, Message(0x33), 0), 0);
        assert_eq!(controls_message(&mut world, MAIN, Message(0x90), 0), 0);
        assert_eq!(log(&mut world), Vec::<String>::new());
    }

    #[test]
    fn a_menu_event_opened_fills_the_menu() {
        let mut world = Probe::new();
        world.flags.insert(unlock_of(3).unwrap().0);
        assert_eq!(controls_message(&mut world, MAIN, Message(0x20), 0), 1);
        assert_eq!(
            log(&mut world),
            [
                "text 0 10",
                "option portrait 0 0x50",
                "text 1 11",
                "option portrait 1 0x51",
                "text 2 13",
                "option portrait 2 0x53",
            ]
        );
    }

    #[test]
    fn a_menu_event_cancelled_goes_idle() {
        let mut world = Probe::new();
        world.set_state(5);
        assert_eq!(controls_message(&mut world, MAIN, Message(0x20), 2), 1);
        assert_eq!(
            log(&mut world),
            ["destroy 1", "lock 0", "classes 2", "state 1"]
        );
    }

    #[test]
    fn a_menu_event_chosen_sends_chuffy_and_goes_idle() {
        let mut world = Probe::new().with_flags(&[here_of(0)]);
        world.set_state(5);
        // The option 1 of the stations offered (1 and the unlocked ones, Chuffy not at 0): station 1.
        assert_eq!(controls_message(&mut world, MAIN, Message(0x20), 3), 1);
        let log = log(&mut world);
        assert_eq!(log[0], format!("set {:#x}", destination_of(1).0));
        assert!(log.contains(&"cutscene request".to_string()));
        assert_eq!(
            &log[log.len() - 4..],
            ["destroy 1", "lock 0", "classes 2", "state 1"]
        );
    }

    #[test]
    fn an_unknown_menu_event_does_nothing() {
        let mut world = Probe::new();
        for event in [1, 4, 9, 0x7FFF] {
            assert_eq!(controls_message(&mut world, MAIN, Message(0x20), event), 1);
        }
        assert_eq!(log(&mut world), Vec::<String>::new());
    }

    #[test]
    fn the_first_update_sets_the_scale_and_the_classes() {
        let mut world = Probe::new();
        controls_first_update(&mut world, MAIN);
        assert_eq!(world.actor().scale, 0.5);
        assert_eq!(log(&mut world), ["classes 2"]);
    }

    #[test]
    fn the_sound_plays_at_the_engines_position() {
        let mut world = Probe::new();
        engine_sound(&mut world, MAIN);
        assert_eq!(log(&mut world), ["loop 1.5 3.5 true [7, 8, 9, 10]"]);
    }

    fn idle_world() -> Probe {
        let mut world = Probe::new();
        world.set_state(1);
        world
    }

    #[test]
    fn the_idle_update_speaks_the_first_visit_once() {
        let mut world = idle_world();
        world.within = true;
        controls_update(&mut world, MAIN);
        assert_eq!(
            log(&mut world),
            [
                "loop 1.5 3.5 true [7, 8, 9, 10]",
                "within 10 250",
                "dialog 3 0xfac 0xe None 0x42",
                "set 0x66d",
            ]
        );
        controls_update(&mut world, MAIN);
        assert_eq!(log(&mut world), ["loop 1.5 3.5 true [7, 8, 9, 10]"]);
    }

    #[test]
    fn the_first_visit_needs_the_player_near_and_both_flags_clear() {
        let mut far = idle_world();
        controls_update(&mut far, MAIN);
        assert_eq!(far.take_log().len(), 2);
        let mut defeated = idle_world();
        defeated.within = true;
        defeated.flags.insert(OLD_KING_COAL_DEFEATED.0);
        controls_update(&mut defeated, MAIN);
        assert_eq!(defeated.take_log().len(), 1);
        let mut introduced = idle_world();
        introduced.within = true;
        introduced.flags.insert(CONTROLS_INTRODUCED.0);
        controls_update(&mut introduced, MAIN);
        assert_eq!(introduced.take_log().len(), 1);
    }

    #[test]
    fn a_talk_request_without_the_button_is_cleared() {
        let mut world = idle_world();
        world.flags.insert(CONTROLS_INTRODUCED.0);
        world.actor().lifecycle.0 = TALK_REQUEST | 0x1234;
        controls_update(&mut world, MAIN);
        assert_eq!(world.actor().lifecycle.0, 0x1234);
        assert_eq!(
            log(&mut world),
            ["loop 1.5 3.5 true [7, 8, 9, 10]", "talk 10 100 0"]
        );
    }

    #[test]
    fn the_talk_button_without_a_request_is_not_asked() {
        let mut world = idle_world();
        world.flags.insert(CONTROLS_INTRODUCED.0);
        world.talk = 1;
        controls_update(&mut world, MAIN);
        assert_eq!(log(&mut world), ["loop 1.5 3.5 true [7, 8, 9, 10]"]);
    }

    #[test]
    fn talking_before_the_defeat_says_not_yet_and_unlatches() {
        let mut world = idle_world();
        world.flags.insert(CONTROLS_INTRODUCED.0);
        world.talk = 1;
        world.actor().lifecycle.0 = TALK_REQUEST;
        world.actor().behaviour.0 = 0x4000_0000;
        controls_update(&mut world, MAIN);
        assert_eq!(world.actor().behaviour.0, 0);
        assert_eq!(world.state(), 2);
        assert_eq!(world.actor().lifecycle.0, 0);
    }

    #[test]
    fn talking_with_no_station_says_so_and_unlatches() {
        let mut world = idle_world();
        world
            .flags
            .extend([CONTROLS_INTRODUCED.0, OLD_KING_COAL_DEFEATED.0]);
        world.flags.extend([here_of(0).0, here_of(1).0]);
        world.talk = 1;
        world.actor().lifecycle.0 = TALK_REQUEST;
        world.actor().behaviour.0 = 0x4000_0000;
        controls_update(&mut world, MAIN);
        assert_eq!(world.actor().behaviour.0, 0);
        assert_eq!(world.state(), 3);
    }

    #[test]
    fn talking_with_stations_opens_the_menu_and_keeps_the_latch() {
        let mut world = idle_world();
        world
            .flags
            .extend([CONTROLS_INTRODUCED.0, OLD_KING_COAL_DEFEATED.0]);
        world.talk = 1;
        world.actor().lifecycle.0 = TALK_REQUEST;
        world.actor().behaviour.0 = 0x4000_0000;
        controls_update(&mut world, MAIN);
        assert_eq!(world.actor().behaviour.0, 0x4000_0000);
        assert_eq!(world.state(), 5);
    }

    #[test]
    fn the_menu_state_updates_the_menu_a_frame() {
        let mut world = Probe::new();
        world.set_state(5);
        controls_update(&mut world, MAIN);
        assert_eq!(
            log(&mut world),
            ["loop 1.5 3.5 true [7, 8, 9, 10]", "menu update"]
        );
        let mut other = Probe::new();
        other.set_state(2);
        controls_update(&mut other, MAIN);
        assert_eq!(other.take_log().len(), 1);
    }

    #[test]
    #[should_panic(expected = "no menu in block 1")]
    fn the_menu_update_without_a_menu_panics() {
        let mut world = Probe::new();
        world.set_state(5);
        world.menu = false;
        controls_update(&mut world, MAIN);
    }

    #[test]
    fn sending_to_a_station_starts_the_cutscene() {
        let mut world = Probe::new().with_flags(&[here_of(4)]);
        send_to_station(&mut world, MAIN, 1);
        assert_eq!(
            log(&mut world),
            [
                format!("set {:#x}", destination_of(1).0).as_str(),
                "cutscene reset",
                "cutscene map 0x104",
                "cutscene return 0xd0",
                "cutscene id 0x6f",
                "cutscene request",
            ]
        );
    }

    #[test]
    fn sending_from_the_witchyworld_station_sets_its_flag() {
        let mut world = Probe::new().with_flags(&[here_of(2)]);
        world.transit.chuffy_tables.stations[2].map = WW_TRAIN_STATION;
        send_to_station(&mut world, MAIN, 0);
        assert!(world.flags.contains(&SENT_FROM_WW_STATION.0));
        assert_eq!(
            log(&mut world)[1],
            format!("set {:#x}", SENT_FROM_WW_STATION.0)
        );
    }

    #[test]
    fn the_ice_station_needs_the_engine_cooled() {
        let mut world = Probe::new().with_flags(&[here_of(0)]);
        world.transit.chuffy_tables.stations[3].map = ICE_TRAIN_STATION;
        send_to_station(&mut world, MAIN, 3);
        assert_eq!(world.state(), 6);
        assert!(!world.flags.contains(&destination_of(3).0));
        world.flags.insert(CHUFFYS_ENGINE_COOLED.0);
        send_to_station(&mut world, MAIN, 3);
        assert!(world.flags.contains(&destination_of(3).0));
    }

    #[test]
    fn sending_with_chuffy_nowhere_is_a_glitch() {
        panics_with("glitch candidate G1", || {
            let mut world = Probe::new();
            send_to_station(&mut world, MAIN, 1);
        });
        panics_with("glitch candidate G1", || {
            let mut world = Probe::new();
            chuffy_level(&mut world);
        });
    }

    #[test]
    fn a_selection_counts_the_stations_offered() {
        let mut world =
            Probe::new().with_flags(&[here_of(0), unlock_of(3).unwrap(), unlock_of(5).unwrap()]);
        send_to_selection(&mut world, MAIN, 1);
        assert!(world.flags.contains(&destination_of(3).0));
        let mut first = Probe::new().with_flags(&[here_of(0), unlock_of(3).unwrap()]);
        send_to_selection(&mut first, MAIN, 0);
        assert!(first.flags.contains(&destination_of(1).0));
        let mut none = Probe::new().with_flags(&[here_of(0)]);
        send_to_selection(&mut none, MAIN, 7);
        assert!(none.take_log().is_empty());
        send_to_selection(&mut none, MAIN, -1);
        assert!(none.take_log().is_empty());
    }

    #[test]
    fn the_cab_exit_leads_to_chuffys_station() {
        let mut world = Probe::new().with_flags(&[here_of(4)]);
        world.map = CHUFFYS_CAB;
        assert_eq!(
            cab_exit(&mut world),
            Some(ChuffyExit {
                map: station_map_of(4),
                exit: 2
            })
        );
        // The cab's level is 0, the station's 1: the level is kept; the flag is stored as 0.
        assert_eq!(log(&mut world), ["keep", "store 0x66b 0"]);
    }

    #[test]
    fn the_cab_exit_reloads_the_level_where_the_flag_says() {
        let mut world = Probe::new().with_flags(&[here_of(4), RELOAD_LEVEL_FROM_CAB]);
        world.map = CHUFFYS_CAB;
        assert!(cab_exit(&mut world).is_some());
        assert_eq!(log(&mut world), ["reload", "store 0x66b 0"]);
        assert!(!world.flags.contains(&RELOAD_LEVEL_FROM_CAB.0));
    }

    #[test]
    fn the_cab_exit_keeps_the_level_only_when_it_differs() {
        let mut world = Probe::new().with_flags(&[here_of(4)]);
        world.map = CHUFFYS_CAB;
        // The cab's level is the high byte of 0xD0: 0; a station in the same level (a high byte 0) keeps nothing.
        world.transit.chuffy_tables.stations[4].map = MapId(0x20);
        assert!(cab_exit(&mut world).is_some());
        assert_eq!(log(&mut world), ["store 0x66b 0"]);
    }

    #[test]
    fn a_station_exit_goes_into_the_cab_where_chuffy_is() {
        let mut world = Probe::new().with_flags(&[here_of(2)]);
        world.map = station_map_of(2);
        world.level = level_of(station_map_of(2));
        assert_eq!(
            cab_exit(&mut world),
            Some(ChuffyExit {
                map: CHUFFYS_CAB,
                exit: 1
            })
        );
        assert_eq!(log(&mut world), ["keep"]);
        world.level = level_of(CHUFFYS_CAB);
        assert!(cab_exit(&mut world).is_some());
        assert!(log(&mut world).is_empty());
        world.flags.clear();
        assert_eq!(cab_exit(&mut world), None);
    }

    #[test]
    fn the_cab_exit_has_glitches() {
        panics_with("glitch candidate G2", || {
            let mut world = Probe::new();
            world.map = CHUFFYS_CAB;
            cab_exit(&mut world);
        });
        panics_with("glitch candidate G2", || {
            let mut world = Probe::new();
            world.map = MapId(0x7777);
            cab_exit(&mut world);
        });
    }

    #[test]
    fn the_wagon_exit_leads_to_the_raised_stations_or_the_first() {
        let mut world = Probe::new().with_flags(&[here_of(3), CHUFFY_RAISED]);
        world.map = CHUFFY_WAGON;
        assert_eq!(
            wagon_exit(&mut world),
            Some(ChuffyExit {
                map: station_map_of(3),
                exit: 3
            })
        );
        // Both maps are in the level 1: nothing is kept.
        assert!(log(&mut world).is_empty());
        let mut low = Probe::new();
        low.map = CHUFFY_WAGON;
        low.transit.chuffy_tables.stations[0].map = MapId(0x121);
        assert_eq!(
            wagon_exit(&mut low),
            Some(ChuffyExit {
                map: GGM_TRAIN_STATION,
                exit: 3
            })
        );
        assert_eq!(log(&mut low), ["keep"]);
    }

    #[test]
    fn the_wagon_exit_keeps_the_level_only_when_it_differs() {
        let mut world = Probe::new().with_flags(&[here_of(3), CHUFFY_RAISED]);
        world.map = CHUFFY_WAGON;
        world.transit.chuffy_tables.stations[3].map = MapId(0x1FF);
        assert!(wagon_exit(&mut world).is_some());
        assert!(log(&mut world).is_empty());
    }

    #[test]
    fn a_station_exit_goes_into_the_wagon() {
        let mut world = Probe::new().with_flags(&[here_of(3)]);
        world.map = station_map_of(3);
        world.level = level_of(CHUFFY_WAGON);
        assert_eq!(
            wagon_exit(&mut world),
            Some(ChuffyExit {
                map: CHUFFY_WAGON,
                exit: 1
            })
        );
        assert!(log(&mut world).is_empty());
        world.level = LevelId(9);
        assert!(wagon_exit(&mut world).is_some());
        assert_eq!(log(&mut world), ["keep"]);
        world.flags.clear();
        assert_eq!(wagon_exit(&mut world), None);
    }

    #[test]
    fn the_first_station_before_the_raising_is_open_to_the_wagon() {
        let mut world = Probe::new();
        world.transit.chuffy_tables.stations[1].map = GGM_TRAIN_STATION;
        world.map = GGM_TRAIN_STATION;
        world.level = LevelId(9);
        assert_eq!(
            wagon_exit(&mut world),
            Some(ChuffyExit {
                map: CHUFFY_WAGON,
                exit: 1
            })
        );
        world.flags.insert(CHUFFY_RAISED.0);
        assert_eq!(wagon_exit(&mut world), None);
    }

    #[test]
    fn the_wagon_exit_has_glitches() {
        panics_with("glitch candidate G3", || {
            let mut world = Probe::new().with_flags(&[CHUFFY_RAISED]);
            world.map = CHUFFY_WAGON;
            wagon_exit(&mut world);
        });
        panics_with("glitch candidate G3", || {
            let mut world = Probe::new();
            world.map = MapId(0x7777);
            wagon_exit(&mut world);
        });
    }

    #[test]
    fn chuffys_level_is_that_of_his_station() {
        let mut world = Probe::new().with_flags(&[here_of(5)]);
        assert_eq!(chuffy_level(&mut world), level_of(station_map_of(5)));
    }

    #[test]
    fn the_draw_hook_draws_the_menu_in_its_layer() {
        let mut world = Probe::new();
        world.layer = 3;
        controls_draw(&mut world, MAIN, &mut DisplayList::default());
        assert_eq!(log(&mut world), ["menu draw"]);
        world.menu = false;
        controls_draw(&mut world, MAIN, &mut DisplayList::default());
        assert!(log(&mut world).is_empty());
        world.layer = 2;
        controls_draw(&mut world, MAIN, &mut DisplayList::default());
        assert_eq!(log(&mut world), ["standard draw"]);
    }

    #[test]
    fn the_menu_title_is_the_portrait() {
        let mut world = Probe::new();
        let at = OptionMenuAt::Block {
            owner: MAIN,
            block: 1,
        };
        set_menu_title(&mut world, MAIN, at);
        assert_eq!(log(&mut world), ["portrait 0x42"]);
    }

    #[test]
    fn the_controls_descriptor_holds_the_four_hooks() {
        let info = controls_kind::<Probe>();
        assert!(fn_addr_eq(
            info.update.unwrap(),
            controls_update::<Probe> as ActorHook<Probe>
        ));
        assert!(fn_addr_eq(
            info.first_update.unwrap(),
            controls_first_update::<Probe> as ActorHook<Probe>
        ));
        assert!(fn_addr_eq(
            info.draw.unwrap(),
            controls_draw::<Probe> as crate::actors::framework::draw::DrawHook<Probe>
        ));
        assert!(fn_addr_eq(
            info.on_message.unwrap(),
            controls_message::<Probe> as MessageHook<Probe>
        ));
    }
}
