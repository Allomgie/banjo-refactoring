//! `world::transit::chuffy::timetable` (TU `ch/timetable.c`; plan `4d/l8/chuffy.md`, F18 to F28): the timetable
//! boards at Chuffy's stations, an actor kind. A board speaks when the player steps onto the tracks in front of it
//! and, at the talk button, tells where Chuffy is; at a station that is open it offers to call the train and starts
//! the arrival cutscene.
//!
//! | Original | Item |
//! |---|---|
//! | `func_80800000_chtimetable`, `func_80800058_chtimetable` | [`track_marker_position`], [`board_first_update`] |
//! | `func_808000B0_chtimetable`, `func_8080016C_chtimetable` | [`board_row`], [`can_call_train`] |
//! | `func_8080025C_chtimetable`, `func_808002D4_chtimetable` | [`call_train`], [`station_dialog`] |
//! | `func_80800308_chtimetable`, `func_80800364_chtimetable` | [`chuffy_map`], [`board_speak`] |
//! | `func_80800404_chtimetable`, `func_808005B8_chtimetable` | [`board_update`], [`board_message`] |
//! | `chtimetable_entrypoint_0` | [`board_kind`] |
//!
//! - The rows are ROM content ([`super::TimetableRow`], filled by the loader).
//! - **\[D\]** The descriptor sets the hooks the unit ports (the update, the first update and the message hook);
//!   the draw (`func_80101870`), the spawn and the data words belong to the framework and the loader.
//! - **\[D\]** The board's scale and marker positions live in the actor's local block: marker 1 at +0x18, marker 0
//!   at +0x28 of the actor (offsets 0 and 0x10 of the block).
//! - **Glitch candidates (G4, G5):** the original's scans run over eleven rows where the table has seven (the next
//!   four are the camera and the descriptor), and a map without a node prop converts a position at address 0; the
//!   port panics with a message of its own.

use super::{
    CHUFFY_RAISED, CHUFFYS_ENGINE_COOLED, ChuffyServices, ICE_TRAIN_STATION, LINE_VOICE,
    OLD_KING_COAL_DEFEATED, StationServices,
};
use crate::actors::framework::array::{Actor, ActorIndex};
use crate::actors::framework::kind::ActorInfo;
use crate::actors::framework::messages::Message;
use crate::subsystems::progress::GameFlag;
use crate::world::manager::MapId;
use bt_core::math::geometry::is_point_in_box;
use bt_core::math::vec3::{Vec3, add_assign, set};

/// The rows of the table.
const TABLE_ROWS: usize = super::STATION_COUNT;
/// The first node prop id of the track markers (index 0); index 1 is the next.
const MARKER_PROP_BASE: i32 = 0x51F;
/// The y of a track marker.
const MARKER_Y: f32 = -50.0;
/// The z of a track marker.
const MARKER_Z: f32 = -1100.0;
/// The factor of the scale the first update gives the board.
const SCALE_FACTOR: f32 = 0.75;
/// The block offset of marker 0's position.
const MARKER_0: usize = 0x10;
/// The block offset of marker 1's position.
const MARKER_1: usize = 0;

/// The flag set when the train is called (named by its use).
pub const TRAIN_CALLED: GameFlag = GameFlag(0x6B7);
/// The cutscene of the train's arrival.
const ARRIVAL_CUTSCENE: i32 = 0x72;
/// The line a board speaks when the player steps onto the tracks.
const LINE_TRACKS: i32 = 0xD07;
/// The line without Chuffy raised.
const LINE_NOT_RAISED: i32 = 0xCF3;
/// The line where Chuffy stands.
const LINE_CHUFFY_HERE: i32 = 0xCF4;
/// The line that offers the train.
const LINE_OFFER: i32 = 0xD06;
/// The first of the station lines (a board's dialog; the last is `LINE_LAST_STATION`).
const LINE_FIRST_STATION: i32 = 0xCF5;
/// The last of the station lines.
const LINE_LAST_STATION: i32 = 0xCFB;
/// Added to the options of every line a board speaks.
const OPTIONS_SPOKEN: u32 = 6;
/// The options of the line on the tracks.
const OPTIONS_TRACKS: u32 = 1;
/// The options of the line the talk button asks for.
const OPTIONS_TALK: u32 = 9;
/// The options of the offer.
const OPTIONS_OFFER: u32 = 0x48;
/// The range of the talk button in front of a board.
const TALK_RANGE: i32 = 250;
/// The angle the player must face the board within.
const TALK_ANGLE: i32 = 60;
/// The state of a board that listens to the talk button.
const BOARD_LISTENING: i32 = 1;
/// The lifecycle bit set while the player is in box one.
const IN_BOX_ONE: u32 = 1 << 20;
/// The lifecycle bit set while the player is in box two.
const IN_BOX_TWO: u32 = 1 << 19;
/// The messages of a board.
const MESSAGE_DIALOG_CAMERA: Message = Message(0x52);

