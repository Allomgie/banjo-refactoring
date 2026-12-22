//! The wall crusher of Grunty Industries (TU `ch/factory/crusher.c`, overlay `chfactorycrusher`,
//! 14 functions; the crusher's switch is in [`switch`]): two wall halves slam together while the
//! player is in the corridor, with a shake, a rumble and a sound, until the flag 0x329 is set.
//!
//! Each half is an actor of its own (0x3BA); the two find each other as partners when they are
//! activated. A half's local block holds where it is open and where it is closed (the open
//! position moved by 500 units along its yaw), and how far it is between the two (the blend); its
//! data block 0 holds the box of its model, and whether the player was crushed.
//!
//! The halves are a state machine over the actor's state number: 1 waits for the player to come
//! into the corridor, 2 slams the walls together, 3 holds them, 4 draws them apart, and 5 holds
//! them where the blend is (a state the EMP controller of the level sets).
//!
//! | Original | Rust |
//! |---|---|
//! | `chfactorycrusher_entrypoint_0` | [`info`], [`entry`] |
//! | `func_80800018_chfactorycrusher` | [`first_update`] |
//! | `func_80800150_chfactorycrusher` | [`update`] |
//! | `func_80800580_chfactorycrusher` | [`on_message`] |
//! | `func_8080067C_chfactorycrusher` | [`draw`] |
//! | `func_808006CC_chfactorycrusher` | [`push_player_out`] |
//! | `func_80800738_chfactorycrusher` | [`player_in_corridor`] |
//! | `func_80800800_chfactorycrusher` | [`crush_player`] |
//! | `func_80800898_chfactorycrusher` | [`partner_of`] |
//! | `func_808008B8_chfactorycrusher` | [`place`] |
//! | `func_808008F0_chfactorycrusher` | [`keep_player_between`] |
//!
//! # Equivalence decisions
//!
//! - **\[D\] The partner** is looked up once at the top of the update, as the original holds the
//!   pointer: nothing in the update deletes an actor.
//! - **\[D\] The corridor's position** is an `Option<Vec3>` in place of an out-parameter: it is
//!   read only when the player is in the corridor.
//! - **\[D\] Crushing has no result**: the original's 1 or 0 has no reader.
//! - **\[O\] The partner is known** in the update and the message that reads it: the original
//!   reads the marker's actor through a null pointer before the activation found it; the port
//!   panics with a message of its own.
//! - **The standard slots.** The descriptor's other slots hold the framework's functions; the
//!   kind sets only its own hooks.

pub mod switch;
#[cfg(test)]
pub(crate) mod test_world;

use crate::interactables::kind_data;
use crate::kind::{ActorInfo, KindEntry, KindState, local, local_mut};
use crate::state::ContentWorld;
use bt_core::math::geometry::lerp;
use bt_core::math::scalar::{abs_f32, max_f32, min_f32, remap_cosine_eased};
use bt_core::math::vec3::{Vec3, add, add_assign_xz_direction, rotate_y};
use bt_game_core::actors::framework::animation::playback::AnimationIndex;
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::kind::ActorId;
use bt_game_core::actors::framework::kit::audio::SoundDesc;
use bt_game_core::actors::framework::kit::find::nearest_to_actor;
use bt_game_core::actors::framework::markers::{clear_prop_flag, replace_prop_flag, set_prop_flag};
use bt_game_core::actors::framework::messages::Message;
use bt_game_core::actors::framework::world::ActorWorld;
use bt_game_core::actors::player::{InterruptId, PlayerSlot, TransformationMask};
use bt_game_core::subsystems::camera::pod::PodFlags;
use bt_game_core::subsystems::camera::shakes::{ShakeAxis, ShakeRef};
use bt_game_core::subsystems::progress::GameFlag;
use bt_render::gfx::display_list::DisplayList;

use crate::interactables::switch::SwitchServices;

/// The overlay `chfactorycrusher`'s place in the overlay table, and where the descriptors lie in
/// it (`D_80800A50_chfactorycrusher`, `D_80800A98_chfactorycrusher`).
const OVERLAY: u16 = 290;
const DESCRIPTOR: u32 = 0x8080_0A50;
const SWITCH_DESCRIPTOR: u32 = 0x8080_0A98;

/// The actor ids the kinds are registered under.
pub const WALL_CRUSHER: ActorId = ActorId(0x3BA);
pub const WALL_CRUSHER_SWITCH: ActorId = ActorId(0x3BB);

/// The actor the crushers tell when they catch the player or let him go (the level's EMP
/// controller, 5d-1).
const CONTROLLER: ActorId = ActorId(0x3EE);

/// The messages of the module.
pub mod messages {
    use bt_game_core::actors::framework::messages::Message;

    /// 0xB9: the crusher caught the player. Sent to the controller.
    pub const CAUGHT: Message = Message(0xB9);

    /// 0xBA: the crusher let the player go. Sent to the controller.
    pub const RELEASED: Message = Message(0xBA);
}

