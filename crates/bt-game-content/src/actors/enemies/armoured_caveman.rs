//! The armoured cavemen of Terrydactyland (`overlays/ch/armouredcaveman.c`, overlay
//! `charmouredcaveman`, 10 functions): five brutes that stand their ground. A caveman turns to the
//! player and clubs the ground when they come close. It shrugs off every hit, and the first time it
//! explains itself; only the blast of a clockwork egg from behind beats it. Each beaten caveman has a bit of its
//! own in the progress flags, and the last one leaves the reward.
//!
//! | Original | Rust |
//! |---|---|
//! | `charmouredcaveman_entrypoint_0` | [`info`] |
//! | `func_8080000C_charmouredcaveman` | [`first_update`] |
//! | `func_808000EC_charmouredcaveman` | [`update`] |
//! | `func_80800370_charmouredcaveman` | [`on_message`] |
//! | `func_80800640_charmouredcaveman` | [`step_effects`] |
//! | `func_8080072C_charmouredcaveman` | [`voice`] |
//! | `func_808008B0_charmouredcaveman` | [`club_effects`] |
//! | `func_8080092C_charmouredcaveman` | [`fall_sound`] |
//! | `func_8080095C_charmouredcaveman` | [`meet`] |
//! | `func_808009D4_charmouredcaveman` | [`on_deflected`] |
//!
//! The descriptor's other hooks are standard ones, which [`info`] leaves `None`: the alternate
//! update `func_80105834`, the draw `func_80101870`, the handlers `func_80108ED0` and the
//! constructor `func_80107C2C`.
//!
//! - **\[D\] The services are one narrow trait.** [`ArmouredCavemanServices`] has the callees whose
//!   port items are bound by more than the framework; everything else is called directly.
//! - **\[E\] The caveman's number and its flag are integers** the original keeps in the motion's
//!   velocity, which its one move step does not read.
//! - **\[G\] A hit without an attacker panics** (the original reads through NULL).

#[cfg(test)]
mod test_world;
#[cfg(test)]
mod tests;

use crate::interactables::kind_data;
use crate::kind::{ActorInfo, KindDataRef, KindEntry, float_of_word, local, local_mut, word_of};
use crate::state::ContentWorld;
use bt_audio::sfx::SourceId;
use bt_core::math::angle::{angle_difference_magnitude, yaw_between_points};
use bt_core::math::vec3::Vec3;
use bt_game_core::actors::framework::animation::playback::AnimationIndex;
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::deferred::{float_word, word_marker};
use bt_game_core::actors::framework::kind::{ActorHook, ActorId, MessageHook};
use bt_game_core::actors::framework::kit::util::reset_activity_radius;
use bt_game_core::actors::framework::markers::{MarkerId, prop_position_f32, set_collidable};
use bt_game_core::actors::framework::messages::Message;
use bt_game_core::actors::framework::player_sense::yaw_to_player;
use bt_game_core::actors::framework::world::{ActorWorld, ParticleScriptRef, SoundScriptRef};
use bt_game_core::actors::player::abilities::eggs::common::is_egg;
use bt_game_core::actors::player::{PlayerSlot, TransformationId, TransformationMask};
use bt_game_core::collectibles::{CollectibleCategory, CollectibleRef};
use bt_game_core::subsystems::camera::shakes::{ShakeAxis, ShakeRef};
use bt_game_core::subsystems::physics::deflect::KeepOutMask;
use bt_game_core::subsystems::physics::steps::{Motion, MoveResult, MoveSteps};
use bt_game_core::subsystems::progress::GameFlag;
use bt_render::particles::manager::EmitterId;

/// The caveman's descriptor (`D_80800B20_charmouredcaveman`).
pub const ARMOURED_CAVEMAN_DATA: KindDataRef = kind_data(284, 0x8080_0B20);
/// The caveman's actor id.
pub const ARMOURED_CAVEMAN: ActorId = ActorId(0x3AB);

/// The caveman's states, which are also the animations they play.
pub mod state {
    use bt_game_core::actors::framework::animation::playback::AnimationIndex;

