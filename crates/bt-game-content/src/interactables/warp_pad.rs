//! The warp pads of every world (TU `ch/warppad.c`, overlay `chwarppad`, 21 functions). A pad
//! is lit when the player first steps on it (its flag); on a lit pad the talk button opens a
//! menu of the world's other lit pads, and the pad that is chosen warps the player, who arrives
//! on the pad of the target (the flag 0x9FE tells the arriving pad). The first pad of the game
//! holds the player for the explanation (the flag 0x3EE).
//!
//! | Original | Rust |
//! |---|---|
//! | `chwarppad_entrypoint_0` | [`pad_info`] |
//! | `func_8080000C_chwarppad` | [`draw`] |
//! | `func_80800064_chwarppad` | [`pad_available`] |
//! | `func_808000B4_chwarppad` | [`available_count`] |
//! | `func_80800124_chwarppad` | [`set_menu_title`] |
//! | `func_808001F4_chwarppad` | [`fill_options`] |
//! | `func_808002F4_chwarppad` | [`pad_of_item`] |
//! | `func_80800380_chwarppad` | [`is_active`] |
//! | `func_808003B8_chwarppad` | [`activate`] |
//! | `func_80800418_chwarppad` | [`set_state`] |
//! | `func_808006C0_chwarppad` | [`no_pad_text`] |
//! | `func_80800748_chwarppad` | [`update`] |
//! | `func_80800A1C_chwarppad` | [`on_message`] |
//! | `func_80800AB8_chwarppad` | [`on_dialog_ended`] |
//! | `func_80800ADC_chwarppad` | [`unselectable_text`] |
//! | `func_80800B34_chwarppad` | [`on_option`] |
//! | `func_80800C00_chwarppad` | [`first_update`] |
//! | `func_80800E10_chwarppad` | `bt_game_core::world::transit::hidden_map` |
//! | `func_80800EF8_chwarppad` | [`on_removal`] |
//! | `func_80800F34_chwarppad` | [`camera_on`] |
//! | `func_80801018_chwarppad` | [`camera_off`] |
//!
//! # Equivalence decisions
//!
//! - **\[D\] The tables as rows.** The original reads the pad's own row and the rows of the
//!   other pads of its world through the pointer of the pairs table, minus 0x220 (and 0x224):
//!   the port indexes the rows of [`WarpPadData`] by the first row of the world and the pad's
//!   number (its variant less 0x32). The flag of a pad is `0x379 + 5 * world + variant` (the
//!   same flag as the availability's `0x3AB + 5 * world + pad`).
//! - **\[D\] The hidden map.** The rows hold the map as the original's coded word; the warp
//!   decodes it with `hidden_map` (shared with Chuffy's stations and the silos) and narrows the
//!   sum to the halfword of the warp request.
//! - **\[D\] The participant's box.** The original hands the camera a pointer to three floats;
//!   [`WarpPadData::participant_box`] holds them.
//! - **\[O\] Glitch candidates.** A chosen item that matches no pad (the menu's item beyond the
//!   lit pads) reads the row before the world's first: the port panics, "warp pad: no row".
//!   A level that no header row names makes the first update read past the table's end row: the
//!   port panics on the missing row.
//! - **The standard slots.** The descriptor's other slots hold the framework's functions
//!   (`func_80102EC0`, `func_80108ED0`, `func_80107C2C`); the kind sets only its own hooks, as the
//!   other kinds of the content do.

pub mod shared;

use self::shared::{
    BOX_EXTENT, BOX_SCALE, BOX_SPACING, BOX_X, BOX_Y, IDLE_CLASSES, MENU_BLOCK, MENU_CLASSES,
    MENU_LAYER, OPEN_DELAY, OptionCall, TITLE_PORTRAIT, WarpsServices,
};
use crate::interactables::kind_data;
use crate::kind::{ActorInfo, KindEntry, KindState, local, local_mut};
use crate::state::ContentWorld;
use bt_core::math::vec3::Vec3;
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::draw::set_target_classes;
use bt_game_core::actors::framework::kind::ActorId;
use bt_game_core::actors::framework::kit::talk::TalkClasses;
use bt_game_core::actors::framework::markers::MarkerId;
use bt_game_core::actors::framework::messages::Message;
use bt_game_core::actors::framework::player_sense::yaw_to_player;
use bt_game_core::actors::framework::world::ActorWorld;
use bt_game_core::actors::player::{ControlLock, PlayerSlot, TransformationId, TransformationMask};
use bt_game_core::subsystems::camera::pod::{PodCameraKind, PodFlags, PodOwner};
use bt_game_core::subsystems::dialog::Portrait;
use bt_game_core::subsystems::effects::appear_fx::{AppearFlags, AppearKind};
use bt_game_core::subsystems::progress::GameFlag;
use bt_game_core::subsystems::ui::option_menu::{
    OptionEvent, OptionHandler, OptionMenuAt, OptionMode,
};
use bt_game_core::world::manager::{LevelId, MapId};
use bt_game_core::world::scene::DrawLayerMask;
use bt_game_core::world::transit::hidden_map;
use bt_input::controller::Button;
use bt_render::gfx::display_list::DisplayList;

