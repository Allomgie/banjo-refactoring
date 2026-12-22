//! The beehives of the hives' levels: the static hive (`overlays/ch/beehive.c`, overlay
//! `chbeehive`, 6 functions) and, in [`walking`], the hive that walks after the player
//! (`overlays/ch/bad/beehive.c`, overlay `chbadbeehive`, 9 functions).
//!
//! Both hives buzz with a loop sound that follows their animation, break when they are shot and
//! drop their honeycomb through the exploder at the shooter's prop point, at the hive's height
//! ([`drop_point`]).
//!
//! | Original | Rust |
//! |---|---|
//! | `chbeehive_entrypoint_0` | [`info`] |
//! | `func_80800000_chbeehive` | [`first_update`] |
//! | `func_80800078_chbeehive` | [`update`] |
//! | `func_808000CC_chbeehive` | [`hit`] |
//! | `func_80800180_chbeehive` | [`buzz`] |
//! | `func_80800268_chbeehive` | [`on_message`] |
//!
//! - **\[D\] The services are one narrow trait for both hives.** [`BeehiveServices`] adds, to the
//!   breakables' [`BreakServices`], one method per callee of the hives whose port item is bound by
//!   more than the framework. The callees inside `ActorWorld` (`send_to_marker`, the prop's
//!   position, the player sense, the vector copies, the curve, `Actor::start_fade_out_and_delete`)
//!   are called directly and the specifications let their originals run.
//! - **\[D\] The sound source's calls stay one call each in the original's order.** The two hives
//!   differ in it: the static hive sets the position before the range and the listener after the
//!   policy; the walking hive has no listener call.

pub mod walking;

use super::breakables::BreakServices;
use crate::interactables::kind_data;
use bt_audio::sfx::SourceId;
use bt_core::math::vec3::{ShortVec3, Vec3, copy, short_to_float};
use bt_game_core::actors::framework::animation::playback::AnimationIndex;
use bt_game_core::actors::framework::animation::playback::SpeedDuration;
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::deferred::word_marker;
use bt_game_core::actors::framework::kind::{ActorHook, ActorId, ActorInfo, MessageHook};
use bt_game_core::actors::framework::kit::joy::StickYawOptions;
use bt_game_core::actors::framework::kit::route::{
    Headings, SteerBlock, SteerOptions, SteerResult,
};
use bt_game_core::actors::framework::kit::section::SectionOptions;
use bt_game_core::actors::framework::markers::{MarkerId, prop_position};
use bt_game_core::actors::framework::messages::{Message, send_to_marker};
use bt_game_core::actors::framework::respawn::RespawnState;
use bt_game_core::actors::framework::world::{ParticleScriptRef, SoundScriptRef};
use bt_game_core::actors::framework::{KindEntry, KindState, local, local_mut};
use bt_game_core::subsystems::effects::exploder::kind::{DustKind, ExploderOptions};
use bt_game_core::subsystems::physics::steps::{Motion, MoveResult, MoveSteps};
use bt_game_core::world::manager::LevelId;

/// The static hive's actor id.
pub const BEEHIVE: ActorId = ActorId(0x211);

/// The message the broken hive sends its partner.
const HIVE_BROKEN: Message = Message::HIVE_BROKEN;

/// The sound both hives' buzz plays.
pub const BUZZ: i32 = 0x447;
/// The volume of the buzz.
pub const BUZZ_VOLUME: u32 = 12000;
/// The distances of full volume and of silence of the buzz.
pub const BUZZ_RANGE: (f32, f32) = (300.0, 1500.0);
/// The buzz's release policy.
pub const BUZZ_POLICY: i32 = 3;
/// What the animation's timer is raised by to give the buzz its pitch.
pub const BUZZ_PITCH_OFFSET: f32 = 0.5;

/// The options of the static hive's explosion.
const HIVE_EXPLOSION: ExploderOptions = ExploderOptions(0x2C);
/// The section options the static hive follows its section with.
const FOLLOW_OPTIONS: SectionOptions = SectionOptions(0xB);
/// The part of the model that is shown while the hive is drawn.
const DRAWN_PART: i32 = 3;
const STATIC_PART: i32 = 1;

