//! `actors::transformations::submarine::torpedo` (TU `ch/torpedo.c`, overlay `chtorpedo`, actor 0x168): the
//! submarine's torpedo. A homing projectile that leaves a bubble trail under water and smoke above, and explodes
//! on a wall, on a marker or a player it crosses, after 3 seconds or when told: a light flash, an area hit of 150
//! on the markers, a shot at every player within 150 and, unless quiet, a camera shake, a flash behind it and
//! bubbles in water. When it is removed it calls its owner back (the submarine's `torpedo_gone`) with the
//! message 5. On the map 0x181 it homes on actors of kind 0x1C7, on a split-screen map on players.
//!
//! The kind's state is its data block 0 ([`TorpedoLife`], 0x34 bytes), which the world keeps
//! ([`TorpedoServices::torpedo_life`]), the velocity in the actor's local motion and the phase in the actor's kind
//! state ([`TorpedoPhase`]).
//!
//! # Provenance
//!
//! - The kind's descriptor `D_8080095C_chtorpedo` is initialised data of the overlay: [`torpedo_entry`] gives the
//!   actor id and the three hooks the code names (the update, the removal and the message hook); the rest of the
//!   descriptor (the alternative update `func_80105834`, the draw `func_80101870`, the handlers `func_80108ED0`,
//!   the spawn hook `func_80107C2C`, the marker kind and the flag words) is the content's and the framework's.
//! - The four particle scripts and the light's colour are overlay data: [`scripts`] names them by symbol (G10),
//!   places in the tables the world loads.
//! - The original's phase change `func_808001E0_chtorpedo` calls `func_80101FDC` without arguments: the actor and
//!   the phase are the incoming registers ([`TorpedoServices::start_phase`], G4).
//! - The collidable bit is the framework's [`set_collidable`]: `func_8010A590` sets it and `func_8010A570`
//!   clears it.
//!
//! # Glitch candidate
//!
//! A spawn that finds no actor ("torpedo: the spawn finds no actor") reads and writes through the NULL pointer in
//! the original (Q-4dT2-10).

use crate::actors::framework::array::ActorIndex;
use crate::actors::framework::kind::{ActorId, ActorInfo};
use crate::actors::framework::markers::{MarkerId, set_collidable};
use crate::actors::framework::messages::Message;
use crate::actors::framework::world::{ActorWorld, ParticleScriptRef};
use crate::actors::player::PlayerSlot;
use crate::actors::transformations::submarine::component::TorpedoOwnerHook;
use crate::subsystems::camera::shakes::ShakeAxis;
use crate::subsystems::combat::homing::Homing;
use crate::subsystems::physics::steps::{Motion, MoveResult, MoveSteps};
use crate::world::manager::MapId;
use crate::world::spatial::SurfaceFlags;
use bt_core::math::angle::pitch_and_yaw_of_vector;
use bt_core::math::vec3::{self, Vec3};
use bt_render::lighting::light_list::LightId;
use bt_render::particles::manager::EmitterId;

/// N1. The torpedo's actor id.
pub const TORPEDO_ACTOR: ActorId = ActorId(0x168);

/// N2. The map on which the torpedo homes on actors (Jolly Roger's sea-bottom cavern, the minisub challenge)
/// and the kind of the actors it homes on.
pub const MINISUB_MAP: MapId = MapId(0x181);
pub const MINISUB_TARGET: i32 = 0x1C7;

/// N3. The messages the kind answers (the framework names 5 and 0x2C and 0x95; 0x78 and 0x98 are the kind's).
pub const DETONATE: Message = Message::TARGET_DETONATE;
pub const OWNER_GONE: Message = Message::OWNER_GONE;
pub const RECALLED: Message = Message(0x78);
pub const QUIET_BLAST: Message = Message(0x98);

/// The hit source a torpedo ignores once it is activated (a literal of the code).
const IGNORED_SOURCE: u32 = 0x10;

/// The bubbles of the trail: half size, and how far above the torpedo they rise (literals of the code).
const TRAIL_BUBBLE_SIZE: f32 = 5.0;
const BUBBLE_RISE: f32 = 200.0;

/// The blast's camera shake: the axis, the amplitude and the decay (literals of the code).
const BLAST_SHAKE: (u8, f32, f32) = (0, 20.0, 0.6);

