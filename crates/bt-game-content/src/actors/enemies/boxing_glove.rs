//! The boxing gloves (`overlays/ch/boxingglove.c`, overlay `chboxingglove`, 10 functions): a glove
//! and its [`base`] wait below the floor, rise where the player is about to be, punch towards the
//! player and sink again. The glove drives its base; once a game flag is set, both go.
//!
//! | Original | Rust |
//! |---|---|
//! | `chboxingglove_entrypoint_0` | [`info`] |
//! | `func_80800018_chboxingglove` | [`update`] |
//! | `func_80800168_chboxingglove` | [`first_update`] |
//! | `func_808002E0_chboxingglove` | [`enter_state`] |
//! | `func_808004F8_chboxingglove` | [`remove_if_done`] |
//! | `func_80800544_chboxingglove` | [`spot_free`] |
//! | `func_80800630_chboxingglove` | [`record_avoided`] |
//!
//! The lifecycle's kind latch says that the glove has risen before: the first time it rises where it
//! was placed, whether a player is about or not.
//!
//! - **\[D\] The services are one narrow trait.** [`BoxingGloveServices`] has the callees whose port
//!   items are bound by more than the framework, for the glove and its base; everything else is
//!   called directly.
//! - **\[G\] A glove without a base panics** (the original reads and writes through NULL).

pub mod base;

use crate::interactables::kind_data;
use crate::kind::{
    ActorInfo, KindBlock, KindDataRef, KindEntry, KindState, block, local, local_mut,
};
use crate::state::ContentWorld;
use base::{BASE, base_of};
use bt_core::math::angle::yaw_towards_point;
use bt_core::math::geometry::is_point_in_circle_xz;
use bt_core::math::vec3::Vec3;
use bt_core::time::FrameTime;
use bt_game_core::actors::framework::animation::playback::AnimationIndex;
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::kind::{ActorHook, ActorId};
use bt_game_core::actors::framework::kit::find::{actors_of_id, first_of_id};
use bt_game_core::actors::framework::markers::set_collidable;
use bt_game_core::actors::framework::world::{ActorWorld, SoundScriptRef};
use bt_game_core::actors::player::{ControlLock, PlayerSlot};
use bt_game_core::subsystems::progress::GameFlag;
use bt_game_core::world::spatial::{SurfaceFlags, TriangleHit};

#[cfg(test)]
pub(crate) mod test_world;
#[cfg(test)]
mod tests;

/// The overlay `chboxingglove`'s place in the overlay table.
pub const OVERLAY: u16 = 241;
/// The descriptor of the glove (`D_80800708_chboxingglove`).
pub const BOXING_GLOVE_DATA: KindDataRef = kind_data(OVERLAY, 0x8080_0708);
/// The glove's actor id.
pub const BOXING_GLOVE: ActorId = ActorId(0x13E);
/// The id of the actors the glove does not rise under.
pub const AVOIDED: ActorId = ActorId(0x34D);

/// The glove's states, which are also the animations it and its base play.
pub mod state {
    use bt_game_core::actors::framework::animation::playback::AnimationIndex;

    /// Below the floor.
    pub const WAIT: AnimationIndex = AnimationIndex(1);
    /// Rising with the base.
    pub const RISE: AnimationIndex = AnimationIndex(2);
    /// Punching.
    pub const PUNCH: AnimationIndex = AnimationIndex(3);
    /// Sinking with the base.
    pub const SINK: AnimationIndex = AnimationIndex(4);
}
use state::{PUNCH, RISE, SINK, WAIT};

/// The flag that ends the gloves.
const DONE_FLAG: GameFlag = GameFlag(0);
/// The seconds before the first rise, the bounds of those between two, and those of a rise or a
/// sinking, which are also how far ahead of the player the glove rises.
const FIRST_REST: f32 = 1.0;
const REST_MIN: f32 = 2.0;
const REST_MAX: f32 = 3.0;
const MOVE_SECONDS: f32 = 1.5;
/// How far above its home the glove still notices the player.
const NOTICE_HEIGHT: f32 = 500.0;
/// How far above and below its home the glove looks for the floor it rises through.
const FLOOR_ABOVE: f32 = 200.0;
const FLOOR_BELOW: f32 = 50.0;
/// How many actors the glove avoids, and the radius of each per unit of its scale.
const AVOIDED_COUNT: usize = 4;
const AVOIDED_RADIUS: f32 = 150.0;

/// The local block of the glove and of its base.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Home {
    /// Word 4: the height the actor was placed at.
    pub height: f32,
}

impl KindState for Home {}