/// The corners of the boxes around the markers, relative to the marker.
const BOX_ONE: ([f32; 3], [f32; 3]) = ([-500.0, 0.0, -700.0], [0.0, 1500.0, 700.0]);
/// See [`BOX_ONE`].
const BOX_TWO: ([f32; 3], [f32; 3]) = ([0.0, 0.0, -700.0], [500.0, 1500.0, 700.0]);

/// A vector of the actor's local block.
fn local_vec3(actor: &Actor, offset: usize) -> Vec3 {
    let word = |at: usize| {
        let bytes: [u8; 4] = actor.local[offset + at..offset + at + 4]
            .try_into()
            .expect("a word of the local block");
        f32::from_ne_bytes(bytes)
    };
    Vec3::new(word(0), word(4), word(8))
}

/// Stores a vector into the actor's local block.
fn set_local_vec3(actor: &mut Actor, offset: usize, value: &Vec3) {
    for (at, part) in [value.x, value.y, value.z].into_iter().enumerate() {
        actor.local[offset + 4 * at..offset + 4 * at + 4].copy_from_slice(&part.to_ne_bytes());
    }
}

/// F18. Where the track marker of an index (0 or 1) is: the position of the first node prop with the id 0x51F plus
/// the index near the board, with its y and z fixed.
///
/// # Panics
///
/// "chuffy board: no node prop for the track marker (glitch candidate G4)" where the map has no such prop (the
/// original converts a position at address 0).
#[doc(alias = "func_80800000_chtimetable")]
pub fn track_marker_position<W: ChuffyServices>(
    world: &mut W,
    actor: ActorIndex,
    index: i32,
) -> Vec3 {
    let position = world.actors().get(actor).position;
    let prop = world
        .first_prop_with_id_near(MARKER_PROP_BASE + index, &position)
        .expect("chuffy board: no node prop for the track marker (glitch candidate G4)");
    let mut marker = world.prop_position(prop);
    marker.z = MARKER_Z;
    marker.y = MARKER_Y;
    marker
}

/// F19. The first update: the scale to three quarters, then both track markers into the actor's block.
#[doc(alias = "func_80800058_chtimetable")]
pub fn board_first_update<W: ChuffyServices>(world: &mut W, actor: ActorIndex) {
    let scale = world.actors().get(actor).scale;
    world.set_actor_scale(actor, scale * SCALE_FACTOR);
    let first = track_marker_position(world, actor, 0);
    set_local_vec3(world.actors_mut().get_mut(actor), MARKER_0, &first);
    let second = track_marker_position(world, actor, 1);
    set_local_vec3(world.actors_mut().get_mut(actor), MARKER_1, &second);
}

/// F20. The index of the row of a map.
///
/// # Panics
///
/// "chuffy board: no row has this map (glitch candidate G5)" where the scan reaches the table's end (the original
/// reads the next four rows, which are the board's camera and descriptor, and ends at -1).
#[doc(alias = "func_808000B0_chtimetable")]
pub fn board_row<W: StationServices>(world: &mut W, map: MapId) -> usize {
    world
        .transit()
        .chuffy_tables
        .timetable
        .iter()
        .position(|row| row.map == map)
        .expect("chuffy board: no row has this map (glitch candidate G5)")
}

/// F21. Whether the train can be called to a station: Chuffy can be used, the ice station's engine is cooled, the
/// row's unlock flag (if it has one) is set and Chuffy is not there.
#[doc(alias = "func_8080016C_chtimetable")]
pub fn can_call_train<W: StationServices>(world: &mut W, map: MapId) -> bool {
    if !world.progress_flag(OLD_KING_COAL_DEFEATED) {
        return false;
    }
    if map == ICE_TRAIN_STATION && !world.progress_flag(CHUFFYS_ENGINE_COOLED) {
        return false;
    }
    let row = board_row(world, map);
    let row = world.transit().chuffy_tables.timetable[row];
    if let Some(unlock) = row.unlock_flag
        && !world.progress_flag(unlock)
    {
        return false;
    }
    !world.progress_flag(row.here_flag)
}

