//! Swimming (`Swim`, `overlays/ba/swim.c`).
//!
//! The player's swim block (+0x134, 8 bytes: a forward speed and its decay) and the helpers that the
//! swimming states of 4d call: the depth tests, the paddle buttons, steering by the stick, the
//! forward push of each frame and the first-person aim. Wave 4c's step K0-D declared the block; the
//! rest of `4c/g4/movement_flight.md` (F9 to F12) ports `baswim_entrypoint_1` to `_14` and
//! `func_808003B8_baswim` here. `baswim_entrypoint_0` (the block's size) is dropped (D-20).
//!
//! Equivalence decisions:
//!
//! * The depth tests read the water's height and the player's height as `f32`; the original's `_1`
//!   takes the player as an `s32` and `_14` as a byte pointer (the same player).
//! * `baswim_entrypoint_8` is declared `int` and returns nothing; `_14` returns the speed.
//! * `baswim_entrypoint_6` is `_7` with its third argument 0; both stay (the 4d states call both).

use crate::actors::player::movement::physics::Physics;
use crate::actors::player::{FirstPersonMode, Player, PlayerSlot, PlayersState, TransformationId};
use bt_core::math::scalar::{lerp, max_f32, remap_clamped};
use bt_core::math::vec3::{self, Vec3};
use bt_input::mapping::ControllerButton;
use bt_render::animation::AnimationEvaluator;

/// A water surface this close above the player counts as near (`baswim_entrypoint_1`).
const NEAR_SURFACE: f32 = 100.0;
/// The player is "high" in the water within this depth (`baswim_entrypoint_2`).
const HIGH_DEPTH: f32 = 130.0;

/// T3. +0x134.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Swim {
    pub speed: f32,
    pub decay: f32,
}

/// The stroke the paddle buttons ask for (`baswim_entrypoint_3`; 4d's swimming states read it).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum SwimStroke {
    /// Neither paddle button.
    None = 0,
    /// The first paddle button alone.
    Glide = 1,
    /// The second paddle button alone.
    Paddle = 2,
    /// Both buttons, with the fast swimming ability.
    Fast = 3,
}

/// What swimming asks of other modules.
pub trait SwimWorld {
    /// Whether the player has learned an ability (`func_800C6E38`; owner: `progress`).
    fn ability_learned(&mut self, ability: i32) -> bool;
    /// Sets the first person's mode (`_bafpctrl_entrypoint_16`; owner: `abilities`).
    fn set_first_person(&mut self, player: PlayerSlot, mode: FirstPersonMode);
    /// Leaves the first person (`_bafpctrl_entrypoint_17`; owner: `abilities`).
    fn leave_first_person(&mut self, player: PlayerSlot);
}

impl Swim {
    /// Sets the speed decay (`baswim_entrypoint_8`; declared `int`, it returns nothing).
    #[doc(alias = "baswim_entrypoint_8")]
    pub fn set_decay(&mut self, decay: f32) {
        self.decay = decay;
    }

    /// Sets the forward speed (`baswim_entrypoint_9`; declared without a type, it returns nothing).
    #[doc(alias = "baswim_entrypoint_9")]
    pub fn set_speed(&mut self, speed: f32) {
        self.speed = speed;
    }

    /// Raises the forward speed to at least `speed` (`baswim_entrypoint_10`).
    #[doc(alias = "baswim_entrypoint_10")]
    pub fn raise_speed(&mut self, speed: f32) {
        if self.speed < speed {
            self.speed = speed;
        }
    }

    /// The forward speed (`baswim_entrypoint_14`).
    #[must_use]
    #[doc(alias = "baswim_entrypoint_14")]
    pub fn speed(&self) -> f32 {
        self.speed
    }
}

impl<W> Physics<W> {
    /// How fast the player moves, as a factor: the velocity's length from 50 to 200 mapped to 0 to
    /// 1 (`func_808003B8_baswim`; declared `f32` with no `return`: the remap's result register).
    #[must_use]
    #[doc(alias = "func_808003B8_baswim")]
    pub fn swim_speed_factor(&self) -> f32 {
        remap_clamped(vec3::length(&self.velocity), 50.0, 200.0, 0.0, 1.0)
    }
}

impl<W: AnimationEvaluator> Player<W> {
    /// Whether the water's surface is less than 100 above the player (`baswim_entrypoint_1`).
    #[must_use]
    #[doc(alias = "baswim_entrypoint_1")]
    pub fn near_surface(&self) -> bool {
        self.collision.water_height() - self.position.y() < NEAR_SURFACE
    }

    /// Whether the player is in water and more than 130 below the surface's height
    /// (`baswim_entrypoint_2`).
    #[must_use]
    #[doc(alias = "baswim_entrypoint_2")]
    pub fn swimming_high(&self) -> bool {
        self.collision.water_found()
            && self.position.y() > self.collision.water_height() - HIGH_DEPTH
    }

    /// Leaves swimming: the stick's zones are reset (`baswim_entrypoint_4`).
    #[doc(alias = "baswim_entrypoint_4")]
    pub fn leave_swim(&mut self) {
        self.stick.reset_zones();
    }

