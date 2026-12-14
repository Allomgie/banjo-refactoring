//! `actors::transformations::submarine::sonar_ping` (TU `ch/ping.c`, overlay `chping`, actor 0x169): the
//! submarine's sonar ping. It follows its player 60 above for 4.2 seconds, draws three rings 0.4 seconds
//! apart that grow for 3 seconds each, wobbles the player's view (a lens shake in counter-phase that fades over
//! 3 seconds; the decomp's comment calls it a sound pan) and, for its first 3 seconds, sends an area hit whose
//! radius grows from 14 to 840 to the other kinds' markers.
//!
//! The kind's state is its data block 0 ([`PingLife`], 8 bytes), which the world keeps
//! ([`PingServices::ping_life`]).
//!
//! # Provenance
//!
//! - The kind's descriptor `D_80800410_chping` is initialised data of the overlay: [`sonar_ping_entry`] gives
//!   the actor id and the two hooks the code names (the update and the draw); the rest of the descriptor (its
//!   marker kind, the alternative update `func_80105834`, the handlers `func_80108ED0`, the spawn hook
//!   `func_80107C2C`, the flag words) is the content's and the framework's.
//! - The wobble's two calls (`func_800A940C` for the player's pane, `func_800C4B90` for the shake) are two
//!   service methods, so that each keeps its own argument.
//! - The collidable bit is the framework's [`set_collidable`]: `func_8010A590` sets it and `func_8010A570`
//!   clears it (the plan's C2 and C3 name them the other way round; the assembly's second argument decides).
//! - The original declares `chping_entrypoint_0`'s position as three words and stores floats into them; the port
//!   passes the position as a vector.
//!
//! # Glitch candidate
//!
//! A spawn that finds no actor ("sonar ping: the spawn finds no actor") reads and writes through the NULL pointer
//! in the original (Q-4dT2-10).

use crate::actors::framework::array::ActorIndex;
use crate::actors::framework::kind::{ActorId, ActorInfo};
use crate::actors::framework::markers::{MarkerId, set_collidable};
use crate::actors::framework::world::{ActorWorld, AssetRef};
use crate::actors::player::PlayerSlot;
use bt_core::math::float::truncate_to_i32;
use bt_core::math::scalar::{fraction_of_period, remap_clamped};
use bt_core::math::trig::sin_degrees;
use bt_core::math::vec3::{self, Vec3};
use bt_render::gfx::display_list::DisplayList;

/// N1. The ping's actor id.
pub const PING_ACTOR: ActorId = ActorId(0x169);

/// How far above its player the ping hangs (a literal of the code).
const FOLLOW_HEIGHT: f32 = 60.0;

/// The ping's life in seconds: the removal comes once the age is past it.
const LIFETIME: f32 = 4.2;

/// How many rings are drawn, and how far apart in time.
const RING_COUNT: i32 = 3;
const RING_GAP: f32 = 0.4;

/// How long a ring, the wobble's fade and the area hit last, in seconds.
const RING_SECONDS: f32 = 3.0;

/// A ring's scale grows between these.
const RING_SCALE: (f32, f32) = (0.5, 30.0);

/// The rings' fade: the alpha's variable part runs from the first to the second over the ring seconds, on top
/// of [`ALPHA_BASE`].
const ALPHA_SWING: (f32, f32) = (40.0, 0.0);
const ALPHA_BASE: f32 = 10.0;

/// The rings' alpha pulses with this period, in seconds.
const PULSE_PERIOD: f32 = 0.5;

/// The render mode of the rings.
const RING_RENDER_MODE: i32 = 2;

/// The wobble's strength fades between these over the ring seconds.
const WOBBLE_STRENGTH: (f32, f32) = (3.0, 0.01);

/// The area hit's radius grows between these over the ring seconds.
const HIT_RADIUS: (f32, f32) = (14.0, 840.0);

/// The mode of the collision query during the area hit (a literal of the code).
const HIT_QUERY_MODE: i16 = 5;

/// T1. The ping's data block 0 (8 bytes): who it follows and how long it has lived.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PingLife {
    /// +0x00: the player it follows \[O5: the slot word of a player\].
    pub owner: PlayerSlot,
    /// +0x04: seconds since the spawn.
    pub age: f32,
}

impl PingLife {
    /// The block's size in bytes.
    pub const BYTES: usize = 8;