/// F22. Calls the train to a station: its destination flag and the called flag are set, and the arrival cutscene
/// starts (in the map Chuffy is in, returning to the station's map).
#[doc(alias = "func_8080025C_chtimetable")]
pub fn call_train<W: ChuffyServices>(world: &mut W, chuffy_map: MapId, map: MapId) {
    let row = board_row(world, map);
    let destination = world.transit().chuffy_tables.timetable[row].destination_flag;
    world.set_progress_flag(destination);
    world.set_progress_flag(TRAIN_CALLED);
    world.reset_cutscene_director();
    world.set_cutscene_map(chuffy_map);
    world.set_cutscene_return_map(map);
    world.set_cutscene_id(ARRIVAL_CUTSCENE);
    world.request_cutscene_map();
}

/// F23. The board's line about the station of a map.
#[doc(alias = "func_808002D4_chtimetable")]
pub fn station_dialog<W: StationServices>(world: &mut W, map: MapId) -> i32 {
    let row = board_row(world, map);
    world.transit().chuffy_tables.timetable[row].dialog
}

/// F24. The map Chuffy stands in: the map of the first row whose here flag is set.
///
/// # Panics
///
/// "chuffy board: no row has Chuffy (glitch candidate G5)" where no here flag is set in the seven rows.
#[doc(alias = "func_80800308_chtimetable")]
pub fn chuffy_map<W: StationServices>(world: &mut W) -> MapId {
    let row = (0..TABLE_ROWS)
        .find(|&row| {
            let here_flag = world.transit().chuffy_tables.timetable[row].here_flag;
            world.progress_flag(here_flag)
        })
        .expect("chuffy board: no row has Chuffy (glitch candidate G5)");
    world.transit().chuffy_tables.timetable[row].map
}

/// F25. The board speaks. With no line given, the line comes from Chuffy: without the raised flag the line 0xCF3;
/// with it, 0xCF4 where Chuffy stands in the current map, else the line of the station Chuffy is at. The talk
/// latch is set. Returns 1.
#[doc(alias = "func_80800364_chtimetable")]
pub fn board_speak<W: ChuffyServices>(
    world: &mut W,
    actor: ActorIndex,
    dialog: i32,
    options: u32,
) -> i32 {
    let options = options | OPTIONS_SPOKEN;
    let mut dialog = dialog;
    if dialog == 0 {
        if world.progress_flag(CHUFFY_RAISED) {
            let chuffy = chuffy_map(world);
            let map = world.current_map();
            dialog = if chuffy == map {
                LINE_CHUFFY_HERE
            } else {
                station_dialog(world, chuffy)
            };
        } else {
            dialog = LINE_NOT_RAISED;
        }
    }
    let (marker, position) = {
        let this = world.actors().get(actor);
        (this.marker, this.position)
    };
    world.start_dialog(marker, dialog as u32, options, Some(&position), LINE_VOICE);
    world
        .actors_mut()
        .get_mut(actor)
        .behaviour
        .set_talk_latched(true);
    1
}

/// A box around a marker: the corners of the table plus the marker's position.
fn box_around(corners: &([f32; 3], [f32; 3]), marker: &Vec3) -> (Vec3, Vec3) {
    let mut low = Vec3::ZERO;
    let mut high = Vec3::ZERO;
    set(&mut low, corners.0[0], corners.0[1], corners.0[2]);
    set(&mut high, corners.1[0], corners.1[1], corners.1[2]);
    add_assign(&mut low, marker);
    add_assign(&mut high, marker);
    (low, high)
}

