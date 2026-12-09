//! `subsystems::cheats::menu` (TU `ch/eatomenu.c`, overlay `chcheatomenu`, actor 0x18A; plan `4d/l4/cheats.md` C6 to
//! C8): Cheato's podium in the Code Chamber. Talking to it opens an option menu ([`OptionMenu`], unit U1) of the
//! cheats the player knows, in toggle mode; toggling a row switches the cheat and the row's look; the pod camera
//! frames the podium while the menu is open.
//!
//! # Shape
//!
//! The podium is a kind (`ActorInfo<W>`, [`kind_entry`]) whose hooks are free functions over [`MenuBounds`]: the
//! actor framework, the cheats ([`CheatWorld`]) and [`MenuServices`], the narrow trait with one method per original
//! callee the oracle replaces by a stub. Block 0 of the podium is U1's [`OptionMenu`], addressed by
//! [`OptionMenuAt::Block`] and reached through [`MenuServices::cheat_menu`]. U1's record setters and readers are
//! called directly (they touch the record only); U1's functions that need the world (making, updating, drawing and
//! destroying the menu, the title's portrait) are service methods (R-object: the holder calls them through the
//! root's service trait), and so is the answer of the message 0x20 ([`MenuServices::reply_menu`]): the menu U1
//! replies with. The original's functions that take the menu as an argument ([`on_menu_event`], [`toggle_row`],
//! [`place_menu`], [`fill_rows`]) take it here as an [`OptionMenuAt`], too.
//!
//! # ROM content
//!
//! The three colours of the rows (`D_808008E4_chcheatomenu`, `_EC`, `_F4`) and the pod camera's two rows
//! (`D_80800880_chcheatomenu`, `D_80800890_chcheatomenu`) are initialised data of the build: the world holds them as
//! [`CheatMenuTables`]; the descriptor (`D_8080089C_chcheatomenu`) is the build's too and [`kind_entry`] names only
//! the id and the hooks.
//!
//! # Equivalence decisions
//!
//! * `func_8080000C_chcheatomenu` (the first update) is empty and dropped by the plan: the descriptor's slot stays
//!   `None` and no Rust item carries its name. The original calls an empty function: not observable.
//! * `func_8080052C_chcheatomenu` calls `func_80800428_chcheatomenu` without arguments; the actor and the menu stay
//!   in the argument registers (assembly read, category D): [`on_menu_event`] passes them to [`fill_rows`].
//! * A row's look reads U1's value after the toggle ([`OptionMenu::is_off`], [`OptionMenu::is_on`],
//!   [`OptionMenu::is_unselectable`]): the raw value 0 is the active cheat (U1's names are kept, Q-4dL4-25).
//! * The pod camera's state is kept in bits 8 to 0 of the word at +0x6C, which the framework leaves to the kinds
//!   ([`ActorIds`]): the podium stores 1 in them while its camera is on.
//!
//! # Glitch candidates
//!
//! * A row below zero or past the menu's options would write beside the option arrays: panics "cheat menu: a row
//!   outside the menu's options" (U1's own panics catch a row past its 30 options).
//! * A row past the known cheats makes [`toggle_row`] look beyond the twelve cheats: the cheat table's panic
//!   ("cheats: cheat 13 is past the cheat table") takes it.

use crate::actors::framework::array::ActorIndex;
use crate::actors::framework::flags::ActorIds;
use crate::actors::framework::kind::{ActorId, ActorInfo};
use crate::actors::framework::markers::MarkerId;
use crate::actors::framework::messages::Message;
use crate::actors::framework::world::ActorWorld;
use crate::actors::player::TransformationMask;
use crate::subsystems::cheats::{Cheat, CheatWorld};
use crate::subsystems::dialog::Portrait;
use crate::subsystems::progress::GameFlag;
use crate::subsystems::ui::option_menu::{
    OptionEvent, OptionHandler, OptionMenu, OptionMenuAt, OptionMode,
};
use bt_core::math::scalar::min_i32;
use bt_core::math::vec3::Vec3;
use bt_render::gfx::display_list::DisplayList;

/// The podium's actor id.
pub const CHEAT_MENU: ActorId = ActorId(0x18A);

