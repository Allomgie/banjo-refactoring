//! `actors::player::states::kazooie::wing_whack` (TU `bs/kaz/wingwhack.c`): Kazooie alone's wing
//! whack: the air version (state 0xC4: a slow fall with the wing's hit sphere) and the ground
//! version (0xC2: three timed swings), both with trails of particles and flag 0x36 set during the
//! hit windows.
//!
//! Equivalence decisions:
//! - The air whack's speed and its sphere's radius at entry are floats 0 and 1 of the scratch;
//!   the update's matching artefact (an extra copy of the animation timer) is one variable.
//! - The ground whack's three swing windows are `swing_window`, an `if … else if` chain as the C
//!   (the first that holds wins).
//! - The wing trail's script and the ground whack's 44-point speed curve are ROM content (the fields
//!   `wing_trail` and `wing_whack_curve` of
//!   [`SoloStateTables`](super::super::solo_tables::SoloStateTables)); the trail's emitter slot is
//!   the world's, reached through the [`KazooieMovesServices`](super::die::KazooieMovesServices)
//!   methods. No value of them is written here.
//! - The state tables (`D_80800AB8_bskazwingwhack`, `D_80800AC8_bskazwingwhack`, the second with
//!   two trailing zero words, padding) are the getters [`kazooie_air_wing_whack_hook`] and
//!   [`kazooie_wing_whack_hook`]; both name U1's [`kazooie_interrupt`].

use super::die::KazooieMovesBounds;
use super::{enter_kazooie_state, hook_of, ids, kazooie_interrupt, leave_kazooie_state, wants};
use crate::actors::player::input::Intent;
use crate::actors::player::{
    PlayerAnimUpdateMode, PlayerFlagId, PlayerPhysicsMode, PlayerSlot, PlayerStateId, StateHook,
    StateScript, TurnMode, YawUpdateMode,
};
use bt_core::math::angle::yaw_between_points;
use bt_core::math::curve_lookup::evaluate;
use bt_core::math::float::truncate_to_i32;
use bt_core::math::scalar::{min_f32, remap_clamped};
use bt_core::math::trig::normalize_degrees;
use bt_core::math::vec3::Vec3;

/// Flag 0x36: the wing's hits count.
pub const WING_WHACK_HITS: PlayerFlagId = PlayerFlagId(0x36);

/// Float 0 of the air whack: its horizontal speed.
const SPEED: usize = 0;
/// Float 1 of the air whack: the wing's sphere radius at entry.
const RADIUS: usize = 1;

/// The air whack's animation.
const AIR_ANIMATION: i32 = 0x138;
/// The ground whack's animation (`ASSET_137_ANIM_BSKAZWINGWHACK_UNKNOWN`).
const GROUND_ANIMATION: i32 = 0x137;
/// The slot of the shared emitters the trail uses.
const TRAIL_SLOT: i32 = 0xA;
/// The trail's asset of the dragon Kazooie and of Kazooie.
const TRAIL_ASSET_DRAGON: u16 = 0x619;
const TRAIL_ASSET: u16 = 0x618;
/// The bones the wing's trail is at.
const WING_BONE_A: i32 = 7;
const WING_BONE_B: i32 = 9;

/// A trail of particles at a wing bone's position (`func_80800000_bskazwingwhack`, F25; C16): an
/// emitter turned from the player towards the wing by `angle`, with the roll `roll`.
#[doc(alias = "func_80800000_bskazwingwhack")]
pub fn wing_trail<W: KazooieMovesBounds>(
    world: &mut W,
    player: PlayerSlot,
    wing: &Vec3,
    angle: f32,
    roll: f32,
) {
    let emitter = world.slot_emitter(TRAIL_SLOT);
    let position = world.player(player).position.get();
    let yaw = normalize_degrees(yaw_between_points(&position, wing) + angle);
    world.set_initial_rotation(
        emitter,
        0,
        truncate_to_i32(yaw) as i16,
        truncate_to_i32(roll) as i16,
    );
    let asset = if world.is_dragon_kazooie() {
        TRAIL_ASSET_DRAGON
    } else {
        TRAIL_ASSET
    };
    world.set_emitter_asset(emitter, asset);
    let script = world.solo_state_tables().wing_trail;
    world.run_wing_trail_script(emitter, wing, &script);
}

/// The air whack's exit hook (`func_808000DC_bskazwingwhack`, F26; C17): the hit spheres back, flag
/// 0x36 cleared, the gravity and the terminal velocity back, the yaw the drawn one, the model facing
/// forward, the common exit.
#[doc(alias = "func_808000DC_bskazwingwhack")]
pub fn kazooie_air_wing_whack_exit<W: KazooieMovesBounds>(world: &mut W, player: PlayerSlot) {
    let this = world.player_mut(player);
    this.hit_spheres.restore();
    this.flags.clear(WING_WHACK_HITS);
    world.reset_gravity(player);
    world.reset_terminal_velocity(player);
    let this = world.player_mut(player);
    let drawn = this.model.drawn_yaw();
    this.yaw.set(drawn);
    this.set_model_facing(1);
    leave_kazooie_state(world, player);
}