/// The static hive's local state: the section it belongs to (-1 for none) and where it was set up.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Beehive {
    /// Word 0: the section; -1 for none.
    pub section: i32,
    /// Words 4 to 6: the position the hive was placed at.
    pub home: Vec3,
}

impl Default for Beehive {
    fn default() -> Self {
        Beehive {
            section: -1,
            home: Vec3::default(),
        }
    }
}

impl KindState for Beehive {}

/// The static hive's ROM content.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BeehiveData {
    /// `D_808002F0_chbeehive`, `D_80800300_chbeehive`: the two sounds of the break.
    pub break_sounds: [SoundScriptRef; 2],
    /// `D_80800320_chbeehive`: the burst's particles.
    pub burst: ParticleScriptRef,
    /// `D_80800364_chbeehive`: the times of the animation at which the buzz restarts (the list
    /// without its end).
    pub buzz_windows: Vec<f32>,
}

/// What the hives reach of the rest of the game besides the breakables' services: one method per
/// callee that leaves the content, with the original's name and the port item in its
/// documentation.
pub trait BeehiveServices: BreakServices {
    /// The section the actor stands in, -1 for none (`subaddiesect_entrypoint_1`;
    /// `kit::section::section_of`, `ActorWorld + SpatialWorld`).
    fn section_of(&mut self, actor: ActorIndex) -> i32;

    /// Sets the actor up for a section: its prop flag and collision follow the section's loading
    /// (`subaddiesect_entrypoint_2`; `kit::section::probe_section_floor`,
    /// `ActorWorld + SpatialWorld`).
    fn probe_section_floor(&mut self, actor: ActorIndex, section: i32, snap_to_floor: bool)
    -> bool;

    /// Keeps the actor in step with the loading of its section; whether it is loaded
    /// (`subaddiesect_entrypoint_0`; `kit::section::follow_section`,
    /// `ResourceWorld + SpatialWorld`).
    fn follow_section(&mut self, actor: ActorIndex, section: i32, options: SectionOptions) -> bool;

    /// The place of the first of the times the actor's animation has passed (`func_80101E4C`;
    /// `playback::first_passed`, `AnimationWorld`).
    fn first_passed(&mut self, actor: ActorIndex, times: &[f32]) -> Option<usize>;

    /// Whether the actor's animation has passed a time (`func_80101E14`; `playback::has_passed`,
    /// `AnimationWorld`).
    fn has_passed(&mut self, actor: ActorIndex, time: f32) -> bool;

    /// The actor's animation timer (`func_80101F24`; `playback::timer`, `AnimationWorld`).
    fn animation_timer(&mut self, actor: ActorIndex) -> f32;

    /// The id of the animation the actor plays (`func_801022E4`; `playback::animation_id`,
    /// `AnimationWorld`).
    fn animation_id(&mut self, actor: ActorIndex) -> i32;

    /// Starts the animation of a state and makes it the actor's state (`func_80102424`;
    /// `playback::play_animation`, `AnimationWorld + EngineWorld`).
    fn play_animation(&mut self, actor: ActorIndex, index: AnimationIndex);

    /// Sets the duration of the actor's animation from a speed (`func_801026CC`;
    /// `playback::set_duration_by_speed`, `AnimationWorld + CheatWorld`).
    fn set_duration_by_speed(&mut self, actor: ActorIndex, duration: SpeedDuration, speed: f32);

    /// Allocates a sound source (`func_800C2E04`; `SoundWorld::allocate_source`).
    fn allocate_source(&mut self) -> SourceId;

    /// Sets a source's sound (`func_800C301C`; `SoundWorld::set_source_sound`).
    fn set_source_sound(&mut self, source: SourceId, sound: i32);

    /// Sets a source's volume (`func_800C3058`; `SoundWorld::set_source_volume`).
    fn set_source_volume(&mut self, source: SourceId, volume: u32);

    /// Sets a source's position (`func_800C35E8`; `SoundWorld::set_source_position`).
    fn set_source_position(&mut self, source: SourceId, position: &Vec3);

