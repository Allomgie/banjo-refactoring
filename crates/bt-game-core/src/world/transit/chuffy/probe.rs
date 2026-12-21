//! The probe world of the unit tests of `chuffy` and `chuffy::timetable`: every service answers from a field the test
//! sets and writes one line into the log, in the order the functions call them. The tables are the tests' own (the
//! rows are numbered, no value of the build's data).

use super::super::RomWords;
use super::{
    ChuffyServices, ChuffyStation, ChuffyTables, STATION_COUNT, StationFlags, StationServices,
    TimetableRow,
};
use crate::actors::framework::array::{Actor, ActorIndex, Actors};
use crate::actors::framework::kind::{ActorId, ActorInfo, KindRef};
use crate::actors::framework::markers::MarkerId;
use crate::actors::framework::props::node::NodePropRef;
use crate::actors::framework::world::{ActorWorld, Framework};
use crate::subsystems::progress::GameFlag;
use crate::subsystems::ui::option_menu::{OptionHandler, OptionMenuAt};
use crate::world::manager::{LevelId, MapId};
use crate::world::transit::{Transit, TransitState};
use bt_core::math::vec3::Vec3;
use bt_render::gfx::display_list::DisplayList;
use std::collections::{BTreeMap, BTreeSet};

/// The actor of the probe.
pub const MAIN: ActorIndex = ActorIndex(0);

/// The map of a station row of the tests' tables.
pub fn station_map_of(row: usize) -> MapId {
    MapId(0x100 + row as u16)
}
/// The here flag of a row.
pub fn here_of(row: usize) -> GameFlag {
    GameFlag(0x200 + row as u16)
}
/// The destination flag of a row.
pub fn destination_of(row: usize) -> GameFlag {
    GameFlag(0x300 + row as u16)
}
/// The unlock flag of a row (rows 0 and 1 have none).
pub fn unlock_of(row: usize) -> Option<GameFlag> {
    (row >= 2).then(|| GameFlag(0x400 + row as u16))
}

/// The probe world.
pub struct Probe {
    pub transit: Transit,
    pub framework: Framework,
    pub flags: BTreeSet<u16>,
    pub map: MapId,
    pub level: LevelId,
    pub rom: BTreeMap<u32, u32>,
    pub log: Vec<String>,
    pub menu: bool,
    pub talk: i32,
    pub facing: i32,
    pub within: bool,
    pub player: Vec3,
    pub layer: i32,
    pub prop: Option<NodePropRef>,
    pub prop_at: Vec3,
    pub info: ActorInfo<Probe>,
}

/// The level a map is in for the probe: the map's high byte.
pub fn level_of(map: MapId) -> LevelId {
    LevelId((map.0 >> 8) as u8)
}

impl Probe {
    /// A world with one actor and the tests' tables.
    pub fn new() -> Self {
        let chuffy_tables = ChuffyTables {
            stations: (0..STATION_COUNT)
                .map(|row| ChuffyStation {
                    map: station_map_of(row),
                    here_flag: here_of(row),
                    destination_flag: destination_of(row),
                    unlock_flag: unlock_of(row),
                    menu_text: 0x50 + row as i16,
                })
                .collect(),
            station_flags: (0..STATION_COUNT)
                .map(|row| StationFlags {
                    here_flag: here_of(row),
                    destination_flag: destination_of(row),
                    camera_pods: [0, 0],
                })
                .collect(),
            station_map_offsets: vec![0; STATION_COUNT],
            timetable: (0..STATION_COUNT)
                .map(|row| TimetableRow {
                    map: station_map_of(row),
                    here_flag: here_of(row),
                    dialog: 0x500 + row as i32,
                    destination_flag: destination_of(row),
                    unlock_flag: unlock_of(row),
                })
                .collect(),
            board_camera: [1.0, 2.0, 3.0, 4.0],
            engine_sound_position: Vec3::new(1.5, 2.5, 3.5),
            engine_sound: [7, 8, 9, 10],
        };
        let transit = Transit {
            chuffy_tables,
            ..Transit::default()
        };
        Probe {
            transit,
            framework: Framework {
                actors: Actors::from_actors(vec![Actor {
                    marker: Some(MarkerId(3)),
                    position: Vec3::new(10.0, 20.0, 30.0),
                    ..Actor::default()
                }]),
                ..Framework::default()
            },
            flags: BTreeSet::new(),
            map: MapId(0),
            level: LevelId(0),
            rom: BTreeMap::new(),
            log: Vec::new(),
            menu: true,
            talk: 0,
            facing: 0,
            within: false,
            player: Vec3::ZERO,
            layer: 0,
            prop: None,
            prop_at: Vec3::ZERO,
            info: ActorInfo::default(),
        }
    }

