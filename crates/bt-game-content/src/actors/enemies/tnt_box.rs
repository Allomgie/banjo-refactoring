//! The TNT boxes (`overlays/ch/tnt/box.c`, overlay `chtntbox`, 12 functions): a box opens when a
//! player is near and throws a lit [`stick`] at the player. Shot, it explodes. Bottles' revenge can
//! possess it.
//!
//! | Original | Rust |
//! |---|---|
//! | `chtntbox_entrypoint_0` | [`info`] |
//! | `func_80800018_chtntbox` | [`first_update`] |
//! | `func_80800044_chtntbox` | [`update`] |
//! | `func_8080015C_chtntbox` | [`explode`] |
//! | `func_808002FC_chtntbox` | [`on_message`] |
//! | `func_80800358_chtntbox` | [`draw`] |
//! | `func_808003F0_chtntbox` | [`blast_ring`] |
//! | `func_808004F8_chtntbox` | [`throw_stick`] |
//! | `func_80800824_chtntbox` | [`flash`] |
//!
//! - **\[D\] The services are one narrow trait.** [`TntBoxServices`] has the callees whose port items
//!   are bound by more than the framework, for the box and its stick; the point light's are
//!   `LightServices`. Everything else is called directly.
//! - **\[D\] The two explosions share `blast` and `boom`**, which the original writes out in the
//!   box's and in the stick's.
//! - **\[G\] A stick that cannot be made panics** (the original writes through NULL). It is never
//!   reached: the stick's descriptor has the standard constructor, which never fails.

pub mod stick;

use crate::interactables::kind_data;
use crate::kind::{ActorInfo, KindDataRef, KindEntry, local_mut};
use crate::state::ContentWorld;
use bt_core::math::color::IntRgb;
use bt_core::math::float::truncate_to_i32;
use bt_core::math::scalar::max_f32;
use bt_core::math::vec3::{Vec3, add_assign, distance_xz, set_direction, set_xz_direction};
use bt_core::time::FrameTime;
use bt_game_core::actors::framework::animation::playback::AnimationIndex;
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::draw::DrawHook;
use bt_game_core::actors::framework::kind::{ActorHook, ActorId, MessageHook};
use bt_game_core::actors::framework::kit::fade::set_tint;
use bt_game_core::actors::framework::messages::Message;
use bt_game_core::actors::framework::respawn::RespawnState;
use bt_game_core::actors::framework::rotation::yaw_towards;
use bt_game_core::actors::framework::spawn::spawn_at_actor;
use bt_game_core::actors::framework::world::{
    ActorWorld, AssetRef, ParticleScriptRef, SoundScriptRef,
};
use bt_game_core::actors::player::PlayerSlot;
use bt_game_core::actors::player::state_machine::HitSource;
use bt_game_core::subsystems::camera::shakes::{ShakeAxis, ShakeRef};
use bt_game_core::subsystems::effects::lights::LightServices;
use bt_game_core::subsystems::physics::steps::{Motion, MoveResult, MoveSteps};
use bt_render::gfx::display_list::DisplayList;
use bt_render::lighting::light_list::LightId;
use bt_render::particles::manager::EmitterId;
use stick::{GRAVITY, STICK};

#[cfg(test)]
mod tests;

/// The overlay `chtntbox`'s place in the overlay table.
pub const OVERLAY: u16 = 481;
/// The descriptor of the box (`D_80800988_chtntbox`).
pub const TNT_BOX_DATA: KindDataRef = kind_data(OVERLAY, 0x8080_0988);
/// The box's actor id.
pub const TNT_BOX: ActorId = ActorId(0x119);

/// The box's states, which are also the animations they play.
pub mod state {
    use bt_game_core::actors::framework::animation::playback::AnimationIndex;

    /// Closed.
    pub const WAIT: AnimationIndex = AnimationIndex(1);
    /// Opening to throw a stick.
    pub const OPEN: AnimationIndex = AnimationIndex(2);
}
use state::{OPEN, WAIT};

