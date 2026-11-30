//! The explosion of the eggs (`overlays/ch/egg/splode.c`): the actor the grenade, proximity and
//! clockwork eggs leave. It grows a blast sphere over about 0.45 seconds, shakes the camera and
//! the controller of the owner, starts particles and a light, hurts the players in range
//! (unless it is spared) and strikes every marker in range.
//!
//! Wave 4c's rest of `g6/egg_kinds` ports the eleven functions of the overlay.
//!
//! Which original global became which field: the actor's data block 0 (0x14 bytes) is
//! [`ExplosionState`]; the actor's state is the six bits of `territory` at +0x70 (2 and 3: the
//! blast of the grenade and proximity eggs, 4: the clockwork egg's, 5: the end).
//!
//! Equivalence decisions:
//! - The original's two spawn functions fill the block of an actor the framework spawned; the port
//!   writes the same fields into [`ExplosionState`] ([`spawn_at_actor`], [`spawn_at`]). A spawn
//!   that gives no actor panics (the original reads through NULL).
//! - The overlay's particle records, sound script and light colour are initialised data (ROM
//!   content): the world hands them out ([`ExplosionServices`]).
//! - The player test of the blast's players (`func_808007D4_cheggsplode`) is the world's
//!   `is_noticeable` (`func_800F6478`); the function has no body of its own in the port.

use super::common::{EggHitBounds, LightColour};
use super::types::egg_hit_kind;
use crate::actors::framework::array::ActorIndex;
use crate::actors::framework::kind::{ActorId, ActorInfo};
use crate::actors::framework::markers::MarkerId;
use crate::actors::framework::player_sense::collect_players_within;
use crate::actors::framework::world::ParticleScriptRef;
use crate::actors::player::input::{PlayerInputWorld, RumbleRequest};
use crate::actors::player::{EggKind, PlayerSlot};
use crate::subsystems::collision::Asker;
use bt_core::math::vec3::Vec3;
use bt_render::lighting::light_list::LightId;
use bt_render::particles::manager::EmitterId;

/// The explosion actor's id.
const ACTOR_ID: ActorId = ActorId(0x2B2);

/// T2. The explosion's data block 0 (0x14 bytes).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ExplosionState {
    /// +0x00: the player whose egg it was.
    pub owner: PlayerSlot,
    /// +0x04 (a halfword): the kind of the egg that left it (4, 5 or 6 are the ones that blast).
    pub kind: EggKind,
    /// +0x06 \[O1: 0 or 1\]: the players are not hit.
    pub spare: bool,
    /// +0x08: the seconds since the first update.
    pub time: f32,
    /// +0x0C: the radius the blast ends at.
    pub max_radius: f32,
    /// +0x10 \[O4\]: the light.
    pub light: Option<LightId>,
}

impl Default for ExplosionState {
    fn default() -> Self {
        ExplosionState {
            owner: PlayerSlot(0),
            kind: EggKind::NONE,
            spare: false,
            time: 0.0,
            max_radius: 0.0,
            light: None,
        }
    }
}

/// The world's typed view of an explosion actor's data block.
pub trait ExplosionView {
    /// The explosion's data block 0.
    fn explosion(&self, actor: ActorIndex) -> &ExplosionState;
    /// The explosion's data block 0, to change.
    fn explosion_mut(&mut self, actor: ActorIndex) -> &mut ExplosionState;
}

/// The overlay's particle records the explosion runs (ROM content, by reference).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExplosionScript {
    /// `D_80800820_cheggsplode`: the smoke at 0.12 seconds.
    Smoke,
    /// `D_80800868_cheggsplode`: the fire at 0.12 seconds.
    Fire,
    /// `D_808008E0_cheggsplode`: the embers at 0.12 seconds, outside multiplayer.
    Embers,
    /// `D_808008B0_cheggsplode`: the flash of the first update.
    Flash,
    /// `D_808009E8_cheggsplode`: the blast's emitter.
    Blast,
}

