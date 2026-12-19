//! The platform side of the world (`bt_game::world::host`): the calls the
//! game makes into the device, which [`World`] hands to its host.
//!
//! The host is B-4's driver in the game and [`QuietHost`] in tests. The
//! frame's real-time count is the frame's input, not the host's answer
//! (Q-6-15, C4): [`World`] reads it from [`FrameInput`](super::FrameInput).

use super::World;
use crate::session::PlatformWorld;
use bt_game_core::actors::framework::world::PlatformWorld as FrameworkPlatformWorld;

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