/// The overlay `chwarppad`'s place in the overlay table.
const OVERLAY: u16 = 199;
/// Where the descriptor lies: `D_808012FC_chwarppad`.
const DESCRIPTOR: u32 = 0x8080_12FC;
/// The actor id the kind is registered under.
const WARP_PAD: ActorId = ActorId(0x1E5);

/// The pad's flag: set when the pad is lit, `ACTIVE_BASE + 5 * world + variant`.
const ACTIVE_BASE: u32 = 0x379;
/// The flag of a pad as the other pads of the world see it, `AVAILABLE_BASE + 5 * world + pad`.
const AVAILABLE_BASE: u32 = 0x3AB;
/// The first warp of the game has been explained.
const FIRST_WARP_EXPLAINED: GameFlag = GameFlag(0x3EE);
/// A warp through a pad is under way: the pad of the target puts the player on it.
const WARPING: GameFlag = GameFlag(0x9FE);
/// The variant of the first pad (the variant is the pad's number plus this).
const FIRST_VARIANT: u32 = 0x32;

/// The pad's states: waiting, lit just now, the menu open, warping.
const IDLE: u32 = 1;
const LIGHTING: u32 = 2;
const MENU: u32 = 3;
const WARP: u32 = 4;

/// The rows of the pads' table: the marker of a world's first row, and of the table's end.
const HEADER_ROW: i32 = -1;
const END_ROW: i32 = -2;

/// The menu's strings are the world's number plus this.
const MENU_STRINGS: i16 = 0x185A;
/// The most boxes the menu shows.
const MOST_BOXES: i16 = 4;
/// The camera's shots of a talk at a pad and of the explanation, and their variant.
const SHOT_TALK: i32 = 5;
const SHOT_EXPLAIN: i32 = 4;
const SHOT_VARIANT: i32 = 1;
/// The owner the dialog camera's pod takes the camera with.
const POD_OWNER: PodOwner = PodOwner(0x1A);
/// The participant the camera frames.
const PARTICIPANT: i32 = 0;
/// What the player's pad range and the talk button's range are.
const STAND_RADIUS: i32 = 0xFA;
const STAND_TOP: i32 = 0xC8;
const STAND_BOTTOM: i32 = -0x32;
const TALK_RANGE: i32 = 0x64;
/// The classes of the talk (the talk button's and the player's).
const TALK_CLASSES: u32 = 4;
/// The player's pad that decides the talk, and its button.
const TALK_PAD: usize = 0;
/// The dialogs: the first pad's, with and without a pad to go to, and the pad's without a pad.
const FIRST_WARP_TEXT_NONE: u32 = 0xCED;
const FIRST_WARP_TEXT_SOME: u32 = 0xCEE;
const NO_PAD_TEXT: u32 = 0xCEF;
const BLOCKED_TEXT: u32 = 0xCF0;
/// The options of the dialogs.
const TALK_OPTIONS: u32 = 0xF;
const FIRST_WARP_OPTIONS: u32 = 0xA;
/// The alpha of a lit and of an unlit pad.
const ALPHA_LIT: i32 = 0xFF;
const ALPHA_UNLIT: i32 = 0x87;
/// The sparkles the lighting makes: the effect's flags, its kind and its size.
const APPEAR_FLAGS: AppearFlags = AppearFlags(AppearFlags::SOUND);
const APPEAR_KIND: AppearKind = AppearKind(3);
const APPEAR_SIZE: f32 = 0.8;
/// How far above its pad the arriving player is put, in the pad's scales.
const ARRIVAL_RISE: f32 = 15.0;
/// Forms that never see the explanation's camera: the large T. rex and the golden goliath.
const NO_EXPLANATION_CAMERA: TransformationMask = TransformationMask(0x4_2000);

/// A row of the pads' table: for a pad the coded map it warps to, the entrance of that map, the
/// portrait the menu shows and the forms that cannot use it; a world's header row holds
/// `HEADER_ROW` as its code and the level in its entrance, the table's last row `END_ROW`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WarpPadRow {
    /// The coded map (`hidden_map`), -1 for a header, -2 for the end.
    pub map_code: i32,
    /// The entrance of the target (for a header: the level).
    pub exit: u8,
    /// The portrait the menu shows for the pad.
    pub portrait: u8,
    /// The forms that may not use the pad (in the mask of the player's forms).
    pub mask: TransformationMask,
}

/// The text of the dialog a form gets at a level without a pad to go to
/// (`D_808010A0_chwarppad`); the row with level 0 ends the table.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct NoPadText {
    /// The text.
    pub text: i16,
    /// The level (0 for the end row).
    pub level: u8,
    /// The form (the transformation's number).
    pub transformation: u8,
}

