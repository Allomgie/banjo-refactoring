//! The dumbwaiter lift of Grunty Industries (TU `ch/dumbwaiterlift.c`, overlay
//! `chdumbwaiterlift`, 17 functions): a lift between the factory's five floors that only the
//! washing machine may use. Anyone else hears Mr. Tannoy refuse; the washing machine gets a menu
//! of the other floors, and the lift sinks or rises 150 units and warps to the chosen floor's map,
//! where that floor's lift rises or sinks into place with the player.
//!
//! | Original | Rust |
//! |---|---|
//! | `chdumbwaiterlift_entrypoint_0` | [`dumbwaiter_lift_info`] |
//! | `func_8080000C_chdumbwaiterlift` | [`first_update`] |
//! | `func_80800044_chdumbwaiterlift` | [`update`] |
//! | `func_80800268_chdumbwaiterlift` | [`on_remove`] |
//! | `func_808002C0_chdumbwaiterlift` | [`on_message`] |
//! | `func_8080035C_chdumbwaiterlift` | [`draw`] |
//! | `func_808003C4_chdumbwaiterlift` | [`arrive`] |
//! | `func_808004E8_chdumbwaiterlift` | [`style_menu`] |
//! | `func_80800560_chdumbwaiterlift` | [`fill_menu`] |
//! | `func_80800608_chdumbwaiterlift` | [`on_menu_event`] |
//! | `func_80800770_chdumbwaiterlift` | [`wait_for_player`] |
//! | `func_80800804_chdumbwaiterlift` | [`open_menu`] |
//! | `func_808008B4_chdumbwaiterlift` | [`current_floor`] |
//! | `func_8080094C_chdumbwaiterlift` | [`take_origin_floor`] |
//! | `func_808009B8_chdumbwaiterlift` | [`floor_of_selection`] |
//! | `func_80800A8C_chdumbwaiterlift` | [`take_camera`] |
//! | `func_80800B40_chdumbwaiterlift` | [`release_camera`] |
//!
//! The states: 1 waits for the player, 2 arrives (three seconds, from the start point to the end
//! point), 3 opens the menu, 4 runs the menu, 5 closes it, 6 departs (three seconds, then the
//! warp), 7 a talk runs.
//!
//! # Equivalence decisions
//!
//! - **\[D\] The services.** One method per callee whose port item's bound lies outside
//!   `ActorWorld` ([`DumbwaiterServices`]); the tannoy's chime is called directly (D-W5-54,
//!   D-W5-20: the bound carries [`TannoyWorld`]). `reset_activity_radius` stays a service
//!   (D-W5-52: with `false` the original reads the kind's descriptor).
//! - **\[O6\] A floor or none.** The three searches of the floor table return `Option<usize>` for
//!   the original's −1. Where the original compares −1 with the current floor ("is the
//!   destination below"), `None` counts as below, as −1 does.
//! - **\[O5\] A map that is no floor** makes the original index its table with −1 (or the kind
//!   value 0x1FF): the port panics there ([`DumbwaiterData::floor`]).
//! - **\[D\] The dialog without a camera target.** The original passes a null point to
//!   `_subaddiedialog_entrypoint_11`; the service takes `Option<&Vec3>` as the warp pads' does.

use super::kind_data;
use super::warp_pad::shared::OptionCall;
use crate::kind::{ActorInfo, KindEntry, KindState, local, local_mut};
use crate::state::ContentWorld;
use crate::world::environments::grunty_industries::tannoy::{self, TannoyWorld};
use bt_core::math::geometry::lerp;
use bt_core::math::scalar::remap_clamped;
use bt_core::math::vec3::Vec3;
use bt_game_core::actors::framework::ActorIndex;
use bt_game_core::actors::framework::animation::playback::AnimationIndex;
use bt_game_core::actors::framework::draw::DrawHook;
use bt_game_core::actors::framework::draw::set_target_classes;
use bt_game_core::actors::framework::kind::{ActorHook, ActorId, KindDataRef, MessageHook};
use bt_game_core::actors::framework::kit::audio::SoundDesc;
use bt_game_core::actors::framework::kit::talk::TalkClasses;
use bt_game_core::actors::framework::markers::MarkerId;
use bt_game_core::actors::framework::messages::Message;
use bt_game_core::actors::framework::world::ActorWorld;
use bt_game_core::actors::player::{PlayerSlot, TransformationMask};
use bt_game_core::subsystems::camera::pod::{PodCameraKind, PodFlags, PodOwner};
use bt_game_core::subsystems::dialog::Portrait;
use bt_game_core::subsystems::progress::GameFlag;
use bt_game_core::subsystems::ui::option_menu::{
    OptionEvent, OptionHandler, OptionMenuAt, OptionMode,
};
use bt_game_core::world::manager::MapId;
use bt_game_core::world::scene::DrawLayerMask;
use bt_render::gfx::display_list::DisplayList;