    /// On guard.
    pub const IDLE: AnimationIndex = AnimationIndex(1);
    /// Explaining itself.
    pub const TALKING: AnimationIndex = AnimationIndex(2);
    /// Laughing a hit off.
    pub const MEET: AnimationIndex = AnimationIndex(3);
    /// Clubbing the ground.
    pub const ATTACK: AnimationIndex = AnimationIndex(4);
    /// Falling, beaten.
    pub const DEFEATED: AnimationIndex = AnimationIndex(5);
    /// Fading away on the ground.
    pub const FADE: AnimationIndex = AnimationIndex(6);
    /// In the game's ending.
    pub const CUTSCENE: AnimationIndex = AnimationIndex(7);
}
use state::{ATTACK, CUTSCENE, DEFEATED, FADE, IDLE, MEET, TALKING};

/// How many cavemen there are, and the placement value of the first one.
const CAVEMEN: i32 = 5;
const FIRST_PLACEMENT: i32 = 0x32;
/// The flags: the first caveman's "beaten" (the others' follow), all of them are beaten, and one
/// has explained itself.
const FIRST_BEATEN: GameFlag = GameFlag(0x17A);
const ALL_BEATEN: GameFlag = GameFlag(0x5D);
const EXPLAINED: GameFlag = GameFlag(0x66C);
/// The counter's value when every caveman's flag is set.
const EVERY_FLAG: i32 = (1 << CAVEMEN) - 1;
/// The reward for all of them, and how it comes: at once, or out of the last one.
const REWARD: CollectibleRef = CollectibleRef {
    index: 0x31,
    category: CollectibleCategory(1),
};
const REWARD_PLACED: u32 = 3;
const REWARD_BOUNCING: u32 = 1;
/// What a beaten caveman drops.
const DROP: ActorId = ActorId(4);

/// The dialogs, all with the same argument: the explanation, and the last words of the first beaten
/// caveman, of the last one and of the others.
const EXPLANATION: u32 = 0x17E2;
const FIRST_WORDS: u32 = 0x17E3;
const LAST_WORDS: u32 = 0x1806;
const OTHER_WORDS: u32 = 0x17E4;
const EXPLANATION_OPTIONS: u32 = 0xE;
const WORDS_OPTIONS: u32 = 0x44;
const DIALOG_ARGUMENT: i16 = 0xA6;

/// The column around the caveman that keeps the players and the eggs out.
const COLUMN_TOP: f32 = 250.0;
const COLUMN_BOTTOM: f32 = -10.0;
const COLUMN_RADIUS: f32 = 140.0;
const COLUMN_MASK: KeepOutMask = KeepOutMask(KeepOutMask::PLAYERS.0 | KeepOutMask::EGGS.0);
/// How near a player must be to be clubbed at.
const ATTACK_DISTANCE: i32 = 400;
/// The marker's kind of the blast that beats the caveman, the contact shape it must hit, and how far
/// off the caveman's yaw it must come from.
const CLOCKWORK_BLAST: u32 = 0x270;
const BODY_CONTACT: u32 = 1;
const BEHIND_ANGLE: f32 = 100.0;
/// The caveman's turn to the player.
const TURN_FACTOR: f32 = 0.3;
const TURN_DEAD_ZONE: f32 = 3.0;
const TURN_MAX_STEP: f32 = 300.0;
/// The one move step: down to the floor.
const TO_THE_FLOOR: MoveSteps = MoveSteps(0x1000);

/// Marks of the animations: the grunt between the steps, the swing of the club, its impact, and the
/// fall.
const GRUNT_MARK: f32 = 0.83;
const SWING_MARK: f32 = 0.3;
const IMPACT_MARK: f32 = 0.5;
const FALL_MARK: f32 = 0.1;
/// The impact's rumble and its shake of the camera.
const RUMBLE_INTENSITY: f32 = 1.0;
const RUMBLE_SECONDS: f32 = 0.4;
const SHAKE_AMPLITUDE: f32 = 20.0;
const SHAKE_DECAY: f32 = 0.85;
/// The dust of a step falls from this height, so far, in so many particles (the lengths for a
/// scale of 1).
const DUST_HEIGHT: f32 = 180.0;
const DUST_FALL: f32 = 10.0;
const DUST_COUNT: i32 = 8;
/// How far the voice's pitch varies to either side.
const VOICE_PITCH_RANGE: f32 = 0.02;