/// A placement's value in units, and how much farther than it notices a player the box is active.
const PLACEMENT_UNIT: i32 = 10;
const ACTIVITY_MARGIN: u16 = 800;
/// The button a possessed box throws by.
const THROW_BUTTON: i32 = 1;
/// The mark of the opening at which the stick leaves, and the seconds the box rests afterwards.
const THROW_MARK: f32 = 0.3;
const REST: f32 = 0.8;
/// How high above an actor its explosion is.
const BLAST_HEIGHT: f32 = 80.0;
/// How much larger the box's explosion is than the stick's.
const BOX_BLAST: f32 = 1.2;
/// The particles of an explosion's two scripts, and of the box's splinters.
const FLARE_COUNT: i32 = 4;
const SPARK_COUNT: i32 = 0x10;
const SPLINTER_COUNT: i32 = 0xA;
/// The shake and the rumble of an explosion.
const SHAKE: [f32; 2] = [20.0, 0.9];
const RUMBLE: [f32; 2] = [2.0, 0.25];
/// How near the player has to be to the exploding box (for a scale of 1), and the shot it takes
/// then: by nobody, the damage and the kind.
const BLAST_RADIUS: f32 = 300.0;
const NO_SHOOTER: i32 = -1;
const BLAST_DAMAGE: i32 = 2;
const BLAST_KIND: i32 = 5;
/// The ring of dust around the exploding box: its clouds, the degrees between two, the bounds of
/// their distances and their scale.
const RING_CLOUDS: i32 = 8;
const RING_STEP: f32 = 45.0;
const RING_NEAR: f32 = 60.0;
const RING_FAR: f32 = 80.0;
const RING_SCALE: f32 = 0.6;
/// The flash: its radii for a scale of 1, and its fading (the seconds and the flags).
const FLASH_INNER: f32 = 400.0;
const FLASH_OUTER: f32 = 800.0;
const FLASH_SECONDS: f32 = 1.4;
const FLASH_FLAGS: i32 = 5;
/// The lid's model, its scale per scale of the box, and its render mode.
const LID_MODEL: u16 = 0x6AC;
const LID_SCALE: f32 = 0.25;
const LID_RENDER_MODE: u32 = 3;
/// The throw: how high above the box the stick starts, its pitch, and how much lower than the range
/// it is taken to be when the player is too far above.
const THROW_HEIGHT: f32 = 180.0;
const THROW_PITCH: f32 = 45.0;
const RANGE_MARGIN: f32 = 10.0;

/// The ROM content of the box and its stick.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TntBoxData {
    /// `D_808008D0_chtntbox`, `D_808008F4_chtntbox`: an explosion's flare and its sparks.
    pub flare_script: ParticleScriptRef,
    pub spark_script: ParticleScriptRef,
    /// `D_80800A18_chtntbox`: the splinters of the box.
    pub splinter_script: ParticleScriptRef,
    /// `D_80800A3C_chtntbox`: the ring of dust.
    pub ring_script: ParticleScriptRef,
    /// `D_80800A80_chtntbox`: the stick's burning fuse.
    pub fuse_script: ParticleScriptRef,
    /// `D_80800938_chtntbox`: an explosion.
    pub blast_sound: SoundScriptRef,
    /// `D_80800A78_chtntbox`: the throw.
    pub throw_sound: SoundScriptRef,
    /// `D_80800AC8_chtntbox`: the colour of the flash.
    pub flash_colour: IntRgb,
}