/// The overlay `chdumbwaiterlift`'s place in the overlay table.
pub const OVERLAY: u16 = 306;
/// Where the descriptor lies: `D_80800BE8_chdumbwaiterlift`.
pub const DUMBWAITER_LIFT_DATA: KindDataRef = kind_data(OVERLAY, 0x8080_0BE8);
/// The actor id of the lift.
pub const DUMBWAITER_LIFT: ActorId = ActorId(0x3E0);

/// The lift's states (the animations it starts are numbered like them).
pub const WAITING: AnimationIndex = AnimationIndex(1);
pub const ARRIVING: AnimationIndex = AnimationIndex(2);
pub const OPENING_MENU: AnimationIndex = AnimationIndex(3);
pub const IN_MENU: AnimationIndex = AnimationIndex(4);
pub const CLOSING_MENU: AnimationIndex = AnimationIndex(5);
pub const DEPARTING: AnimationIndex = AnimationIndex(6);
pub const TALKING: AnimationIndex = AnimationIndex(7);

/// The number of floors in the table.
pub const FLOORS: usize = 5;
/// The seconds of a ride, and how far the lift sinks or rises in one.
const RIDE_SECONDS: f32 = 3.0;
const RIDE_HEIGHT: f32 = 150.0;
/// The kind value that stands for "no floor" (the original's −1 in nine bits).
const NO_FLOOR: u32 = 0x1FF;

/// The data block that holds the menu.
const MENU_BLOCK: i16 = 0;
/// The menu's strings, the boxes it shows and its options.
const MENU_STRINGS: i16 = 0x184E;
const MENU_BOXES: i16 = 4;
/// The menu's title: its text, the first and the last of the cycle, the seconds each stays, and
/// its portrait.
const TITLE_TEXT: i16 = 0;
const TITLE_FIRST: i16 = 1;
const TITLE_LAST: i16 = 4;
const TITLE_SECONDS: f32 = 4.0;
const TITLE_PORTRAIT: Portrait = Portrait(0xA3);
/// The options' boxes: where the first lies, the spacing, the scale and the open extent.
const BOX_X: i32 = 0x41;
const BOX_Y: i32 = 0x22;
const BOX_SPACING: i32 = 0x20;
const BOX_SCALE: f32 = 0.8;
const BOX_EXTENT: f32 = 1.0;
/// An option's text is its floor's number plus this.
const FLOOR_TEXT: i16 = 10;
/// The draw layer of the menu.
const MENU_LAYER: i32 = 3;
/// The draw layers the lift is a target of with the menu open, and otherwise.
const MENU_CLASSES: DrawLayerMask = DrawLayerMask(0xA);
const IDLE_CLASSES: DrawLayerMask = DrawLayerMask(2);

/// The talk: its range around the lift, and the classes.
const TALK_RANGE: i32 = 0x50;
const TALK_CLASSES: TalkClasses = TalkClasses(0);
/// The washing machine, the only form the lift takes.
const WASHING_MACHINE: TransformationMask = TransformationMask(0x40);
/// The tannoy's refusal: its text, options and voice.
const REFUSAL_TEXT: u32 = 0x133F;
const REFUSAL_OPTIONS: u32 = 0xF;
const REFUSAL_VOICE: i16 = 0xA3;

/// The player's state the arrival forces (held).
const HELD: i32 = 1;
/// The fixed camera of a ride.
const RIDE_CAMERA_FLAGS: PodFlags = PodFlags(0x2010);
/// The dialog camera: its owner, its flags, its kind, the participant turned and the shot.
const DIALOG_OWNER: PodOwner = PodOwner(0x1B);
const DIALOG_FLAGS: PodFlags = PodFlags(0x10);
const DIALOG_CAMERA: PodCameraKind = PodCameraKind(1);
const DIALOG_PARTICIPANT: i32 = 1;
const DIALOG_SHOT: i32 = 5;
const DIALOG_SHOT_VARIANT: i32 = 0;

/// A row of the floor table (`D_80800BC0_chdumbwaiterlift`, 8 bytes, ROM content).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DumbwaiterFloor {
    /// The floor's map (+0).
    pub map: MapId,
    /// The entrance of the map the lift arrives by (+2).
    pub entrance: i16,
    /// The flag a departure from this floor sets, so that the next floor's lift knows where it
    /// came from (+4).
    pub flag: GameFlag,
    /// The camera node of a ride from this floor (+6).
    pub camera_node: u8,
    /// The portrait of the floor's option (+7).
    pub portrait: u8,
}

/// The lift's ROM content: the floor table and the two sounds (`D_80800BC0_chdumbwaiterlift`,
/// `D_80800C30_chdumbwaiterlift`, `D_80800C40_chdumbwaiterlift`). Left unloaded (default) until
/// the world loads it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct DumbwaiterData {
    /// The five floors.
    pub floors: [DumbwaiterFloor; FLOORS],
    /// The loop sound of a ride (`D_80800C30`).
    pub ride_sound: SoundDesc,
    /// The sound of the arrival (`D_80800C40`).
    pub arrival_sound: SoundDesc,
}

