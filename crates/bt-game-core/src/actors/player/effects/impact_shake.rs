//! The impact shake.
//!
//! Declared by wave 4c's step K0-D as an empty file; the plan `4c/g5/sounds.md` fills it in.
//! Step K1a ports [`impact_shake`] (`bashake_entrypoint_0`); wave 4c's rest of `g5/sounds` ports
//! the quiet variant [`impact_shake_quiet`] (`bashake_entrypoint_1`).
//!
//! Equivalence decisions:
//! - The original indexes the two ROM tables with `int`s and no test; a strength beyond the five
//!   or a duration beyond the six reads beside the table. The callers pass literals (glitch
//!   candidate): the port panics with a message of its own.
//! - The rumble's three floats go to `_bamotor_entrypoint_1` as they come (the motor's `s32`
//!   parameters carry the floats' bits).

use crate::actors::player::input::{PlayerInputWorld, RumbleRequest};
use crate::actors::player::{PlayerSlot, PlayersState};
use crate::subsystems::camera::CameraWorld;
use crate::subsystems::camera::shakes::ShakeAxis;

/// T6. The shake's tables (`D_80800100_bashake`: five strengths of three
/// floats; `D_8080013C_bashake`: six durations of two; ROM content).
#[derive(Clone, Debug, Default)]
pub struct ShakeTables {
    /// The shake's amplitude and the rumble's start and end strength.
    pub strengths: Vec<[f32; 3]>,
    /// The shake's decay and the rumble's time.
    pub durations: Vec<[f32; 2]>,
}

/// Shakes the camera at the player's position and rumbles the player's controller, by the
/// strength (0 to 4) and the duration (0 to 5) of the tables (`bashake_entrypoint_0`,
/// `_bashake_entrypoint_0`): the shake's amplitude and decay, the rumble's start and end strength
/// and time.
///
/// # Panics
///
/// "impact_shake: the strength ... is beside the table" and "impact_shake: the duration ... is
/// beside the table" for a row the tables do not have (glitch candidate: the original reads beside
/// the table; the callers pass literals).
#[doc(alias = "bashake_entrypoint_0")]
#[doc(alias = "_bashake_entrypoint_0")]
pub fn impact_shake<W: PlayersState + CameraWorld + PlayerInputWorld>(
    world: &mut W,
    player: PlayerSlot,
    strength: i32,
    duration: i32,
) {
    let (row, times) = shake_rows(world, strength, duration);
    let position = world.player(player).position.get();
    world.start_shake_at(ShakeAxis::UP, row[0], times[0], &position);
    world.rumble(
        player,
        RumbleRequest::Fading {
            start: row[1],
            end: row[2],
            duration: times[1],
        },
    );
}

/// [`impact_shake`] without the rumble (`bashake_entrypoint_1`, `_bashake_entrypoint_1`): only
/// the camera shake of the strength's amplitude and the duration's decay, at the player's
/// position.
///
/// # Panics
///
/// As [`impact_shake`].
#[doc(alias = "bashake_entrypoint_1")]
#[doc(alias = "_bashake_entrypoint_1")]
pub fn impact_shake_quiet<W: PlayersState + CameraWorld>(
    world: &mut W,
    player: PlayerSlot,
    strength: i32,
    duration: i32,
) {
    let (row, times) = shake_rows(world, strength, duration);
    let position = world.player(player).position.get();
    world.start_shake_at(ShakeAxis::UP, row[0], times[0], &position);
}

/// The strength's row and the duration's row of the tables; panics beside them.
fn shake_rows<W: PlayersState>(world: &W, strength: i32, duration: i32) -> ([f32; 3], [f32; 2]) {
    let tables = &world.players().effects.shake;
    let row = usize::try_from(strength)
        .ok()
        .and_then(|row| tables.strengths.get(row))
        .copied()
        .unwrap_or_else(|| panic!("impact_shake: the strength {strength} is beside the table"));
    let times = usize::try_from(duration)
        .ok()
        .and_then(|row| tables.durations.get(row))
        .copied()
        .unwrap_or_else(|| panic!("impact_shake: the duration {duration} is beside the table"));
    (row, times)
}
