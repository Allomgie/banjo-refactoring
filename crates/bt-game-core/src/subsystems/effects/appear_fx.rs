//! `subsystems::effects::appear_fx` (TU `overlays/ch/appearfx.c`, overlay `chappearfx`; plan
//! `4d/l5/ambient_kinds.md`, F5 to F14): the appear effect (actor 0x3D9), spawned at an actor that
//! materialises: a swarm of rising sparkles sized from the target's model, with an optional sound, a
//! music duck and a fade-in, kept linked to the target.
//!
//! | Original | Item |
//! |---|---|
//! | `chappearfx_entrypoint_0`, `D_80800990_chappearfx` | [`appear_fx_entry`] |
//! | `func_8080000C_chappearfx` | [`appear_fx_first_update`] |
//! | `func_80800014_chappearfx` | [`update_appear_fx`], [`move_appear_particles`] |
//! | `func_8080031C_chappearfx` | [`release_ducked_track`] |
//! | `func_80800360_chappearfx` | [`appear_fx_on_message`] |
//! | `func_808003A0_chappearfx` | [`draw_appear_fx`] |
//! | `func_80800554_chappearfx` | [`add_appear_particle`] |
//! | `chappearfx_entrypoint_1` | [`appear_effect`] |
//! | `chappearfx_entrypoint_2` | [`appear_effect_now`] |
//! | `chappearfx_entrypoint_3` | [`appear_effect_later`] |
//!
//! - **\[E\] The world is narrow** as the exploders' and the kit's: [`AppearBlocks`] is the typed view of
//!   the effect's data block, [`AppearData`] the ROM rows (the sprite and the scale of each kind),
//!   [`AppearServices`] one method per original callee that the oracle replaces by a stub. The
//!   frame's time and the random draws are the kit's [`AmbientRandom`].
//! - **\[D\]** The descriptor's data is initialised data of the build; [`appear_fx_entry`] sets the actor
//!   id, the update, the draw, the removal, the first update and the message hook.
//! - **\[D\]** The original declares `chappearfx_entrypoint_2`'s arguments with the wrong types (the
//!   first is the actor, the second the flags) and `chappearfx_entrypoint_1` passes the size scale as a
//!   word: the port takes the types the calls use. `func_80800014_chappearfx`,
//!   `func_8080031C_chappearfx`, `func_80800360_chappearfx` and `func_80800554_chappearfx` are K&R.
//! - **\[D\]** The effect's start is a deferred call (the original's `_chbaddiesetup_entrypoint_4`),
//!   made with the target's marker, the flags, the kind and the size scale's bits: [`appear_effect`]
//!   pushes it, [`appear_effect_later`] is the call.
//! - **\[D\]** The hooks are `pub` so that the oracle's adapters reach them.

use super::ambient_kit::AmbientRandom;
use crate::actors::framework::array::{Actor, ActorIndex};
use crate::actors::framework::deferred::{
    DeferredHook, float_word, marker_word, word_float, word_marker,
};
use crate::actors::framework::kind::{ActorId, ActorInfo};
use crate::actors::framework::messages::Message;
use crate::actors::framework::world::{ActorWorld, DeferredWorld};
use bt_core::math::float::truncate_to_i32;
use bt_core::math::scalar::{max_f32, min_f32, remap_clamped};
use bt_core::math::vec3::{Vec3, add_assign_xz_direction, copy};
use bt_core::time::countdown_step;
use bt_render::gfx::display_list::DisplayList;

/// The appear effect's actor id.
pub const APPEAR_FX: ActorId = ActorId(0x3D9);
/// The track the effect ducks (the music's).
const DUCKED_TRACK: i32 = 0x1C;
/// The fade volume of a ducked track, and of a released one.
const DUCK_VOLUME: i32 = -1;
const RELEASE_VOLUME: i32 = 0;
/// The fade time in milliseconds.
const FADE_MILLIS: i32 = 500;
/// The track the flag 4 starts.
const START_TRACK: i32 = 0x10;
/// The kind state of the effect while it fades out.
const STATE_FADING: i32 = 2;
/// The time the fade lasts.
const FADE_SECONDS: f32 = 1.2;
/// The time the effect lives before its fade.
const LIFE_SECONDS: f32 = 3.0;
/// The message that refreshes the link.
const REFRESH_LINK: Message = Message::ACTIVATED;
/// The number of rows of the kinds' table.
const KINDS: usize = 4;