impl DumbwaiterData {
    /// A row of the floor table.
    ///
    /// # Panics
    ///
    /// If `index` is no floor (`None`, or past the table): the original reads past its table
    /// there (O5).
    #[must_use]
    pub fn floor(&self, index: Option<usize>) -> DumbwaiterFloor {
        index
            .and_then(|index| self.floors.get(index))
            .copied()
            .expect("dumbwaiter lift: no floor of the lift")
    }
}

/// The lift's local block: where a ride ends (words 0 to 2) and where it starts (words 4 to 6).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DumbwaiterState {
    /// The end of the ride.
    pub end: Vec3,
    /// The start of the ride.
    pub start: Vec3,
}

impl KindState for DumbwaiterState {}

/// What the lift asks of the world besides the actors and the tannoy: one method per callee
/// whose port item's bound lies outside `ActorWorld` (rule 19a). Each takes the signature of the
/// port item; its doc names the original, the port item and its bound.
pub trait DumbwaiterServices {
    /// `func_800D9078`: counts a timer down by the frame's time; whether it ran out
    /// (`FrameTime::step_timer`; state of the engine, `EngineWorld`).
    fn step_timer(&mut self, timer: &mut f32) -> bool;
    /// `func_800DA298`: whether a progress flag is set (`Progress::get`; `ProgressWorld`).
    fn progress_flag(&mut self, flag: GameFlag) -> bool;
    /// `func_800DA544`: sets a progress flag (`Progress::set`; `ProgressWorld`).
    fn set_progress_flag(&mut self, flag: GameFlag);
    /// `func_800DA524`: clears a progress flag (`Progress::clear`; `ProgressWorld`).
    fn clear_progress_flag(&mut self, flag: GameFlag);
    /// `func_800EA05C`: the current map (`WorldManager::current_map`; `ManagerWorld`).
    fn current_map(&mut self) -> MapId;
    /// `func_800EA090`: the entrance the map was entered by (`WorldManager::map_entrance`;
    /// `ManagerWorld`).
    fn map_entrance(&mut self) -> i16;
    /// `func_80101FDC`: starts an animation of the actor, which is its state
    /// (`animation::playback::start_animation`; `AnimationWorld + EngineWorld`).
    fn start_animation(&mut self, actor: ActorIndex, index: AnimationIndex);
    /// `_subaddieDll_entrypoint_4`: resets the actor's activity radius to its kind's (`false`) or
    /// to everywhere (`true`) (`kit::util::reset_activity_radius`; `ActorWorld`, a service by
    /// D-W5-52: with `false` it reads the kind's descriptor).
    fn reset_activity_radius(&mut self, actor: ActorIndex, everywhere: bool);
    /// `_subaddieaudioquick_entrypoint_2`: plays a one-shot sound of the actor
    /// (`kit::audio::play_one_shot`; `ActorWorld + SoundWorld`).
    fn play_one_shot(&mut self, actor: ActorIndex, position: Option<&Vec3>, sound: SoundDesc);
    /// `_subaddieaudioloop_entrypoint_4`: starts, keeps or stops the actor's loop sound
    /// (`kit::audio::update_loop_sound`; `ActorWorld + SoundWorld`).
    fn update_loop_sound(
        &mut self,
        actor: ActorIndex,
        position: &Vec3,
        enable: bool,
        sound: SoundDesc,
    ) -> bool;
    /// `func_800F54E4`: the main player (`Roster::main`; `PartyWorld`).
    fn main_player(&mut self) -> PlayerSlot;
    /// `func_800F608C`: forces a player's state (`state_machine::requests::force_state`;
    /// `SendBounds`).
    fn force_state(&mut self, player: PlayerSlot, way: i32);
    /// `func_800F8294`: places a player at a point (`lifecycle::place`; `PlayersState +
    /// LifecycleWorld + CameraWorld`).
    fn place_player(&mut self, player: PlayerSlot, position: &Vec3);
    /// `func_800F832C`: sets a player's rotation (`PlayerLifecycle::set_rotation`; `PlayersState`).
    fn set_player_rotation(&mut self, player: PlayerSlot, rotation: &Vec3);
    /// `func_800F8418`: makes a player's next move lead to a point (`PlayerLifecycle::move_to`;
    /// `PlayersState`).
    fn move_player_to(&mut self, player: PlayerSlot, target: &Vec3);
    /// `func_800F8444`: sets the rotation a player turns to (`api::actions::set_ideal_rotation`;
    /// `PlayersState`).
    fn set_ideal_rotation(&mut self, player: PlayerSlot, rotation: &Vec3);
    /// `func_80090178`: whether the main player is one of the forms of a mask
    /// (`main_player_has_transformation_in`; `PlayersState`).
    fn main_player_has_transformation_in(&mut self, transformations: TransformationMask) -> bool;
    /// `_subaddiedialog_entrypoint_4`: the talk button's word when the player may talk at a point
    /// (`kit::talk::talk_button`; `ActorWorld + PlayerWorld + PartyWorld + EngineWorld`).
    fn talk_button(&mut self, point: Option<&Vec3>, range: i32, classes: TalkClasses) -> i32;
    /// `_subaddiedialog_entrypoint_11`: starts a dialog spoken by a marker, with the camera
    /// looking at a point (none: no target); the last argument is the voice; the dialog system's
    /// answer (`kit::talk::start_dialog`; `DialogWorld`).
    fn start_dialog(
        &mut self,
        owner: Option<MarkerId>,
        dialog: u32,
        options: u32,
        camera_target: Option<&Vec3>,
        voice: i16,
    ) -> u32;
    /// `_capod_entrypoint_2`: puts the main camera into a pod (`pod::main_enter_pod`;
    /// `PodWorld`).
    fn main_enter_pod(
        &mut self,
        target: Option<MarkerId>,
        owner: PodOwner,
        flags: PodFlags,
    ) -> bool;
    /// `_capod_entrypoint_3`: takes the main camera out of its pod (`pod::main_leave_pod`;
    /// `PodWorld`).
    fn main_leave_pod(&mut self, keep_view: bool) -> i32;
    /// `_capod_entrypoint_7`: the pod's dialog shot (`pod::main_set_dialog_shot`; `PodWorld`).
    fn main_set_dialog_shot(&mut self, shot: i32, variant: i32);
    /// `_capod_entrypoint_8`: the pod's camera kind (`pod::main_set_pod_camera_kind`;
    /// `PodWorld`).
    fn main_set_pod_camera_kind(&mut self, kind: PodCameraKind);
    /// `_capod_entrypoint_11`: the rotation of a dialog's participant
    /// (`pod::main_set_dialog_participant_rotation`; `PodWorld`).
    fn main_set_dialog_participant_rotation(&mut self, participant: i32, rotation: &Vec3);
    /// `_capod_entrypoint_21`: the main camera's pod with a fixed camera at a node
    /// (`pod::main_enter_pod_with_fixed_camera`; `PodWorld`).
    fn main_enter_pod_with_fixed_camera(
        &mut self,
        track: Option<MarkerId>,
        target: Option<MarkerId>,
        node: i32,
        flags: PodFlags,
    ) -> bool;
    /// `_capod_entrypoint_22`: releases the main camera's pod (`pod::main_release_pod`;
    /// `PodWorld`; the original passes no argument, read as `false`).
    fn main_release_pod(&mut self, keep_view: bool) -> i32;
    /// `_gcdialogcamera_entrypoint_8`: puts the dialog camera at the player
    /// (`dialog::camera::place_at_player`; `DialogCameraBounds`).
    fn place_at_player(&mut self);
    /// `func_800C53EC`: starts the letterbox closing (`PodServices::start_letterbox_closing`;
    /// `PodWorld`).
    fn start_letterbox_closing(&mut self, pane: i32, speed: i32);
    /// `_gcgoto_entrypoint_1`: warps to a map through an entrance (`goto::warp_to`;
    /// `GotoServices`).
    fn warp_to(&mut self, map: MapId, entrance: i32);
    /// `func_800EB854`: the draw layer being drawn (`DrawLists::current_draw_layer`;
    /// `SceneWorld`).
    fn current_draw_layer(&mut self) -> i32;
    /// `func_80101870`: the standard draw of an actor (`model_draw::set_standard_draw`;
    /// `DrawWorld + ManagerWorld`).
    fn standard_draw(&mut self, actor: ActorIndex, list: &mut DisplayList);
    /// `_gcnewoption_entrypoint_4`: makes the option menu in a block of an actor
    /// (`option_menu::create_option_menu`; `OptionMenuBounds`).
    fn create_option_menu(
        &mut self,
        owner: ActorIndex,
        block: i16,
        handler: OptionHandler,
        inner: Option<OptionHandler>,
        strings: i16,
    );
    /// `_gcnewoption_entrypoint_6`: destroys the menu in a block of an actor
    /// (`option_menu::destroy_option_menu`; `OptionMenuBounds`).
    fn destroy_option_menu(&mut self, owner: ActorIndex, block: i16);
    /// `func_80100094`: the place of the menu in a block of an actor, `None` for no block
    /// (`OptionMenuServices::locate_option_menu`; `OptionMenuBounds`).
    fn option_menu_at(&mut self, owner: ActorIndex, block: i16) -> Option<OptionMenuAt>;
    /// `func_80101080`: the menu the message 0x20 replies with (`MessageReplies::pointer`; the
    /// reply register holds a marker or a table, never a menu: the place comes from the menu's
    /// own record).
    fn reply_menu(&mut self) -> OptionMenuAt;
    /// `_gcnewoption_entrypoint_0`: a frame of an option menu (`option_menu::update_option_menu`;
    /// `OptionMenuBounds`).
    fn update_option_menu(&mut self, at: OptionMenuAt);
    /// `_gcnewoption_entrypoint_1`: draws an option menu (`option_menu::draw_option_menu`;
    /// `OptionMenuBounds + ZoomboxDrawWorld`).
    fn draw_option_menu(&mut self, at: OptionMenuAt, list: &mut DisplayList);
    /// `_gcnewoption_entrypoint_8`: the number of boxes the menu shows
    /// (`OptionMenu::set_visible_count`; the menu's record, reached through the world's menus).
    fn set_menu_visible_count(&mut self, at: OptionMenuAt, count: i16);
    /// `_gcnewoption_entrypoint_9`: the number of options (`OptionMenu::set_option_count`).
    fn set_menu_option_count(&mut self, at: OptionMenuAt, count: i16);
    /// `_gcnewoption_entrypoint_10`: the menu's mode (`OptionMenu::set_mode`).
    fn set_menu_mode(&mut self, at: OptionMenuAt, mode: OptionMode);
    /// `_gcnewoption_entrypoint_11`: starts the menu (`OptionMenu::start`).
    fn start_menu(&mut self, at: OptionMenuAt);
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
    /// `_gcnewoption_entrypoint_32`: the title's portrait (`option_menu::set_title_portrait`;
    /// `OptionMenuBounds`).
    fn set_menu_title_portrait(&mut self, at: OptionMenuAt, portrait: Portrait);
    /// `_gcnewoption_entrypoint_12`: an option's text (`OptionMenu::set_option_text`).
    fn set_menu_option_text(&mut self, at: OptionMenuAt, index: usize, text: i16);
    /// `_gcnewoption_entrypoint_21`: switches an option off (`OptionMenu::set_off`).
    fn set_menu_option_off(&mut self, at: OptionMenuAt, index: usize);
    /// `_gcnewoption_entrypoint_31`: an option's portrait (`OptionMenu::set_option_portrait`).
    fn set_menu_option_portrait(&mut self, at: OptionMenuAt, index: usize, portrait: Portrait);
}

