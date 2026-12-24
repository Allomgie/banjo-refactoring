//! What moves and breaks around [Terry](super)'s nest (TU `ch/bigterrysbits.c`, overlay
//! `chbigterrysbits`): the two doors of the nest, members of the
//! [door library](crate::interactables::door), and a breakable piece.
//!
//! The player comes in by the entry door, which stands open until Terry has seen the player and
//! closes it. Mumbo finds it closed. The exit door opens when the fight is won and stays open. The
//! piece breaks when it is drilled or shot.
//!
//! | Original | Rust |
//! |---|---|
//! | `chbigterrysbits_entrypoint_0` | [`entry_door_info`] (with the registration [`arena_bits_kinds`]) |
//! | `chbigterrysbits_entrypoint_1` | [`breakable_info`] |
//! | `chbigterrysbits_entrypoint_2` | [`exit_door_info`] |
//! | `func_80800024_chbigterrysbits` | [`entry_door_first_update`] |
//! | `func_80800130_chbigterrysbits` | [`breakable_first_update`] |
//! | `func_80800160_chbigterrysbits` | [`breakable_update`] |
//! | `func_808001A8_chbigterrysbits` | [`breakable_on_message`] |
//! | `func_8080022C_chbigterrysbits` | [`break_open`] |
//! | `func_8080029C_chbigterrysbits` | [`exit_door_first_update`] |
//!
//! - **The spawn hook** of the descriptors is the framework's own (`func_80107C2C`); the kinds set
//!   the others.
//! - **\[O6\]** [`breakable_first_update`] has no result: the original declares one and returns
//!   none.

use super::{BEATEN_FLAG, ENTRY_DOOR, EXIT_DOOR, MET};
use crate::interactables::door::{self, CLOSED, DoorOptions, DoorWorld, OPEN};
use crate::interactables::kind_data;
use crate::kind::{ActorInfo, KindEntry};
use bt_core::math::vec3::Vec3;
use bt_game_core::actors::framework::animation::playback::{AnimationIndex, start_animation};
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::deferred::word_marker;
use bt_game_core::actors::framework::kind::{ActorId, KindDataRef};
use bt_game_core::actors::framework::kit::audio::{SoundDesc, play_one_shot};
use bt_game_core::actors::framework::markers::{HandlersRef, MarkerId, set_draw_layer};
use bt_game_core::actors::framework::messages::{Message, send_message};
use bt_game_core::actors::player::{PlayerSlot, TransformationId};
use bt_game_core::subsystems::effects::exploder::kind::ExploderOptions;
use bt_game_core::subsystems::progress::GameFlag;
use bt_game_core::world::scene::DrawLayer;
use bt_render::gfx::display_list::DisplayList;

/// The overlay `chbigterrysbits`' place in the overlay table, and the descriptors
/// (`D_80800380_chbigterrysbits`, `D_808003C8_chbigterrysbits`, `D_80800410_chbigterrysbits`).
const OVERLAY: u16 = 269;
pub const ENTRY_DOOR_DATA: KindDataRef = kind_data(OVERLAY, 0x8080_0380);
pub const BREAKABLE_DATA: KindDataRef = kind_data(OVERLAY, 0x8080_03C8);
pub const EXIT_DOOR_DATA: KindDataRef = kind_data(OVERLAY, 0x8080_0410);
/// The actor id of the breakable piece.
pub const BREAKABLE: ActorId = ActorId(0x365);

/// The pitch of each door's model.
const ENTRY_DOOR_PITCH: f32 = -50.0;
const EXIT_DOOR_PITCH: f32 = -90.0;
/// How far a door slides, upright to its model; the sign makes it slide back into the ground.
const SLIDE: f32 = -400.0;
const MOVE_SECONDS: f32 = 3.0;
const OPEN_DELAY_SECONDS: f32 = 0.8;
const ENTRY_DOOR_OPTIONS: DoorOptions = DoorOptions::CLOSES.with(DoorOptions::SOLID_PROP);
const ENTRY_DOOR_SOUNDS: usize = 0xE;
const EXIT_DOOR_OPTIONS: DoorOptions = DoorOptions::DELETE_WHEN_OPEN.with(DoorOptions::CLOSES);

/// The piece is drilled (state 2).
const DRILLED: AnimationIndex = AnimationIndex(2);
/// How far the drilled piece shakes.
const SHAKE: i32 = 11;
/// How far below the piece's position it bursts.
const BURST_DEPTH: f32 = 80.0;
const BURST_OPTIONS: ExploderOptions =
    ExploderOptions(ExploderOptions::DETACH_SOURCE.0 | ExploderOptions::REMOVE_SOURCE.0);
