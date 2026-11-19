//! The joint presets of an expression (`su/expressjoint.c`): wave 4a, group 1
//! (`expression.md` T3 to T5, T11; F23 to F28). Step K1 ports
//! `suexpressjoint_entrypoint_4` ([`apply_joint_pose`]) with the types and
//! the block's getters it needs; the rest of the unit is later steps'. Step
//! K1-c1b compares it against the original (`expression_joint.toml` and, through
//! `suexpression_entrypoint_19`, `expression_calls.toml`).
//!
//! - **\[D\]** The original's pose rows hold nine floats per weight. The first
//!   three go to the *translation* override (`func_800E0C20`), the second
//!   three to the *rotation* override (`func_800E0AFC`) and the last three to
//!   the scale override (`func_800E0B8C`): the C names its locals the other
//!   way round for the first two (`rot` for the first triple, `trans` for the
//!   second), the plan's T3 follows those names. [`JointBone::poses`] keeps the
//!   order of the floats; [`JointPose`] names the three by what they do.
//! - **\[G\]** A joint block whose preset index is not a preset of the table
//!   (-1 is what `set_preset` stores for an id without a preset) makes the
//!   original read the entry before or behind the table. Latent: the joint
//!   part is set up by `init` with the model's preset. The port panics
//!   ("expression joint: preset N is not a preset of the table").

use super::{ExpressionTables, ExpressionWorld};
use crate::actors::framework::array::ActorIndex;
use crate::actors::framework::metrics::bone_matrices_of;
use crate::actors::framework::world::{ActorWorld, ModelRenderWorld};
use bt_core::math::vec3::Vec3;
use bt_render::model::bone_overrides::OverrideKind;

/// The number of weights a joint block holds (the block has room for four).
pub const MAX_WEIGHTS: usize = 4;

/// What the nine floats of a pose row do (T3): the three triples of a row, by
/// index into [`JointBone::poses`]'s element.
pub struct JointPose;

impl JointPose {
    /// The first triple: the offset of the translation override.
    pub const TRANSLATION: usize = 0;
    /// The second triple: the angles of the rotation override.
    pub const ROTATION: usize = 1;
    /// The third triple: the scale override.
    pub const SCALE: usize = 2;
}

/// A bone of a joint preset (8 bytes and its poses).
#[derive(Clone, Debug, PartialEq)]
pub struct JointBone {
    /// The bone the overrides go to.
    pub bone: u8,
    /// Which of the three overrides add with the intensity (the others
    /// subtract it).
    pub signs: JointSigns,
    /// One pose per weight: three triples in the order of the nine floats
    /// ([`JointPose`]).
    pub poses: Vec<[Vec3; 3]>,
}

/// The sign flags of a joint bone (+0x01).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct JointSigns(pub u8);

impl JointSigns {
    /// Bit 0: the rotation override takes the intensity as it is.
    pub const FIRST_POSITIVE: u8 = 1;
    /// Bit 1: the translation override takes the intensity as it is.
    pub const SECOND_POSITIVE: u8 = 2;
    /// Bit 2: the scale override takes the intensity as it is.
    pub const THIRD_POSITIVE: u8 = 4;

    /// Whether any bit of the flag is set.
    pub fn has(self, flag: u8) -> bool {
        self.0 & flag != 0
    }
}

/// A joint preset (0x10 bytes; `D_80801818`, 22 of them).
#[derive(Clone, Debug, PartialEq)]
pub struct JointPreset {
    /// The bones the preset moves.
    pub bones: Vec<JointBone>,
    /// The pose rows: the target of each weight, 0 to 100.
    pub rows: Vec<[u8; MAX_WEIGHTS]>,
    /// The preset's id.
    pub id: i16,
    /// The row the dialog's expression 0 gives.
    pub default_row: u8,
    /// How many of the four weights the preset uses.
    pub weight_count: u8,
}

/// The joint part of an actor's expression block (0x20 bytes and a byte per
/// weight): a view of the block's bytes from the part's start. The unit's
/// rest adds the setters.
pub struct JointBlock<'a> {
    bytes: &'a mut [u8],
}

impl<'a> JointBlock<'a> {
    /// The size of the part without the value bytes.
    pub const BASE_SIZE: usize = 0x20;

