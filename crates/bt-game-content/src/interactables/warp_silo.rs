//! Jamjars's warp silos of the Isle o' Hags (TU `ch/silo.c`, overlay `chsilo`, 18 functions;
//! seven silos). A silo is opened by an egg that hits it, or when the player comes near
//! as Banjo-Kazooie; stepping into an open silo lowers the player into it and opens a menu of the
//! other open silos; the silo that is chosen warps the player (state 10), the cancel lifts the
//! player out again (state 11). The first silo of the game explains itself in a dialog.
//!
//! | Original | Rust |
//! |---|---|
//! | `func_80800000_chsilo` | `bt_game_core::world::transit::hidden_map` |
//! | `func_80800104_chsilo` | [`say_once`] |
//! | `func_8080015C_chsilo` | [`is_open_elsewhere`] |
//! | `func_808001A8_chsilo` | [`open_count`] |
//! | `func_80800210_chsilo` | [`set_menu_title`] |
//! | `func_80800238_chsilo` | [`fill_options`] |
//! | `func_808002E8_chsilo` | [`choose`] |
//! | `func_80800378_chsilo` | [`throw_out`] |
//! | `func_80800398_chsilo` | [`set_control_mask`] |
//! | `func_80800420_chsilo` | [`hold_player`] |
//! | `func_808004C0_chsilo` | [`set_state`] |
//! | `func_8080087C_chsilo` | [`on_activated`] |
//! | `func_808009E8_chsilo` | [`on_removal`] |
//! | `func_80800A40_chsilo` | [`approach`] |
//! | `func_80800B80_chsilo` | [`update`] |
//! | `func_80801080_chsilo` | [`on_message`] |
//! | `func_808011C8_chsilo` | [`draw`] |
//! | `chsilo_entrypoint_0` | [`silo_info`] |
//!
//! # Equivalence decisions
//!
//! - **\[D\] The destinations as rows.** The original reads one table through two views: the map
//!   code of the row before the silo's and the exit and the portrait of its own. The port has
//!   one [`SiloDestination`] per silo ([`WarpSiloData::destinations`], indexed by the silo's
//!   number, 1 to 7).
//! - **\[D\] The chosen silo stays in the timer** (the actor's `timer`, as the original keeps it
//!   in the float at +0x58), truncated where the warp reads it.
//! - **\[D\] The state's entry reads the state after the animation call.** The original's
//!   `func_80102424` sets the actor's state and the entry's switch reads it back: the port reads
//!   the actor's state after `play_animation`, as the original does.
//! - **\[O9\]** The scaled extents of the cylinders and spheres are truncated to whole numbers
//!   where the original passes the floats to its integer parameters.
//! - **\[O\] Glitch candidates.** A warp with a timer that holds no silo (a choice that matched
//!   no option leaves the timer, which starts at 0): the original reads the table before its
//!   first row; the port takes the unused row 0 of [`WarpSiloData::destinations`] and panics
//!   ("warp silo: no destination") for a number past the table.
//! - **The standard slots.** The descriptor's other slots hold the framework's functions
//!   (`func_80105834`, `func_80108ED0`, `func_80107C2C`); the kind sets only its own hooks, as the
//!   other kinds of the content do.

use crate::interactables::kind_data;
use crate::interactables::warp_pad::shared::{
    BOX_EXTENT, BOX_SCALE, BOX_SPACING, BOX_X, BOX_Y, IDLE_CLASSES, MENU_BLOCK, MENU_CLASSES,
    MENU_LAYER, OPEN_DELAY, OptionCall, TITLE_PORTRAIT, WarpsServices,
};
use crate::kind::{ActorInfo, KindEntry, KindState, local, local_mut};
use crate::state::ContentWorld;
use bt_core::math::float::truncate_to_i32;
use bt_core::math::vec3::{Vec3, add_assign_xz_direction};
use bt_core::time::FrameTime;
use bt_game_core::actors::framework::animation::playback::AnimationIndex;
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::draw::set_target_classes;
use bt_game_core::actors::framework::kind::ActorId;
use bt_game_core::actors::framework::messages::Message;
use bt_game_core::actors::framework::props::node::NodePropRef;
use bt_game_core::actors::framework::world::ActorWorld;
use bt_game_core::actors::player::{
    ControlLock, ControlMask, InterruptId, InterruptReply, PlayerSlot, TransformationMask,
};
use bt_game_core::subsystems::dialog::Portrait;
use bt_game_core::subsystems::progress::GameFlag;
use bt_game_core::subsystems::ui::option_menu::{
    OptionEvent, OptionHandler, OptionMenuAt, OptionMode,
};
use bt_game_core::world::manager::MapId;
use bt_game_core::world::scene::DrawLayerMask;
use bt_game_core::world::transit::hidden_map;
use bt_render::gfx::display_list::DisplayList;

/// The overlay `chsilo`'s place in the overlay table.
const OVERLAY: u16 = 462;
/// Where the descriptor lies: `D_80801384_chsilo`.
const DESCRIPTOR: u32 = 0x8080_1384;
/// The actor id the kind is registered under.
const WARP_SILO: ActorId = ActorId(0x19D);

