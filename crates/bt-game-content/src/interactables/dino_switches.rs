//! Terry's switches and the doors they open in Terrydactyland (TU `ch/dino/switches.c`, overlay
//! `chdinoswitches`, 16 functions): four kinds over one table of twelve rows. A kind finds its
//! row by the map it is in and its placement value (row 0 when none matches) and reads from it
//! the flag, the transformations that press, the models, and the door's options, shot and flag.
//!
//! - The **switch** (actor 0x130) is the switch library's flag switch; the press tells the door
//!   it is partnered with (the actor of id 0x364 with the same instance number).
//! - The **timed switch** (0x433) is the same switch with a countdown of 35 seconds: the press
//!   starts the timer of slot 0, whose expiry [`timer_expired`] closes the door again (or plays
//!   the cutscene of the level the first time).
//! - The **hit switch** (0x434) is pressed by a shot, sets its flag 0.3 seconds later and tells
//!   its door.
//! - The **door** (0x364) is the door library's slider, built from the row.
//!
//! | Original | Rust |
//! |---|---|
//! | `chdinoswitches_entrypoint_0` to `_3` | [`switch_info`], [`timed_switch_info`], [`hit_switch_info`], [`door_info`] |
//! | `chdinoswitches_entrypoint_4` | [`timer_expired`] |
//! | `func_80800030_chdinoswitches` | [`switch_first_update`] |
//! | `func_80800108_chdinoswitches` | [`find_row`] |
//! | `func_80800270_chdinoswitches` | [`set_switch_model`] |
//! | `func_808002B0_chdinoswitches` | [`switch_on_message`] |
//! | `func_808003E8_chdinoswitches` | [`timed_switch_on_message`] |
//! | `func_80800714_chdinoswitches` | [`hit_switch_first_update`] |
//! | `func_808007A0_chdinoswitches` | [`hit_switch_update`] |
//! | `func_80800848_chdinoswitches` | [`hit_switch_on_message`] |
//! | `func_808008F0_chdinoswitches` | [`door_first_update`] |
//! | `func_80800A48_chdinoswitches` | [`set_door_model`] |
//! | `func_80800A88_chdinoswitches` | [`door_on_message`] |
//!
//! # Equivalence decisions
//!
//! - **\[D\] The row is passed to the lookup as the actor.** `func_80800108_chdinoswitches` is
//!   called with the actor in the argument register by every caller; the port passes it. The
//!   original's unrolled compare of rows 1 to 3 and its four rows per turn are one loop.
//! - **\[D\] The door's flag.** The row's flag word 0xFFFF is no flag ([`DinoSwitchRow::door_flag`]
//!   is `None`); the one place that sets it (row 4, the timed door) has the flag 0x676 in the
//!   ROM, so the port sets it only when there is one.
//! - **\[O\] The partner.** A timed switch tells its partner without a test when it is pressed;
//!   the port panics where the original would read through a NULL marker.
//! - **The standard slots.** The descriptors' other slots hold the framework's functions
//!   (`func_80105834`, `func_80101870`, `func_80107C2C`, `func_80108ED0`); the kinds set only
//!   their own hooks, as the other kinds of the content do.

use crate::interactables::door::{self, DoorOptions, DoorStart, DoorWorld};
use crate::interactables::kind_data;
use crate::interactables::switch::{self, Switch, SwitchServices};
use crate::kind::{ActorInfo, Embeds, KindEntry, KindState, local, local_mut};
use crate::state::ContentWorld;
use bt_game_core::actors::framework::animation::playback::AnimationIndex;
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::kind::{ActorId, AnimationTableRef, KindDataRef};
use bt_game_core::actors::framework::kit::find::{actor_by_instance, target_instance};
use bt_game_core::actors::framework::markers::{set_collidable, set_draw_layer};
use bt_game_core::actors::framework::messages::{
    Message, ReplyRef, send_message, send_to_actor_id, send_to_marker,
};
use bt_game_core::actors::framework::{ActorWorld, MarkerId};
use bt_game_core::actors::player::{PlayerSlot, TransformationMask};
use bt_game_core::collectibles::{CollectibleCategory, CollectibleRef};
use bt_game_core::subsystems::progress::GameFlag;
use bt_game_core::subsystems::timers::{TimerExpiry, TimerExpiryCall, TimerSlot};
use bt_game_core::world::manager::MapId;
use bt_game_core::world::scene::DrawLayer;

