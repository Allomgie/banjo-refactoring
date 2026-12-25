//! The lift out of the arena of [Hag 1](super) (`overlays/ch/digger/bossdoor.c`).
//!
//! The lift is a part of the map's own mesh, which the actor shifts by its height. During the fight
//! it is out of sight below the floor. Gruntilda's defeat has it rise with the main player on it;
//! the button on it then takes the player down again and out to Cauldron Keep.
//!
//! | Original | Rust |
//! |---|---|
//! | `chdiggerbossdoor_entrypoint_0` | [`entry`] |
//! | `chdiggerbossdoor_entrypoint_1` | [`MeshKernel::AddPositionY`], which [`shift_map`] runs |
//! | `func_8080000C_chdiggerbossdoor` | [`first_update`] |
//! | `func_808000B0_chdiggerbossdoor` | [`update`] |
//! | `func_808002A8_chdiggerbossdoor` | [`on_remove`] |
//! | `func_808002E8_chdiggerbossdoor` | [`on_message`] |
//! | `func_80800370_chdiggerbossdoor` | [`shift_map`] |
//!
//! - **The lift rises in state 2 and sinks in state 4**: the timer of a ride runs down to 0, where the
//!   height is 0 and 500 below it. The decompilation's comments have it lower after the fight.
//! - **The kind value** of the actor's ids holds whether the lift's camera shot runs.
//! - **The height is read before the vertices are run through**: the original's callback looks the
//!   lift up by its marker for every run of vertices, and nothing changes the height in between.
//! - The descriptor's standard slots, the path follower's empty hook (`func_80102EC0`) and the spawn
//!   (`func_80107C2C`), are not named here.

use super::messages;
use crate::actor_ids::HAG1_EXIT_LIFT;
use crate::interactables::kind_data;
use crate::kind::{ActorInfo, KindDataRef, KindEntry, KindState, local, local_mut};
use crate::state::ContentWorld;
use bt_core::math::float::truncate_to_i32;
use bt_core::math::scalar::remap_cosine_eased;
use bt_core::math::vec3::Vec3;
use bt_core::time::FrameTime;
use bt_game_core::actors::framework::animation::playback::AnimationIndex;
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::kind::{ActorHook, ActorId, MessageHook};
use bt_game_core::actors::framework::kit::audio::SoundDesc;
use bt_game_core::actors::framework::markers::MarkerId;
use bt_game_core::actors::framework::messages::{Message, send_message};
use bt_game_core::actors::framework::world::{ActorWorld, MeshGroupsRef};
use bt_game_core::actors::player::{PlayerSlot, TransformationMask};
use bt_game_core::subsystems::camera::pod::PodFlags;
use bt_game_core::subsystems::progress::GameFlag;
use bt_game_core::world::manager::MapId;
use bt_game_core::world::mesh_fx::MeshKernel;
use bt_game_core::world::scene::MapLayer;
use bt_input::controller::Button;
use bt_render::gfx::display_list::DisplayList;

/// The descriptor (`D_80800430_chdiggerbossdoor`).
pub const DESCRIPTOR: KindDataRef = kind_data(378, 0x8080_0430);

/// The states, which are the animations of the kind.
pub mod state {
    use super::AnimationIndex;

    /// Waiting for Gruntilda's defeat, and after the ride down.
    pub const IDLE: AnimationIndex = AnimationIndex(1);
    /// Rising to the floor of the arena.
    pub const RISING: AnimationIndex = AnimationIndex(2);
    /// At the floor, ready for the ride.
    pub const READY: AnimationIndex = AnimationIndex(3);
    /// Riding down with the player.
    pub const SINKING: AnimationIndex = AnimationIndex(4);
}