/// The piece is broken; the framework leaves it out from then on.
const BROKEN: GameFlag = GameFlag(0x173);

/// The ROM content of the nest's surroundings.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ArenaBitsData {
    /// The piece breaks (`D_80800458_chbigterrysbits`).
    pub break_sound: SoundDesc,
}

/// What the module asks of the game besides the door library's bundle (rule 19a).
pub trait ArenaBitsServices: DoorWorld {
    /// `func_800F54E4`: the main player (`Roster::main`; bound `PartyWorld`).
    fn main_player(&mut self) -> PlayerSlot;
    /// `_subaddieDll_entrypoint_6`: shakes the actor while the main player drills it; whether
    /// nobody does (`kit::util::shake_if_drilled`; bound `ActorWorld + PlayerWorld + PartyWorld +
    /// EngineWorld`).
    fn shake_if_drilled(&mut self, actor: ActorIndex, amount: i32) -> bool;
    /// `_subaddieDll_entrypoint_5`: whether the marker is the player's who drills the actor
    /// (`kit::util::is_drilled_by`; bound `ActorWorld + PlayerWorld`).
    fn is_drilled_by(&mut self, actor: ActorIndex, other: MarkerId) -> bool;
    /// `func_800D395C`: whether the replay menu started the fight
    /// (`SessionWorld::in_replay_mode`).
    fn in_replay_mode(&mut self) -> bool;
    /// `_chexploder_entrypoint_3`: starts an explosion of an actor (`exploder::explode`; bound
    /// `ExploderBounds`).
    fn explode(&mut self, source: ActorIndex, position: Option<&Vec3>, options: ExploderOptions);
    /// `func_80105834`: moves an actor along its path (`paths::follower::follow_path`; bound
    /// `PathsEnv`).
    fn follow_path(&mut self, actor: ActorIndex);
    /// `func_80101870`: the standard draw of an actor (`model_draw::set_standard_draw`; bound
    /// `DrawWorld + ManagerWorld`).
    fn set_standard_draw(&mut self, actor: ActorIndex, list: &mut DisplayList);
}

/// The kinds of this module, with the actor id each is registered under.
pub fn arena_bits_kinds<W: ArenaBitsServices>() -> Vec<(ActorId, KindEntry<W>)> {
    let entry = |data, info| KindEntry { data, info };
    vec![
        (ENTRY_DOOR, entry(ENTRY_DOOR_DATA, entry_door_info::<W>)),
        (BREAKABLE, entry(BREAKABLE_DATA, breakable_info::<W>)),
        (EXIT_DOOR, entry(EXIT_DOOR_DATA, exit_door_info::<W>)),
    ]
}

/// What the descriptors of the two doors have in common: the library's hooks.
fn door_info<W: ArenaBitsServices>() -> ActorInfo<W> {
    ActorInfo {
        update: Some(door::update::<W>),
        alternative_update: Some(|world, actor| world.follow_path(actor)),
        draw: Some(|world, actor, list| world.set_standard_draw(actor, list)),
        on_message: Some(door::on_message::<W>),
        ..ActorInfo::default()
    }
}

/// The entry door's descriptor.
#[doc(alias = "chbigterrysbits_entrypoint_0")]
pub fn entry_door_info<W: ArenaBitsServices>() -> ActorInfo<W> {
    ActorInfo {
        actor_id: ENTRY_DOOR,
        first_update: Some(entry_door_first_update::<W>),
        ..door_info()
    }
}

/// The breakable piece's descriptor.
#[doc(alias = "chbigterrysbits_entrypoint_1")]
pub fn breakable_info<W: ArenaBitsServices>() -> ActorInfo<W> {
    ActorInfo {
        actor_id: BREAKABLE,
        update: Some(breakable_update::<W>),
        alternative_update: Some(|world, actor| world.follow_path(actor)),
        draw: Some(|world, actor, list| world.set_standard_draw(actor, list)),
        handlers: Some(HandlersRef::DAMAGEABLE),
        first_update: Some(breakable_first_update::<W>),
        on_message: Some(breakable_on_message::<W>),
        ..ActorInfo::default()
    }
}

/// The exit door's descriptor.
#[doc(alias = "chbigterrysbits_entrypoint_2")]
pub fn exit_door_info<W: ArenaBitsServices>() -> ActorInfo<W> {
    ActorInfo {
        actor_id: EXIT_DOOR,
        first_update: Some(exit_door_first_update::<W>),
        ..door_info()
    }
}

