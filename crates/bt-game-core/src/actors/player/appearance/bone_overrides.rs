//! The bone overrides (`BoneOverrides`, `core2/1E71B00.c`).
//!
//! Declared by wave 4c's step K0-D; the plan `4c/g5/pose.md` fills it in. Step K0-c ports the four
//! setters that write the block alone (`func_80098480`, `func_80098494`, `func_800984CC`,
//! `func_800984F0`, level 0): each is a method of the block, which the original reaches through
//! the player's word at +0xAC. The functions that need the pose or the model (`func_80098218`
//! and the rest of the plan) are not part of this step.
//!
//! Equivalence decisions:
//! - The two vector setters of the original (`func_800984CC`, `func_800984F0`) read the vector
//!   from the register of their second argument, which their callers (`func_80098408`) load
//!   with a ROM vector; the port takes the vector explicitly.
//! - A switch is a byte in the original, the setter stores the low byte of its `int` argument.

use bt_core::math::vec3::Vec3;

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