/// The flag that stops the crushers.
const STOPPED: GameFlag = GameFlag(0x329);
/// How far a half's closed position is from its open one, along its yaw.
const CLOSING_DISTANCE: f32 = 500.0;
/// The placement value (50) of the pair of halves that runs the corridor: the other pairs are put
/// to sleep at their first update, and the camera shakes when this pair's walls meet.
const CORRIDOR_PAIR: u32 = 50;

/// The states of the halves, which are also their animations.
const IDLE: u32 = 1;
const SLAMMING: u32 = 2;
const HOLDING: u32 = 3;
const OPENING: u32 = 4;
const PARKED: u32 = 5;
/// The animation a half starts with when it moves.
const STARTING_ANIMATION: AnimationIndex = AnimationIndex(6);

/// The seconds: the slam, the hold after it, the opening, and the wait before the next slam when
/// the player was caught.
const SLAM_TIME: f32 = 0.25;
const HOLD_TIME: f32 = 0.35;
const OPEN_TIME: f32 = 1.5;
const RETRY_TIME: f32 = 2.0;

/// The corridor the player is caught in: its bounds in x and z.
const CORRIDOR_X: (f32, f32) = (-2350.0, 3550.0);
const CORRIDOR_Z: (f32, f32) = (3400.0, 4600.0);

/// The forms that are not squashed (the transformations of the mask 0x10000), and the health
/// at which the player is.
const SAFE_FORMS: TransformationMask = TransformationMask(0x1_0000);
const LAST_HEALTH: i32 = 1;
/// The camera's shots that show the player caught, by the side of the walls he is on.
const SHOT_FROM_LEFT: i32 = 0x22;
const SHOT_FROM_RIGHT: i32 = 0x1E;
/// The flags of the camera's shot of the catch: none.
const NO_FLAGS: PodFlags = PodFlags(0);
/// The interrupt that squashes the player.
const SQUASH: InterruptId = InterruptId(0x5C);

/// The camera that is farther than this from the walls does not see them.
const DRAW_DISTANCE_Z: f32 = 2500.0;

/// The shake the meeting walls make: its amplitude, its decay, and the distances it reaches.
const SHAKE_AMPLITUDE: f32 = 80.0;
const SHAKE_DECAY: f32 = 0.85;
const SHAKE_NEAR: f32 = 2000.0;
const SHAKE_FAR: f32 = 8000.0;
/// The rumble: the farthest the camera may be to feel it (the focus distance and the camera's
/// line), its scale, and its least strength and duration.
const RUMBLE_FOCUS: f32 = 800.0;
const RUMBLE_LINE_Z: f32 = 4000.0;
const RUMBLE_SCALE: f32 = 2.75;
const RUMBLE_THRESHOLD: f32 = 0.25;
const RUMBLE_DURATION: f32 = 0.35;

/// The crusher's ROM content.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct WallCrusherData {
    /// `D_80800AE0_chfactorycrusher`: the sound of the walls meeting.
    pub slam_sound: SoundDesc,
}

/// The local block of a half (words 0 to 7): where it is open and where it is closed, and the
/// blend between the two. The EMP controller reaches the blend and the state through
/// [`crusher_blend`], [`set_crusher_blend`] and [`set_crusher_state`].
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CrusherWalls {
    /// Words 0 to 2: where the half is when the walls are open.
    pub open_position: Vec3,
    /// Words 4 to 6: where it is when they are closed.
    pub closed_position: Vec3,
    /// Word 7: how far from open to closed, 0 to 1.
    pub blend: f32,
}

impl KindState for CrusherWalls {}

/// The data block 0 of a half (28 bytes): the box of its model as offsets from its position,
/// and whether the walls crushed the player.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CrusherBox {
    /// Bytes 0 to 11: the box's least corner.
    pub min_offset: Vec3,
    /// Bytes 12 to 23: its greatest corner.
    pub max_offset: Vec3,
    /// Byte 24: whether the player was crushed (the original writes 0 and 1).
    pub player_crushed: bool,
}

impl KindState for CrusherBox {}

/// What the crushers ask of the game outside the content, one method per original callee that
/// is not reached directly (rule 19a: decided by the bound of the port item). The switch
/// library's services are the base.
pub trait WallCrusherServices: SwitchServices + ContentWorld {
    /// `func_80101FDC`: starts an animation of the actor, which is also its state
    /// (`animation::playback::start_animation`; bound `AnimationWorld + EngineWorld`).
    fn start_animation(&mut self, actor: ActorIndex, index: AnimationIndex);

    /// `func_80104004`: the corners of the model's box at the actor's scale
    /// (`metrics::scaled_model_bounds`; bound `ResourceWorld`).
    fn scaled_model_bounds(&mut self, actor: ActorIndex) -> Option<(Vec3, Vec3)>;

    /// `func_800F6478`: whether a player can be seen and caught
    /// (`queries::is_noticeable`; bound `PlayersState + PlayerWorld + PlayerCollisionWorld +
    /// ManagerWorld`).
    fn is_noticeable(&mut self, player: PlayerSlot) -> bool;