/// The pads' ROM content: the table of rows (`D_808010B0_chwarppad`), the texts of a pad without
/// a pad to go to (`D_808010A0_chwarppad`), the pairs of a form and the text it gets when the
/// pad it chose is closed to it (`D_80801080_chwarppad`, up to the pair that starts with 0), the
/// box of the camera's participant (`D_8080134C_chwarppad`) and the colour of an option that is
/// closed (`D_80801344_chwarppad`). Left unloaded (default) until the world loads it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct WarpPadData {
    /// The rows, headers and the end row included.
    pub rows: Vec<WarpPadRow>,
    /// The texts, the end row included.
    pub no_pad_texts: Vec<NoPadText>,
    /// The form and the text for the choice of a pad closed to it.
    pub unselectable_texts: Vec<(TransformationId, u8)>,
    /// The participant's box on the screen.
    pub participant_box: [f32; 3],
    /// The colour of a closed option.
    pub colour: [i16; 3],
}

/// The pad's local block: the number of the world's other pads (word 1), the section the pad
/// stands in (2; -1 for none), the row of the world's header (4), the world's number (5) and the
/// pad the menu chose (6).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct WarpPad {
    /// How many pads the world has.
    pub pad_count: i32,
    /// The map section the pad stands in.
    pub section: i32,
    /// The index of the world's header row.
    pub first_row: i32,
    /// The world's number (the count of headers before the level's).
    pub world: i32,
    /// The pad the menu chose.
    pub chosen: i32,
}

impl KindState for WarpPad {}

/// What the warp pads ask of the world besides the actors and what both kinds share: one method
/// per original callee that leaves the content. Each takes the signature of the port item it
/// stands for; its doc names the original, the port item and the item's bound on main.
pub trait WarpPadServices: WarpsServices {
    /// `func_80101870`: the standard draw of an actor (`set_standard_draw`; bound
    /// `DrawWorld`).
    fn standard_draw(&mut self, actor: ActorIndex, list: &mut DisplayList);
    /// `func_800DA524`: clears a game flag (`Progress::clear`; state of the session).
    fn clear_flag(&mut self, flag: GameFlag);
    /// `func_8008FD48`: the main player's form (`main_player_transformation`; bound
    /// `PlayersState`).
    fn main_transformation(&mut self) -> TransformationId;
    /// `func_80090178`: whether the main player's form is in a mask
    /// (`main_player_has_transformation_in`; bound `PlayersState`).
    fn main_has_transformation_in(&mut self, forms: TransformationMask) -> bool;
    /// `func_800F64A4`: whether the player's form is in a mask (`has_transformation_in`; bound
    /// `PlayersState`).
    fn has_transformation_in(&mut self, player: PlayerSlot, forms: TransformationMask) -> bool;
    /// `_subaddiedialog_entrypoint_4`: the talk button's word when the player is in range of the
    /// point (`kit::talk::talk_button`; bound `ActorWorld + PlayerWorld + PartyWorld +
    /// EngineWorld`).
    fn talk_button(&mut self, point: Option<&Vec3>, range: i32, classes: TalkClasses) -> i32;
    /// `func_80016B30`: the frames a button of a pad has been held (`Controller::hold_frames`;
    /// the controller is the host's).
    fn hold_frames(&mut self, pad: usize, button: Button) -> i32;
    /// `func_800F8004`: whether the player's input is frozen (`input_frozen`; bound
    /// `PlayersState`).
    fn input_frozen(&mut self, player: PlayerSlot) -> bool;
    /// `func_800F4BB8`: whether the player can talk now, for a talk with the button
    /// (`can_talk_on_button`; bound `PlayersState + PlayerWorld + PlayerStatesWorld +
    /// SessionWorld`).
    fn can_talk_on_button(
        &mut self,
        player: PlayerSlot,
        forms: TransformationMask,
        classes: u32,
    ) -> bool;
    /// `_chappearfx_entrypoint_1`: starts an appear effect at a target (`appear_fx::appear_effect`;
    /// bound `AppearBounds`).
    fn appear_effect(
        &mut self,
        target: ActorIndex,
        flags: AppearFlags,
        kind: AppearKind,
        size_scale: f32,
    );
    /// `func_800C78CC`: suspends (a number that is not 0) or resumes the zone's music
    /// (`ZoneMusic::suspend_or_resume_zone_music`; the music's environment is the host's).
    fn suspend_or_resume_zone_music(&mut self, suspend: u32);
    /// `_subaddiesect_entrypoint_1`: the map section that holds the actor (`kit::section::section_of`;
    /// bound `ActorWorld + SpatialWorld`).
    fn section_of(&mut self, actor: ActorIndex) -> i32;
    /// `_subaddiesect_entrypoint_2`: casts to the floor of a section
    /// (`kit::section::probe_section_floor`; bound `ActorWorld + SpatialWorld`).
    fn probe_section_floor(&mut self, actor: ActorIndex, section: i32, snap_to_floor: bool)
    -> bool;
    /// `func_800EA090`: the entrance the world was entered by (`GameCore::map_entrance`; bound
    /// `ManagerWorld`).
    fn map_entrance(&mut self) -> i16;
    /// `D_8012762C`: the level the world is in (state of the world manager).
    fn current_level(&mut self) -> LevelId;
    /// `func_800F608C`: forces a player's state (`force_state`; bound `SendBounds`).
    fn force_state(&mut self, player: PlayerSlot, way: i32);
    /// `func_800F8294`: places a player at a point (`PlayerWorld::place`; bound `PlayerWorld`).
    fn place_player(&mut self, player: PlayerSlot, position: &Vec3);
    /// `func_800F497C`: lets the player's drone walk start again (`Drone::reset_walk`; bound
    /// `PartyWorld`).
    fn reset_drone_walk(&mut self, player: PlayerSlot);
    /// `_capod_entrypoint_2`: the pod takes the camera for a marker (`pod::main_enter_pod`; bound
    /// `PodWorld`).
    fn enter_pod(&mut self, marker: Option<MarkerId>, owner: PodOwner, flags: PodFlags) -> bool;
    /// `_capod_entrypoint_8`: sets the pod's camera kind (`pod::main_set_pod_camera_kind`; bound
    /// `PodWorld`).
    fn set_pod_camera_kind(&mut self, kind: PodCameraKind);
    /// `_capod_entrypoint_9`: a participant's screen box (`pod::main_set_dialog_participant_box`;
    /// bound `PodWorld`). The port item takes four floats where the original passes the three
    /// of its table.
    fn set_dialog_participant_box(&mut self, participant: i32, bounds: &[f32; 3]);
    /// `_capod_entrypoint_10`: a participant's position
    /// (`pod::main_set_dialog_participant_position`; bound `PodWorld`).
    fn set_dialog_participant_position(&mut self, participant: i32, position: &Vec3);
    /// `_capod_entrypoint_11`: a participant's rotation
    /// (`pod::main_set_dialog_participant_rotation`; bound `PodWorld`).
    fn set_dialog_participant_rotation(&mut self, participant: i32, rotation: &Vec3);
    /// `_gcdialogcamera_entrypoint_8`: puts the dialog camera at the player
    /// (`dialog::camera::place_at_player`; bound `DialogCameraBounds`).
    fn place_dialog_camera_at_player(&mut self);
    /// `_capod_entrypoint_7`: a new shot of the dialog camera (`pod::main_set_dialog_shot`; bound
    /// `PodWorld`).
    fn set_dialog_shot(&mut self, shot: i32, variant: i32);
    /// `_capod_entrypoint_3`: lets the pod go (`pod::main_leave_pod`; bound `PodWorld`).
    fn leave_pod(&mut self, keep_view: bool) -> i32;
    /// `_gcnewoption_entrypoint_34`: replaces the title's text (`option_menu::set_title`; bound
    /// `OptionMenuBounds`).
    fn set_menu_title(&mut self, at: OptionMenuAt, text: i16);
    /// `_gcnewoption_entrypoint_23`: closes an option (`OptionMenu::set_unselectable`).
    fn set_menu_option_unselectable(&mut self, at: OptionMenuAt, index: usize);
    /// `_gcnewoption_entrypoint_13`: an option's colour (`OptionMenu::set_option_colour`).
    fn set_menu_option_colour(&mut self, at: OptionMenuAt, index: usize, colour: [i16; 3]);
    /// `_gcnewoption_entrypoint_19`: whether an option is closed (`OptionMenu::is_unselectable`).
    fn is_menu_option_unselectable(&mut self, at: OptionMenuAt, index: usize) -> bool;
}