/// Gruntilda has been beaten.
const GRUNTILDA_BEATEN: GameFlag = GameFlag(0x43);
/// The entrance of the arena at which the lift is below the floor.
const FIGHT_ENTRANCE: i16 = 6;
/// The height of the lift below the floor; its mesh is modelled at the floor.
const SUNK: f32 = -500.0;
/// The seconds of a ride.
const RIDE: f32 = 6.0;
/// The group of the map's mesh that is the lift.
const LIFT_MESH: i16 = 1;
/// The bit of the floor's flags that marks the lift's surface.
const LIFT_FLOOR: u32 = 1 << 28;
/// Cauldron Keep and the exit the ride ends at.
const DESTINATION: (MapId, i32) = (MapId(0x15D), 5);
/// The node of the camera's shot of the lift's coming, and its flags.
const RISE_SHOT: (i32, PodFlags) = (
    0x55,
    PodFlags(PodFlags::FREEZE_PLAYER.0 | PodFlags::LETTERBOX_IN_AT_ONCE.0),
);
/// The node of the camera's shot of the ride down, and its flags.
const SINK_SHOT: (i32, PodFlags) = (0x54, PodFlags::FREEZE_PLAYER);

/// The callees of the lift that leave the content: one method each, named as the port item it stands
/// for.
pub trait ExitLiftServices: ActorWorld {
    /// `func_800D9078`: the timers step by the time of the last frame (`EngineWorld::frame_time`;
    /// bound `EngineWorld`).
    fn frame_time(&self) -> &FrameTime;

    /// `func_800EA090`: the entrance the map was entered at (`ManagerWorld::map_entrance`; bound
    /// `ManagerWorld`).
    fn map_entrance(&mut self) -> i16;

    /// `func_800DA298`: whether a progress flag is set (`ProgressWorld::progress_flag`; bound
    /// `ProgressWorld`).
    fn progress_flag(&mut self, flag: GameFlag) -> bool;

    /// `func_800F54E4`: the main player (`Roster::main`; bound `PartyWorld`).
    fn main_player(&mut self) -> PlayerSlot;

    /// `func_800F8294`: puts a player at a place (`player::lifecycle::place`; bound `PlayersState +
    /// LifecycleWorld + CameraWorld`).
    fn place_player(&mut self, player: PlayerSlot, position: &Vec3);

    /// `func_800F55FC`: the flags of the floor a player stands on (`PartyWorld::floor_flags_of`;
    /// bound `PartyWorld`).
    fn floor_flags_of(&mut self, player: PlayerSlot) -> u32;

    /// `func_80016B30`: the frames a button of a pad has been held (`Controller::hold_frames`; the
    /// controller is the host's).
    fn hold_frames(&mut self, pad: usize, button: Button) -> i32;

    /// `func_800F4BB8`: whether the player can talk now, for a talk with the button
    /// (`lifecycle::queries::can_talk_on_button`; bound `PlayersState + PlayerWorld +
    /// PlayerStatesWorld + SessionWorld`).
    fn can_talk_on_button(
        &mut self,
        player: PlayerSlot,
        forms: TransformationMask,
        classes: u32,
    ) -> bool;

    /// `_capod_entrypoint_21`: enters the main camera's pod with a fixed camera
    /// (`pod::main_enter_pod_with_fixed_camera`; bound `PodWorld`).
    fn main_enter_pod_with_fixed_camera(
        &mut self,
        track: Option<MarkerId>,
        target: Option<MarkerId>,
        node: i32,
        flags: PodFlags,
    ) -> bool;

    /// `_capod_entrypoint_22`: releases the main camera's pod (`pod::main_release_pod`; bound
    /// `PodWorld`).
    fn main_release_pod(&mut self, keep_view: bool) -> i32;

    /// `_gcgoto_entrypoint_1`: goes to an exit of a map (`transit::goto::warp_to`; bound
    /// `GotoServices`).
    fn warp_to(&mut self, map: MapId, exit: i32);

    /// `func_80101FDC`: starts an animation, which is also the state (`playback::start_animation`;
    /// bound `AnimationWorld + EngineWorld`).
    fn start_animation(&mut self, actor: ActorIndex, index: AnimationIndex);

    /// `_subaddieaudioloop_entrypoint_4`: starts, keeps or stops the actor's loop sound
    /// (`kit::audio::update_loop_sound`; bound `ActorWorld + SoundWorld`).
    fn update_loop_sound(
        &mut self,
        actor: ActorIndex,
        position: &Vec3,
        enable: bool,
        sound: SoundDesc,
    ) -> bool;

    /// `func_800BEA88`: the mesh groups of a layer of the map (`SceneWorld::map_layer_mesh_groups`;
    /// bound `SceneWorld`).
    fn map_layer_mesh_groups(&mut self, layer: MapLayer) -> Option<MeshGroupsRef>;