/// What the box and its stick reach of the rest of the game besides the point light: one method per
/// callee that leaves the content, with the port item and its bound.
pub trait TntBoxServices: ActorWorld {
    /// `func_800F54E4`: the main player (`PartyWorld::main_player`; bound `PartyWorld`).
    fn main_player(&mut self) -> PlayerSlot;
    /// `func_8010CEF8`: whether the main player touches the sphere of a radius around the actor
    /// (`player_sense::player_touches_actor`; bound `ActorWorld + PlayerWorld + PartyWorld`).
    fn player_touches_actor(&mut self, actor: ActorIndex, radius: i32) -> bool;
    /// `func_800F7A7C`: shoots a player (`state_machine::requests::shoot`; bound `SendBounds`).
    fn shoot(
        &mut self,
        player: PlayerSlot,
        shooter: i32,
        damage: i32,
        kind: i32,
        from: &Vec3,
    ) -> bool;
    /// `func_80090494`: a hit of a kind on the main player, from a point
    /// (`player::api::main_player::main_player_hit`; bound `PartyWorld + StateMachineWorld`).
    fn main_player_hit(&mut self, kind: i32, from: HitSource<'_>) -> bool;
    /// The frame's time, which the timer and the flight read (`EngineWorld::frame_time`; bound
    /// `EngineWorld`).
    fn frame_time(&self) -> &FrameTime;
    /// `func_8001211C`: the frames counted so far (`FrameCounter::frames`; bound `EngineWorld`).
    fn frame_count(&mut self) -> i32;
    /// `func_800DC178`: a random float between two bounds (`Rng::next_float_in`; bound
    /// `EngineWorld`).
    fn next_float_in(&mut self, low: f32, high: f32) -> f32;
    /// `func_80101DDC`: whether the actor's animation has stopped
    /// (`animation::playback::is_stopped`; bound `AnimationWorld`).
    fn is_stopped(&mut self, actor: ActorIndex) -> bool;
    /// `func_80101E14`: whether the actor's animation has passed a time in this frame
    /// (`animation::playback::has_passed`; bound `AnimationWorld`).
    fn has_passed(&mut self, actor: ActorIndex, time: f32) -> bool;
    /// `func_80102424`: plays an animation of the kind's table and makes it the actor's state
    /// (`animation::playback::play_animation`; bound `AnimationWorld + EngineWorld`).
    fn play_animation(&mut self, actor: ActorIndex, index: AnimationIndex);
    /// `_subaddiejoy_entrypoint_6`: the frames a button of the actor's controller has been held
    /// (`kit::joy::button_frames`; bound `JoyWorld`).
    fn button_frames(&mut self, actor: ActorIndex, button: i32) -> i32;
    /// `func_80108B04`: queues the message `AFTER_LOOP` for an actor (`spawn::defer_message`;
    /// bound `DeferredWorld`).
    fn defer_message(&mut self, actor: ActorIndex, argument: u32);
    /// `func_80107070`: sets the actor's respawn state (`respawn::set_respawn_state`; bound
    /// `PhysicsWorld + AnimationWorld + EngineWorld + ManagerWorld + SoundWorld + SpatialWorld +
    /// TriggerWorld`).
    fn set_respawn_state(&mut self, actor: ActorIndex, state: RespawnState) -> bool;
    /// `func_80103EAC`: the radius of the actor's model at its scale
    /// (`metrics::scaled_model_radius`; bound `ActorWorld + ModelWorld`).
    fn scaled_model_radius(&mut self, actor: ActorIndex) -> f32;
    /// `func_8010B990`: moves the actor by a move word (`physics::steps::move_actor`; bound
    /// `StepsEnv`).
    fn move_actor(
        &mut self,
        actor: ActorIndex,
        motion: &mut Motion,
        steps: MoveSteps,
    ) -> MoveResult;
    /// `func_800BFA1C`: whether a point is in the map's box, with a margin
    /// (`spatial::map_query::in_map_bounds`; bound `SceneWorld`).
    fn in_map_bounds(&mut self, position: &Vec3) -> bool;
    /// `_subaddieaudioquick_entrypoint_2`: plays a sound of the actor once at a position
    /// (`kit::audio::play_one_shot`; bound `ActorWorld + SoundWorld`).
    fn play_one_shot(&mut self, actor: ActorIndex, position: &Vec3, sound: SoundScriptRef);
    /// `func_800E1610`: starts a camera shake whose source is at a point
    /// (`camera::shakes::start_shake_at`; bound `CameraState + EngineWorld`).
    fn start_shake_at(
        &mut self,
        axis: ShakeAxis,
        amplitude: f32,
        decay: f32,
        position: &Vec3,
    ) -> ShakeRef;
    /// `func_80018820`: starts a constant rumble of a controller (`Rumble::request_constant`; bound
    /// `EngineWorld`).
    fn start_rumble(&mut self, channel: usize, intensity: f32, duration: f32);
    /// `_chlightfader_entrypoint_1`: fades a light out over a time
    /// (`EffectsWorld::fade_out_light`; bound `EffectsWorld`).
    fn fade_out_light(&mut self, light: LightId, duration: f32, flags: i32) -> i32;
    /// `func_800B53A4`: a new emitter with room for some particles (`EmitterManager::add`; bound
    /// `ParticleWorld`).
    fn add_emitter(&mut self, capacity: i32) -> EmitterId;
    /// `func_800BABB8`: runs a particle script on an emitter, a new one for the default
    /// (`ParticleWorld::run_particle_script`; bound `ParticleWorld`).
    fn run_particle_script(
        &mut self,
        emitter: EmitterId,
        position: Option<&Vec3>,
        point: Option<&Vec3>,
        scale: f32,
        script: ParticleScriptRef,
    ) -> EmitterId;
    /// `func_800BA3FC`: sets the asset an emitter's particles show (`Emitter::set_asset`; bound
    /// `ParticleWorld`).
    fn set_emitter_asset(&mut self, emitter: EmitterId, asset: u16);
    /// `func_800BA22C`: spawns particles of an emitter (`Emitter::spawn`; bound `ParticleWorld`).
    fn spawn_particles(&mut self, emitter: EmitterId, count: i32);
    /// `func_800BBCB8`: makes an emitter from a script at a position and spawns `count` particles
    /// (`ParticleWorld::create_from_script`; bound `ParticleWorld`).
    fn create_from_script(
        &mut self,
        position: &Vec3,
        point: Option<&Vec3>,
        scale: f32,
        count: i32,
        script: ParticleScriptRef,
    ) -> EmitterId;
    /// `func_80101870`: draws the actor the standard way (`model_draw::set_standard_draw`; bound
    /// `DrawWorld + ManagerWorld`).
    fn set_standard_draw(&mut self, actor: ActorIndex, list: &mut DisplayList);
    /// `func_80101970`: sets the draw distance of an actor for the next draw
    /// (`model_draw::set_draw_distance_of`; bound `DrawWorld + ManagerWorld`).
    fn set_draw_distance_of(&mut self, actor: ActorIndex);
    /// `func_800DF830`: the render mode of the next draw (`ModelRenderWorld::set_render_mode`;
    /// bound `ModelRenderWorld`).
    fn set_render_mode(&mut self, mode: u32);
    /// `func_800DF410`: the alpha of the next draw's environment colour
    /// (`ModelRenderWorld::set_env_alpha`; bound `ModelRenderWorld`).
    fn set_env_alpha(&mut self, alpha: i32);
    /// `func_800D674C`: the asset of an id, loaded on a miss (`ModelWorld::cached_asset`; bound
    /// `ModelWorld`).
    fn cached_asset(&mut self, id: u16) -> Option<AssetRef>;
    /// `func_800DE448`: draws a model; whether it was drawn (`ModelRenderWorld::draw_model`; bound
    /// `ModelRenderWorld`).
    fn draw_model(
        &mut self,
        list: &mut DisplayList,
        position: Option<&Vec3>,
        rotation: Option<&Vec3>,
        scale: f32,
        offset: Option<[f32; 2]>,
        model: Option<AssetRef>,
    ) -> bool;
}

/// What the box's and the stick's functions need of the world.
pub trait TntBoxWorld: TntBoxServices + LightServices + ContentWorld {}

impl<W: TntBoxServices + LightServices + ContentWorld> TntBoxWorld for W {}

/// The kinds of the module: the box and its stick.
pub fn tnt_box_kinds<W: TntBoxWorld>() -> Vec<(ActorId, KindEntry<W>)> {
    vec![(TNT_BOX, entry()), (STICK, stick::entry())]
}

/// The box's entry for the registry.
pub fn entry<W: TntBoxWorld>() -> KindEntry<W> {
    KindEntry {
        data: TNT_BOX_DATA,
        info: info::<W>,
    }
}

/// The box's descriptor: the hooks of this module.
#[doc(alias = "chtntbox_entrypoint_0")]
pub fn info<W: TntBoxWorld>() -> ActorInfo<W> {
    ActorInfo {
        update: Some(update::<W> as ActorHook<W>),
        draw: Some(draw::<W> as DrawHook<W>),
        first_update: Some(first_update::<W> as ActorHook<W>),
        on_message: Some(on_message::<W> as MessageHook<W>),
        ..ActorInfo::default()
    }
}

/// How far the box notices a player, as its placement says.
fn notice_radius<W: ActorWorld>(world: &W, actor: ActorIndex) -> i32 {
    world.actors().get(actor).behaviour.placement_value() as i32 * PLACEMENT_UNIT
}

/// The first update: the box is active somewhat farther than it notices a player.
#[doc(alias = "func_80800018_chtntbox")]
pub fn first_update<W: TntBoxWorld>(world: &mut W, actor: ActorIndex) {
    let radius = notice_radius(world, actor) as u16 + ACTIVITY_MARGIN;
    let this = world.actors_mut().get_mut(actor);
    this.activity.set_radius(radius);
    this.components.set_has_draw_offset(true);
}

/// A frame: a rested box opens for a player near it, or by the button of the player who drives it;
/// the stick leaves after the frame's loop over the actors.
#[doc(alias = "func_80800044_chtntbox")]
pub fn update<W: TntBoxWorld>(world: &mut W, actor: ActorIndex) {
    match AnimationIndex(world.actors().get(actor).territory.kind_state()) {
        WAIT => {
            let delta = world.frame_time().delta();
            let this = world.actors_mut().get_mut(actor);
            if this.timer > 0.0 {
                this.timer -= delta;
                return;
            }
            let position = this.position;
            let opens = if this.lifecycle.player_driven() {
                world.button_frames(actor, THROW_BUTTON) == 1
            } else {
                let radius = notice_radius(world, actor);
                let sense = &world.framework().player_sense;
                sense.noticeable_player_within(&position, radius)
            };
            if opens {
                world.play_animation(actor, OPEN);
            }
        }
        OPEN => {
            if world.has_passed(actor, THROW_MARK) {
                world.defer_message(actor, 0);
            }
            if world.is_stopped(actor) {
                world.play_animation(actor, WAIT);
                world.actors_mut().get_mut(actor).timer = REST;
            }
        }
        _ => {}
    }
}

/// The point above an actor where it explodes.
fn blast_point(position: &Vec3) -> Vec3 {
    let mut point = *position;
    point.y += BLAST_HEIGHT;
    point
}

/// The box explodes, shoots a player close by and goes, or waits to come back.
///
/// # Panics
///
/// If the blast's radius does not fit an `i32` (the console stops there).
#[doc(alias = "func_8080015C_chtntbox")]
pub fn explode<W: TntBoxWorld>(world: &mut W, actor: ActorIndex) {
    let this = world.actors().get(actor);
    let (position, scale) = (this.position, this.scale);
    let point = blast_point(&position);
    blast(world, &point, scale * BOX_BLAST);
    let script = world.content().enemies.tnt_box.splinter_script;
    world.create_from_script(&point, Some(&point), scale, SPLINTER_COUNT, script);
    blast_ring(world, &point);
    boom(world, actor, &point, BOX_BLAST, &point);
    if world.player_touches_actor(actor, truncate_to_i32(scale * BLAST_RADIUS)) {
        let player = world.main_player();
        world.shoot(player, NO_SHOOTER, BLAST_DAMAGE, BLAST_KIND, &position);
    }
    if !world.set_respawn_state(actor, RespawnState::WAITING) {
        world.framework_mut().mark_for_deletion(actor);
    }
}

/// The flare and the sparks of an explosion.
fn blast<W: TntBoxWorld>(world: &mut W, point: &Vec3, scale: f32) {
    let data = &world.content().enemies.tnt_box;
    let (flare, sparks) = (data.flare_script, data.spark_script);
    world.create_from_script(point, None, scale, FLARE_COUNT, flare);
    world.create_from_script(point, Some(point), scale, SPARK_COUNT, sparks);
}

/// The flash and the sound of an actor's explosion at `point`, the camera's shake from `source` and
/// the rumble.
fn boom<W: TntBoxWorld>(
    world: &mut W,
    actor: ActorIndex,
    point: &Vec3,
    flash_scale: f32,
    source: &Vec3,
) {
    flash(world, point, flash_scale);
    let sound = world.content().enemies.tnt_box.blast_sound;
    world.play_one_shot(actor, point, sound);
    let [amplitude, decay] = SHAKE;
    world.start_shake_at(ShakeAxis::UP, amplitude, decay, source);
    let [intensity, duration] = RUMBLE;
    world.start_rumble(0, intensity, duration);
}

/// The message hook; 1 for a message the box handles.
///
/// # Panics
///
/// As [`explode`] and [`throw_stick`].
#[doc(alias = "func_808002FC_chtntbox")]
pub fn on_message<W: TntBoxWorld>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    _: i32,
) -> i32 {
    match message {
        Message::SHOT => explode(world, actor),
        Message::AFTER_LOOP => throw_stick(world, actor),
        _ => return 0,
    }
    1
}