    /// The actor.
    pub fn actor(&mut self) -> &mut Actor {
        self.framework.actors.get_mut(MAIN)
    }

    /// Sets the actor's kind state.
    pub fn set_state(&mut self, state: u32) {
        let actor = self.actor();
        actor.territory.0 = (actor.territory.0 & !(0x3F << 10)) | (state << 10);
    }

    /// The kind state of the actor.
    pub fn state(&mut self) -> u32 {
        self.actor().territory.0 >> 10 & 0x3F
    }

    /// Sets flags.
    pub fn with_flags(mut self, flags: &[GameFlag]) -> Self {
        self.flags.extend(flags.iter().map(|flag| flag.0));
        self
    }

    /// The log, taken.
    pub fn take_log(&mut self) -> Vec<String> {
        std::mem::take(&mut self.log)
    }
}

impl TransitState for Probe {
    fn transit(&self) -> &Transit {
        &self.transit
    }
    fn transit_mut(&mut self) -> &mut Transit {
        &mut self.transit
    }
}

impl ActorWorld for Probe {
    fn framework(&self) -> &Framework {
        &self.framework
    }
    fn framework_mut(&mut self) -> &mut Framework {
        &mut self.framework
    }
    fn kind_info(&mut self, _: KindRef) -> &ActorInfo<Self> {
        &self.info
    }
    fn kind_of(&mut self, _: ActorId) -> Option<KindRef> {
        None
    }
}

impl RomWords for Probe {
    fn rom_word(&mut self, address: u32) -> u32 {
        self.log.push(format!("rom {address:#x}"));
        self.rom.get(&address).copied().unwrap_or(0)
    }
}

impl StationServices for Probe {
    fn current_map(&mut self) -> MapId {
        self.map
    }
    fn progress_flag(&mut self, flag: GameFlag) -> bool {
        self.flags.contains(&flag.0)
    }
    fn set_progress_flag(&mut self, flag: GameFlag) {
        self.log.push(format!("set {:#x}", flag.0));
        self.flags.insert(flag.0);
    }
    fn clear_progress_flag(&mut self, flag: GameFlag) {
        self.log.push(format!("clear {:#x}", flag.0));
        self.flags.remove(&flag.0);
    }
    fn store_progress_flag(&mut self, flag: GameFlag, value: i32) {
        self.log.push(format!("store {:#x} {value}", flag.0));
        if value != 0 {
            self.flags.insert(flag.0);
        } else {
            self.flags.remove(&flag.0);
        }
    }
    fn map_level(&mut self, map: MapId) -> LevelId {
        level_of(map)
    }
    fn current_level(&self) -> LevelId {
        self.level
    }
    fn reload_level_on_next_warp(&mut self) {
        self.log.push("reload".into());
    }
    fn set_keep_level(&mut self) {
        self.log.push("keep".into());
    }
}