    /// `_glid_entrypoint_0`: runs a kernel over the vertices of a mesh group
    /// (`ModelRenderWorld::run_mesh_kernel`; bound `ModelRenderWorld`).
    fn run_mesh_kernel(&mut self, groups: MeshGroupsRef, mesh: i16, kernel: MeshKernel);

    /// `func_80101870`: the standard draw of an actor (`model_draw::set_standard_draw`; bound
    /// `DrawWorld + ManagerWorld`).
    fn set_standard_draw(&mut self, actor: ActorIndex, list: &mut DisplayList);
}

/// What the functions of the lift need of the world.
pub trait ExitLiftWorld: ExitLiftServices + ContentWorld {}

impl<W: ExitLiftServices + ContentWorld> ExitLiftWorld for W {}

/// The ROM content of the lift.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ExitLiftData {
    /// `D_80800478_chdiggerbossdoor`: the sound of the moving lift.
    pub motor: SoundDesc,
}

/// The lift's local block.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ExitLiftLocal {
    /// How far the mesh is shifted up from where it is modelled (word 4).
    pub height: f32,
}

impl KindState for ExitLiftLocal {}

/// Whether the lift's camera shot runs.
fn has_shot<W: ActorWorld>(world: &W, actor: ActorIndex) -> bool {
    world.actors().get(actor).ids.kind_value() != 0
}

/// Notes whether the lift's camera shot runs.
fn set_has_shot<W: ActorWorld>(world: &mut W, actor: ActorIndex, runs: bool) {
    let ids = &mut world.actors_mut().get_mut(actor).ids;
    ids.set_kind_value(u32::from(runs));
}

/// Starts a camera shot of the lift.
fn start_shot<W: ExitLiftWorld>(world: &mut W, actor: ActorIndex, (node, flags): (i32, PodFlags)) {
    let marker = world.actors().get(actor).marker;
    world.main_enter_pod_with_fixed_camera(marker, None, node, flags);
}

/// The lift's first update. At the entrance of the fight it is below the floor; if Gruntilda is
/// beaten already, it comes up at once with the player.
#[doc(alias = "func_8080000C_chdiggerbossdoor")]
pub fn first_update<W: ExitLiftWorld>(world: &mut W, actor: ActorIndex) {
    local_mut::<W, ExitLiftLocal>(world, actor).height = 0.0;
    if world.map_entrance() != FIGHT_ENTRANCE {
        return;
    }
    local_mut::<W, ExitLiftLocal>(world, actor).height = SUNK;
    if world.progress_flag(GRUNTILDA_BEATEN) {
        shift_map(world, actor);
        send_message(world, actor, messages::RAISE_LIFT, 0);
        let player = world.main_player();
        let position = world.actors().get(actor).position;
        world.place_player(player, &position);
        start_shot(world, actor, RISE_SHOT);
        set_has_shot(world, actor, true);
    }
}

/// A frame of the lift: the ride up, the wait for the player's button, or the ride down to the warp.
#[doc(alias = "func_808000B0_chdiggerbossdoor")]
pub fn update<W: ExitLiftWorld>(world: &mut W, actor: ActorIndex) {
    let player = world.main_player();
    let current = AnimationIndex(world.actors().get(actor).territory.kind_state());
    let moving = match current {
        state::RISING => rise(world, actor, player),
        state::SINKING => sink(world, actor),
        state::READY => {
            if wants_down(world, player) {
                start_shot(world, actor, SINK_SHOT);
                world.start_animation(actor, state::SINKING);
                set_has_shot(world, actor, true);
                world.actors_mut().get_mut(actor).timer = RIDE;
            }
            false
        }
        _ => false,
    };
    let position = world.actors().get(actor).position;
    let motor = world.content().bosses.hag1_exit_lift.motor;
    world.update_loop_sound(actor, &position, moving, motor);
    shift_map(world, actor);
}

/// Steps the ride's timer; whether the ride is over.
fn step_ride<W: ExitLiftWorld>(world: &mut W, actor: ActorIndex) -> bool {
    let time = *world.frame_time();
    time.step_timer(&mut world.actors_mut().get_mut(actor).timer)
}