/// The option menu's message to its owner (`gcnewoption_entrypoint_35`): the row and the event in the argument.
const OPTION_EVENT: Message = Message(0x20);
/// The block of the actor that holds the menu.
const MENU_BLOCK: i16 = 0;
/// The cheats the menu knows: the ids 1 to 12.
const CHEAT_IDS: std::ops::RangeInclusive<i32> = 1..=12;
/// The rows of the menu that are shown at a time.
const VISIBLE_ROWS: i32 = 5;
/// The string table the menu's texts come from.
const MENU_STRINGS: i16 = 0x1848;
/// The portrait of the title and of the first rows.
const MENU_PORTRAIT: Portrait = Portrait(0x37);
/// The forms that can talk to the podium: all but the clockwork Kazooie.
const TALKING_FORMS: TransformationMask = TransformationMask(0xFFFE_FFFF);
/// The talk range, the angle the player has to face within and the talk classes.
const TALK_RANGE: i32 = 200;
const TALK_ANGLE: i32 = 50;
const TALK_CLASSES: u32 = 0;
/// The flag: the player has talked to the podium before.
const TALKED_BEFORE: GameFlag = GameFlag(0xD3);
/// The dialog that says there is no cheat yet, its options and the voice.
const DIALOG_NO_CHEATS: u32 = 0x1149;
const OPTIONS_NO_CHEATS: u32 = 0xF;
const VOICE_NO_CHEATS: i32 = 0x37;
/// The control lock while the menu is open.
const LOCK_MENU: i32 = 2;
/// The control lock that releases the player.
const LOCK_NONE: i32 = 0;
/// The pod camera: the owner kind it is entered with, the sub-camera kind, the participant and the dialog shot.
const POD_KIND: i32 = 0x19;
const POD_SUB_CAMERA: i32 = 1;
const POD_PARTICIPANT: i32 = 0;
const POD_SHOT: (i32, i32) = (3, 0);
/// The bits of +0x6C that hold the pod camera's state.
const POD_STATE_BITS: u32 = 0x1FF;
/// The look of a row: the text number of an active cheat, an inactive one and an unselectable one.
const TEXT_ACTIVE: (i32, i32) = (3, 4);
const TEXT_INACTIVE: (i32, i32) = (3, 5);
const TEXT_UNSELECTABLE: (i32, i32) = (3, 3);

/// The states of the podium (the actor's state number).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum CheatMenuState {
    /// 1: waiting for the player to talk.
    Waiting = 1,
    /// 2: the player knows no cheat yet and the dialog says so.
    NoCheats,
    /// 3: the menu is made next.
    Opening,
    /// 4: the menu runs.
    Open,
    /// 5: the menu is over and is destroyed next.
    Closing,
}

impl CheatMenuState {
    /// The state of the actor's number; `None` for a number the kind has no work for.
    #[must_use]
    pub fn from_number(number: u32) -> Option<Self> {
        Some(match number {
            1 => Self::Waiting,
            2 => Self::NoCheats,
            3 => Self::Opening,
            4 => Self::Open,
            5 => Self::Closing,
            _ => return None,
        })
    }

    /// The number the actor stores.
    #[must_use]
    pub fn number(self) -> u8 {
        self as u8
    }
}

/// The ROM rows of the podium (T3 of the plan).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CheatMenuTables {
    /// The colour of a row whose cheat is on (`D_808008E4_chcheatomenu`).
    pub active_colour: [i16; 3],
    /// The colour of a row whose cheat is off (`D_808008EC_chcheatomenu`).
    pub inactive_colour: [i16; 3],
    /// The colour of a row that cannot be selected (`D_808008F4_chcheatomenu`).
    pub unselectable_colour: [i16; 3],
    /// The pod camera participant's screen box (`D_80800880_chcheatomenu`).
    pub pod_box: [f32; 4],
    /// The pod camera participant's position (`D_80800890_chcheatomenu`).
    pub pod_position: Vec3,
}