/// F26. The update. While the board is not talking: box one around marker 0 and box two around marker 1, each
/// tested in turn with the player's position; on entering one (its lifecycle bit clear) the board speaks the line
/// 0xD07 and sets the bit, outside the bit is cleared. Then in state 1 with the player facing the board at the talk
/// button (250, 60), the board speaks the line Chuffy's state gives.
#[doc(alias = "func_80800404_chtimetable")]
pub fn board_update<W: ChuffyServices>(world: &mut W, actor: ActorIndex) {
    if !world.actors().get(actor).behaviour.talk_latched() {
        let player = world.player_position();
        for (corners, marker_offset, bit) in [
            (&BOX_ONE, MARKER_0, IN_BOX_ONE),
            (&BOX_TWO, MARKER_1, IN_BOX_TWO),
        ] {
            let marker = local_vec3(world.actors().get(actor), marker_offset);
            let (low, high) = box_around(corners, &marker);
            if is_point_in_box(&low, &high, &player) {
                if world.actors().get(actor).lifecycle.0 & bit == 0 {
                    board_speak(world, actor, LINE_TRACKS, OPTIONS_TRACKS);
                    world.actors_mut().get_mut(actor).lifecycle.0 |= bit;
                }
            } else {
                world.actors_mut().get_mut(actor).lifecycle.0 &= !bit;
            }
        }
    }
    let state = world.actors().get(actor).territory.kind_state() as i32;
    let position = world.actors().get(actor).position;
    if state == BOARD_LISTENING
        && world.talk_button_facing(&position, TALK_RANGE, TALK_ANGLE, 0) != 0
    {
        board_speak(world, actor, 0, OPTIONS_TALK);
    }
}

/// F27. The board's message hook. 0x2E (a dialog ended; the high half the dialog, the low half the choice): the
/// talk latch is cleared; the offer with the choice 1 calls the train (from Chuffy's map to the current); a
/// station's line offers the train if it can be called here (the offer spoken, 1 returned) and otherwise, like the
/// line 0xCF4, clears the dialog's choice. 0x52: the dialog camera from the board's four floats and the actor's
/// scale. Returns 1 for these, else 0.
#[doc(alias = "func_808005B8_chtimetable")]
pub fn board_message<W: ChuffyServices>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    argument: i32,
) -> i32 {
    match message {
        Message::DIALOG_ENDED => {
            world
                .actors_mut()
                .get_mut(actor)
                .behaviour
                .set_talk_latched(false);
            let dialog = i32::from((argument >> 16) as i16);
            let choice = i32::from(argument as i16);
            match dialog {
                LINE_OFFER => {
                    if choice == 1 {
                        let chuffy = chuffy_map(world);
                        let map = world.current_map();
                        call_train(world, chuffy, map);
                    }
                }
                LINE_FIRST_STATION..=LINE_LAST_STATION => {
                    let _chuffy = chuffy_map(world);
                    let map = world.current_map();
                    if can_call_train(world, map) {
                        board_speak(world, actor, LINE_OFFER, OPTIONS_OFFER);
                        return 1;
                    }
                    world.clear_dialog_choice();
                }
                LINE_CHUFFY_HERE => world.clear_dialog_choice(),
                _ => {}
            }
        }
        MESSAGE_DIALOG_CAMERA => {
            let shot = world.transit().chuffy_tables.board_camera;
            let scale = world.actors().get(actor).scale;
            world.set_dialog_camera(&shot, scale);
        }
        _ => return 0,
    }
    1
}

/// F28. The board's descriptor: the hooks the unit ports (the update, the first update, the message hook).
#[doc(alias = "chtimetable_entrypoint_0")]
#[doc(alias = "_chtimetable_entrypoint_0")]
pub fn board_kind<W: ChuffyServices>() -> ActorInfo<W> {
    ActorInfo {
        update: Some(board_update::<W>),
        first_update: Some(board_first_update::<W>),
        on_message: Some(board_message::<W>),
        ..ActorInfo::default()
    }
}

#[cfg(test)]
mod tests {
    use super::super::STATION_COUNT;
    use super::super::probe::{MAIN, Probe, destination_of, here_of, station_map_of, unlock_of};
    use super::*;
    use crate::actors::framework::kind::{ActorHook, MessageHook};
    use crate::actors::framework::props::node::NodePropRef;
    use std::ptr::fn_addr_eq;

    fn panics_with(message: &str, f: impl FnOnce() + std::panic::UnwindSafe) {
        let error = std::panic::catch_unwind(f).expect_err("it panics");
        let text = error
            .downcast_ref::<String>()
            .cloned()
            .or_else(|| error.downcast_ref::<&str>().map(|s| (*s).to_string()))
            .unwrap_or_default();
        assert!(text.contains(message), "{text}");
    }