/// The overlay `chdinoswitches`'s place in the overlay table.
pub const OVERLAY: u16 = 267;
/// Where the descriptors lie: `D_80800C30_chdinoswitches` and the three after it.
pub const SWITCH_DATA: KindDataRef = kind_data(OVERLAY, 0x8080_0C30);
pub const TIMED_SWITCH_DATA: KindDataRef = kind_data(OVERLAY, 0x8080_0C78);
pub const HIT_SWITCH_DATA: KindDataRef = kind_data(OVERLAY, 0x8080_0CC0);
pub const DOOR_DATA: KindDataRef = kind_data(OVERLAY, 0x8080_0D08);

/// The actor ids the kinds are registered under.
pub const SWITCH: ActorId = ActorId(0x130);
pub const TIMED_SWITCH: ActorId = ActorId(0x433);
pub const HIT_SWITCH: ActorId = ActorId(0x434);
pub const DOOR: ActorId = ActorId(0x364);

/// The expiry id of [`timer_expired`] (the number of the plan's list of the ids).
pub const DINO_SWITCHES: TimerExpiry = TimerExpiry(2);

/// The rows of the table.
const ROW_COUNT: usize = 12;
/// The row of the timed switch and its door.
const TIMED_ROW: usize = 4;
/// The row of the hit switch that ignores some hit sources, and of the door that leaves its layer.
const FIRST_HIT_ROW: usize = 3;

/// The flag of the timed door (row 4's door flag) and of the timed switch (row 4's flag).
const TIMED_DOOR_FLAG: GameFlag = GameFlag(0x676);
const TIMED_SWITCH_FLAG: GameFlag = GameFlag(0xA10);
/// The flag the door's cutscene sets (its shot waits for it) and the door's second event's.
const CUTSCENE_SEEN_FLAG: GameFlag = GameFlag(0xA3A);
const CUTSCENE_FIRST_EVENT_FLAG: GameFlag = GameFlag(0xA23);

/// The transformations that press the timed switch (row 4's), whose standing on it restarts the
/// countdown.
const TIMED_PRESSERS: TransformationMask = TransformationMask(0x4_0000);

/// The Jinjo whose collecting also opens the timed door.
const TIMED_JINJO: CollectibleRef = CollectibleRef::new(0x18, CollectibleCategory::JINJOS);

/// The timer of the timed switch, its seconds and its display.
const CLOSE_TIMER: TimerSlot = TimerSlot(0);
const CLOSE_SECONDS: f32 = 35.0;
const CLOSE_DISPLAY: i16 = 0x23;

/// The map of the cutscene, the cutscene, and the instance number of the pair that closes in it.
const CUTSCENE_MAP: MapId = MapId(0x112);
const CUTSCENE: i32 = 0x37;
const CLOSING_INSTANCE: i32 = 0x35;

/// The animation tables of the switches: the library's `D_8011A270` for the three models that
/// have their own, and `D_8011A248` for the others. The tables are the core's (resident); the
/// number is the table's address's low halfword until the loader numbers them.
const SPECIAL_TABLE: AnimationTableRef = AnimationTableRef(0xA270);
const DEFAULT_TABLE: AnimationTableRef = AnimationTableRef(0xA248);
/// The switch models that use [`SPECIAL_TABLE`].
const SPECIAL_MODELS: [u16; 3] = [0x7B8, 0x7B9, 0x942];

/// The animations of the hit switch (also its state numbers).
const HIT_SWITCH_SHOT: AnimationIndex = AnimationIndex(2);
const HIT_SWITCH_DOWN: AnimationIndex = AnimationIndex(3);
/// The seconds after which the shot switch is down.
const HIT_SECONDS: f32 = 0.3;
/// The hit sources the hit switch of row 3 ignores.
const IGNORED_HIT_SOURCES: u32 = 0x44;

/// The door's numbers: where it slides (yaw 0, pitch 90, so straight up), by how much (in units
/// of its scale), the seconds a motion takes, and the sound preset.
const SLIDE_YAW: f32 = 0.0;
const SLIDE_PITCH: f32 = 90.0;
const SLIDE_PER_SCALE: f32 = 350.0;
const MOVE_SECONDS: f32 = 2.75;
const SOUND_PRESET: usize = 14;
/// The flags of the door's camera shot of the row's shot.
const SHOT_OPTIONS: u16 = 0x10;
/// The door's events of the timed door: the camera's shot 0x23 with its options, the cutscene
/// that starts it, and the flags that the shots wait for.
const TIMED_SHOT: u8 = 0x23;
const TIMED_SHOT_OPTIONS: u16 = 0x810;
const TIMED_SHOT_CUTSCENE: u8 = 0x37;