/// The flag of a silo is `SILO_FLAGS + its number` (1 to 7); the first silo's text has been read;
/// the player has arrived through a silo.
const SILO_FLAGS: u32 = 0x32C;
const FIRST_SILO_EXPLAINED: GameFlag = GameFlag(0x334);
const ARRIVED_BY_SILO: GameFlag = GameFlag(0x6BF);
/// The variant of the first silo (a silo's number is its variant less this).
const FIRST_VARIANT: u32 = 0x32;
/// The silos' numbers.
const FIRST_SILO: i32 = 1;
const LAST_SILO: i32 = 7;

/// The silo's states.
const WAITING: u32 = 1;
const OPENING: u32 = 2;
const OPEN: u32 = 3;
const LOWERING: u32 = 4;
const MENU: u32 = 5;
const CLOSING: u32 = 6;
const BLOCKED: u32 = 7;
const ARRIVING: u32 = 8;
const LEAVING: u32 = 9;
const WARPING: u32 = 10;
const RISING: u32 = 11;

/// The menu's strings and the most boxes it shows.
const MENU_STRINGS: i16 = 0x184F;
const MOST_BOXES: i16 = 5;
/// The title's cycle: its first and last text and the seconds each stays.
const TITLE_CYCLE: (i16, i16, f32) = (1, 3, 4.0);

/// The seconds the silo stays open after the player left, and the seconds it waits after
/// closing.
const OPEN_SECONDS: f32 = 5.0;
const CLOSE_SECONDS: f32 = 0.5;

/// The control mask the silo pushes on the player, and the interrupts it sends.
const PLAYER_MASK: ControlMask = ControlMask(0x33);
const HOLD_INTERRUPT: InterruptId = InterruptId(0x8B);
const RELEASE_INTERRUPT: InterruptId = InterruptId(0x90);
const SQUASH_INTERRUPT: InterruptId = InterruptId(0x1F);
/// The forms: Banjo-Kazooie, and the clockwork Kazooie.
const BANJO_KAZOOIE: TransformationMask = TransformationMask(1);
const CLOCKWORK_KAZOOIE: TransformationMask = TransformationMask(0x1_0000);
/// How far the player is below the silo's mouth when it is lowered, and its start below the
/// silo when it is put in; how far the player moves in a second.
const LOWERED_BY: f32 = 150.0;
const THROWN_FROM: f32 = 25.0;
const LOWERING_SPEED: f32 = 300.0;
/// The share of the way to the silo the player moves each frame.
const GUIDE_SHARE: f32 = 0.2;
/// The texts: the first silo's, and the one for a silo with none to go to.
const FIRST_TEXT: u32 = 0xDA6;
const FIRST_TEXT_OPTIONS: u32 = 8;
const ALONE_TEXT: u32 = 0xDA8;
/// The dialog's options added to a dialog the silo says and its voice.
const SAY_OPTIONS: u32 = 6;
const VOICE: i16 = 0x6F;
/// The prop that marks where the player is thrown to, and how far in front of the silo it
/// is put when there is none.
const JUMP_PROP: i32 = 0x309;
const JUMP_SIDE: f32 = -90.0;
const JUMP_DISTANCE: f32 = 200.0;
/// The player's pad and mouth ranges, in the silo's scales.
const PUSH_HEIGHT: f32 = 30.0;
const PUSH_RADIUS: f32 = 60.0;
const MOUTH_RADIUS: f32 = 55.0;
const MOUTH_TOP_OPEN: f32 = 45.0;
const MOUTH_TOP_BLOCKED: f32 = 500.0;
const MOUTH_BOTTOM: f32 = -50.0;
const LEAVE_RADIUS: f32 = 150.0;
const SQUASH_RADIUS: f32 = 60.0;
/// The range at which Banjo-Kazooie opens a silo by approaching it.
const APPROACH_RADIUS: u32 = 500;
/// How long the arrival's animation has to pass before the player is let out.
const ARRIVAL_TIME: f32 = 0.4;
/// The warp's transition and its entry.
const WARP_TRANSITION: i32 = 1;
const WARP_ENTRY: i32 = 0x11;
/// The transition the arrival starts with.
const ARRIVAL_TRANSITION: i32 = 0x10;
/// The part of the model that shows the silo open or shut: its number, and its two values.
const PART: i32 = 3;
const PART_SHUT: i32 = 1;
const PART_OPEN: i32 = 2;

/// Where a silo leads: the entrance of the target silo's map, the portrait the menu shows for
/// the silo and the coded map (`hidden_map`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SiloDestination {
    /// The entrance of the target.
    pub exit: i16,
    /// The portrait the menu shows.
    pub portrait: i16,
    /// The coded map.
    pub map_code: u32,
}

/// The silos' ROM content: the destination of each silo (`D_808012E8_chsilo`, indexed by the
/// silo's number 1 to 7; index 0 is not a silo). Left unloaded (default) until the world loads
/// it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct WarpSiloData {
    /// The destinations by silo.
    pub destinations: Vec<SiloDestination>,
}

