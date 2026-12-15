//! `subsystems::effects::footsteps` (TU `fx/step.c`, wave 4d, unit `l5/footsteps`): the footstep sounds of a walker. The record
//! ([`StepSounds`], 0x28 bytes on the original's heap) holds two sound sources used foot by foot, the ground's collision flags and
//! the water's level, the position, a switch and two hooks of the holder. A step finds the surface (water when the water is less
//! than 60 above the feet, else the surface type of the ground's flags), plays a sound from one of two tables (ROM content, read by
//! symbol), turns the foot over and calls one of the two hooks with the surface.
//!
//! | Original | Rust |
//! |---|---|
//! | `func_80800000_fxstep` | [`StepSounds::surface`] |
//! | `func_80800078_fxstep` | [`play_single`] |
//! | `func_8080012C_fxstep` | [`play_paired`] |
//! | `func_80800210_fxstep` | [`play_paired_on`] |
//! | `func_808002B4_fxstep` | [`play_single_on`] |
//! | `func_80800344_fxstep` | [`step_first`] |
//! | `func_808003B4_fxstep` | [`step_second`] |
//! | `fxstep_entrypoint_0` | [`free_step_sounds`] |
//! | `fxstep_entrypoint_1` | [`new_step_sounds`] |
//! | `fxstep_entrypoint_2`, `_3`, `_4`, `_5`, `_7` | [`StepSounds::set_foot`], [`set_enabled`](StepSounds::set_enabled), [`set_on_splash`](StepSounds::set_on_splash), [`set_ground`](StepSounds::set_ground), [`set_on_step`](StepSounds::set_on_step) |
//! | `fxstep_entrypoint_6` | [`StepSounds::set_position`] |
//! | `fxstep_entrypoint_8` | [`play_step`] |
//! | `fxstep_entrypoint_9` | [`play_plain_step`] |
//! | `fxstep_entrypoint_10` | [`play_step_on`] |
//! | `fxstep_entrypoint_11` | [`play_step_variant`] |
//! | `fxstep_entrypoint_12` | [`play_plain_step_variant`] |
//! | `fxstep_entrypoint_13` | [`play_step_on_if_enabled`] |
//! | `fxstep_entrypoint_14` | [`play_surface_sound_once`] |
//! | `fxstep_entrypoint_15` | [`step_sound_for`] |
//!
//! The steps are free functions over the narrow [`StepServices`] (one method per original callee); the `EffectsWorld` methods of the
//! root forward to them with the record. The two tables (paired: a sound and a pitch per foot; single) are ROM content: the world
//! hands them out as rows ([`StepServices::paired_step_rows`], [`StepServices::single_step_rows`]), and a search stops at the row
//! whose surface is 0, as the original's does.
//!
//! # Equivalence decisions
//!
//! - **`foot` and `enabled` keep their byte as it comes** (O1): the setters store the low byte of their argument; a step tests
//!   them against 0, and turning the foot over is `^ 1`, so a raw 2 stays 3 and so on.
//! - **The volume is the row's volume times the scale, converted** with [`truncate_to_i32`] before any store (the conversion's stop
//!   lies before the step's first call) and handed on as the unsigned word the sound service takes.
//! - **The hooks get the record** the step was called with, the surface and the hook's argument; both hooks of a record are run
//!   after the sound, also when the sound found no row.
//! - **`func_80800000_fxstep`'s second argument** (the ground again) is the surface lookup's second register, which the callee
//!   ignores: the service takes the flags only.
//! - **`fxstep_entrypoint_10` has no `return`** (declared `int`): nothing reads its value, so the port returns nothing.

use bt_audio::sfx::footsteps::FootstepSound;
use bt_audio::sfx::{ListenerMode, SourceId};
use bt_core::math::float::truncate_to_i32;
use bt_core::math::vec3::Vec3;

/// The release policy of a record's sources (the bits `func_800C330C` takes).
const RECORD_POLICY: i32 = 3;

/// The release policy of a one-shot source.
const ONE_SHOT_POLICY: i32 = 1;

/// The water is a step surface when its level is above the feet by more than 0 and less than this.
const WATER_BAND: f32 = 60.0;

