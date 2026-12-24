//! The scene after the fight with [Terry](super) (TU `ch/dino/boss.c`, overlay `chdinoboss`, its
//! second kind, actor 0x3D8).
//!
//! The kind draws nothing. While the cutscene of the beaten Terry runs, it shows two camera shots
//! in the nest, goes on to the cutscene's second map for a last shot there, and ends the cutscene.
//! In the nest of a beaten Terry it then leaves the reward, a flight pad.
//!
//! | Original | Rust |
//! |---|---|
//! | `chdinoboss_entrypoint_1` | [`aftermath_info`] (with the registration [`aftermath_kinds`]) |
//! | `func_808025E8_chdinoboss` | [`first_update`] |
//! | `func_80802684_chdinoboss` | [`update`] |
//! | `func_808026D0_chdinoboss` | [`on_message`] |
//! | `func_80802864_chdinoboss` | [`spawn_reward`] |
//!
//! - **The spawn hook** of the descriptor is the framework's own (`func_80107C2C`); the kind sets
//!   the others.
//! - **\[O5\] The countdown** gets more arguments in the C than it takes; nobody reads them.
//! - **\[A\] A flight pad that could not be spawned** stops the port (the original writes through the
//!   null pointer); it is never hit.

use super::{AFTERMATH_CUTSCENE, BEATEN_FLAG, COMMENT_OPTIONS, NEST, OVERLAY, SPEAKER};
use crate::interactables::kind_data;
use crate::kind::{ActorInfo, KindEntry, KindState, local, local_mut};
use crate::state::ContentWorld;
use bt_core::math::vec3::Vec3;
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::draw::draw_nothing;
use bt_game_core::actors::framework::kind::{ActorId, KindDataRef};
use bt_game_core::actors::framework::kit::find::first_of_id;
use bt_game_core::actors::framework::markers::MarkerId;
use bt_game_core::actors::framework::messages::Message;
use bt_game_core::actors::framework::spawn::spawn_at_point;
use bt_game_core::actors::framework::world::ActorWorld;
use bt_game_core::subsystems::camera::pod::PodFlags;
use bt_game_core::subsystems::effects::appear_fx::{AppearFlags, AppearKind};
use bt_game_core::subsystems::progress::GameFlag;
use bt_game_core::world::manager::MapId;

/// Where the descriptor lies: `D_80802B88_chdinoboss`.
pub const AFTERMATH_DATA: KindDataRef = kind_data(OVERLAY, 0x8080_2B88);
/// The actor id of the scene.
pub const AFTERMATH: ActorId = ActorId(0x3D8);
/// The reward: a flight pad.
const FLIGHT_PAD: ActorId = ActorId(0x234);

/// The map of the cutscene's last shot, and the one the game goes on in.
const LAST_SHOT_MAP: MapId = MapId(0x115);
const RETURN_MAP: MapId = MapId(0x113);

/// The first nodes of the scene's shots: Terry's words, the flight pad, and the last one.
const WORDS_SHOT: i32 = 0x1D;
const FLIGHT_PAD_SHOT: i32 = 0x25;
const LAST_SHOT: i32 = 4;
const SHOT_FLAGS: PodFlags =
    PodFlags(PodFlags::HOLD_AT_END.0 | PodFlags::NO_SKIP.0 | PodFlags::LETTERBOX_IN_AT_ONCE.0);

/// What Terry says, and the seconds after which the flight pad appears.
const WORDS: u32 = 0x17FB;
const FLIGHT_PAD_DELAY: f32 = 0.8;

const FLIGHT_PAD_YAW: i32 = 90;
const FLIGHT_PAD_SCALE: f32 = 0.8;
const APPEAR_FLAGS: AppearFlags = AppearFlags(AppearFlags::SOUND | AppearFlags::FADE_TARGET);
const APPEAR_KIND: AppearKind = AppearKind(2);

/// The replies to the end of a shot: the camera goes on with the next shot, or it is done.
const NEXT_SHOT: i32 = 4;
const SHOTS_OVER: i32 = 2;

/// The scene's state in the local block.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct AftermathLocal {
    /// The shot that runs (+0x28; -1 for none).
    pub shot: Option<i32>,
}

impl KindState for AftermathLocal {}

/// The ROM content of the scene.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct AftermathData {
    /// Where the flight pad appears (`D_80802CA8_chdinoboss`).
    pub flight_pad_place: Vec3,
}