/// The air whack's enter hook (`func_80800148_bskazwingwhack`, F26; C17): the animation, the
/// bounded yaw, the speed kept (to 1200), the slow fall, a voice, the hit spheres saved.
#[doc(alias = "func_80800148_bskazwingwhack")]
pub fn kazooie_air_wing_whack_enter<W: KazooieMovesBounds>(world: &mut W, player: PlayerSlot) {
    enter_kazooie_state(world, player);
    let settings = world.animation_settings();
    world
        .player_mut(player)
        .animation
        .play_once_smooth(&settings, AIR_ANIMATION, 1.25);
    world.set_modes(
        player,
        PlayerAnimUpdateMode::NORMAL,
        YawUpdateMode(3),
        TurnMode(1),
        PlayerPhysicsMode(3),
    );
    let this = world.player_mut(player);
    this.yaw.set_bounded_speed(400.0, 7.5);
    this.flags.set(WING_WHACK_HITS);
    this.flags.set(PlayerFlagId::HAS_PECKED);
    let speed = min_f32(this.physics.horizontal_speed(), 1200.0);
    this.scratch.floats[SPEED] = speed;
    this.physics.set_target_speed(speed);
    this.set_model_facing(3);
    let yaw = this.yaw.get();
    this.model.set_drawn_yaw(yaw);
    this.physics.set_vertical_velocity(0.0);
    this.physics.set_gravity(-200.0);
    this.physics.set_terminal_velocity(-60.0);
    world.play_voice_random(player, 0x459E, (0.95, 1.05), (26000, 26000));
    let this = world.player_mut(player);
    this.hit_spheres.save();
    this.scratch.floats[RADIUS] = this.hit_spheres.radius(1);
}

/// The air whack's update hook (`func_80800278_bskazwingwhack`, F26; C17): the wing's sphere grows
/// and shrinks with the animation, effects at three marks, two trails between 0.16 and 0.82, and
/// the fall or the flap as ways out.
#[doc(alias = "func_80800278_bskazwingwhack")]
pub fn kazooie_air_wing_whack_update<W: KazooieMovesBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    let this = world.player_mut(player);
    let yaw = this.yaw.get();
    this.physics.set_target_yaw(yaw);
    let timer = this.animation.timer();
    let start_radius = this.scratch.floats[RADIUS];
    let radius = if timer < 0.5 {
        remap_clamped(timer, 0.0, 0.15, start_radius, 80.0)
    } else {
        remap_clamped(timer, 0.8, 0.6, start_radius, 80.0)
    };
    this.hit_spheres.set_radius(1, radius);
    for (mark, pitch) in [(0.05, 1.1), (0.24, 1.0), (0.48, 0.9)] {
        if world.player(player).animation.is_at(mark) {
            world.play_effect_with_volume(player, 0x3FF, pitch, 12000);
        }
    }
    if timer > 0.16 && timer < 0.82 {
        let wing = world.bone_position(player, WING_BONE_A);
        wing_trail(world, player, &wing, 45.0, 0.0);
        let wing = world.bone_position(player, WING_BONE_B);
        wing_trail(world, player, &wing, 70.0, 0.0);
    }
    if world.player(player).animation.is_at(0.64) && !world.about_to_land(player, 10) {
        next = ids::KAZOOIE_FALL;
    }
    if world.player(player).animation.is_stopped() {
        next = ids::KAZOOIE_FALL;
    }
    if wants(world, player, Intent::FeatheryFlap) {
        next = ids::FEATHERY_FLAP;
    }
    world.set_state(player, next);
}

/// The air whack's state table (`D_80800AB8_bskazwingwhack`, `bskazwingwhack_entrypoint_0`).
#[doc(alias = "bskazwingwhack_entrypoint_0")]
#[must_use]
pub fn kazooie_air_wing_whack_hook<W: KazooieMovesBounds>(script: StateScript) -> StateHook<W> {
    hook_of(
        script,
        kazooie_air_wing_whack_exit::<W>,
        kazooie_air_wing_whack_enter::<W>,
        kazooie_air_wing_whack_update::<W>,
        kazooie_interrupt::<W>,
    )
}

/// The ground whack's exit hook (`func_808004A8_bskazwingwhack`, F27; C18): the hit spheres back,
/// flag 0x36 cleared, the common exit.
#[doc(alias = "func_808004A8_bskazwingwhack")]
pub fn kazooie_wing_whack_exit<W: KazooieMovesBounds>(world: &mut W, player: PlayerSlot) {
    let this = world.player_mut(player);
    this.hit_spheres.restore();
    this.flags.clear(WING_WHACK_HITS);
    leave_kazooie_state(world, player);
}