    /// The block as the original lays it out (big-endian words).
    pub fn read(block: &[u8]) -> PingLife {
        PingLife {
            owner: PlayerSlot(i32::from_be_bytes(
                block[..4].try_into().expect("four bytes"),
            )),
            age: f32::from_be_bytes(block[4..8].try_into().expect("four bytes")),
        }
    }

    /// Writes the block as the original lays it out.
    pub fn write(&self, block: &mut [u8]) {
        block[..4].copy_from_slice(&self.owner.0.to_be_bytes());
        block[4..8].copy_from_slice(&self.age.to_be_bytes());
    }
}

/// What the ping's functions ask of the rest of the game: one call of the original each.
pub trait PingServices: ActorWorld {
    /// `func_80100094(actor, 0)`: the actor's data block 0, read.
    ///
    /// # Panics
    ///
    /// If the actor has no such block.
    fn ping_life(&mut self, actor: ActorIndex) -> PingLife;

    /// The writes the original makes through the pointer `func_80100094` gave: the block, stored (no call of
    /// the original).
    ///
    /// # Panics
    ///
    /// If the actor has no such block.
    fn store_ping_life(&mut self, actor: ActorIndex, life: &PingLife);

    /// `func_800D8FF8`. The frame's time step in seconds.
    fn frame_delta(&mut self) -> f32;

    /// `func_800F5A00`. Where the player is.
    fn owner_position(&mut self, owner: PlayerSlot) -> Vec3;

    /// `func_800A940C`. The player's pane.
    fn pane_of(&mut self, owner: PlayerSlot) -> i32;

    /// `func_800C4B90`. Adds a lens shake of the two amounts to a pane's view.
    fn add_wobble(&mut self, pane: i32, left: f32, right: f32);

    /// `func_800CB840`. Stores who asks the collision now.
    fn set_querier(&mut self, mode: i16, actor: ActorIndex);

    /// `func_800CB870`. Nobody asks.
    fn clear_querier(&mut self);

    /// `func_80109CC4`. Hits the markers of the other kinds within a radius of a point, for an attacker.
    fn hit_other_kinds(&mut self, point: &Vec3, radius: f32, attacker: MarkerId);

    /// `func_800FFA88`. Marks the actor of a marker for deletion.
    fn delete_marker_actor(&mut self, marker: MarkerId);

    /// `func_80108474` with the ping's actor id and yaw 0. Spawns the actor; `None` for none.
    fn spawn_ping_actor(&mut self, position: &Vec3) -> Option<ActorIndex>;

    /// `func_801039E4`. The model of the actor of a marker.
    fn ping_model(&mut self, marker: MarkerId) -> Option<AssetRef>;

    /// `func_800E3A58`. The rotation of the view.
    fn view_rotation(&mut self) -> Vec3;

    /// `func_800DF410`. The environment alpha of the next draw.
    fn set_ping_alpha(&mut self, alpha: i32);

    /// `func_800DF830`. The render mode of the next draw.
    fn set_ping_render_mode(&mut self, mode: i32);

    /// `func_800DE448`, with the bone 0. Draws the model.
    fn draw_ping_model(
        &mut self,
        position: &Vec3,
        rotation: &Vec3,
        scale: f32,
        model: Option<AssetRef>,
    );
}

/// The worlds the ping's functions need (T4's `PingBounds`: the actors and the services).
pub trait PingBounds: ActorWorld + PingServices {}

impl<W> PingBounds for W where W: ActorWorld + PingServices {}

/// The actor's marker.
///
/// # Panics
///
/// If the actor has none.
fn marker_of<W: ActorWorld>(world: &W, actor: ActorIndex) -> MarkerId {
    world
        .actors()
        .get(actor)
        .marker
        .expect("sonar ping: the actor has no marker")
}