/// What the explosion asks of the lower crates beyond the egg library: one method per original
/// callee (R-lower, form 2; D-4b-5).
pub trait ExplosionServices {
    /// The overlay's record of a particle script.
    fn explosion_script(&mut self, script: ExplosionScript) -> ParticleScriptRef;
    /// `func_800BABB8` with no emitter, no point and the scale 1: runs a particle script at a
    /// position.
    fn run_script_at(&mut self, at: &Vec3, script: ParticleScriptRef);
    /// `func_800B53A4`: a new emitter with room for `capacity` particles.
    fn add_emitter(&mut self, capacity: i32) -> EmitterId;
    /// `func_800BA670`: sets the emitter's asset type from an id.
    fn set_emitter_asset_type(&mut self, emitter: EmitterId, id: u16);
    /// `func_800BABB8` with an emitter: runs a particle script at a position, with the position
    /// as the point too and a scale.
    fn run_emitter_script(
        &mut self,
        emitter: EmitterId,
        at: &Vec3,
        scale: f32,
        script: ParticleScriptRef,
    );
    /// `func_800BA22C`: spawns particles of an emitter.
    fn spawn_particles(&mut self, emitter: EmitterId, count: i32);
    /// `func_800E1610` (`subsystems::camera::shakes::start_shake_at`) with the axis 0: a shake
    /// with a source at a point.
    fn start_shake_at(&mut self, amplitude: f32, decay: f32, at: &Vec3);
    /// `func_8010D930` with the pool 6 and the territory -1: the blast's sound at a position.
    fn play_blast_sound(&mut self, at: &Vec3);
    /// The colour of the light of message 0x95 (the overlay's record `D_808009DC_cheggsplode`).
    fn blast_light_colour(&mut self) -> LightColour;
    /// `_chlightfader_entrypoint_1`: fades a light out to `strength` over `frames` frames; the
    /// light the fader keeps is the answer.
    fn fade_light_kept(&mut self, light: LightId, strength: f32, frames: i32) -> LightId;
    /// `func_80109C4C` (`subsystems::collision::area::hit_markers_in_radius_as`) with the contact
    /// slot 2, no filter and no word: strikes every marker within the radius of the point as the
    /// kind, by the attacker's marker.
    fn strike_area(&mut self, at: &Vec3, radius: f32, attacker: MarkerId, kind: u16);
    /// `func_801084B0`: spawns an actor of an id where another actor is, with its yaw; `None`
    /// where no actor results.
    fn spawn_at_actor_of(&mut self, id: ActorId, actor: ActorIndex) -> Option<ActorIndex>;
    /// `func_80108474`: spawns an actor of an id at a point with a yaw; `None` where no actor
    /// results.
    fn spawn_at_point_of(&mut self, id: ActorId, at: &Vec3, yaw: i32) -> Option<ActorIndex>;
}

/// What the explosion needs of the world.
pub trait ExplosionBounds:
    EggHitBounds + PlayerInputWorld + ExplosionView + ExplosionServices
{
}

impl<W> ExplosionBounds for W where
    W: EggHitBounds + PlayerInputWorld + ExplosionView + ExplosionServices
{
}

/// The explosion's descriptor (`cheggsplode_entrypoint_0`): its actor id and hooks; the rest of the
/// descriptor is initialised data of the build.
#[doc(alias = "cheggsplode_entrypoint_0")]
pub fn explosion_entry<W: ExplosionBounds>() -> ActorInfo<W> {
    ActorInfo {
        actor_id: ACTOR_ID,
        update: Some(explosion_update::<W>),
        first_update: Some(explosion_first_update::<W>),
        on_message: Some(explosion_on_message::<W>),
        ..ActorInfo::default()
    }
}

/// The states of the explosion's actor.
const STATE_HELD: u32 = 2;
const STATE_RADIUS: u32 = 3;
const STATE_CLOCKWORK: u32 = 4;
const STATE_END: u32 = 5;

/// The marker kinds the blast strikes as (the grenade and proximity eggs', the clockwork egg's).
const STRIKE_KIND: u16 = 0x26F;
const CLOCKWORK_STRIKE_KIND: u16 = 0x270;
/// The kinds of egg that leave an explosion with a state of its own.
const KIND_CLOCKWORK: EggKind = EggKind(5);
const KIND_PROXIMITY: EggKind = EggKind(6);
const KIND_GRENADE: EggKind = EggKind(4);
/// The radius of the proximity egg's explosion.
const PROXIMITY_RADIUS: f32 = 350.0;
/// The radius of an explosion of a player in the first-person class, and of any other.
const FIRST_PERSON_RADIUS: f32 = 250.0;
const PLAIN_RADIUS: f32 = 190.0;

