//! The shared animations of `core2/1EE73D0.c` (`animation.md` T6 to T9;
//! F39 to F46). Step K0-g1 ports none of their functions; the types are
//! declared by step K0-D. The static table of the slots is
//! [`BodyState::shared_animations`](super::super::state::BodyState).

use crate::actors::framework::animation::playback::AnimationEntryFlags;
use crate::actors::framework::components::{AnimationId, BoneMatricesId};
use bt_render::camera::current::MatrixSlot;
use bt_render::model::vertex_instances::InstanceId;

/// The number of shared animations (R-4.11: a fixed table; an index beyond
/// it panics).
pub const SHARED_ANIMATION_COUNT: usize = 11;

/// How a shared animation reaches the vertices (bits 17 and 16 of the table
/// entry's second word; O2: all four values exist in the type).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SharedVertexMode {
    /// 0: the animation poses no vertices.
    None,
    /// 1: the animation uses its own vertex instance.
    OwnInstance,
    /// 2: the animation shares the bone matrices.
    SharedMatrices,
    /// 3: no table entry has it; neither branch runs.
    Unused,
}

/// An entry of the table of shared animations (`D_80124740`, 8 bytes; ROM
/// content, loaded at run time).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SharedAnimationEntry {
    /// The animation's duration.
    pub duration: f32,
    /// The animation asset (14 bits).
    pub animation: u16,
    /// How the animation reaches the vertices.
    pub vertex_mode: SharedVertexMode,
    /// The entry's flags, as the animation table's
    /// ([`AnimationEntryFlags`]).
    pub flags: AnimationEntryFlags,
}

/// A shared animation (0x14 bytes; `D_80136D88`, eleven of them).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SharedAnimationSlot {
    /// The bone matrices (+0x00).
    pub matrices: Option<BoneMatricesId>,
    /// The animation's controller (+0x02).
    pub controller: Option<AnimationId>,
    /// The number of actors that use the animation (+0x04).
    pub users: u8,
    /// Whether the animation was applied this frame (+0x05; O1: only 0
    /// and 1 are stored, and the value is only tested).
    pub applied: bool,
    /// Which buffer of the instance is drawn (+0x06); nothing in the unit
    /// writes it.
    pub instance_buffer: u8,
    /// The vertex instance (+0x08).
    pub instance: Option<InstanceId>,
    /// The model's skinning word saved while the instance is used (+0x0C).
    pub saved_skinning: u32,
    /// The skin matrices (+0x10).
    pub skin_matrices: Option<MatrixSlot>,
}

/// Which shared animation: 0 to 10.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SharedAnimation(pub u8);