/// Draws the box and, if it was drawn, its lid.
#[doc(alias = "func_80800358_chtntbox")]
pub fn draw<W: TntBoxWorld>(world: &mut W, actor: ActorIndex, list: &mut DisplayList) {
    world.set_standard_draw(actor, list);
    if !world.actors().get(actor).activity.drawn_this_frame() {
        return;
    }
    world.set_draw_distance_of(actor);
    world.set_render_mode(LID_RENDER_MODE);
    let this = world.actors().get(actor);
    let (alpha, position, scale) = (this.alpha(), this.position, this.scale);
    let rotation = this.drawn_rotation();
    world.set_env_alpha(i32::from(alpha));
    let lid = world.cached_asset(LID_MODEL);
    let scale = scale * LID_SCALE;
    world.draw_model(list, Some(&position), Some(&rotation), scale, None, lid);
}

/// The ring of dust that flies apart from a point.
#[doc(alias = "func_808003F0_chtntbox")]
pub fn blast_ring<W: TntBoxWorld>(world: &mut W, centre: &Vec3) {
    let script = world.content().enemies.tnt_box.ring_script;
    let emitter = world.add_emitter(RING_CLOUDS);
    for cloud in 0..RING_CLOUDS {
        let distance = world.next_float_in(RING_NEAR, RING_FAR);
        let mut place = Vec3::ZERO;
        set_xz_direction(&mut place, cloud as f32 * RING_STEP, distance);
        add_assign(&mut place, centre);
        world.run_particle_script(emitter, Some(&place), Some(centre), RING_SCALE, script);
    }
}

