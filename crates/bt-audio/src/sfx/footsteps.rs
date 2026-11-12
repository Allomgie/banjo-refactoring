//! Footsteps by floor material (`func_80105230` and `func_801053D4` of
//! `core2/1EDDC40.c`): an actor whose animation is at one of a list of
//! frames plays the footstep sound of the material it stands on, in the
//! channel pool.
//!
//! # What is ported
//!
//! | Original | Rust |
//! |---|---|
//! | `func_80105230` | [`play_footsteps`] |
//! | `func_801053D4` | [`floor_material`] |
//!
//! The other functions of the TU (the per-actor floor record and the ground
//! tint) belong to `bt_game::actors::framework`.
//!
//! # Equivalence decisions
//!
//! - **The actor is a name.** The original reads the actor's position and a
//!   flag, asks the animation whether it is at a frame, and asks the floor
//!   for its flags; the actor is a game object of wave 4, so the module names
//!   it by an [`ActorRef`] and asks the game about it through
//!   [`FootstepEnvironment`].
//! - **The tables are ROM content.** The default list of frames
//!   (`D_80124420`) and the script that plays the sound (`D_8012442C`, which
//!   reads the default pitch, volume and sound that this function sets
//!   first) are initialised data; the caller supplies them as
//!   [`FootstepData`].
//! - **A list of frames without its end.** The list ends with -1; the
//!   original runs past the data without it, the port panics
//!   ([`UNTERMINATED_FRAMES`]).
//! - **Missing arguments.** `func_801053D4` is declared without parameters;
//!   it calls `func_8010518C` with the actor that its caller leaves in the
//!   register (finding D). It is ported with the actor as its argument.

use bt_assets::RomSource;
use bt_core::math::vec3::{self, Vec3};

use super::channel_pool::ChannelPool;
use super::{Context, Environment, SoundSources};

/// The panic message of a list of frames without its end.
pub const UNTERMINATED_FRAMES: &str = "the list of frames has no end mark";

/// The squared distance from the player from which the actor is silent
/// (1500 units).
pub const SILENT_DISTANCE_SQUARED: f32 = 2.25e6;

/// The category of the channel pool the footsteps use.
pub const FOOTSTEP_CATEGORY: usize = 2;

/// A footstep sound: what the effect of a step on a material asks for.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FootstepSound {
    /// The sound number.
    pub sound: i32,
    /// The volume.
    pub volume: i32,
    /// The pitch.
    pub pitch: f32,
}

/// The tables of the original's initialised data that the footsteps use.
#[derive(Debug, Clone, PartialEq)]
pub struct FootstepData {
    /// The frames at which an actor steps when it has no list of its own
    /// (`D_80124420`), ending with -1.
    pub default_frames: Vec<f32>,
    /// The sound script of a step (`D_8012442C`).
    pub script: Vec<i16>,
}

/// An actor that steps, by the game's name for it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ActorRef(pub usize);

/// What the footsteps ask of the rest of the game.
pub trait FootstepEnvironment {
    /// The actor's position.
    fn actor_position(&mut self, actor: ActorRef) -> Vec3;

    /// The actor's flag that selects the channel's pan mode (bit 0 of the
    /// word at +0x70): set for a sound muted above water, clear for one
    /// muted under water ([`ChannelPool::play`]).
    fn actor_pan_flag(&mut self, actor: ActorRef) -> bool;

    /// Whether the actor's animation is at `frame` (`func_80101E14`).
    fn animation_at_frame(&mut self, actor: ActorRef, frame: f32) -> bool;

    /// The collision flags of the floor under the actor (`func_8010518C`).
    fn floor_flags(&mut self, actor: ActorRef) -> i32;

    /// Whether the game is in mode 3 (`func_800D3948`). What the mode
    /// is has no name yet; the footsteps are silent in it.
    fn game_mode_is_three(&mut self) -> bool;

    /// The player's position (`func_8010D640`).
    fn player_position(&mut self) -> Vec3;

    /// The surface type of floor collision flags (`func_800C84B0`).
    fn surface_of_flags(&mut self, flags: i32) -> i32;

    /// The sound of a step on a surface with the foot (0 or 1), if the
    /// surface has one (`_fxstep_entrypoint_15`, the overlay `fx/step`).
    fn footstep_sound(&mut self, surface: i32, foot: i32) -> Option<FootstepSound>;
}

/// The material of the floor under an actor: its surface type, or 1 if the
/// surface type is 0 (`func_801053D4`).
#[doc(alias = "func_801053D4")]
pub fn floor_material(env: &mut impl FootstepEnvironment, actor: ActorRef) -> i32 {
    let flags = env.floor_flags(actor);
    let material = env.surface_of_flags(flags);
    if material == 0 { 1 } else { material }
}

/// Plays a footstep when the actor's animation is at one of the frames (a
/// list ending with -1, or the default one), if the actor is within 1500
/// units of the player. Returns whether the animation was at a frame
/// (whether the surface has a sound or not).
///
/// # Panics
///
/// With [`UNTERMINATED_FRAMES`] if the list has no end and the animation is
/// at none of its frames.
#[doc(alias = "func_80105230")]
pub fn play_footsteps<E, R>(
    pool: &mut ChannelPool,
    sources: &mut SoundSources,
    ctx: &mut Context<'_, E, R>,
    data: &FootstepData,
    actor: ActorRef,
    frames: Option<&[f32]>,
) -> bool
where
    E: Environment + FootstepEnvironment,
    R: RomSource,
{
    if ctx.env.game_mode_is_three() {
        return false;
    }
    let player_position = ctx.env.player_position();
    let actor_position = ctx.env.actor_position(actor);
    if SILENT_DISTANCE_SQUARED <= vec3::distance_squared(&player_position, &actor_position) {
        return false;
    }
    let frames = frames.unwrap_or(&data.default_frames);
    for (index, &frame) in frames.iter().enumerate() {
        if frame == -1.0 {
            return false;
        }
        if ctx.env.animation_at_frame(actor, frame) {
            let material = floor_material(ctx.env, actor);
            let foot = (index & 1) as i32;
            if let Some(step) = ctx.env.footstep_sound(material, foot) {
                let pan_mode = i32::from(ctx.env.actor_pan_flag(actor));
                sources.set_default_pitch(step.pitch);
                sources.set_default_volume(step.volume);
                sources.set_default_sound(step.sound as u32);
                pool.play(
                    sources,
                    ctx,
                    FOOTSTEP_CATEGORY,
                    pan_mode,
                    Some(&actor_position),
                    Some(&data.script),
                );
            }
            return true;
        }
    }
    panic!("{UNTERMINATED_FRAMES}");
}