/// One sound of the caveman's voice.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct VoiceSound {
    /// The mark of the animation it comes at.
    pub time: f32,
    pub pitch: f32,
    pub sound: i16,
    pub volume: i16,
}

/// The ROM content of the caveman.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ArmouredCavemanData {
    /// `D_80800B68_charmouredcaveman`: the framing of the dialog's shot, for a scale of 1.
    pub dialog_shot: [f32; 4],
    /// `D_80800B78_charmouredcaveman`: the dust of a step.
    pub dust: ParticleScriptRef,
    /// `D_80800BA4_charmouredcaveman`: a step.
    pub step_sound: SoundScriptRef,
    /// `D_80800BBC_charmouredcaveman`: the marks of the steps (the list without its end).
    pub step_times: Vec<f32>,
    /// `D_80800BB0_charmouredcaveman`.
    pub grunt_sound: SoundScriptRef,
    /// `D_80800BCC_`, `D_80800BDC_`, `D_80800BEC_`, `D_80800BF4_charmouredcaveman`: the voice's
    /// sounds.
    pub voice: [VoiceSound; 4],
    /// `D_80800BFC_charmouredcaveman`: the script of the voice's source.
    pub voice_script: SoundScriptRef,
    /// `D_80800C08_charmouredcaveman`: the club is swung.
    pub swing_sound: SoundScriptRef,
    /// `D_80800C14_charmouredcaveman`: the club hits the ground.
    pub impact_sound: SoundScriptRef,
    /// `D_80800C20_charmouredcaveman`: the beaten caveman falls.
    pub fall_sound: SoundScriptRef,
}