    /// `func_800F5A00`: a player's position (`Player::position`, read through
    /// `PlayersState`).
    fn player_position(&mut self, player: PlayerSlot) -> Vec3;

    /// `func_800F5578`: a player's health (`vitals::health`; bound `PlayersState`).
    fn health(&mut self, player: PlayerSlot) -> i32;

    /// `func_800F4D18`: pushes a player out of a box (`actions::push_out_of_box`; bound
    /// `PlayersState + BySlotServices`).
    fn push_out_of_box(&mut self, player: PlayerSlot, min: &Vec3, max: &Vec3);

    /// `func_80100094`: fetches the actor's data block `slot`; the typed block is then read
    /// from the actor (the original asks for it where it uses it).
    fn fetch_data_block(&mut self, actor: ActorIndex, slot: usize);

    /// `func_800F8418`: makes a player's next move lead to a point (`Player::move_to`, read
    /// through `PlayersState`).
    fn move_player_to(&mut self, player: PlayerSlot, target: &Vec3);

    /// `func_800F7B9C`: sends a player an interrupt (`state_machine::send_interrupt`; bound
    /// `PlayersState + StateTableWorld`).
    fn send_interrupt(&mut self, player: PlayerSlot, interrupt: InterruptId);

    /// `func_800E1610`: starts a camera shake whose source is at a point
    /// (`shakes::start_shake_at`; bound `CameraState + EngineWorld`).
    fn start_shake_at(
        &mut self,
        axis: ShakeAxis,
        amplitude: f32,
        decay: f32,
        position: &Vec3,
    ) -> ShakeRef;

    /// `func_800E148C`: sets the distances a camera shake reaches (`Shakes::set_range`, read
    /// through `CameraState`).
    fn set_shake_range(&mut self, shake: ShakeRef, near: f32, far: f32);

    /// `func_8010D640`: the main player's position while it plays and no cutscene runs, else the
    /// camera's (`player_sense::player_or_camera_position_in_play`; bound `ActorWorld +
    /// PlayerWorld + CutsceneWorld + ViewWorld`).
    fn player_or_camera_position_in_play(&mut self) -> Vec3;

    /// `func_80018820`: starts a constant rumble of a controller (`Rumble::request_constant`,
    /// read through `EngineWorld`).
    fn start_rumble(&mut self, channel: usize, intensity: f32, duration: f32);

    /// `_subaddieaudioquick_entrypoint_2`: plays a one-shot sound of an actor
    /// (`audio::play_one_shot`; bound `ActorWorld + SoundWorld`).
    fn play_one_shot(&mut self, actor: ActorIndex, position: Option<&Vec3>, sound: SoundDesc);

    /// `func_800E3980`: the current view's position (`View::position`).
    fn view_position(&mut self) -> Vec3;

    /// `func_80101870`: the standard draw of an actor (`model_draw::set_standard_draw`; bound
    /// `DrawWorld + ManagerWorld`).
    fn standard_draw(&mut self, actor: ActorIndex, list: &mut DisplayList);
}

/// What the kinds' functions need of the world: the services.
pub trait WallCrusherWorld: WallCrusherServices {}

impl<W: WallCrusherServices> WallCrusherWorld for W {}

/// The crusher's entry for the registry.
pub fn entry<W: WallCrusherWorld>() -> KindEntry<W> {
    KindEntry {
        data: kind_data(OVERLAY, DESCRIPTOR),
        info: info::<W>,
    }
}

/// The kinds of the module with the actor id each is registered under.
pub fn wall_crusher_kinds<W: WallCrusherWorld + switch::WallCrusherSwitchWorld>()
-> Vec<(ActorId, KindEntry<W>)> {
    vec![
        (WALL_CRUSHER, entry::<W>()),
        (WALL_CRUSHER_SWITCH, switch::entry::<W>()),
    ]
}

/// The descriptor of the crusher (`chfactorycrusher_entrypoint_0`).
#[doc(alias = "chfactorycrusher_entrypoint_0")]
pub fn info<W: WallCrusherWorld>() -> ActorInfo<W> {
    ActorInfo {
        update: Some(update::<W>),
        draw: Some(draw::<W>),
        first_update: Some(first_update::<W>),
        on_message: Some(on_message::<W>),
        ..ActorInfo::default()
    }
}

/// Whether the half's camera shot runs (the lifecycle word's second latch).
fn camera_running<W: ActorWorld>(world: &W, actor: ActorIndex) -> bool {
    world.actors().get(actor).lifecycle.kind_latch_2()
}

fn set_camera_running<W: ActorWorld>(world: &mut W, actor: ActorIndex, running: bool) {
    world
        .actors_mut()
        .get_mut(actor)
        .lifecycle
        .set_kind_latch_2(running);
}

/// Whether the half caught the player (the lifecycle word's first latch).
fn player_caught<W: ActorWorld>(world: &W, actor: ActorIndex) -> bool {
    world.actors().get(actor).lifecycle.kind_latch()
}