    fn set_marker(world: &mut Probe, offset: usize, value: Vec3) {
        set_local_vec3(world.actor(), offset, &value);
    }

    #[test]
    fn a_track_marker_is_the_props_position_with_fixed_y_and_z() {
        let mut world = Probe::new();
        world.prop = Some(NodePropRef(9));
        world.prop_at = Vec3::new(1.0, 2.0, 3.0);
        assert_eq!(
            track_marker_position(&mut world, MAIN, 1),
            Vec3::new(1.0, -50.0, -1100.0)
        );
        assert_eq!(world.take_log(), ["find 0x520 10", "prop 9"]);
        track_marker_position(&mut world, MAIN, 0);
        assert_eq!(world.take_log()[0], "find 0x51f 10");
    }

    #[test]
    fn a_track_marker_without_a_prop_is_a_glitch() {
        panics_with("glitch candidate G4", || {
            let mut world = Probe::new();
            track_marker_position(&mut world, MAIN, 0);
        });
    }

    #[test]
    fn the_first_update_scales_and_stores_both_markers() {
        let mut world = Probe::new();
        world.actor().scale = 2.0;
        world.prop = Some(NodePropRef(4));
        world.prop_at = Vec3::new(5.0, 6.0, 7.0);
        board_first_update(&mut world, MAIN);
        assert_eq!(
            world.take_log(),
            [
                "scale 1.5",
                "find 0x51f 10",
                "prop 4",
                "find 0x520 10",
                "prop 4"
            ]
        );
        let expected = Vec3::new(5.0, -50.0, -1100.0);
        assert_eq!(local_vec3(world.actor(), MARKER_0), expected);
        assert_eq!(local_vec3(world.actor(), MARKER_1), expected);
        // The two markers are distinct: only the first differs afterwards.
        world.prop_at = Vec3::new(8.0, 0.0, 0.0);
        let mut second = Probe::new();
        second.prop = Some(NodePropRef(4));
        second.prop_at = Vec3::new(8.0, 0.0, 0.0);
        board_first_update(&mut second, MAIN);
        assert_eq!(local_vec3(second.actor(), MARKER_0).x, 8.0);
        assert_eq!(local_vec3(second.actor(), MARKER_1).x, 8.0);
    }

    #[test]
    fn a_row_is_found_by_its_map_over_the_seven_rows() {
        let mut world = Probe::new();
        for row in 0..STATION_COUNT {
            assert_eq!(board_row(&mut world, station_map_of(row)), row);
        }
    }

    #[test]
    fn a_map_with_no_row_is_a_glitch() {
        panics_with("glitch candidate G5", || {
            let mut world = Probe::new();
            board_row(&mut world, MapId(0x7777));
        });
        panics_with("glitch candidate G5", || {
            let mut world = Probe::new();
            chuffy_map(&mut world);
        });
    }

    #[test]
    fn the_train_can_be_called_only_after_the_defeat() {
        let mut world = Probe::new();
        assert!(!can_call_train(&mut world, station_map_of(0)));
        world.flags.insert(OLD_KING_COAL_DEFEATED.0);
        assert!(can_call_train(&mut world, station_map_of(0)));
    }

    #[test]
    fn the_train_is_not_called_where_chuffy_stands() {
        let mut world = Probe::new().with_flags(&[OLD_KING_COAL_DEFEATED, here_of(1)]);
        assert!(!can_call_train(&mut world, station_map_of(1)));
        assert!(can_call_train(&mut world, station_map_of(0)));
    }

    #[test]
    fn the_unlock_flag_of_the_row_is_needed() {
        let mut world = Probe::new().with_flags(&[OLD_KING_COAL_DEFEATED]);
        assert!(!can_call_train(&mut world, station_map_of(3)));
        world.flags.insert(unlock_of(3).unwrap().0);
        assert!(can_call_train(&mut world, station_map_of(3)));
    }

    #[test]
    fn the_ice_station_needs_the_engine_cooled_for_the_train() {
        let mut world = Probe::new().with_flags(&[OLD_KING_COAL_DEFEATED]);
        world.transit.chuffy_tables.timetable[0].map = ICE_TRAIN_STATION;
        assert!(!can_call_train(&mut world, ICE_TRAIN_STATION));
        world.flags.insert(CHUFFYS_ENGINE_COOLED.0);
        assert!(can_call_train(&mut world, ICE_TRAIN_STATION));
        // Another station does not ask for the engine.
        world.flags.remove(&CHUFFYS_ENGINE_COOLED.0);
        assert!(can_call_train(&mut world, station_map_of(1)));
    }