    /// Sets the distances of full volume and of silence of a source (`func_800C3584`;
    /// `SoundWorld::set_source_audible_range`).
    fn set_source_audible_range(&mut self, source: SourceId, near: f32, far: f32);

    /// Stops a source's voice (`func_800C3CE8`; `SoundWorld::stop_source`).
    fn stop_source(&mut self, source: SourceId);

    /// Fetches the actor's data block `slot`; the typed block is then read with
    /// [`block`](bt_game_core::actors::framework::block) (`func_80100094`; as the cannon's
    /// `fetch_data_block`: the block is memory the original hands out).
    fn fetch_data_block(&mut self, actor: ActorIndex, slot: usize);

    /// Sets a source's pitch (`func_800C31DC`; `SoundWorld::set_source_pitch`).
    fn set_source_pitch(&mut self, source: SourceId, pitch: f32);

    /// Sets a source's release policy (`func_800C330C`; `SoundWorld::set_source_release_policy`).
    fn set_source_release_policy(&mut self, source: SourceId, policy: i32);

    /// Chooses how the listener hears a source (`subaddieaudioquick_entrypoint_0`;
    /// `kit::audio::set_source_mode`, `SoundWorld`).
    fn set_source_mode(&mut self, source: Option<SourceId>, positional: bool);

    /// Plays a source (`func_800C3BDC`; `SoundWorld::play_source`).
    fn play_source(&mut self, source: Option<SourceId>);

    /// The pre-draw step of the standard draw (`func_801015D0`; `model_draw::standard_pre_draw`,
    /// `DrawWorld`).
    fn standard_pre_draw(&mut self, actor: ActorIndex);

    /// The level the game is in (`D_8012762C`; `ManagerWorld::current_level`).
    fn current_level(&mut self) -> LevelId;

    /// Counts a timer down by the frame's time; true when it runs out (`func_800D9078`;
    /// `FrameTime::step_timer`, behind `EngineWorld::frame_time`).
    fn step_timer(&mut self, timer: &mut f32) -> bool;

    /// The time of the last frame in seconds (`func_800D8FF8`; `FrameTime::delta`).
    fn frame_delta(&mut self) -> f32;

    /// True with a probability, from the primary random stream (`func_800DC298`; `Rng::chance`,
    /// behind `EngineWorld::rng_mut`).
    fn chance(&mut self, probability: f32) -> bool;

    /// Whether this frame is one of the four the actor's marker number picks
    /// (`subaddierouteDll_entrypoint_4`; `kit::route::is_turn_frame`, `ActorWorld + EngineWorld`).
    fn is_turn_frame(&mut self, actor: ActorIndex) -> bool;

    /// Counts the actor as a user of its territory's route graph
    /// (`subaddierouteDll_entrypoint_1`; `kit::route::acquire_route`,
    /// `ActorWorld + SpatialWorld`).
    fn acquire_route(&mut self, actor: ActorIndex);

    /// One steering step along the route (`subaddierouteDll_entrypoint_7`; `kit::route::steer`,
    /// `SteerWorld`).
    fn steer(
        &mut self,
        actor: ActorIndex,
        result: &mut SteerResult,
        headings: Headings,
        distance: f32,
        options: SteerOptions,
        anchor: Option<&Vec3>,
    ) -> bool;

    /// Turns the actor after a steering step (`subaddierouteDll_entrypoint_5`;
    /// `kit::route::turn_after_step`, `ActorWorld + EngineWorld`).
    fn turn_after_step(
        &mut self,
        actor: ActorIndex,
        obstacle: &ShortVec3,
        block: SteerBlock,
        limit: f32,
        speed: f32,
        acceleration: f32,
    );

    /// Turns the actor's yaw towards its target yaw, damped (`func_80102BF8`;
    /// `rotation::turn_yaw`, `ActorWorld + EngineWorld`).
    fn turn_yaw(&mut self, actor: ActorIndex, factor: f32, dead_zone: f32, max_step: f32);

    /// The stick's strength, and the yaw it asks for (`subaddiejoy_entrypoint_9`;
    /// `kit::joy::stick_strength_or_yaw`, `JoyWorld`).
    fn stick_strength_or_yaw(
        &mut self,
        actor: ActorIndex,
        yaw: &mut f32,
        options: StickYawOptions,
    ) -> f32;