/// The sounds of the silo, named by the places of their symbols in the overlay's data.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SiloSound {
    /// The one-shot of a silo that opens, closes or lets the player in (`D_808012C0_chsilo`).
    Open,
    /// The loop of the player's way down and up (`D_808012D0_chsilo`).
    Way,
    /// The one-shot of the end of the way down and up (`D_808012E0_chsilo`).
    Landing,
}

/// The silo's local block: where the player is thrown out to (words 0 to 2), the seconds the
/// silo waits before it reacts to the player again (3) and where the player is while lowered (4
/// to 6).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct WarpSilo {
    /// Where the player is thrown to.
    pub jump_target: Vec3,
    /// The seconds of the wait.
    pub cooldown: f32,
    /// Where the player is held.
    pub player_target: Vec3,
}

impl KindState for WarpSilo {}

/// What the silos ask of the world besides the actors and what both kinds share: one method per
/// original callee that leaves the content. Each takes the signature of the port item it stands
/// for; its doc names the original, the port item and the item's bound on main.
pub trait WarpSiloServices: WarpsServices {
    /// `func_800DA9E4`: stores a value into a game flag; whether it was set (`Progress::replace`;
    /// state of the session).
    fn replace_flag(&mut self, flag: GameFlag, value: i32) -> bool;
    /// `func_80090178`: whether the main player's form is in a mask
    /// (`main_player_has_transformation_in`; bound `PlayersState`).
    fn main_has_transformation_in(&mut self, forms: TransformationMask) -> bool;
    /// `func_8008FA2C`: whether the main player may talk (`main_player_can_talk`; bound
    /// `PartyWorld + PlayerWorld`).
    fn main_player_can_talk(&mut self, forms: TransformationMask, classes: u32) -> bool;
    /// `func_8008FB58`: pushes the main player out of a sphere (`push_main_player_out_of_sphere`;
    /// bound `PartyWorld + PlayerWorld`).
    fn push_main_player_out_of_sphere(&mut self, centre: &Vec3, height: f32, radius: f32) -> bool;
    /// `func_800903D0`: throws the main player away from a point (`main_player_throw_default`;
    /// bound `PartyWorld + StateMachineWorld`).
    fn main_player_throw_default(&mut self, point: &Vec3) -> bool;
    /// `func_800907C0`: moves the main player to a point (`main_player_move_to`; bound
    /// `PartyWorld + PlayerWorld`).
    fn main_player_move_to(&mut self, position: &Vec3);
    /// `func_8008FE68`: where the main player is (`player_position`; bound `PlayersState`).
    fn main_player_position(&mut self) -> Vec3;
    /// `func_800904C8`: sends the main player an interrupt (`main_player_send_interrupt`; bound
    /// `PartyWorld + StateMachineWorld`).
    fn main_player_send_interrupt(&mut self, interrupt: InterruptId) -> InterruptReply;
    /// `func_800F7B9C`: sends a player an interrupt (`send_interrupt`; bound `PlayersState +
    /// StateTableWorld`).
    fn send_interrupt(&mut self, player: PlayerSlot, interrupt: InterruptId) -> InterruptReply;
    /// `func_800F4CEC`: pushes a control mask of a player (`ControlMaskStack::push`; a method of
    /// the player's block, reached through the players).
    fn push_control_mask(&mut self, player: PlayerSlot, mask: ControlMask);
    /// `func_800F4CC0`: pops a player's control mask (`ControlMaskStack::pop`).
    fn pop_control_mask(&mut self, player: PlayerSlot);
    /// `func_800F82D4`: locks a player's control (`Lifecycle::set_control_lock`; bound
    /// `PlayerWorld`).
    fn set_control_lock(&mut self, player: PlayerSlot, lock: ControlLock);
    /// `_plcamera_entrypoint_3`: lets the player's dynamic camera work (1) or not (0)
    /// (`player_camera::set_player_dynamic_active`; bound `PlayerCameraServices`).
    fn set_player_dynamic_active(&mut self, player: PlayerSlot, active: u8);
    /// `func_800D8FF8`: the frame's time (`FrameTime::delta`; state of the frame).
    fn frame_time(&mut self) -> FrameTime;
    /// `_gccubesearch_entrypoint_1`: the first prop with an id near a point
    /// (`prop_search::first_prop_with_id_near`; bound `SpatialState + ActorWorld`).
    fn first_prop_with_id_near(&mut self, id: i32, position: &Vec3) -> Option<NodePropRef>;
    /// `_gspropctrl_entrypoint_11`: a node prop's position (`NodeProps::position`; bound
    /// `SpatialState`).
    fn prop_position(&mut self, prop: NodePropRef) -> Vec3;
    /// `func_80102424`: plays an entry of the actor's animations and sets the actor's state to its
    /// number (`animation::playback::play_animation`; bound `AnimationWorld + EngineWorld`).
    fn play_animation(&mut self, actor: ActorIndex, index: AnimationIndex);
    /// `func_80101DDC`: whether the actor's animation has stopped
    /// (`animation::playback::is_stopped`; bound `AnimationWorld`).
    fn animation_is_stopped(&mut self, actor: ActorIndex) -> bool;
    /// `func_80101E14`: whether the actor's animation has passed a time
    /// (`animation::playback::has_passed`; bound `AnimationWorld`).
    fn has_passed(&mut self, actor: ActorIndex, time: f32) -> bool;
    /// `func_801015D0`: the pre-draw of the actor's model (`standard_pre_draw`; bound
    /// `DrawWorld`).
    fn standard_pre_draw(&mut self, actor: ActorIndex);
    /// `func_800DF744`: sets the shown state of a part of the model (`set_part_selector`; bound
    /// `ModelRenderWorld`).
    fn set_part_selector(&mut self, part: i32, value: i32);
    /// `func_801018A4`: draws the actor's model with a list (no port item on main yet:
    /// `core2/1EDAEA0.c`; the exploder's `draw_with_message_list` is the same function).
    fn draw_with_list(&mut self, actor: ActorIndex, list: &mut DisplayList);
    /// `_subaddieaudioquick_entrypoint_2` with the silo's sound (ROM content): plays it at a
    /// position (`play_one_shot`; bound `SoundWorld`).
    fn play_one_shot(&mut self, actor: ActorIndex, position: &Vec3, sound: SiloSound);
    /// `_subaddieaudioloop_entrypoint_4` with the silo's sound (ROM content): keeps the actor's
    /// loop sound going at a position; whether the actor has a sound afterwards
    /// (`update_loop_sound`; bound `SoundWorld`).
    fn update_loop_sound(
        &mut self,
        actor: ActorIndex,
        position: &Vec3,
        enable: bool,
        sound: SiloSound,
    ) -> bool;
    /// `func_800C964C`: starts the main transition of the screen with a listed effect
    /// (`TransitionObjects::start_main_listed`; the transitions are the host's).
    fn start_listed_transition(&mut self, index: i32);
    /// `func_800A7AD4`: sets the transition and the entry of the next warp
    /// (`warp_request::set_listed_warp_transition`; bound `WarpWorld`).
    fn set_listed_warp_transition(&mut self, transition: i32, entry: i32);
}