/// What the caveman reaches of the rest of the game: one method per callee that leaves the content,
/// with the port item and its bound.
pub trait ArmouredCavemanServices: ActorWorld {
    /// `func_800DC178`: a random float between two bounds (`Rng::next_float_in`; bound
    /// `EngineWorld`).
    fn next_float_in(&mut self, low: f32, high: f32) -> f32;
    /// `func_80018820`: a constant rumble of a controller channel (`Rumble::request_constant`;
    /// bound `EngineWorld`).
    fn request_constant(&mut self, channel: usize, intensity: f32, duration: f32);
    /// `func_800E15CC`: shakes the camera (`camera::shakes::start_shake`; bound `CameraState +
    /// EngineWorld`).
    fn start_shake(&mut self, axis: ShakeAxis, amplitude: f32, decay: f32) -> ShakeRef;
    /// `_glcutDll_entrypoint_20`: whether the ending's cutscene runs
    /// (`cutscene::director::ending_cutscene_runs`; bound `DirectorBounds`).
    fn ending_cutscene_runs(&mut self) -> bool;
    /// `func_800DA298`: a game flag (`ProgressWorld::progress_flag`; bound `ProgressWorld`).
    fn progress_flag(&mut self, flag: GameFlag) -> bool;
    /// `func_800DA544`: sets a game flag (`ProgressWorld::set_progress_flag`; bound
    /// `ProgressWorld`).
    fn set_progress_flag(&mut self, flag: GameFlag);
    /// `func_800DA564`: the number some flags in a row hold (`ProgressWorld::progress_counter`;
    /// bound `ProgressWorld`).
    fn progress_counter(&mut self, first: GameFlag, bits: i32) -> i32;
    /// `func_800DA7A8`: stores a number in some flags in a row
    /// (`ProgressWorld::set_progress_counter`; bound `ProgressWorld`).
    fn set_progress_counter(&mut self, first: GameFlag, value: i32, bits: i32);
    /// `func_800DA980`: how many of some flags in a row are set
    /// (`ProgressWorld::count_progress_flags`; bound `ProgressWorld`).
    fn count_progress_flags(&mut self, first: GameFlag, count: i32) -> i32;
    /// `func_800D0B68`: whether a collectible is taken, 0 if not
    /// (`collectibles::registry::collected_state`; bound `CollectibleServices`).
    fn collected_state(&mut self, item: CollectibleRef) -> i32;
    /// `func_800D1000`: spawns a collectible (`collectibles::registry::spawn_collectible`; bound
    /// `CollectibleServices`).
    fn spawn_collectible(
        &mut self,
        item: CollectibleRef,
        position: Option<&Vec3>,
        mode: u32,
        parent: Option<MarkerId>,
    );
    /// `func_80101DDC`: whether the actor's animation has stopped
    /// (`animation::playback::is_stopped`; bound `AnimationWorld`).
    fn is_stopped(&mut self, actor: ActorIndex) -> bool;
    /// `func_80101E14`: whether the actor's animation has passed a time in this frame
    /// (`animation::playback::has_passed`; bound `AnimationWorld`).
    fn has_passed(&mut self, actor: ActorIndex, time: f32) -> bool;
    /// `func_80102424`: plays an animation of the kind's table and makes it the actor's state
    /// (`animation::playback::play_animation`; bound `AnimationWorld + EngineWorld`).
    fn play_animation(&mut self, actor: ActorIndex, index: AnimationIndex);
    /// `func_80102BF8`: turns the actor towards its target yaw (`rotation::turn_yaw`; bound
    /// `ActorWorld + EngineWorld`).
    fn turn_yaw(&mut self, actor: ActorIndex, factor: f32, dead_zone: f32, max_step: f32);
    /// `func_8010B990`: moves the actor by a move word (`physics::steps::move_actor`; bound
    /// `StepsEnv`).
    fn move_actor(
        &mut self,
        actor: ActorIndex,
        motion: &mut Motion,
        steps: MoveSteps,
    ) -> MoveResult;
    /// `_sudeflect_entrypoint_1`: keeps the players and the eggs out of a cylinder; what it kept
    /// out (`physics::deflect::keep_out_of_cylinder`; bound `DeflectWorld`).
    fn keep_out_of_cylinder(
        &mut self,
        centre: &Vec3,
        y_max: f32,
        y_min: f32,
        radius: f32,
        mask: KeepOutMask,
    ) -> KeepOutMask;
    /// `func_800F64A4`: whether a player has one of some forms
    /// (`player::api::queries::has_transformation_in`; bound `PlayersState`).
    fn has_transformation_in(&mut self, player: PlayerSlot, forms: TransformationMask) -> bool;
    /// `func_80109600`: sparks at the actor, from the attacker (`HitWorld::spawn_hit_sparks`; bound
    /// `HitWorld`).
    fn spawn_hit_sparks(&mut self, actor: ActorIndex, attacker: Option<MarkerId>);
    /// `func_80103DFC`: the centre of the actor's model (`metrics::model_centre`; bound `ActorWorld
    /// + ModelWorld`).
    fn model_centre(&mut self, actor: ActorIndex) -> Vec3;
    /// `_chbaddiesetup_entrypoint_5` with `_chbaddiesetup_entrypoint_10`: queues the spawn of a
    /// reward through the bounce; the words are the actor id and the position's and the yaw's
    /// floats (`HitWorld::queue_reward_spawn`; bound `HitWorld`).
    fn queue_reward_spawn(&mut self, words: [u32; 5]);
    /// `_subaddiedialog_entrypoint_11`: starts a dialog (`kit::talk::start_dialog`; bound
    /// `DialogWorld`).
    fn start_dialog(
        &mut self,
        owner: Option<MarkerId>,
        dialog: u32,
        options: u32,
        camera_target: &Vec3,
        argument: i16,
    ) -> u32;
    /// `_gcdialogcamera_entrypoint_3`: frames the dialog's shot (`dialog::camera::set_shot_scaled`;
    /// bound `DialogCameraBounds`).
    fn set_shot_scaled(&mut self, framing: &[f32; 4], scale: f32);
    /// `_subaddieaudioquick_entrypoint_3`: plays a sound once when the actor's animation has passed
    /// a time (`kit::audio::play_one_shot_at`; bound `AnimationWorld + SoundWorld`).
    fn play_one_shot_at(
        &mut self,
        actor: ActorIndex,
        position: Option<&Vec3>,
        sound: SoundScriptRef,
        time: f32,
    ) -> bool;
    /// `_subaddieaudioquick_entrypoint_4`: plays a sound once when the actor's animation has passed
    /// one of some times (`kit::audio::play_one_shot_at_any`; bound `AnimationWorld +
    /// SoundWorld`).
    fn play_one_shot_at_any(
        &mut self,
        actor: ActorIndex,
        position: Option<&Vec3>,
        sound: SoundScriptRef,
        times: &[f32],
    ) -> bool;
    /// `func_800C4350`: runs a sound script on a source, a new one for `None`
    /// (`SoundWorld::run_sound_script`; bound `SoundWorld`).
    fn run_sound_script(
        &mut self,
        source: Option<SourceId>,
        position: Option<&Vec3>,
        script: Option<SoundScriptRef>,
    ) -> Option<SourceId>;
    /// `func_800C301C`: a source's sound (`SoundWorld::set_source_sound`; bound `SoundWorld`).
    fn set_source_sound(&mut self, source: SourceId, sound: i32);
    /// `func_800C31DC`: a source's pitch (`SoundWorld::set_source_pitch`; bound `SoundWorld`).
    fn set_source_pitch(&mut self, source: SourceId, pitch: f32);
    /// `func_800C3058`: a source's volume (`SoundWorld::set_source_volume`; bound `SoundWorld`).
    fn set_source_volume(&mut self, source: SourceId, volume: u32);
    /// `func_800C3BDC`: plays a source (`SoundWorld::play_source`; bound `SoundWorld`).
    fn play_source(&mut self, source: Option<SourceId>);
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
}