/// What the pads' functions need of the world.
pub trait WarpPadBounds: ActorWorld + ContentWorld + WarpPadServices {}

impl<W> WarpPadBounds for W where W: ActorWorld + ContentWorld + WarpPadServices {}

/// The descriptor of the pad (`chwarppad_entrypoint_0`).
#[doc(alias = "chwarppad_entrypoint_0")]
pub fn pad_info<W: WarpPadBounds>() -> ActorInfo<W> {
    ActorInfo {
        update: Some(update::<W>),
        draw: Some(draw::<W>),
        on_remove: Some(on_removal::<W>),
        first_update: Some(first_update::<W>),
        on_message: Some(on_message::<W>),
        ..ActorInfo::default()
    }
}

/// The kinds of the module with the actor id each is registered under.
pub fn warp_pad_kinds<W: WarpPadBounds>() -> Vec<(ActorId, KindEntry<W>)> {
    vec![(
        WARP_PAD,
        KindEntry {
            data: kind_data(OVERLAY, DESCRIPTOR),
            info: pad_info::<W>,
        },
    )]
}

/// The pad's number in its world (its variant less 0x32).
fn pad_number<W: ActorWorld>(world: &W, actor: ActorIndex) -> i32 {
    world.actors().get(actor).behaviour.placement_value() as i32 - FIRST_VARIANT as i32
}

/// The flag of a pad of the world: `base + 5 * world + number`.
fn flag_of(world_number: i32, number: u32, base: u32) -> GameFlag {
    GameFlag((base + 5 * world_number.cast_unsigned() + number) as u16)
}