fn set_player_caught<W: ActorWorld>(world: &mut W, actor: ActorIndex, caught: bool) {
    world
        .actors_mut()
        .get_mut(actor)
        .lifecycle
        .set_kind_latch(caught);
}

/// The state number of the half.
fn state_of<W: ActorWorld>(world: &W, actor: ActorIndex) -> u32 {
    world.actors().get(actor).territory.kind_state()
}

/// The half's placement value.
fn variant_of<W: ActorWorld>(world: &W, actor: ActorIndex) -> u32 {
    world.actors().get(actor).behaviour.placement_value()
}

/// The half's blend.
fn blend_of<W: ActorWorld>(world: &W, actor: ActorIndex) -> f32 {
    local::<W, CrusherWalls>(world, actor).blend
}

fn set_blend<W: ActorWorld>(world: &mut W, actor: ActorIndex, blend: f32) {
    local_mut::<W, CrusherWalls>(world, actor).blend = blend;
}

/// The half's blend (how far its walls have closed, 0 open to 1 closed).
///
/// Has no original: the original's controller reads the word (local word 7) through the half's
/// data. The user is 5d-1's EMP controller of the level.
pub fn crusher_blend<W: ActorWorld>(world: &W, crusher: ActorIndex) -> f32 {
    blend_of(world, crusher)
}

/// Sets the half's blend.
///
/// Has no original: the original's controller writes the word (local word 7) through the half's
/// data. The user is 5d-1's EMP controller of the level.
pub fn set_crusher_blend<W: ActorWorld>(world: &mut W, crusher: ActorIndex, blend: f32) {
    set_blend(world, crusher, blend);
}

/// Sets the half's state number (1 to 5: idle, slam, hold, open, parked) as the controller's code stores it.
///
/// Has no original: the original's controller writes the number into the actor's word. The user
/// is 5d-1's EMP controller of the level.
pub fn set_crusher_state<W: ActorWorld>(world: &mut W, crusher: ActorIndex, state: AnimationIndex) {
    world
        .actors_mut()
        .get_mut(crusher)
        .territory
        .set_kind_state(state.0);
}

/// The half's first update (`func_80800018_chfactorycrusher`): remembers where the walls are open
/// and where they are closed, makes the half solid, measures its model's box (turned by the
/// half's yaw) and, unless the controller is to start it, starts the half's animation and
/// switches it off.
#[doc(alias = "func_80800018_chfactorycrusher")]
pub fn first_update<W: WallCrusherWorld>(world: &mut W, actor: ActorIndex) {
    let (position, yaw) = {
        let this = world.actors().get(actor);
        (this.position, this.rotation.y)
    };
    {
        let walls = local_mut::<W, CrusherWalls>(world, actor);
        walls.open_position = position;
        walls.closed_position = position;
        add_assign_xz_direction(&mut walls.closed_position, yaw, CLOSING_DISTANCE);
    }
    world.actors_mut().get_mut(actor).timer = 0.0;
    set_prop_flag(world, actor);
    world.fetch_data_block(actor, 0);
    let measured = world.scaled_model_bounds(actor);
    let block = world.actors_mut().get_mut(actor).local_data[0].expect_mut::<CrusherBox>();
    if let Some((box_min, box_max)) = measured {
        let (mut turned_min, mut turned_max) = (Vec3::default(), Vec3::default());
        rotate_y(&mut turned_min, &box_min, yaw);
        rotate_y(&mut turned_max, &box_max, yaw);
        block.min_offset = Vec3::new(
            min_f32(turned_min.x, turned_max.x),
            min_f32(turned_min.y, turned_max.y),
            min_f32(turned_min.z, turned_max.z),
        );
        block.max_offset = Vec3::new(
            max_f32(turned_min.x, turned_max.x),
            max_f32(turned_min.y, turned_max.y),
            max_f32(turned_min.z, turned_max.z),
        );
    }
    if variant_of(world, actor) != CORRIDOR_PAIR {
        world.start_animation(actor, STARTING_ANIMATION);
        world.actors_mut().get_mut(actor).set_active(false);
    }
}

/// The partner half, whose marker the activation stored (`func_80800898_chfactorycrusher`).
///
/// # Panics
///
/// If the half has no partner yet (the original reads through a null pointer).
#[doc(alias = "func_80800898_chfactorycrusher")]
pub fn partner_of<W: WallCrusherWorld>(world: &mut W, actor: ActorIndex) -> ActorIndex {
    let marker = world
        .actors()
        .get(actor)
        .partner
        .expect("the crusher has found its partner");
    world.actors().of_marker(&world.framework().markers, marker)
}

/// Puts a half between its open and its closed position (`func_808008B8_chfactorycrusher`).
#[doc(alias = "func_808008B8_chfactorycrusher")]
pub fn place<W: WallCrusherWorld>(world: &mut W, actor: ActorIndex, blend: f32) {
    let (open, closed) = {
        let walls = local::<W, CrusherWalls>(world, actor);
        (walls.open_position, walls.closed_position)
    };
    lerp(
        &mut world.actors_mut().get_mut(actor).position,
        &open,
        &closed,
        blend,
    );
}