/// Lays a door into its slope and builds it; whether there is a door to set up.
///
/// # Panics
///
/// If the door has no marker.
fn build_door<W: ArenaBitsServices>(
    world: &mut W,
    actor: ActorIndex,
    yaw: f32,
    pitch: f32,
    options: DoorOptions,
) -> bool {
    set_draw_layer(world.framework_mut(), actor, DrawLayer(0));
    let start = door::make_sliding(world, actor, yaw, pitch + 90.0, SLIDE, options, None);
    if start.exists() {
        door::set_move_time(world, actor, MOVE_SECONDS);
        door::set_open_delay(world, actor, OPEN_DELAY_SECONDS);
    }
    start.exists()
}

/// Builds the entry door. It is closed for Mumbo and in the ending cutscene. In a replay it closes
/// at once if the player has not met Terry yet.
///
/// # Panics
///
/// If the door has no marker.
#[doc(alias = "func_80800024_chbigterrysbits")]
pub fn entry_door_first_update<W: ArenaBitsServices>(world: &mut W, actor: ActorIndex) {
    let is_replay = world.in_replay_mode();
    let has_met_terry = world.progress_flag(MET);
    let player = world.main_player();
    if world.has_transformation_in(player, TransformationId::MUMBO.mask())
        || world.ending_cutscene_runs()
    {
        start_animation(world, actor, CLOSED);
    }
    world.actors_mut().get_mut(actor).rotation.x = ENTRY_DOOR_PITCH;
    if build_door(world, actor, 0.0, ENTRY_DOOR_PITCH, ENTRY_DOOR_OPTIONS) {
        door::use_sound_preset(world, actor, ENTRY_DOOR_SOUNDS);
    }
    if !world.ending_cutscene_runs() && is_replay && !has_met_terry {
        send_message(world, actor, door::messages::CLOSE, 0);
    }
}

/// Builds the exit door, which stands open once Terry is beaten. The ending cutscene has none.
///
/// # Panics
///
/// If the door has no marker.
#[doc(alias = "func_8080029C_chbigterrysbits")]
pub fn exit_door_first_update<W: ArenaBitsServices>(world: &mut W, actor: ActorIndex) {
    let is_beaten = world.progress_flag(BEATEN_FLAG);
    let is_replay = world.in_replay_mode();
    if world.ending_cutscene_runs() {
        world.framework_mut().mark_for_deletion(actor);
        return;
    }
    if is_beaten && !is_replay {
        start_animation(world, actor, OPEN);
    }
    let rotation = &mut world.actors_mut().get_mut(actor).rotation;
    rotation.x = EXIT_DOOR_PITCH;
    let yaw = rotation.y;
    build_door(world, actor, yaw, EXIT_DOOR_PITCH, EXIT_DOOR_OPTIONS);
}

/// The ending cutscene has no breakable piece.
#[doc(alias = "func_80800130_chbigterrysbits")]
pub fn breakable_first_update<W: ArenaBitsServices>(world: &mut W, actor: ActorIndex) {
    if world.ending_cutscene_runs() {
        world.framework_mut().mark_for_deletion(actor);
    }
}

/// The drilled piece shakes for as long as the player drills, and then breaks.
#[doc(alias = "func_80800160_chbigterrysbits")]
pub fn breakable_update<W: ArenaBitsServices>(world: &mut W, actor: ActorIndex) {
    let state = AnimationIndex(world.actors().get(actor).territory.kind_state());
    if state == DRILLED && world.shake_if_drilled(actor, SHAKE) {
        break_open(world, actor);
    }
}

/// The player's drill sets the piece shaking; a shot breaks it.
///
/// # Panics
///
/// If the piece is struck without a striker.
#[doc(alias = "func_808001A8_chbigterrysbits")]
pub fn breakable_on_message<W: ArenaBitsServices>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    argument: i32,
) -> i32 {
    match message {
        Message::STRUCK => {
            let striker = word_marker(argument.cast_unsigned()).expect("a strike has a marker");
            if world.is_drilled_by(actor, striker) {
                world.actors_mut().get_mut(actor).set_active(true);
                start_animation(world, actor, DRILLED);
            }
        }
        Message::SHOT => break_open(world, actor),
        _ => return 0,
    }
    1
}

/// Bursts the piece for good.
#[doc(alias = "func_8080022C_chbigterrysbits")]
pub fn break_open<W: ArenaBitsServices>(world: &mut W, actor: ActorIndex) {
    let position = world.actors().get(actor).position;
    let mut centre = position;
    centre.y -= BURST_DEPTH;
    world.explode(actor, Some(&centre), BURST_OPTIONS);
    let sound = world.content().bosses.terry.arena_bits.break_sound;
    play_one_shot(world, actor, Some(&position), sound);
    world.set_progress_flag(BROKEN);
}