/// How far behind the torpedo the flash and the blast's bubbles appear (literals of the code).
const FLASH_BEHIND: f32 = -70.0;
const BLAST_BUBBLES_BEHIND: f32 = -50.0;

/// The blast's bubbles: half size (a literal of the code).
const BLAST_BUBBLE_SIZE: f32 = 100.0;

/// The blast's light: the inner and the outer radius, and the fade's time and flags (literals of the code).
const LIGHT_RADII: (f32, f32) = (300.0, 750.0);
const LIGHT_FADE: (f32, i32) = (1.0, 1);

/// The collision mode the torpedo asks as (a literal of the code).
const QUERIER_MODE: i16 = 6;

/// The blast's area hit: radius and contact kind (literals of the code).
const BLAST_RADIUS: f32 = 150.0;
const BLAST_KIND: i32 = 2;

/// The players within the blast's radius are shot from this far behind the torpedo (a literal of the code).
const SHOT_FROM_BEHIND: f32 = -200.0;

/// What a shot passes: the damage and the kind (the order of `func_800F7A7C`'s third and fourth word).
const SHOT_DAMAGE: i32 = 1;
const SHOT_KIND: i32 = 7;

/// The flight's move word, the move result that says a wall was hit, and the spin in degrees per second.
const FLIGHT_STEPS: MoveSteps = MoveSteps(0x100004);
const HIT_WALL: u32 = 0x20;
const SPIN_RATE: f32 = 1200.0;

/// The radius of the sweep against the markers and of the crossing test against the players.
const SWEEP_RADIUS: f32 = 40.0;
const CROSS_RADIUS: f32 = 40.0;

/// How long a torpedo flies before it explodes, in seconds.
const FLIGHT_SECONDS: f32 = 3.0;

/// The mask of the surfaces the spawn's wall test skips (a literal of the code), and the unit step from the wall.
const SPAWN_WALL_MASK: SurfaceFlags = SurfaceFlags(0x20020);
const SPAWN_STEP: f32 = 1.0;

/// The homing's turn limit, and the search's length and radius (literals of the code).
const TURN_LIMIT: f32 = 4000.0;
const SEARCH_LENGTH: f32 = 4000.0;
const SEARCH_RADIUS: f32 = 1200.0;

/// The overlay's data by symbol (G10): places in the tables the world loads.
pub mod scripts {
    use super::{ParticleScriptRef, TorpedoLightColour};
    /// `D_808008F4_chtorpedo`: the bubbles of the trail.
    pub const BUBBLE_TRAIL: ParticleScriptRef = ParticleScriptRef(0);
    /// `D_80800918_chtorpedo`: the smoke of the trail.
    pub const SMOKE_TRAIL: ParticleScriptRef = ParticleScriptRef(1);
    /// `D_808008B4_chtorpedo`: the flash behind the torpedo.
    pub const FLASH: ParticleScriptRef = ParticleScriptRef(2);
    /// `D_80800840_chtorpedo`: the blast's bubbles.
    pub const BLAST_BUBBLES: ParticleScriptRef = ParticleScriptRef(3);
    /// `D_80800950_chtorpedo`: the blast light's colour (three words).
    pub const LIGHT_COLOUR: TorpedoLightColour = TorpedoLightColour(0);
}

/// A colour of the light the world loads: a place in its table of the kind's colours (G10).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TorpedoLightColour(pub u16);

/// T1. The torpedo's phase (the actor's kind state) \[O2, second form: written 2 and 3; the update handles 2 and
/// 3\].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TorpedoPhase(pub u8);

impl TorpedoPhase {
    /// Flies and homes.
    pub const FLYING: TorpedoPhase = TorpedoPhase(2);
    /// Has exploded: the actor is removed on the next update.
    pub const EXPLODED: TorpedoPhase = TorpedoPhase(3);
}

/// T2. The torpedo's data block 0 (0x34 bytes): its homing, where it was, how long it has flown, the water's
/// height, whether the blast is quiet, and the owner's callback with its argument.
pub struct TorpedoLife<W> {
    /// +0x00: the homing (0x14 bytes); the searcher is the player who fired.
    pub homing: Homing,
    /// +0x14: where the torpedo was at the end of the last update.
    pub last_position: Vec3,
    /// +0x20: the seconds flown.
    pub age: f32,
    /// +0x24: the height of the water the torpedo was fired in.
    pub water_height: f32,
    /// +0x28: set by the message [`QUIET_BLAST`]: the blast has no effects \[O1: 0 at the spawn, 1 on the
    /// message\].
    pub quiet: bool,
    /// +0x2C: the owner's callback, called when the torpedo ends \[O4: both callers test it\].
    pub owner: Option<TorpedoOwnerHook<W>>,
    /// +0x30: the owner's argument (the player's slot word).
    pub argument: i32,
}

