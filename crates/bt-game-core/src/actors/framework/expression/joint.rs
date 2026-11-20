//! The joint presets of an expression (`su/expressjoint.c`): wave 4a, group 1
//! (`expression.md` T3 to T5, T11; F23 to F28). Step K1 ports
//! `suexpressjoint_entrypoint_4` ([`apply_joint_pose`]) with the types and
//! the block's getters it needs. Step K1-c1b compares it against the original
//! (`expression_joint.toml` and, through `suexpression_entrypoint_19`,
//! `expression_calls.toml`). The rest of the unit (step R-expression) adds the
//! setters of [`JointBlock`] and the other five functions of the overlay:
//! the preset search ([`ExpressionTables::joint_preset_of`]), the block size
//! ([`ExpressionTables::joint_size`]), [`JointBlock::set_preset`],
//! [`JointBlock::init`] and the per-frame easing ([`JointBlock::ease`]).
//!
//! - **\[D\]** The original's pose rows hold nine floats per weight. The first
//!   three go to the *translation* override (`func_800E0C20`), the second
//!   three to the *rotation* override (`func_800E0AFC`) and the last three to
//!   the scale override (`func_800E0B8C`): the C names its locals the other
//!   way round for the first two (`rot` for the first triple, `trans` for the
//!   second), the plan's T3 follows those names. [`JointBone::poses`] keeps the
//!   order of the floats; [`JointPose`] names the three by what they do.
//! - **\[E\]** The original's preset search (`func_80800000_suexpressjoint`)
//!   is unrolled by four over 22 entries; the port asks for the first preset
//!   whose id matches (`position`), the same answer. The id is compared as the
//!   `s32` the function takes against the preset's `s16`.
//! - **\[E\]** The easing ([`JointBlock::ease`]) takes what the dialog
//!   gives (the speaker's request, the frame's step) from the caller: the
//!   original asks the dialog in the middle of its stores, but its three
//!   answers are plain reads of the dialog's state and no store of the block
//!   lies between them and the fields they depend on.
//! - **\[G\]** The easing reads the pose row the dialog's expression names
//!   (the expression minus one). A row past the preset's rows reads the next
//!   table in the original; the port panics ("expression joint: pose row N
//!   is not a row of the preset"). Latent: the dialog's expressions are
//!   small numbers the scripts give.
//! - **\[G\]** A joint block whose preset index is not a preset of the table
//!   (-1 is what `set_preset` stores for an id without a preset) makes the
//!   original read the entry before or behind the table. Latent: the joint
//!   part is set up by `init` with the model's preset. The port panics
//!   ("expression joint: preset N is not a preset of the table").