/// What the lift's functions need of the world.
pub trait DumbwaiterWorld: ActorWorld + ContentWorld + TannoyWorld + DumbwaiterServices {}

impl<W> DumbwaiterWorld for W where W: ActorWorld + ContentWorld + TannoyWorld + DumbwaiterServices {}

/// The descriptor of the lift (`chdumbwaiterlift_entrypoint_0`).
#[doc(alias = "chdumbwaiterlift_entrypoint_0")]
pub fn dumbwaiter_lift_info<W: DumbwaiterWorld>() -> ActorInfo<W> {
    ActorInfo {
        update: Some(update::<W> as ActorHook<W>),
        draw: Some(draw::<W> as DrawHook<W>),
        on_remove: Some(on_remove::<W> as ActorHook<W>),
        first_update: Some(first_update::<W> as ActorHook<W>),
        on_message: Some(on_message::<W> as MessageHook<W>),
        ..ActorInfo::default()
    }
}

/// The kind's entry for the registry, with the actor id it is registered under.
pub fn dumbwaiter_lift_kinds<W: DumbwaiterWorld>() -> Vec<(ActorId, KindEntry<W>)> {
    vec![(
        DUMBWAITER_LIFT,
        KindEntry {
            data: DUMBWAITER_LIFT_DATA,
            info: dumbwaiter_lift_info::<W>,
        },
    )]
}