/// Throws a stick in an arc that ends where the player is, but no nearer to the box than its model
/// reaches. For a player too far above, the arc is that of a stick just below the range.
///
/// # Panics
///
/// If the stick cannot be made.
#[doc(alias = "func_808004F8_chtntbox")]
pub fn throw_stick<W: TntBoxWorld>(world: &mut W, actor: ActorIndex) {
    let stick = spawn_at_actor(world, STICK, actor).expect("TNT box: stick spawn failed");
    let target = world.framework().player_sense.position();
    let this = world.actors_mut().get_mut(stick);
    this.position.y += THROW_HEIGHT;
    let from = this.position;
    let yaw = yaw_towards(this, &target);
    this.rotation.y = yaw;
    let range = max_f32(
        world.scaled_model_radius(actor),
        distance_xz(&from, &target),
    );
    let mut drop = from.y - target.y;
    if drop <= -range {
        drop = range - RANGE_MARGIN;
    }
    let speed = ((range * range * GRAVITY) / (range + drop)).sqrt();
    let motion = local_mut::<W, Motion>(world, stick);
    motion.anchor = target;
    set_direction(&mut motion.velocity, THROW_PITCH, yaw, speed);
    let tint = world.actors().get(actor).tint_as();
    set_tint(world, stick, &tint);
    let sound = world.content().enemies.tnt_box.throw_sound;
    world.play_one_shot(actor, &from, sound);
}

/// The light of an explosion, which fades by itself.
#[doc(alias = "func_80800824_chtntbox")]
pub fn flash<W: TntBoxWorld>(world: &mut W, point: &Vec3, scale: f32) {
    let colour = world.content().enemies.tnt_box.flash_colour;
    let light = world.allocate_light();
    world.set_light_position(light, point);
    world.set_light_colour(light, &colour);
    world.set_light_radii_pair(light, scale * FLASH_INNER, scale * FLASH_OUTER);
    world.fade_out_light(light, FLASH_SECONDS, FLASH_FLAGS);
}
