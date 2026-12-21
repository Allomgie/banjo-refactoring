//! What the warp pads (`ch/warppad.c`) and the warp silos (`ch/silo.c`) have in common: the decode
//! of the option menu's message, and the services both ask of the world (the option menu's boxes,
//! the dialogs and the game flags).
//!
//! The file lives below the pads' module because the mapping gives no file to a group of kinds:
//! the silos' module imports it from here.

use bt_core::math::vec3::Vec3;
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::markers::MarkerId;
use bt_game_core::actors::player::{ControlLock, PlayerSlot};
use bt_game_core::subsystems::dialog::Portrait;
use bt_game_core::subsystems::progress::GameFlag;
use bt_game_core::subsystems::ui::option_menu::{
    OptionEvent, OptionHandler, OptionMenuAt, OptionMode,
};
use bt_game_core::world::manager::MapId;
use bt_game_core::world::transit::RomWords;
use bt_render::gfx::display_list::DisplayList;

/// The number of the option menu's data block (both kinds keep their menu in block 0).
pub(crate) const MENU_BLOCK: i16 = 0;
/// The portrait of the menu's title (Jamjars, who runs both networks).
pub(crate) const TITLE_PORTRAIT: Portrait = Portrait(0x6F);
/// The draw layer in which an actor draws its option menu (the menu layer).
pub(crate) const MENU_LAYER: i32 = 3;
/// The options' boxes: where the first lies, the spacing between two, the scale and the open
/// extent (the same for both kinds).
pub(crate) const BOX_X: i32 = 0x41;
pub(crate) const BOX_Y: i32 = 0x22;
pub(crate) const BOX_SPACING: i32 = 0x20;
pub(crate) const BOX_SCALE: f32 = 0.8;
pub(crate) const BOX_EXTENT: f32 = 1.0;
/// The seconds before the menu opens.
pub(crate) const OPEN_DELAY: f32 = 0.1;
/// The draw layers an actor with an open menu is a target of, and the layers it is a target of
/// otherwise.
pub(crate) const MENU_CLASSES: u8 = 0xA;
pub(crate) const IDLE_CLASSES: u8 = 2;

/// The argument of message 0x20 (an option menu's event): the option in the high half, the
/// event in the low half (the original takes the two halfwords of the argument's word in memory
/// order, the high one first).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OptionCall {
    /// The option the event is about.
    pub item: i16,
    /// The event; `None` for a number the menu does not send.
    pub event: Option<OptionEvent>,
}

impl OptionCall {
    /// Decodes the argument of the message.
    #[must_use]
    pub fn of(argument: i32) -> Self {
        Self {
            item: (argument >> 16) as i16,
            event: OptionEvent::from_number(i32::from(argument as i16)),
        }
    }
}