/// The radius of the blast of an owner's egg: 250 for a player in the first-person class, else
/// 190, as for a slot that holds no player (`func_80800548_cheggsplode`).
#[doc(alias = "func_80800548_cheggsplode")]
pub fn blast_radius<W: EggHitBounds>(world: &mut W, owner: PlayerSlot) -> f32 {
    if world.slot_in_use(owner) {
        if world.in_first_person_class_of(owner) {
            FIRST_PERSON_RADIUS
        } else {
            PLAIN_RADIUS
        }
    } else {
        PLAIN_RADIUS
    }
}

/// The explosion of an egg that stood where `source` is: spawns the actor with the source's place
/// and yaw and fills its block. The proximity egg's explosion (kind 6) starts in the state 3 with
/// the radius 350, the grenade's (kind 4) in the state 2 with the radius of its owner
/// ([`blast_radius`]); other kinds leave the state the spawn gave (`cheggsplode_entrypoint_1`).
///
/// # Panics
/// With "explosion: no actor" when the spawn gives none (the original reads through NULL).
#[doc(alias = "cheggsplode_entrypoint_1")]
pub fn spawn_at_actor<W: ExplosionBounds>(
    world: &mut W,
    source: ActorIndex,
    owner: PlayerSlot,
    kind: EggKind,
) {
    let actor = world
        .spawn_at_actor_of(ACTOR_ID, source)
        .expect("explosion: no actor");
    let state = world.explosion_mut(actor);
    state.spare = false;
    state.kind = kind;
    state.owner = owner;
    if kind == KIND_PROXIMITY {
        world
            .actors_mut()
            .get_mut(actor)
            .territory
            .set_kind_state(STATE_RADIUS);
        world.explosion_mut(actor).max_radius = PROXIMITY_RADIUS;
    } else if kind == KIND_GRENADE {
        world
            .actors_mut()
            .get_mut(actor)
            .territory
            .set_kind_state(STATE_HELD);
        let radius = blast_radius(world, owner);
        world.explosion_mut(actor).max_radius = radius;
    }
}

/// The explosion of the clockwork egg at a point with a yaw: the block gets the owner and the
/// kind, and the players are spared when the flag is 0; kind 5 puts the actor into the state 4
/// with the radius of its owner (`cheggsplode_entrypoint_2`).
///
/// # Panics
/// With "explosion: no actor" when the spawn gives none (the original reads through NULL).
#[doc(alias = "cheggsplode_entrypoint_2")]
pub fn spawn_at<W: ExplosionBounds>(
    world: &mut W,
    at: &Vec3,
    yaw: i32,
    owner: PlayerSlot,
    kind: EggKind,
    flag: i32,
) {
    let actor = world
        .spawn_at_point_of(ACTOR_ID, at, yaw)
        .expect("explosion: no actor");
    let state = world.explosion_mut(actor);
    state.owner = owner;
    state.kind = kind;
    state.spare = flag == 0;
    if kind == KIND_CLOCKWORK {
        world
            .actors_mut()
            .get_mut(actor)
            .territory
            .set_kind_state(STATE_CLOCKWORK);
        let radius = blast_radius(world, owner);
        world.explosion_mut(actor).max_radius = radius;
    }
}

/// Spares the players when a player cannot be hurt: outside multiplayer, a player that holds a
/// slot and is busy sets the explosion's spare flag (`func_80800778_cheggsplode`).
#[doc(alias = "func_80800778_cheggsplode")]
pub fn spare_players_if<W: ExplosionBounds>(world: &mut W, actor: ActorIndex, player: PlayerSlot) {
    if !world.in_multiplayer() && world.slot_in_use(player) && world.is_busy(player) {
        world.explosion_mut(actor).spare = true;
    }
}

/// The seconds' rate of the blast's progress: one over 0.45.
const PROGRESS_RATE: f32 = 2.2222223;
/// The time the smoke and the fire start at.
const PUFF_TIME: f32 = 0.12;
/// The radius the blast starts from.
const MIN_RADIUS: f32 = 50.0;