/// The flags of an appear effect (`flags` of the start; the effect keeps them as a halfword).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct AppearFlags(pub i32);

impl AppearFlags {
    /// Plays the sound.
    pub const SOUND: i32 = 2;
    /// Starts the music track.
    pub const START_TRACK: i32 = 4;
    /// Links the effect to its target.
    pub const LINK: i32 = 8;
    /// Draws the sparkles with the plain combine mode.
    pub const PLAIN_COMBINE: i32 = 0x10;
    /// Fades the target in.
    pub const FADE_TARGET: i32 = 0x20;

    /// Whether the flag (one of the constants) is set.
    pub fn has(self, flag: i32) -> bool {
        self.0 & flag != 0
    }
}

/// The kind of an appear effect: a row of the ROM table (0 to 3).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct AppearKind(pub i32);

/// One sparkle (`AppearParticle`, 0x14 bytes).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct AppearParticle {
    /// How fast it orbits, in degrees per second (+0x00).
    pub orbit_speed: i16,
    /// How fast it rises (+0x02).
    pub rise_speed: i16,
    /// The sprite frame (+0x04).
    pub frame: i16,
    /// Where it is on its orbit, in degrees (+0x06).
    pub angle: i16,
    /// Its height (+0x08).
    pub height: i16,
    /// How fast it spins (+0x0A).
    pub spin_speed: i16,
    /// Its roll (+0x0C).
    pub roll: f32,
    /// Its scale (+0x10).
    pub scale: f32,
}

/// The effect's data block (`AppearFX49`): the header and the live sparkles.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AppearFx {
    /// How many sparkles the block has room for (+0x02).
    pub capacity: i16,
    /// The flags the effect was started with (+0x04).
    pub flags: u16,
    /// The radius of the orbits (+0x06).
    pub radius: i16,
    /// The height at which a sparkle is removed (+0x08).
    pub max_y: i16,
    /// The height a sparkle starts at (+0x0A).
    pub min_y: i16,
    /// The sparkles' opacity (+0x0C).
    pub alpha: u8,
    /// Whether the music track is ducked (+0x0D).
    pub ducked: bool,
    /// The kind (+0x0E).
    pub kind: i16,
    /// The radius again (+0x10), stored and not read.
    pub radius_again: i16,
    /// The radius plus 400 (+0x12), stored and not read.
    pub cull_radius: i16,
    /// The live sparkles (the original's count is their number).
    pub particles: Vec<AppearParticle>,
}

/// A row of the kinds' ROM table (`D_80800970_chappearfx`, 8 bytes each).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AppearRow {
    /// The sprite's id (+0x00).
    pub sprite: i32,
    /// The bits of the scale the effect's actor gets (+0x04).
    pub scale_bits: u32,
}

/// The sound row of the effect (ROM content of the overlay, named by symbol: `D_808009D8_chappearfx`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AppearSound;

/// A sprite the world handed out (`func_800D674C`'s result).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AppearSprite(pub u32);

/// What the effect asks of the actors' data blocks (`func_80100094` and `func_80100074`), typed.
pub trait AppearBlocks {
    /// `func_80100094(actor, 0)`: the effect's block.
    fn appear_fx(&mut self, actor: ActorIndex) -> &mut AppearFx;
    /// `func_80100074(actor, 0, capacity * 0x14 + 0x1C)`: a new block with room for `capacity`
    /// sparkles; its header is zero.
    fn create_appear_fx(&mut self, actor: ActorIndex, capacity: usize);
}

/// The ROM content of the appear overlay.
pub trait AppearData {
    /// Row `kind` of the kinds' table (four rows); `None` past them.
    fn appear_row(&self, kind: usize) -> Option<AppearRow>;
}