/// Pushes the player out of the half's box (`func_808006CC_chfactorycrusher`): the box is the
/// model's, moved to the half's position.
#[doc(alias = "func_808006CC_chfactorycrusher")]
pub fn push_player_out<W: WallCrusherWorld>(world: &mut W, actor: ActorIndex) {
    world.fetch_data_block(actor, 0);
    let position = world.actors().get(actor).position;
    let block = world.actors().get(actor).local_data[0].expect::<CrusherBox>();
    let (mut least, mut greatest) = (Vec3::default(), Vec3::default());
    add(&mut least, &block.min_offset, &position);
    add(&mut greatest, &block.max_offset, &position);
    let player = world.main_player();
    world.push_out_of_box(player, &least, &greatest);
}

/// Where the main player is if it is in the corridor between the walls and can be seen
/// (`func_80800738_chfactorycrusher`).
#[doc(alias = "func_80800738_chfactorycrusher")]
pub fn player_in_corridor<W: WallCrusherWorld>(world: &mut W) -> Option<Vec3> {
    let player = world.main_player();
    if !world.is_noticeable(player) {
        return None;
    }
    let player = world.main_player();
    let position = world.player_position(player);
    let inside = position.x > CORRIDOR_X.0
        && position.x < CORRIDOR_X.1
        && position.z > CORRIDOR_Z.0
        && position.z < CORRIDOR_Z.1;
    inside.then_some(position)
}

/// Squashes the player the walls caught (`func_80800800_chfactorycrusher`): one with the last of
/// its health that is not a form that survives is freed and marked crushed; every caught player
/// is sent the squash.
#[doc(alias = "func_80800800_chfactorycrusher")]
pub fn crush_player<W: WallCrusherWorld>(world: &mut W, actor: ActorIndex) {
    world.fetch_data_block(actor, 0);
    if !player_caught(world, actor) {
        return;
    }
    let player = world.main_player();
    if world.health(player) == LAST_HEALTH && !world.has_transformation_in(player, SAFE_FORMS) {
        world.set_input_frozen_of(player, false);
        world.actors_mut().get_mut(actor).local_data[0]
            .expect_mut::<CrusherBox>()
            .player_crushed = true;
    }
    world.send_interrupt(player, SQUASH);
}

/// Keeps the caught player between the two walls (`func_808008F0_chfactorycrusher`).
#[doc(alias = "func_808008F0_chfactorycrusher")]
pub fn keep_player_between<W: WallCrusherWorld>(world: &mut W, actor: ActorIndex) {
    let player = world.main_player();
    let partner = partner_of(world, actor);
    let own_z = world.actors().get(actor).position.z;
    let partner_z = world.actors().get(partner).position.z;
    let mut position = world.player_position(player);
    if position.z < partner_z {
        position.z = partner_z;
        world.move_player_to(player, &position);
    } else if own_z < position.z {
        position.z = own_z;
        world.move_player_to(player, &position);
    }
}

/// Steps the half's timer by the frame's time, whether it ran out; the timer is the actor's.
fn step_timer<W: WallCrusherWorld>(world: &mut W, actor: ActorIndex, expiring: bool) -> bool {
    let mut timer = world.actors().get(actor).timer;
    let ran_out = if expiring {
        world.step_timer_or_expire(&mut timer)
    } else {
        world.step_timer(&mut timer)
    };
    world.actors_mut().get_mut(actor).timer = timer;
    ran_out
}

/// Starts a state of the half: its animation, and the time the state lasts.
fn start_state<W: WallCrusherWorld>(world: &mut W, actor: ActorIndex, state: u32, seconds: f32) {
    world.start_animation(actor, AnimationIndex(state));
    world.actors_mut().get_mut(actor).timer = seconds;
}

/// The camera's shot of the player caught between the walls: from the left when the player is
/// right of the half's open place, else from the right (the same place counts as the right).
fn shot_towards(open_x: f32, player_x: f32) -> i32 {
    if open_x < player_x {
        SHOT_FROM_LEFT
    } else {
        SHOT_FROM_RIGHT
    }
}

/// The half's update (`func_80800150_chfactorycrusher`), by its state: it waits for the player
/// to come into the corridor, slams the walls together, holds them, draws them apart; and, when
/// the walls are not out of the frame, pushes the player out of them.
#[doc(alias = "func_80800150_chfactorycrusher")]
pub fn update<W: WallCrusherWorld>(world: &mut W, actor: ActorIndex) {
    world.fetch_data_block(actor, 0);
    let partner = partner_of(world, actor);
    match state_of(world, actor) {
        IDLE => wait_for_player(world, actor, partner),
        SLAMMING => slam(world, actor, partner),
        HOLDING => hold(world, actor),
        OPENING => open(world, actor, partner),
        PARKED => {
            let blend = blend_of(world, actor);
            place(world, actor, blend);
            place(world, partner, blend);
        }
        _ => {}
    }
    if !camera_running(world, actor) {
        push_player_out(world, actor);
        push_player_out(world, partner);
        if !player_caught(world, actor) {
            for half in [actor, partner] {
                let drawn = world.actors().get(half).activity.drawn_this_frame();
                replace_prop_flag(world, half, drawn);
            }
        }
    }
}