impl<W> Clone for TorpedoLife<W> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<W> Copy for TorpedoLife<W> {}

impl<W> Default for TorpedoLife<W> {
    fn default() -> Self {
        TorpedoLife {
            homing: Homing::default(),
            last_position: Vec3::ZERO,
            age: 0.0,
            water_height: 0.0,
            quiet: false,
            owner: None,
            argument: 0,
        }
    }
}

/// What the torpedo's functions ask of the rest of the game: one call of the original each.
pub trait TorpedoServices: ActorWorld + Sized {
    /// `func_80100094(actor, 0)`: the actor's data block 0, read.
    ///
    /// # Panics
    ///
    /// If the actor has no such block.
    fn torpedo_life(&mut self, actor: ActorIndex) -> TorpedoLife<Self>;

    /// The writes the original makes through the pointer `func_80100094` gave: the actor's data block 0,
    /// stored (no call of the original).
    ///
    /// # Panics
    ///
    /// If the actor has no such block.
    fn store_torpedo_life(&mut self, actor: ActorIndex, life: &TorpedoLife<Self>);

    /// `func_800D8FF8`: the frame's time step in seconds.
    fn frame_delta(&mut self) -> f32;

    /// `_fxairbub_entrypoint_1`: air bubbles in a box around a position; the emitter.
    fn spawn_air_bubbles(
        &mut self,
        position: &Vec3,
        half_size: f32,
        count: f32,
        scale: f32,
    ) -> EmitterId;

    /// `_fxdlsmoke_entrypoint_0`: one puff of smoke at a position; the emitter.
    fn spawn_smoke_puff(&mut self, position: &Vec3) -> EmitterId;

    /// `func_800BABB8`: runs a particle script on an emitter (none: a new one) at a position, with a second
    /// point, scaled.
    fn run_script(
        &mut self,
        emitter: Option<EmitterId>,
        position: &Vec3,
        point: Option<&Vec3>,
        scale: f32,
        script: ParticleScriptRef,
    );

    /// `func_800E1610`: starts a camera shake at a point.
    fn start_shake_at(&mut self, axis: ShakeAxis, amplitude: f32, decay: f32, position: &Vec3);

    /// `func_800C8A98`: a free light.
    fn allocate_light(&mut self) -> LightId;

    /// `func_800C8E84`: the light's colour, from the kind's table.
    fn set_light_colour(&mut self, light: LightId, colour: TorpedoLightColour);

    /// `func_800C8CB8`: the light's position.
    fn set_light_position(&mut self, light: LightId, position: &Vec3);

    /// `func_800C8E54`: the light's inner and outer radius.
    fn set_light_radii(&mut self, light: LightId, inner: f32, outer: f32);

    /// `_chlightfader_entrypoint_1`: fades a light out over a time.
    fn fade_out_light(&mut self, light: LightId, duration: f32, flags: i32);

    /// `func_800CB840`: stores who asks the collision now.
    fn set_querier(&mut self, mode: i16, actor: ActorIndex);

    /// `func_800CB870`: nobody asks.
    fn clear_querier(&mut self);

    /// `func_80109BEC`: hits the markers within a radius of a point, with a contact kind, for an attacker.
    fn hit_markers_in_radius(
        &mut self,
        point: &Vec3,
        radius: f32,
        kind: i32,
        attacker: Option<MarkerId>,
    );

    /// `func_8010CC10`: finds the players within a radius of a point; whether there are any.
    fn collect_players_within(&mut self, point: &Vec3, radius: f32) -> bool;

    /// `func_8010CCE0`: starts the reading of the players found.
    fn rewind_players(&mut self);

    /// `func_8010CCEC`: the next player found, if any.
    fn next_player(&mut self) -> Option<PlayerSlot>;

    /// `func_8010D350`: the player a segment crosses within a radius, other than the searcher, if any.
    fn player_crossed_by(
        &mut self,
        from: &Vec3,
        to: &Vec3,
        radius: f32,
        searcher: PlayerSlot,
    ) -> Option<PlayerSlot>;