/// What the silos' functions need of the world.
pub trait WarpSiloBounds: ActorWorld + ContentWorld + WarpSiloServices {}

impl<W> WarpSiloBounds for W where W: ActorWorld + ContentWorld + WarpSiloServices {}

/// The descriptor of the silo (`chsilo_entrypoint_0`).
#[doc(alias = "chsilo_entrypoint_0")]
pub fn silo_info<W: WarpSiloBounds>() -> ActorInfo<W> {
    ActorInfo {
        update: Some(update::<W>),
        draw: Some(draw::<W>),
        on_remove: Some(on_removal::<W>),
        on_message: Some(on_message::<W>),
        ..ActorInfo::default()
    }
}

/// The kinds of the module with the actor id each is registered under.
pub fn warp_silo_kinds<W: WarpSiloBounds>() -> Vec<(ActorId, KindEntry<W>)> {
    vec![(
        WARP_SILO,
        KindEntry {
            data: kind_data(OVERLAY, DESCRIPTOR),
            info: silo_info::<W>,
        },
    )]
}

/// The silo's number: the kind's own value.
fn silo_number<W: ActorWorld>(world: &W, actor: ActorIndex) -> i32 {
    world.actors().get(actor).ids.kind_value() as i32
}

/// The state of the actor.
fn state_of<W: ActorWorld>(world: &W, actor: ActorIndex) -> u32 {
    world.actors().get(actor).territory.kind_state()
}

/// A destination of the silo that is chosen (indexed by the silo).
///
/// # Panics
///
/// If the table has no such silo.
fn destination<W: WarpSiloBounds>(world: &W, silo: i32) -> SiloDestination {
    *usize::try_from(silo)
        .ok()
        .and_then(|index| {
            world
                .content()
                .interactables
                .warp_silo
                .destinations
                .get(index)
        })
        .expect("warp silo: no destination")
}

/// Says a dialog once: the first time (the latch is the actor's talk latch), the dialog is
/// started with the options and the silo's voice.
#[doc(alias = "func_80800104_chsilo")]
pub fn say_once<W: WarpSiloBounds>(world: &mut W, actor: ActorIndex, text: u32, options: u32) {
    if !world.actors().get(actor).behaviour.talk_latched() {
        let this = world.actors().get(actor);
        let (marker, position) = (this.marker, this.position);
        world.start_dialog(marker, text, options | SAY_OPTIONS, Some(&position), VOICE);
        world
            .actors_mut()
            .get_mut(actor)
            .behaviour
            .set_talk_latched(true);
    }
}

/// Whether a silo is open and is not this one.
#[doc(alias = "func_8080015C_chsilo")]
pub fn is_open_elsewhere<W: WarpSiloBounds>(world: &mut W, actor: ActorIndex, silo: i32) -> bool {
    if silo == silo_number(world, actor) {
        return false;
    }
    world.flag_is_set(GameFlag((SILO_FLAGS + silo.cast_unsigned()) as u16))
}