    #[test]
    fn calling_the_train_sets_the_flags_and_starts_the_cutscene() {
        let mut world = Probe::new();
        call_train(&mut world, MapId(0x222), station_map_of(4));
        assert_eq!(
            world.take_log(),
            [
                format!("set {:#x}", destination_of(4).0).as_str(),
                "set 0x6b7",
                "cutscene reset",
                "cutscene map 0x222",
                "cutscene return 0x104",
                "cutscene id 0x72",
                "cutscene request",
            ]
        );
    }

    #[test]
    fn the_stations_line_is_its_rows() {
        let mut world = Probe::new();
        assert_eq!(station_dialog(&mut world, station_map_of(2)), 0x502);
    }

    #[test]
    fn chuffys_map_is_the_first_row_with_the_here_flag() {
        let mut world = Probe::new().with_flags(&[here_of(5), here_of(3)]);
        assert_eq!(chuffy_map(&mut world), station_map_of(3));
        let mut last = Probe::new().with_flags(&[here_of(6)]);
        assert_eq!(chuffy_map(&mut last), station_map_of(6));
    }

    #[test]
    fn speaking_with_a_line_speaks_it_and_latches() {
        let mut world = Probe::new();
        assert_eq!(board_speak(&mut world, MAIN, 0xD07, 1), 1);
        assert_eq!(
            world.take_log(),
            ["dialog 3 0xd07 0x7 Some((10.0, 20.0, 30.0)) 0x42"]
        );
        assert!(world.actor().behaviour.talk_latched());
    }

    #[test]
    fn speaking_without_a_line_asks_chuffys_state() {
        let mut world = Probe::new();
        board_speak(&mut world, MAIN, 0, 9);
        assert_eq!(
            world.take_log(),
            ["dialog 3 0xcf3 0xf Some((10.0, 20.0, 30.0)) 0x42"]
        );
        world.flags.insert(CHUFFY_RAISED.0);
        world.flags.insert(here_of(2).0);
        world.map = station_map_of(2);
        board_speak(&mut world, MAIN, 0, 9);
        assert_eq!(
            world.take_log(),
            ["dialog 3 0xcf4 0xf Some((10.0, 20.0, 30.0)) 0x42"]
        );
        world.map = station_map_of(4);
        board_speak(&mut world, MAIN, 0, 9);
        assert_eq!(
            world.take_log(),
            ["dialog 3 0x502 0xf Some((10.0, 20.0, 30.0)) 0x42"]
        );
    }

    fn player_in_box_two(world: &mut Probe) {
        set_marker(world, MARKER_1, Vec3::new(0.0, 0.0, 0.0));
        set_marker(world, MARKER_0, Vec3::new(5000.0, 0.0, 0.0));
        world.player = Vec3::new(100.0, 100.0, 0.0);
    }

    #[test]
    fn entering_box_two_speaks_once_and_sets_the_bit() {
        let mut world = Probe::new();
        player_in_box_two(&mut world);
        board_update(&mut world, MAIN);
        assert_eq!(
            world.take_log(),
            ["player", "dialog 3 0xd07 0x7 Some((10.0, 20.0, 30.0)) 0x42"]
        );
        assert_eq!(world.actor().lifecycle.0, IN_BOX_TWO);
        assert!(world.actor().behaviour.talk_latched());
        world.actor().behaviour.0 = 0;
        board_update(&mut world, MAIN);
        assert_eq!(world.take_log(), ["player"]);
        assert_eq!(world.actor().lifecycle.0, IN_BOX_TWO);
    }

    #[test]
    fn entering_box_one_speaks_and_sets_its_bit() {
        let mut world = Probe::new();
        set_marker(&mut world, MARKER_0, Vec3::new(0.0, 0.0, 0.0));
        set_marker(&mut world, MARKER_1, Vec3::new(5000.0, 0.0, 0.0));
        world.player = Vec3::new(-100.0, 100.0, 0.0);
        board_update(&mut world, MAIN);
        assert_eq!(world.actor().lifecycle.0, IN_BOX_ONE);
        assert_eq!(world.take_log().len(), 2);
    }