/// A sphere the glove does not rise in.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Sphere {
    pub centre: Vec3,
    pub radius: f32,
}

/// The glove's data block 0: the spheres of the avoided actors, empty ones behind them.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct AvoidedSpheres(pub [Sphere; AVOIDED_COUNT]);

impl KindState for AvoidedSpheres {}

/// The ROM content of the glove and its base.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BoxingGloveData {
    /// `D_80800798_chboxingglove`: the loop sound of the moving base.
    pub hum: SoundScriptRef,
    /// `D_808007A0_chboxingglove`: the punch.
    pub punch: SoundScriptRef,
}

/// What the glove and its base reach of the rest of the game: one method per callee that leaves the
/// content, with the port item and its bound.
pub trait BoxingGloveServices: ActorWorld {
    /// `func_800F54E4`: the main player (`PartyWorld::main_player`; bound `PartyWorld`).
    fn main_player(&mut self) -> PlayerSlot;
    /// `func_8008FF18`: the control lock the main player is under
    /// (`player::api::main_player::main_player_control_lock`; bound `PlayersState`).
    fn main_player_control_lock(&mut self) -> ControlLock;
    /// `func_8010D09C`: where a player will be in some seconds
    /// (`player_sense::predicted_position`; bound `PlayerWorld + EngineWorld`).
    fn predicted_position(&mut self, slot: PlayerSlot, seconds: f32) -> Vec3;
    /// The frame's time, which the timers read (`EngineWorld::frame_time`; bound `EngineWorld`).
    fn frame_time(&self) -> &FrameTime;
    /// `func_800DC178`: a random float between two bounds (`Rng::next_float_in`; bound
    /// `EngineWorld`).
    fn next_float_in(&mut self, low: f32, high: f32) -> f32;
    /// `func_80101DDC`: whether the actor's animation has stopped
    /// (`animation::playback::is_stopped`; bound `AnimationWorld`).
    fn is_stopped(&mut self, actor: ActorIndex) -> bool;
    /// `func_80102424`: plays an animation of the kind's table and makes it the actor's state
    /// (`animation::playback::play_animation`; bound `AnimationWorld + EngineWorld`).
    fn play_animation(&mut self, actor: ActorIndex, index: AnimationIndex);
    /// `func_80101FDC`: starts an animation of the kind's table and makes it the actor's state
    /// (`animation::playback::start_animation`; bound `AnimationWorld + EngineWorld`).
    fn start_animation(&mut self, actor: ActorIndex, index: AnimationIndex);
    /// `func_800DA298`: whether a progress flag is set (`ProgressWorld::progress_flag`; bound
    /// `ProgressWorld`).
    fn progress_flag(&mut self, flag: GameFlag) -> bool;
    /// `func_800BEF00`: the triangle of the map a segment meets first; `to` and `normal` become the
    /// point and the normal of the hit (`spatial::map_query::map_segment_hit`; bound
    /// `MapQueryWorld`).
    fn map_segment_hit(
        &mut self,
        from: &Vec3,
        to: &mut Vec3,
        normal: &mut Vec3,
        skip: SurfaceFlags,
    ) -> Option<TriangleHit>;
    /// `_subaddieaudioquick_entrypoint_2`: plays a sound of the actor once at a position
    /// (`kit::audio::play_one_shot`; bound `ActorWorld + SoundWorld`).
    fn play_one_shot(&mut self, actor: ActorIndex, position: &Vec3, sound: SoundScriptRef);
    /// `_subaddieaudioloop_entrypoint_4`: starts, keeps or stops the actor's loop sound
    /// (`kit::audio::update_loop_sound`; bound `ActorWorld + SoundWorld`).
    fn update_loop_sound(
        &mut self,
        actor: ActorIndex,
        position: &Vec3,
        enable: bool,
        sound: SoundScriptRef,
    ) -> bool;
}

/// What the glove's and the base's functions need of the world.
pub trait BoxingGloveWorld: BoxingGloveServices + ContentWorld {}

impl<W: BoxingGloveServices + ContentWorld> BoxingGloveWorld for W {}

/// The kinds of the module: the glove and its base.
pub fn boxing_glove_kinds<W: BoxingGloveWorld>() -> Vec<(ActorId, KindEntry<W>)> {
    vec![(BOXING_GLOVE, entry()), (BASE, base::entry())]
}

/// The glove's entry for the registry.
pub fn entry<W: BoxingGloveWorld>() -> KindEntry<W> {
    KindEntry {
        data: BOXING_GLOVE_DATA,
        info: info::<W>,
    }
}