/// What the podium asks of the rest of the game, one method per original callee that the oracle replaces by a
/// stub (R-reach).
pub trait MenuServices {
    /// `func_80100094(actor, 0)`: the menu in a block of an actor.
    fn cheat_menu(&mut self, at: OptionMenuAt) -> &mut OptionMenu;
    /// The ROM rows (state, not a call).
    fn menu_tables(&self) -> CheatMenuTables;
    /// `func_80101FDC`: starts a state of an actor.
    fn start_state(&mut self, actor: ActorIndex, state: CheatMenuState);
    /// `func_80101080`: the menu the message 0x20 replies with.
    fn reply_menu(&mut self) -> OptionMenuAt;
    /// `func_800DA298`: a progress flag.
    fn progress_flag(&mut self, flag: GameFlag) -> bool;
    /// `func_800DA544`: sets a progress flag.
    fn set_progress_flag(&mut self, flag: GameFlag);
    /// `_subaddiedialog_entrypoint_11`: starts a dialog spoken by a marker, with the camera at a point (the last
    /// argument is the voice).
    fn say(&mut self, owner: MarkerId, text: u32, options: u32, position: &Vec3, voice: i32);
    /// `_subaddiedialog_entrypoint_2`: whether the player is in range of a point, able to talk and facing it.
    fn can_talk_facing(&mut self, point: &Vec3, range: i32, angle: i32, classes: u32) -> bool;
    /// `_subaddiedialog_entrypoint_5`: as `can_talk_facing`, and the talk button is pressed.
    fn talk_button_facing(&mut self, point: &Vec3, range: i32, angle: i32, classes: u32) -> bool;
    /// `func_80090178`: whether the main player's form is in the mask.
    fn main_player_has_transformation_in(&mut self, mask: TransformationMask) -> bool;
    /// `func_80090708`: locks the main player's control.
    fn set_main_player_control_lock(&mut self, lock: i32);
    /// `_gcnewoption_entrypoint_4`: makes the option menu in a block of an actor.
    fn create_option_menu(
        &mut self,
        owner: ActorIndex,
        block: i16,
        handler: OptionHandler,
        inner: Option<OptionHandler>,
        strings: i16,
    );
    /// `_gcnewoption_entrypoint_0`: a frame of an option menu.
    fn update_option_menu(&mut self, at: OptionMenuAt);
    /// `_gcnewoption_entrypoint_1`: draws an option menu.
    fn draw_option_menu(&mut self, at: OptionMenuAt, gfx: &mut DisplayList);
    /// `_gcnewoption_entrypoint_6`: destroys the option menu in a block of an actor and frees the block.
    fn destroy_option_menu(&mut self, owner: ActorIndex, block: i16);
    /// `_gcnewoption_entrypoint_32`: stores the title's portrait and hands it to the title's box.
    fn set_title_portrait(&mut self, at: OptionMenuAt, portrait: Portrait);
    /// `_capod_entrypoint_2`: puts the main camera into the pod mode for a target; `false` if it is in it already.
    fn enter_pod(&mut self, target: MarkerId, kind: i32, flags: u32) -> bool;
    /// `_capod_entrypoint_3(0, actor)`: leaves the pod mode with the return move.
    fn leave_pod(&mut self, owner: ActorIndex);
    /// `_capod_entrypoint_8`: replaces the pod's sub-camera by one of a kind.
    fn set_pod_sub_camera(&mut self, kind: i32);
    /// `_capod_entrypoint_9`: stores a dialog participant's screen box.
    fn set_pod_participant_box(&mut self, participant: i32, bounds: &[f32; 4]);
    /// `_capod_entrypoint_10`: stores a dialog participant's position.
    fn set_pod_participant_position(&mut self, participant: i32, position: &Vec3);
    /// `_capod_entrypoint_11`: stores a dialog participant's rotation.
    fn set_pod_participant_rotation(&mut self, participant: i32, rotation: &Vec3);
    /// `_gcdialogcamera_entrypoint_8`: places the dialog camera's shot from the main player.
    fn place_dialog_camera_at_player(&mut self);
    /// `_capod_entrypoint_7`: stores the dialog camera's shot and its mode.
    fn set_pod_dialog_shot(&mut self, shot: i32, variant: i32);
}

/// What the podium's functions need of the world.
pub trait MenuBounds: ActorWorld + CheatWorld + MenuServices {}

impl<W> MenuBounds for W where W: ActorWorld + CheatWorld + MenuServices {}

/// F13. The podium's descriptor (`chcheatomenu_entrypoint_0`): its id and its hooks. The rest of the descriptor is
/// initialised data of the build. The first update (`func_8080000C_chcheatomenu`) is empty: no hook.
#[doc(alias = "chcheatomenu_entrypoint_0")]
pub fn kind_entry<W: MenuBounds>() -> ActorInfo<W> {
    ActorInfo {
        actor_id: CHEAT_MENU,
        update: Some(update::<W>),
        draw: Some(draw::<W>),
        on_message: Some(on_message::<W>),
        ..ActorInfo::default()
    }
}

/// The place of the podium's menu.
fn menu_of(actor: ActorIndex) -> OptionMenuAt {
    OptionMenuAt::Block {
        owner: actor,
        block: MENU_BLOCK,
    }
}

/// The state number of an actor.
fn state_number<W: ActorWorld>(world: &mut W, actor: ActorIndex) -> u32 {
    world.actors().get(actor).territory.kind_state()
}