/// State 1: unless the walls are stopped, the camera is busy or the player was just crushed, a
/// half whose timer ran out looks for the player in the corridor. A player it finds is frozen,
/// the walls are made unsolid, the controller is told, and the camera shows the catch when the
/// player is a form that survives or has more than the last of its health. The slam starts.
fn wait_for_player<W: WallCrusherWorld>(world: &mut W, actor: ActorIndex, partner: ActorIndex) {
    let crushed = world.actors().get(actor).local_data[0]
        .expect::<CrusherBox>()
        .player_crushed;
    if !world.progress_flag(STOPPED)
        && !camera_running(world, actor)
        && !crushed
        && step_timer(world, actor, true)
    {
        set_player_caught(world, actor, false);
        if let Some(position) = player_in_corridor(world) {
            if player_survives(world) {
                let open_x = local::<W, CrusherWalls>(world, actor).open_position.x;
                let shot = shot_towards(open_x, position.x);
                let marker = world.actors().get(actor).marker;
                world.enter_pod_with_node_camera(marker, None, shot, NO_FLAGS);
                set_camera_running(world, actor, true);
            }
            let main = world.main_player();
            world.set_input_frozen_of(main, true);
            set_player_caught(world, actor, true);
            world.send_to_actor_id(CONTROLLER, messages::CAUGHT, 0);
            clear_prop_flag(world, actor);
            clear_prop_flag(world, partner);
        }
        start_state(world, actor, SLAMMING, SLAM_TIME);
    }
    set_blend(world, actor, 0.0);
}

/// Whether the player the walls would catch lives through it with the camera's help: a form of
/// the mask, or more than the last of its health.
fn player_survives<W: WallCrusherWorld>(world: &mut W) -> bool {
    let player = world.main_player();
    if world.has_transformation_in(player, SAFE_FORMS) {
        return true;
    }
    let player = world.main_player();
    world.health(player) > LAST_HEALTH
}

/// State 2: the walls move together; the caught player is kept between them. When the slam is
/// over the walls that shake the camera do so, the player is squashed, and the walls hold.
fn slam<W: WallCrusherWorld>(world: &mut W, actor: ActorIndex, partner: ActorIndex) {
    let slam_over = step_timer(world, actor, false);
    let timer = world.actors().get(actor).timer;
    let blend = remap_cosine_eased(timer, 0.0, SLAM_TIME, 1.0, 0.0);
    set_blend(world, actor, blend);
    place(world, actor, blend);
    place(world, partner, blend);
    if player_caught(world, actor) {
        keep_player_between(world, actor);
    }
    if slam_over {
        if variant_of(world, actor) == CORRIDOR_PAIR {
            shake_the_camera(world, actor);
        }
        crush_player(world, actor);
        start_state(world, actor, HOLDING, HOLD_TIME);
    }
}

/// The walls' meeting: a shake from the closed position, a rumble the farther the camera is the
/// weaker, and the sound.
fn shake_the_camera<W: WallCrusherWorld>(world: &mut W, actor: ActorIndex) {
    let closed = local::<W, CrusherWalls>(world, actor).closed_position;
    let shake = world.start_shake_at(ShakeAxis::FORWARDS, SHAKE_AMPLITUDE, SHAKE_DECAY, &closed);
    world.set_shake_range(shake, SHAKE_NEAR, SHAKE_FAR);
    let camera = world.player_or_camera_position_in_play();
    let strength = RUMBLE_FOCUS / max_f32(RUMBLE_FOCUS, abs_f32(camera.z - RUMBLE_LINE_Z));
    let strength = strength * RUMBLE_SCALE;
    if strength > RUMBLE_THRESHOLD {
        world.start_rumble(0, strength, RUMBLE_DURATION);
    }
    let (position, sound) = (
        world.actors().get(actor).position,
        world.content().interactables.wall_crusher.slam_sound,
    );
    world.play_one_shot(actor, Some(&position), sound);
}

/// State 3: the walls hold while the timer runs; then they open.
fn hold<W: WallCrusherWorld>(world: &mut W, actor: ActorIndex) {
    if step_timer(world, actor, true) {
        start_state(world, actor, OPENING, OPEN_TIME);
    }
    set_blend(world, actor, 1.0);
}

/// State 4: the walls move apart; when they are, the half waits again (a while longer if it had
/// caught the player) and lets the player go.
fn open<W: WallCrusherWorld>(world: &mut W, actor: ActorIndex, partner: ActorIndex) {
    let opened = step_timer(world, actor, false);
    let timer = world.actors().get(actor).timer;
    let blend = remap_cosine_eased(timer, 0.0, OPEN_TIME, 0.0, 1.0);
    set_blend(world, actor, blend);
    place(world, actor, blend);
    place(world, partner, blend);
    if opened {
        let wait = if player_caught(world, actor) {
            RETRY_TIME
        } else {
            0.0
        };
        start_state(world, actor, IDLE, wait);
        set_player_caught(world, actor, false);
    }
}