/// The glove's descriptor: the hooks of this module and its data block.
#[doc(alias = "chboxingglove_entrypoint_0")]
pub fn info<W: BoxingGloveWorld>() -> ActorInfo<W> {
    ActorInfo {
        update: Some(update::<W> as ActorHook<W>),
        first_update: Some(first_update::<W> as ActorHook<W>),
        data_blocks: [Some(avoided_block), None],
        ..ActorInfo::default()
    }
}

/// The glove's data block as the constructor makes it.
fn avoided_block() -> KindBlock {
    let mut block = KindBlock::default();
    block.set(AvoidedSpheres::default());
    block
}

/// A frame of the glove's state; one state follows the other.
///
/// # Panics
///
/// As [`enter_state`].
#[doc(alias = "func_80800018_chboxingglove")]
pub fn update<W: BoxingGloveWorld>(world: &mut W, actor: ActorIndex) {
    match AnimationIndex(world.actors().get(actor).territory.kind_state()) {
        WAIT => wait(world, actor),
        RISE if timer_ran_out(world, actor) => enter_state(world, actor, PUNCH),
        PUNCH if world.is_stopped(actor) => enter_state(world, actor, SINK),
        SINK if timer_ran_out(world, actor) => enter_state(world, actor, WAIT),
        _ => {}
    }
}

/// Counts the actor's timer down; whether it has run out.
fn timer_ran_out<W: BoxingGloveWorld>(world: &mut W, actor: ActorIndex) -> bool {
    let time = *world.frame_time();
    time.step_timer_or_expire(&mut world.actors_mut().get_mut(actor).timer)
}

/// Waiting: after its first rise the glove rests only while a player who can move is about, and
/// rises only for one who is not far above.
fn wait<W: BoxingGloveWorld>(world: &mut W, actor: ActorIndex) {
    if remove_if_done(world, actor) {
        return;
    }
    let locked = world.main_player_control_lock() != ControlLock::NONE;
    let has_risen = world.actors().get(actor).lifecycle.kind_latch();
    let sense = &world.framework().player_sense;
    if has_risen && (locked || sense.noticeable() == 0) {
        return;
    }
    if timer_ran_out(world, actor) {
        let height = world.framework().player_sense.position().y;
        let home = local::<W, Home>(world, actor).height;
        if height < home + NOTICE_HEIGHT || !has_risen {
            enter_state(world, actor, RISE);
        }
    }
}

/// The first update: the glove hides, finds its base and records what it avoids.
///
/// # Panics
///
/// If there is no base (the original reads through NULL).
#[doc(alias = "func_80800168_chboxingglove")]
pub fn first_update<W: BoxingGloveWorld>(world: &mut W, actor: ActorIndex) {
    let this = world.actors_mut().get_mut(actor);
    this.timer = FIRST_REST;
    this.lifecycle.set_visible(false);
    let (height, marker) = (this.position.y, this.marker);
    local_mut::<W, Home>(world, actor).height = height;
    let base = first_of_id(world.framework(), i32::from(BASE.0));
    let (base, _) = base.expect("boxing glove: no base");
    let base = world.actors_mut().get_mut(base);
    base.partner = marker;
    let base_marker = base.marker;
    world.actors_mut().get_mut(actor).partner = base_marker;
    record_avoided(world, actor);
}

/// Puts the glove and its base into a state. The glove stays below while neither the spot the player
/// is heading for nor the player's own is free.
///
/// # Panics
///
/// If the glove has no base, and as [`spot_free`].
#[doc(alias = "func_808002E0_chboxingglove")]
pub fn enter_state<W: BoxingGloveWorld>(world: &mut W, actor: ActorIndex, state: AnimationIndex) {
    let base = base_of(world, actor);
    match state {
        WAIT => {
            let rest = world.next_float_in(REST_MIN, REST_MAX);
            world.actors_mut().get_mut(actor).timer = rest;
            play_both(world, actor, base, state);
            world
                .actors_mut()
                .get_mut(base)
                .lifecycle
                .set_visible(false);
        }
        RISE => {
            if world.actors().get(actor).lifecycle.kind_latch() {
                let Some(spot) = find_spot(world, actor) else {
                    return;
                };
                for riser in [actor, base] {
                    let position = &mut world.actors_mut().get_mut(riser).position;
                    position.x = spot.x;
                    position.z = spot.z;
                }
            } else {
                let this = world.actors_mut().get_mut(actor);
                this.lifecycle.set_kind_latch(true);
            }
            start_moving(world, actor, base, state);
            world.actors_mut().get_mut(base).lifecycle.set_visible(true);
        }
        PUNCH => {
            let position = world.actors().get(actor).position;
            let sound = world.content().enemies.boxing_glove.punch;
            world.play_one_shot(actor, &position, sound);
            play_both(world, actor, base, state);
            set_collidable(world, actor, true);
            let player = world.framework().player_sense.position();
            let this = world.actors_mut().get_mut(actor);
            this.lifecycle.set_visible(true);
            // The model looks backwards: its yaw is the one from the player to the glove.
            this.rotation.y = yaw_towards_point(&player, &position).unwrap_or(0.0);
        }
        SINK => {
            start_moving(world, actor, base, state);
            set_collidable(world, actor, false);
            world
                .actors_mut()
                .get_mut(actor)
                .lifecycle
                .set_visible(false);
            remove_if_done(world, actor);
        }
        _ => {}
    }
}