    /// `func_800F7A7C`: shoots a player.
    fn shoot_player(
        &mut self,
        player: PlayerSlot,
        shooter: PlayerSlot,
        damage: i32,
        kind: i32,
        from: &Vec3,
    );

    /// `func_8010B990`: the steps of a move word on the actor. The original works on the actor's block in
    /// place: it reads the motion the caller has stored (so `motion` is stored before the call), and what it
    /// leaves in `motion` is stored again by the caller.
    fn move_actor(
        &mut self,
        actor: ActorIndex,
        motion: &mut Motion,
        steps: MoveSteps,
    ) -> MoveResult;

    /// `func_8010AA78`: where the last wall test of a move step ended.
    fn last_step_end(&mut self) -> Vec3;

    /// `func_800CD820`: the first marker on a sphere's sweep, for an asker.
    fn first_marker_on_sweep(
        &mut self,
        asker: MarkerId,
        from: &Vec3,
        to: &Vec3,
        radius: f32,
    ) -> Option<MarkerId>;

    /// `_sumissilehome_entrypoint_5`: the homing's search for a target along the velocity, in a cone of
    /// `length` and `radius`.
    fn search_target(
        &mut self,
        actor: ActorIndex,
        homing: &mut Homing,
        velocity: &Vec3,
        length: f32,
        radius: f32,
    );

    /// `_sumissilehome_entrypoint_6`: turns the velocity towards the target.
    fn steer(&mut self, actor: ActorIndex, homing: &mut Homing, velocity: &mut Vec3);

    /// `func_800C6A7C`: a segment against the map; on a hit `to` is the hit point and `normal` the surface's
    /// normal.
    fn segment_hit(
        &mut self,
        from: &Vec3,
        to: &mut Vec3,
        normal: &mut Vec3,
        skip: SurfaceFlags,
    ) -> bool;

    /// `func_80108474(0x168, position, 0)`: spawns a torpedo's actor at a point (truncated); `None` where the
    /// spawn fails.
    fn spawn_torpedo_actor(&mut self, position: &Vec3) -> Option<ActorIndex>;

    /// `func_80101FDC`: starts the phase of the actor's kind table (the kind state is the phase).
    fn start_phase(&mut self, actor: ActorIndex, phase: TorpedoPhase);

    /// `func_800EA05C`: the current map.
    fn current_map(&mut self) -> MapId;

    /// `func_800EA068(0x20)`: whether the map is a split-screen map.
    fn split_screen(&mut self) -> bool;
}

/// The worlds the torpedo's functions need (T2's `TorpedoBounds`: the actors and the services).
pub trait TorpedoBounds: TorpedoServices {}

impl<W> TorpedoBounds for W where W: TorpedoServices {}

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
        .expect("torpedo: the actor has no marker")
}

/// The actor's local block as the [`Motion`] the move steps take (eight big-endian floats).
fn motion_of<W: ActorWorld>(world: &W, actor: ActorIndex) -> Motion {
    let local = &world.actors().get(actor).local;
    let float = |index: usize| {
        f32::from_be_bytes(
            local[4 * index..4 * index + 4]
                .try_into()
                .expect("four bytes"),
        )
    };
    Motion {
        anchor: Vec3::new(float(0), float(1), float(2)),
        speed: float(3),
        velocity: Vec3::new(float(4), float(5), float(6)),
        vertical: float(7),
    }
}

/// Stores a [`Motion`] back into the actor's local block.
fn store_motion<W: ActorWorld>(world: &mut W, actor: ActorIndex, motion: &Motion) {
    let floats = [
        motion.anchor.x,
        motion.anchor.y,
        motion.anchor.z,
        motion.speed,
        motion.velocity.x,
        motion.velocity.y,
        motion.velocity.z,
        motion.vertical,
    ];
    let local = &mut world.actors_mut().get_mut(actor).local;
    for (index, value) in floats.into_iter().enumerate() {
        local[4 * index..4 * index + 4].copy_from_slice(&value.to_be_bytes());
    }
}

/// The actor's velocity (+0x28).
fn velocity_of<W: ActorWorld>(world: &W, actor: ActorIndex) -> Vec3 {
    motion_of(world, actor).velocity
}

