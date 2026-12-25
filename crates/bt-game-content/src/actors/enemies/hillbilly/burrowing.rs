//! What the hillbilly and the [2D baddy](crate::actors::enemies::baddy_2d) have in common: two
//! walkers that wait hidden at their hideout and walk back to it. The two originals
//! (`ch/hillbilly.c`, `ch/2dbaddy.c`) are copies that differ; the functions that are the same are
//! here once.
//!
//! **\[D\]** The originals pass the speed's setter a third argument that it does not read.

use crate::actors::enemies::ai::walker::state::{CHASE, IDLE, LEAVE, STROLL};
use crate::actors::enemies::ai::walker::{self, WalkerHost, WalkerServices, state_of};
use bt_core::math::vec3::{ShortVec3, Vec3, distance_squared_xz, short_to_float};
use bt_game_core::actors::framework::animation::playback::AnimationIndex;
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::kit::audio::SoundDesc;

/// The state both have under one number: walks back to the hideout.
pub const RETREAT: AnimationIndex = AnimationIndex(21);
/// The speed of the way back.
pub const RETREAT_SPEED: f32 = 200.0;
/// The square of the distance from the hideout within which they are there.
const HIDEOUT_REACH_SQUARED: f32 = 10_000.0;
/// The button that has a driven one hide or come out (an index of the pad's buttons).
const ACTION_BUTTON: i32 = 0;

/// What both reach of the rest of the game besides the walker's services: one method per callee,
/// with the port item and its bound.
pub trait BurrowerServices: WalkerServices {
    /// `_subaddiejoy_entrypoint_6`: the frames a button of the actor's controller has been held
    /// (`kit::joy::button_frames`; bound `JoyWorld`).
    fn button_frames(&mut self, actor: ActorIndex, button: i32) -> i32;
    /// `func_801032B0`: gives the actor a model and an animation asset and keeps the running
    /// animation (`model::set_model_keeping_animation`; bound `ResourceWorld`).
    fn set_model_keeping_animation(&mut self, actor: ActorIndex, model: u16, animation: u16)
    -> u16;
    /// `_subaddieaudioquick_entrypoint_3`: plays a sound once when the actor's animation has passed
    /// a time (`kit::audio::play_one_shot_at`; bound `AnimationWorld + SoundWorld`).
    fn play_one_shot_at(
        &mut self,
        actor: ActorIndex,
        position: Option<&Vec3>,
        sound: SoundDesc,
        time: f32,
    ) -> bool;
    /// `func_801020DC`: whether the actor's next animation blends in
    /// (`animation::playback::set_smooth_transition`; bound `AnimationWorld`).
    fn set_smooth_transition(&mut self, actor: ActorIndex, smooth: bool);
    /// `func_8010297C`: sets the actor's target yaw off a yaw, by a random angle between two offsets
    /// to either side (`Actor::set_target_yaw_randomly`; needs the engine's random numbers).
    fn set_target_yaw_randomly(
        &mut self,
        actor: ActorIndex,
        yaw: f32,
        min_offset: f32,
        max_offset: f32,
    );
}

/// Whether a position is at a hideout: nearer to it than its reach, on the ground plane.
pub fn is_near(position: &Vec3, hideout: &ShortVec3) -> bool {
    let mut target = Vec3::default();
    short_to_float(&mut target, hideout);
    distance_squared_xz(position, &target) < HIDEOUT_REACH_SQUARED
}

/// Whether the driver of the actor has just pressed the button that has it hide or come out; `false`
/// without a driver.
#[doc(alias = "func_8080042C_chhillbilly")]
#[doc(alias = "func_80800468_ch2dbaddy")]
pub fn driver_presses_action<W: BurrowerServices>(world: &mut W, actor: ActorIndex) -> bool {
    world.actors().get(actor).lifecycle.player_driven()
        && world.button_frames(actor, ACTION_BUTTON) == 1
}

/// What becomes of an idling, strolling or chasing walker without a driver when a controller has
/// taken over or let go: inside its territory it walks back to its hideout, outside it leaves.
#[doc(alias = "func_808004D0_chhillbilly")]
#[doc(alias = "func_808004F4_ch2dbaddy")]
pub fn retreat_or_leave<W: BurrowerServices, S: WalkerHost>(world: &mut W, actor: ActorIndex) {
    if !matches!(state_of(world, actor), IDLE | STROLL | CHASE) {
        return;
    }
    let next = if world.refresh_territory_volume(actor) {
        RETREAT
    } else {
        LEAVE
    };
    walker::set_target_speed::<W, S>(world, actor, RETREAT_SPEED);
    walker::enter_state::<W, S>(world, actor, next);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_hideout_is_reached_below_its_reach_at_any_height() {
        let hideout = ShortVec3 {
            x: 10,
            y: 0,
            z: -20,
        };
        let near = |x: f32, z: f32| is_near(&Vec3::new(10.0 + x, 5000.0, -20.0 + z), &hideout);
        assert!(near(0.0, 0.0) && near(99.0, 0.0) && near(0.0, -99.0) && near(60.0, 79.0));
        assert!(!near(100.0, 0.0) && !near(0.0, -100.0) && !near(60.0, 80.0));
    }
}