/// The ground whack's enter hook (`func_808004DC_bskazwingwhack`, F27; C18): the animation, the
/// bounded yaw, no velocity, the hit spheres saved, the second sphere on its bone with a radius.
#[doc(alias = "func_808004DC_bskazwingwhack")]
pub fn kazooie_wing_whack_enter<W: KazooieMovesBounds>(world: &mut W, player: PlayerSlot) {
    enter_kazooie_state(world, player);
    let settings = world.animation_settings();
    world
        .player_mut(player)
        .animation
        .play_once_smooth(&settings, GROUND_ANIMATION, 1.5);
    world.set_modes(
        player,
        PlayerAnimUpdateMode::NORMAL,
        YawUpdateMode(3),
        TurnMode(1),
        PlayerPhysicsMode(0xE),
    );
    let this = world.player_mut(player);
    this.yaw.set_bounded_speed(300.0, 6.5);
    this.physics.set_velocity(None);
    this.physics.set_target_speed(0.0);
    this.hit_spheres.save();
    this.hit_spheres.set_bone(2, 4);
    this.hit_spheres.set_radius(2, 50.0);
}

/// The swing the ground whack's animation is in (C18's three windows, the first that holds wins):
/// the bone of the wing, the trail's angle and roll; `None` between the swings.
fn swing_window(timer: f32) -> Option<(i32, f32, f32)> {
    if timer > 0.104 && timer < 0.222 {
        Some((WING_BONE_A, 45.0, 0.0))
    } else if timer > 0.317 && timer < 0.4 {
        Some((WING_BONE_B, normalize_degrees(295.0), 180.0))
    } else if timer > 0.58 && timer < 0.7 {
        Some((WING_BONE_A, 90.0, -30.0))
    } else {
        None
    }
}

/// The ground whack's update hook (`func_80800580_bskazwingwhack`, F27; C18): the sphere's bone and
/// radius at their marks, the speed from the curve, voices and effects at six marks, the trail and
/// flag 0x36 in the three swing windows, and the ways out.
#[doc(alias = "func_80800580_bskazwingwhack")]
pub fn kazooie_wing_whack_update<W: KazooieMovesBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    let timer = world.player(player).animation.timer();
    let this = world.player_mut(player);
    if this.animation.is_at(0.27) {
        this.hit_spheres.set_bone(2, 5);
    }
    if this.animation.is_at(0.442) {
        this.hit_spheres.set_bone(2, 4);
    }
    if this.animation.is_at(0.71) {
        this.hit_spheres.set_radius(2, 0.0);
    }
    this.flags.clear(WING_WHACK_HITS);
    let speed = evaluate(&world.solo_state_tables().wing_whack_curve, timer);
    world.player_mut(player).physics.start_at_speed(speed);
    // The voices and the effects alternate, as the original asks them mark by mark.
    for (mark, voice, sound, pitch) in [
        (0.104, true, 0x459F, 1.0),
        (0.154, false, 0x3FF, 1.0),
        (0.317, true, 0x45A0, 1.05),
        (0.367, false, 0x3FF, 1.1),
        (0.58, true, 0x45A1, 0.95),
        (0.63, false, 0x3FF, 0.9),
    ] {
        if world.player(player).animation.is_at(mark) {
            if voice {
                world.play_voice_with_volume(player, sound, pitch, 26000);
            } else {
                world.play_effect_with_volume(player, sound, pitch, 15000);
            }
        }
    }
    if let Some((bone, angle, roll)) = swing_window(timer) {
        let wing = world.bone_position(player, bone);
        wing_trail(world, player, &wing, angle, roll);
        world.player_mut(player).flags.set(WING_WHACK_HITS);
    }
    if world.player(player).animation.is_stopped() {
        next = ids::KAZOOIE_IDLE;
    }
    if !world.is_stable(player) {
        next = ids::KAZOOIE_FALL;
    }
    if world.in_water(player) {
        next = ids::FALL_INTO_WATER;
    }
    world.set_state(player, next);
}

/// The ground whack's state table (`D_80800AC8_bskazwingwhack`, `bskazwingwhack_entrypoint_1`).
#[doc(alias = "bskazwingwhack_entrypoint_1")]
#[must_use]
pub fn kazooie_wing_whack_hook<W: KazooieMovesBounds>(script: StateScript) -> StateHook<W> {
    hook_of(
        script,
        kazooie_wing_whack_exit::<W>,
        kazooie_wing_whack_enter::<W>,
        kazooie_wing_whack_update::<W>,
        kazooie_interrupt::<W>,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_window_names_its_bone_angle_and_roll() {
        assert_eq!(swing_window(0.15), Some((WING_BONE_A, 45.0, 0.0)));
        assert_eq!(
            swing_window(0.35),
            Some((WING_BONE_B, normalize_degrees(295.0), 180.0))
        );
        assert_eq!(swing_window(0.6), Some((WING_BONE_A, 90.0, -30.0)));
    }

    #[test]
    fn the_windows_exclude_their_ends() {
        for (low, high) in [(0.104, 0.222), (0.317, 0.4), (0.58, 0.7)] {
            assert_eq!(swing_window(low), None);
            assert_eq!(swing_window(high), None);
            assert!(swing_window((low + high) / 2.0).is_some());
        }
    }

    #[test]
    fn between_the_swings_there_is_no_window() {
        for timer in [-1.0, 0.0, 0.05, 0.25, 0.3, 0.45, 0.5, 0.75, 1.0, 5.0] {
            assert_eq!(swing_window(timer), None, "timer {timer}");
        }
    }
}