/// The marker of an actor (the first word of its record).
///
/// # Panics
///
/// "cheat menu: the actor has no marker" for an actor the spawn has not given one (none of the hooks runs for one).
fn marker_of<W: ActorWorld>(world: &mut W, actor: ActorIndex) -> MarkerId {
    world
        .actors()
        .get(actor)
        .marker
        .expect("cheat menu: the actor has no marker")
}

/// The index of a row in U1's option arrays.
///
/// # Panics
///
/// "cheat menu: a row outside the menu's options" for a negative row.
fn option_index(row: i32) -> usize {
    usize::try_from(row).expect("cheat menu: a row outside the menu's options")
}

/// F14. A frame of the podium (`func_80800014_chcheatomenu`): waiting for a talk; making the menu and the pod
/// camera; running the menu; destroying the menu, the camera and the lock after it.
#[doc(alias = "func_80800014_chcheatomenu")]
pub fn update<W: MenuBounds>(world: &mut W, actor: ActorIndex) {
    match CheatMenuState::from_number(state_number(world, actor)) {
        Some(CheatMenuState::Waiting) => wait_for_talk(world, actor),
        Some(CheatMenuState::Opening) => {
            open_menu(world, actor);
            start_pod_camera(world, actor);
        }
        Some(CheatMenuState::Open) => world.update_option_menu(menu_of(actor)),
        Some(CheatMenuState::Closing) => {
            world.destroy_option_menu(actor, MENU_BLOCK);
            stop_pod_camera(world, actor);
            world.set_main_player_control_lock(LOCK_NONE);
            world.start_state(actor, CheatMenuState::Waiting);
        }
        Some(CheatMenuState::NoCheats) | None => {}
    }
}

/// F14. Draws the podium (`func_80800150_chcheatomenu`): the menu, while it runs.
#[doc(alias = "func_80800150_chcheatomenu")]
pub fn draw<W: MenuBounds>(world: &mut W, actor: ActorIndex, gfx: &mut DisplayList) {
    if CheatMenuState::from_number(state_number(world, actor)) == Some(CheatMenuState::Open) {
        world.draw_option_menu(menu_of(actor), gfx);
    }
}

/// F15. The podium's message hook (`func_808000D4_chcheatomenu`): the end of a dialog gives the podium its wait
/// back and puts the pod camera away; the message 0x20 is the menu's event (the row in the argument's high
/// halfword, the event in the low one, the menu from the reply pointer). The answer is whether the message was
/// one of these.
#[doc(alias = "func_808000D4_chcheatomenu")]
pub fn on_message<W: MenuBounds>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    argument: i32,
) -> i32 {
    match message {
        Message::DIALOG_ENDED => {
            world.start_state(actor, CheatMenuState::Waiting);
            stop_pod_camera(world, actor);
        }
        OPTION_EVENT => {
            let menu = world.reply_menu();
            on_menu_event(
                world,
                actor,
                menu,
                i32::from((argument >> 16) as i16),
                i32::from(argument as i16),
            );
        }
        _ => return 0,
    }
    1
}

/// F15. An event of the menu (`func_8080052C_chcheatomenu`): a toggle switches the row's cheat; the menu's opening
/// (re)fills its rows; the cancel closes the menu. Other events do nothing.
#[doc(alias = "func_8080052C_chcheatomenu")]
pub fn on_menu_event<W: MenuBounds>(
    world: &mut W,
    actor: ActorIndex,
    menu: OptionMenuAt,
    row: i32,
    event: i32,
) {
    match OptionEvent::from_number(event) {
        Some(OptionEvent::Toggled) => toggle_row(world, actor, menu, row, true),
        Some(OptionEvent::Opened) => fill_rows(world, actor, menu),
        Some(OptionEvent::Cancelled) => world.start_state(actor, CheatMenuState::Closing),
        _ => {}
    }
}

