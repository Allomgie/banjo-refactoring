use crate::world::World;
use bt_audio::sfx::ListenerMode;
use bt_audio::sfx::ReleasePolicy;
use bt_audio::sfx::SourceId;

/// `func_800DF350`. Rule: bool to i32.
pub(in crate::world) fn model_draw_result(world: &mut World) -> i32 {
    i32::from(world.render.draw_settings.visible())
}

/// `func_800C330C`. Rule: SourceId wraps u8; i32 to u8 as C converts (`as`); ReleasePolicy wraps u8.
pub(in crate::world) fn set_sound_release_policy(world: &mut World, source: u8, policy: i32) {
    world
        .audio
        .sources
        .set_policy(SourceId(source), ReleasePolicy(policy as u8));
}

/// `func_800C301C`. Rule: SourceId wraps u8.
pub(in crate::world) fn set_sound(world: &mut World, source: u8, sound: i32) {
    world.audio.sources.set_sound(SourceId(source), sound);
}

/// `func_800C37E0`. Rule: SourceId wraps u8.
pub(in crate::world) fn set_sound_pitch_wobble(
    world: &mut World,
    source: u8,
    low: f32,
    high: f32,
    step: f32,
) {
    world
        .audio
        .sources
        .set_pitch_wobble(SourceId(source), low, high, step);
}

/// `func_800C3A40`. Rule: SourceId wraps u8.
pub(in crate::world) fn start_sound_envelope(
    world: &mut World,
    source: u8,
    attack: f32,
    hold: f32,
    decay: f32,
) {
    world
        .audio
        .sources
        .start_envelope(SourceId(source), attack, hold, decay);
}

/// `func_800C3418`. Rule: SourceId wraps u8; ListenerMode wraps i32.
pub(in crate::world) fn set_sound_listener_mode(world: &mut World, source: u8, mode: i32) {
    world
        .audio
        .sources
        .set_listener_mode(SourceId(source), ListenerMode(mode));
}

/// `func_800C316C`. Rule: SourceId wraps u8.
pub(in crate::world) fn enable_sound_volume_envelope(
    world: &mut World,
    source: u8,
    minimum: i32,
    maximum: i32,
    drift: f32,
) {
    world
        .audio
        .sources
        .enable_envelope(SourceId(source), minimum, maximum, drift);
}