/// The row of a pad of the actor's world (`first_row + pad`).
///
/// # Panics
///
/// If the table has no such row.
fn row_of<W: WarpPadBounds>(world: &W, actor: ActorIndex, pad: i32) -> WarpPadRow {
    let first = local::<W, WarpPad>(world, actor).first_row;
    let index = usize::try_from(first + pad).expect("warp pad: no row");
    *world
        .content()
        .interactables
        .warp_pad
        .rows
        .get(index)
        .expect("warp pad: no row")
}

/// The pad's draw: in the menu layer the menu, otherwise the standard draw.
#[doc(alias = "func_8080000C_chwarppad")]
pub fn draw<W: WarpPadBounds>(world: &mut W, actor: ActorIndex, list: &mut DisplayList) {
    if world.current_draw_layer() == MENU_LAYER {
        if let Some(menu) = world.option_menu_at(actor, MENU_BLOCK) {
            world.draw_option_menu(menu, list);
        }
    } else {
        world.standard_draw(actor, list);
    }
}

/// Whether a pad of the world, other than this one, is lit.
#[doc(alias = "func_80800064_chwarppad")]
pub fn pad_available<W: WarpPadBounds>(world: &mut W, actor: ActorIndex, pad: i32) -> bool {
    if pad_number(world, actor) == pad {
        return false;
    }
    let number = local::<W, WarpPad>(world, actor).world;
    world.flag_is_set(flag_of(number, pad.cast_unsigned(), AVAILABLE_BASE))
}

/// How many of the world's other pads are lit.
#[doc(alias = "func_808000B4_chwarppad")]
pub fn available_count<W: WarpPadBounds>(world: &mut W, actor: ActorIndex) -> i32 {
    let pads = local::<W, WarpPad>(world, actor).pad_count;
    let mut count = 0;
    for pad in 1..=pads {
        if pad_available(world, actor, pad) {
            count += 1;
        }
    }
    count
}

/// The menu's title portrait, and for each lit pad the portrait of its option.
#[doc(alias = "func_80800124_chwarppad")]
pub fn set_menu_title<W: WarpPadBounds>(world: &mut W, actor: ActorIndex, menu: OptionMenuAt) {
    world.set_menu_title_portrait(menu, TITLE_PORTRAIT);
    let pads = local::<W, WarpPad>(world, actor).pad_count;
    let mut item = 0;
    for pad in 1..=pads {
        if pad_available(world, actor, pad) {
            let portrait = row_of(world, actor, pad).portrait;
            world.set_menu_option_portrait(menu, item, Portrait(i16::from(portrait)));
            item += 1;
        }
    }
}

/// The menu's options: for each lit pad its text (the pad's number plus 9); a pad the main
/// player's form cannot use is closed and shown in the colour of the closed.
#[doc(alias = "func_808001F4_chwarppad")]
pub fn fill_options<W: WarpPadBounds>(world: &mut W, actor: ActorIndex, menu: OptionMenuAt) {
    let pads = local::<W, WarpPad>(world, actor).pad_count;
    let mut item = 0;
    for pad in 1..=pads {
        if pad_available(world, actor, pad) {
            world.set_menu_option_text(menu, item, pad as i16 + 9);
            let mask = row_of(world, actor, pad).mask;
            if world.main_has_transformation_in(mask) {
                world.set_menu_option_unselectable(menu, item);
                let colour = world.content().interactables.warp_pad.colour;
                world.set_menu_option_colour(menu, item, colour);
            }
            item += 1;
        }
    }
}

/// The pad a menu item stands for (the items are the lit pads in order); `None` beyond them.
#[doc(alias = "func_808002F4_chwarppad")]
pub fn pad_of_item<W: WarpPadBounds>(world: &mut W, actor: ActorIndex, item: i32) -> Option<i32> {
    let pads = local::<W, WarpPad>(world, actor).pad_count;
    let mut counted = 0;
    for pad in 1..=pads {
        if pad_available(world, actor, pad) {
            if counted == item {
                return Some(pad);
            }
            counted += 1;
        }
    }
    None
}

/// Whether this pad is lit.
#[doc(alias = "func_80800380_chwarppad")]
pub fn is_active<W: WarpPadBounds>(world: &mut W, actor: ActorIndex) -> bool {
    let number = local::<W, WarpPad>(world, actor).world;
    let variant = world.actors().get(actor).behaviour.placement_value();
    world.flag_is_set(flag_of(number, variant, ACTIVE_BASE))
}

/// Lights the pad: its flag, the fade in and the sparkles.
#[doc(alias = "func_808003B8_chwarppad")]
pub fn activate<W: WarpPadBounds>(world: &mut W, actor: ActorIndex) {
    let number = local::<W, WarpPad>(world, actor).world;
    let variant = world.actors().get(actor).behaviour.placement_value();
    world.set_flag(flag_of(number, variant, ACTIVE_BASE));
    world.actors_mut().get_mut(actor).resume_fade_in();
    world.appear_effect(actor, APPEAR_FLAGS, APPEAR_KIND, APPEAR_SIZE);
}