/// F1. The trail (`func_80800000_chtorpedo`): bubbles under the water's height, smoke above it.
#[doc(alias = "func_80800000_chtorpedo")]
pub fn spawn_trail<W: TorpedoServices>(world: &mut W, actor: ActorIndex, water_height: f32) {
    let position = world.actors().get(actor).position;
    if position.y < water_height {
        let bubbles =
            world.spawn_air_bubbles(&position, TRAIL_BUBBLE_SIZE, position.y + BUBBLE_RISE, 1.0);
        world.run_script(Some(bubbles), &position, None, 1.0, scripts::BUBBLE_TRAIL);
    } else {
        let puff = world.spawn_smoke_puff(&position);
        world.run_script(Some(puff), &position, None, 1.0, scripts::SMOKE_TRAIL);
    }
}

/// F2. The blast's effects (`func_808000B8_chtorpedo`), unless the block says quiet: a camera shake, a flash
/// behind the torpedo and, under the water's height, bubbles.
#[doc(alias = "func_808000B8_chtorpedo")]
pub fn spawn_blast_effects<W: TorpedoServices>(world: &mut W, actor: ActorIndex) {
    let life = world.torpedo_life(actor);
    if life.quiet {
        return;
    }
    let position = world.actors().get(actor).position;
    let velocity = velocity_of(world, actor);
    world.start_shake_at(
        ShakeAxis(BLAST_SHAKE.0),
        BLAST_SHAKE.1,
        BLAST_SHAKE.2,
        &position,
    );
    let mut behind = Vec3::ZERO;
    vec3::set_length_into(&mut behind, &velocity, FLASH_BEHIND);
    vec3::add_assign(&mut behind, &position);
    world.run_script(None, &behind, None, 1.0, scripts::FLASH);
    vec3::set_length_into(&mut behind, &velocity, BLAST_BUBBLES_BEHIND);
    vec3::add_assign(&mut behind, &position);
    if position.y < life.water_height {
        let bubbles =
            world.spawn_air_bubbles(&behind, BLAST_BUBBLE_SIZE, behind.y + BUBBLE_RISE, 1.0);
        world.run_script(
            Some(bubbles),
            &behind,
            Some(&position),
            1.0,
            scripts::BLAST_BUBBLES,
        );
    }
}

/// F3. Changes the phase (`func_808001E0_chtorpedo`): when it differs from the one in force, the kind's table
/// starts it, and entering [`TorpedoPhase::EXPLODED`] flashes a light, hits the markers around, shoots the
/// players within the radius from behind the torpedo and plays the effects.
#[doc(alias = "func_808001E0_chtorpedo")]
pub fn set_torpedo_phase<W: TorpedoServices>(
    world: &mut W,
    actor: ActorIndex,
    new_phase: TorpedoPhase,
) {
    if u32::from(new_phase.0) == world.actors().get(actor).territory.kind_state() {
        return;
    }
    world.start_phase(actor, new_phase);
    if TorpedoPhase(world.actors().get(actor).territory.kind_state() as u8)
        != TorpedoPhase::EXPLODED
    {
        return;
    }
    let position = world.actors().get(actor).position;
    let light = world.allocate_light();
    world.set_light_colour(light, scripts::LIGHT_COLOUR);
    world.set_light_position(light, &position);
    world.set_light_radii(light, LIGHT_RADII.0, LIGHT_RADII.1);
    world.set_querier(QUERIER_MODE, actor);
    let attacker = world.actors().get(actor).marker;
    world.hit_markers_in_radius(&position, BLAST_RADIUS, BLAST_KIND, attacker);
    if world.collect_players_within(&position, BLAST_RADIUS) {
        let velocity = velocity_of(world, actor);
        let mut from = Vec3::ZERO;
        vec3::set_length_into(&mut from, &velocity, SHOT_FROM_BEHIND);
        vec3::add_assign(&mut from, &position);
        world.rewind_players();
        while let Some(target) = world.next_player() {
            let shooter = world.torpedo_life(actor).homing.searcher;
            world.shoot_player(target, shooter, SHOT_DAMAGE, SHOT_KIND, &from);
        }
    }
    world.fade_out_light(light, LIGHT_FADE.0, LIGHT_FADE.1);
    world.clear_querier();
    spawn_blast_effects(world, actor);
}