    /// Enters swimming: the stick's zones are narrowed, the speed and the decay are 0
    /// (`baswim_entrypoint_5`).
    #[doc(alias = "baswim_entrypoint_5")]
    pub fn enter_swim(&mut self) {
        self.stick.set_zone_max(0, 0.03);
        self.stick.set_zone_max(1, 1.0);
        self.swim.set_speed(0.0);
        self.swim.set_decay(0.0);
    }

    /// The stick's x steers the roll and the yaw (`baswim_entrypoint_11`).
    #[doc(alias = "baswim_entrypoint_11")]
    pub fn steer_swim(&mut self) {
        self.steer_by_stick(250.0, 20.0, 4.3, 45.0);
    }

    /// The stick's y sets the pitch, and the pitch's rate follows the speed and the look scale
    /// (`baswim_entrypoint_12`).
    #[doc(alias = "baswim_entrypoint_12")]
    pub fn pitch_swim(&mut self) {
        let mut rate = lerp(self.physics.swim_speed_factor(), 140.0, 90.0);
        let input = self.first_person.look_scale();
        rate *= remap_clamped(input, 0.1, 1.0, input * input, 1.0);
        self.pitch.set_rate(rate, 1.6);
        let input = self.stick.y();
        if input < 0.0 {
            self.pitch
                .set_ideal(remap_clamped(input, -1.0, 0.0, 275.0, 360.0));
        } else {
            self.pitch
                .set_ideal(remap_clamped(input, 0.0, 1.0, 0.0, 85.0));
        }
    }

    /// Pushes the player along its pitch and yaw by the swim speed, then the speed decays by `delta`
    /// and not below 0 (`baswim_entrypoint_13`).
    ///
    /// # Panics
    ///
    /// As [`vec3::rotate_x_then_y`].
    #[doc(alias = "baswim_entrypoint_13")]
    pub fn swim_push(&mut self, delta: f32) {
        let pitch = self.pitch.get();
        let mut velocity = Vec3::default();
        vec3::rotate_x_then_y(
            &mut velocity,
            pitch,
            self.yaw.get(),
            0.0,
            0.0,
            self.swim.speed,
        );
        self.swim.speed = max_f32(self.swim.speed - self.swim.decay * delta, 0.0);
        self.physics.set_target_velocity(Some(&velocity));
        self.physics.set_velocity(Some(&velocity));
    }
}

/// Which paddle buttons are down: the buttons B and A (9 and 8) both, with the fast swimming
/// ability (0x30), is the fast stroke; else B is the paddle and A the glide (`baswim_entrypoint_3`).
#[doc(alias = "baswim_entrypoint_3")]
pub fn paddle<W: PlayersState + SwimWorld>(world: &mut W, player: PlayerSlot) -> SwimStroke {
    let held_a = world.player(player).buttons.held(ControllerButton::A);
    let held_b = world.player(player).buttons.held(ControllerButton::B);
    if world.ability_learned(0x30) && held_a && held_b {
        return SwimStroke::Fast;
    }
    if held_b {
        return SwimStroke::Paddle;
    }
    if held_a {
        return SwimStroke::Glide;
    }
    SwimStroke::None
}

/// Enters or leaves the first-person aim (`baswim_entrypoint_6`: `_7` with a third argument 0).
#[doc(alias = "baswim_entrypoint_6")]
pub fn swim_first_person<W: PlayersState + SwimWorld>(world: &mut W, player: PlayerSlot, on: bool) {
    swim_first_person_with(world, player, on, 0);
}

/// Enters or leaves the first-person aim. Entering: the body follows the view; unless the mode is
/// already 3 (active), the mode becomes 2 and the first person's option 4 is set when the ability
/// 0x1F is missing or (with `keep_banjo` 0) the player is Banjo alone. Leaving: the first person
/// is left and the body no longer follows the view (`baswim_entrypoint_7`).
#[doc(alias = "baswim_entrypoint_7")]
pub fn swim_first_person_with<W: PlayersState + SwimWorld>(
    world: &mut W,
    player: PlayerSlot,
    on: bool,
    keep_banjo: i32,
) {
    if !on {
        world.leave_first_person(player);
        world.player_mut(player).first_person.set_follows_body(0);
        return;
    }
    world.player_mut(player).first_person.set_follows_body(1);
    if world.player(player).first_person.mode() == FirstPersonMode(3) {
        return;
    }
    world.set_first_person(player, FirstPersonMode(2));
    let mut count = 0;
    if !world.ability_learned(0x1F) {
        count = 1;
    }
    if keep_banjo == 0 && world.player(player).common.transformation() == TransformationId::BANJO {
        count += 1;
    }
    if count != 0 {
        world.player_mut(player).first_person.set_options(4, true);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_speed_only_rises() {
        let mut swim = Swim {
            speed: 3.0,
            decay: 1.0,
        };
        swim.raise_speed(2.0);
        assert_eq!(swim.speed(), 3.0);
        swim.raise_speed(5.0);
        assert_eq!(swim.speed(), 5.0);
    }

    #[test]
    fn the_stroke_values_are_the_originals() {
        assert_eq!(SwimStroke::Fast as u8, 3);
        assert_eq!(SwimStroke::Glide as u8, 1);
    }
}