/// The actor's state.
fn state_of<W: ActorWorld>(world: &W, actor: ActorIndex) -> AnimationIndex {
    AnimationIndex(world.actors().get(actor).territory.kind_state())
}

/// The actor's marker (the original passes the marker word as it is).
fn marker_of<W: ActorWorld>(world: &W, actor: ActorIndex) -> Option<MarkerId> {
    world.actors().get(actor).marker
}

/// A row of the floor table (see [`DumbwaiterData::floor`]).
fn floor<W: DumbwaiterWorld>(world: &W, index: Option<usize>) -> DumbwaiterFloor {
    world.content().interactables.dumbwaiter_lift.floor(index)
}

/// The menu in the lift's block.
///
/// # Panics
///
/// If the lift has no menu (the original passes the null block on).
fn menu_of<W: DumbwaiterWorld>(world: &mut W, actor: ActorIndex) -> OptionMenuAt {
    world
        .option_menu_at(actor, MENU_BLOCK)
        .expect("dumbwaiter lift: no menu in block 0")
}

/// Whether a ride to `destination` goes down from `current` (no destination counts as below, as
/// the original's −1).
fn goes_down(destination: Option<usize>, current: Option<usize>) -> bool {
    destination < current
}

/// The setup: the ride's start is where the lift stands; the lift is a target of the idle layers.
#[doc(alias = "func_8080000C_chdumbwaiterlift")]
pub fn first_update<W: DumbwaiterWorld>(world: &mut W, actor: ActorIndex) {
    let position = world.actors().get(actor).position;
    local_mut::<W, DumbwaiterState>(world, actor).start = position;
    set_target_classes(world.framework_mut(), actor, IDLE_CLASSES);
}