/// What the caveman's functions need of the world.
pub trait ArmouredCavemanWorld: ArmouredCavemanServices + ContentWorld {}

impl<W: ArmouredCavemanServices + ContentWorld> ArmouredCavemanWorld for W {}

/// The kinds of the module: the armoured caveman.
pub fn armoured_caveman_kinds<W: ArmouredCavemanWorld>() -> Vec<(ActorId, KindEntry<W>)> {
    vec![(ARMOURED_CAVEMAN, entry())]
}

/// The caveman's entry for the registry.
pub fn entry<W: ArmouredCavemanWorld>() -> KindEntry<W> {
    KindEntry {
        data: ARMOURED_CAVEMAN_DATA,
        info: info::<W>,
    }
}

/// The caveman's descriptor: the hooks of this module.
#[doc(alias = "charmouredcaveman_entrypoint_0")]
pub fn info<W: ArmouredCavemanWorld>() -> ActorInfo<W> {
    ActorInfo {
        update: Some(update::<W> as ActorHook<W>),
        first_update: Some(first_update::<W> as ActorHook<W>),
        on_message: Some(on_message::<W> as MessageHook<W>),
        ..ActorInfo::default()
    }
}

/// The caveman's flag, which says that it is beaten.
fn beaten_flag(motion: &Motion) -> GameFlag {
    GameFlag(word_of(motion.velocity.x) as u16)
}

/// The caveman's number, from 0.
fn number(motion: &Motion) -> i32 {
    word_of(motion.velocity.y)
}

/// The caveman's state.
fn state_of<W: ActorWorld>(world: &W, actor: ActorIndex) -> AnimationIndex {
    AnimationIndex(world.actors().get(actor).territory.kind_state())
}

/// Stores whether a hit is still to be answered when the attack is over.
fn set_hit_in_attack<W: ActorWorld>(world: &mut W, actor: ActorIndex, hit: bool) {
    let this = world.actors_mut().get_mut(actor);
    this.lifecycle.set_kind_latch_2(hit);
}

/// Stores whether the caveman is about to explain itself, or does.
fn set_explaining<W: ActorWorld>(world: &mut W, actor: ActorIndex, explaining: bool) {
    let this = world.actors_mut().get_mut(actor);
    this.lifecycle.set_kind_latch(explaining);
}

/// The first update: the caveman takes its number and its flag from its placement. A beaten one
/// goes; when all are beaten, the one the last was beaten as leaves the reward if it is not taken
/// yet.
#[doc(alias = "func_8080000C_charmouredcaveman")]
pub fn first_update<W: ArmouredCavemanWorld>(world: &mut W, actor: ActorIndex) {
    let this = world.actors().get(actor);
    let number = this.behaviour.placement_value() as i32 - FIRST_PLACEMENT;
    let position = this.position;
    let flag = FIRST_BEATEN.offset(number);
    let motion = local_mut::<W, Motion>(world, actor);
    motion.velocity.y = float_of_word(number);
    motion.velocity.x = float_of_word(i32::from(flag.0));
    if world.ending_cutscene_runs() {
        world.play_animation(actor, CUTSCENE);
    } else if world.progress_flag(ALL_BEATEN) {
        if world.progress_counter(FIRST_BEATEN, CAVEMEN) == number
            && world.collected_state(REWARD) == 0
        {
            world.spawn_collectible(REWARD, Some(&position), REWARD_PLACED, None);
        }
        world.framework_mut().mark_for_deletion(actor);
        return;
    } else if world.progress_flag(flag) {
        world.framework_mut().mark_for_deletion(actor);
        return;
    }
    let mut motion = *local::<W, Motion>(world, actor);
    world.move_actor(actor, &mut motion, TO_THE_FLOOR);
    *local_mut::<W, Motion>(world, actor) = motion;
}