/// F4. Turns the torpedo along its flight (`func_80800350_chtorpedo`): pitch against the climb, yaw with the
/// heading. \[D\] The original is declared `int` and has no `return`.
#[doc(alias = "func_80800350_chtorpedo")]
pub fn face_velocity<W: ActorWorld>(world: &mut W, actor: ActorIndex) {
    let velocity = velocity_of(world, actor);
    let mut angles = Vec3::ZERO;
    pitch_and_yaw_of_vector(&velocity, &mut angles);
    let rotation = &mut world.actors_mut().get_mut(actor).rotation;
    rotation.x = -angles.x;
    rotation.y = angles.y;
}

/// F5. The kind's removal hook (`func_80800394_chtorpedo`): calls the owner back with the message 5 and its
/// argument.
///
/// # Panics
///
/// If the actor has no marker and an owner.
#[doc(alias = "func_80800394_chtorpedo")]
pub fn torpedo_on_remove<W: TorpedoServices>(world: &mut W, actor: ActorIndex) {
    let life = world.torpedo_life(actor);
    if let Some(hook) = life.owner {
        let marker = marker_of(world, actor);
        hook(world, marker, DETONATE, life.argument);
    }
}

/// F6. The kind's update (`func_808003DC_chtorpedo`). A flying torpedo homes, moves, turns, spins, leaves its
/// trail and sweeps for markers and players; a wall, a marker, a crossed player or 3 seconds of flight make it
/// explode. An exploded torpedo is removed. Then the age and the last position are brought up.
///
/// # Panics
///
/// If the actor has no marker.
#[doc(alias = "func_808003DC_chtorpedo")]
pub fn torpedo_update<W: TorpedoServices>(world: &mut W, actor: ActorIndex) {
    let mut life = world.torpedo_life(actor);
    let timer = life.age;
    let step = world.frame_delta();
    match TorpedoPhase(world.actors().get(actor).territory.kind_state() as u8) {
        TorpedoPhase::FLYING => {
            let mut motion = motion_of(world, actor);
            world.steer(actor, &mut life.homing, &mut motion.velocity);
            world.store_torpedo_life(actor, &life);
            store_motion(world, actor, &motion);
            let moved = world.move_actor(actor, &mut motion, FLIGHT_STEPS);
            store_motion(world, actor, &motion);
            if moved.0 == HIT_WALL {
                let end = world.last_step_end();
                world.actors_mut().get_mut(actor).position = end;
            }
            face_velocity(world, actor);
            world.actors_mut().get_mut(actor).rotation.z += step * SPIN_RATE;
            spawn_trail(world, actor, life.water_height);
            set_collidable(world, actor, true);
            world.set_querier(QUERIER_MODE, actor);
            let position = world.actors().get(actor).position;
            let marker = marker_of(world, actor);
            let hit_marker =
                world.first_marker_on_sweep(marker, &life.last_position, &position, SWEEP_RADIUS);
            world.clear_querier();
            set_collidable(world, actor, false);
            let mut done = hit_marker.is_some();
            let crossed = world.player_crossed_by(
                &life.last_position,
                &position,
                CROSS_RADIUS,
                life.homing.searcher,
            );
            if crossed.is_some() {
                done = true;
            }
            if moved.0 == HIT_WALL || done || FLIGHT_SECONDS < timer {
                set_torpedo_phase(world, actor, TorpedoPhase::EXPLODED);
            }
        }
        TorpedoPhase::EXPLODED => world.framework_mut().mark_for_deletion(actor),
        _ => {}
    }
    life.age = timer + step;
    life.last_position = world.actors().get(actor).position;
    world.store_torpedo_life(actor, &life);
}