/// How many silos other than this one are open.
#[doc(alias = "func_808001A8_chsilo")]
pub fn open_count<W: WarpSiloBounds>(world: &mut W, actor: ActorIndex) -> i32 {
    let mut count = 0;
    for silo in FIRST_SILO..=LAST_SILO {
        if is_open_elsewhere(world, actor, silo) {
            count += 1;
        }
    }
    count
}

/// The menu's title portrait.
#[doc(alias = "func_80800210_chsilo")]
pub fn set_menu_title<W: WarpSiloBounds>(world: &mut W, menu: OptionMenuAt) {
    world.set_menu_title_portrait(menu, TITLE_PORTRAIT);
}

/// The menu's options: for each open silo its text (the silo's number plus 9) and the portrait
/// of its destination.
#[doc(alias = "func_80800238_chsilo")]
pub fn fill_options<W: WarpSiloBounds>(world: &mut W, actor: ActorIndex, menu: OptionMenuAt) {
    let mut item = 0;
    for silo in FIRST_SILO..=LAST_SILO {
        if is_open_elsewhere(world, actor, silo) {
            world.set_menu_option_text(menu, item, silo as i16 + 9);
            let portrait = destination(world, silo).portrait;
            world.set_menu_option_portrait(menu, item, Portrait(portrait));
            item += 1;
        }
    }
}

/// Takes the silo a menu item stands for (the items are the open silos in order) as the chosen
/// one: it is kept in the actor's timer. An item that no silo matches leaves the timer.
#[doc(alias = "func_808002E8_chsilo")]
pub fn choose<W: WarpSiloBounds>(world: &mut W, actor: ActorIndex, item: i32) {
    let mut counted = 0;
    for silo in FIRST_SILO..=LAST_SILO {
        if is_open_elsewhere(world, actor, silo) {
            if counted == item {
                world.actors_mut().get_mut(actor).timer = silo as f32;
                return;
            }
            counted += 1;
        }
    }
}

/// Throws the main player out of the silo, to the point the silo keeps.
#[doc(alias = "func_80800378_chsilo")]
pub fn throw_out<W: WarpSiloBounds>(world: &mut W, actor: ActorIndex) {
    let target = local::<W, WarpSilo>(world, actor).jump_target;
    world.main_player_throw_default(&target);
}

/// Pushes (`on`) or pops the control mask on the main player, once.
#[doc(alias = "func_80800398_chsilo")]
pub fn set_control_mask<W: WarpSiloBounds>(world: &mut W, actor: ActorIndex, on: bool) {
    let pushed = world.actors().get(actor).behaviour.kind_behaviour_bit_29();
    if on {
        if !pushed {
            let player = world.main_player();
            world.push_control_mask(player, PLAYER_MASK);
            world
                .actors_mut()
                .get_mut(actor)
                .behaviour
                .set_kind_behaviour_bit_29(true);
        }
    } else if pushed {
        let player = world.main_player();
        world.pop_control_mask(player);
        world
            .actors_mut()
            .get_mut(actor)
            .behaviour
            .set_kind_behaviour_bit_29(false);
    }
}

/// Holds (`on`) or releases the main player with the interrupts, once; whether the player
/// accepted the hold (a release always succeeds).
#[doc(alias = "func_80800420_chsilo")]
pub fn hold_player<W: WarpSiloBounds>(world: &mut W, actor: ActorIndex, on: bool) -> bool {
    let held = world.actors().get(actor).lifecycle.kind_latch_2();
    if on {
        if !held {
            let player = world.main_player();
            if world.send_interrupt(player, HOLD_INTERRUPT) != InterruptReply::ACCEPTED {
                return false;
            }
            world
                .actors_mut()
                .get_mut(actor)
                .lifecycle
                .set_kind_latch_2(true);
        }
    } else if held {
        let player = world.main_player();
        world.send_interrupt(player, RELEASE_INTERRUPT);
        world
            .actors_mut()
            .get_mut(actor)
            .lifecycle
            .set_kind_latch_2(false);
    }
    true
}