/// The pitch's jitter of a one-shot sound and of an answer: plus or minus this.
const JITTER: f32 = 0.05;

/// T23. The footstep sounds of one walker (the record of `fx/step`, 0x28 bytes, boxed). Owner: group L5 (wave 4c's K0-D declared
/// it as a stand-in in `actors::player::effects::footsteps`, which re-exports it). Held by the player's `Footsteps<W>` block (4c
/// group 5; P2-94). Generic over the world: it stores two functions of the holder (R-hook).
pub struct StepSounds<W> {
    /// +0x00: the ground's collision flags, 0 for none.
    pub ground: i32,
    /// +0x04: where the walker stands.
    pub position: Vec3,
    /// +0x10: the water's level.
    pub water_level: f32,
    /// +0x14: the first hook (set by entry 7, run by [`step_first`]).
    pub on_step: Option<StepHook<W>>,
    /// +0x18: the first hook's argument.
    pub on_step_argument: i32,
    /// +0x1C: the second hook (entry 4, run by [`step_second`]).
    pub on_splash: Option<StepHook<W>>,
    /// +0x20: the second hook's argument.
    pub on_splash_argument: i32,
    /// +0x24, +0x25: the two sound sources, the first for the first foot.
    pub sources: [SourceId; 2],
    /// +0x26: the foot (not 0: the first foot) \[O1\].
    pub foot: u8,
    /// +0x27: the switch that lets the steps play \[O1\].
    pub enabled: u8,
}

impl<W> Default for StepSounds<W> {
    /// An empty record: no ground, the origin, no hooks, no sources, the first foot off and the switch off (the allocating entry
    /// sets the switch; [`new_step_sounds`] is the record of a walker).
    fn default() -> Self {
        StepSounds {
            ground: 0,
            position: Vec3::ZERO,
            water_level: 0.0,
            on_step: None,
            on_step_argument: 0,
            on_splash: None,
            on_splash_argument: 0,
            sources: [SourceId::NONE; 2],
            foot: 0,
            enabled: 0,
        }
    }
}

/// The record's hook (T23's hook): the world, the record, the surface, the hook's argument (the slot).
pub type StepHook<W> = fn(&mut W, &mut StepSounds<W>, StepSurface, i32);

/// The surface a step lands on \[O2\]: 0 for none, 4 for water, any other value a surface type of the collision.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StepSurface(pub i32);

impl StepSurface {
    /// No surface (no ground, or flags without a material).
    pub const NONE: Self = Self(0);
    /// Water: the water's level is just above the feet.
    pub const WATER: Self = Self(4);
}

/// A row of the paired table (`D_80800830_fxstep`, ROM content, 0x18 bytes; the last row has surface 0): the surface, one sound
/// and one pitch per foot, the pitch range and the volume.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PairedStepRow {
    /// +0x00: the surface; 0 ends the table.
    pub surface: i16,
    /// +0x02, +0x04: the sound of the first and of the second foot.
    pub sounds: [i16; 2],
    /// +0x08, +0x0C: the pitch of the first and of the second foot.
    pub pitches: [f32; 2],
    /// +0x10: the pitch range.
    pub pitch_range: f32,
    /// +0x14: the volume.
    pub volume: i16,
}

/// A row of the single table (`D_80800AA0_fxstep`, ROM content, 0x10 bytes; the last row has surface 0): the surface, a sound, a
/// pitch, the pitch range and the volume.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SingleStepRow {
    /// +0x00: the surface; 0 ends the table.
    pub surface: i16,
    /// +0x02: the sound.
    pub sound: i16,
    /// +0x04: the pitch.
    pub pitch: f32,
    /// +0x08: the pitch range.
    pub pitch_range: f32,
    /// +0x0C: the volume.
    pub volume: i16,
}