/// One row of the table (`D_80800B20_chdinoswitches`, 20 bytes).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DinoSwitchRow {
    /// +0x00. The placement value of the actors the row is for.
    pub variant: u16,
    /// +0x02. The switch's flag.
    pub flag: GameFlag,
    /// +0x04. The transformations that press the switch.
    pub pressers: TransformationMask,
    /// +0x08. The switch's model.
    pub switch_model: u16,
    /// +0x0A. The camera's shot of the door; -1 for none.
    pub door_shot: i16,
    /// +0x0C. The door's model.
    pub door_model: u16,
    /// +0x0E. The door's options (a halfword in the ROM).
    pub door_options: DoorOptions,
    /// +0x10. The map the row is for.
    pub map: MapId,
    /// +0x12. The door's flag; `None` for the ROM's 0xFFFF.
    pub door_flag: Option<GameFlag>,
}

/// The ROM content of the module: the twelve rows (`D_80800B20_chdinoswitches`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DinoSwitchesData {
    /// The rows; row 0 is the fallback of a switch no row is for.
    pub rows: Vec<DinoSwitchRow>,
}

/// The local block of the switches: the row (word 0 of the block) and the switch library's
/// words (4 to 7).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DinoSwitch {
    /// Word 0: the actor's row of the table.
    pub row: u32,
    /// Words 4 to 7.
    pub switch: Switch,
}

impl KindState for DinoSwitch {}

impl Embeds<Switch> for DinoSwitch {
    fn part(&self) -> &Switch {
        &self.switch
    }

    fn part_mut(&mut self) -> &mut Switch {
        &mut self.switch
    }
}

/// The local block of the hit switch and the door: the row (word 0 of the block). The door's
/// own state is the door library's, in data block 0.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct DinoRow {
    /// Word 0: the actor's row of the table.
    pub row: u32,
}

impl KindState for DinoRow {}

/// What the kinds ask of the game outside the content, one method per original callee that is
/// not reached directly (rule 19a: decided by the bound of the port item).
pub trait DinoSwitchesServices: SwitchServices {
    /// `func_800D0B68`: 1 if a collectible is collected, 0 if not, -1 if it has no flag
    /// (`collectibles::registry::collected_state`; bound `CollectibleServices`).
    fn collected_state(&mut self, item: CollectibleRef) -> i32;

    /// `func_800EA05C`: the map the world is in (`WorldManager::current_map`, read through
    /// `ManagerWorld`).
    fn current_map(&mut self) -> MapId;

    /// `func_800CE8D8`: starts a timer with a time and a display (`timers::start_timer`; bound
    /// `TimerState`).
    fn start_timer(&mut self, slot: TimerSlot, time: f32, display: i16);

    /// `func_800CE88C`: counts the enable count of a timer up, or down (`timers::enable_timer`;
    /// bound `TimerState`).
    fn enable_timer(&mut self, slot: TimerSlot, enable: bool);

    /// `func_800CE928`: stores the expiry of a timer, or none (`timers::set_timer_expiry`;
    /// bound `TimerState`).
    fn set_timer_expiry(&mut self, slot: TimerSlot, expiry: Option<TimerExpiryCall>);

    /// `func_800CE95C`: the expiry of a timer, without its argument (`timers::timer_expiry`;
    /// bound `TimerState`).
    fn timer_expiry(&mut self, slot: TimerSlot) -> Option<TimerExpiry>;

    /// `func_800CEAA8`: whether a timer runs (`timers::timer_running`; bound `TimerState`).
    fn timer_running(&mut self, slot: TimerSlot) -> bool;

    /// `_glcutDll_entrypoint_6`: starts a cutscene (`cutscene::director::start_cutscene`; bound
    /// `DirectorBounds`).
    fn start_cutscene(&mut self, cutscene_map: MapId, cutscene: i32);

    /// `_glcutDll_entrypoint_17`: ends the cutscene (`cutscene::director::end_cutscene`; bound
    /// `DirectorBounds`).
    fn end_cutscene(&mut self);