use super::{DialogRequest, ExpressionTables, ExpressionWorld};
use crate::actors::framework::array::ActorIndex;
use crate::actors::framework::metrics::bone_matrices_of;
use crate::actors::framework::world::{ActorWorld, ModelRenderWorld};
use bt_core::math::float::truncate_to_u32;
use bt_core::math::scalar::approach;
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
/// weight): a view of the block's bytes from the part's start. Every setter
/// stores at once.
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
        std::array::from_fn(|i| self.float(0xC + 4 * i))
    }

    fn float(&self, at: usize) -> f32 {
        f32::from_be_bytes([
            self.bytes[at],
            self.bytes[at + 1],
            self.bytes[at + 2],
            self.bytes[at + 3],
        ])
    }

    fn set_float(&mut self, at: usize, value: f32) {
        self.bytes[at..at + 4].copy_from_slice(&value.to_be_bytes());
    }

    /// The timer that holds the dialog's pose for a moment after a line
    /// started (+0x00).
    pub fn timer(&self) -> f32 {
        self.float(0)
    }

    /// Stores the timer (+0x00).
    pub fn set_timer(&mut self, timer: f32) {
        self.set_float(0, timer);
    }

    /// Stores the preset's id (+0x04).
    pub fn set_id(&mut self, id: i16) {
        self.bytes[4..6].copy_from_slice(&id.to_be_bytes());
    }

    /// Stores the index of the preset in the table (+0x06); -1 for none.
    pub fn set_preset_index(&mut self, index: i16) {
        self.bytes[6..8].copy_from_slice(&index.to_be_bytes());
    }

    /// Stores the intensity (+0x08).
    pub fn set_intensity(&mut self, intensity: u8) {
        self.bytes[8] = intensity;
    }

    /// Stores weight `index` (+0x0C and on).
    ///
    /// # Panics
    ///
    /// If `index` is 4 or more.
    pub fn set_weight(&mut self, index: usize, weight: f32) {
        assert!(index < MAX_WEIGHTS, "a joint block has four weights");
        self.set_float(0xC + 4 * index, weight);
    }

    /// The sum of the weights as the easing left it (+0x1C).
    pub fn sum(&self) -> f32 {
        self.float(0x1C)
    }

    /// Stores the sum of the weights (+0x1C).
    pub fn set_sum(&mut self, sum: f32) {
        self.set_float(0x1C, sum);
    }

    /// The value byte of weight `index`, 0 to 100 (+0x20 and on): where the
    /// weight stands on its way to the pose row's target.
    pub fn value(&self, index: usize) -> u8 {
        self.bytes[Self::BASE_SIZE + index]
    }

    /// Stores the value byte of weight `index` (+0x20 and on).
    pub fn set_value(&mut self, index: usize, value: u8) {
        self.bytes[Self::BASE_SIZE + index] = value;
    }

    /// Sets the part up for a preset: stores the id and the index of the
    /// preset in the table (-1 for an id that is none). The part is not
    /// otherwise touched.
    #[doc(alias = "suexpressjoint_entrypoint_1")]
    pub fn set_preset(&mut self, tables: &ExpressionTables, id: i16) {
        self.set_id(id);
        let index = tables.joint_preset_of(i32::from(id));
        self.set_preset_index(index.map_or(-1, |index| index as i16));
    }

    /// Initialises the part for a preset: the preset's id and index, intensity
    /// 0, and the first weights' value bytes from the preset's default pose
    /// row. The timer, the weights and their sum are not written (a new block
    /// is zeroed).
    ///
    /// # Panics
    ///
    /// If the id is no preset of the table (the original reads the entry
    /// before the table), and as [`JointBlock::set_preset`].
    #[doc(alias = "suexpressjoint_entrypoint_2")]
    pub fn init(&mut self, tables: &ExpressionTables, id: i16) {
        self.set_preset(tables, id);
        self.set_intensity(0);
        let preset = preset_of(tables, self.preset());
        for i in 0..usize::from(preset.weight_count) {
            self.set_value(i, pose_row(preset, usize::from(preset.default_row))[i]);
        }
    }

    /// One frame of the easing: the weights move towards the pose row the
    /// dialog asks of this part's speaker, or, without a request (the part
    /// does not follow the dialog, or another actor speaks), towards the
    /// preset's default row; the intensity rises to 100 while the dialog
    /// speaks and falls off otherwise.
    ///
    /// `request` is what the dialog gives when it is this part's speaker (the
    /// caller asks the dialog, in the original's order: the speaker, then the
    /// expression, then whether a line started); `delta` is the frame's time
    /// step. The sum of the weights is stored first and each value, weight and
    /// the running sum as it is computed, as the original does; the weights are
    /// normalised by their sum at the end unless it is 0.
    ///
    /// Each value byte moves 15 percent of its way to the target and is cut to
    /// a whole number, so a value below its target stays where it is while the
    /// target lies less than 7 above it (the dead zone is behaviour).
    ///
    /// # Panics
    ///
    /// For a row the preset does not have (see the module's documentation).
    #[doc(alias = "suexpressjoint_entrypoint_3")]
    pub fn ease(&mut self, preset: &JointPreset, request: Option<DialogRequest>, delta: f32) {
        self.set_sum(0.0);
        let mut row = usize::from(preset.default_row);
        if let Some(request) = request {
            // The expression is stored plus one; below the first row it is
            // the default one.
            let asked = request.expression.wrapping_sub(1);
            if let Ok(asked) = usize::try_from(asked) {
                row = asked;
            }
            if request.line_started {
                self.set_timer(0.05);
            }
            if self.timer() > 0.0 {
                self.set_timer(self.timer() - delta);
            } else if self.timer() < 0.0 {
                row = usize::from(preset.default_row);
                self.set_timer(0.0);
            }
            let mut step = f32::from(100 - i16::from(self.intensity())) * 0.2;
            if step < 2.0 {
                step = 2.0;
            }
            let eased = approach(f32::from(self.intensity()), 100.0, step);
            self.set_intensity(truncate_to_u32(eased) as u8);
        } else {
            let intensity = f32::from(self.intensity());
            self.set_intensity(truncate_to_u32(intensity - intensity * 0.2) as u8); // lint: allow(float-as-int) int to narrow integer
        }
        let weight_count = usize::from(preset.weight_count);
        for i in 0..weight_count {
            let target = f32::from(pose_row(preset, row)[i]);
            let value = f32::from(self.value(i));
            self.set_value(i, truncate_to_u32((target - value) * 0.15 + value) as u8); // lint: allow(float-as-int) int to narrow integer
            self.set_weight(i, f32::from(self.value(i)) * 0.01);
            self.set_sum(self.sum() + self.weights()[i]);
        }
        if self.sum() != 0.0 {
            for i in 0..weight_count {
                self.set_weight(i, self.weights()[i] / self.sum());
            }
        }
    }
}