    #[test]
    fn leaving_a_box_clears_its_bit() {
        let mut world = Probe::new();
        set_marker(&mut world, MARKER_0, Vec3::new(5000.0, 0.0, 0.0));
        set_marker(&mut world, MARKER_1, Vec3::new(5000.0, 0.0, 0.0));
        world.actor().lifecycle.0 = IN_BOX_ONE | IN_BOX_TWO | 0x1;
        world.player = Vec3::new(0.0, 100.0, 0.0);
        board_update(&mut world, MAIN);
        assert_eq!(world.actor().lifecycle.0, 0x1);
        assert_eq!(world.take_log(), ["player"]);
    }

    #[test]
    fn the_boxes_are_strict_and_around_the_markers() {
        let mut world = Probe::new();
        set_marker(&mut world, MARKER_1, Vec3::new(1000.0, 10.0, 0.0));
        set_marker(&mut world, MARKER_0, Vec3::new(9000.0, 0.0, 0.0));
        // Box two: x in (1000, 1500), y in (10, 1510), z in (-700, 700).
        for (player, inside) in [
            (Vec3::new(1000.0, 100.0, 0.0), false),
            (Vec3::new(1500.0, 100.0, 0.0), false),
            (Vec3::new(1200.0, 10.0, 0.0), false),
            (Vec3::new(1200.0, 1510.0, 0.0), false),
            (Vec3::new(1200.0, 100.0, -700.0), false),
            (Vec3::new(1200.0, 100.0, 700.0), false),
            (Vec3::new(1200.0, 100.0, 0.0), true),
        ] {
            world.actor().lifecycle.0 = 0;
            world.player = player;
            board_update(&mut world, MAIN);
            assert_eq!(
                world.actor().lifecycle.0 & IN_BOX_TWO != 0,
                inside,
                "{player:?}"
            );
            world.actor().behaviour.0 = 0;
            world.take_log();
        }
    }

    #[test]
    fn box_one_is_strict_and_left_of_its_marker() {
        let mut world = Probe::new();
        set_marker(&mut world, MARKER_0, Vec3::new(1000.0, 10.0, 0.0));
        set_marker(&mut world, MARKER_1, Vec3::new(9000.0, 0.0, 0.0));
        // Box one: x in (500, 1000), y in (10, 1510), z in (-700, 700).
        for (player, inside) in [
            (Vec3::new(500.0, 100.0, 0.0), false),
            (Vec3::new(1000.0, 100.0, 0.0), false),
            (Vec3::new(800.0, 10.0, 0.0), false),
            (Vec3::new(800.0, 1510.0, 0.0), false),
            (Vec3::new(800.0, 100.0, -700.0), false),
            (Vec3::new(800.0, 100.0, 700.0), false),
            (Vec3::new(800.0, 100.0, 0.0), true),
        ] {
            world.actor().lifecycle.0 = 0;
            world.player = player;
            board_update(&mut world, MAIN);
            assert_eq!(
                world.actor().lifecycle.0 & IN_BOX_ONE != 0,
                inside,
                "{player:?}"
            );
            world.actor().behaviour.0 = 0;
            world.take_log();
        }
    }

    #[test]
    fn a_talking_board_skips_the_boxes() {
        let mut world = Probe::new();
        player_in_box_two(&mut world);
        world.actor().behaviour.0 = 0x4000_0000;
        board_update(&mut world, MAIN);
        assert!(world.take_log().is_empty());
        assert_eq!(world.actor().lifecycle.0, 0);
    }

    #[test]
    fn the_listening_state_speaks_to_a_facing_player() {
        let mut world = Probe::new();
        set_marker(&mut world, MARKER_0, Vec3::new(5000.0, 0.0, 0.0));
        set_marker(&mut world, MARKER_1, Vec3::new(5000.0, 0.0, 0.0));
        world.player = Vec3::new(0.0, 0.0, 0.0);
        world.set_state(1);
        board_update(&mut world, MAIN);
        assert_eq!(world.take_log(), ["player", "facing 10 250 60 0"]);
        world.facing = 1;
        board_update(&mut world, MAIN);
        assert_eq!(
            world.take_log(),
            [
                "player",
                "facing 10 250 60 0",
                "dialog 3 0xcf3 0xf Some((10.0, 20.0, 30.0)) 0x42"
            ]
        );
        world.set_state(2);
        board_update(&mut world, MAIN);
        assert!(!world.take_log().contains(&"facing 10 250 60 0".to_string()));
    }