/// F16. Sets the look of a row and, where the menu has just toggled it, its cheat (`func_80800194_chcheatomenu`):
/// the row's cheat is the one that is the row-th of the known cheats (found or unlocked). A row whose value is the
/// first (U1's `is_off`: the raw value 0) is an active cheat: the active colour and text, the cheat switched on; the
/// second (`is_on`) an inactive one: the inactive colour and text, the cheat switched off; an unselectable row gets
/// the unselectable colour and text (of the cheat itself). With `apply` the capacities of the eggs and feathers
/// are applied afterwards.
///
/// # Panics
///
/// "cheat menu: a row outside the menu's options"; "cheats: cheat 13 is past the cheat table" for a row past the
/// known cheats (the original looks beyond the twelve cheats; glitch candidate).
#[doc(alias = "func_80800194_chcheatomenu")]
pub fn toggle_row<W: MenuBounds>(
    world: &mut W,
    _actor: ActorIndex,
    menu: OptionMenuAt,
    row: i32,
    apply: bool,
) {
    let index = option_index(row);
    let mut found = 0;
    let mut id = *CHEAT_IDS.start();
    loop {
        if world.cheat_disabled(Cheat(id)) || world.cheat_unlocked(Cheat(id)) {
            if found == row {
                break;
            }
            found += 1;
        }
        id += 1;
        if id > *CHEAT_IDS.end() {
            break;
        }
    }
    let tables = world.menu_tables();
    if world.cheat_menu(menu).is_off(index) {
        let record = world.cheat_menu(menu);
        record.set_option_colour(index, tables.active_colour);
        record.set_option_text(index, ((id - 1) * TEXT_ACTIVE.0 + TEXT_ACTIVE.1) as i16);
        world.set_cheat_active(Cheat(id), 1);
    } else if world.cheat_menu(menu).is_on(index) {
        let record = world.cheat_menu(menu);
        record.set_option_colour(index, tables.inactive_colour);
        record.set_option_text(index, ((id - 1) * TEXT_INACTIVE.0 + TEXT_INACTIVE.1) as i16);
        world.set_cheat_active(Cheat(id), 0);
    } else if world.cheat_menu(menu).is_unselectable(index) {
        let record = world.cheat_menu(menu);
        record.set_option_colour(index, tables.unselectable_colour);
        record.set_option_text(
            index,
            (id * TEXT_UNSELECTABLE.0 + TEXT_UNSELECTABLE.1) as i16,
        );
    }
    if apply {
        world.apply_cheat_capacities(1);
    }
}

/// F16. Lays the menu out (`func_80800364_chcheatomenu`): the title cycle, the boxes, the title's portrait and the
/// portrait of the rows that are shown.
#[doc(alias = "func_80800364_chcheatomenu")]
pub fn place_menu<W: MenuBounds>(world: &mut W, _actor: ActorIndex, menu: OptionMenuAt) {
    let shown = min_i32(VISIBLE_ROWS, known_cheat_count(world));
    let record = world.cheat_menu(menu);
    record.set_title_cycle(0, 1, 3, 4.0);
    record.set_box_layout(0x41, 0x22, 0x20, 0.8, 1.0);
    world.set_title_portrait(menu, MENU_PORTRAIT);
    for row in 0..shown {
        world
            .cheat_menu(menu)
            .set_option_portrait(option_index(row), MENU_PORTRAIT);
    }
}

/// F16. Fills the menu's rows (`func_80800428_chcheatomenu`): a row for each known cheat in the cheats' order, with
/// the cheat's portrait; a found cheat's row is off (active) or on (inactive) by the cheat, an unlocked one's is
/// unselectable; each row's look is set ([`toggle_row`] without the capacities).
#[doc(alias = "func_80800428_chcheatomenu")]
pub fn fill_rows<W: MenuBounds>(world: &mut W, actor: ActorIndex, menu: OptionMenuAt) {
    let mut row = 0;
    for id in CHEAT_IDS {
        let cheat = Cheat(id);
        let portrait = Portrait(world.cheat_text(cheat) as i16);
        world
            .cheat_menu(menu)
            .set_option_portrait(option_index(row), portrait);
        if world.cheat_disabled(cheat) {
            if world.cheat_active(cheat) {
                world.cheat_menu(menu).set_off(option_index(row));
            } else {
                world.cheat_menu(menu).set_on(option_index(row));
            }
            toggle_row(world, actor, menu, row, false);
            row += 1;
        } else if world.cheat_unlocked(cheat) {
            world.cheat_menu(menu).set_unselectable(option_index(row));
            toggle_row(world, actor, menu, row, false);
            row += 1;
        }
    }
}