/// A frame: the caveman keeps the players and the eggs out, does what its state asks and, on its
/// feet, turns to the player.
#[doc(alias = "func_808000EC_charmouredcaveman")]
pub fn update<W: ArmouredCavemanWorld>(world: &mut W, actor: ActorIndex) {
    let state = state_of(world, actor);
    let sense = &world.framework().player_sense;
    let player_present = sense.present() != 0;
    let seen = sense.transformation() != TransformationId::CLOCKWORK_KAZOOIE.0 as i32;
    let deflected = state != FADE && keep_out(world, actor);
    match state {
        IDLE => {
            step_effects(world, actor);
            if deflected {
                on_deflected(world, actor);
            }
            if player_present && seen && player_in_reach(world, actor) {
                set_hit_in_attack(world, actor, false);
                world.play_animation(actor, ATTACK);
            }
        }
        TALKING => step_effects(world, actor),
        MEET => {
            voice(world, actor);
            if world.is_stopped(actor) {
                let explaining = world.actors().get(actor).lifecycle.kind_latch();
                world.play_animation(actor, if explaining { TALKING } else { IDLE });
            }
        }
        ATTACK => {
            club_effects(world, actor);
            if world.is_stopped(actor) {
                if world.actors().get(actor).lifecycle.kind_latch_2() {
                    meet(world, actor);
                } else {
                    world.play_animation(actor, IDLE);
                }
            }
        }
        DEFEATED => {
            fall_sound(world, actor);
            if world.is_stopped(actor) {
                world.play_animation(actor, FADE);
                world.actors_mut().get_mut(actor).start_fade_out();
            }
        }
        FADE => {
            let this = world.actors_mut().get_mut(actor);
            let shows = this.alpha() != 0;
            this.lifecycle.set_visible(shows);
            this.behaviour.set_has_blob_shadow(shows);
        }
        CUTSCENE => voice(world, actor),
        _ => {}
    }
    if player_present && !matches!(state, TALKING | DEFEATED | FADE) {
        if seen {
            let yaw = yaw_to_player(world.framework(), actor);
            world.actors_mut().get_mut(actor).target_yaw = yaw;
        }
        world.turn_yaw(actor, TURN_FACTOR, TURN_DEAD_ZONE, TURN_MAX_STEP);
    }
}

/// Keeps the players and the eggs out of the caveman; whether an egg bounced off.
fn keep_out<W: ArmouredCavemanWorld>(world: &mut W, actor: ActorIndex) -> bool {
    let position = world.actors().get(actor).position;
    world
        .keep_out_of_cylinder(
            &position,
            COLUMN_TOP,
            COLUMN_BOTTOM,
            COLUMN_RADIUS,
            COLUMN_MASK,
        )
        .has(KeepOutMask::EGGS)
}

/// Whether the caveman can club at the player.
fn player_in_reach<W: ActorWorld>(world: &W, actor: ActorIndex) -> bool {
    let position = world.actors().get(actor).position;
    let sense = &world.framework().player_sense;
    sense.noticeable_player_within(&position, ATTACK_DISTANCE)
}

