//! The expression of an actor's face (`overlays/su/expression.c`,
//! `expressjoint.c`, `expressmorph.c`): wave 4a, group 1 (`expression.md`,
//! §6). Filled by that unit: the model table, the header of an actor's
//! expression block, the look-at and the component's acquire, release and
//! update. [`joint`] and [`morph`] hold the two kinds of presets.
//!
//! Step K0-g1 ports `func_80800CF4_suexpression` ([`ExpressionModels::get`])
//! and `suexpression_entrypoint_20` ([`Actor::expression`]). Step K1 ports
//! `suexpression_entrypoint_1` ([`ExpressionModels::override_capacity`]),
//! `suexpression_entrypoint_19` ([`apply_look_at`]),
//! `suexpressjoint_entrypoint_4` ([`joint::apply_joint_pose`]) and
//! `suexpressmorph_entrypoint_2` with `suexpression_entrypoint_11`
//! ([`morph::apply_morph`]), with the getters of the block they read
//! ([`ExpressionBlock`]'s header and its two parts) and the types of the
//! tables ([`ExpressionTables`]). The setters and the rest of the unit are
//! later steps'. Step K1-c1b compares the four draw-time functions against the
//! original (specifications `expression_calls.toml`, `expression_joint.toml`
//! and `expression_morph.toml`); no function of the port changed in that step.
//!
//! - **\[E\]** The model table `D_80800D60_suexpression` is ROM content (200
//!   rows of 6 bytes in the overlay's data); `bt_game` loads it into
//!   [`ExpressionModels`] (Q-g1-13). The original's rows past `MODEL_COUNT`
//!   are not rows: `get` answers `None` for a model outside
//!   `FIRST_MODEL..FIRST_MODEL + MODEL_COUNT`.
//! - **\[A\]** The loaded table holds at least `MODEL_COUNT` rows; the
//!   original reads its data table without a bound check of its own.

use super::array::{Actor, ActorIndex};
use super::world::{ActorWorld, ModelRenderWorld};
use crate::actors::framework::animation::posing::bone_overrides_of;
use bt_core::math::vec3::Vec3;
use bt_render::model::bone_overrides::OverrideKind;

pub mod joint;
pub mod morph;

use joint::{JointBlock, JointPreset};
use morph::{MorphBlock, MorphPreset};

/// A row of the model table: what the look-at needs of a model with a
/// face.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ExpressionModel {
    /// The height of the head above the actor's position, in whole units,
    /// at scale 1 (+0x00).
    pub head_height: i16,
    /// The point of the actor's point buffer the head is at (+0x02); -1 for
    /// none.
    pub head_point: i16,
    /// The capacity of the list of bone overrides the model gets (+0x04).
    pub override_capacity: u8,
}

/// The model table: a row per model from [`FIRST_MODEL`](Self::FIRST_MODEL)
/// on (`D_80800D60_suexpression`; ROM content, loaded at run time).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ExpressionModels(pub Vec<ExpressionModel>);

impl ExpressionModels {
    /// The first model with a row (the code's constant).
    pub const FIRST_MODEL: i32 = 0xC;
    /// The number of models with a row (the code's constant).
    pub const MODEL_COUNT: u32 = 0xC6;

    /// The row of a model; `None` for a model outside the table.
    ///
    /// # Panics
    ///
    /// If the loaded table is shorter than [`MODEL_COUNT`](Self::MODEL_COUNT)
    /// rows.
    #[doc(alias = "func_80800CF4_suexpression")]
    pub fn get(&self, model: i32) -> Option<&ExpressionModel> {
        let index = model.wrapping_sub(Self::FIRST_MODEL) as u32;
        if index >= Self::MODEL_COUNT {
            return None;
        }
        Some(&self.0[index as usize])
    }
}

impl ExpressionModels {
    /// The capacity of the list of bone overrides a model gets: the row's
    /// byte (+0x04); 0 for a model without a row. Only the low byte of a model
    /// id is looked up (the original's parameter is a `u8`).
    #[doc(alias = "suexpression_entrypoint_1")]
    pub fn override_capacity(&self, model: u8) -> u32 {
        self.get(i32::from(model))
            .map_or(0, |row| u32::from(row.override_capacity))
    }
}

/// The three tables of the expression, loaded from the ROM by `bt_game`
/// (ROM content; Q-g1-13).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExpressionTables {
    /// The model table.
    pub models: ExpressionModels,
    /// The joint presets (`D_80801818_suexpressjoint`).
    pub joints: Vec<JointPreset>,
    /// The morph presets (`D_80801320_suexpressmorph`).
    pub morphs: Vec<MorphPreset>,
}

/// The tables of the expression, as the world holds them.
pub trait ExpressionWorld {
    /// The tables (ROM content, loaded by `bt_game`).
    fn expression_tables(&self) -> &ExpressionTables;
}

/// A view of an actor's expression block, the local-data block the kind keeps
/// its expression in: the header (0x14 bytes), then the morph and joint
/// parts. The unit's rest adds the setters.
pub struct ExpressionBlock<'a> {
    bytes: &'a mut [u8],
}

