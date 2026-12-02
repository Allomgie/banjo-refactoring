//! `subsystems::dialog::zoombox::voice`: the zoombox's portrait and voices (`overlays/gc/zoombox.c`, plan
//! `plans/4d/l3/zoombox.md` F37 to F40).
//!
//! A portrait owns up to five sound sources, one per voice point of its table row (or, for a jingle row, a
//! music track in slot 0); the blip of a typed character plays one of them. The order of the world calls and
//! of the random draws is behaviour (R-4.7).
//!
//! # Panics (glitch candidates)
//!
//! A portrait row with more than five voice points: "zoombox: N voice points, a box holds 5" (the original
//! writes beside the arrays of its sources); a speaker set without a marker: "zoombox: a speaker without a
//! marker" (the original reads through NULL).

use bt_audio::engine::cents_to_ratio;
use bt_audio::sfx::{ListenerMode, SourceId};
use bt_core::math::float::truncate_to_i32;

use super::frame::ZoomboxWorld;
use super::record::{VOICE_SLOTS, VoiceSlot, Zoombox, ZoomboxFlags, ZoomboxState};
use crate::actors::framework::markers::MarkerId;
use crate::subsystems::dialog::{Portrait, owner_matches};

/// The sound sources are given at priority 3.
const VOICE_PRIORITY: i32 = 3;
/// The reverb send of the two portraits that echo (`0x80` and `0xBB`).
const ECHO_REVERB: i32 = 0x40;
/// The volume range of a blip below its point's volume.
const VOLUME_DROP: i32 = 6000;

/// `func_80802B94_gczoombox`: loads the portrait's picture: its asset and the frame count of the picture;
/// the mouth starts at frame 0. No portrait leaves both 0.
#[doc(alias = "func_80802B94_gczoombox")]
pub(super) fn load_portrait<W: ZoomboxWorld>(
    world: &mut W,
    zoombox: &mut Zoombox,
    portrait: Portrait,
) {
    if portrait != Portrait::NONE {
        zoombox.portrait_asset = world.portrait_table().asset(portrait);
        zoombox.portrait_frames = world.portrait_frame_count(zoombox.portrait_asset);
        zoombox.mouth_frame = 0;
    } else {
        zoombox.portrait_asset = 0;
        zoombox.portrait_frames = 0;
    }
}

/// `func_808000C4_gczoombox`: lets the previous portrait go.
#[doc(alias = "func_808000C4_gczoombox")]
pub(super) fn release_previous_portrait(zoombox: &mut Zoombox) {
    zoombox.previous_portrait_asset = 0;
}

/// `func_808000DC_gczoombox`: lets the portrait and the previous one go.
#[doc(alias = "func_808000DC_gczoombox")]
pub(super) fn release_portrait(zoombox: &mut Zoombox) {
    zoombox.portrait_asset = 0;
    release_previous_portrait(zoombox);
}

/// `func_80800000_gczoombox`: stops the voices: the jingle's track, or every source made (they are freed).
#[doc(alias = "func_80800000_gczoombox")]
pub(super) fn stop_voices<W: ZoomboxWorld>(world: &mut W, zoombox: &mut Zoombox) {
    if zoombox.voices[0].pitch == -1.0 {
        let track = i32::from(zoombox.voices[0].source.0);
        if world.is_track_playing(track) {
            world.stop_track(track);
        }
    } else {
        for slot in 0..VOICE_SLOTS {
            let source = zoombox.voices[slot].source;
            if source != SourceId::NONE {
                world.release_source(source);
                zoombox.voice_count = zoombox.voice_count.wrapping_sub(1);
            }
        }
    }
    for slot in &mut zoombox.voices {
        slot.source = SourceId::NONE;
    }
}

/// `func_808008F4_gczoombox`: one voice source: the sound at priority 3, heard in the listener's own place, not
/// ducked, and with a reverb for two portraits.
#[doc(alias = "func_808008F4_gczoombox")]
fn make_voice_source<W: ZoomboxWorld>(world: &mut W, zoombox: &Zoombox, sound: i32) -> SourceId {
    let source = world.new_voice_source(sound, VOICE_PRIORITY);
    world.set_listener_mode(source, ListenerMode::UNAFFECTED);
    world.set_source_ducked(source, false);
    if zoombox.portrait.0 == 0x80 || zoombox.portrait.0 == 0xBB {
        world.set_source_reverb(source, ECHO_REVERB);
    }
    source
}

/// `func_80802BF4_gczoombox`: applies the falloff and reverb flags to every voice source made.
#[doc(alias = "func_80802BF4_gczoombox")]
pub(super) fn apply_voice_flags<W: ZoomboxWorld>(world: &mut W, zoombox: &Zoombox) {
    for slot in 0..usize::from(zoombox.voice_count) {
        let source = zoombox.voices[slot].source;
        if zoombox.flags.contains(ZoomboxFlags::VOICE_FALLOFF) {
            world.set_source_falloff(source, 0);
        }
        if zoombox.flags.contains(ZoomboxFlags::VOICE_REVERB) {
            world.set_source_effect(source, 1);
        }
    }
}