    /// `_glcutDll_entrypoint_19`: whether the cutscene of an id runs
    /// (`cutscene::director::cutscene_runs`; bound `DirectorBounds`).
    fn cutscene_runs(&mut self, cutscene: i32) -> bool;

    /// `func_80103140`: gives the actor a model and an animation asset; the old model
    /// (`framework::model::set_model`; bound `ResourceWorld`).
    fn set_model(&mut self, actor: ActorIndex, model: u16, animation: u16) -> u16;

    /// `func_801032B0`: as [`set_model`](Self::set_model), with the actor's controller kept
    /// (`framework::model::set_model_keeping_animation`; bound `ResourceWorld`).
    fn set_model_keeping_animation(&mut self, actor: ActorIndex, model: u16, animation: u16)
    -> u16;

    /// `_chdoormake_entrypoint_3`: builds the actor as a sliding door (`door::make_sliding`;
    /// bound `DoorWorld`).
    fn make_sliding(
        &mut self,
        actor: ActorIndex,
        yaw: f32,
        pitch: f32,
        distance: f32,
        options: DoorOptions,
        flag: Option<GameFlag>,
    ) -> DoorStart;

    /// `_chdoormake_entrypoint_5`: sets the seconds a door's motion takes
    /// (`door::set_move_time`; bound `DoorWorld`).
    fn set_move_time(&mut self, actor: ActorIndex, seconds: f32);

    /// `_chdoormake_entrypoint_8`: gives the door a sound preset (`door::use_sound_preset`;
    /// bound `DoorWorld`).
    fn use_sound_preset(&mut self, actor: ActorIndex, preset: usize);

    /// `_chdoormake_entrypoint_9`: sets a door event's camera shot and its options
    /// (`door::set_event`, 5a-1; bound `DoorWorld`).
    fn set_event(&mut self, actor: ActorIndex, index: usize, shot: u8, shot_options: u16);

    /// `_chdoormake_entrypoint_10`: sets the flag that says a door event's shot was shown
    /// (`door::set_event_flag`, 5a-1; bound `DoorWorld`).
    fn set_event_flag(&mut self, actor: ActorIndex, index: usize, flag: GameFlag);

    /// `_chdoormake_entrypoint_12`: sets the cutscene whose running step starts a door event's
    /// motion (`door::set_event_cutscene`, 5a-1; bound `DoorWorld`).
    fn set_event_cutscene(&mut self, actor: ActorIndex, index: usize, cutscene: u8);

    /// `_chdoor_entrypoint_1`: the door library's message hook (`door::on_message`; bound
    /// `DoorWorld`).
    fn door_on_message(&mut self, actor: ActorIndex, message: Message, argument: i32) -> i32;
}

/// What the kinds' functions need of the world: the services and the content's state.
pub trait DinoSwitchesWorld: DinoSwitchesServices + ContentWorld {}

impl<W: DinoSwitchesServices + ContentWorld> DinoSwitchesWorld for W {}

/// The kinds of the module with the actor id each is registered under. The door's descriptor
/// holds the door library's own update, which needs the library's world.
pub fn dino_switches_kinds<W: DinoSwitchesWorld + DoorWorld>() -> Vec<(ActorId, KindEntry<W>)> {
    vec![
        (
            SWITCH,
            KindEntry {
                data: SWITCH_DATA,
                info: switch_info::<W>,
            },
        ),
        (
            TIMED_SWITCH,
            KindEntry {
                data: TIMED_SWITCH_DATA,
                info: timed_switch_info::<W>,
            },
        ),
        (
            HIT_SWITCH,
            KindEntry {
                data: HIT_SWITCH_DATA,
                info: hit_switch_info::<W>,
            },
        ),
        (
            DOOR,
            KindEntry {
                data: DOOR_DATA,
                info: door_info::<W>,
            },
        ),
    ]
}

/// The descriptor of the switch (`chdinoswitches_entrypoint_0`).
#[doc(alias = "chdinoswitches_entrypoint_0")]
pub fn switch_info<W: DinoSwitchesWorld>() -> ActorInfo<W> {
    ActorInfo {
        update: Some(switch::update::<W, DinoSwitch>),
        first_update: Some(switch_first_update::<W>),
        on_message: Some(switch_on_message::<W>),
        ..ActorInfo::default()
    }
}