/// Changes the silo's state: the old state's exit, the animation (which sets the state), then
/// the entry of the state the animation set.
#[doc(alias = "func_808004C0_chsilo")]
pub fn set_state<W: WarpSiloBounds>(world: &mut W, actor: ActorIndex, state: u32) {
    match state_of(world, actor) {
        WAITING => world.reset_activity_radius(actor, true),
        OPENING => {
            let silo = silo_number(world, actor);
            world.set_flag(GameFlag((SILO_FLAGS + silo.cast_unsigned()) as u16));
            let this = world.actors_mut().get_mut(actor);
            this.lifecycle.set_kind_latch(true);
            local_mut::<W, WarpSilo>(world, actor).cooldown = OPEN_SECONDS;
        }
        CLOSING => local_mut::<W, WarpSilo>(world, actor).cooldown = CLOSE_SECONDS,
        MENU => {
            world.destroy_option_menu(actor, MENU_BLOCK);
            world.set_main_player_control_lock(ControlLock::NONE);
            set_target_classes(world.framework_mut(), actor, DrawLayerMask(IDLE_CLASSES));
        }
        ARRIVING => {
            hold_player(world, actor, false);
        }
        RISING => {
            let player = world.main_player();
            world.set_player_dynamic_active(player, 1);
        }
        _ => {}
    }
    world.play_animation(actor, AnimationIndex(state));
    let position = world.actors().get(actor).position;
    match state_of(world, actor) {
        WAITING => world.reset_activity_radius(actor, false),
        OPENING | CLOSING => world.play_one_shot(actor, &position, SiloSound::Open),
        LOWERING => {
            let player = world.main_player();
            world.set_control_lock(player, ControlLock::LOCKED);
            world.set_player_dynamic_active(player, 0);
            set_control_mask(world, actor, true);
            let at = world.main_player_position();
            local_mut::<W, WarpSilo>(world, actor).player_target = at;
        }
        MENU => open_menu(world, actor),
        WARPING => {
            world.set_main_player_control_lock(ControlLock::LISTENING);
            world.play_one_shot(actor, &position, SiloSound::Open);
        }
        ARRIVING => {
            world.start_listed_transition(ARRIVAL_TRANSITION);
            hold_player(world, actor, true);
            set_control_mask(world, actor, true);
            lower_player_target(world, actor, &position);
            world.play_one_shot(actor, &position, SiloSound::Open);
        }
        RISING => {
            set_control_mask(world, actor, true);
            hold_player(world, actor, true);
            lower_player_target(world, actor, &position);
        }
        LEAVING => {
            set_control_mask(world, actor, false);
            let this = world.actors().get(actor);
            let below = this.position.y - THROWN_FROM;
            let state = local_mut::<W, WarpSilo>(world, actor);
            state.player_target.y = below;
            let target = state.player_target;
            world.main_player_move_to(&target);
            throw_out(world, actor);
        }
        _ => {}
    }
}

/// Puts the player below the silo's mouth (the held point is the silo's position, lowered) and
/// there.
fn lower_player_target<W: WarpSiloBounds>(world: &mut W, actor: ActorIndex, position: &Vec3) {
    let state = local_mut::<W, WarpSilo>(world, actor);
    state.player_target = *position;
    state.player_target.y -= LOWERED_BY;
    let target = state.player_target;
    world.main_player_move_to(&target);
}

/// The menu on entry of the menu state: made, filled with the silos that are open and started.
fn open_menu<W: WarpSiloBounds>(world: &mut W, actor: ActorIndex) {
    let count = open_count(world, actor);
    world.create_option_menu(
        actor,
        MENU_BLOCK,
        OptionHandler::MessageOwner,
        None,
        MENU_STRINGS,
    );
    let menu = world
        .option_menu_at(actor, MENU_BLOCK)
        .expect("warp silo: no menu in block 0");
    world.set_menu_visible_count(
        menu,
        if count > i32::from(MOST_BOXES) {
            MOST_BOXES
        } else {
            count as i16
        },
    );
    world.set_menu_option_count(menu, count as i16);
    world.set_menu_mode(menu, OptionMode::Pick);
    set_menu_title(world, menu);
    world.set_menu_title_cycle(menu, 0, TITLE_CYCLE.0, TITLE_CYCLE.1, TITLE_CYCLE.2);
    world.set_menu_box_layout(menu, BOX_X, BOX_Y, BOX_SPACING, BOX_SCALE, BOX_EXTENT);
    world.set_menu_open_delay(menu, OPEN_DELAY);
    world.start_menu(menu);
    set_target_classes(world.framework_mut(), actor, DrawLayerMask(MENU_CLASSES));
}

/// The silo's activation: it takes its number from its variant, finds the point the player is
/// thrown to (the prop that marks it, else a point beside the silo), and starts open and in the
/// arrival state if it is open and the player has just come through a silo, else waiting.
#[doc(alias = "func_8080087C_chsilo")]
pub fn on_activated<W: WarpSiloBounds>(world: &mut W, actor: ActorIndex) {
    let position = world.actors().get(actor).position;
    let prop = world.first_prop_with_id_near(JUMP_PROP, &position);
    let this = world.actors_mut().get_mut(actor);
    let variant = this.behaviour.placement_value().wrapping_sub(FIRST_VARIANT);
    this.ids.set_kind_value(variant);
    this.scale = 1.0;
    let yaw = this.rotation.y;
    let target = match prop {
        None => {
            let mut target = position;
            add_assign_xz_direction(&mut target, yaw + JUMP_SIDE, JUMP_DISTANCE);
            target
        }
        Some(prop) => world.prop_position(prop),
    };
    local_mut::<W, WarpSilo>(world, actor).jump_target = target;
    set_target_classes(world.framework_mut(), actor, DrawLayerMask(IDLE_CLASSES));
    let silo = silo_number(world, actor).cast_unsigned();
    if world.flag_is_set(GameFlag((SILO_FLAGS + silo) as u16)) {
        world
            .actors_mut()
            .get_mut(actor)
            .lifecycle
            .set_kind_latch(true);
        if world.replace_flag(ARRIVED_BY_SILO, 0) {
            let scale = world.actors().get(actor).scale;
            if world.framework().player_sense.player_within_cylinder(
                &position,
                truncate_to_i32(scale * MOUTH_RADIUS),
                truncate_to_i32(scale * MOUTH_TOP_BLOCKED),
                truncate_to_i32(scale * MOUTH_BOTTOM),
            ) {
                set_state(world, actor, ARRIVING);
                return;
            }
        }
    }
    set_state(world, actor, WAITING);
}