/// `func_80802C80_gczoombox`: makes the voices of the portrait: none for the silent voice mode; the jingle's
/// track in slot 0 when the first point is one; else one source for each point with a volume, and the slot of
/// the first voice drawn.
///
/// # Panics
///
/// "zoombox: N voice points, a box holds 5" for a row of more than five points.
#[doc(alias = "func_80802C80_gczoombox")]
pub(super) fn make_voices<W: ZoomboxWorld>(
    world: &mut W,
    zoombox: &mut Zoombox,
    portrait: Portrait,
) {
    zoombox.voice_count = 0;
    zoombox.voices = [VoiceSlot::default(); VOICE_SLOTS];
    if zoombox.voice_mode != super::VoiceMode::SILENT {
        let first = world.portrait_table().voice_point(portrait, 0);
        zoombox.voices[0].volume = first.volume;
        zoombox.voices[0].pitch = first.pitch;
        if first.pitch == -1.0 {
            zoombox.voices[0].source = SourceId(first.sound as u8);
        } else {
            let points = usize::from(world.portrait_table().voice_count(portrait));
            assert!(
                points <= VOICE_SLOTS,
                "zoombox: {points} voice points, a box holds 5"
            );
            for index in 0..points {
                let point = world.portrait_table().voice_point(portrait, index);
                zoombox.voices[index].volume = point.volume;
                zoombox.voices[index].pitch = point.pitch;
                if point.volume != 0 {
                    zoombox.voices[index].source =
                        make_voice_source(world, zoombox, i32::from(point.sound));
                    zoombox.voice_count += 1;
                }
            }
            zoombox.last_voice =
                world.random_secondary_int(0, i32::from(zoombox.voice_count)) as u8;
        }
    }
    apply_voice_flags(world, zoombox);
}

/// `func_808009E4_gczoombox`: the blip of a typed character: the jingle's track (started unless it plays), or
/// a voice drawn again while it is the last one or has no volume; its pitch is drawn from a range, its volume
/// below the point's. A portrait that is the speaker's takes the marker's position and the expression's
/// offset first (the position is not used afterwards).
#[doc(alias = "func_808009E4_gczoombox")]
pub(super) fn voice_blip<W: ZoomboxWorld>(world: &mut W, zoombox: &mut Zoombox) {
    if zoombox.voice_count == 0 || !zoombox.flags.contains(ZoomboxFlags::SOUNDS) {
        return;
    }
    if zoombox.voices[0].pitch == -1.0 {
        let track = i32::from(zoombox.voices[0].source.0);
        if !world.is_track_playing(track) {
            world.start_track_if_free(track);
        }
        return;
    }
    let count = usize::from(zoombox.voice_count);
    for slot in 0..count {
        let source = zoombox.voices[slot].source;
        if world.is_source_playing(source) {
            world.stop_source(source);
        }
    }
    let mut voice = 0;
    if count != 1 {
        loop {
            voice = world.random_secondary_int(0, count as i32) as usize;
            if !(voice == usize::from(zoombox.last_voice) || zoombox.voices[voice].volume == 0) {
                break;
            }
        }
    }
    zoombox.last_voice = voice as u8;
    let source = zoombox.voices[voice].source;
    let volume = i32::from(zoombox.voices[voice].volume);
    let base_pitch = zoombox.voices[voice].pitch;
    if base_pitch < -1.0 {
        let mut low;
        loop {
            low = world.random_secondary_int(-12, 0) as f32;
            if ![-11.0, -9.0, -7.0, -6.0, -4.0, -2.0, -1.0].contains(&low) {
                break;
            }
        }
        if base_pitch < -2.0 {
            low -= base_pitch - -2.0;
        }
        world.set_source_pitch(source, cents_to_ratio(truncate_to_i32(low * 100.0)));
    } else {
        let mut low = if base_pitch - 0.2 < 0.1 {
            0.1
        } else {
            base_pitch - 0.2
        };
        low = if low >= 2.0 { 1.99 } else { low };
        let mut high = if base_pitch - 0.0 < 2.0 {
            base_pitch - 0.0
        } else {
            2.0
        };
        high = if 0.1 < high { high } else { 0.1 };
        let pitch = world.random_secondary_float(low, high);
        world.set_source_pitch(source, pitch);
    }
    if zoombox.portrait == zoombox.speaker_portrait {
        let still_there = match zoombox.speaker {
            Some(speaker) => owner_matches(world, speaker, zoombox.speaker_id),
            None if zoombox.speaker_id == -1 => false,
            None => panic!("zoombox: a speaker without a marker"),
        };
        if still_there {
            let speaker = zoombox.speaker.expect("checked above");
            zoombox.speaker_position = world.marker_position(speaker);
            let offset = world.speaker_expression_offset(zoombox.portrait);
            let raised = truncate_to_i32(f32::from(zoombox.speaker_position.y) + offset);
            zoombox.speaker_position.y = raised as i16;
        }
    }
    let low = (volume - VOLUME_DROP).max(0);
    let high = volume.max(0);
    let drawn = world.random_secondary_int(low, high);
    world.set_source_volume(source, drawn as u32);
    world.play_source(source);
    world.dialog_mut().set_speaker(zoombox.portrait.0);
    world.dialog_mut().start_line(voice as i32);
}