impl ChuffyServices for Probe {
    fn start_dialog(
        &mut self,
        owner: Option<MarkerId>,
        dialog: u32,
        options: u32,
        camera_target: Option<&Vec3>,
        voice: i16,
    ) {
        self.log.push(format!(
            "dialog {} {dialog:#x} {options:#x} {:?} {voice:#x}",
            owner.map_or(-1, |marker| i32::from(marker.0)),
            camera_target.map(|point| (point.x, point.y, point.z)),
        ));
    }
    fn talk_button(&mut self, point: &Vec3, range: i32, classes: u32) -> i32 {
        self.log.push(format!("talk {} {range} {classes}", point.x));
        self.talk
    }
    fn talk_button_facing(&mut self, point: &Vec3, range: i32, angle: i32, classes: u32) -> i32 {
        self.log
            .push(format!("facing {} {range} {angle} {classes}", point.x));
        self.facing
    }
    fn player_within(&mut self, point: &Vec3, radius: u32) -> bool {
        self.log.push(format!("within {} {radius}", point.x));
        self.within
    }
    fn player_position(&mut self) -> Vec3 {
        self.log.push("player".into());
        self.player
    }
    fn set_target_classes(&mut self, _: ActorIndex, classes: u32) {
        self.log.push(format!("classes {classes}"));
    }
    fn set_actor_state(&mut self, _: ActorIndex, state: i32) {
        self.log.push(format!("state {state}"));
        self.set_state(state as u32);
    }
    fn set_actor_scale(&mut self, _: ActorIndex, scale: f32) {
        self.log.push(format!("scale {scale}"));
    }
    fn set_main_player_control_lock(&mut self, lock: i32) {
        self.log.push(format!("lock {lock}"));
    }
    fn create_option_menu(
        &mut self,
        _: ActorIndex,
        block: i16,
        handler: OptionHandler,
        inner: Option<OptionHandler>,
        strings: i32,
    ) {
        self.log
            .push(format!("create {block} {handler:?} {inner:?} {strings:#x}"));
    }
    fn destroy_option_menu(&mut self, _: ActorIndex, block: i16) {
        self.log.push(format!("destroy {block}"));
    }
    fn option_menu_at(&mut self, owner: ActorIndex, block: i16) -> Option<OptionMenuAt> {
        self.menu.then_some(OptionMenuAt::Block { owner, block })
    }
    fn reply_menu(&mut self) -> OptionMenuAt {
        OptionMenuAt::Block {
            owner: MAIN,
            block: 1,
        }
    }
    fn update_option_menu(&mut self, _: OptionMenuAt) {
        self.log.push("menu update".into());
    }
    fn draw_option_menu(&mut self, _: OptionMenuAt, _: &mut DisplayList) {
        self.log.push("menu draw".into());
    }
    fn set_menu_visible_count(&mut self, _: OptionMenuAt, count: i32) {
        self.log.push(format!("visible {count}"));
    }
    fn set_menu_option_count(&mut self, _: OptionMenuAt, count: i32) {
        self.log.push(format!("options {count}"));
    }
    fn set_menu_mode(&mut self, _: OptionMenuAt, mode: i32) {
        self.log.push(format!("mode {mode}"));
    }
    fn set_menu_title_portrait(&mut self, _: OptionMenuAt, portrait: i32) {
        self.log.push(format!("portrait {portrait:#x}"));
    }
    fn set_menu_title_cycle(
        &mut self,
        _: OptionMenuAt,
        text: i32,
        first: i32,
        last: i32,
        period: f32,
    ) {
        self.log
            .push(format!("cycle {text} {first} {last} {period}"));
    }
    fn set_menu_box_layout(
        &mut self,
        _: OptionMenuAt,
        x: i32,
        y: i32,
        spacing: i32,
        scale: f32,
        open_extent: f32,
    ) {
        self.log.push(format!(
            "layout {x:#x} {y:#x} {spacing:#x} {scale} {open_extent}"
        ));
    }
    fn set_menu_open_delay(&mut self, _: OptionMenuAt, delay: f32) {
        self.log.push(format!("delay {delay}"));
    }
    fn start_menu(&mut self, _: OptionMenuAt) {
        self.log.push("start".into());
    }
    fn set_menu_option_text(&mut self, _: OptionMenuAt, index: i32, text: i32) {
        self.log.push(format!("text {index} {text}"));
    }
    fn set_menu_option_portrait(&mut self, _: OptionMenuAt, index: i32, portrait: i32) {
        self.log
            .push(format!("option portrait {index} {portrait:#x}"));
    }
    fn current_draw_layer(&mut self) -> i32 {
        self.layer
    }
    fn standard_draw(&mut self, _: ActorIndex, _: &mut DisplayList) {
        self.log.push("standard draw".into());
    }
    fn update_loop_sound(
        &mut self,
        _: ActorIndex,
        position: &Vec3,
        enable: bool,
        sound: &[u32; 4],
    ) -> bool {
        self.log.push(format!(
            "loop {} {} {enable} {sound:?}",
            position.x, position.z
        ));
        true
    }
    fn reset_cutscene_director(&mut self) {
        self.log.push("cutscene reset".into());
    }
    fn set_cutscene_map(&mut self, map: MapId) {
        self.log.push(format!("cutscene map {:#x}", map.0));
    }
    fn set_cutscene_return_map(&mut self, map: MapId) {
        self.log.push(format!("cutscene return {:#x}", map.0));
    }
    fn set_cutscene_id(&mut self, cutscene: i32) {
        self.log.push(format!("cutscene id {cutscene:#x}"));
    }
    fn request_cutscene_map(&mut self) {
        self.log.push("cutscene request".into());
    }
    fn first_prop_with_id_near(&mut self, id: i32, position: &Vec3) -> Option<NodePropRef> {
        self.log.push(format!("find {id:#x} {}", position.x));
        self.prop
    }
    fn prop_position(&mut self, prop: NodePropRef) -> Vec3 {
        self.log.push(format!("prop {}", prop.0));
        self.prop_at
    }
    fn clear_dialog_choice(&mut self) {
        self.log.push("clear choice".into());
    }
    fn set_dialog_camera(&mut self, shot: &[f32; 4], scale: f32) {
        self.log.push(format!("camera {shot:?} {scale}"));
    }
}