/// The descriptor of the timed switch (`chdinoswitches_entrypoint_1`).
#[doc(alias = "chdinoswitches_entrypoint_1")]
pub fn timed_switch_info<W: DinoSwitchesWorld>() -> ActorInfo<W> {
    ActorInfo {
        update: Some(switch::update::<W, DinoSwitch>),
        first_update: Some(switch_first_update::<W>),
        on_message: Some(timed_switch_on_message::<W>),
        ..ActorInfo::default()
    }
}

/// The descriptor of the hit switch (`chdinoswitches_entrypoint_2`).
#[doc(alias = "chdinoswitches_entrypoint_2")]
pub fn hit_switch_info<W: DinoSwitchesWorld>() -> ActorInfo<W> {
    ActorInfo {
        update: Some(hit_switch_update::<W>),
        first_update: Some(hit_switch_first_update::<W>),
        on_message: Some(hit_switch_on_message::<W>),
        ..ActorInfo::default()
    }
}

/// The descriptor of the door (`chdinoswitches_entrypoint_3`).
#[doc(alias = "chdinoswitches_entrypoint_3")]
pub fn door_info<W: DinoSwitchesWorld + DoorWorld>() -> ActorInfo<W> {
    ActorInfo {
        update: Some(door::update::<W>),
        first_update: Some(door_first_update::<W>),
        on_message: Some(door_on_message::<W>),
        ..ActorInfo::default()
    }
}

/// The row at an index.
///
/// # Panics
///
/// If the table has no such row.
fn row_at<W: ContentWorld>(world: &W, index: usize) -> DinoSwitchRow {
    world.content().interactables.dino_switches.rows[index]
}

/// The index of the row an actor of the switches' local block holds.
fn row_index_of<W: ActorWorld>(world: &W, actor: ActorIndex) -> usize {
    local::<W, DinoSwitch>(world, actor).row as usize
}

/// The index of the row an actor of the hit switch's or the door's local block holds.
fn plain_row_index_of<W: ActorWorld>(world: &W, actor: ActorIndex) -> usize {
    local::<W, DinoRow>(world, actor).row as usize
}

/// The actor's placement value, which names the instance of its door.
fn variant_of<W: ActorWorld>(world: &W, actor: ActorIndex) -> u32 {
    world.actors().get(actor).behaviour.placement_value()
}

/// The actor's partner, the marker of its door.
fn partner_of<W: ActorWorld>(world: &W, actor: ActorIndex) -> Option<MarkerId> {
    world.actors().get(actor).partner
}

/// Makes the door of the same instance the actor's partner (`_subaddiefind_entrypoint_10`).
fn find_partner<W: ActorWorld>(world: &mut W, actor: ActorIndex) {
    let instance = variant_of(world, actor) as i32;
    target_instance(world.framework_mut(), actor, i32::from(DOOR.0), instance);
}

/// Tells the partner the switch was pressed, if there is one.
fn press_partner<W: ActorWorld>(world: &mut W, actor: ActorIndex) {
    if let Some(partner) = partner_of(world, actor) {
        send_to_marker(world, partner, door::messages::OPEN, 0);
    }
}

/// The first update of the switch and the timed switch (`func_80800030_chdinoswitches`): finds
/// the row, binds the row's flag and pressers; the timed switch's flag is set when its door was
/// opened for good or its Jinjo is collected, and it deactivates when it is down, the other
/// switches when they are pressed.
#[doc(alias = "func_80800030_chdinoswitches")]
pub fn switch_first_update<W: DinoSwitchesWorld>(world: &mut W, actor: ActorIndex) {
    let index = find_row(world, actor);
    local_mut::<W, DinoSwitch>(world, actor).row = index as u32;
    let row = row_at(world, index);
    if index == TIMED_ROW
        && (world.progress_flag(TIMED_DOOR_FLAG) || world.collected_state(TIMED_JINJO) != 0)
    {
        world.set_progress_flag(TIMED_SWITCH_FLAG);
    }
    switch::bind_flag::<W, DinoSwitch>(world, actor, row.flag);
    switch::set_pressers::<W, DinoSwitch>(world, actor, row.pressers);
    if index == TIMED_ROW {
        if world.progress_flag(row.flag) {
            world.actors_mut().get_mut(actor).set_active(false);
        }
    } else {
        switch::deactivate_when_pressed::<W, DinoSwitch>(world, actor);
    }
}