/// `gczoombox_entrypoint_24`: whether the voices fall off with the distance; applied to the sources made.
#[doc(alias = "gczoombox_entrypoint_24")]
pub fn set_zoombox_voice_falloff<W: ZoomboxWorld>(world: &mut W, zoombox: &mut Zoombox, on: bool) {
    zoombox.flags.set(ZoomboxFlags::VOICE_FALLOFF, on);
    apply_voice_flags(world, zoombox);
}

/// `gczoombox_entrypoint_25`: whether the voices have a reverb; applied to the sources made.
#[doc(alias = "gczoombox_entrypoint_25")]
pub fn set_zoombox_voice_reverb<W: ZoomboxWorld>(world: &mut W, zoombox: &mut Zoombox, on: bool) {
    zoombox.flags.set(ZoomboxFlags::VOICE_REVERB, on);
    apply_voice_flags(world, zoombox);
}

/// `gczoombox_entrypoint_35`: the speaker: its marker, portrait and id, and the marker's position now.
///
/// # Panics
///
/// "zoombox: a speaker without a marker" for none (the original reads through NULL).
#[doc(alias = "gczoombox_entrypoint_35")]
pub fn set_zoombox_speaker<W: ZoomboxWorld>(
    world: &mut W,
    zoombox: &mut Zoombox,
    speaker: Option<MarkerId>,
    portrait: Portrait,
    speaker_id: i32,
) {
    zoombox.speaker = speaker;
    zoombox.speaker_portrait = portrait;
    zoombox.speaker_id = speaker_id;
    let marker = speaker.expect("zoombox: a speaker without a marker");
    zoombox.speaker_position = world.marker_position(marker);
}

/// `gczoombox_entrypoint_36`: another portrait at once (the previous one is let go and the crossfade is
/// off); nothing for the same portrait.
#[doc(alias = "gczoombox_entrypoint_36")]
pub fn replace_zoombox_portrait<W: ZoomboxWorld>(
    world: &mut W,
    zoombox: &mut Zoombox,
    portrait: Portrait,
) {
    if portrait != zoombox.portrait {
        zoombox.portrait_asset = 0;
        release_previous_portrait(zoombox);
        load_portrait(world, zoombox, portrait);
        zoombox.portrait_offset = world.portrait_table().offset(portrait);
        stop_voices(world, zoombox);
        make_voices(world, zoombox, portrait);
        zoombox.flags.set(ZoomboxFlags::CROSSFADE, false);
        zoombox.portrait = portrait;
        zoombox.flags.set(ZoomboxFlags::TWO_PORTRAITS, false);
        zoombox.crossfade = 1.0;
    }
}

/// `gczoombox_entrypoint_37`: another portrait, crossfaded when the box is shown; `false` for the same
/// portrait or a box that is typing, waiting or opening (only a closed, finished, new or sliding-out box
/// takes one).
#[doc(alias = "gczoombox_entrypoint_37")]
pub fn set_zoombox_portrait<W: ZoomboxWorld>(
    world: &mut W,
    zoombox: &mut Zoombox,
    portrait: Portrait,
) -> bool {
    if portrait == zoombox.portrait
        || !matches!(
            zoombox.state,
            ZoomboxState::Closing
                | ZoomboxState::PageDone
                | ZoomboxState::Created
                | ZoomboxState::SlidingOut
        )
    {
        return false;
    }
    if matches!(
        zoombox.state,
        ZoomboxState::Created | ZoomboxState::SlidingOut
    ) {
        replace_zoombox_portrait(world, zoombox, portrait);
    } else {
        zoombox.previous_portrait_asset = 0;
        if zoombox.portrait_asset != 0 {
            zoombox.previous_portrait_asset = zoombox.portrait_asset;
        }
        zoombox.previous_portrait_offset = zoombox.portrait_offset;
        load_portrait(world, zoombox, portrait);
        zoombox.portrait_offset = world.portrait_table().offset(portrait);
        stop_voices(world, zoombox);
        make_voices(world, zoombox, portrait);
        zoombox.portrait = portrait;
        zoombox.crossfade = 1.0;
        zoombox.flags.set(ZoomboxFlags::CROSSFADE, true);
        zoombox.flags.set(ZoomboxFlags::TWO_PORTRAITS, true);
    }
    true
}