/// What the footsteps ask of the rest of the game, one method per original callee that the oracle replaces by a stub (R-reach).
pub trait StepServices: Sized {
    /// `func_800C2E04`: takes a sound source.
    fn allocate_source(&mut self) -> SourceId;
    /// `func_800C330C`: sets a source's release policy (the bits).
    fn set_source_release_policy(&mut self, source: SourceId, policy: i32);
    /// `func_800C3418`: sets how a source is heard by the listener.
    fn set_listener_mode(&mut self, source: SourceId, mode: ListenerMode);
    /// `func_800C2FDC`: finishes a source.
    fn finish_source(&mut self, source: SourceId);
    /// `func_800C35E8`: sets a source's position.
    fn set_source_position(&mut self, source: SourceId, position: &Vec3);
    /// `func_800C301C`: sets a source's sound.
    fn set_source_sound(&mut self, source: SourceId, sound: i32);
    /// `func_800C31DC`: sets a source's pitch.
    fn set_source_pitch(&mut self, source: SourceId, pitch: f32);
    /// `func_800C3058`: sets a source's volume (the unsigned word the service takes).
    fn set_source_volume(&mut self, source: SourceId, volume: u32);
    /// `func_800C3584`: sets the distances of full volume and silence.
    fn set_source_range(&mut self, source: SourceId, near: f32, far: f32);
    /// `func_800C3BDC`: plays a source.
    fn play_source(&mut self, source: SourceId);
    /// `func_800C84B0`: the surface type of collision flags.
    fn surface_of_flags(&mut self, flags: i32) -> i32;
    /// `func_800DC178`: a float between two bounds from the primary stream.
    fn next_float_in(&mut self, low: f32, high: f32) -> f32;
    /// `D_80800830_fxstep` (ROM content): the paired table's rows, ending with the row of surface 0.
    fn paired_step_rows(&self) -> &[PairedStepRow];
    /// `D_80800AA0_fxstep` (ROM content): the single table's rows, ending with the row of surface 0.
    fn single_step_rows(&self) -> &[SingleStepRow];
}

impl<W> StepSounds<W> {
    /// F1. `func_80800000_fxstep`: the surface under the walker: water when the water's level is above the feet by more than 0 and
    /// less than 60, else none for no ground, else the surface type of the ground's flags.
    #[doc(alias = "func_80800000_fxstep")]
    pub fn surface<S: StepServices>(&self, world: &mut S) -> StepSurface {
        let depth = self.water_level - self.position.y;
        if depth > 0.0 && depth < WATER_BAND {
            return StepSurface::WATER;
        }
        if self.ground == 0 {
            return StepSurface::NONE;
        }
        StepSurface(world.surface_of_flags(self.ground))
    }

    /// F10 (`fxstep_entrypoint_2`). Sets the foot: the argument's low byte as it comes.
    #[doc(alias = "fxstep_entrypoint_2")]
    pub fn set_foot(&mut self, foot: u32) {
        self.foot = foot as u8;
    }

    /// F10 (`fxstep_entrypoint_3`). Sets the switch: the argument's low byte as it comes.
    #[doc(alias = "fxstep_entrypoint_3")]
    pub fn set_enabled(&mut self, enabled: i32) {
        self.enabled = enabled as u8;
    }

    /// F10 (`fxstep_entrypoint_4`). Sets the second hook and its argument (the argument is stored also without a hook).
    #[doc(alias = "fxstep_entrypoint_4")]
    pub fn set_on_splash(&mut self, hook: Option<StepHook<W>>, argument: i32) {
        self.on_splash = hook;
        self.on_splash_argument = argument;
    }

    /// F10 (`fxstep_entrypoint_5`). Sets the ground's flags and the water's level.
    #[doc(alias = "fxstep_entrypoint_5")]
    pub fn set_ground(&mut self, ground: i32, water_level: f32) {
        self.ground = ground;
        self.water_level = water_level;
    }

    /// F10 (`fxstep_entrypoint_7`). Sets the first hook and its argument (the argument is stored also without a hook).
    #[doc(alias = "fxstep_entrypoint_7")]
    pub fn set_on_step(&mut self, hook: Option<StepHook<W>>, argument: i32) {
        self.on_step = hook;
        self.on_step_argument = argument;
    }

    /// F11. `fxstep_entrypoint_6`: sets the position.
    #[doc(alias = "fxstep_entrypoint_6")]
    pub fn set_position(&mut self, position: &Vec3) {
        self.position = *position;
    }

