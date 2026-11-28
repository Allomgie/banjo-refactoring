//! The bone overrides (`BoneOverrides`, `core2/1E71B00.c`).
//!
//! Declared by wave 4c's step K0-D; the plan `4c/g5/pose.md` fills it in. Step K0-c ported the four
//! setters that write the block alone (`func_80098480`, `func_80098494`, `func_800984CC`,
//! `func_800984F0`, level 0): each is a method of the block, which the original reaches through
//! the player's word at +0xAC. The rest of the file's plan is ported here: the neck factor's
//! setter (`func_80098520`), the init (`func_80098408`) and the function that writes the
//! overrides into a pose (`func_80098218`). `func_80098210` (the block's size) is dropped (D-20).
//!
//! Equivalence decisions:
//! - The apply function reads the block into locals, writes the pose, then stores the scale's
//!   switch (it turns itself off when the scale is one on all axes); the original's order.
//! - The two vector setters of the original (`func_800984CC`, `func_800984F0`) read the vector
//!   from the register of their second argument, which their callers (`func_80098408`) load
//!   with a ROM vector; the port takes the vector explicitly.
//! - A switch is a byte in the original, the setter stores the low byte of its `int` argument.

use crate::actors::player::PlayerSlot;
use crate::actors::player::PlayersState;
use bt_core::math::vec3::Vec3;
use bt_render::animation::PoseBuffers;
use bt_render::model::bone_pose::BonePose;

/// The bone pose of a pose buffer, to change in place (Q-4c5-5): the narrow service the bone
/// overrides and the animation's post-process need beyond [`PoseBuffers`].
pub trait PoseAccess: PoseBuffers {
    /// The bone pose behind the buffer (the original's pointer to the 0x1110 bytes).
    fn bone_pose_mut(&mut self, pose: Self::Buffer) -> &mut BonePose;
}

/// T1. The bone overrides (0x30 bytes).
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct BoneOverrides {
    /// +0x00: the x rotations of the four bones of the backpack's straps.
    pub angles: [f32; 4],
    /// +0x10: the scale of the backpack's bone.
    pub scale: Vec3,
    /// +0x1C: the translation of the backpack's bone.
    pub translation: Vec3,
    /// +0x28, +0x29, +0x2A \[O1: the setters store their argument's low byte; the hook stores 0\].
    pub angles_on: u8,
    pub scale_on: u8,
    pub translation_on: u8,
    /// +0x2C: the factor on the translation of Kazooie's head bone.
    pub neck_stretch: f32,
}

/// T2. The two vectors of the init (`D_80117E90`, `D_80117E9C`: ROM content).
#[derive(Clone, Copy, Debug, Default)]
pub struct BoneOverrideDefaults {
    pub translation: Vec3,
    pub scale: Vec3,
}

impl BoneOverrides {
    /// Sets the switches of the strap angles and of the translation (`func_80098480`).
    ///
    /// The original stores the low byte of each `int` argument; the scale's switch is not
    /// touched (`func_800984F0` turns it on).
    #[doc(alias = "func_80098480")]
    pub fn set_switches(&mut self, angles_on: i32, translation_on: i32) {
        self.angles_on = angles_on as u8;
        self.translation_on = translation_on as u8;
    }

    /// Sets the x rotations of the four strap bones (`func_80098494`).
    #[doc(alias = "func_80098494")]
    pub fn set_angles(&mut self, angles: [f32; 4]) {
        self.angles = angles;
    }

    /// Sets the translation of the backpack's bone (`func_800984CC`).
    #[doc(alias = "func_800984CC")]
    pub fn set_translation(&mut self, translation: &Vec3) {
        self.translation = *translation;
    }

    /// Sets the scale of the backpack's bone and turns the scale's switch on
    /// (`func_800984F0`).
    #[doc(alias = "func_800984F0")]
    pub fn set_scale(&mut self, scale: &Vec3) {
        self.scale_on = 1;
        self.scale = *scale;
    }

    /// Sets the factor on the translation of Kazooie's head bone (`func_80098520`).
    #[doc(alias = "func_80098520")]
    pub fn set_neck_stretch(&mut self, factor: f32) {
        self.neck_stretch = factor;
    }

    /// The init (`func_80098408`): both switches off, the angles zero, the scale and the
    /// translation of the defaults (the scale's switch on), the neck factor one.
    #[doc(alias = "func_80098408")]
    pub fn reset(&mut self, defaults: &BoneOverrideDefaults) {
        self.set_switches(0, 0);
        self.set_angles([0.0; 4]);
        self.set_scale(&defaults.scale);
        self.set_translation(&defaults.translation);
        self.set_neck_stretch(1.0);
    }
}