/// Changes the pad's state: the old state's exit, then the new state's entry. Leaving the
/// lighting frees the player (once the first warp has been explained) and remembers the
/// explanation; leaving the menu destroys it. Entering the lighting holds the player for the
/// explanation or lights the pad; entering the menu makes it; entering the warp goes.
#[doc(alias = "func_80800418_chwarppad")]
pub fn set_state<W: WarpPadBounds>(world: &mut W, actor: ActorIndex, new_state: u32) {
    let old_state = world.actors().get(actor).territory.kind_state();
    if new_state == old_state {
        return;
    }
    match old_state {
        LIGHTING => {
            if !world.flag_is_set(FIRST_WARP_EXPLAINED) {
                world.set_main_player_control_lock(ControlLock::NONE);
            }
            if available_count(world, actor) > 0 {
                world.set_flag(FIRST_WARP_EXPLAINED);
            }
        }
        MENU => {
            world.destroy_option_menu(actor, MENU_BLOCK);
            world.set_main_player_control_lock(ControlLock::NONE);
            set_target_classes(world.framework_mut(), actor, DrawLayerMask(IDLE_CLASSES));
        }
        _ => {}
    }
    world
        .actors_mut()
        .get_mut(actor)
        .territory
        .set_kind_state(new_state);
    match new_state {
        LIGHTING => {
            if world.flag_is_set(FIRST_WARP_EXPLAINED) {
                activate(world, actor);
            } else {
                world.set_main_player_control_lock(ControlLock::LOCKED);
            }
        }
        MENU => open_menu(world, actor),
        WARP => {
            world.set_flag(WARPING);
            let chosen = local::<W, WarpPad>(world, actor).chosen;
            let row = row_of(world, actor, chosen);
            let map = hidden_map(world, row.map_code.cast_unsigned());
            world.warp_to(MapId(map as u16), i32::from(row.exit));
        }
        _ => {}
    }
}

/// The pad's menu on entry: made, filled with the lit pads and started, with the player at
/// the listening lock and the camera on the talk.
fn open_menu<W: WarpPadBounds>(world: &mut W, actor: ActorIndex) {
    let count = available_count(world, actor);
    let number = local::<W, WarpPad>(world, actor).world;
    world.create_option_menu(
        actor,
        MENU_BLOCK,
        OptionHandler::MessageOwner,
        None,
        number as i16 + MENU_STRINGS,
    );
    let menu = world
        .option_menu_at(actor, MENU_BLOCK)
        .expect("warp pad: no menu in block 0");
    world.suspend_or_resume_zone_music(1);
    world.set_menu_visible_count(menu, if count >= 5 { MOST_BOXES } else { count as i16 });
    world.set_menu_option_count(menu, count as i16);
    world.set_menu_mode(menu, OptionMode::Pick);
    set_menu_title(world, actor, menu);
    world.set_menu_title_cycle(menu, 0, 0, 0, 0.0);
    world.set_menu_box_layout(menu, BOX_X, BOX_Y, BOX_SPACING, BOX_SCALE, BOX_EXTENT);
    world.set_menu_open_delay(menu, OPEN_DELAY);
    world.start_menu(menu);
    world.set_main_player_control_lock(ControlLock::LISTENING);
    camera_on(world, actor, SHOT_TALK, SHOT_VARIANT);
    set_target_classes(world.framework_mut(), actor, DrawLayerMask(MENU_CLASSES));
}

/// The text a form gets at a level without a pad to go to: the first row of the level and the
/// form, else the end row's.
///
/// # Panics
///
/// If the table has no end row.
#[doc(alias = "func_808006C0_chwarppad")]
pub fn no_pad_text<W: WarpPadBounds>(world: &mut W) -> i16 {
    let level = world.current_level();
    let form = world.main_transformation();
    world
        .content()
        .interactables
        .warp_pad
        .no_pad_texts
        .iter()
        .find(|row| row.level == 0 || (row.level == level.0 && row.transformation == form.0))
        .expect("warp pad: no end row in the texts")
        .text
}

