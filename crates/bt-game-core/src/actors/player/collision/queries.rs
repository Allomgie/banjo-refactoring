//! The collision block's getters.
//!
//! Declared by wave 4c's step K0-D; the plan `4c/g4/collision.md` fills it in step by step.
//! Step K0-b (core, level 0) ported the getters that read the block alone (`func_80095870`,
//! `func_8009588C`, `func_80096394`, `func_8009640C`, `func_80096434`, `func_80096440`,
//! `func_8009646C`, `func_800964D0`, `func_8009650C`, `func_80096518`, `func_80096524`,
//! `func_800965D4`); the others (the forwards to the tracker, the rest of the block's own) are the
//! plan's rest.
//!
//! The original's getters take the player and read the block through the word at +0x94; here the
//! block is the receiver. The mover state's fields (the first 0x58 bytes of the block) are 4b's
//! `MoverState`; its names for them are used.

use super::{Medium, PlayerCollision};
use crate::actors::framework::markers::MarkerId;
use crate::world::spatial::SurfaceFlags;
use bt_core::math::vec3::Vec3;

impl<W> PlayerCollision<W> {
    /// The size the sweep uses, as `(lift, radius)` (`func_80095870`: the original hands out the two
    /// floats at +0x04 and +0x08 through its two pointers).
    #[doc(alias = "func_80095870")]
    pub fn size(&self) -> (f32, f32) {
        (self.mover.lift, self.mover.radius)
    }

    /// The surfaces the mover skips (`func_8009588C`).
    #[doc(alias = "func_8009588C")]
    pub fn skip(&self) -> SurfaceFlags {
        self.mover.skip
    }

    /// The frame's whole move (`func_80096394`).
    #[doc(alias = "func_80096394")]
    pub fn displacement(&self) -> Vec3 {
        self.displacement
    }

    /// Whether the player stood in the air the frame before and stands on something now
    /// (`func_8009640C`; the original's last branch returns the register that holds the comparison
    /// "was in the air", which is 0 there).
    #[doc(alias = "func_8009640C")]
    pub fn just_landed(&self) -> bool {
        self.mover.was_on_ground == 0 && self.mover.on_ground != 0
    }

    /// The flags of the contact triangle's copy (`func_80096434`; +0x74).
    #[doc(alias = "func_80096434")]
    pub fn contact_flags(&self) -> SurfaceFlags {
        self.contact_copy.flags
    }

    /// The normal of the contact (`func_80096440`).
    #[doc(alias = "func_80096440")]
    pub fn contact_normal(&self) -> Vec3 {
        self.mover.contact_normal
    }

    /// The three vertices of the contact triangle (`func_8009646C`).
    #[doc(alias = "func_8009646C")]
    pub fn contact_vertices(&self) -> [Vec3; 3] {
        self.mover.contact_vertices
    }

    /// The medium the player is in (`func_800964D0`).
    #[doc(alias = "func_800964D0")]
    pub fn medium(&self) -> Medium {
        self.medium
    }

    /// How many frames running the sweep hit something (`func_8009650C`; the byte at +0x55).
    #[doc(alias = "func_8009650C")]
    pub fn contact(&self) -> u8 {
        self.mover.contact_count
    }

    /// The byte the sweep sets when the player stands on something (`func_80096518`; +0x56).
    #[doc(alias = "func_80096518")]
    pub fn stable(&self) -> u8 {
        self.mover.on_ground
    }

    /// Whether the player is below the water's surface (`func_80096524`).
    #[doc(alias = "func_80096524")]
    pub fn below_water(&self) -> bool {
        self.below_water
    }

    /// The marker the player stands on (`func_800965D4`).
    #[doc(alias = "func_800965D4")]
    pub fn standing_on(&self) -> Option<MarkerId> {
        self.mover.standing_on
    }
}