/// The removal: the menu is destroyed if the silo has one, and a silo in the warping state lets
/// go of the player's control mask.
#[doc(alias = "func_808009E8_chsilo")]
pub fn on_removal<W: WarpSiloBounds>(world: &mut W, actor: ActorIndex) {
    if world.option_menu_at(actor, MENU_BLOCK).is_some() {
        world.destroy_option_menu(actor, MENU_BLOCK);
    }
    if state_of(world, actor) == WARPING {
        set_control_mask(world, actor, false);
    }
}

/// The silo's reaction to the player's approach (as Banjo-Kazooie, within 500, with the wait
/// over): the first silo's text and the opening; without the approach, or when the wait is
/// not over, the silo closes, or the wait runs down.
#[doc(alias = "func_80800A40_chsilo")]
pub fn approach<W: WarpSiloBounds>(world: &mut W, actor: ActorIndex) {
    let banjo_kazooie = world.main_has_transformation_in(BANJO_KAZOOIE);
    let position = world.actors().get(actor).position;
    let cooldown = local::<W, WarpSilo>(world, actor).cooldown;
    if world
        .framework()
        .player_sense
        .player_within(&position, APPROACH_RADIUS)
        && banjo_kazooie
        && cooldown <= 0.0
    {
        if !matches!(state_of(world, actor), OPENING | OPEN | BLOCKED) {
            if !world.replace_flag(FIRST_SILO_EXPLAINED, 1) {
                say_once(world, actor, FIRST_TEXT, FIRST_TEXT_OPTIONS);
            }
            if silo_number(world, actor) != 0 {
                set_state(world, actor, OPENING);
            }
        }
    } else if cooldown <= 0.0 || !banjo_kazooie {
        if !matches!(state_of(world, actor), WAITING | CLOSING) {
            set_state(world, actor, CLOSING);
        }
    } else {
        let delta = world.frame_time().delta();
        local_mut::<W, WarpSilo>(world, actor).cooldown -= delta;
    }
}

/// A frame of the silo, by its state (a silo without a number does nothing). Then a clockwork
/// Kazooie within reach of the silo is squashed by an interrupt.
#[doc(alias = "func_80800B80_chsilo")]
pub fn update<W: WarpSiloBounds>(world: &mut W, actor: ActorIndex) {
    let delta = world.frame_time().delta();
    if silo_number(world, actor) == 0 {
        return;
    }
    let this = world.actors().get(actor);
    let (position, scale) = (this.position, this.scale);
    match state_of(world, actor) {
        WAITING => {
            world.push_main_player_out_of_sphere(
                &position,
                scale * PUSH_HEIGHT,
                scale * PUSH_RADIUS,
            );
            approach(world, actor);
        }
        OPENING => {
            world.push_main_player_out_of_sphere(
                &position,
                scale * PUSH_HEIGHT,
                scale * PUSH_RADIUS,
            );
            if world.animation_is_stopped(actor) {
                set_state(world, actor, OPEN);
            }
        }
        OPEN => update_open(world, actor, &position, scale),
        LOWERING => {
            let state = local_mut::<W, WarpSilo>(world, actor);
            state.player_target.x += (position.x - state.player_target.x) * GUIDE_SHARE;
            state.player_target.z += (position.z - state.player_target.z) * GUIDE_SHARE;
            if state.player_target.y < position.y - LOWERED_BY {
                world.play_one_shot(actor, &position, SiloSound::Landing);
                set_state(world, actor, MENU);
            } else {
                state.player_target.y -= LOWERING_SPEED * delta;
                let target = state.player_target;
                world.main_player_move_to(&target);
                world.update_loop_sound(actor, &position, true, SiloSound::Way);
            }
        }
        MENU => {
            let menu = world
                .option_menu_at(actor, MENU_BLOCK)
                .expect("warp silo: no menu in block 0");
            world.update_option_menu(menu);
        }
        RISING => {
            let state = local_mut::<W, WarpSilo>(world, actor);
            if position.y < state.player_target.y {
                set_control_mask(world, actor, false);
                hold_player(world, actor, false);
                world.play_one_shot(actor, &position, SiloSound::Landing);
                throw_out(world, actor);
                set_state(world, actor, BLOCKED);
            } else {
                state.player_target.y += LOWERING_SPEED * delta;
                let target = state.player_target;
                world.main_player_move_to(&target);
                world.update_loop_sound(actor, &position, true, SiloSound::Way);
            }
        }
        WARPING => {
            if world.animation_is_stopped(actor) {
                warp(world, actor);
            }
        }
        CLOSING => {
            world.push_main_player_out_of_sphere(
                &position,
                scale * PUSH_HEIGHT,
                scale * PUSH_RADIUS,
            );
            approach(world, actor);
            if world.animation_is_stopped(actor) {
                set_state(world, actor, WAITING);
            }
        }
        ARRIVING if world.has_passed(actor, ARRIVAL_TIME) => set_state(world, actor, LEAVING),
        LEAVING
            if !world.framework().player_sense.player_within(
                &position,
                truncate_to_i32(scale * LEAVE_RADIUS).cast_unsigned(),
            ) =>
        {
            set_state(world, actor, OPEN);
        }
        BLOCKED
            if !world.framework().player_sense.player_within_cylinder(
                &position,
                truncate_to_i32(scale * MOUTH_RADIUS),
                truncate_to_i32(scale * MOUTH_TOP_BLOCKED),
                truncate_to_i32(scale * MOUTH_BOTTOM),
            ) =>
        {
            set_state(world, actor, OPEN);
        }
        _ => {}
    }
    let squash = world.main_has_transformation_in(CLOCKWORK_KAZOOIE);
    if squash
        && world.framework().player_sense.player_within(
            &position,
            truncate_to_i32(scale * SQUASH_RADIUS).cast_unsigned(),
        )
    {
        world.main_player_send_interrupt(SQUASH_INTERRUPT);
    }
}