    /// Whether the steps play (the switch is not 0).
    fn is_enabled(&self) -> bool {
        self.enabled != 0
    }

    /// Whether the next step is the first foot's (the foot is not 0).
    fn is_first_foot(&self) -> bool {
        self.foot != 0
    }
}

/// F2. `func_80800078_fxstep`: plays one sound on the foot's source with a pitch in `pitch` plus or minus half the range (one
/// draw, before anything else), then turns the foot over. The first foot uses the first source.
#[doc(alias = "func_80800078_fxstep")]
pub fn play_single<W: StepServices>(
    world: &mut W,
    sounds: &mut StepSounds<W>,
    sound: i32,
    pitch: f32,
    pitch_range: f32,
    volume: i32,
) {
    let half_range = pitch_range * 0.5;
    let jittered = world.next_float_in(pitch - half_range, pitch + half_range);
    let source = sounds.sources[usize::from(!sounds.is_first_foot())];
    play_on_source(world, sounds, source, sound, jittered, volume);
}

/// F3. `func_8080012C_fxstep`: plays the row's sound and pitch of the foot (the offset added to the pitches) with a pitch in the
/// pitch plus or minus half the range (one draw, before anything else), then turns the foot over.
#[doc(alias = "func_8080012C_fxstep")]
pub fn play_paired<W: StepServices>(
    world: &mut W,
    sounds: &mut StepSounds<W>,
    row: &PairedStepRow,
    pitch_offset: f32,
    volume: i32,
) {
    let first = sounds.is_first_foot();
    let pitch = if first {
        row.pitches[0] + pitch_offset
    } else {
        row.pitches[1] + pitch_offset
    };
    let half_range = row.pitch_range * 0.5;
    let jittered = world.next_float_in(pitch - half_range, pitch + half_range);
    let sound = if first { row.sounds[0] } else { row.sounds[1] };
    let source = sounds.sources[usize::from(!first)];
    play_on_source(world, sounds, source, i32::from(sound), jittered, volume);
}

/// The five calls both plays share, in the original's order, and the foot's turn.
fn play_on_source<W: StepServices>(
    world: &mut W,
    sounds: &mut StepSounds<W>,
    source: SourceId,
    sound: i32,
    pitch: f32,
    volume: i32,
) {
    world.set_source_position(source, &sounds.position);
    world.set_source_sound(source, sound);
    world.set_source_pitch(source, pitch);
    world.set_source_volume(source, volume as u32);
    world.play_source(source);
    sounds.foot ^= 1;
}

/// The row of the paired table for a surface: the search stops at the row of surface 0.
fn paired_row<W: StepServices>(world: &W, surface: StepSurface) -> Option<PairedStepRow> {
    world
        .paired_step_rows()
        .iter()
        .take_while(|row| row.surface != 0)
        .find(|row| i32::from(row.surface) == surface.0)
        .copied()
}

/// The row of the single table for a surface: the search stops at the row of surface 0.
fn single_row<W: StepServices>(world: &W, surface: StepSurface) -> Option<SingleStepRow> {
    world
        .single_step_rows()
        .iter()
        .take_while(|row| row.surface != 0)
        .find(|row| i32::from(row.surface) == surface.0)
        .copied()
}

/// F4. `func_80800210_fxstep`: plays the paired table's row of the surface (the volume is the row's times the scale, converted
/// before any store); whether the table had a row.
///
/// # Panics
///
/// With a message that starts with [`bt_core::math::float::FLOAT_TRAP`] where the volume does not fit.
#[doc(alias = "func_80800210_fxstep")]
pub fn play_paired_on<W: StepServices>(
    world: &mut W,
    sounds: &mut StepSounds<W>,
    pitch_offset: f32,
    volume_scale: f32,
    surface: StepSurface,
) -> bool {
    let Some(row) = paired_row(world, surface) else {
        return false;
    };
    let volume = truncate_to_i32(f32::from(row.volume) * volume_scale);
    play_paired(world, sounds, &row, pitch_offset, volume);
    true
}