/// The half's message hook (`func_80800580_chfactorycrusher`): the activation finds the partner
/// and lets the player be; the end of the camera's shot of the catch frees the player and
/// tells the controller. The camera's shot ends with the answer 3 whichever shot it was.
#[doc(alias = "func_80800580_chfactorycrusher")]
pub fn on_message<W: WallCrusherWorld>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    argument: i32,
) -> i32 {
    world.fetch_data_block(actor, 0);
    match message {
        Message::ACTIVATED => {
            let nearest = nearest_to_actor(world.framework(), actor, Some(WALL_CRUSHER), None);
            if let Some(partner) = nearest.actor {
                let marker = world.actors().get(partner).marker;
                world.actors_mut().get_mut(actor).partner = marker;
            }
            world.actors_mut().get_mut(actor).local_data[0]
                .expect_mut::<CrusherBox>()
                .player_crushed = false;
            1
        }
        Message::SHOT_END => {
            if argument == SHOT_FROM_RIGHT || argument == SHOT_FROM_LEFT {
                let partner = partner_of(world, actor);
                set_camera_running(world, actor, false);
                set_camera_running(world, partner, false);
                let main = world.main_player();
                world.set_input_frozen_of(main, false);
                world.send_to_actor_id(CONTROLLER, messages::RELEASED, 0);
            }
            3
        }
        _ => 0,
    }
}