/// One step of a ride: the timer runs down and the lift moves from the start to the end;
/// whether the ride is over.
fn ride<W: DumbwaiterWorld>(world: &mut W, actor: ActorIndex) -> bool {
    let mut timer = world.actors().get(actor).timer;
    let done = world.step_timer(&mut timer);
    world.actors_mut().get_mut(actor).timer = timer;
    let state = local::<W, DumbwaiterState>(world, actor).clone();
    let t = remap_clamped(timer, 0.0, RIDE_SECONDS, 1.0, 0.0);
    lerp(
        &mut world.actors_mut().get_mut(actor).position,
        &state.start,
        &state.end,
        t,
    );
    done
}

/// A frame of the lift: the ride's loop sound, then the state's work.
#[doc(alias = "func_80800044_chdumbwaiterlift")]
pub fn update<W: DumbwaiterWorld>(world: &mut W, actor: ActorIndex) {
    let state = state_of(world, actor);
    let moving = state == ARRIVING || state == DEPARTING;
    if moving || world.actors().get(actor).loop_sound.is_some() {
        let position = world.actors().get(actor).position;
        let sound = world.content().interactables.dumbwaiter_lift.ride_sound;
        world.update_loop_sound(actor, &position, moving, sound);
    }
    match state {
        WAITING => wait_for_player(world, actor),
        ARRIVING if ride(world, actor) => {
            let position = world.actors().get(actor).position;
            let sound = world.content().interactables.dumbwaiter_lift.arrival_sound;
            world.play_one_shot(actor, Some(&position), sound);
            world.start_animation(actor, WAITING);
            world.reset_activity_radius(actor, false);
            world.main_release_pod(false);
        }
        OPENING_MENU => open_menu(world, actor),
        IN_MENU => {
            let menu = menu_of(world, actor);
            world.update_option_menu(menu);
        }
        CLOSING_MENU => {
            world.destroy_option_menu(actor, MENU_BLOCK);
            world.start_animation(actor, WAITING);
            set_target_classes(world.framework_mut(), actor, IDLE_CLASSES);
        }
        DEPARTING if ride(world, actor) => {
            let here = current_floor(world);
            let flag = floor(world, here).flag;
            world.set_progress_flag(flag);
            world.reset_activity_radius(actor, false);
            let destination = world.actors().get(actor).ids.kind_value() as usize;
            let destination = floor(world, Some(destination));
            world.warp_to(destination.map, i32::from(destination.entrance));
        }
        // Also a ride still under way.
        _ => {}
    }
}

/// The removal: a departing lift closes the letterbox, and the menu goes.
#[doc(alias = "func_80800268_chdumbwaiterlift")]
pub fn on_remove<W: DumbwaiterWorld>(world: &mut W, actor: ActorIndex) {
    if state_of(world, actor) == DEPARTING {
        world.start_letterbox_closing(0, 0);
    }
    if world.option_menu_at(actor, MENU_BLOCK).is_some() {
        world.destroy_option_menu(actor, MENU_BLOCK);
    }
}

/// The messages: a dialog's end releases the camera, the activation is the arrival, and the
/// menu's events go to [`on_menu_event`]; 1 for a message taken, 0 otherwise.
#[doc(alias = "func_808002C0_chdumbwaiterlift")]
pub fn on_message<W: DumbwaiterWorld>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    argument: i32,
) -> i32 {
    match message {
        Message::DIALOG_ENDED => {
            release_camera(world, actor);
            world.start_animation(actor, WAITING);
        }
        Message::ACTIVATED => arrive(world, actor),
        Message::OPTION_EVENT => {
            let menu = world.reply_menu();
            on_menu_event(world, actor, menu, OptionCall::of(argument));
        }
        _ => return 0,
    }
    1
}

/// The draw: in the menu's layer the menu while it runs, in the others the lift.
#[doc(alias = "func_8080035C_chdumbwaiterlift")]
pub fn draw<W: DumbwaiterWorld>(world: &mut W, actor: ActorIndex, list: &mut DisplayList) {
    if world.current_draw_layer() == MENU_LAYER {
        if state_of(world, actor) == IN_MENU {
            let menu = menu_of(world, actor);
            world.draw_option_menu(menu, list);
        }
    } else {
        world.standard_draw(actor, list);
    }
}

/// The activation: if the map was entered by this floor's entrance, the lift came from another
/// floor. It ends where it stands and starts 150 units below (or above, if it came from a lower
/// floor), with the player held on it under the floor's fixed camera.
#[doc(alias = "func_808003C4_chdumbwaiterlift")]
pub fn arrive<W: DumbwaiterWorld>(world: &mut W, actor: ActorIndex) {
    let player = world.main_player();
    let entrance = world.map_entrance();
    let here = current_floor(world);
    if entrance != floor(world, here).entrance {
        return;
    }
    let origin = take_origin_floor(world);
    let mut position = world.actors().get(actor).position;
    local_mut::<W, DumbwaiterState>(world, actor).end = position;
    position.y += if goes_down(origin, here) {
        -RIDE_HEIGHT
    } else {
        RIDE_HEIGHT
    };
    local_mut::<W, DumbwaiterState>(world, actor).start = position;
    let this = world.actors_mut().get_mut(actor);
    this.position = position;
    this.timer = RIDE_SECONDS;
    let rotation = this.rotation;
    world.start_animation(actor, ARRIVING);
    world.reset_activity_radius(actor, true);
    world.force_state(player, HELD);
    world.place_player(player, &position);
    world.set_player_rotation(player, &rotation);
    let node = floor(world, here).camera_node;
    let marker = marker_of(world, actor);
    world.main_enter_pod_with_fixed_camera(marker, None, i32::from(node), RIDE_CAMERA_FLAGS);
}