/// A frame of the ride up, which carries the player; whether the lift still moves.
fn rise<W: ExitLiftWorld>(world: &mut W, actor: ActorIndex, player: PlayerSlot) -> bool {
    let over = step_ride(world, actor);
    if over {
        if world.progress_flag(GRUNTILDA_BEATEN) {
            world.main_release_pod(false);
            set_has_shot(world, actor, false);
        }
        world.start_animation(actor, state::READY);
    }
    let this = world.actors().get(actor);
    let height = remap_cosine_eased(this.timer, 0.0, RIDE, 0.0, SUNK);
    let mut place = this.position;
    place.y += height;
    local_mut::<W, ExitLiftLocal>(world, actor).height = height;
    world.place_player(player, &place);
    !over
}

/// A frame of the ride down, at whose end the player leaves the arena; whether the lift still moves.
fn sink<W: ExitLiftWorld>(world: &mut W, actor: ActorIndex) -> bool {
    let over = step_ride(world, actor);
    if over {
        let (map, exit) = DESTINATION;
        world.warp_to(map, exit);
        world.start_animation(actor, state::IDLE);
    }
    let timer = world.actors().get(actor).timer;
    local_mut::<W, ExitLiftLocal>(world, actor).height =
        remap_cosine_eased(timer, 0.0, RIDE, SUNK, 0.0);
    !over
}

/// Whether the player stands on the lift and has just pressed the button, with nothing in the way.
fn wants_down<W: ExitLiftWorld>(world: &mut W, player: PlayerSlot) -> bool {
    world.floor_flags_of(player) & LIFT_FLOOR != 0
        && world.hold_frames(0, Button::B) == 1
        && world.can_talk_on_button(player, TransformationMask(u32::MAX), 0)
}

/// Ends the camera shot of a lift that goes away.
#[doc(alias = "func_808002A8_chdiggerbossdoor")]
pub fn on_remove<W: ExitLiftWorld>(world: &mut W, actor: ActorIndex) {
    if has_shot(world, actor) {
        world.main_release_pod(false);
        set_has_shot(world, actor, false);
    }
}

/// The lift's messages: Gruntilda's defeat has it rise. Answers whether it took the message.
#[doc(alias = "func_808002E8_chdiggerbossdoor")]
pub fn on_message<W: ExitLiftWorld>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    _argument: i32,
) -> i32 {
    match message {
        messages::RAISE_LIFT => {
            if world.actors().get(actor).territory.kind_state() == state::IDLE.0 {
                world.start_animation(actor, state::RISING);
                world.actors_mut().get_mut(actor).timer = RIDE;
            }
        }
        Message::ACTIVATED => shift_map(world, actor),
        _ => return 0,
    }
    1
}

/// Shifts the lift's part of the map's mesh by the lift's height, if the map's model is there.
#[doc(alias = "func_80800370_chdiggerbossdoor")]
pub fn shift_map<W: ExitLiftWorld>(world: &mut W, actor: ActorIndex) {
    let Some(groups) = world.map_layer_mesh_groups(MapLayer::Opaque) else {
        return;
    };
    let height = truncate_to_i32(local::<W, ExitLiftLocal>(world, actor).height) as i16;
    world.run_mesh_kernel(groups, LIFT_MESH, MeshKernel::AddPositionY(height));
}

/// The lift's descriptor.
pub fn info<W: ExitLiftWorld>() -> ActorInfo<W> {
    ActorInfo {
        actor_id: HAG1_EXIT_LIFT,
        update: Some(update::<W> as ActorHook<W>),
        draw: Some(W::set_standard_draw),
        on_remove: Some(on_remove::<W>),
        first_update: Some(first_update::<W>),
        on_message: Some(on_message::<W> as MessageHook<W>),
        ..ActorInfo::default()
    }
}

/// The registry's entry of the lift: the descriptor and the hooks.
#[doc(alias = "chdiggerbossdoor_entrypoint_0")]
pub fn entry<W: ExitLiftWorld>() -> KindEntry<W> {
    KindEntry {
        data: DESCRIPTOR,
        info: info::<W>,
    }
}

/// The lift with the actor id it is registered under.
pub fn exit_lift_kinds<W: ExitLiftWorld>() -> Vec<(ActorId, KindEntry<W>)> {
    vec![(HAG1_EXIT_LIFT, entry::<W>())]
}