/// The half's draw (`func_8080067C_chfactorycrusher`): the standard draw while the camera is
/// not too far down the corridor.
#[doc(alias = "func_8080067C_chfactorycrusher")]
pub fn draw<W: WallCrusherWorld>(world: &mut W, actor: ActorIndex, list: &mut DisplayList) {
    if world.view_position().z > DRAW_DISTANCE_Z {
        world.standard_draw(actor, list);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bt_game_core::actors::framework::kind::{ActorInfo, KindRef};
    use bt_game_core::actors::framework::{Actor, Actors, Framework};

    /// The smallest world the controller's helpers need: one actor.
    struct World(Framework);

    impl World {
        fn new() -> World {
            World(Framework {
                actors: Actors::from_actors(vec![Actor::default()]),
                ..Framework::default()
            })
        }
    }

    impl ActorWorld for World {
        fn framework(&self) -> &Framework {
            &self.0
        }
        fn framework_mut(&mut self) -> &mut Framework {
            &mut self.0
        }
        fn kind_info(&mut self, _: KindRef) -> &ActorInfo<Self> {
            unreachable!("the tests send no message")
        }
        fn kind_of(&mut self, _: ActorId) -> Option<KindRef> {
            unreachable!("the tests ask no kind")
        }
    }

    /// The controller sets the blend and reads it back; the blend is the half's word 7.
    #[test]
    fn the_controller_sets_and_reads_the_blend() {
        let mut world = World::new();
        let crusher = ActorIndex(0);
        set_crusher_blend(&mut world, crusher, 0.75);
        assert_eq!(crusher_blend(&world, crusher), 0.75);
        assert_eq!(local::<World, CrusherWalls>(&world, crusher).blend, 0.75);
    }

    /// The controller sets the half's state number in the actor's territory word.
    #[test]
    fn the_controller_sets_the_state_number() {
        let mut world = World::new();
        let crusher = ActorIndex(0);
        set_crusher_state(&mut world, crusher, AnimationIndex(5));
        assert_eq!(world.0.actors.get(crusher).territory.kind_state(), 5);
    }

    /// The messages to the controller have the original's numbers.
    #[test]
    fn the_controller_messages_have_the_originals_numbers() {
        assert_eq!(messages::CAUGHT, Message(0xB9));
        assert_eq!(messages::RELEASED, Message(0xBA));
    }

    /// The corridor is open at its edges: a player on an edge, or outside it, is not in it.
    #[test]
    fn the_corridor_has_open_edges() {
        use crate::interactables::wall_crusher::test_world::TestWorld;
        let (x0, x1) = (-2350.0, 3550.0);
        let (z0, z1) = (3400.0, 4600.0);
        let (x_mid, z_mid) = ((x0 + x1) / 2.0, (z0 + z1) / 2.0);
        let mut world = TestWorld::new();
        for (x, z, inside) in [
            (x_mid, z_mid, true),
            (x0 + 0.5, z_mid, true),
            (x0, z_mid, false),
            (x0 - 0.5, z_mid, false),
            (x1 - 0.5, z_mid, true),
            (x1, z_mid, false),
            (x1 + 0.5, z_mid, false),
            (x_mid, z0 + 0.5, true),
            (x_mid, z0, false),
            (x_mid, z0 - 0.5, false),
            (x_mid, z1 - 0.5, true),
            (x_mid, z1, false),
            (x_mid, z1 + 0.5, false),
        ] {
            world.player_position = Vec3::new(x, 0.0, z);
            let found = player_in_corridor(&mut world);
            assert_eq!(found, inside.then_some(world.player_position), "({x}, {z})");
        }
        world.player_position = Vec3::new(x_mid, 0.0, z_mid);
        world.noticeable = false;
        assert_eq!(player_in_corridor(&mut world), None);
    }

    /// The shot comes from the side the player is on; the same place counts as the right.
    #[test]
    fn the_shot_comes_from_the_players_side() {
        assert_eq!(shot_towards(1.0, 2.0), SHOT_FROM_LEFT);
        assert_eq!(shot_towards(2.0, 2.0), SHOT_FROM_RIGHT);
        assert_eq!(shot_towards(3.0, 2.0), SHOT_FROM_RIGHT);
    }

    /// The camera rumbles only above the threshold: a camera at exactly the threshold's place
    /// does not (the strength is `800 / max(800, |z - 4000|) * 2.75`).
    #[test]
    fn the_rumble_needs_more_than_the_threshold() {
        use crate::interactables::wall_crusher::test_world::{Call, TestWorld};
        let strength = |z: f32| {
            RUMBLE_FOCUS / max_f32(RUMBLE_FOCUS, abs_f32(z - RUMBLE_LINE_Z)) * RUMBLE_SCALE
        };
        let mut exact = Vec::new();
        for base in [12800.0f32, -4800.0] {
            let first = base.to_bits();
            for bits in first - 5000..first + 5000 {
                let z = f32::from_bits(bits);
                if strength(z) == RUMBLE_THRESHOLD {
                    exact.push(z);
                }
            }
        }
        let mut world = TestWorld::new();
        let crusher = world.add_actor(WALL_CRUSHER, Vec3::default());
        set_blend(&mut world, crusher, 0.0);
        assert!(
            !exact.is_empty(),
            "a camera place with exactly the threshold"
        );
        for z in exact {
            world.camera_position = Vec3::new(0.0, 0.0, z);
            shake_the_camera(&mut world, crusher);
            assert!(
                !world
                    .take_calls()
                    .iter()
                    .any(|call| matches!(call, Call::StartRumble(..))),
                "z {z}"
            );
        }
        world.camera_position = Vec3::new(0.0, 0.0, RUMBLE_LINE_Z);
        shake_the_camera(&mut world, crusher);
        assert!(
            world
                .take_calls()
                .iter()
                .any(|call| matches!(call, Call::StartRumble(..)))
        );
    }

    /// The release of the player frees both halves, even when they differ; the controller
    /// hears of it; the shot's end with another argument changes nothing and answers 3.
    #[test]
    fn the_shots_end_frees_both_halves() {
        use crate::interactables::wall_crusher::test_world::{Call, TestWorld};
        let mut world = TestWorld::new();
        let first = world.add_actor(WALL_CRUSHER, Vec3::default());
        let second = world.add_actor(WALL_CRUSHER, Vec3::new(500.0, 0.0, 0.0));
        let marker = world.actors().get(second).marker;
        world.actors_mut().get_mut(first).partner = marker;
        for half in [first, second] {
            world
                .actors_mut()
                .get_mut(half)
                .lifecycle
                .set_kind_latch_2(true);
        }
        let other = on_message(&mut world, first, Message::SHOT_END, 0);
        assert_eq!(other, 3);
        assert!(world.take_calls().is_empty());
        assert!(world.actors().get(first).lifecycle.kind_latch_2());
        let reply = on_message(&mut world, first, Message::SHOT_END, SHOT_FROM_LEFT);
        assert_eq!(reply, 3);
        for half in [first, second] {
            assert!(!world.actors().get(half).lifecycle.kind_latch_2());
        }
        assert_eq!(
            world.take_calls(),
            vec![
                Call::SetInputFrozen(PlayerSlot(0), false),
                Call::SendToId(CONTROLLER, messages::RELEASED, 0),
            ]
        );
    }

    /// The activation finds the other half and clears the flag that the player was crushed.
    #[test]
    fn the_activation_finds_the_partner() {
        use crate::interactables::wall_crusher::test_world::TestWorld;
        let mut world = TestWorld::new();
        let first = world.add_actor(WALL_CRUSHER, Vec3::default());
        let near = world.add_actor(WALL_CRUSHER, Vec3::new(100.0, 0.0, 0.0));
        world.add_actor(WALL_CRUSHER, Vec3::new(900.0, 0.0, 0.0));
        world.actors_mut().get_mut(first).local_data[0].set(CrusherBox {
            player_crushed: true,
            ..CrusherBox::default()
        });
        assert_eq!(on_message(&mut world, first, Message::ACTIVATED, 0), 1);
        assert_eq!(
            world.actors().get(first).partner,
            world.actors().get(near).marker
        );
        let block = world.actors().get(first).local_data[0].expect::<CrusherBox>();
        assert!(!block.player_crushed);
    }
}