/// A frame of the pad. Waiting: near the pad it lights an unlit pad; on a lit pad the talk
/// button opens the menu, and the B button talks (the first pad's explanation or the reason the
/// form cannot warp). Lighting: the explanation of the first pad, then the fade to full alpha
/// ends it. Menu: a frame of the menu. The request to talk is cleared.
#[doc(alias = "func_80800748_chwarppad")]
pub fn update<W: WarpPadBounds>(world: &mut W, actor: ActorIndex) {
    world.clear_flag(WARPING);
    match world.actors().get(actor).territory.kind_state() {
        IDLE => update_idle(world, actor),
        LIGHTING => {
            if !world.flag_is_set(FIRST_WARP_EXPLAINED)
                && !world.actors().get(actor).behaviour.talk_latched()
            {
                let text = if available_count(world, actor) == 0 {
                    FIRST_WARP_TEXT_NONE
                } else {
                    FIRST_WARP_TEXT_SOME
                };
                let this = world.actors().get(actor);
                let (marker, position) = (this.marker, this.position);
                if world.start_dialog(marker, text, FIRST_WARP_OPTIONS, Some(&position), 0) != 0 {
                    world
                        .actors_mut()
                        .get_mut(actor)
                        .behaviour
                        .set_talk_latched(true);
                    activate(world, actor);
                    let player = world.main_player();
                    if !world.has_transformation_in(player, NO_EXPLANATION_CAMERA) {
                        camera_on(world, actor, SHOT_EXPLAIN, SHOT_VARIANT);
                    }
                }
            }
            if world.actors().get(actor).alpha() == 0xFF {
                set_state(world, actor, IDLE);
            }
        }
        MENU => {
            let menu = world
                .option_menu_at(actor, MENU_BLOCK)
                .expect("warp pad: no menu in block 0");
            world.update_option_menu(menu);
        }
        _ => {}
    }
    world
        .actors_mut()
        .get_mut(actor)
        .lifecycle
        .set_kind_latch_2(false);
}

/// The update of the waiting pad.
fn update_idle<W: WarpPadBounds>(world: &mut W, actor: ActorIndex) {
    let position = world.actors().get(actor).position;
    if !world
        .framework()
        .player_sense
        .noticeable_player_within_cylinder(&position, STAND_RADIUS, STAND_TOP, STAND_BOTTOM)
    {
        return;
    }
    let count = available_count(world, actor);
    let player = world.main_player();
    let number = pad_number(world, actor);
    if !is_active(world, actor) {
        set_state(world, actor, LIGHTING);
    } else if count > 0
        && !{
            let mask = row_of(world, actor, number).mask;
            world.has_transformation_in(player, mask)
        }
        && world.talk_button(Some(&position), TALK_RANGE, TalkClasses(TALK_CLASSES)) != 0
    {
        set_state(world, actor, MENU);
    } else if world.hold_frames(TALK_PAD, Button::B) == 1
        && !world.input_frozen(player)
        && world.can_talk_on_button(player, TransformationMask(u32::MAX), TALK_CLASSES)
    {
        let text = if count > 0 {
            let mask = row_of(world, actor, number).mask;
            if world.has_transformation_in(player, mask) {
                no_pad_text(world) as u32
            } else {
                BLOCKED_TEXT
            }
        } else {
            NO_PAD_TEXT
        };
        camera_on(world, actor, SHOT_TALK, SHOT_VARIANT);
        let marker = world.actors().get(actor).marker;
        world.start_dialog(marker, text, TALK_OPTIONS, None, 0);
    }
}

/// The pad's messages: the player stands on it to talk (the request to talk), its dialog ended
/// (the camera goes), an event of its menu.
#[doc(alias = "func_80800A1C_chwarppad")]
pub fn on_message<W: WarpPadBounds>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    argument: i32,
) -> i32 {
    match message {
        Message::STOOD_ON_TALK => world
            .actors_mut()
            .get_mut(actor)
            .lifecycle
            .set_kind_latch_2(true),
        Message::ACTIVATED => {}
        Message::DIALOG_ENDED => on_dialog_ended(world, actor),
        Message::OPTION_EVENT => {
            let menu = world.reply_menu();
            on_option(world, actor, menu, OptionCall::of(argument));
        }
        _ => return 0,
    }
    1
}

/// The end of a dialog: the camera goes.
#[doc(alias = "func_80800AB8_chwarppad")]
pub fn on_dialog_ended<W: WarpPadBounds>(world: &mut W, actor: ActorIndex) {
    camera_off(world, actor);
}

/// The text of the closed choice for the main player's form; 0 for a form with none.
#[doc(alias = "func_80800ADC_chwarppad")]
pub fn unselectable_text<W: WarpPadBounds>(world: &mut W) -> u8 {
    let form = world.main_transformation();
    world
        .content()
        .interactables
        .warp_pad
        .unselectable_texts
        .iter()
        .find(|(pair_form, _)| *pair_form == form)
        .map_or(0, |&(_, text)| text)
}

/// An event of the menu. Chosen: a closed pad shows its reason in the title, an open one is the
/// target and the pad warps. Opened: the options. Cancelled: the music resumes, the pad idles and
/// the camera goes.
#[doc(alias = "func_80800B34_chwarppad")]
pub fn on_option<W: WarpPadBounds>(
    world: &mut W,
    actor: ActorIndex,
    menu: OptionMenuAt,
    call: OptionCall,
) {
    match call.event {
        Some(OptionEvent::Chosen) => {
            let item = i32::from(call.item);
            let pad = pad_of_item(world, actor, item).unwrap_or(-1);
            // The original passes the item as a signed word: a negative one stays negative.
            if world.is_menu_option_unselectable(menu, item as usize) {
                let text = unselectable_text(world);
                if text != 0 {
                    world.set_menu_title(menu, i16::from(text));
                }
            } else {
                local_mut::<W, WarpPad>(world, actor).chosen = pad;
                set_state(world, actor, WARP);
            }
        }
        Some(OptionEvent::Opened) => fill_options(world, actor, menu),
        Some(OptionEvent::Cancelled) => {
            world.suspend_or_resume_zone_music(0);
            set_state(world, actor, IDLE);
            camera_off(world, actor);
        }
        _ => {}
    }
}

