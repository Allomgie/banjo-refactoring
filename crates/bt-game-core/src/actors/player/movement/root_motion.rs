//! The root motion (`RootMotion`, `overlays/ba/translate.c`).
//!
//! When the mode is on, the animation's root translation (scaled by the skeleton, turned by the yaw)
//! replaces last frame's in the player's position. Wave 4c's step K0-D declared the block; the rest
//! of `4c/g4/movement_flight.md` (F13) ports `batranslate_entrypoint_2` to `_4` and
//! `func_80800008_batranslate` here. `batranslate_entrypoint_0` (the size) and `_1` (an empty free)
//! are dropped (D-20).
//!
//! The original names the fields `unk0` (the wait), `unk4` (the mode), `unk8` (this frame's
//! translation) and `unk14` (cleared with it and never read).
//!
//! Equivalence decisions:
//!
//! * The mode is stored as it comes (O2 open: the plan's callers pass 1 and 2, the original keeps
//!   any other value and the update does nothing for it).
//! * The skeleton's scale comes through [`RootMotionWorld`]: the model's asset, its skeleton section
//!   and the scale the skeleton stores are three calls of other modules in the original.

use crate::actors::player::{OptionalComponent, PlayerSlot, PlayersState};
use bt_core::math::vec3::{self, Vec3};

/// T4. +0x140.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RootMotion {
    pub wait: u8,
    pub mode: i32,
    pub delta: Vec3,
    pub spare: Vec3,
}

/// The two modes the callers pass (C12): off and on.
pub struct RootMotionMode;

impl RootMotionMode {
    /// The root motion is off.
    pub const OFF: i32 = 1;
    /// The root motion is on (after two frames' wait).
    pub const ON: i32 = 2;
}

/// The frames the on mode waits before the animation's root motion takes over.
const WAIT_FRAMES: u8 = 2;

/// The skeleton's scale, which another module owns.
pub trait RootMotionWorld {
    /// The scale the player's model skeleton stores
    /// (`_dbskeleton_entrypoint_1(func_800B27E0(func_80092B04(player, 0)))`: the model's asset
    /// without keeping it in use, its skeleton section, the scale). Owner: 4c-5's `model_asset` and
    /// 4b's model world.
    fn skeleton_scale(&mut self, player: PlayerSlot) -> f32;
}

/// Scales the animation's root translation by the skeleton and turns it by the player's yaw
/// (`func_80800008_batranslate`).
#[doc(alias = "func_80800008_batranslate")]
pub fn scaled_root_delta<W: PlayersState + RootMotionWorld>(
    world: &mut W,
    player: PlayerSlot,
    delta: &mut Vec3,
) {
    let scale = world.skeleton_scale(player);
    vec3::scale_assign(delta, scale);
    let yaw = world.player(player).yaw.get();
    let unturned = *delta;
    vec3::rotate_y(delta, &unturned, yaw);
}

/// Resets the block and switches the root motion off (`batranslate_entrypoint_2`).
#[doc(alias = "batranslate_entrypoint_2")]
pub fn reset_root_motion<W: PlayersState>(world: &mut W, player: PlayerSlot) {
    let block = &mut world.player_mut(player).root_motion;
    vec3::clear(&mut block.delta);
    vec3::clear(&mut block.spare);
    block.wait = 0;
    block.mode = 0;
    set_root_motion_mode(world, player, RootMotionMode::OFF);
}

/// Sets the mode: 1 puts the animation's root bone back and switches the component off, 2 clears
/// this frame's translation, waits two frames and switches the component on; the mode is stored
/// whatever it is (`batranslate_entrypoint_3`).
#[doc(alias = "batranslate_entrypoint_3")]
pub fn set_root_motion_mode<W: PlayersState>(world: &mut W, player: PlayerSlot, mode: i32) {
    let player = world.player_mut(player);
    match mode {
        RootMotionMode::OFF => {
            player.animation.set_pins_root_bone(0);
            player.switches.set(OptionalComponent::RootMotion, 0);
        }
        RootMotionMode::ON => {
            vec3::clear(&mut player.root_motion.delta);
            player.root_motion.wait = WAIT_FRAMES;
            player.switches.set(OptionalComponent::RootMotion, 1);
        }
        _ => {}
    }
    player.root_motion.mode = mode;
}

/// The frame's step: with the mode on, last frame's translation leaves the position and this
/// frame's animation translation, scaled and turned, enters it. The first of the two waiting frames
/// applies nothing; the second pins the animation's root bone and goes on
/// (`batranslate_entrypoint_4`).
#[doc(alias = "batranslate_entrypoint_4")]
pub fn update_root_motion<W: PlayersState + RootMotionWorld>(world: &mut W, player: PlayerSlot) {
    let block = &mut world.player_mut(player).root_motion;
    if block.mode != RootMotionMode::ON {
        return;
    }
    if block.wait != 0 {
        block.wait -= 1;
        if block.wait != 0 {
            return;
        }
        world.player_mut(player).animation.set_pins_root_bone(1);
    }
    let here = world.player(player).position.get();
    let mut position = here;
    vec3::subtract_assign(&mut position, &world.player(player).root_motion.delta);
    let mut delta = world.player(player).animation.root_offset();
    scaled_root_delta(world, player, &mut delta);
    world.player_mut(player).root_motion.delta = delta;
    vec3::add_assign(&mut position, &delta);
    world.player_mut(player).position.set(&position);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_modes_are_one_and_two() {
        assert_eq!((RootMotionMode::OFF, RootMotionMode::ON), (1, 2));
    }
}