/// The blast's frame: the time grows, the smoke and the fire start once when it crosses 0.12
/// seconds, the radius follows the progress, the players in it are shot (and spared again when
/// one of them is busy), the markers in it are struck as the kind and the light grows with the
/// radius (`func_8080000C_cheggsplode`). `marker_kind` is the kind the markers are struck as.
#[doc(alias = "func_8080000C_cheggsplode")]
#[doc(alias = "func_808007D4_cheggsplode")]
pub fn blast<W: ExplosionBounds>(world: &mut W, actor: ActorIndex, marker_kind: u16) {
    let previous = world.explosion(actor).time;
    let delta = world.frame_time().delta();
    world.explosion_mut(actor).time += delta;
    let time = world.explosion(actor).time;
    let mut progress = time * PROGRESS_RATE;
    let position = world.actors().get(actor).position;
    if PUFF_TIME < time && previous < PUFF_TIME {
        for script in [ExplosionScript::Smoke, ExplosionScript::Fire] {
            let script = world.explosion_script(script);
            world.run_script_at(&position, script);
        }
        if !world.in_multiplayer() {
            let script = world.explosion_script(ExplosionScript::Embers);
            world.run_script_at(&position, script);
        }
    }
    if 1.0 < progress {
        progress = 1.0;
        world
            .actors_mut()
            .get_mut(actor)
            .territory
            .set_kind_state(STATE_END);
    }
    let radius = (world.explosion(actor).max_radius - MIN_RADIUS) * progress + MIN_RADIUS;
    hit_players(world, actor, &position, radius);
    hit_markers(world, actor, &position, radius, marker_kind);
    if let Some(light) = world.explosion(actor).light {
        world.size_light(light, 1.5 * radius, 3.5 * radius);
    }
}

/// The blast's first half: the players within the radius that the actors may notice are shot with
/// the kind of the egg, and a busy one spares the rest of the players
/// (`func_808007D4_cheggsplode` is the notice test).
fn hit_players<W: ExplosionBounds>(world: &mut W, actor: ActorIndex, position: &Vec3, radius: f32) {
    let state = *world.explosion(actor);
    if !state.spare
        && world.slot_in_use(state.owner)
        && collect_players_within(world, position, radius) != 0
    {
        let hit_kind = i32::from(egg_hit_kind(world, state.kind));
        world.framework_mut().player_sense.in_range.rewind();
        while let Some(player) = world.framework_mut().player_sense.in_range.next_player() {
            if world.is_noticeable(player) {
                world.shoot(player, state.owner.0, hit_kind, 5, position);
                spare_players_if(world, actor, player);
            }
        }
    }
}

/// The blast's second half: unless the players are spared (read again, the first half may have
/// set it), every marker within the radius is struck as the marker kind by the explosion's own
/// marker, with the collision asked in the explosion's name.
fn hit_markers<W: ExplosionBounds>(
    world: &mut W,
    actor: ActorIndex,
    position: &Vec3,
    radius: f32,
    marker_kind: u16,
) {
    if !world.explosion(actor).spare {
        let marker = world
            .actors()
            .get(actor)
            .marker
            .expect("eggs: the actor has no marker");
        world.set_querier(7, Asker::Actor(actor));
        world.strike_area(position, radius, marker, marker_kind);
        world.clear_querier();
    }
}

/// The explosion's update: the states 2 and 3 run the blast of the grenade and proximity eggs, 4
/// the clockwork egg's; 5 lets the light go to the fader and removes the actor
/// (`func_8080035C_cheggsplode`).
#[doc(alias = "func_8080035C_cheggsplode")]
pub fn explosion_update<W: ExplosionBounds>(world: &mut W, actor: ActorIndex) {
    match world.actors().get(actor).territory.kind_state() {
        STATE_HELD | STATE_RADIUS => blast(world, actor, STRIKE_KIND),
        STATE_CLOCKWORK => blast(world, actor, CLOCKWORK_STRIKE_KIND),
        STATE_END => {
            if let Some(light) = world.explosion(actor).light {
                let kept = world.fade_light_kept(light, 1.0, 2);
                world.explosion_mut(actor).light = Some(kept);
            }
            world.framework_mut().mark_for_deletion(actor);
        }
        _ => {}
    }
}