/// What the scene asks of the world besides the actors and the content: one method per original
/// callee whose port item's bound lies outside `ActorWorld` (rule 19a).
pub trait AftermathServices: ActorWorld + ContentWorld {
    /// `func_800DA298`: whether a progress flag is set (`Progress::get`; bound `ProgressWorld`).
    fn progress_flag(&mut self, flag: GameFlag) -> bool;
    /// `func_800EA05C`: the map the world is in (`Manager::current_map`; bound `ManagerWorld`).
    fn current_map(&mut self) -> MapId;
    /// `func_800D9078`: counts a timer down; whether it has just run out (`FrameTime::step_timer`;
    /// bound `EngineWorld`).
    fn step_timer(&mut self, timer: &mut f32) -> bool;
    /// `_glcutDll_entrypoint_19`: whether a cutscene runs (`cutscene::director::cutscene_runs`;
    /// bound `DirectorBounds`).
    fn cutscene_runs(&mut self, cutscene: i32) -> bool;
    /// `_glcutDll_entrypoint_24`: starts a cutscene and keeps the music's settings
    /// (`cutscene::director::start_cutscene_keeping_music`; bound `DirectorBounds`).
    fn start_cutscene_keeping_music(
        &mut self,
        cutscene_map: MapId,
        return_map: Option<MapId>,
        cutscene: Option<i32>,
    );
    /// `_glcutDll_entrypoint_17`: ends the cutscene (`cutscene::director::end_cutscene`; bound
    /// `DirectorBounds`).
    fn end_cutscene(&mut self);
    /// `_capod_entrypoint_13`: puts the main camera into a pod with a node camera
    /// (`pod::main_enter_pod_with_node_camera`; bound `PodWorld`).
    fn main_enter_pod_with_node_camera(
        &mut self,
        track: Option<MarkerId>,
        target: Option<MarkerId>,
        node: i32,
        flags: PodFlags,
    ) -> bool;
    /// `_capod_entrypoint_14`: releases the main camera's pod (`pod::main_release_pod`; bound
    /// `PodWorld`).
    fn main_release_pod(&mut self, keep_view: bool) -> i32;
    /// `_subaddiedialog_entrypoint_11`: starts a dialog (`talk::start_dialog`; bound
    /// `DialogWorld`).
    fn start_dialog(
        &mut self,
        owner: Option<MarkerId>,
        dialog: u32,
        options: u32,
        camera_target: Option<&Vec3>,
        argument: i16,
    ) -> u32;
    /// `func_80108B04`: sends the actor [`Message::AFTER_LOOP`] once the actors have run
    /// (`spawn::defer_message`; bound `DeferredWorld`).
    fn defer_message(&mut self, actor: ActorIndex, argument: u32);
    /// `_chappearfx_entrypoint_1`: the effect with which an actor appears
    /// (`appear_fx::appear_effect`; bound `AppearBounds`).
    fn appear_effect(
        &mut self,
        target: ActorIndex,
        flags: AppearFlags,
        kind: AppearKind,
        size_scale: f32,
    );
    /// `func_80105834`: moves an actor along its path (`paths::follower::follow_path`; bound
    /// `PathsEnv`).
    fn follow_path(&mut self, actor: ActorIndex);
}

/// The kind of this module, with the actor id it is registered under.
pub fn aftermath_kinds<W: AftermathServices>() -> Vec<(ActorId, KindEntry<W>)> {
    vec![(
        AFTERMATH,
        KindEntry {
            data: AFTERMATH_DATA,
            info: aftermath_info::<W>,
        },
    )]
}

/// The scene's descriptor.
#[doc(alias = "chdinoboss_entrypoint_1")]
pub fn aftermath_info<W: AftermathServices>() -> ActorInfo<W> {
    ActorInfo {
        actor_id: AFTERMATH,
        update: Some(update::<W>),
        alternative_update: Some(|world, actor| world.follow_path(actor)),
        draw: Some(draw_nothing::<W>),
        first_update: Some(first_update::<W>),
        on_message: Some(on_message::<W>),
        ..ActorInfo::default()
    }
}

/// Stays for the cutscene. Without it, a beaten Terry's nest that has no flight pad yet gets one;
/// anywhere else there is nothing to do.
#[doc(alias = "func_808025E8_chdinoboss")]
pub fn first_update<W: AftermathServices>(world: &mut W, actor: ActorIndex) {
    let map = world.current_map();
    show(world, actor, None);
    if world.cutscene_runs(AFTERMATH_CUTSCENE) {
        return;
    }
    let is_reward_due = world.progress_flag(BEATEN_FLAG)
        && map == NEST
        && first_of_id(world.framework(), FLIGHT_PAD.0.into()).is_none();
    if is_reward_due {
        world.defer_message(actor, 0);
    } else {
        world.framework_mut().mark_for_deletion(actor);
    }
}