/// F17. Waits for the player to talk (`func_8080058C_chcheatomenu`): a player who can talk and, the first time,
/// stands facing the podium, or, later, presses the talk button facing it, is answered: with no known cheat by the
/// dialog that says so (and the pod camera); else by the menu.
#[doc(alias = "func_8080058C_chcheatomenu")]
pub fn wait_for_talk<W: MenuBounds>(world: &mut W, actor: ActorIndex) {
    if !world.main_player_has_transformation_in(TALKING_FORMS) {
        return;
    }
    let position = world.actors().get(actor).position;
    let talked = if world.progress_flag(TALKED_BEFORE) {
        world.talk_button_facing(&position, TALK_RANGE, TALK_ANGLE, TALK_CLASSES)
    } else {
        world.can_talk_facing(&position, TALK_RANGE, TALK_ANGLE, TALK_CLASSES)
    };
    if !talked {
        return;
    }
    world.set_progress_flag(TALKED_BEFORE);
    if known_cheat_count(world) == 0 {
        let marker = marker_of(world, actor);
        world.say(
            marker,
            DIALOG_NO_CHEATS,
            OPTIONS_NO_CHEATS,
            &position,
            VOICE_NO_CHEATS,
        );
        world.start_state(actor, CheatMenuState::NoCheats);
        start_pod_camera(world, actor);
        return;
    }
    world.start_state(actor, CheatMenuState::Opening);
}

/// F17. Makes the menu (`func_80800668_chcheatomenu`): a toggle menu with a row per known cheat, five boxes at
/// most, its handlers the toggle and the message to the podium; the player's control is locked.
#[doc(alias = "func_80800668_chcheatomenu")]
pub fn open_menu<W: MenuBounds>(world: &mut W, actor: ActorIndex) {
    let known = known_cheat_count(world);
    world.create_option_menu(
        actor,
        MENU_BLOCK,
        OptionHandler::ToggleThenForward,
        Some(OptionHandler::MessageOwner),
        MENU_STRINGS,
    );
    let menu = menu_of(actor);
    let record = world.cheat_menu(menu);
    record.set_visible_count(min_i32(VISIBLE_ROWS, known) as i16);
    record.set_option_count(known as i16);
    record.set_mode(OptionMode::Toggle);
    place_menu(world, actor, menu);
    world.cheat_menu(menu).start();
    world.start_state(actor, CheatMenuState::Open);
    world.set_main_player_control_lock(LOCK_MENU);
}

/// F18. Puts the pod camera on the podium (`func_80800720_chcheatomenu`), once: the dialog camera with the podium's
/// participant row, placed from the player.
#[doc(alias = "func_80800720_chcheatomenu")]
pub fn start_pod_camera<W: MenuBounds>(world: &mut W, actor: ActorIndex) {
    let ids = world.actors().get(actor).ids;
    if ids.0 & POD_STATE_BITS != 0 {
        return;
    }
    let marker = marker_of(world, actor);
    let rotation = world.actors().get(actor).rotation;
    let tables = world.menu_tables();
    world.enter_pod(marker, POD_KIND, 0);
    world.set_pod_sub_camera(POD_SUB_CAMERA);
    world.set_pod_participant_box(POD_PARTICIPANT, &tables.pod_box);
    world.set_pod_participant_position(POD_PARTICIPANT, &tables.pod_position);
    world.set_pod_participant_rotation(POD_PARTICIPANT, &rotation);
    world.place_dialog_camera_at_player();
    world.set_pod_dialog_shot(POD_SHOT.0, POD_SHOT.1);
    world.actors_mut().get_mut(actor).ids = ActorIds((ids.0 & !POD_STATE_BITS) | 1);
}

/// F18. Takes the pod camera away (`func_808007B8_chcheatomenu`), if the podium has put it on.
#[doc(alias = "func_808007B8_chcheatomenu")]
pub fn stop_pod_camera<W: MenuBounds>(world: &mut W, actor: ActorIndex) {
    let ids = world.actors().get(actor).ids;
    if ids.0 & POD_STATE_BITS == 0 {
        return;
    }
    world.leave_pod(actor);
    world.actors_mut().get_mut(actor).ids = ActorIds(ids.0 & !POD_STATE_BITS);
}