/// The explosion's messages: 0x9F spares the players outside multiplayer, 0x95 gives it a light
/// where the map has lights; both answer 1, the rest 0 (`func_808002A8_cheggsplode`).
#[doc(alias = "func_808002A8_cheggsplode")]
pub fn explosion_on_message<W: ExplosionBounds>(
    world: &mut W,
    actor: ActorIndex,
    message: crate::actors::framework::messages::Message,
    _argument: i32,
) -> i32 {
    match message.0 {
        0x9F => {
            if !world.in_multiplayer() {
                world.explosion_mut(actor).spare = true;
            }
            1
        }
        0x95 => {
            if world.lights_in_map() {
                let light = world.new_light();
                world.explosion_mut(actor).light = Some(light);
                let colour = world.blast_light_colour();
                world.colour_light(light, &colour);
                let position = world.actors().get(actor).position;
                world.place_light(light, &position);
            }
            1
        }
        _ => 0,
    }
}

/// The shake of the first update: the axis, the amplitude and the decay.
const SHAKE: (f32, f32) = (20.0, 0.6);
/// The rumble of the first update.
const RUMBLE: (f32, f32, f32) = (0.85, 0.45, 0.6);
/// How far the first update lifts the explosion.
const LIFT: f32 = 60.0;

/// The explosion's first update: the owner (the main player when the slot holds none) gets a
/// shake and a rumble, the explosion rises, the flash starts, the blast's emitter starts unless
/// it is the clockwork egg's explosion, the sound plays, the light is cleared (a light the message
/// 0x95 gave before is lost, as in the original) and a busy owner spares the players
/// (`func_8080041C_cheggsplode`).
#[doc(alias = "func_8080041C_cheggsplode")]
pub fn explosion_first_update<W: ExplosionBounds>(world: &mut W, actor: ActorIndex) {
    let mut owner = world.explosion(actor).owner;
    if !world.slot_in_use(owner) {
        owner = world.main_player();
    }
    world.explosion_mut(actor).time = 0.0;
    let position = world.actors().get(actor).position;
    world.start_shake_at(SHAKE.0, SHAKE.1, &position);
    world.rumble(
        owner,
        RumbleRequest::Fading {
            start: RUMBLE.0,
            end: RUMBLE.1,
            duration: RUMBLE.2,
        },
    );
    world.actors_mut().get_mut(actor).position.y += LIFT;
    let lifted = world.actors().get(actor).position;
    let flash = world.explosion_script(ExplosionScript::Flash);
    world.run_script_at(&lifted, flash);
    if world.explosion(actor).kind != KIND_CLOCKWORK {
        blast_emitter(world, actor);
    }
    world.play_blast_sound(&lifted);
    world.explosion_mut(actor).light = None;
    if world.slot_in_use(owner) {
        spare_players_if(world, actor, owner);
    }
}

/// The asset ids of the blast's emitter: the explosion of the proximity egg's, any other's.
const EMITTER_ASSETS: (u16, u16) = (0x875, 0x9B1);
/// The blast emitter's capacity, its scale and the particles it spawns at once.
const EMITTER: (i32, f32, i32) = (6, 0.25, 6);

/// Starts the blast's emitter: its asset by the state, the record and six particles
/// (`func_808006F0_cheggsplode`).
#[doc(alias = "func_808006F0_cheggsplode")]
pub fn blast_emitter<W: ExplosionBounds>(world: &mut W, actor: ActorIndex) {
    let emitter = world.add_emitter(EMITTER.0);
    let asset = if world.actors().get(actor).territory.kind_state() == STATE_RADIUS {
        EMITTER_ASSETS.0
    } else {
        EMITTER_ASSETS.1
    };
    world.set_emitter_asset_type(emitter, asset);
    let position = world.actors().get(actor).position;
    let script = world.explosion_script(ExplosionScript::Blast);
    world.run_emitter_script(emitter, &position, EMITTER.1, script);
    world.spawn_particles(emitter, EMITTER.2);
}