/// F5. `func_808002B4_fxstep`: plays the single table's row of the surface (as [`play_paired_on`]); whether the table had a row.
///
/// # Panics
///
/// As [`play_paired_on`].
#[doc(alias = "func_808002B4_fxstep")]
pub fn play_single_on<W: StepServices>(
    world: &mut W,
    sounds: &mut StepSounds<W>,
    pitch_offset: f32,
    volume_scale: f32,
    surface: StepSurface,
) -> bool {
    let Some(row) = single_row(world, surface) else {
        return false;
    };
    let volume = truncate_to_i32(f32::from(row.volume) * volume_scale);
    play_single(
        world,
        sounds,
        i32::from(row.sound),
        row.pitch + pitch_offset,
        row.pitch_range,
        volume,
    );
    true
}

/// F6. `func_80800344_fxstep`: finds the surface; with `play` plays it from the paired table; then runs the first hook, if there is
/// one, with the record, the surface and the hook's argument.
///
/// # Panics
///
/// As [`play_paired_on`].
#[doc(alias = "func_80800344_fxstep")]
pub fn step_first<W: StepServices>(
    world: &mut W,
    sounds: &mut StepSounds<W>,
    pitch_offset: f32,
    volume_scale: f32,
    play: bool,
) {
    let surface = sounds.surface(world);
    if play {
        play_paired_on(world, sounds, pitch_offset, volume_scale, surface);
    }
    if let Some(hook) = sounds.on_step {
        let argument = sounds.on_step_argument;
        hook(world, sounds, surface, argument);
    }
}

/// F7. `func_808003B4_fxstep`: as [`step_first`] with the single table and the second hook.
///
/// # Panics
///
/// As [`play_paired_on`].
#[doc(alias = "func_808003B4_fxstep")]
pub fn step_second<W: StepServices>(
    world: &mut W,
    sounds: &mut StepSounds<W>,
    pitch_offset: f32,
    volume_scale: f32,
    play: bool,
) {
    let surface = sounds.surface(world);
    if play {
        play_single_on(world, sounds, pitch_offset, volume_scale, surface);
    }
    if let Some(hook) = sounds.on_splash {
        let argument = sounds.on_splash_argument;
        hook(world, sounds, surface, argument);
    }
}

/// F8. `fxstep_entrypoint_0`: finishes the two sources and drops the record.
#[doc(alias = "fxstep_entrypoint_0")]
pub fn free_step_sounds<W: StepServices>(world: &mut W, sounds: Box<StepSounds<W>>) {
    world.finish_source(sounds.sources[0]);
    world.finish_source(sounds.sources[1]);
    drop(sounds);
}

/// F9. `fxstep_entrypoint_1`: a new record: the first foot off, the switch on, two sources (each with the record's release policy
/// and the listener mode 0), the position at the origin, no hooks and no ground.
#[doc(alias = "fxstep_entrypoint_1")]
pub fn new_step_sounds<W: StepServices>(world: &mut W) -> Box<StepSounds<W>> {
    let mut sources = [SourceId::NONE; 2];
    for source in &mut sources {
        *source = world.allocate_source();
        world.set_source_release_policy(*source, RECORD_POLICY);
        world.set_listener_mode(*source, ListenerMode::UNAFFECTED);
    }
    let mut sounds = Box::new(StepSounds {
        ground: 0,
        position: Vec3::ZERO,
        water_level: 0.0,
        on_step: None,
        on_step_argument: 0,
        on_splash: None,
        on_splash_argument: 0,
        sources,
        foot: 0,
        enabled: 1,
    });
    sounds.set_on_splash(None, 0);
    sounds.set_ground(0, 0.0);
    sounds.set_on_step(None, 0);
    sounds
}

/// F12. `fxstep_entrypoint_8`: a step of the single table and the second hook, played when the switch is on.
///
/// # Panics
///
/// As [`play_paired_on`].
#[doc(alias = "fxstep_entrypoint_8")]
pub fn play_step<W: StepServices>(
    world: &mut W,
    sounds: &mut StepSounds<W>,
    pitch_offset: f32,
    volume_scale: f32,
) {
    let play = sounds.is_enabled();
    step_second(world, sounds, pitch_offset, volume_scale, play);
}