    #[test]
    fn the_end_of_a_dialog_unlatches_the_board() {
        let mut world = Probe::new();
        world.actor().behaviour.0 = 0x4000_0000;
        assert_eq!(board_message(&mut world, MAIN, Message::DIALOG_ENDED, 0), 1);
        assert_eq!(world.actor().behaviour.0, 0);
        assert!(world.take_log().is_empty());
    }

    #[test]
    fn accepting_the_offer_calls_the_train() {
        let mut world = Probe::new().with_flags(&[here_of(2)]);
        world.map = station_map_of(4);
        assert_eq!(
            board_message(&mut world, MAIN, Message::DIALOG_ENDED, (0xD06 << 16) | 1),
            1
        );
        let log = world.take_log();
        assert_eq!(log[0], format!("set {:#x}", destination_of(4).0));
        assert!(log.contains(&"cutscene map 0x102".to_string()));
        assert!(log.contains(&"cutscene return 0x104".to_string()));
        let mut declined = Probe::new().with_flags(&[here_of(2)]);
        assert_eq!(
            board_message(&mut declined, MAIN, Message::DIALOG_ENDED, 0xD06 << 16),
            1
        );
        assert!(declined.take_log().is_empty());
    }

    #[test]
    fn a_station_line_offers_the_train_where_it_can_be_called() {
        let mut world = Probe::new().with_flags(&[OLD_KING_COAL_DEFEATED, here_of(2)]);
        world.map = station_map_of(0);
        assert_eq!(
            board_message(&mut world, MAIN, Message::DIALOG_ENDED, 0xCF5 << 16),
            1
        );
        assert_eq!(
            world.take_log(),
            ["dialog 3 0xd06 0x4e Some((10.0, 20.0, 30.0)) 0x42"]
        );
        assert!(world.actor().behaviour.talk_latched());
    }

    #[test]
    fn a_station_line_where_the_train_cannot_come_clears_the_choice() {
        for line in [0xCF5, 0xCFB, 0xCF4] {
            let mut world = Probe::new().with_flags(&[here_of(2)]);
            world.map = station_map_of(0);
            assert_eq!(
                board_message(&mut world, MAIN, Message::DIALOG_ENDED, line << 16),
                1
            );
            assert_eq!(world.take_log(), ["clear choice"], "{line:#x}");
        }
    }

    #[test]
    fn other_lines_do_nothing() {
        for line in [0xCF2, 0xCFC, 0xD05, 0xD07, 0] {
            let mut world = Probe::new().with_flags(&[here_of(2)]);
            world.map = station_map_of(0);
            assert_eq!(
                board_message(&mut world, MAIN, Message::DIALOG_ENDED, line << 16),
                1
            );
            assert!(world.take_log().is_empty(), "{line:#x}");
        }
    }

    #[test]
    fn the_dialog_camera_gets_the_shot_and_the_scale() {
        let mut world = Probe::new();
        world.actor().scale = 0.25;
        assert_eq!(board_message(&mut world, MAIN, Message(0x52), 0), 1);
        assert_eq!(world.take_log(), ["camera [1.0, 2.0, 3.0, 4.0] 0.25"]);
    }

    #[test]
    fn other_messages_are_not_answered() {
        let mut world = Probe::new();
        assert_eq!(board_message(&mut world, MAIN, Message(0x51), 0), 0);
        assert_eq!(board_message(&mut world, MAIN, Message(0x2F), 0), 0);
        assert!(world.take_log().is_empty());
    }

    #[test]
    fn the_boards_descriptor_holds_its_three_hooks() {
        let info = board_kind::<Probe>();
        assert!(fn_addr_eq(
            info.update.unwrap(),
            board_update::<Probe> as ActorHook<Probe>
        ));
        assert!(fn_addr_eq(
            info.first_update.unwrap(),
            board_first_update::<Probe> as ActorHook<Probe>
        ));
        assert!(fn_addr_eq(
            info.on_message.unwrap(),
            board_message::<Probe> as MessageHook<Probe>
        ));
        assert!(info.draw.is_none());
    }
}