/// The row of an actor (`func_80800108_chdinoswitches`): the first of rows 1 to 11 that is for
/// the map the world is in and the actor's placement value, else row 0.
#[doc(alias = "func_80800108_chdinoswitches")]
pub fn find_row<W: DinoSwitchesWorld>(world: &mut W, actor: ActorIndex) -> usize {
    let map = world.current_map();
    let variant = variant_of(world, actor);
    let rows = &world.content().interactables.dino_switches.rows;
    (1..ROW_COUNT)
        .find(|&index| rows[index].map == map && u32::from(rows[index].variant) == variant)
        .unwrap_or(0)
}

/// The marker's animation asset, which a model change keeps.
fn marker_animation<W: ActorWorld>(world: &W, actor: ActorIndex) -> u16 {
    let marker = world
        .actors()
        .get(actor)
        .marker
        .expect("the actor has a marker");
    world.markers().get(marker).animation
}

/// Gives the switch the model of its row, keeping its animation (`func_80800270_chdinoswitches`).
/// The original reads the row's number from word 0 of the actor's block, whichever kind's it is:
/// the callers pass it.
#[doc(alias = "func_80800270_chdinoswitches")]
pub fn set_switch_model<W: DinoSwitchesWorld>(world: &mut W, actor: ActorIndex, index: usize) {
    let row = row_at(world, index);
    let animation = marker_animation(world, actor);
    world.set_model_keeping_animation(actor, row.switch_model, animation);
}

/// Answers the animation table of the switch with the table that belongs to a model.
fn reply_animation_table<W: ActorWorld>(world: &mut W, table: AnimationTableRef) {
    world
        .replies_mut()
        .set_pointer(Some(ReplyRef::AnimationTable(table)));
}

/// The message hook of the switch (`func_808002B0_chdinoswitches`): a press goes on to the
/// partner; the activation finds the partner and gives the switch its model; the table of the
/// animations depends on the model; the rest is the library's.
#[doc(alias = "func_808002B0_chdinoswitches")]
pub fn switch_on_message<W: DinoSwitchesWorld>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    argument: i32,
) -> i32 {
    match message {
        switch::messages::SWITCH_PRESSED => {
            press_partner(world, actor);
            1
        }
        Message::ACTIVATED => {
            find_partner(world, actor);
            set_switch_model(world, actor, row_index_of(world, actor));
            switch::on_message::<W, DinoSwitch>(world, actor, message, argument)
        }
        Message::ANIMATION_TABLE => {
            let index = if world.actors().get(actor).behaviour.first_update_done() {
                row_index_of(world, actor)
            } else {
                find_row(world, actor)
            };
            let model = row_at(world, index).switch_model;
            reply_animation_table(
                world,
                if SPECIAL_MODELS.contains(&model) {
                    SPECIAL_TABLE
                } else {
                    DEFAULT_TABLE
                },
            );
            1
        }
        _ => switch::on_message::<W, DinoSwitch>(world, actor, message, argument),
    }
}

/// Starts the countdown that closes the door again: the timer, and with `first` the enabling
/// of the timer before the expiry is stored (the restart leaves the enable count).
fn start_close_timer<W: DinoSwitchesWorld>(world: &mut W, enable: bool) {
    world.start_timer(CLOSE_TIMER, CLOSE_SECONDS, CLOSE_DISPLAY);
    if enable {
        world.enable_timer(CLOSE_TIMER, true);
    }
    world.set_timer_expiry(CLOSE_TIMER, Some((DINO_SWITCHES, 0)));
}

/// Whether the close timer runs with this module's expiry.
fn close_timer_runs<W: DinoSwitchesWorld>(world: &mut W) -> bool {
    world.timer_running(CLOSE_TIMER) && world.timer_expiry(CLOSE_TIMER) == Some(DINO_SWITCHES)
}