/// F13. `fxstep_entrypoint_9`: the second hook only, no sound.
#[doc(alias = "fxstep_entrypoint_9")]
pub fn play_plain_step<W: StepServices>(world: &mut W, sounds: &mut StepSounds<W>) {
    step_second(world, sounds, 0.0, 1.0, false);
}

/// F14. `fxstep_entrypoint_10`: a step of the single table on a given surface, no offset, full volume.
///
/// # Panics
///
/// As [`play_paired_on`].
#[doc(alias = "fxstep_entrypoint_10")]
pub fn play_step_on<W: StepServices>(
    world: &mut W,
    sounds: &mut StepSounds<W>,
    surface: StepSurface,
) {
    play_single_on(world, sounds, 0.0, 1.0, surface);
}

/// F15. `fxstep_entrypoint_11`: a step of the paired table and the first hook, played when the switch is on.
///
/// # Panics
///
/// As [`play_paired_on`].
#[doc(alias = "fxstep_entrypoint_11")]
pub fn play_step_variant<W: StepServices>(
    world: &mut W,
    sounds: &mut StepSounds<W>,
    pitch_offset: f32,
    volume_scale: f32,
) {
    let play = sounds.is_enabled();
    step_first(world, sounds, pitch_offset, volume_scale, play);
}

/// F16. `fxstep_entrypoint_12`: the first hook only, no sound.
#[doc(alias = "fxstep_entrypoint_12")]
pub fn play_plain_step_variant<W: StepServices>(world: &mut W, sounds: &mut StepSounds<W>) {
    step_first(world, sounds, 0.0, 1.0, false);
}

/// F17. `fxstep_entrypoint_13`: a step of the paired table on a given surface, no offset, full volume, when the switch is on.
///
/// # Panics
///
/// As [`play_paired_on`].
#[doc(alias = "fxstep_entrypoint_13")]
pub fn play_step_on_if_enabled<W: StepServices>(
    world: &mut W,
    sounds: &mut StepSounds<W>,
    surface: StepSurface,
) {
    if sounds.is_enabled() {
        play_paired_on(world, sounds, 0.0, 1.0, surface);
    }
}

/// F18. `fxstep_entrypoint_14` (no caller in the game): plays a surface's sound once at a position on a new source of the one-shot
/// policy, with a second draw of jitter on the pitch, and the two ranges as the source's distances.
#[doc(alias = "fxstep_entrypoint_14")]
pub fn play_surface_sound_once<W: StepServices>(
    world: &mut W,
    surface: StepSurface,
    variant: bool,
    position: &Vec3,
    range_min: i32,
    range_max: i32,
) {
    let Some(found) = step_sound_for(world, surface, variant) else {
        return;
    };
    let source = world.allocate_source();
    world.set_source_release_policy(source, ONE_SHOT_POLICY);
    world.set_source_position(source, position);
    world.set_source_sound(source, found.sound);
    let jitter = world.next_float_in(-JITTER, JITTER);
    world.set_source_pitch(source, jitter + found.pitch);
    world.set_source_volume(source, found.volume as u32);
    world.set_source_range(source, range_min as f32, range_max as f32);
    world.play_source(source);
}

/// F19. `fxstep_entrypoint_15`: the sound, volume and pitch the paired table has for a surface: by `variant` the first sound and
/// the low pitch or the second sound and the high pitch, plus a draw of jitter; `None` for a surface the table lacks.
#[doc(alias = "fxstep_entrypoint_15")]
pub fn step_sound_for<W: StepServices>(
    world: &mut W,
    surface: StepSurface,
    variant: bool,
) -> Option<FootstepSound> {
    let row = paired_row(world, surface)?;
    let (sound, mut pitch) = if variant {
        (row.sounds[0], row.pitches[0])
    } else {
        (row.sounds[1], row.pitches[1])
    };
    pitch += world.next_float_in(-JITTER, JITTER);
    Some(FootstepSound {
        sound: i32::from(sound),
        volume: i32::from(row.volume),
        pitch,
    })
}

#[cfg(test)]
mod tests;