impl<'a> ExpressionBlock<'a> {
    /// The size of the header.
    pub const HEADER_SIZE: usize = 0x14;

    /// The view of a block's bytes.
    pub fn new(bytes: &'a mut [u8]) -> ExpressionBlock<'a> {
        ExpressionBlock { bytes }
    }

    fn half(&self, at: usize) -> i16 {
        i16::from_be_bytes([self.bytes[at], self.bytes[at + 1]])
    }

    /// The offset of the joint part from the block's start (+0x00); 0 for
    /// none.
    pub fn joint_offset(&self) -> i16 {
        self.half(0)
    }

    /// The offset of the morph part from the block's start (+0x02); 0 for
    /// none.
    pub fn morph_offset(&self) -> i16 {
        self.half(2)
    }

    /// How far the head is turned to the side, in whole degrees (+0x04).
    pub fn look_yaw(&self) -> i16 {
        self.half(4)
    }

    /// The limit of the yaw (+0x06).
    pub fn yaw_limit(&self) -> i16 {
        self.half(6)
    }

    /// How far the head is turned up or down, in whole degrees (+0x08).
    pub fn look_pitch(&self) -> i16 {
        self.half(8)
    }

    /// The limit of the pitch (+0x0A).
    pub fn pitch_limit(&self) -> i16 {
        self.half(0xA)
    }

    /// The low byte of the model (+0x0D): what the model table is indexed by.
    pub fn model(&self) -> u8 {
        self.bytes[0xD]
    }

    /// The head's shares of the yaw and the pitch, in percent (+0x10, +0x11);
    /// the rest goes to the neck.
    pub fn head_shares(&self) -> (u8, u8) {
        (self.bytes[0x10], self.bytes[0x11])
    }

    /// Whether any of the four look fields is not 0.
    pub fn is_looking(&self) -> bool {
        self.look_yaw() != 0
            || self.yaw_limit() != 0
            || self.look_pitch() != 0
            || self.pitch_limit() != 0
    }

    /// The joint part; `None` without one.
    ///
    /// # Panics
    ///
    /// If the offset lies beyond the block.
    pub fn joint(&mut self) -> Option<JointBlock<'_>> {
        let offset = usize::try_from(self.joint_offset())
            .ok()
            .filter(|o| *o != 0)?;
        Some(JointBlock::new(&mut self.bytes[offset..]))
    }

    /// The morph part; `None` without one.
    ///
    /// # Panics
    ///
    /// If the offset lies beyond the block.
    pub fn morph(&mut self) -> Option<MorphBlock<'_>> {
        let offset = usize::try_from(self.morph_offset())
            .ok()
            .filter(|o| *o != 0)?;
        Some(MorphBlock::new(&mut self.bytes[offset..]))
    }

    /// The block's bytes.
    pub fn bytes(&self) -> &[u8] {
        self.bytes
    }

    /// The block's bytes, to change them.
    pub fn bytes_mut(&mut self) -> &mut [u8] {
        self.bytes
    }
}

impl Actor {
    /// The actor's expression block: the local-data block its expression slot
    /// names; `None` for an actor without an expression, or whose slot has no
    /// block.
    #[doc(alias = "suexpression_entrypoint_20")]
    pub fn expression(&mut self) -> Option<ExpressionBlock<'_>> {
        let slot = self.components.expression_slot()?;
        self.local_data_mut(slot).map(ExpressionBlock::new)
    }
}