/// What the effect asks of the rest of the game, one method per original callee that the oracle
/// replaces by a stub.
pub trait AppearServices {
    /// `func_8001210C`: the frame's remainder by the divisor.
    fn frame_parity(&mut self, divisor: i32) -> i32;
    /// `func_800FCAE0`: fades a music track to a volume over `millis`.
    fn fade_track(&mut self, track: i32, volume: i32, millis: i32);
    /// `func_800FCA90`: stops a track once it is silent.
    fn stop_track_at_zero(&mut self, track: i32);
    /// `func_800FC660`: starts a track.
    fn start_track_at(&mut self, track: i32);
    /// `func_80101FDC`: starts the animation of a state number.
    fn start_state(&mut self, actor: ActorIndex, state: i32);
    /// `func_800FFAB0`: removes an actor.
    fn remove_actor(&mut self, actor: ActorIndex);
    /// `_subaddielink_entrypoint_0`: initialises the effect's link.
    fn link_init(&mut self, actor: ActorIndex);
    /// `_subaddielink_entrypoint_1`: links the effect to a target.
    fn link_to(&mut self, actor: ActorIndex, target: ActorIndex);
    /// `_subaddielink_entrypoint_2`: whether the link still holds an actor.
    fn link_valid(&mut self, actor: ActorIndex) -> bool;
    /// `_subaddielink_entrypoint_3`: refreshes the link.
    fn link_refresh(&mut self, actor: ActorIndex);
    /// `_subaddielink_entrypoint_4`: the position of the linked actor.
    fn linked_position(&mut self, actor: ActorIndex) -> Vec3;
    /// `func_80106790`: the actor of a marker.
    fn actor_of_marker(
        &mut self,
        marker: crate::actors::framework::markers::MarkerId,
    ) -> ActorIndex;
    /// `func_80108528`: spawns an actor at a target's position; `None` where it fails.
    fn spawn_at_target(&mut self, actor_id: u16, target: ActorIndex) -> Option<ActorIndex>;
    /// `func_80103EAC`: an actor's radius.
    fn actor_radius(&mut self, actor: ActorIndex) -> f32;
    /// `func_80102FDC`: sets an actor's scale.
    fn set_actor_scale(&mut self, actor: ActorIndex, scale: f32);
    /// `_subaddieaudioquick_entrypoint_2`: plays the effect's sound at its position.
    fn play_appear_sound(&mut self, actor: ActorIndex, position: &Vec3, sound: AppearSound);
    /// `_subaddiefade_entrypoint_2`: fades an actor in.
    fn fade_in(&mut self, actor: ActorIndex);
    /// `func_800D674C`: the sprite of an id.
    fn sprite_of(&mut self, sprite_id: i32) -> AppearSprite;
    /// `func_800E2588`: the sprite renderer's combine mode.
    fn set_combine_mode(&mut self, mode: u32);
    /// `func_800E2594`: opens a batch of a sprite.
    fn begin_batch(&mut self, list: &mut DisplayList, sprite: AppearSprite);
    /// `func_800E24D8`: whether the renderer keeps small far sprites.
    fn set_keep_small(&mut self, keep: u32);
    /// `func_800E2530`: the renderer's roll in degrees.
    fn set_roll(&mut self, roll: f32);
    /// `func_800E2720`: draws a billboard of the batch's sprite.
    fn draw_billboard(
        &mut self,
        list: &mut DisplayList,
        frame: i32,
        position: &Vec3,
        size: &Vec3,
        alpha: i32,
    );
    /// `func_800E2A14`: closes the batch.
    fn end_batch(&mut self, list: &mut DisplayList);
}

/// What the appear effect needs of the world.
pub trait AppearBounds:
    ActorWorld + DeferredWorld + AmbientRandom + AppearBlocks + AppearData + AppearServices
{
}

impl<W> AppearBounds for W where
    W: ActorWorld + DeferredWorld + AmbientRandom + AppearBlocks + AppearData + AppearServices
{
}

/// F5. The appear effect's descriptor.
#[doc(alias = "chappearfx_entrypoint_0")]
pub fn appear_fx_entry<W: AppearBounds>() -> ActorInfo<W> {
    ActorInfo {
        actor_id: APPEAR_FX,
        update: Some(update_appear_fx::<W>),
        draw: Some(draw_appear_fx::<W>),
        on_remove: Some(release_ducked_track::<W>),
        first_update: Some(appear_fx_first_update::<W>),
        on_message: Some(appear_fx_on_message::<W>),
        ..ActorInfo::default()
    }
}

/// F6. The first update: nothing.
#[doc(alias = "func_8080000C_chappearfx")]
pub fn appear_fx_first_update<W: AppearBounds>(_world: &mut W, _actor: ActorIndex) {}