/// The glove and its base play the animation of a state.
fn play_both<W: BoxingGloveWorld>(
    world: &mut W,
    glove: ActorIndex,
    base: ActorIndex,
    state: AnimationIndex,
) {
    world.play_animation(glove, state);
    world.start_animation(base, state);
}

/// The glove and its base start a move, up or down.
fn start_moving<W: BoxingGloveWorld>(
    world: &mut W,
    glove: ActorIndex,
    base: ActorIndex,
    state: AnimationIndex,
) {
    for mover in [glove, base] {
        world.actors_mut().get_mut(mover).timer = MOVE_SECONDS;
    }
    play_both(world, glove, base, state);
}

/// The spot the glove rises at: where the player will be then, else where the player is, if it is
/// free.
fn find_spot<W: BoxingGloveWorld>(world: &mut W, actor: ActorIndex) -> Option<Vec3> {
    let player = world.main_player();
    let ahead = world.predicted_position(player, MOVE_SECONDS);
    if spot_free(world, actor, &ahead) {
        return Some(ahead);
    }
    let here = world.framework().player_sense.position();
    spot_free(world, actor, &here).then_some(here)
}

/// Removes the glove and its base once the gloves' flag is set; whether it is.
///
/// # Panics
///
/// If the glove has no base then.
#[doc(alias = "func_808004F8_chboxingglove")]
pub fn remove_if_done<W: BoxingGloveWorld>(world: &mut W, actor: ActorIndex) -> bool {
    let done = world.progress_flag(DONE_FLAG);
    if done {
        world.framework_mut().mark_for_deletion(actor);
        let base = world.actors().get(actor).partner;
        let base = base.expect("the boxing glove has a base");
        world.framework_mut().mark_marker_for_deletion(base);
    }
    done
}

/// Whether the glove can rise at a point: no avoided actor covers it, and the map has a floor there
/// near the glove's home.
///
/// # Panics
///
/// If the glove has no data block.
#[doc(alias = "func_80800544_chboxingglove")]
pub fn spot_free<W: BoxingGloveWorld>(world: &mut W, actor: ActorIndex, point: &Vec3) -> bool {
    let AvoidedSpheres(avoided) = block::<W, AvoidedSpheres>(world, actor, 0);
    if avoided
        .iter()
        .any(|sphere| is_point_in_circle_xz(&sphere.centre, sphere.radius, point))
    {
        return false;
    }
    let home = local::<W, Home>(world, actor).height;
    let skip = SurfaceFlags(world.actors().get(actor).collision_filter);
    let from = Vec3::new(point.x, home + FLOOR_ABOVE, point.z);
    let mut to = Vec3::new(point.x, home - FLOOR_BELOW, point.z);
    let mut normal = Vec3::ZERO;
    world
        .map_segment_hit(&from, &mut to, &mut normal, skip)
        .is_some()
}

/// Records the spheres of the avoided actors.
///
/// # Panics
///
/// If the glove's data block holds another kind's state.
#[doc(alias = "func_80800630_chboxingglove")]
pub fn record_avoided<W: BoxingGloveWorld>(world: &mut W, actor: ActorIndex) {
    let avoided = actors_of_id(world.framework(), i32::from(AVOIDED.0), AVOIDED_COUNT);
    for (slot, avoided) in avoided.into_iter().enumerate() {
        let avoided = world.actors().get(avoided);
        let sphere = Sphere {
            centre: avoided.position,
            radius: avoided.scale * AVOIDED_RADIUS,
        };
        let this = world.actors_mut().get_mut(actor);
        let AvoidedSpheres(spheres) = this.local_data[0].or_default();
        spheres[slot] = sphere;
    }
}
