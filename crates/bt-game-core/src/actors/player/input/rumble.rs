//! The controller's rumble requests (`overlays/ba/motor.c`).
//!
//! Provenance: plan `4c/g2/input.md` F19 (M1). The four entries of the motor overlay
//! (`_bamotor_entrypoint_0` to `_3`) ask the rumble of `bt_input::controller` on the channel of
//! the player's buttons: [`rumble`] is the one door, one [`RumbleRequest`] variant per entry (the
//! interface's `PlayerInputWorld::rumble` is its production form).
//!
//! Equivalence decisions:
//! - The entries declare their parameters as `s32`; the callers pass float literals in the
//!   integer registers and the callees read them as floats. The port takes the floats.
//! - The four callees of `bt_input` are asked through [`RumbleChannels`], one method per
//!   original callee (R-lower, form 2); a world that owns the pads' [`Rumble`] and the timed
//!   queue answers it through the blanket impl below.
//! - The channel is the player's controller index (`bakey_getControllerIndex`), as it comes.

use crate::actors::framework::world::EngineWorld;
use crate::actors::player::input::RumbleRequest;
use crate::actors::player::{PlayerSlot, PlayersState};
use bt_input::controller::{HasRumble, Rumble};

/// The rumble of the pads, one method per original callee of the motor overlay.
pub trait RumbleChannels {
    /// `func_80018820` (`Rumble::request_constant`). An effect of constant intensity.
    fn request_constant(&mut self, channel: usize, intensity: f32, duration: f32);
    /// `func_800187B4` (`Rumble::request`). An effect that fades; it does not interrupt a
    /// stronger running one.
    fn request_fading(&mut self, channel: usize, start: f32, end: f32, duration: f32);
    /// `func_800187E8` (`Rumble::force`). The same, replacing whatever is running.
    fn force(&mut self, channel: usize, start: f32, end: f32, duration: f32);
    /// `func_80018854` (`Rumble::schedule_envelope`). The four stages of an envelope, queued.
    #[allow(clippy::too_many_arguments)]
    fn schedule_envelope(
        &mut self,
        channel: usize,
        peak: f32,
        sustain_level: f32,
        attack: f32,
        decay: f32,
        sustain: f32,
        release: f32,
    );
}

impl<W: EngineWorld + HasRumble> RumbleChannels for W {
    fn request_constant(&mut self, channel: usize, intensity: f32, duration: f32) {
        EngineWorld::rumble_mut(self).request_constant(channel, intensity, duration);
    }

    fn request_fading(&mut self, channel: usize, start: f32, end: f32, duration: f32) {
        EngineWorld::rumble_mut(self).request(channel, start, end, duration);
    }

    fn force(&mut self, channel: usize, start: f32, end: f32, duration: f32) {
        EngineWorld::rumble_mut(self).force(channel, start, end, duration);
    }

    fn schedule_envelope(
        &mut self,
        channel: usize,
        peak: f32,
        sustain_level: f32,
        attack: f32,
        decay: f32,
        sustain: f32,
        release: f32,
    ) {
        // The envelope reads the rumble and writes the queue, both of the world: a copy of the
        // four channels stands in for the borrow.
        let rumble: Rumble = EngineWorld::rumble_mut(self).clone();
        rumble.schedule_envelope(
            self.timed_calls_mut(),
            channel,
            peak,
            sustain_level,
            attack,
            decay,
            sustain,
            release,
        );
    }
}

/// Asks the rumble of the player's controller (`_bamotor_entrypoint_0` to `_3`): the channel is
/// the player's controller index, the request the entry's.
///
/// # Panics
///
/// As [`PlayersState::player`], and as the rumble for a channel beyond the four pads.
#[doc(alias = "bamotor_entrypoint_0")]
#[doc(alias = "bamotor_entrypoint_1")]
#[doc(alias = "func_800F7620")]
#[doc(alias = "bamotor_entrypoint_2")]
#[doc(alias = "bamotor_entrypoint_3")]
pub fn rumble<W: PlayersState + RumbleChannels>(
    world: &mut W,
    player: PlayerSlot,
    request: RumbleRequest,
) {
    let channel = world.player(player).buttons.controller() as usize;
    match request {
        RumbleRequest::Constant {
            intensity,
            duration,
        } => world.request_constant(channel, intensity, duration),
        RumbleRequest::Fading {
            start,
            end,
            duration,
        } => world.request_fading(channel, start, end, duration),
        RumbleRequest::Forced {
            start,
            end,
            duration,
        } => world.force(channel, start, end, duration),
        RumbleRequest::Envelope {
            peak,
            sustain_level,
            attack,
            decay,
            sustain,
            release,
        } => world.schedule_envelope(
            channel,
            peak,
            sustain_level,
            attack,
            decay,
            sustain,
            release,
        ),
    }
}