/// F7. The update: on every other frame a new sparkle; by the kind state, the music track is ducked
/// and the effect lives its three seconds (state 1), then fades out over 1.2 seconds (state 2) and
/// removes itself; a linked effect follows its target; the sparkles rise and orbit.
#[doc(alias = "func_80800014_chappearfx")]
pub fn update_appear_fx<W: AppearBounds>(world: &mut W, actor: ActorIndex) {
    if world.frame_parity(1) == 0 {
        add_appear_particle(world, actor);
    }
    match world.actors().get(actor).territory.kind_state() as i32 {
        1 => {
            world.appear_fx(actor).ducked = true;
            world.fade_track(DUCKED_TRACK, DUCK_VOLUME, FADE_MILLIS);
            if step_timer(world, actor) {
                world.start_state(actor, STATE_FADING);
                world.actors_mut().get_mut(actor).timer = FADE_SECONDS;
            }
        }
        2 => {
            let finished = step_timer(world, actor);
            let timer = world.actors().get(actor).timer;
            let alpha = remap_clamped(timer, 0.0, FADE_SECONDS, 16.0, 255.0);
            world.appear_fx(actor).alpha = alpha_byte(alpha);
            if finished {
                world.appear_fx(actor).ducked = false;
                world.fade_track(DUCKED_TRACK, RELEASE_VOLUME, FADE_MILLIS);
                world.stop_track_at_zero(DUCKED_TRACK);
                world.remove_actor(actor);
            } else {
                world.appear_fx(actor).ducked = true;
                world.fade_track(DUCKED_TRACK, DUCK_VOLUME, FADE_MILLIS);
            }
        }
        _ => {}
    }
    if AppearFlags(i32::from(world.appear_fx(actor).flags)).has(AppearFlags::LINK)
        && world.link_valid(actor)
    {
        let target = world.linked_position(actor);
        copy(&mut world.actors_mut().get_mut(actor).position, &target);
    }
    move_appear_particles(world, actor);
}

/// Counts the effect's timer down by the frame's time; whether it ran out (`func_800D9078`).
fn step_timer<W: AppearBounds>(world: &mut W, actor: ActorIndex) -> bool {
    let delta = world.frame_delta();
    let mut timer = world.actors().get(actor).timer;
    let done = countdown_step(&mut timer, delta);
    world.actors_mut().get_mut(actor).timer = timer;
    done
}

/// The opacity byte of a float: the float converted to an unsigned integer, then its low byte.
///
/// # Panics
///
/// If the float does not fit an `i32` (the console stops at the conversion).
fn alpha_byte(alpha: f32) -> u8 {
    truncate_to_i32(alpha).cast_unsigned() as u8
}

/// The second half of F7: moves each sparkle by the frame's time (its height by the rise speed, its
/// angle by the orbit speed, its roll by the spin speed) and removes those at or above the maximum
/// height by copying the last sparkle over them.
///
/// # Panics
///
/// If a height or an angle does not fit an `i32` (the console stops at the conversion).
pub fn move_appear_particles<W: AppearBounds>(world: &mut W, actor: ActorIndex) {
    let delta = world.frame_delta();
    let fx = world.appear_fx(actor);
    let max_y = fx.max_y;
    let mut at = 0;
    while at < fx.particles.len() {
        let particle = &mut fx.particles[at];
        particle.height =
            truncate_to_i32(f32::from(particle.height) + delta * f32::from(particle.rise_speed))
                as i16;
        particle.angle =
            truncate_to_i32(f32::from(particle.angle) + delta * f32::from(particle.orbit_speed))
                as i16;
        particle.roll += delta * f32::from(particle.spin_speed);
        if particle.height >= max_y {
            fx.particles.swap_remove(at);
            continue;
        }
        at += 1;
    }
}

/// F8. The removal: a ducked track is released (faded back and stopped once silent).
#[doc(alias = "func_8080031C_chappearfx")]
pub fn release_ducked_track<W: AppearBounds>(world: &mut W, actor: ActorIndex) {
    let fx = world.appear_fx(actor);
    if fx.ducked {
        fx.ducked = false;
        world.fade_track(DUCKED_TRACK, RELEASE_VOLUME, FADE_MILLIS);
        world.stop_track_at_zero(DUCKED_TRACK);
    }
}

/// F9. The message hook: the activation message refreshes the link and is answered with 1; every
/// other message with 0.
#[doc(alias = "func_80800360_chappearfx")]
pub fn appear_fx_on_message<W: AppearBounds>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    _data: i32,
) -> i32 {
    if message == REFRESH_LINK {
        world.link_refresh(actor);
        return 1;
    }
    0
}