/// The message hook; 1 for a message the caveman handles, how many cavemen are left for a dialog
/// that asks, 0 for a touch of clockwork Kazooie.
///
/// # Panics
///
/// If a hit names no attacker.
#[doc(alias = "func_80800370_charmouredcaveman")]
pub fn on_message<W: ArmouredCavemanWorld>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    argument: i32,
) -> i32 {
    match message {
        Message::SHOT | Message::TOUCHED | Message::STRUCK => {
            let attacker = word_marker(argument as u32).expect("armoured caveman: no attacker");
            if message == Message::SHOT && is_beaten_by(world, actor, attacker) {
                defeat(world, actor, attacker);
                return 1;
            }
            let marker = world.markers().get(attacker);
            let (is_player, player) = (marker.packed.kind() == 0, marker.player());
            if is_player
                && world.has_transformation_in(player, TransformationMask::CLOCKWORK_KAZOOIE)
            {
                return 0;
            }
            on_deflected(world, actor);
            world.spawn_hit_sparks(actor, Some(attacker));
        }
        Message::DIALOG_CHOICE => {
            return CAVEMEN - world.count_progress_flags(FIRST_BEATEN, CAVEMEN);
        }
        Message::DIALOG_ENDED => {
            if argument >> 16 == EXPLANATION as i32 {
                world.set_progress_flag(EXPLAINED);
                set_explaining(world, actor, false);
                set_collidable(world, actor, true);
                world.play_animation(actor, IDLE);
            } else {
                world.framework_mut().mark_for_deletion(actor);
            }
        }
        Message::DIALOG_AIM_YOURSELF => {
            let shot = world.content().enemies.armoured_caveman.dialog_shot;
            let scale = world.actors().get(actor).scale;
            world.set_shot_scaled(&shot, scale);
        }
        _ => return 0,
    }
    1
}

/// Whether a shot beats the caveman: the blast of a clockwork egg (not the egg itself), on its
/// body, from behind.
///
/// # Panics
///
/// If the actor has no marker or the blast no prop.
fn is_beaten_by<W: ArmouredCavemanWorld>(world: &mut W, actor: ActorIndex, shot: MarkerId) -> bool {
    if world.markers().get(shot).packed.kind() != CLOCKWORK_BLAST || is_egg(world, shot) {
        return false;
    }
    let this = world.actors().get(actor);
    let marker = this.marker.expect("the armoured caveman has a marker");
    if world.markers().get(marker).contact_kind() != BODY_CONTACT {
        return false;
    }
    let from = yaw_between_points(&this.position, &prop_position_f32(world, shot));
    angle_difference_magnitude(from, this.rotation.y) > BEHIND_ANGLE
}

/// The caveman is beaten: it falls, drops its reward and says its last words. The last of them all
/// leaves the reward for the whole tribe, and the flags keep which one it was.
fn defeat<W: ArmouredCavemanWorld>(world: &mut W, actor: ActorIndex, shot: MarkerId) {
    world.spawn_hit_sparks(actor, Some(shot));
    set_collidable(world, actor, false);
    world.play_animation(actor, DEFEATED);
    reset_activity_radius(world, actor, true);
    let centre = world.model_centre(actor);
    let this = world.actors().get(actor);
    let (marker, position, yaw) = (this.marker, this.position, this.rotation.y);
    let [x, y, z, yaw] = [centre.x, centre.y, centre.z, yaw].map(float_word);
    world.queue_reward_spawn([u32::from(DROP.0), x, y, z, yaw]);

    let is_first = world.progress_counter(FIRST_BEATEN, CAVEMEN) == 0;
    let motion = *local::<W, Motion>(world, actor);
    world.set_progress_flag(beaten_flag(&motion));
    let words = if is_first {
        FIRST_WORDS
    } else if world.progress_counter(FIRST_BEATEN, CAVEMEN) == EVERY_FLAG {
        world.set_progress_flag(ALL_BEATEN);
        world.set_progress_counter(FIRST_BEATEN, number(&motion), CAVEMEN);
        world.spawn_collectible(REWARD, Some(&position), REWARD_BOUNCING, None);
        LAST_WORDS
    } else {
        OTHER_WORDS
    };
    world.start_dialog(marker, words, WORDS_OPTIONS, &position, DIALOG_ARGUMENT);
    let this = world.actors_mut().get_mut(actor);
    this.behaviour.set_in_snapshot(false);
}