impl ExpressionTables {
    /// The index of the first joint preset with an id, as the original's
    /// search gives it; `None` for an id no preset has (the original's -1).
    #[doc(alias = "func_80800000_suexpressjoint")]
    pub fn joint_preset_of(&self, id: i32) -> Option<usize> {
        self.joints
            .iter()
            .position(|preset| i32::from(preset.id) == id)
    }

    /// The size of the joint part of a block for a preset id: the room for the
    /// base part and a value byte per weight (0x20 plus the preset's weight
    /// count); 0 for an id no preset has.
    #[doc(alias = "suexpressjoint_entrypoint_0")]
    pub fn joint_size(&self, id: i16) -> usize {
        self.joint_preset_of(i32::from(id)).map_or(0, |index| {
            JointBlock::BASE_SIZE + usize::from(self.joints[index].weight_count)
        })
    }
}

/// A row of a preset's pose rows.
///
/// # Panics
///
/// If the preset has no such row.
fn pose_row(preset: &JointPreset, row: usize) -> &[u8; MAX_WEIGHTS] {
    preset
        .rows
        .get(row)
        .unwrap_or_else(|| panic!("expression joint: pose row {row} is not a row of the preset"))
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
pub(super) fn preset_of(tables: &ExpressionTables, index: i16) -> &JointPreset {
    usize::try_from(index)
        .ok()
        .and_then(|index| tables.joints.get(index))
        .unwrap_or_else(|| panic!("expression joint: preset {index} is not a preset of the table"))
}

#[cfg(test)]
mod rest_tests {
    use super::*;
    use std::panic::{AssertUnwindSafe, catch_unwind};

    fn preset(rows: Vec<[u8; 4]>, default_row: u8, weight_count: u8) -> JointPreset {
        JointPreset {
            bones: Vec::new(),
            rows,
            id: 5,
            default_row,
            weight_count,
        }
    }

    fn part() -> Vec<u8> {
        vec![0u8; 0x24]
    }

    #[test]
    fn the_fields_lie_at_their_offsets_big_endian() {
        let mut bytes = part();
        let mut joint = JointBlock::new(&mut bytes);
        joint.set_timer(1.5);
        joint.set_id(-2);
        joint.set_preset_index(3);
        joint.set_intensity(9);
        joint.set_weight(3, 0.25);
        joint.set_sum(2.0);
        joint.set_value(2, 77);
        assert_eq!(&bytes[0..4], &1.5f32.to_be_bytes());
        assert_eq!(&bytes[4..8], &[0xFF, 0xFE, 0, 3]);
        assert_eq!(bytes[8], 9);
        assert_eq!(&bytes[0x18..0x1C], &0.25f32.to_be_bytes());
        assert_eq!(&bytes[0x1C..0x20], &2.0f32.to_be_bytes());
        assert_eq!(bytes[0x22], 77);
        let joint = JointBlock::new(&mut bytes);
        assert_eq!((joint.timer(), joint.id(), joint.preset()), (1.5, -2, 3));
        assert_eq!(joint.weights(), [0.0, 0.0, 0.0, 0.25]);
        assert_eq!((joint.sum(), joint.value(2)), (2.0, 77));
    }

    #[test]
    fn a_new_part_takes_the_default_rows_first_values() {
        let tables = ExpressionTables {
            joints: vec![preset(vec![[1, 2, 3, 4], [10, 20, 30, 40]], 1, 3)],
            ..ExpressionTables::default()
        };
        let mut bytes = part();
        bytes[8] = 55;
        let mut joint = JointBlock::new(&mut bytes);
        joint.init(&tables, 5);
        assert_eq!((joint.id(), joint.preset(), joint.intensity()), (5, 0, 0));
        assert_eq!(
            [joint.value(0), joint.value(1), joint.value(2)],
            [10, 20, 30]
        );
        assert_eq!(joint.value(3), 0);
        joint.set_preset(&tables, 6);
        assert_eq!((joint.id(), joint.preset()), (6, -1));
    }

    #[test]
    #[should_panic(expected = "expression joint: preset -1 is not a preset of the table")]
    fn a_part_without_a_preset_cannot_be_initialised() {
        let mut bytes = part();
        JointBlock::new(&mut bytes).init(&ExpressionTables::default(), 5);
    }

    #[test]
    fn without_a_request_the_intensity_falls_and_the_values_ease_to_the_default_row() {
        let preset = preset(vec![[100, 0, 0, 0]], 0, 2);
        let mut bytes = part();
        let mut joint = JointBlock::new(&mut bytes);
        joint.set_intensity(100);
        joint.set_value(1, 50);
        joint.ease(&preset, None, 0.1);
        // 100 loses a fifth; 0 -> 15 (a sixth of the way is 15.0); 50 -> 42.5.
        assert_eq!(joint.intensity(), 80);
        assert_eq!((joint.value(0), joint.value(1)), (15, 42));
        // The weights are the values over 100, normalised by their sum.
        let (a, b) = (f32::from(15u8) * 0.01, f32::from(42u8) * 0.01);
        let sum = a + b;
        assert_eq!(joint.sum(), sum);
        assert_eq!(&joint.weights()[..2], &[a / sum, b / sum]);
    }

    #[test]
    fn a_request_raises_the_intensity_by_a_fifth_of_the_way_and_at_least_two() {
        let preset = preset(vec![[0; 4], [100, 0, 0, 0]], 0, 1);
        let request = Some(DialogRequest {
            expression: 2,
            line_started: false,
        });
        let mut bytes = part();
        let mut joint = JointBlock::new(&mut bytes);
        joint.set_intensity(50);
        joint.ease(&preset, request, 0.1);
        // The step is (100 - 50) * 0.2 = 10; the pose row is the second.
        assert_eq!(joint.intensity(), 60);
        assert_eq!(joint.value(0), 15);
        joint.set_intensity(99);
        joint.ease(&preset, request, 0.1);
        // The step is 0.2, below the floor of 2: 99 + 2 stops at 100.
        assert_eq!(joint.intensity(), 100);
        joint.set_intensity(100);
        joint.ease(&preset, request, 0.1);
        assert_eq!(joint.intensity(), 100);
        // 255 is above 100: the step is the floor, and the intensity goes down by it.
        joint.set_intensity(255);
        joint.ease(&preset, request, 0.1);
        assert_eq!(joint.intensity(), 253);
    }

    #[test]
    fn the_timer_holds_the_pose_after_a_line_started_and_then_the_default_row_returns() {
        let preset = preset(vec![[0; 4], [100, 0, 0, 0]], 0, 1);
        let mut request = DialogRequest {
            expression: 2,
            line_started: true,
        };
        let mut bytes = part();
        let mut joint = JointBlock::new(&mut bytes);
        joint.ease(&preset, Some(request), 0.01);
        assert_eq!(joint.timer(), 0.05 - 0.01);
        assert_eq!(joint.value(0), 15);
        // The line is going on: the timer counts down and the pose holds.
        request.line_started = false;
        joint.ease(&preset, Some(request), 0.01);
        assert_eq!(joint.timer(), (0.05f32 - 0.01) - 0.01);
        // Below 0 the timer is reset and the default row is back.
        joint.set_timer(-0.5);
        joint.set_value(0, 100);
        joint.ease(&preset, Some(request), 0.01);
        assert_eq!(joint.timer(), 0.0);
        assert_eq!(joint.value(0), 85);
        // An expression of 0 (none) is the default row too.
        request.expression = 0;
        joint.ease(&preset, Some(request), 0.01);
        assert_eq!(joint.value(0), 72);
    }

    #[test]
    fn the_pose_row_is_the_expression_minus_one() {
        let preset = preset(
            vec![[10, 0, 0, 0], [20, 0, 0, 0], [30, 0, 0, 0], [40, 0, 0, 0]],
            0,
            1,
        );
        let request = |expression| {
            Some(DialogRequest {
                expression,
                line_started: false,
            })
        };
        for (expression, expected) in [(1, 1), (2, 3), (3, 4), (4, 6)] {
            let mut bytes = part();
            let mut joint = JointBlock::new(&mut bytes);
            joint.ease(&preset, request(expression), 0.1);
            // 0.15 of the way to 10, 20, 30, 40 (cut): 1, 3, 4, 6.
            assert_eq!(joint.value(0), expected, "expression {expression}");
        }
    }

    #[test]
    fn the_stores_come_in_the_originals_order_up_to_a_stop() {
        // The second row does not exist: the original reads beside the
        // table. The sum was cleared, the timer and the intensity were
        // stored before the weights.
        let preset = preset(vec![[100, 0, 0, 0]], 0, 1);
        let request = Some(DialogRequest {
            expression: 2,
            line_started: true,
        });
        let mut bytes = part();
        let mut joint = JointBlock::new(&mut bytes);
        joint.set_sum(9.0);
        let stopped = catch_unwind(AssertUnwindSafe(|| {
            JointBlock::new(&mut bytes).ease(&preset, request, 0.01);
        }));
        let message = *stopped.unwrap_err().downcast::<String>().unwrap();
        assert_eq!(
            message,
            "expression joint: pose row 1 is not a row of the preset"
        );
        let joint = JointBlock::new(&mut bytes);
        assert_eq!(joint.sum(), 0.0);
        assert_eq!(joint.timer(), 0.05 - 0.01);
        assert_eq!(joint.intensity(), 20);
        assert_eq!(joint.value(0), 0);
    }

    #[test]
    fn a_zero_sum_leaves_the_weights_unnormalised() {
        let preset = preset(vec![[0; 4]], 0, 2);
        let mut bytes = part();
        let mut joint = JointBlock::new(&mut bytes);
        joint.set_weight(0, 0.7);
        joint.ease(&preset, None, 0.1);
        assert_eq!(joint.sum(), 0.0);
        assert_eq!(&joint.weights()[..2], &[0.0, 0.0]);
    }
}