/// F10. The draw: the sparkles as billboards of the kind's sprite, each at its orbit around the
/// effect's position, at its height, with its roll, scaled by the actor's scale.
///
/// # Panics
///
/// If the effect's kind names no row of the table ("appear effect kind outside the table").
#[doc(alias = "func_808003A0_chappearfx")]
pub fn draw_appear_fx<W: AppearBounds>(world: &mut W, actor: ActorIndex, list: &mut DisplayList) {
    world
        .actors_mut()
        .get_mut(actor)
        .activity
        .set_drawn_this_frame(true);
    let fx = world.appear_fx(actor).clone();
    if fx.particles.is_empty() {
        return;
    }
    let row = world
        .appear_row(row_index(fx.kind))
        .expect("appear effect kind outside the table");
    let sprite = world.sprite_of(row.sprite);
    world.set_combine_mode(
        if AppearFlags(i32::from(fx.flags)).has(AppearFlags::PLAIN_COMBINE) {
            0
        } else {
            1
        },
    );
    world.begin_batch(list, sprite);
    world.set_keep_small(1);
    for particle in &fx.particles {
        let this = world.actors().get(actor);
        let (scale, origin) = (this.scale * particle.scale, this.position);
        let mut position = Vec3::ZERO;
        copy(&mut position, &origin);
        add_assign_xz_direction(
            &mut position,
            f32::from(particle.angle),
            f32::from(fx.radius),
        );
        position.y += f32::from(particle.height);
        let size = Vec3::new(scale, scale, scale);
        world.set_roll(particle.roll);
        world.draw_billboard(
            list,
            i32::from(particle.frame),
            &position,
            &size,
            i32::from(fx.alpha),
        );
    }
    world.end_batch(list);
}

/// The index of a kind in the ROM table: the kind's value; a negative kind has no row.
fn row_index(kind: i16) -> usize {
    usize::try_from(kind).unwrap_or(usize::MAX)
}

/// F11. Adds one sparkle with random parameters, if there is room: its angle (0 to 359), its orbit speed
/// (250 to 350), its rise speed (0.8 to 1.2 times what the effect's height asks), its frame (the toss of
/// a coin), its scale (0.8 to 1.4), its roll (0 to 360), its spin (−200 to 200), at the minimum height.
///
/// # Panics
///
/// If the angle or the rise speed does not fit an `i32` (the console stops at the conversion).
#[doc(alias = "func_80800554_chappearfx")]
pub fn add_appear_particle<W: AppearBounds>(world: &mut W, actor: ActorIndex) {
    let fx = world.appear_fx(actor);
    if fx.particles.len() >= usize::try_from(fx.capacity).unwrap_or(0) {
        return;
    }
    let (max_y, min_y) = (fx.max_y, fx.min_y);
    let angle_draw = world.random_float(0.0, 359.0);
    let angle = truncate_to_i32(angle_draw) as i16;
    let orbit_speed = world.random_int(250, 350) as i16;
    let rise = remap_clamped(f32::from(max_y) - f32::from(min_y), 0.0, 500.0, 30.0, 350.0);
    let rise_factor = world.random_float(0.8, 1.2);
    let rise_speed = truncate_to_i32(rise_factor * rise) as i16;
    let frame = i16::from(world.chance(0.5));
    let scale = world.random_float(0.8, 1.4);
    let roll = world.random_float(0.0, 360.0);
    let spin_speed = world.random_int(-200, 200) as i16;
    world.appear_fx(actor).particles.push(AppearParticle {
        orbit_speed,
        rise_speed,
        frame,
        angle,
        height: min_y,
        spin_speed,
        roll,
        scale,
    });
}

/// F12. Starts an appear effect at a target: a deferred call ([`appear_effect_later`]) with the target's
/// marker, the flags, the kind and the size scale.
///
/// # Panics
///
/// If the target has no marker.
#[doc(alias = "chappearfx_entrypoint_1")]
pub fn appear_effect<W: AppearBounds>(
    world: &mut W,
    target: ActorIndex,
    flags: AppearFlags,
    kind: AppearKind,
    size_scale: f32,
) {
    let marker = world
        .actors()
        .get(target)
        .marker
        .expect("appear effect: the target has no marker");
    let words = [
        marker_word(marker),
        flags.0 as u32,
        kind.0 as u32,
        float_word(size_scale),
    ];
    let hook: DeferredHook<W> = appear_effect_later::<W>;
    world.deferred_mut().push(hook, &words);
}