/// The message hook of the timed switch (`func_808003E8_chdinoswitches`): a press starts the
/// countdown (unless the Jinjo is collected), a player standing on the pressed switch restarts
/// it, collecting the Jinjo stops it and opens the door for good.
#[doc(alias = "func_808003E8_chdinoswitches")]
pub fn timed_switch_on_message<W: DinoSwitchesWorld>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    argument: i32,
) -> i32 {
    match message {
        switch::messages::SWITCH_PRESSED => {
            if world.collected_state(TIMED_JINJO) == 0 {
                world.actors_mut().get_mut(actor).set_active(false);
                let partner = partner_of(world, actor).expect("the timed switch has a partner");
                send_to_marker(world, partner, door::messages::OPEN, 0);
                start_close_timer(world, true);
            }
            1
        }
        Message::STOOD_ON_TALK => {
            if world.has_transformation_in(PlayerSlot(argument), TIMED_PRESSERS)
                && close_timer_runs(world)
            {
                start_close_timer(world, false);
            }
            switch::on_message::<W, DinoSwitch>(world, actor, message, argument)
        }
        switch::messages::SWITCH_RELEASED => {
            world.actors_mut().get_mut(actor).set_active(true);
            1
        }
        Message::ANIMATION_TABLE => {
            reply_animation_table(world, DEFAULT_TABLE);
            1
        }
        Message::COLLECTIBLE_COLLECTED => {
            if argument as u32 == TIMED_JINJO.packed() {
                if close_timer_runs(world) {
                    world.set_timer_expiry(CLOSE_TIMER, None);
                    world.enable_timer(CLOSE_TIMER, false);
                }
                press_partner(world, actor);
            }
            1
        }
        Message::ACTIVATED => {
            find_partner(world, actor);
            switch::on_message::<W, DinoSwitch>(world, actor, message, argument);
            let row = row_at(world, row_index_of(world, actor));
            if world.progress_flag(row.flag) {
                world.actors_mut().get_mut(actor).set_active(false);
            }
            1
        }
        _ => switch::on_message::<W, DinoSwitch>(world, actor, message, argument),
    }
}

/// The expiry of the timed switch's countdown (`chdinoswitches_entrypoint_4`): in the map of the
/// cutscene the door closes and the switch can be pressed again; elsewhere the first time plays
/// the cutscene, and after it the flags of the timed pair are cleared. The expiry's slot and
/// argument are not read.
///
/// # Panics
///
/// In the map of the cutscene, if the door or the switch of the closing pair does not exist.
#[doc(alias = "chdinoswitches_entrypoint_4")]
pub fn timer_expired<W: DinoSwitchesWorld>(world: &mut W, _slot: TimerSlot, _argument: i32) {
    if world.current_map() == CUTSCENE_MAP {
        let door = actor_by_instance(world.framework(), i32::from(DOOR.0), CLOSING_INSTANCE)
            .expect("the door of the closing pair exists");
        let switch = actor_by_instance(
            world.framework(),
            i32::from(TIMED_SWITCH.0),
            CLOSING_INSTANCE,
        )
        .expect("the timed switch of the closing pair exists");
        send_to_actor_id(
            world,
            i32::from(TIMED_SWITCH.0),
            switch::messages::SWITCH_RELEASED,
            0,
        );
        send_message(world, door, door::messages::CLOSE, 0);
        world.actors_mut().get_mut(switch).set_active(true);
    } else if !world.progress_flag(CUTSCENE_SEEN_FLAG) {
        world.start_cutscene(CUTSCENE_MAP, CUTSCENE);
    } else {
        world.clear_progress_flag(TIMED_SWITCH_FLAG);
        world.clear_progress_flag(TIMED_DOOR_FLAG);
    }
}

/// The first update of the hit switch (`func_80800714_chdinoswitches`): finds the row; a switch
/// whose flag is set starts down; row 3 ignores the hit sources 3 and 7.
#[doc(alias = "func_80800714_chdinoswitches")]
pub fn hit_switch_first_update<W: DinoSwitchesWorld>(world: &mut W, actor: ActorIndex) {
    let index = find_row(world, actor);
    local_mut::<W, DinoRow>(world, actor).row = index as u32;
    let row = row_at(world, index);
    if world.progress_flag(row.flag) {
        world.play_animation(actor, HIT_SWITCH_DOWN);
        world.set_animation_timer(actor, HIT_SECONDS);
        set_collidable(world, actor, false);
    }
    if plain_row_index_of(world, actor) == FIRST_HIT_ROW {
        world
            .actors_mut()
            .get_mut(actor)
            .lifecycle
            .set_ignored_hit_sources(IGNORED_HIT_SOURCES);
    }
}

