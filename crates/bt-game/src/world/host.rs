//! The platform side of the world (`bt_game::world::host`): the calls the
//! game makes into the device, which [`World`] hands to its host.
//!
//! The host is B-4's driver in the game and [`QuietHost`] in tests. The
//! frame's real-time count is the frame's input, not the host's answer
//! (Q-6-15, C4): [`World`] reads it from [`FrameInput`](super::FrameInput).

use super::World;
use crate::session::PlatformWorld;
use bt_audio::engine::{ClientId, Synthesizer, VoiceConfig, VoiceId, VoiceStart};
use bt_game_core::actors::framework::world::PlatformWorld as FrameworkPlatformWorld;

/// The device behind the world: the platform's calls ([`PlatformWorld`]) and the
/// synthesizer the sound players drive ([`Synthesizer`]; Q-6W-8: a device's trait is
/// the host's). A narrow trait of its own, so that `PlatformWorld` keeps the calls of
/// the session only; every host that implements both is a `Device`.
pub trait Device: PlatformWorld + Synthesizer {}

impl<T: PlatformWorld + Synthesizer> Device for T {}

/// The host that does nothing and answers the quiet value to every call: no
/// device, a genuine cartridge, no debugger. For adapters and tests.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct QuietHost;

impl FrameworkPlatformWorld for QuietHost {
    fn wait_for_graphics(&mut self) {}

    fn note_map_loaded(&mut self) {}
}

impl PlatformWorld for QuietHost {
    fn record_memory_size(&mut self) {}

    fn start_copy_protection(&mut self) {}

    fn start_video(&mut self) {}

    fn allocate_framebuffers(&mut self) {}

    fn allocate_depth_buffer(&mut self) {}

    fn start_scheduler(&mut self) {}

    fn place_code_end(&mut self) {}

    fn start_controllers(&mut self) {}

    fn start_controller_paks(&mut self) {}

    fn start_audio(&mut self) {}

    fn clear_framebuffers(&mut self) {}

    fn release_frame_sync(&mut self) {}

    fn service_copy_protection(&mut self) {}

    fn crash_debugger_pending(&mut self) -> bool {
        false
    }

    fn step_crash_debugger(&mut self) {}

    fn copy_protection_byte(&mut self) -> u8 {
        0
    }

    fn real_time_count(&mut self) -> u32 {
        0
    }
}

/// The synthesizer without a sound device: no client, no voice, nothing left to play.
impl Synthesizer for QuietHost {
    fn add_client(&mut self) -> ClientId {
        ClientId(0)
    }

    fn fx_bus_count(&self) -> i32 {
        0
    }

    fn allocate_voice(&mut self, _voice: VoiceId, _config: VoiceConfig) -> bool {
        false
    }

    fn start_voice(&mut self, _voice: VoiceId, _start: VoiceStart) {}

    fn set_volume(&mut self, _voice: VoiceId, _volume: i16, _ramp_time: i32) {}

    fn set_pan(&mut self, _voice: VoiceId, _pan: u8) {}

    fn set_pitch(&mut self, _voice: VoiceId, _ratio: f32) {}

    fn set_fx_mix(&mut self, _voice: VoiceId, _mix: u8) {}

    fn set_fx_bus(&mut self, _voice: VoiceId, _bus: i16) {}

    fn stop_voice(&mut self, _voice: VoiceId) {}

    fn free_voice(&mut self, _voice: VoiceId) {}

    fn set_priority(&mut self, _voice: VoiceId, _priority: i16) {}

    fn set_filter_enabled(&mut self, _voice: VoiceId, _enabled: u8) {}

    fn set_filter_frequency(&mut self, _voice: VoiceId, _frequency: f32) {}

    fn set_delay(&mut self, _voice: VoiceId, _delay: u8) {}

    fn set_fx_parameter(&mut self, _bus: u8, _parameter: i16, _value: i32) {}

    fn set_fx_filter_parameter(&mut self, _bus: u8, _parameter: u8, _value: i32) {}

    fn samples_left(&self, _client: ClientId) -> i32 {
        0
    }
}

impl FrameworkPlatformWorld for World {
    fn wait_for_graphics(&mut self) {
        self.host.wait_for_graphics();
    }

    fn note_map_loaded(&mut self) {
        self.host.note_map_loaded();
    }
}

impl PlatformWorld for World {
    fn record_memory_size(&mut self) {
        self.host.record_memory_size();
    }

    fn start_copy_protection(&mut self) {
        self.host.start_copy_protection();
    }

    fn start_video(&mut self) {
        self.host.start_video();
    }

    fn allocate_framebuffers(&mut self) {
        self.host.allocate_framebuffers();
    }

    fn allocate_depth_buffer(&mut self) {
        self.host.allocate_depth_buffer();
    }

    fn start_scheduler(&mut self) {
        self.host.start_scheduler();
    }

    fn place_code_end(&mut self) {
        self.host.place_code_end();
    }

    fn start_controllers(&mut self) {
        self.host.start_controllers();
    }

    fn start_controller_paks(&mut self) {
        self.host.start_controller_paks();
    }

    fn start_audio(&mut self) {
        self.host.start_audio();
    }

    fn clear_framebuffers(&mut self) {
        self.host.clear_framebuffers();
    }

    fn release_frame_sync(&mut self) {
        self.host.release_frame_sync();
    }

    fn service_copy_protection(&mut self) {
        self.host.service_copy_protection();
    }

    fn crash_debugger_pending(&mut self) -> bool {
        self.host.crash_debugger_pending()
    }

    fn step_crash_debugger(&mut self) {
        self.host.step_crash_debugger();
    }

    fn copy_protection_byte(&mut self) -> u8 {
        self.host.copy_protection_byte()
    }

    fn real_time_count(&mut self) -> u32 {
        self.frame_input.real_time_count
    }
}