    /// Moves the actor by the steps of a word with the motion's speed scaled (`func_8010C3A8`;
    /// `steps::move_actor_scaled`, `StepsEnv`).
    fn move_actor_scaled(
        &mut self,
        actor: ActorIndex,
        motion: &mut Motion,
        steps: MoveSteps,
        speed_scale: f32,
    ) -> MoveResult;

    /// Pushes the players out of the actor's sphere (`func_8010C908`;
    /// `push_out::push_players_out_of_actor_scaled`, `PhysicsEnv`).
    fn push_players_out_of_actor_scaled(&mut self, actor: ActorIndex, centre: &Vec3);

    /// Sets the actor's respawn state; false if it has no respawn record (`func_80107070`;
    /// `respawn::set_respawn_state`, `PhysicsWorld + AnimationWorld + EngineWorld + ManagerWorld +
    /// SoundWorld + SpatialWorld + TriggerWorld`).
    fn set_respawn_state(&mut self, actor: ActorIndex, state: RespawnState) -> bool;

    /// Whether the actor is still inside its territory's volumes after a refresh of its volume
    /// (`subaddieDll_entrypoint_3`; `kit::util::refresh_territory_volume`,
    /// `ActorWorld + SpatialWorld`).
    fn refresh_territory_volume(&mut self, actor: ActorIndex) -> bool;

    /// Whether the main player is within the actor's territory (`func_8010C500`;
    /// `player_sense::player_in_territory`, `ActorWorld + SpatialWorld`).
    fn player_in_territory(&mut self, actor: ActorIndex) -> bool;

    /// Whether the actor may chase (`suchase_entrypoint_1`; `kit::chase::may_chase`,
    /// `ActorWorld + EngineWorld + SpatialWorld`).
    fn may_chase(&mut self, actor: ActorIndex) -> bool;

    /// Sets the dust of an impact of the pieces and its scale (`chexploder_entrypoint_15`;
    /// `exploder::api::set_exploder_dust`, `ExploderBounds`).
    fn set_exploder_dust(&mut self, exploder: ActorIndex, kind: DustKind, scale: f32);
}

/// The kinds of the unit with the actor id each is registered under (the positions of their
/// getters in the original's table, `ge/markersDll.c`): the static and the walking hive.
pub fn beehive_kinds<W: BeehiveServices>() -> Vec<(ActorId, KindEntry<W>)> {
    vec![
        (BEEHIVE, entry()),
        (walking::WALKING_BEEHIVE, walking::entry()),
    ]
}

/// The static hive's entry for the registry.
pub fn entry<W: BeehiveServices>() -> KindEntry<W> {
    KindEntry {
        data: kind_data(423, 0x8080_0374),
        info: info::<W>,
    }
}

/// The static hive's descriptor: the hooks of this module.
#[doc(alias = "chbeehive_entrypoint_0")]
pub fn info<W: BeehiveServices>() -> ActorInfo<W> {
    ActorInfo {
        update: Some(update::<W> as ActorHook<W>),
        first_update: Some(first_update::<W> as ActorHook<W>),
        on_message: Some(on_message::<W> as MessageHook<W>),
        ..ActorInfo::default()
    }
}

/// Where a hive's drop is: the attacker's prop point, at the hive's height.
pub fn drop_point<W: BeehiveServices>(world: &W, hive: ActorIndex, attacker: MarkerId) -> Vec3 {
    let mut point = Vec3::default();
    short_to_float(&mut point, &prop_position(world, attacker));
    point.y = world.actors().get(hive).position.y;
    point
}