    /// The view of the part's bytes.
    pub fn new(bytes: &'a mut [u8]) -> JointBlock<'a> {
        JointBlock { bytes }
    }

    fn half(&self, at: usize) -> i16 {
        i16::from_be_bytes([self.bytes[at], self.bytes[at + 1]])
    }

    /// The id of the preset the block was set up with (+0x04).
    pub fn id(&self) -> i16 {
        self.half(4)
    }

    /// The index of the preset in the table (+0x06); -1 for no preset.
    pub fn preset(&self) -> i16 {
        self.half(6)
    }

    /// How strongly the pose is applied, 0 to 100 (+0x08).
    pub fn intensity(&self) -> u8 {
        self.bytes[8]
    }

    /// The four weights (+0x0C).
    pub fn weights(&self) -> [f32; MAX_WEIGHTS] {
        std::array::from_fn(|i| {
            let at = 0xC + 4 * i;
            f32::from_be_bytes([
                self.bytes[at],
                self.bytes[at + 1],
                self.bytes[at + 2],
                self.bytes[at + 3],
            ])
        })
    }
}

/// Applies the joint pose of the actor's expression to its bones: for each
/// bone of the preset, the weighted sums of the three triples of the pose
/// rows, as a rotation, a translation and a scale override, in this order,
/// each with the intensity (or its negative, by the bone's sign flags).
/// Without a list of bone overrides on the actor's bone matrices the
/// overrides go nowhere (the up-call is made with none).
///
/// # Panics
///
/// If the actor has no expression with a joint part, no marker, or a preset
/// index outside the table (see the module's documentation).
#[doc(alias = "suexpressjoint_entrypoint_4")]
pub fn apply_joint_pose<W>(world: &mut W, actor: ActorIndex)
where
    W: ActorWorld + ExpressionWorld + ModelRenderWorld,
{
    let (preset_index, intensity, weights) = {
        let mut block = world
            .actors_mut()
            .get_mut(actor)
            .expression()
            .expect("an actor that applies a joint pose has an expression");
        let joint = block
            .joint()
            .expect("an actor that applies a joint pose has a joint part");
        (joint.preset(), joint.intensity(), joint.weights())
    };
    let intensity = f32::from(intensity) * 0.01;
    let overrides = {
        let matrices = bone_matrices_of(world.framework(), actor);
        world.bone_overrides(matrices)
    };
    let preset = preset_of(world.expression_tables(), preset_index).clone();
    for bone in &preset.bones {
        let mut translation = [0.0f32; 3];
        let mut rotation = [0.0f32; 3];
        let mut scale = [0.0f32; 3];
        for axis in 0..3 {
            for (k, weight) in weights
                .iter()
                .enumerate()
                .take(usize::from(preset.weight_count))
            {
                let pose = &bone.poses[k];
                translation[axis] += component(&pose[JointPose::TRANSLATION], axis) * weight;
                rotation[axis] += component(&pose[JointPose::ROTATION], axis) * weight;
                scale[axis] += component(&pose[JointPose::SCALE], axis) * weight;
            }
        }
        let [translation, rotation, scale] =
            [translation, rotation, scale].map(|[x, y, z]| Vec3 { x, y, z });
        let signed = |flag: u8| {
            if bone.signs.has(flag) {
                intensity
            } else {
                -intensity
            }
        };
        world.add_bone_override(
            overrides,
            OverrideKind::Rotation,
            bone.bone,
            signed(JointSigns::FIRST_POSITIVE),
            rotation,
        );
        world.add_bone_override(
            overrides,
            OverrideKind::Translation,
            bone.bone,
            signed(JointSigns::SECOND_POSITIVE),
            translation,
        );
        world.add_bone_override(
            overrides,
            OverrideKind::Scale,
            bone.bone,
            signed(JointSigns::THIRD_POSITIVE),
            scale,
        );
    }
}

/// A component of a vector by its axis (0, 1, 2).
fn component(vector: &Vec3, axis: usize) -> f32 {
    [vector.x, vector.y, vector.z][axis]
}

/// The preset of an index of the table.
///
/// # Panics
///
/// If the index is not a preset of the table.
fn preset_of(tables: &ExpressionTables, index: i16) -> &JointPreset {
    usize::try_from(index)
        .ok()
        .and_then(|index| tables.joints.get(index))
        .unwrap_or_else(|| panic!("expression joint: preset {index} is not a preset of the table"))
}