/// The bones of the Banjo-Kazooie model the overrides write: the four strap bones (x rotation),
/// the backpack's bone (translation, scale) and Kazooie's head (translation).
const STRAP_BONES: [usize; 4] = [0x2C, 0x2D, 0x2E, 0x3D];
const BACKPACK_BONE: usize = 0x3C;
const HEAD_BONE: usize = 0x6C;

/// Writes the player's bone overrides into a pose (`func_80098218`). Only the models 0x607 and
/// 0x608 are touched: the strap angles, the backpack's translation and scale (each if its switch
/// is on; the scale's switch turns itself off when the scale is exactly one on all axes), and the
/// head's translation times the neck factor (if the factor is not exactly one).
///
/// # Panics
///
/// If the pose has no bone of a written index (the original writes beside the pose), and where
/// the player's slot is empty.
#[doc(alias = "func_80098218")]
pub fn apply_bone_overrides<W: PlayersState + PoseAccess>(
    world: &mut W,
    player: PlayerSlot,
    pose: W::Buffer,
) {
    let block = world.player(player);
    if !matches!(block.model.model_id(), 0x607 | 0x608) {
        return;
    }
    let overrides = block.bone_overrides;
    let bones = world.bone_pose_mut(pose);
    if overrides.angles_on != 0 {
        for (bone, angle) in STRAP_BONES.into_iter().zip(overrides.angles) {
            bones.set_rotation_from_euler(bone, &Vec3::new(angle, 0.0, 0.0));
        }
    }
    if overrides.translation_on != 0 {
        bones.set_translation(BACKPACK_BONE, &overrides.translation);
    }
    let mut turn_scale_off = false;
    if overrides.scale_on != 0 {
        let scale = overrides.scale;
        bones.set_scale(BACKPACK_BONE, &scale);
        turn_scale_off = scale.x == scale.y && scale.y == scale.z && scale.z == 1.0;
    }
    if overrides.neck_stretch != 1.0 {
        let head = bones.translation(HEAD_BONE);
        let factor = overrides.neck_stretch;
        bones.set_translation(
            HEAD_BONE,
            &Vec3::new(head.x * factor, head.y * factor, head.z * factor),
        );
    }
    if turn_scale_off {
        world.player_mut(player).bone_overrides.scale_on = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn blank() -> BoneOverrides {
        BoneOverrides {
            angles: [0.0; 4],
            scale: Vec3::ZERO,
            translation: Vec3::ZERO,
            angles_on: 0,
            scale_on: 0,
            translation_on: 0,
            neck_stretch: 1.0,
        }
    }

    #[test]
    fn switches_keep_the_low_byte_and_leave_the_scale_switch() {
        let mut block = blank();
        block.scale_on = 7;
        block.set_switches(0x1_02, -1);
        assert_eq!((block.angles_on, block.translation_on), (2, 0xFF));
        assert_eq!(block.scale_on, 7);
    }

    #[test]
    fn reset_takes_the_defaults_and_turns_the_scale_on() {
        let mut block = blank();
        block.angles = [1.0; 4];
        block.angles_on = 1;
        block.translation_on = 1;
        block.neck_stretch = 3.0;
        let defaults = BoneOverrideDefaults {
            translation: Vec3::new(1.0, 2.0, 3.0),
            scale: Vec3::new(4.0, 5.0, 6.0),
        };
        block.reset(&defaults);
        assert_eq!(block.angles, [0.0; 4]);
        assert_eq!(
            (block.angles_on, block.scale_on, block.translation_on),
            (0, 1, 0)
        );
        assert_eq!(block.translation, defaults.translation);
        assert_eq!(block.scale, defaults.scale);
        assert_eq!(block.neck_stretch, 1.0);
    }

    #[test]
    fn the_neck_factor_is_stored_alone() {
        let mut block = blank();
        block.set_neck_stretch(2.5);
        assert_eq!(block.neck_stretch, 2.5);
        assert_eq!(block.scale_on, 0);
    }

    #[test]
    fn setters_write_only_their_field() {
        let mut block = blank();
        block.set_angles([1.0, 2.0, 3.0, 4.0]);
        block.set_translation(&Vec3::new(5.0, 6.0, 7.0));
        assert_eq!(block.scale_on, 0);
        block.set_scale(&Vec3::new(8.0, 9.0, 10.0));
        assert_eq!(block.angles, [1.0, 2.0, 3.0, 4.0]);
        assert_eq!(block.translation, Vec3::new(5.0, 6.0, 7.0));
        assert_eq!(block.scale, Vec3::new(8.0, 9.0, 10.0));
        assert_eq!(block.scale_on, 1);
    }
}