/// The open silo's frame: the player in its mouth, able to talk, is let in when another silo is
/// open, else told so and thrown out; the player elsewhere makes the silo approach.
fn update_open<W: WarpSiloBounds>(world: &mut W, actor: ActorIndex, position: &Vec3, scale: f32) {
    if world.framework().player_sense.player_within_cylinder(
        position,
        truncate_to_i32(scale * MOUTH_RADIUS),
        truncate_to_i32(scale * MOUTH_TOP_OPEN),
        truncate_to_i32(scale * MOUTH_BOTTOM),
    ) && world.main_player_can_talk(BANJO_KAZOOIE, 0)
    {
        if open_count(world, actor) > 0 {
            if hold_player(world, actor, true) {
                set_state(world, actor, LOWERING);
            }
        } else {
            say_once(world, actor, ALONE_TEXT, 0);
            throw_out(world, actor);
            set_state(world, actor, BLOCKED);
        }
    } else {
        approach(world, actor);
    }
}

/// The warp of the chosen silo: the arrival's flag, the warp's transition and the destination
/// (the silo the timer holds).
fn warp<W: WarpSiloBounds>(world: &mut W, actor: ActorIndex) {
    world.set_flag(ARRIVED_BY_SILO);
    world.set_listed_warp_transition(WARP_TRANSITION, WARP_ENTRY);
    let chosen = truncate_to_i32(world.actors().get(actor).timer);
    let destination = destination(world, chosen);
    let map = hidden_map(world, destination.map_code);
    world.warp_to(MapId(map as u16), i32::from(destination.exit));
}

/// The silo's messages: a shot opens it, the pre-draw shows its mouth open or shut, the
/// activation sets it up, an event of its menu chooses a silo or lifts the player out, the end of
/// a dialog lets it talk again.
#[doc(alias = "func_80801080_chsilo")]
pub fn on_message<W: WarpSiloBounds>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    argument: i32,
) -> i32 {
    match message {
        Message::SHOT => {
            if silo_number(world, actor) != 0 {
                set_state(world, actor, OPENING);
            }
        }
        Message::PRE_DRAW => {
            world.standard_pre_draw(actor);
            let open = world.actors().get(actor).lifecycle.kind_latch();
            world.set_part_selector(PART, if open { PART_OPEN } else { PART_SHUT });
        }
        Message::ACTIVATED => on_activated(world, actor),
        Message::OPTION_EVENT => {
            let menu = world.reply_menu();
            let call = OptionCall::of(argument);
            match call.event {
                Some(OptionEvent::Chosen) => {
                    choose(world, actor, i32::from(call.item));
                    set_state(world, actor, WARPING);
                }
                Some(OptionEvent::Opened) => fill_options(world, actor, menu),
                Some(OptionEvent::Cancelled) => set_state(world, actor, RISING),
                _ => {}
            }
        }
        Message::DIALOG_ENDED => world
            .actors_mut()
            .get_mut(actor)
            .behaviour
            .set_talk_latched(false),
        _ => return 0,
    }
    1
}

/// The silo's draw: in the menu layer the menu, otherwise the model.
#[doc(alias = "func_808011C8_chsilo")]
pub fn draw<W: WarpSiloBounds>(world: &mut W, actor: ActorIndex, list: &mut DisplayList) {
    if world.current_draw_layer() == MENU_LAYER {
        if let Some(menu) = world.option_menu_at(actor, MENU_BLOCK) {
            world.draw_option_menu(menu, list);
        }
    } else {
        world.draw_with_list(actor, list);
    }
}
