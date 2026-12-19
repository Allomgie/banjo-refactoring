//! `actors::transformations::van::coin` (TU `ch/fair/coin.c`, overlay `chfaircoin`, actor 0x166):
//! the coin the van spits into a coin box in Witchyworld. It flies from the van to the box in an
//! arc, plays a jingle on arrival and is deleted.
//!
//! The coin's state is the actor's local block ([`CoinState`], +0x18 to +0x33 of the actor, in
//! the original's big-endian layout) and the actor's neutral float at +0x58 (the flight's
//! duration; the actor's `timer`).
//!
//! Equivalence decisions:
//! - The descriptor `D_8080015C_chfaircoin` is initialised data of the build; [`coin_info`] gives
//!   the kind's actor id and its update, the rest is the build's (as the plain eggs' descriptor).
//! - The spawn is the world's service [`CoinServices::spawn_coin_actor`] (the original's
//!   `func_80108474`); a full actor array (no coin) stops the game
//!   ("coin without an actor": the original writes the coin's block through a null pointer).
//! - The coin's flight with a duration of 0 has no number as its time (the original divides by
//!   zero); the only caller passes 0.5.

use crate::actors::framework::array::ActorIndex;
use crate::actors::framework::kind::{ActorId, ActorInfo};
use crate::actors::framework::world::{ActorWorld, EngineWorld, SoundScriptRef};
use bt_core::math::geometry;
use bt_core::math::scalar::remap_clamped;
use bt_core::math::trig::sin_radians;
use bt_core::math::vec3::Vec3;

/// The coin's actor id.
pub const COIN: ActorId = ActorId(0x166);
/// The track (a jingle) that plays when the coin arrives.
pub const COIN_JINGLE: i32 = 0xE;
/// The coin's sound script (`D_80800150_chfaircoin`): a place in the table of sound scripts the
/// world loads (O14, G10).
pub const COIN_SOUND: SoundScriptRef = SoundScriptRef(0);
/// The height of the arc's top.
const ARC_HEIGHT: f32 = 200.0;

/// What the coin asks of the world besides the actors and the frame time (R-outside).
pub trait CoinServices {
    /// `func_800FC660`. Starts a track (the arrival's jingle).
    fn start_jingle(&mut self, track: i32);
    /// `func_80108474(COIN, from, 0)` (`spawn::spawn_at_point`). Spawns the coin's actor at a
    /// point (truncated); `None` where the spawn fails (the original reads through NULL then).
    fn spawn_coin_actor(&mut self, from: &Vec3) -> Option<ActorIndex>;
    /// `func_800C4AF0(0, script)`. Plays a script on a new source, not positional.
    fn play_sound_script(&mut self, script: SoundScriptRef);
}

/// The coin's bounds: the actors, the frame time and [`CoinServices`].
pub trait CoinBounds: ActorWorld + EngineWorld + CoinServices {}

impl<W> CoinBounds for W where W: ActorWorld + EngineWorld + CoinServices {}

/// T3. The coin's local block: where it flies to, the seconds left of the flight and where it
/// flew from.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CoinState {
    /// +0x18: where the coin flies to.
    pub to: Vec3,
    /// +0x24: the seconds of the flight left.
    pub time_left: f32,
    /// +0x28: where the coin flew from.
    pub from: Vec3,
}

impl CoinState {
    /// The block's bytes, from the actor's +0x18.
    const SIZE: usize = 0x1C;

    /// Reads the state from the actor's local block.
    pub fn read(local: &[u8]) -> Self {
        let float =
            |at: usize| f32::from_be_bytes(local[at..at + 4].try_into().expect("four bytes"));
        Self {
            to: Vec3::new(float(0x00), float(0x04), float(0x08)),
            time_left: float(0x0C),
            from: Vec3::new(float(0x10), float(0x14), float(0x18)),
        }
    }

    /// Writes the state into the actor's local block.
    pub fn write(&self, local: &mut [u8]) {
        let mut put = |at: usize, value: f32| {
            local[at..at + 4].copy_from_slice(&value.to_be_bytes());
        };
        put(0x00, self.to.x);
        put(0x04, self.to.y);
        put(0x08, self.to.z);
        put(0x0C, self.time_left);
        put(0x10, self.from.x);
        put(0x14, self.from.y);
        put(0x18, self.from.z);
        debug_assert!(Self::SIZE <= local.len());
    }
}

/// Flies the coin in a sine arc and plays the jingle on arrival (`func_80800000_chfaircoin`, the
/// kind's update).
#[doc(alias = "func_80800000_chfaircoin")]
pub fn update_coin<W: CoinBounds>(world: &mut W, actor: ActorIndex) {
    let mut state = CoinState::read(world.actors().get(actor).local_raw());
    world.frame_time().step_timer(&mut state.time_left);
    let duration = world.actors().get(actor).timer;
    let t = remap_clamped(state.time_left, duration, 0.0, 0.0, 1.0);
    let record = world.actors_mut().get_mut(actor);
    state.write(record.local_raw_mut());
    geometry::lerp(&mut record.position, &state.from, &state.to, t);
    record.position.y += sin_radians(t * std::f32::consts::PI) * ARC_HEIGHT;
    if state.time_left == 0.0 {
        world.framework_mut().mark_for_deletion(actor);
        world.start_jingle(COIN_JINGLE);
    }
}

/// Spawns a coin at `from` that flies to `to` in `duration` seconds, with the coin's sound
/// (`chfaircoin_entrypoint_0`). Returns the coin's actor.
///
/// # Panics
///
/// "coin without an actor" if the actor array is full (the original writes through a null
/// pointer); and as the spawn for a position that does not fit an `i32`.
#[doc(alias = "chfaircoin_entrypoint_0")]
pub fn spawn_coin<W: CoinBounds>(
    world: &mut W,
    from: &Vec3,
    to: &Vec3,
    duration: f32,
) -> ActorIndex {
    let coin = world.spawn_coin_actor(from).expect("coin without an actor");
    let record = world.actors_mut().get_mut(coin);
    CoinState {
        to: *to,
        time_left: duration,
        from: *from,
    }
    .write(record.local_raw_mut());
    record.timer = duration;
    world.play_sound_script(COIN_SOUND);
    coin
}

/// The coin's descriptor (`chfaircoin_entrypoint_1`): the kind's actor id and its update; the
/// rest of the descriptor is initialised data of the build (`bt_game`'s registration).
#[doc(alias = "chfaircoin_entrypoint_1")]
pub fn coin_info<W: CoinBounds>() -> ActorInfo<W> {
    ActorInfo {
        actor_id: COIN,
        update: Some(update_coin::<W>),
        ..ActorInfo::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_state_survives_the_local_block() {
        let state = CoinState {
            to: Vec3::new(1.0, 2.0, 3.0),
            time_left: 0.25,
            from: Vec3::new(-4.0, 5.5, 6.0),
        };
        let mut local = [0u8; 0x20];
        state.write(&mut local);
        assert_eq!(CoinState::read(&local), state);
        // The original's big-endian layout: the time left sits at +0x0C of the block.
        assert_eq!(local[0x0C..0x10], 0.25f32.to_be_bytes());
        assert_eq!(local[0x1C..], [0; 4]);
    }
}