/// F7. Spawns a torpedo (`chtorpedo_entrypoint_0`): at the muzzle, moved to a unit step off a wall the segment
/// from the aim point to the muzzle hits; flying along `velocity`, owned by the player `slot` (whose callback
/// `owner` is called when it ends), in water of `water_height`; homing on actors on the map 0x181, on players on
/// a split-screen map. Returns the torpedo's marker. The original changes its muzzle array in place; nothing
/// reads it afterwards.
///
/// # Panics
///
/// "torpedo: the spawn finds no actor" if the actor array is full (the original writes through a NULL pointer; a
/// glitch candidate, Q-4dT2-10), and as the spawn for a position that does not fit an `i32`.
#[doc(alias = "chtorpedo_entrypoint_0")]
pub fn spawn_torpedo<W: TorpedoServices>(
    world: &mut W,
    muzzle: &Vec3,
    aim: &Vec3,
    velocity: &Vec3,
    owner: TorpedoOwnerHook<W>,
    slot: i32,
    water_height: f32,
) -> MarkerId {
    let mut muzzle = *muzzle;
    let mut normal = Vec3::ZERO;
    if world.segment_hit(aim, &mut muzzle, &mut normal, SPAWN_WALL_MASK) {
        let mut step = Vec3::ZERO;
        vec3::subtract(&mut step, aim, &muzzle);
        vec3::set_length(&mut step, SPAWN_STEP);
        vec3::add_assign(&mut muzzle, &step);
    }
    let actor = world
        .spawn_torpedo_actor(&muzzle)
        .expect("torpedo: the spawn finds no actor");
    let mut life = world.torpedo_life(actor);
    let mut motion = motion_of(world, actor);
    motion.vertical = 0.0;
    motion.velocity = *velocity;
    store_motion(world, actor, &motion);
    face_velocity(world, actor);
    life.last_position = muzzle;
    life.age = 0.0;
    life.owner = Some(owner);
    life.argument = slot;
    life.water_height = water_height;
    life.quiet = false;
    set_collidable(world, actor, false);
    life.homing.reset();
    life.homing.set_searcher(PlayerSlot(slot));
    if world.current_map() == MINISUB_MAP {
        life.homing.track_actors(MINISUB_TARGET);
    } else if world.split_screen() {
        life.homing.set_track_player(1);
    }
    life.homing.limit_turn(TURN_LIMIT);
    world.search_target(
        actor,
        &mut life.homing,
        &motion.velocity,
        SEARCH_LENGTH,
        SEARCH_RADIUS,
    );
    world.store_torpedo_life(actor, &life);
    set_torpedo_phase(world, actor, TorpedoPhase::FLYING);
    marker_of(world, actor)
}

/// F8. The kind's message hook (`func_80800720_chtorpedo`): the owner's end removes the torpedo without a
/// callback, a detonation explodes it, the activation makes it ignore hit source 0x10, a recall calls the owner
/// back with the message 0x78 and removes it, and a quiet blast silences its effects. The reply is 1 for each
/// of these and 0 for any other message.
///
/// # Panics
///
/// If the actor has no marker and a recall finds an owner.
#[doc(alias = "func_80800720_chtorpedo")]
pub fn torpedo_on_message<W: TorpedoServices>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    _argument: i32,
) -> i32 {
    let mut life = world.torpedo_life(actor);
    match message {
        OWNER_GONE => {
            life.owner = None;
            world.store_torpedo_life(actor, &life);
            world.framework_mut().mark_for_deletion(actor);
            1
        }
        DETONATE => {
            set_torpedo_phase(world, actor, TorpedoPhase::EXPLODED);
            1
        }
        Message::ACTIVATED => {
            world
                .actors_mut()
                .get_mut(actor)
                .lifecycle
                .set_ignored_hit_sources(IGNORED_SOURCE);
            1
        }
        RECALLED => {
            if let Some(hook) = life.owner {
                let marker = marker_of(world, actor);
                hook(world, marker, RECALLED, life.argument);
                life.owner = None;
                world.store_torpedo_life(actor, &life);
            }
            world.framework_mut().mark_for_deletion(actor);
            1
        }
        QUIET_BLAST => {
            life.quiet = true;
            world.store_torpedo_life(actor, &life);
            1
        }
        _ => 0,
    }
}

/// F9. The torpedo's kind (`chtorpedo_entrypoint_1`, the getter of `D_8080095C_chtorpedo`): its actor id and
/// the hooks the code names; the rest of the descriptor is the content's.
#[doc(alias = "chtorpedo_entrypoint_1")]
#[doc(alias = "D_8080095C_chtorpedo")]
pub fn torpedo_entry<W: TorpedoBounds>() -> ActorInfo<W> {
    ActorInfo {
        actor_id: TORPEDO_ACTOR,
        update: Some(torpedo_update::<W>),
        on_remove: Some(torpedo_on_remove::<W>),
        on_message: Some(torpedo_on_message::<W>),
        ..ActorInfo::default()
    }
}

#[cfg(test)]
mod tests;