/// The update of the hit switch (`func_808007A0_chdinoswitches`): when the shot animation has
/// run its 0.3 seconds, the switch is down: it sets its flag, deactivates and tells its door.
#[doc(alias = "func_808007A0_chdinoswitches")]
pub fn hit_switch_update<W: DinoSwitchesWorld>(world: &mut W, actor: ActorIndex) {
    if AnimationIndex(world.actors().get(actor).territory.kind_state()) == HIT_SWITCH_SHOT
        && world.has_passed(actor, HIT_SECONDS)
    {
        let row = row_at(world, plain_row_index_of(world, actor));
        world.set_progress_flag(row.flag);
        world.play_animation(actor, HIT_SWITCH_DOWN);
        world.set_animation_timer(actor, HIT_SECONDS);
        world.actors_mut().get_mut(actor).set_active(false);
        press_partner(world, actor);
    }
}

/// The message hook of the hit switch (`func_80800848_chdinoswitches`): a shot starts the
/// switch down; the activation finds the partner and gives the switch its model.
#[doc(alias = "func_80800848_chdinoswitches")]
pub fn hit_switch_on_message<W: DinoSwitchesWorld>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    _argument: i32,
) -> i32 {
    match message {
        Message::SHOT => {
            world.play_sound_list(0);
            world.play_animation(actor, HIT_SWITCH_SHOT);
            set_collidable(world, actor, false);
            world.actors_mut().get_mut(actor).set_active(true);
            1
        }
        Message::ACTIVATED => {
            find_partner(world, actor);
            set_switch_model(world, actor, plain_row_index_of(world, actor));
            1
        }
        _ => 0,
    }
}

/// The first update of the door (`func_808008F0_chdinoswitches`): finds the row and builds a
/// sliding door from it; the door of row 4 is already open when its Jinjo is collected, the
/// others with a shot take it, row 3 leaves the draw layer, and row 4 waits for its cutscene.
#[doc(alias = "func_808008F0_chdinoswitches")]
pub fn door_first_update<W: DinoSwitchesWorld>(world: &mut W, actor: ActorIndex) {
    let index = find_row(world, actor);
    local_mut::<W, DinoRow>(world, actor).row = index as u32;
    let row = row_at(world, index);
    if index == TIMED_ROW
        && world.collected_state(TIMED_JINJO) != 0
        && let Some(flag) = row.door_flag
    {
        world.set_progress_flag(flag);
    }
    let distance = world.actors().get(actor).scale * SLIDE_PER_SCALE;
    if world
        .make_sliding(
            actor,
            SLIDE_YAW,
            SLIDE_PITCH,
            distance,
            row.door_options,
            row.door_flag,
        )
        .exists()
    {
        world.set_move_time(actor, MOVE_SECONDS);
        world.use_sound_preset(actor, SOUND_PRESET);
        if row.door_shot != -1 {
            world.set_event(actor, 0, row.door_shot as u8, SHOT_OPTIONS);
        }
    }
    match plain_row_index_of(world, actor) {
        FIRST_HIT_ROW => {
            set_draw_layer(world.framework_mut(), actor, DrawLayer(0));
        }
        TIMED_ROW => {
            world.set_event(actor, 1, TIMED_SHOT, TIMED_SHOT_OPTIONS);
            world.set_event_cutscene(actor, 1, TIMED_SHOT_CUTSCENE);
            world.set_event_flag(actor, 1, CUTSCENE_SEEN_FLAG);
            world.set_event_flag(actor, 0, CUTSCENE_FIRST_EVENT_FLAG);
        }
        _ => {}
    }
}

/// Gives the door the model of its row, keeping its animation (`func_80800A48_chdinoswitches`).
#[doc(alias = "func_80800A48_chdinoswitches")]
pub fn set_door_model<W: DinoSwitchesWorld>(world: &mut W, actor: ActorIndex) {
    let row = row_at(world, plain_row_index_of(world, actor));
    let animation = marker_animation(world, actor);
    world.set_model(actor, row.door_model, animation);
}

/// The message hook of the door (`func_80800A88_chdinoswitches`): the end of the timed door's
/// shot ends its cutscene; the activation gives the door its model; the rest is the library's.
#[doc(alias = "func_80800A88_chdinoswitches")]
pub fn door_on_message<W: DinoSwitchesWorld>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    argument: i32,
) -> i32 {
    match message {
        Message::SHOT_END => {
            if plain_row_index_of(world, actor) == TIMED_ROW
                && argument == i32::from(TIMED_SHOT)
                && world.cutscene_runs(CUTSCENE)
            {
                world.end_cutscene();
            }
            3
        }
        Message::ACTIVATED => {
            set_door_model(world, actor);
            world.door_on_message(actor, message, argument)
        }
        _ => world.door_on_message(actor, message, argument),
    }
}