/// What the warp pads and the silos ask of the world besides the actors, one method per original
/// callee that leaves the content and both kinds call. Each takes the signature of the port item
/// it stands for; its doc names the original, the port item and the item's bound on main (the
/// reason it is a service).
pub trait WarpsServices: RomWords {
    /// `func_800DA298`: whether a game flag is set (`Progress::get`; state of the session, not
    /// the actors').
    fn flag_is_set(&mut self, flag: GameFlag) -> bool;
    /// `func_800DA544`: sets a game flag (`Progress::set`; state of the session).
    fn set_flag(&mut self, flag: GameFlag);
    /// `func_800F54E4`: the main player (`Roster::main`; bound `PartyWorld`).
    fn main_player(&mut self) -> PlayerSlot;
    /// `func_80090708`: locks the main player's control (`set_main_player_control_lock`; bound
    /// `PartyWorld + PlayerWorld`).
    fn set_main_player_control_lock(&mut self, lock: ControlLock);
    /// `_subaddiedialog_entrypoint_11`: starts a dialog spoken by a marker, with the camera
    /// looking at a point (none: no target); the last argument is the voice; whether it started
    /// (`kit::talk::start_dialog`; bound `TalkWorld`).
    fn start_dialog(
        &mut self,
        owner: Option<MarkerId>,
        dialog: u32,
        options: u32,
        camera_target: Option<&Vec3>,
        voice: i16,
    ) -> u32;
    /// `_gcnewoption_entrypoint_4`: makes the option menu in a block of an actor
    /// (`option_menu::create_option_menu`; bound `OptionMenuBounds`).
    fn create_option_menu(
        &mut self,
        owner: ActorIndex,
        block: i16,
        handler: OptionHandler,
        inner: Option<OptionHandler>,
        strings: i16,
    );
    /// `_gcnewoption_entrypoint_6`: destroys the menu in a block of an actor
    /// (`option_menu::destroy_option_menu`; bound `OptionMenuBounds`).
    fn destroy_option_menu(&mut self, owner: ActorIndex, block: i16);
    /// `func_80100094`: the place of the menu in a block of an actor, `None` for no block
    /// (`OptionMenuServices::locate_option_menu`; bound `OptionMenuBounds`).
    fn option_menu_at(&mut self, owner: ActorIndex, block: i16) -> Option<OptionMenuAt>;
    /// `func_80101080`: the menu the message 0x20 replies with (`MessageReplies::pointer`; the
    /// reply register holds a marker or a table, never a menu: the place comes from the menu's
    /// own record).
    fn reply_menu(&mut self) -> OptionMenuAt;
    /// `_gcnewoption_entrypoint_0`: a frame of an option menu (`option_menu::update_option_menu`;
    /// bound `OptionMenuBounds`).
    fn update_option_menu(&mut self, at: OptionMenuAt);
    /// `_gcnewoption_entrypoint_1`: draws an option menu (`option_menu::draw_option_menu`; bound
    /// `OptionMenuBounds + ZoomboxDrawWorld`).
    fn draw_option_menu(&mut self, at: OptionMenuAt, list: &mut DisplayList);
    /// `_gcnewoption_entrypoint_8`: the number of boxes the menu shows
    /// (`OptionMenu::set_visible_count`; a method of the menu's record, reached through the
    /// world's menus).
    fn set_menu_visible_count(&mut self, at: OptionMenuAt, count: i16);
    /// `_gcnewoption_entrypoint_9`: the number of options (`OptionMenu::set_option_count`).
    fn set_menu_option_count(&mut self, at: OptionMenuAt, count: i16);
    /// `_gcnewoption_entrypoint_10`: the menu's mode (`OptionMenu::set_mode`).
    fn set_menu_mode(&mut self, at: OptionMenuAt, mode: OptionMode);
    /// `_gcnewoption_entrypoint_32`: the title's portrait (`option_menu::set_title_portrait`;
    /// bound `OptionMenuBounds`).
    fn set_menu_title_portrait(&mut self, at: OptionMenuAt, portrait: Portrait);
    /// `_gcnewoption_entrypoint_14`: the title's text cycle: the text, the first and last of the
    /// cycle and the seconds each stays (`OptionMenu::set_title_cycle`).
    fn set_menu_title_cycle(
        &mut self,
        at: OptionMenuAt,
        text: i16,
        first: i16,
        last: i16,
        period: f32,
    );
    /// `_gcnewoption_entrypoint_40`: the boxes' place, spacing, scale and open extent
    /// (`OptionMenu::set_box_layout`).
    fn set_menu_box_layout(
        &mut self,
        at: OptionMenuAt,
        x: i32,
        y: i32,
        spacing: i32,
        scale: f32,
        open_extent: f32,
    );
    /// `_gcnewoption_entrypoint_42`: the delay before the menu opens
    /// (`OptionMenu::set_open_delay`).
    fn set_menu_open_delay(&mut self, at: OptionMenuAt, delay: f32);
    /// `_gcnewoption_entrypoint_11`: starts the menu (`OptionMenu::start`).
    fn start_menu(&mut self, at: OptionMenuAt);
    /// `_gcnewoption_entrypoint_12`: an option's text (`OptionMenu::set_option_text`).
    fn set_menu_option_text(&mut self, at: OptionMenuAt, index: usize, text: i16);
    /// `_gcnewoption_entrypoint_31`: an option's portrait (`OptionMenu::set_option_portrait`).
    fn set_menu_option_portrait(&mut self, at: OptionMenuAt, index: usize, portrait: Portrait);
    /// `func_800EB854`: the draw layer being drawn (`DrawLists::current_draw_layer`; bound
    /// `SceneWorld`).
    fn current_draw_layer(&mut self) -> i32;
    /// `_subaddieDll_entrypoint_4`: resets the actor's activity radius to its kind's (`false`) or
    /// to everywhere (`true`) (`kit::activity::reset_activity_radius`; a service by the plan's
    /// rule 19a).
    fn reset_activity_radius(&mut self, actor: ActorIndex, everywhere: bool);
    /// `_gcgoto_entrypoint_1`: warps to a map through an entrance (`goto::warp_to`; bound
    /// `GotoServices`).
    fn warp_to(&mut self, map: MapId, entrance: i32);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_option_call_takes_the_option_from_the_high_half_and_the_event_from_the_low_half() {
        let call = OptionCall::of(0x0002_0003);
        assert_eq!(call.item, 2);
        assert_eq!(call.event, Some(OptionEvent::Chosen));
        let call = OptionCall::of((-1 << 16) | 2);
        assert_eq!(call.item, -1);
        assert_eq!(call.event, Some(OptionEvent::Cancelled));
    }

    #[test]
    fn an_event_the_menu_does_not_send_decodes_to_none() {
        assert_eq!(OptionCall::of(0x0001_0063).event, None);
        assert_eq!(OptionCall::of(0x0001_FFFF).event, None);
    }
}