/// The sounds of the steps on the spot, with the dust that falls off the caveman while it is drawn.
#[doc(alias = "func_80800640_charmouredcaveman")]
pub fn step_effects<W: ArmouredCavemanWorld>(world: &mut W, actor: ActorIndex) {
    let position = world.actors().get(actor).position;
    let data = &world.content().enemies.armoured_caveman;
    let (step, grunt, dust) = (data.step_sound, data.grunt_sound, data.dust);
    let times = data.step_times.clone();
    let stepped = world.play_one_shot_at_any(actor, Some(&position), step, &times);
    world.play_one_shot_at(actor, Some(&position), grunt, GRUNT_MARK);
    let this = world.actors().get(actor);
    if stepped && this.activity.drawn_this_frame() {
        let mut from = this.position;
        from.y += this.scale * DUST_HEIGHT;
        let mut to = from;
        to.y -= this.scale * DUST_FALL;
        world.create_from_script(&from, Some(&to), 1.0, DUST_COUNT, dust);
    }
}

/// The caveman's voice while it laughs a hit off: at each mark the animation passes a sound of its
/// own, on one source, its pitch varied a little (the setters do nothing for no source).
#[doc(alias = "func_8080072C_charmouredcaveman")]
pub fn voice<W: ArmouredCavemanWorld>(world: &mut W, actor: ActorIndex) {
    let data = &world.content().enemies.armoured_caveman;
    let (sounds, script) = (data.voice, data.voice_script);
    let this = world.actors().get(actor);
    if this.loop_sound.is_none() {
        let position = this.position;
        let source = world.run_sound_script(None, Some(&position), Some(script));
        world.actors_mut().get_mut(actor).loop_sound = source;
    }
    let passed = sounds
        .into_iter()
        .find(|sound| world.has_passed(actor, sound.time));
    let Some(sound) = passed else {
        return;
    };
    let source = world.actors().get(actor).loop_sound;
    let voice = source.unwrap_or(SourceId::NONE);
    world.set_source_sound(voice, i32::from(sound.sound));
    let pitch = sound.pitch + world.next_float_in(-VOICE_PITCH_RANGE, VOICE_PITCH_RANGE);
    world.set_source_pitch(voice, pitch);
    world.set_source_volume(voice, sound.volume as u32);
    world.play_source(source);
}

/// The swing of the club and its impact, which shakes the pad and the camera.
#[doc(alias = "func_808008B0_charmouredcaveman")]
pub fn club_effects<W: ArmouredCavemanWorld>(world: &mut W, actor: ActorIndex) {
    let position = world.actors().get(actor).position;
    let data = &world.content().enemies.armoured_caveman;
    let (swing, impact) = (data.swing_sound, data.impact_sound);
    world.play_one_shot_at(actor, Some(&position), swing, SWING_MARK);
    if world.play_one_shot_at(actor, Some(&position), impact, IMPACT_MARK) {
        world.request_constant(0, RUMBLE_INTENSITY, RUMBLE_SECONDS);
        world.start_shake(ShakeAxis::UP, SHAKE_AMPLITUDE, SHAKE_DECAY);
    }
}

/// The sound of the beaten caveman's fall.
#[doc(alias = "func_8080092C_charmouredcaveman")]
pub fn fall_sound<W: ArmouredCavemanWorld>(world: &mut W, actor: ActorIndex) {
    let position = world.actors().get(actor).position;
    let sound = world.content().enemies.armoured_caveman.fall_sound;
    world.play_one_shot_at(actor, Some(&position), sound, FALL_MARK);
}

/// The caveman laughs a hit off; as long as none has explained itself, it starts to.
#[doc(alias = "func_8080095C_charmouredcaveman")]
pub fn meet<W: ArmouredCavemanWorld>(world: &mut W, actor: ActorIndex) {
    set_hit_in_attack(world, actor, false);
    if !world.progress_flag(EXPLAINED) {
        let this = world.actors().get(actor);
        let (marker, position) = (this.marker, this.position);
        world.start_dialog(
            marker,
            EXPLANATION,
            EXPLANATION_OPTIONS,
            &position,
            DIALOG_ARGUMENT,
        );
        set_explaining(world, actor, true);
        set_collidable(world, actor, false);
    }
    world.play_animation(actor, MEET);
}

/// A hit that does nothing: the caveman laughs it off, after the attack if it is in one.
#[doc(alias = "func_808009D4_charmouredcaveman")]
pub fn on_deflected<W: ArmouredCavemanWorld>(world: &mut W, actor: ActorIndex) {
    match state_of(world, actor) {
        MEET => {}
        ATTACK => set_hit_in_attack(world, actor, true),
        _ => meet(world, actor),
    }
}