/// Sends for the flight pad a moment after Terry's words have begun.
#[doc(alias = "func_80802684_chdinoboss")]
pub fn update<W: AftermathServices>(world: &mut W, actor: ActorIndex) {
    let mut timer = world.actors().get(actor).timer;
    let has_run_out = world.step_timer(&mut timer);
    world.actors_mut().get_mut(actor).timer = timer;
    if has_run_out && local::<W, AftermathLocal>(world, actor).shot == Some(WORDS_SHOT) {
        world.defer_message(actor, 0);
    }
}

/// The scene's messages: a map of the cutscene is there, a shot is over, the flight pad is due.
#[doc(alias = "func_808026D0_chdinoboss")]
pub fn on_message<W: AftermathServices>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    argument: i32,
) -> i32 {
    match message {
        Message::SHOT_END => shot_over(world, actor, argument),
        Message::AFTER_LOOP => {
            spawn_reward(world, actor, argument);
            1
        }
        Message::MAP_LOADED => {
            let map = world.current_map();
            if argument != AFTERMATH_CUTSCENE {
                return 0;
            }
            match map {
                NEST => say_words(world, actor),
                LAST_SHOT_MAP => {
                    show(world, actor, Some(LAST_SHOT));
                    enter_shot(world, actor, LAST_SHOT);
                }
                _ => {}
            }
            1
        }
        _ => 0,
    }
}

/// The first shot: Terry's words. The flight pad appears during it.
fn say_words<W: AftermathServices>(world: &mut W, actor: ActorIndex) {
    world.actors_mut().get_mut(actor).timer = FLIGHT_PAD_DELAY;
    show(world, actor, Some(WORDS_SHOT));
    let marker = world.actors().get(actor).marker;
    world.start_dialog(marker, WORDS, COMMENT_OPTIONS, None, SPEAKER);
    enter_shot(world, actor, WORDS_SHOT);
}

/// What follows a shot of the scene; the reply to the camera.
fn shot_over<W: AftermathServices>(world: &mut W, actor: ActorIndex, shot: i32) -> i32 {
    match shot {
        WORDS_SHOT => {
            world.main_release_pod(false);
            enter_shot(world, actor, FLIGHT_PAD_SHOT);
            show(world, actor, Some(FLIGHT_PAD_SHOT));
            return NEXT_SHOT;
        }
        FLIGHT_PAD_SHOT => {
            world.start_cutscene_keeping_music(
                LAST_SHOT_MAP,
                Some(RETURN_MAP),
                Some(AFTERMATH_CUTSCENE),
            );
            show(world, actor, None);
        }
        LAST_SHOT => {
            world.end_cutscene();
            show(world, actor, None);
        }
        _ => {}
    }
    SHOTS_OVER
}

/// Notes the shot that runs.
fn show<W: ActorWorld>(world: &mut W, actor: ActorIndex, shot: Option<i32>) {
    local_mut::<W, AftermathLocal>(world, actor).shot = shot;
}

fn enter_shot<W: AftermathServices>(world: &mut W, actor: ActorIndex, node: i32) {
    let marker = world.actors().get(actor).marker;
    world.main_enter_pod_with_node_camera(marker, None, node, SHOT_FLAGS);
}

/// Puts the flight pad into the nest: before the player's eyes in the cutscene, else silently, and
/// then the scene is over. Only a call without an argument does.
///
/// # Panics
///
/// If the flight pad could not be spawned (the original writes through the null pointer).
#[doc(alias = "func_80802864_chdinoboss")]
pub fn spawn_reward<W: AftermathServices>(world: &mut W, actor: ActorIndex, argument: i32) {
    if argument != 0 {
        return;
    }
    let place = world.content().bosses.terry.aftermath.flight_pad_place;
    let flight_pad = spawn_at_point(world, FLIGHT_PAD, &place, FLIGHT_PAD_YAW)
        .expect("terry aftermath: reward spawn failed");
    world
        .actors_mut()
        .get_mut(flight_pad)
        .set_scale(FLIGHT_PAD_SCALE);
    if world.cutscene_runs(AFTERMATH_CUTSCENE) {
        world.appear_effect(flight_pad, APPEAR_FLAGS, APPEAR_KIND, 1.0);
    } else {
        world.framework_mut().mark_for_deletion(actor);
    }
}

#[cfg(test)]
mod tests;