/// Applies the look-at of the actor's expression as bone overrides: makes
/// (or finds) the list of bone overrides of the actor's bone matrices, with
/// the capacity the model table gives, applies the joint pose, and, if the
/// head is turned, adds two rotation overrides, on the bones 0x12 and 1, by
/// the head's and the neck's shares of the pitch and the yaw (the angles in
/// percent, the pitch negated). Nothing happens without a list.
///
/// # Panics
///
/// If the actor has no expression or no marker, and as
/// [`joint::apply_joint_pose`].
#[doc(alias = "suexpression_entrypoint_19")]
pub fn apply_look_at<W>(world: &mut W, actor: ActorIndex)
where
    W: ActorWorld + ExpressionWorld + ModelRenderWorld,
{
    let (model, joint_offset, looking, yaw, pitch, shares) = {
        let block = world
            .actors_mut()
            .get_mut(actor)
            .expression()
            .expect("an actor that applies its look-at has an expression");
        (
            block.model(),
            block.joint_offset(),
            block.is_looking(),
            block.look_yaw(),
            block.look_pitch(),
            block.head_shares(),
        )
    };
    let capacity = world.expression_tables().models.override_capacity(model);
    let marker = world
        .actors()
        .get(actor)
        .marker
        .expect("the actor has a marker");
    let Some(overrides) = bone_overrides_of(world, marker, capacity) else {
        return;
    };
    if joint_offset != 0 {
        joint::apply_joint_pose(world, actor);
    }
    if looking {
        let (yaw_share, pitch_share) = (i32::from(shares.0), i32::from(shares.1));
        let (yaw, pitch) = (i32::from(yaw), i32::from(pitch));
        let head = Vec3 {
            x: ((-pitch * pitch_share) as f32) * 0.01,
            y: ((yaw * yaw_share) as f32) * 0.01,
            z: 0.0,
        };
        world.add_bone_override(Some(overrides), OverrideKind::Rotation, 0x12, 1.0, head);
        let neck = Vec3 {
            x: ((-pitch * (100 - pitch_share)) as f32) * 0.01,
            y: ((yaw * (100 - yaw_share)) as f32) * 0.01,
            z: 0.0,
        };
        world.add_bone_override(Some(overrides), OverrideKind::Rotation, 1, 1.0, neck);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn table() -> ExpressionModels {
        ExpressionModels(
            (0..ExpressionModels::MODEL_COUNT as i16)
                .map(|i| ExpressionModel {
                    head_height: i,
                    head_point: -i,
                    override_capacity: i as u8,
                })
                .collect(),
        )
    }

    #[test]
    fn a_model_has_a_row_between_c_and_d1() {
        let models = table();
        assert_eq!(models.get(0xB), None);
        assert_eq!(models.get(0xC).map(|row| row.head_height), Some(0));
        assert_eq!(
            models.get(0xC + 0xC5).map(|row| row.head_height),
            Some(0xC5)
        );
        assert_eq!(models.get(0xC + 0xC6), None);
        assert_eq!(models.get(0xD2), None);
        assert_eq!(models.get(-1), None);
        assert_eq!(models.get(i32::MIN), None);
        assert_eq!(models.get(i32::MAX), None);
    }

    #[test]
    fn the_expression_is_the_block_of_the_slot() {
        let mut actor = Actor::default();
        assert!(actor.expression().is_none());
        actor.local_data[1] = Some(vec![1, 2, 3, 4]);
        actor.components.set_expression_slot(Some(1));
        assert_eq!(
            actor.expression().map(|block| block.bytes().to_vec()),
            Some(vec![1, 2, 3, 4])
        );
        // A slot without a block.
        actor.components.set_expression_slot(Some(2));
        assert!(actor.expression().is_none());
        // The slot is stored plus one in two bits: the value 3 is slot 2.
        actor.local_data[2] = Some(vec![9]);
        assert!(actor.expression().is_some());
    }
}

#[cfg(test)]
mod k1_tests {
    use super::*;

    #[test]
    fn the_override_capacity_is_the_rows_fifth_byte_and_0_without_a_row() {
        let mut models = ExpressionModels(vec![ExpressionModel::default(); 0xC6]);
        models.0[3].override_capacity = 7;
        assert_eq!(models.override_capacity(0xC + 3), 7);
        assert_eq!(models.override_capacity(0xB), 0);
        assert_eq!(models.override_capacity(0xFF), 0);
    }

    #[test]
    fn any_one_of_the_four_look_fields_makes_the_head_turn() {
        for at in [4, 6, 8, 0xA] {
            let mut bytes = vec![0u8; 0x14];
            let mut block = ExpressionBlock::new(&mut bytes);
            assert!(!block.is_looking());
            block.bytes_mut()[at + 1] = 1;
            assert!(block.is_looking(), "the field at +{at:#x}");
        }
        let mut bytes = vec![0u8; 0x14];
        bytes[4..12].copy_from_slice(&[0, 1, 0, 2, 0, 3, 0, 4]);
        let block = ExpressionBlock::new(&mut bytes);
        assert_eq!(
            (
                block.look_yaw(),
                block.yaw_limit(),
                block.look_pitch(),
                block.pitch_limit()
            ),
            (1, 2, 3, 4)
        );
    }

    #[test]
    fn the_header_is_read_big_endian_and_the_parts_start_at_their_offsets() {
        let mut bytes = vec![0u8; 0x60];
        bytes[0..2].copy_from_slice(&0x20i16.to_be_bytes());
        bytes[2..4].copy_from_slice(&0x40i16.to_be_bytes());
        bytes[4..6].copy_from_slice(&(-3i16).to_be_bytes());
        bytes[8..10].copy_from_slice(&7i16.to_be_bytes());
        bytes[0xD] = 0xC5;
        bytes[0x10] = 30;
        bytes[0x11] = 60;
        bytes[0x20 + 8] = 50;
        bytes[0x40 + 6] = 2;
        let mut block = ExpressionBlock::new(&mut bytes);
        assert_eq!((block.look_yaw(), block.look_pitch()), (-3, 7));
        assert_eq!(block.model(), 0xC5);
        assert_eq!(block.head_shares(), (30, 60));
        assert!(block.is_looking());
        assert_eq!(block.joint().map(|joint| joint.intensity()), Some(50));
        assert_eq!(block.morph().map(|morph| morph.enabled()), Some(2));
        let mut empty = vec![0u8; 0x14];
        let mut block = ExpressionBlock::new(&mut empty);
        assert!(block.joint().is_none() && block.morph().is_none());
        assert!(!block.is_looking());
    }
}