/// F1. Draws the rings (`func_80800000_chping`): up to three, one every 0.4 seconds of age, each in its
/// first 3 seconds, growing, with an alpha that pulses and fades.
///
/// # Panics
///
/// If the actor has no marker.
#[doc(alias = "func_80800000_chping")]
pub fn ping_draw<W: PingBounds>(world: &mut W, actor: ActorIndex, _list: &mut DisplayList) {
    let life = world.ping_life(actor);
    let marker = marker_of(world, actor);
    let model = world.ping_model(marker);
    let rotation = world.view_rotation();
    for ring in 0..RING_COUNT {
        let t = life.age - ring as f32 * RING_GAP;
        if t < 0.0 {
            continue;
        }
        if RING_SECONDS < t {
            continue;
        }
        let scale = remap_clamped(t, 0.0, RING_SECONDS, RING_SCALE.0, RING_SCALE.1);
        let fade = remap_clamped(life.age, 0.0, RING_SECONDS, ALPHA_SWING.0, ALPHA_SWING.1);
        let pulse = sin_degrees(fraction_of_period(life.age, PULSE_PERIOD) * 360.0);
        world.set_ping_alpha(truncate_to_i32(ALPHA_BASE + fade + fade * pulse));
        world.set_ping_render_mode(RING_RENDER_MODE);
        let position = world.actors().get(actor).position;
        world.draw_ping_model(&position, &rotation, scale, model);
    }
}

/// F2. A frame of the ping (`func_808001B8_chping`): it moves to 60 above its player, wobbles the player's
/// view, sends the area hit while it is younger than 3 seconds (the marker is collidable for the hit and not after it; the plan's C2 has it the other way round), ages by the frame's time step and, past 4.2
/// seconds, marks itself for deletion.
///
/// # Panics
///
/// If the actor has no marker.
#[doc(alias = "func_808001B8_chping")]
pub fn ping_update<W: PingBounds>(world: &mut W, actor: ActorIndex) {
    let mut life = world.ping_life(actor);
    let owner = life.owner;
    let mut position = world.owner_position(owner);
    position.y += FOLLOW_HEIGHT;
    vec3::copy(&mut world.actors_mut().get_mut(actor).position, &position);
    let age = life.age;
    let phase = fraction_of_period(age, PULSE_PERIOD);
    let left = sin_degrees(phase * 360.0);
    let right = sin_degrees(phase * 360.0 + 180.0);
    let strength = remap_clamped(age, 0.0, RING_SECONDS, WOBBLE_STRENGTH.0, WOBBLE_STRENGTH.1);
    let pane = world.pane_of(owner);
    world.add_wobble(pane, left * strength, right * strength);
    if age < RING_SECONDS {
        let radius = remap_clamped(age, 0.0, RING_SECONDS, HIT_RADIUS.0, HIT_RADIUS.1);
        let marker = marker_of(world, actor);
        set_collidable(world, actor, true);
        world.set_querier(HIT_QUERY_MODE, actor);
        let point = world.actors().get(actor).position;
        world.hit_other_kinds(&point, radius, marker);
        world.clear_querier();
        set_collidable(world, actor, false);
    }
    life.age += world.frame_delta();
    world.store_ping_life(actor, &life);
    if life.age > LIFETIME {
        let marker = marker_of(world, actor);
        world.delete_marker_actor(marker);
    }
}

/// F3. Spawns a ping at a player (`chping_entrypoint_0`): the actor starts at the player's position, aged 0,
/// following the player, not collidable (`func_8010A570` clears the bit: the plan's C3 has it the other way round). The result is the actor's marker.
///
/// # Panics
///
/// "sonar ping: the spawn finds no actor" if the spawn makes none (the original stores through NULL; a glitch
/// candidate, Q-4dT2-10) and if the actor has no marker.
#[doc(alias = "chping_entrypoint_0")]
pub fn spawn_sonar_ping<W: PingBounds>(world: &mut W, player: PlayerSlot) -> MarkerId {
    let position = world.owner_position(player);
    let actor = world
        .spawn_ping_actor(&position)
        .expect("sonar ping: the spawn finds no actor");
    let mut life = world.ping_life(actor);
    life.age = 0.0;
    life.owner = player;
    world.store_ping_life(actor, &life);
    set_collidable(world, actor, false);
    marker_of(world, actor)
}

/// F4. The ping's kind (`chping_entrypoint_1`, the getter of `D_80800410_chping`): its actor id and the
/// hooks the code names; the rest of the descriptor is the content's.
#[doc(alias = "chping_entrypoint_1")]
#[doc(alias = "D_80800410_chping")]
pub fn sonar_ping_entry<W: PingBounds>() -> ActorInfo<W> {
    ActorInfo {
        actor_id: PING_ACTOR,
        update: Some(ping_update::<W>),
        draw: Some(ping_draw::<W>),
        ..ActorInfo::default()
    }
}

#[cfg(test)]
mod tests;