/// The menu's look: the title's text cycle, the boxes and the title's portrait.
#[doc(alias = "func_808004E8_chdumbwaiterlift")]
pub fn style_menu<W: DumbwaiterWorld>(world: &mut W, menu: OptionMenuAt) {
    world.set_menu_title_cycle(menu, TITLE_TEXT, TITLE_FIRST, TITLE_LAST, TITLE_SECONDS);
    world.set_menu_box_layout(menu, BOX_X, BOX_Y, BOX_SPACING, BOX_SCALE, BOX_EXTENT);
    world.set_menu_title_portrait(menu, TITLE_PORTRAIT);
}

/// The menu's options: every floor but the current map's, with its number's text and its
/// portrait, each switched off at first.
#[doc(alias = "func_80800560_chdumbwaiterlift")]
pub fn fill_menu<W: DumbwaiterWorld>(world: &mut W, menu: OptionMenuAt) {
    let floors = world.content().interactables.dumbwaiter_lift.floors;
    let mut item = 0;
    for (number, row) in (0..).zip(floors) {
        if world.current_map() != row.map {
            world.set_menu_option_text(menu, item, number + FLOOR_TEXT);
            world.set_menu_option_off(menu, item);
            world.set_menu_option_portrait(menu, item, Portrait(i16::from(row.portrait)));
            item += 1;
        }
    }
}

/// An event of the menu: its opening fills it, a cancel closes it, and a choice starts the
/// departure to the chosen floor (the lift sinks or rises 150 units, the player follows).
#[doc(alias = "func_80800608_chdumbwaiterlift")]
pub fn on_menu_event<W: DumbwaiterWorld>(
    world: &mut W,
    actor: ActorIndex,
    menu: OptionMenuAt,
    call: OptionCall,
) {
    match call.event {
        Some(OptionEvent::Opened) => fill_menu(world, menu),
        Some(OptionEvent::Cancelled) => {
            release_camera(world, actor);
            world.start_animation(actor, CLOSING_MENU);
        }
        Some(OptionEvent::Chosen) => {
            let destination = floor_of_selection(world, i32::from(call.item));
            let here = current_floor(world);
            let this = world.actors_mut().get_mut(actor);
            this.ids
                .set_kind_value(destination.map_or(NO_FLOOR, |floor| floor as u32));
            let position = this.position;
            let mut end = position;
            end.y += if goes_down(destination, here) {
                -RIDE_HEIGHT
            } else {
                RIDE_HEIGHT
            };
            this.timer = RIDE_SECONDS;
            let rotation = this.rotation;
            *local_mut::<W, DumbwaiterState>(world, actor) = DumbwaiterState {
                end,
                start: position,
            };
            world.start_animation(actor, DEPARTING);
            let player = world.main_player();
            world.move_player_to(player, &position);
            let player = world.main_player();
            world.set_ideal_rotation(player, &rotation);
            release_camera(world, actor);
            let node = floor(world, here).camera_node;
            let marker = marker_of(world, actor);
            world.main_enter_pod_with_fixed_camera(
                marker,
                None,
                i32::from(node),
                RIDE_CAMERA_FLAGS,
            );
            world.reset_activity_radius(actor, true);
        }
        _ => {}
    }
}

/// Waiting: when the player may talk at the lift, the washing machine gets the menu; anyone
/// else hears the tannoy's refusal.
#[doc(alias = "func_80800770_chdumbwaiterlift")]
pub fn wait_for_player<W: DumbwaiterWorld>(world: &mut W, actor: ActorIndex) {
    let position = world.actors().get(actor).position;
    if world.talk_button(Some(&position), TALK_RANGE, TALK_CLASSES) == 0 {
        return;
    }
    if world.main_player_has_transformation_in(WASHING_MACHINE) {
        world.start_animation(actor, OPENING_MENU);
    } else {
        tannoy::announce(world);
        take_camera(world, actor);
        let marker = marker_of(world, actor);
        world.start_dialog(marker, REFUSAL_TEXT, REFUSAL_OPTIONS, None, REFUSAL_VOICE);
        world.start_animation(actor, TALKING);
    }
}