/// F13. Starts an appear effect at a target at once (the same four words as [`appear_effect`]).
///
/// # Panics
///
/// As [`appear_effect_later`], and if the target has no marker.
#[doc(alias = "chappearfx_entrypoint_2")]
pub fn appear_effect_now<W: AppearBounds>(
    world: &mut W,
    target: ActorIndex,
    flags: AppearFlags,
    kind: AppearKind,
    size_scale: f32,
) {
    let marker = world
        .actors()
        .get(target)
        .marker
        .expect("appear effect: the target has no marker");
    let words = [
        marker_word(marker),
        flags.0 as u32,
        kind.0 as u32,
        float_word(size_scale),
    ];
    appear_effect_later(world, &words);
}

/// F14. The deferred call of [`appear_effect`]: spawns the effect at the target and sizes it from the
/// target's model (its radius plus 20 times the size scale; the heights from the model's half heights;
/// the number of sparkles from the span), makes the data block, sets the header, the actor's scale from
/// the kind's row, and by the flags the sound, the music track, the link to the target and the fade-in
/// of the target.
///
/// # Panics
///
/// If the words are not the four of the start, the marker names no actor, the kind names no row of the
/// table ("appear effect kind outside the table"), or a size does not fit an `i32` (the console stops at
/// the conversion).
#[doc(alias = "chappearfx_entrypoint_3")]
pub fn appear_effect_later<W: AppearBounds>(world: &mut W, words: &[u32]) {
    let [marker, flags, kind, scale] = *words else {
        panic!("an appear effect start has four words, not {}", words.len());
    };
    let (flags, scale) = (AppearFlags(flags as i32), word_float(scale));
    let marker = word_marker(marker).expect("appear effect: the start names no target");
    let target = world.actor_of_marker(marker);
    let appear = world
        .spawn_at_target(APPEAR_FX.0, target)
        .expect("appear effect: the spawn failed");
    let radius = truncate_to_i32((world.actor_radius(target) + 20.0) * scale);
    let (half_top, half_bottom, target_scale) = half_heights(world.actors().get(target));
    let max_y = truncate_to_i32(max_f32(50.0, half_top * target_scale));
    let min_y = truncate_to_i32(min_f32(0.0, half_bottom * target_scale));
    let count = truncate_to_i32(remap_clamped(
        (max_y - min_y) as f32,
        0.0,
        500.0,
        15.0,
        40.0,
    ));
    world.create_appear_fx(appear, usize::try_from(count).unwrap_or(0));
    world.actors_mut().get_mut(appear).timer = LIFE_SECONDS;
    let fx = world.appear_fx(appear);
    fx.capacity = count as i16;
    fx.particles.clear();
    fx.cull_radius = radius.wrapping_add(400) as i16;
    fx.radius = radius as i16;
    fx.radius_again = radius as i16;
    fx.max_y = max_y as i16;
    fx.min_y = min_y as i16;
    fx.alpha = 255;
    fx.flags = flags.0 as u16;
    world.link_init(appear);
    world.appear_fx(appear).kind = kind as i16;
    let row = world
        .appear_row(kind_row(kind as i32))
        .expect("appear effect kind outside the table");
    world.set_actor_scale(appear, f32::from_bits(row.scale_bits));
    if flags.has(AppearFlags::SOUND) {
        let position = world.actors().get(appear).position;
        world.play_appear_sound(appear, &position, AppearSound);
    }
    if flags.has(AppearFlags::START_TRACK) {
        world.start_track_at(START_TRACK);
    }
    if flags.has(AppearFlags::LINK) {
        world.link_to(appear, target);
    }
    if flags.has(AppearFlags::FADE_TARGET) {
        world.fade_in(target);
    }
}

/// The index of a kind in the ROM table.
fn kind_row(kind: i32) -> usize {
    usize::try_from(kind)
        .ok()
        .filter(|&row| row < KINDS)
        .unwrap_or(usize::MAX)
}

/// The target's model's half heights and its scale: the top (+0x8A) and the bottom (+0x88) as floats.
fn half_heights(target: &Actor) -> (f32, f32, f32) {
    (
        f32::from(target.model_max_y),
        f32::from(target.model_min_y),
        target.scale,
    )
}