/// The first update: finds the world's rows and counts its pads, takes the section, settles the
/// state and the alpha by whether the pad is lit, and puts an arriving player on the pad.
#[doc(alias = "func_80800C00_chwarppad")]
pub fn first_update<W: WarpPadBounds>(world: &mut W, actor: ActorIndex) {
    let level = world.current_level();
    let player = world.main_player();
    let (first_row, world_number, pad_count) = {
        let rows = &world.content().interactables.warp_pad.rows;
        let mut index = 0;
        let mut worlds = 0;
        while rows[index].map_code != END_ROW {
            if rows[index].map_code == HEADER_ROW {
                if level.0 == rows[index].exit {
                    break;
                }
                worlds += 1;
            }
            index += 1;
        }
        let first = index;
        index += 1;
        while rows[index].map_code != END_ROW {
            if rows[index].map_code == HEADER_ROW {
                break;
            }
            index += 1;
        }
        (first as i32, worlds, (index - first - 1) as i32)
    };
    let section = world.section_of(actor);
    let state = local_mut::<W, WarpPad>(world, actor);
    state.world += world_number;
    state.section = section;
    state.first_row = first_row;
    state.pad_count = pad_count;
    set_state(world, actor, IDLE);
    let alpha = if is_active(world, actor) {
        ALPHA_LIT
    } else {
        ALPHA_UNLIT
    };
    world.actors_mut().get_mut(actor).set_alpha_clamped(alpha);
    if section != -1 {
        world.probe_section_floor(actor, section, true);
    }
    set_target_classes(world.framework_mut(), actor, DrawLayerMask(IDLE_CLASSES));
    if world.flag_is_set(WARPING) {
        let number = pad_number(world, actor);
        let exit = row_of(world, actor, number).exit;
        if world.map_entrance() == i16::from(exit) {
            let this = world.actors().get(actor);
            let mut position = this.position;
            position.y += ARRIVAL_RISE * this.scale;
            world.force_state(player, 1);
            world.place_player(player, &position);
            world.reset_drone_walk(player);
            world.suspend_or_resume_zone_music(0);
            world.clear_flag(WARPING);
        }
    }
}

/// The removal: the menu is destroyed if the pad has one, and the camera goes.
#[doc(alias = "func_80800EF8_chwarppad")]
pub fn on_removal<W: WarpPadBounds>(world: &mut W, actor: ActorIndex) {
    if world.option_menu_at(actor, MENU_BLOCK).is_some() {
        world.destroy_option_menu(actor, MENU_BLOCK);
    }
    camera_off(world, actor);
}

/// Puts the dialog camera on the pad (once; a later call only changes the shot): it looks at the
/// pad from the side the player stands on, or from the pad's own rotation for the talk shots.
#[doc(alias = "func_80800F34_chwarppad")]
pub fn camera_on<W: WarpPadBounds>(world: &mut W, actor: ActorIndex, shot: i32, variant: i32) {
    if !world.actors().get(actor).lifecycle.kind_latch() {
        let facing = Vec3 {
            x: 0.0,
            y: yaw_to_player(world.framework(), actor),
            z: 0.0,
        };
        let this = world.actors().get(actor);
        let (marker, position, rotation) = (this.marker, this.position, this.rotation);
        world.enter_pod(marker, POD_OWNER, PodFlags(0));
        world.set_pod_camera_kind(PodCameraKind::DIALOG);
        let participant_box = world.content().interactables.warp_pad.participant_box;
        world.set_dialog_participant_box(PARTICIPANT, &participant_box);
        world.set_dialog_participant_position(PARTICIPANT, &position);
        let facing = if shot == SHOT_EXPLAIN {
            facing
        } else {
            rotation
        };
        world.set_dialog_participant_rotation(PARTICIPANT, &facing);
        world.place_dialog_camera_at_player();
        world
            .actors_mut()
            .get_mut(actor)
            .lifecycle
            .set_kind_latch(true);
        world.reset_activity_radius(actor, true);
    }
    world.set_dialog_shot(shot, variant);
}

/// Lets the dialog camera go (if the pad holds it).
#[doc(alias = "func_80801018_chwarppad")]
pub fn camera_off<W: WarpPadBounds>(world: &mut W, actor: ActorIndex) {
    if world.actors().get(actor).lifecycle.kind_latch() {
        world.leave_pod(false);
        world
            .actors_mut()
            .get_mut(actor)
            .lifecycle
            .set_kind_latch(false);
        world.reset_activity_radius(actor, false);
    }
}