/// F19. How many cheats the player knows (`func_80800800_chcheatomenu`): the cheats 1 to 12 that are unlocked or
/// found.
#[doc(alias = "func_80800800_chcheatomenu")]
pub fn known_cheat_count<W: MenuBounds>(world: &mut W) -> i32 {
    let mut count = 0;
    for id in CHEAT_IDS {
        if world.cheat_unlocked(Cheat(id)) || world.cheat_disabled(Cheat(id)) {
            count += 1;
        }
    }
    count
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::actors::framework::array::{Actor, Actors};
    use crate::actors::framework::draw::DrawHook;
    use crate::actors::framework::kind::{ActorHook, KindRef, MessageHook};
    use crate::actors::framework::world::Framework;

    macro_rules! unreached {
        ($($name:ident($($arg:ident: $ty:ty),*) $(-> $ret:ty)?;)*) => {$(
            #[allow(unused_variables)]
            fn $name(&mut self $(, $arg: $ty)*) $(-> $ret)? {
                unreachable!(concat!(stringify!($name), " is not called by the unit tests"))
            }
        )*};
    }

    const ACTOR: ActorIndex = ActorIndex(0);

    /// A podium world: the cheats the player knows, the one menu and a log of the calls that matter.
    struct World {
        framework: Framework,
        found: [bool; 13],
        unlocked: [bool; 13],
        active: [bool; 13],
        menu: OptionMenu,
        log: Vec<String>,
    }

    impl World {
        fn new() -> Self {
            World {
                framework: Framework {
                    actors: Actors::from_actors(vec![Actor::default()]),
                    ..Framework::default()
                },
                found: [false; 13],
                unlocked: [false; 13],
                active: [false; 13],
                menu: OptionMenu::default(),
                log: Vec::new(),
            }
        }
    }

    impl ActorWorld for World {
        fn framework(&self) -> &Framework {
            &self.framework
        }
        fn framework_mut(&mut self) -> &mut Framework {
            &mut self.framework
        }
        fn kind_info(&mut self, _: KindRef) -> &ActorInfo<Self> {
            unreachable!("no kind is asked")
        }
        fn kind_of(&mut self, _: ActorId) -> Option<KindRef> {
            unreachable!("no kind is asked")
        }
    }

    impl CheatWorld for World {
        fn cheat_active(&mut self, cheat: Cheat) -> bool {
            self.active[cheat.0 as usize]
        }
        fn cheat_unlocked(&mut self, cheat: Cheat) -> bool {
            self.unlocked[cheat.0 as usize]
        }
        fn cheat_disabled(&mut self, cheat: Cheat) -> bool {
            self.found[cheat.0 as usize]
        }
        fn cheat_text(&mut self, cheat: Cheat) -> u16 {
            cheat.0 as u16 * 10
        }
        fn apply_cheat_capacities(&mut self, enable: i32) {
            self.log.push(format!("capacities {enable}"));
        }
        fn set_cheat_active(&mut self, cheat: Cheat, on: i32) {
            self.log.push(format!("cheat {} {on}", cheat.0));
        }
        unreached! {
            cheat_enterable(cheat: Cheat) -> bool;
            cheat_not_disabled(cheat: Cheat) -> bool;
            unlock_cheat(cheat: Cheat);
            disable_cheat(cheat: Cheat);
            code_chamber_hit(hit: MarkerId);
        }
    }

    impl MenuServices for World {
        fn cheat_menu(&mut self, _: OptionMenuAt) -> &mut OptionMenu {
            &mut self.menu
        }
        fn menu_tables(&self) -> CheatMenuTables {
            CheatMenuTables {
                active_colour: [1, 2, 3],
                inactive_colour: [4, 5, 6],
                unselectable_colour: [7, 8, 9],
                ..CheatMenuTables::default()
            }
        }
        fn start_state(&mut self, _: ActorIndex, state: CheatMenuState) {
            self.log.push(format!("state {}", state.number()));
        }
        fn set_title_portrait(&mut self, _: OptionMenuAt, portrait: Portrait) {
            self.log.push(format!("title portrait {}", portrait.0));
        }
        fn set_main_player_control_lock(&mut self, lock: i32) {
            self.log.push(format!("lock {lock}"));
        }
        unreached! {
            reply_menu() -> OptionMenuAt;
            progress_flag(flag: GameFlag) -> bool;
            set_progress_flag(flag: GameFlag);
            say(owner: MarkerId, text: u32, options: u32, position: &Vec3, voice: i32);
            can_talk_facing(point: &Vec3, range: i32, angle: i32, classes: u32) -> bool;
            talk_button_facing(point: &Vec3, range: i32, angle: i32, classes: u32) -> bool;
            main_player_has_transformation_in(mask: TransformationMask) -> bool;
            create_option_menu(owner: ActorIndex, block: i16, handler: OptionHandler, inner: Option<OptionHandler>, strings: i16);
            update_option_menu(at: OptionMenuAt);
            draw_option_menu(at: OptionMenuAt, gfx: &mut DisplayList);
            destroy_option_menu(owner: ActorIndex, block: i16);
            enter_pod(target: MarkerId, kind: i32, flags: u32) -> bool;
            leave_pod(owner: ActorIndex);
            set_pod_sub_camera(kind: i32);
            set_pod_participant_box(participant: i32, bounds: &[f32; 4]);
            set_pod_participant_position(participant: i32, position: &Vec3);
            set_pod_participant_rotation(participant: i32, rotation: &Vec3);
            place_dialog_camera_at_player();
            set_pod_dialog_shot(shot: i32, variant: i32);
        }
    }

    const AT: OptionMenuAt = OptionMenuAt::Block {
        owner: ACTOR,
        block: MENU_BLOCK,
    };

    #[test]
    fn the_descriptor_names_its_id_and_hooks() {
        let info = kind_entry::<World>();
        assert_eq!(info.actor_id, CHEAT_MENU);
        assert!(
            info.update.is_some_and(|hook| std::ptr::fn_addr_eq(
                hook,
                update::<World> as ActorHook<World>
            ))
        );
        assert!(
            info.draw
                .is_some_and(|hook| std::ptr::fn_addr_eq(hook, draw::<World> as DrawHook<World>))
        );
        assert!(info.on_message.is_some_and(|hook| std::ptr::fn_addr_eq(
            hook,
            on_message::<World> as MessageHook<World>
        )));
        assert!(info.first_update.is_none());
    }

    #[test]
    fn the_states_keep_their_numbers() {
        for number in 1..=5 {
            let state = CheatMenuState::from_number(number).expect("a state");
            assert_eq!(u32::from(state.number()), number);
        }
        assert_eq!(CheatMenuState::from_number(0), None);
        assert_eq!(CheatMenuState::from_number(6), None);
    }

    #[test]
    fn the_known_cheats_are_the_found_and_the_unlocked_ones() {
        let mut world = World::new();
        world.unlocked[1] = true;
        world.unlocked[5] = true;
        world.found[5] = true;
        world.found[12] = true;
        assert_eq!(known_cheat_count(&mut world), 3);
    }

    #[test]
    fn a_row_takes_the_look_of_the_cheat_it_names() {
        let mut world = World::new();
        for id in [2, 7, 9] {
            world.found[id] = true;
        }
        // Row 1 names the cheat 7; the menu has just switched it to the first value.
        world.menu.set_off(1);
        toggle_row(&mut world, ACTOR, AT, 1, true);
        assert_eq!(world.menu.options[1].colour, [1, 2, 3]);
        assert_eq!(world.menu.options[1].text, 22);
        assert_eq!(world.log, ["cheat 7 1", "capacities 1"]);
        world.log.clear();
        world.menu.set_on(1);
        toggle_row(&mut world, ACTOR, AT, 1, false);
        assert_eq!(world.menu.options[1].colour, [4, 5, 6]);
        assert_eq!(world.menu.options[1].text, 23);
        assert_eq!(world.log, ["cheat 7 0"]);
    }

    #[test]
    fn the_rows_follow_the_known_cheats_in_order() {
        let mut world = World::new();
        world.found[3] = true;
        world.active[3] = true;
        world.unlocked[4] = true;
        fill_rows(&mut world, ACTOR, AT);
        assert_eq!(world.menu.options[0].portrait, Portrait(30));
        assert!(world.menu.is_off(0));
        assert_eq!(world.menu.options[0].text, 10);
        assert_eq!(world.menu.options[1].portrait, Portrait(40));
        assert!(world.menu.is_unselectable(1));
        assert_eq!(world.menu.options[1].colour, [7, 8, 9]);
        assert_eq!(world.menu.options[1].text, 15);
        assert_eq!(world.log, ["cheat 3 1"]);
    }

    #[test]
    fn the_cancel_closes_and_the_other_events_do_nothing() {
        let mut world = World::new();
        on_menu_event(&mut world, ACTOR, AT, 0, 2);
        assert_eq!(world.log, ["state 5"]);
        world.log.clear();
        on_menu_event(&mut world, ACTOR, AT, 0, 3);
        assert!(world.log.is_empty());
    }

    #[test]
    fn at_most_five_rows_get_a_portrait_when_the_menu_is_laid_out() {
        let mut world = World::new();
        for id in 1..=8 {
            world.found[id] = true;
        }
        place_menu(&mut world, ACTOR, AT);
        assert_eq!(world.log, ["title portrait 55"]);
        for row in 0..5 {
            assert_eq!(world.menu.options[row].portrait, MENU_PORTRAIT);
        }
        assert_eq!(world.menu.options[5].portrait, Portrait(0));
    }

    #[test]
    #[should_panic(expected = "cheat menu: a row outside the menu's options")]
    fn a_negative_row_stops() {
        let mut world = World::new();
        toggle_row(&mut world, ACTOR, AT, -1, false);
    }
}