/// Opens the menu in block 0: four boxes, the pick mode, the lift's look; the camera turns to
/// the player.
#[doc(alias = "func_80800804_chdumbwaiterlift")]
pub fn open_menu<W: DumbwaiterWorld>(world: &mut W, actor: ActorIndex) {
    world.create_option_menu(
        actor,
        MENU_BLOCK,
        OptionHandler::ForwardOthers,
        Some(OptionHandler::MessageOwner),
        MENU_STRINGS,
    );
    let menu = menu_of(world, actor);
    world.set_menu_visible_count(menu, MENU_BOXES);
    world.set_menu_option_count(menu, MENU_BOXES);
    world.set_menu_mode(menu, OptionMode::Pick);
    style_menu(world, menu);
    world.start_menu(menu);
    world.start_animation(actor, IN_MENU);
    take_camera(world, actor);
    set_target_classes(world.framework_mut(), actor, MENU_CLASSES);
}

/// The floor of the current map, `None` if the map is no floor.
#[doc(alias = "func_808008B4_chdumbwaiterlift")]
pub fn current_floor<W: DumbwaiterWorld>(world: &mut W) -> Option<usize> {
    let map = world.current_map();
    let floors = world.content().interactables.dumbwaiter_lift.floors;
    floors.iter().position(|row| row.map == map)
}

/// The floor the lift came from: the first floor whose flag is set, which is cleared; `None` if
/// no flag is set.
#[doc(alias = "func_8080094C_chdumbwaiterlift")]
pub fn take_origin_floor<W: DumbwaiterWorld>(world: &mut W) -> Option<usize> {
    let floors = world.content().interactables.dumbwaiter_lift.floors;
    for (index, row) in floors.iter().enumerate() {
        if world.progress_flag(row.flag) {
            world.clear_progress_flag(row.flag);
            return Some(index);
        }
    }
    None
}

/// The floor the menu's option `selection` stands for (the options are the floors other than
/// the current map's, in order); `None` beyond them.
#[doc(alias = "func_808009B8_chdumbwaiterlift")]
pub fn floor_of_selection<W: DumbwaiterWorld>(world: &mut W, selection: i32) -> Option<usize> {
    let map = world.current_map();
    let floors = world.content().interactables.dumbwaiter_lift.floors;
    (0..)
        .zip(floors.iter().enumerate().filter(|(_, row)| row.map != map))
        .find(|(item, _)| *item == selection)
        .map(|(_, (index, _))| index)
}

/// Takes the dialog camera, once: the player turns to the lift's yaw and the camera looks at the
/// player; the lift is active everywhere while it holds the camera.
#[doc(alias = "func_80800A8C_chdumbwaiterlift")]
pub fn take_camera<W: DumbwaiterWorld>(world: &mut W, actor: ActorIndex) {
    if world.actors().get(actor).lifecycle.kind_latch() {
        return;
    }
    let rotation = Vec3::new(0.0, world.actors().get(actor).rotation.y, 0.0);
    let player = world.main_player();
    world.set_ideal_rotation(player, &rotation);
    let marker = marker_of(world, actor);
    world.main_enter_pod(marker, DIALOG_OWNER, DIALOG_FLAGS);
    world.main_set_pod_camera_kind(DIALOG_CAMERA);
    world.place_at_player();
    world.main_set_dialog_participant_rotation(DIALOG_PARTICIPANT, &rotation);
    world.main_set_dialog_shot(DIALOG_SHOT, DIALOG_SHOT_VARIANT);
    world.reset_activity_radius(actor, true);
    world
        .actors_mut()
        .get_mut(actor)
        .lifecycle
        .set_kind_latch(true);
}

/// Gives the dialog camera back, if the lift holds it.
#[doc(alias = "func_80800B40_chdumbwaiterlift")]
pub fn release_camera<W: DumbwaiterWorld>(world: &mut W, actor: ActorIndex) {
    if !world.actors().get(actor).lifecycle.kind_latch() {
        return;
    }
    world.main_leave_pod(false);
    world.reset_activity_radius(actor, false);
    world
        .actors_mut()
        .get_mut(actor)
        .lifecycle
        .set_kind_latch(false);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn data() -> DumbwaiterData {
        let mut data = DumbwaiterData::default();
        for (index, row) in data.floors.iter_mut().enumerate() {
            row.map = MapId(0x101 + index as u16);
        }
        data
    }

    #[test]
    fn no_destination_counts_as_below_as_the_originals_minus_one() {
        assert!(goes_down(None, Some(0)));
        assert!(goes_down(Some(1), Some(2)));
        assert!(!goes_down(Some(2), Some(1)));
        assert!(!goes_down(Some(1), Some(1)));
        assert!(!goes_down(None, None));
        assert!(!goes_down(Some(0), None));
    }

    #[test]
    fn a_floor_is_its_row() {
        assert_eq!(data().floor(Some(4)).map, MapId(0x105));
        assert_eq!(data().floor(Some(0)).map, MapId(0x101));
    }

    #[test]
    #[should_panic(expected = "no floor of the lift")]
    fn a_map_that_is_no_floor_panics() {
        let _ = data().floor(None);
    }

    #[test]
    #[should_panic(expected = "no floor of the lift")]
    fn the_destination_past_the_table_panics() {
        let _ = data().floor(Some(NO_FLOOR as usize));
    }
}