/// The hive remembers where it stands, its section, and the variant it was placed with less 0x32;
/// it is set up for its section.
#[doc(alias = "func_80800000_chbeehive")]
pub fn first_update<W: BeehiveServices>(world: &mut W, actor: ActorIndex) {
    let (position, yaw, variant) = {
        let this = world.actors().get(actor);
        (
            this.position,
            this.rotation.y,
            this.behaviour.placement_value(),
        )
    };
    let section = world.section_of(actor);
    {
        let state = local_mut::<W, Beehive>(world, actor);
        copy(&mut state.home, &position);
        state.section = section;
    }
    {
        let this = world.actors_mut().get_mut(actor);
        this.target_pitch = yaw;
        this.behaviour
            .set_placement_value(variant.wrapping_sub(0x32));
    }
    if section != -1 {
        world.probe_section_floor(actor, section, false);
    }
}

/// The hive buzzes, unless it is paused or its section is not loaded.
#[doc(alias = "func_80800078_chbeehive")]
pub fn update<W: BeehiveServices>(world: &mut W, actor: ActorIndex) {
    if world.actors().get(actor).presentation.presentation_bit_2() {
        return;
    }
    let section = local::<W, Beehive>(world, actor).section;
    if section == -1 || world.follow_section(actor, section, FOLLOW_OPTIONS) {
        buzz(world, actor);
    }
}

/// The loop sound of the hive: at the times of the animation the source is made (once), and
/// stopped, tuned to the animation's timer and played again.
#[doc(alias = "func_80800180_chbeehive")]
pub fn buzz<W: BeehiveServices>(world: &mut W, actor: ActorIndex) {
    let windows = world.content().interactables.beehive.buzz_windows.clone();
    if world.first_passed(actor, &windows).is_none() {
        return;
    }
    if world.actors().get(actor).loop_sound.is_none() {
        let source = world.allocate_source();
        let position = world.actors().get(actor).position;
        world.actors_mut().get_mut(actor).loop_sound = source_option(source);
        world.set_source_sound(source, BUZZ);
        world.set_source_volume(source, BUZZ_VOLUME);
        world.set_source_position(source, &position);
        world.set_source_audible_range(source, BUZZ_RANGE.0, BUZZ_RANGE.1);
    }
    if let Some(source) = world.actors().get(actor).loop_sound {
        world.stop_source(source);
        let pitch = world.animation_timer(actor) + BUZZ_PITCH_OFFSET;
        world.set_source_pitch(source, pitch);
        world.set_source_release_policy(source, BUZZ_POLICY);
        let positional = world.actors().get(actor).territory.sounds_are_positional();
        world.set_source_mode(Some(source), positional);
        world.play_source(Some(source));
    }
}

/// The source of an allocation, `None` for the stored 0.
pub fn source_option(source: SourceId) -> Option<SourceId> {
    (!source.is_none()).then_some(source)
}

/// A shot breaks the hive: two sounds and a burst, a word to the partner, and the drop of the
/// honeycomb through the exploder.
#[doc(alias = "func_808000CC_chbeehive")]
pub fn hit<W: BeehiveServices>(world: &mut W, actor: ActorIndex, attacker: MarkerId) {
    let data = world.content().interactables.beehive.clone();
    let (position, scale, partner) = {
        let this = world.actors().get(actor);
        (this.position, this.scale, this.partner)
    };
    world.play_one_shot(actor, &position, data.break_sounds[0]);
    world.play_one_shot(actor, &position, data.break_sounds[1]);
    world.create_from_script(&position, None, scale, 1, data.burst);
    if let Some(partner) = partner {
        send_to_marker(world, partner, HIVE_BROKEN, 0);
    }
    let point = drop_point(world, actor, attacker);
    world.explode(actor, &point, HIVE_EXPLOSION);
}

/// The hive's messages: a shot breaks it, its pre-draw shows its part of the model, and the
/// exploder's answer needs no more.
///
/// # Panics
///
/// If the shot names no marker (the original reads through the null pointer).
#[doc(alias = "func_80800268_chbeehive")]
pub fn on_message<W: BeehiveServices>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    argument: i32,
) -> i32 {
    match message {
        Message::SHOT => {
            let attacker = word_marker(argument as u32).expect("the hive is shot by no marker");
            hit(world, actor, attacker);
        }
        Message::PRE_DRAW => {
            world.standard_pre_draw(actor);
            world.set_part_selector(DRAWN_PART, STATIC_PART);
        }
        Message::EXPLODED => {}
        _ => return 0,
    }
    1
}
