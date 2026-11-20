//! The morph presets of an expression (`su/expressmorph.c`): wave 4a, group 1
//! (`expression.md` T6, T7, T12; F29 to F37). Step K1 ports
//! `suexpressmorph_entrypoint_2` ([`apply_morph`], which is also
//! `suexpression_entrypoint_11`: that one only forwards to it) with the types
//! and the block's getters it needs. Step K1-c1b compares it against both
//! originals (`expression_morph.toml` for `suexpressmorph_entrypoint_2`,
//! `expression_calls.toml` for `suexpression_entrypoint_11`). The rest of the
//! unit (step R-expression) adds the setters of [`MorphBlock`] and the other
//! functions of the overlay: the preset search
//! ([`ExpressionTables::morph_preset_of`]), the block size
//! ([`ExpressionTables::morph_size`]), [`MorphBlock::set_preset`],
//! [`MorphBlock::set_enabled`], [`MorphBlock::init`], and the per-frame
//! update ([`MorphBlock::update`] with [`MorphBlock::choose_targets`] and
//! [`MorphBlock::blend`]).
//!
//! - **\[E\]** The preset search is the first preset whose id matches
//!   (`position`; the original unrolls it by four over 17 entries). The id is
//!   compared as the `s32` the function takes against the preset's `s16`.
//! - **\[E\]** The update takes what the dialog gives (the speaker's request,
//!   the frame's step) from the caller, as the joint part's easing does; see
//!   [`MorphBlock::choose_targets`]. The block's weights and hold timers lie
//!   one after the other from +0x08, as many of each as the preset has
//!   weights.
//! - **\[G\]** A line that started for this part's speaker with a voice key
//!   no row of the preset has: the original reads the row before the table.
//!   Unreachable: every portrait's voice keys have a morph row, checked over
//!   the 17 presets (Q-g1-12; all presets have the keys 0 to 3, and the
//!   dialog's expression plus one is a key). The port panics ("expression
//!   morph: no row for the speaker's voice key"). The same read happens
//!   without a started line; the port panics there too.
//! - **\[G\]** A row of the block (+0x05) the preset does not have: the
//!   original reads beyond the preset's rows; the port panics ("expression
//!   morph: row N is not a row of the preset"). The row is 0 (`init`) and
//!   nothing else stores it.
//!
//! - **\[G\]** A morph block whose preset index is not a preset of the table
//!   makes the original read the entry before or behind the table. Latent:
//!   the morph part is set up with the model's preset. The port panics
//!   ("expression morph: preset N is not a preset of the table").

use super::DialogRequest;
use super::{ExpressionTables, ExpressionWorld};
use crate::actors::framework::array::ActorIndex;
use crate::actors::framework::model::cached_model_of;
use crate::actors::framework::vertices::vertices_for;
use crate::actors::framework::world::{ActorWorld, ModelRenderWorld, ModelWorld};
use bt_assets::model::Section;

/// The number of weights a morph block holds.
pub const MAX_WEIGHTS: usize = 4;

/// A row of a morph preset (0x24 bytes): the targets the weights move to for
/// the speaker's voice key, and how long they are held.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MorphRow {
    /// The voice key the row answers to.
    pub key: i16,
    /// The weights' targets; -1.0 leaves a weight alone.
    pub targets: [f32; MAX_WEIGHTS],
    /// How long each weight is held.
    pub holds: [f32; MAX_WEIGHTS],
}

/// A morph preset (0xC bytes; `D_80801320`, 17 of them).
#[derive(Clone, Debug, PartialEq)]
pub struct MorphPreset {
    /// The rows.
    pub rows: Vec<MorphRow>,
    /// The preset's id.
    pub id: i16,
    /// How many of the four weights the preset uses.
    pub weight_count: u8,
    /// Whether the morphed vertices are transformed by the bone matrices
    /// (+0x08, only tested).
    pub transforms_vertices: bool,
}

/// The morph part of an actor's expression block (8 bytes, then two floats per
/// weight): a view of the block's bytes from the part's start. Every setter
/// stores at once.
pub struct MorphBlock<'a> {
    bytes: &'a mut [u8],
}

impl<'a> MorphBlock<'a> {
    /// The size of the part without the weights.
    pub const BASE_SIZE: usize = 8;

    /// The view of the part's bytes.
    pub fn new(bytes: &'a mut [u8]) -> MorphBlock<'a> {
        MorphBlock { bytes }
    }

    /// The id of the preset the block was set up with (+0x00).
    pub fn id(&self) -> i16 {
        i16::from_be_bytes([self.bytes[0], self.bytes[1]])
    }

    /// The index of the preset in the table (+0x02).
    pub fn preset(&self) -> i16 {
        i16::from_be_bytes([self.bytes[2], self.bytes[3]])
    }

    /// Whether the morph is applied (+0x06; raw: any value but 0 runs it
    /// and is passed on to the morph).
    pub fn enabled(&self) -> u8 {
        self.bytes[6]
    }

    /// The first `count` weights (+0x08); the others are 0.
    pub fn weights(&self, count: usize) -> [f32; MAX_WEIGHTS] {
        std::array::from_fn(|i| {
            if i >= count {
                0.0
            } else {
                self.float(8 + 4 * i)
            }
        })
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

    /// The row of the preset the block's own targets start from (+0x05).
    pub fn row(&self) -> u8 {
        self.bytes[5]
    }

    /// Stores the row (+0x05).
    pub fn set_row(&mut self, row: u8) {
        self.bytes[5] = row;
    }

    /// Stores the preset's id (+0x00).
    pub fn set_id(&mut self, id: i16) {
        self.bytes[0..2].copy_from_slice(&id.to_be_bytes());
    }

    /// Stores the index of the preset in the table (+0x02); -1 for none.
    pub fn set_preset_index(&mut self, index: i16) {
        self.bytes[2..4].copy_from_slice(&index.to_be_bytes());
    }

    /// Stores weight `index` (+0x08 and on).
    pub fn set_weight(&mut self, index: usize, weight: f32) {
        self.set_float(8 + 4 * index, weight);
    }

    /// How long weight `index` is still held, of a preset with `count`
    /// weights: the hold timers follow the weights (+0x08 + 4 * `count` and
    /// on).
    pub fn hold(&self, count: usize, index: usize) -> f32 {
        self.float(8 + 4 * (count + index))
    }

    /// Stores the hold timer of weight `index` of a preset with `count`
    /// weights.
    pub fn set_hold(&mut self, count: usize, index: usize, hold: f32) {
        self.set_float(8 + 4 * (count + index), hold);
    }

    /// Sets the part up for a preset: stores the id and the index of the
    /// preset in the table (-1 for an id that is none). The part is not
    /// otherwise touched.
    #[doc(alias = "suexpressmorph_entrypoint_3")]
    pub fn set_preset(&mut self, tables: &ExpressionTables, id: i16) {
        self.set_id(id);
        let index = tables.morph_preset_of(i32::from(id));
        self.set_preset_index(index.map_or(-1, |index| index as i16));
    }

    /// Stores whether the morph is applied (+0x06; the byte as it comes: it is
    /// passed on to the morph renderer, see [`MorphBlock::enabled`]).
    #[doc(alias = "suexpressmorph_entrypoint_4")]
    pub fn set_enabled(&mut self, enabled: u8) {
        self.bytes[6] = enabled;
    }

    /// Initialises the part for a preset: the preset's id and index, row 0,
    /// enabled (1), and every weight and hold timer 0.
    ///
    /// # Panics
    ///
    /// If the id is no preset of the table (the original reads the entry
    /// before the table).
    #[doc(alias = "suexpressmorph_entrypoint_5")]
    pub fn init(&mut self, tables: &ExpressionTables, id: i16) {
        self.set_preset(tables, id);
        self.set_row(0);
        self.set_enabled(1);
        let count = usize::from(preset_of(tables, self.preset()).weight_count);
        for i in 0..count {
            self.set_weight(i, 0.0);
            self.set_hold(count, i, 0.0);
        }
    }

    /// One frame of the update: the targets start from the block's own row,
    /// the dialog's request may raise some of them
    /// ([`MorphBlock::choose_targets`]), and the weights follow
    /// ([`MorphBlock::blend`]).
    ///
    /// # Panics
    ///
    /// For a row of the block the preset does not have (see the module's
    /// documentation), and as [`MorphBlock::choose_targets`].
    #[doc(alias = "suexpressmorph_entrypoint_1")]
    pub fn update(&mut self, preset: &MorphPreset, request: Option<DialogRequest>, delta: f32) {
        let own = own_row(preset, self.row());
        let mut targets = [0.0f32; MAX_WEIGHTS];
        for (i, target) in targets
            .iter_mut()
            .enumerate()
            .take(usize::from(preset.weight_count))
        {
            *target = own.targets[i];
        }
        if let Some(request) = request {
            self.choose_targets(preset, &mut targets, request);
        }
        self.blend(preset, &mut targets, delta);
    }

    /// While this part's actor is the dialog's speaker: raises the targets to
    /// the row of the speaker's voice key (the last row whose key is the
    /// dialog's expression plus one). A weight whose target in the row is -1.0
    /// is left alone. With a line started this frame a weight is only taken
    /// when its hold timer has run below the row's hold, and then the timer is
    /// set to the row's hold; without one every weight with a target takes it.
    ///
    /// `request` is what the dialog gives for the speaker (the caller asks the
    /// dialog and calls this only when the part's id is the speaker).
    ///
    /// # Panics
    ///
    /// If the preset has no row for the key and a weight would read it ("expression
    /// morph: no row for the speaker's voice key"; unreachable, see the
    /// module's documentation).
    #[doc(alias = "func_808002BC_suexpressmorph")]
    pub fn choose_targets(
        &mut self,
        preset: &MorphPreset,
        targets: &mut [f32; MAX_WEIGHTS],
        request: DialogRequest,
    ) {
        let key = request.expression.wrapping_add(1);
        let matching = preset
            .rows
            .iter()
            .rposition(|row| i32::from(row.key) == key);
        let count = usize::from(preset.weight_count);
        for (i, target) in targets.iter_mut().enumerate().take(count) {
            let row = matching
                .map(|row| &preset.rows[row])
                .unwrap_or_else(|| panic!("expression morph: no row for the speaker's voice key"));
            if row.targets[i] == -1.0 {
                continue;
            }
            if !request.line_started {
                *target = row.targets[i];
            } else if self.hold(count, i) < row.holds[i] {
                self.set_hold(count, i, row.holds[i]);
                *target = row.targets[i];
            }
        }
    }

    /// Moves the weights towards the targets, 20 percent of the way each
    /// frame, and counts the hold timers down: a weight whose hold timer is 0
    /// or less takes the target from the block's own row first (overriding
    /// what [`MorphBlock::choose_targets`] raised); one that is held counts its
    /// timer down by `delta` and keeps its target. A weight is kept within 0
    /// to 1 only on the side it moves towards (a falling weight is clamped at
    /// 0, a rising one at 1).
    ///
    /// # Panics
    ///
    /// For a row of the block the preset does not have (see the module's
    /// documentation).
    #[doc(alias = "func_808000EC_suexpressmorph")]
    pub fn blend(&mut self, preset: &MorphPreset, targets: &mut [f32; MAX_WEIGHTS], delta: f32) {
        let count = usize::from(preset.weight_count);
        for (i, target) in targets.iter_mut().enumerate().take(count) {
            let hold = self.hold(count, i);
            if hold <= 0.0 {
                *target = own_row(preset, self.row()).targets[i];
            } else {
                self.set_hold(count, i, hold - delta);
            }
            let weight = self.float(8 + 4 * i);
            if *target < weight {
                let moved = weight + (*target - weight) * 0.2;
                self.set_weight(i, if moved < 0.0 { 0.0 } else { moved });
            } else if weight < *target {
                let moved = weight + (*target - weight) * 0.2;
                self.set_weight(i, if moved > 1.0 { 1.0 } else { moved });
            }
        }
    }
}

impl ExpressionTables {
    /// The index of the first morph preset with an id, as the original's
    /// search gives it; `None` for an id no preset has (the original's -1).
    #[doc(alias = "func_80800000_suexpressmorph")]
    pub fn morph_preset_of(&self, id: i32) -> Option<usize> {
        self.morphs
            .iter()
            .position(|preset| i32::from(preset.id) == id)
    }

    /// The size of the morph part of a block for a preset id: 8 bytes and a
    /// weight and a hold timer of four bytes each per weight; 0 for an id no
    /// preset has.
    #[doc(alias = "suexpressmorph_entrypoint_0")]
    pub fn morph_size(&self, id: i16) -> usize {
        self.morph_preset_of(i32::from(id)).map_or(0, |index| {
            MorphBlock::BASE_SIZE + 8 * usize::from(self.morphs[index].weight_count)
        })
    }
}

/// The block's own row of a preset (the row the targets start from).
///
/// # Panics
///
/// If the preset has no such row.
fn own_row(preset: &MorphPreset, row: u8) -> &MorphRow {
    preset
        .rows
        .get(usize::from(row))
        .unwrap_or_else(|| panic!("expression morph: row {row} is not a row of the preset"))
}

/// Applies the morph weights of the actor's expression to the vertices it is
/// drawn from: asks the cache for the actor's model, takes the vertex list the
/// actor is drawn from and the model's morph section, applies the weights;
/// when the preset says so, also transforms the morphed vertices by the
/// bone matrices. Nothing happens for an actor whose expression has no morph
/// part, or without a model in the cache or vertices.
///
/// # Panics
///
/// If the actor has no marker, and for a preset index outside the table (see
/// the module's documentation); an actor without an expression is not a case
/// of the original.
#[doc(alias = "suexpressmorph_entrypoint_2")]
#[doc(alias = "suexpression_entrypoint_11")]
pub fn apply_morph<W>(world: &mut W, actor: ActorIndex)
where
    W: ActorWorld + ExpressionWorld + ModelWorld + ModelRenderWorld,
{
    let (preset_index, enabled, weights) = {
        let Some(mut block) = world.actors_mut().get_mut(actor).expression() else {
            return;
        };
        let Some(morph) = block.morph() else {
            return;
        };
        (morph.preset(), morph.enabled(), morph.weights(MAX_WEIGHTS))
    };
    let marker = world
        .actors()
        .get(actor)
        .marker
        .expect("the actor has a marker");
    let Some(model) = cached_model_of(world, marker) else {
        return;
    };
    let Some(vertices) = vertices_for(world, actor, Some(model)) else {
        return;
    };
    let source = world.model_vertices(model);
    let morphs = world.model_section(model, Section::AtOffset40);
    let preset = preset_of(world.expression_tables(), preset_index);
    let (count, transforms) = (usize::from(preset.weight_count), preset.transforms_vertices);
    world.apply_morph_weights(morphs, vertices, source, enabled, &weights[..count]);
    if transforms {
        let matrices = world.markers().get(marker).bone_matrices;
        world.transform_morphed_vertices(morphs, vertices, source, enabled, matrices);
    }
}

/// The preset of an index of the table.
///
/// # Panics
///
/// If the index is not a preset of the table.
pub(super) fn preset_of(tables: &ExpressionTables, index: i16) -> &MorphPreset {
    usize::try_from(index)
        .ok()
        .and_then(|index| tables.morphs.get(index))
        .unwrap_or_else(|| panic!("expression morph: preset {index} is not a preset of the table"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_weights_past_the_count_read_as_zero() {
        let mut bytes = vec![0u8; 8 + 16];
        for (i, weight) in [1.0f32, 2.0, 3.0, 4.0].into_iter().enumerate() {
            bytes[8 + 4 * i..12 + 4 * i].copy_from_slice(&weight.to_be_bytes());
        }
        let block = MorphBlock::new(&mut bytes);
        assert_eq!(block.weights(2), [1.0, 2.0, 0.0, 0.0]);
        assert_eq!(block.weights(0), [0.0; 4]);
        assert_eq!(block.weights(4), [1.0, 2.0, 3.0, 4.0]);
    }
}

#[cfg(test)]
mod rest_tests {
    use super::*;
    use std::panic::{AssertUnwindSafe, catch_unwind};

    fn row(key: i16, targets: [f32; 4], holds: [f32; 4]) -> MorphRow {
        MorphRow {
            key,
            targets,
            holds,
        }
    }

    fn preset() -> MorphPreset {
        MorphPreset {
            rows: vec![
                row(0, [0.5, 0.5, -1.0, -1.0], [0.0; 4]),
                row(3, [1.0, -1.0, 0.0, 0.0], [2.0, 2.0, 2.0, 2.0]),
                row(3, [0.25, 0.75, 0.0, 0.0], [0.5, 0.5, 0.5, 0.5]),
            ],
            id: 4,
            weight_count: 2,
            transforms_vertices: false,
        }
    }

    fn part() -> Vec<u8> {
        vec![0u8; 8 + 16]
    }

    #[test]
    fn the_fields_lie_at_their_offsets_big_endian() {
        let mut bytes = part();
        let mut morph = MorphBlock::new(&mut bytes);
        morph.set_id(-3);
        morph.set_preset_index(2);
        morph.set_row(1);
        morph.set_enabled(0xAB);
        morph.set_weight(1, 0.5);
        morph.set_hold(2, 1, 1.5);
        assert_eq!(&bytes[0..4], &[0xFF, 0xFD, 0, 2]);
        assert_eq!((bytes[5], bytes[6]), (1, 0xAB));
        assert_eq!(&bytes[0xC..0x10], &0.5f32.to_be_bytes());
        // The holds follow the weights: two weights, so the second hold is the fourth float.
        assert_eq!(&bytes[0x14..0x18], &1.5f32.to_be_bytes());
        let morph = MorphBlock::new(&mut bytes);
        assert_eq!(
            (morph.id(), morph.preset(), morph.row(), morph.enabled()),
            (-3, 2, 1, 0xAB)
        );
        assert_eq!(morph.hold(2, 1), 1.5);
    }

    #[test]
    fn initialising_clears_the_weights_and_holds_of_the_presets_count_only() {
        let tables = ExpressionTables {
            morphs: vec![preset()],
            ..ExpressionTables::default()
        };
        let mut bytes = vec![0xFFu8; 8 + 24];
        let mut morph = MorphBlock::new(&mut bytes);
        morph.init(&tables, 4);
        assert_eq!(
            (morph.id(), morph.preset(), morph.row(), morph.enabled()),
            (4, 0, 0, 1)
        );
        assert_eq!(&bytes[8..24], &[0; 16]);
        // The bytes past the part's two weights and two holds stay.
        assert_eq!(&bytes[24..], &[0xFF; 8]);
        // The padding bytes of the header stay too.
        assert_eq!((bytes[4], bytes[7]), (0xFF, 0xFF));
        assert_eq!(tables.morph_size(4), 8 + 16);
        assert_eq!(tables.morph_size(5), 0);
    }

    #[test]
    fn the_last_row_of_the_key_wins_and_a_started_line_takes_a_weight_whose_hold_ran_out() {
        let preset = preset();
        let mut bytes = part();
        let mut morph = MorphBlock::new(&mut bytes);
        morph.set_hold(2, 0, 0.25);
        morph.set_hold(2, 1, 9.0);
        let mut targets = [0.1, 0.2, 0.3, 0.4];
        // Key 3 is the expression 2; the second of the two rows is the last.
        let request = DialogRequest {
            expression: 2,
            line_started: true,
        };
        morph.choose_targets(&preset, &mut targets, request);
        // Weight 0: hold 0.25 < 0.5: taken (and the hold set); weight 1: held.
        assert_eq!(targets, [0.25, 0.2, 0.3, 0.4]);
        assert_eq!((morph.hold(2, 0), morph.hold(2, 1)), (0.5, 9.0));
    }

    #[test]
    fn a_hold_equal_to_the_rows_is_not_below_it() {
        let preset = preset();
        let mut bytes = part();
        let mut morph = MorphBlock::new(&mut bytes);
        morph.set_hold(2, 0, 0.5);
        let mut targets = [0.1, 0.2, 0.3, 0.4];
        let request = DialogRequest {
            expression: 2,
            line_started: true,
        };
        morph.choose_targets(&preset, &mut targets, request);
        assert_eq!(targets[0], 0.1);
        assert_eq!(morph.hold(2, 0), 0.5);
    }

    #[test]
    fn a_negative_key_is_compared_signed() {
        let mut preset = preset();
        preset.rows[1].key = -1;
        let mut bytes = part();
        let mut targets = [0.1, 0.2, 0.3, 0.4];
        let request = DialogRequest {
            expression: -2,
            line_started: false,
        };
        MorphBlock::new(&mut bytes).choose_targets(&preset, &mut targets, request);
        assert_eq!(targets[0], 1.0);
    }

    #[test]
    fn without_a_started_line_every_weight_with_a_target_takes_it() {
        let mut preset = preset();
        preset.rows[2].targets[1] = -1.0;
        let mut bytes = part();
        let mut morph = MorphBlock::new(&mut bytes);
        let mut targets = [0.1, 0.2, 0.3, 0.4];
        let request = DialogRequest {
            expression: 2,
            line_started: false,
        };
        morph.choose_targets(&preset, &mut targets, request);
        // A target of -1.0 leaves the weight alone; the holds are not touched.
        assert_eq!(targets, [0.25, 0.2, 0.3, 0.4]);
        assert_eq!((morph.hold(2, 0), morph.hold(2, 1)), (0.0, 0.0));
    }

    #[test]
    fn a_key_without_a_row_stops_where_the_original_reads_before_the_table() {
        let preset = preset();
        for line_started in [true, false] {
            let mut bytes = part();
            let stopped = catch_unwind(AssertUnwindSafe(|| {
                MorphBlock::new(&mut bytes).choose_targets(
                    &preset,
                    &mut [0.0; 4],
                    DialogRequest {
                        expression: 5,
                        line_started,
                    },
                );
            }));
            let message = *stopped.unwrap_err().downcast::<&str>().unwrap();
            assert_eq!(
                message,
                "expression morph: no row for the speaker's voice key"
            );
        }
    }

    #[test]
    fn a_blend_moves_a_fifth_of_the_way_and_clamps_on_the_side_it_moves_to() {
        let preset = preset();
        let mut bytes = part();
        let mut morph = MorphBlock::new(&mut bytes);
        morph.set_weight(0, 0.9);
        morph.set_weight(1, 0.1);
        // Both holds ran out: the targets are the block's own row 0 (0.5 and 0.5).
        let mut targets = [9.0; 4];
        morph.blend(&preset, &mut targets, 0.1);
        assert_eq!(targets[..2], [0.5, 0.5]);
        assert_eq!(morph.weights(2)[0], 0.9 + (0.5 - 0.9) * 0.2);
        assert_eq!(morph.weights(2)[1], 0.1 + (0.5 - 0.1) * 0.2);
        // A rising weight is clamped at 1, a falling one at 0; a held one counts down.
        morph.set_weight(0, 0.0);
        morph.set_weight(1, 2.0);
        morph.set_hold(2, 0, 1.0);
        let mut targets = [5.0, -5.0, 0.0, 0.0];
        morph.blend(&preset, &mut targets, 0.25);
        assert_eq!(morph.hold(2, 0), 0.75);
        // The held weight keeps its target 5.0: 0 + 5 * 0.2 = 1.0, no more.
        assert_eq!(morph.weights(2)[0], 1.0);
        // The second weight's hold ran out: the target is the own row's 0.5; 2.0 falls
        // 20 percent of the way (1.7).
        assert_eq!(targets[1], 0.5);
        assert_eq!(morph.weights(2)[1], 2.0 + (0.5 - 2.0) * 0.2);
    }

    #[test]
    fn a_falling_weight_is_clamped_at_zero() {
        let mut preset = preset();
        preset.rows[0].targets = [-0.5, 0.0, 0.0, 0.0];
        let mut bytes = part();
        let mut morph = MorphBlock::new(&mut bytes);
        morph.set_weight(0, 0.1);
        let mut targets = [0.0; 4];
        morph.blend(&preset, &mut targets, 0.1);
        // 0.1 + (-0.5 - 0.1) * 0.2 = -0.02: clamped at 0.
        assert_eq!(morph.weights(2)[0], 0.0);
    }

    #[test]
    fn an_update_starts_from_the_blocks_row_and_the_speaker_raises_targets() {
        let preset = preset();
        let mut bytes = part();
        let mut morph = MorphBlock::new(&mut bytes);
        morph.set_row(0);
        morph.update(&preset, None, 0.1);
        // No request: weights move to the row-0 targets (0.5, 0.5) from 0.
        assert_eq!(morph.weights(2), [0.1, 0.1, 0.0, 0.0]);
        // With a request the holds are armed and the target is raised... but a
        // hold that ran out takes the own row's target again in the blend.
        let request = Some(DialogRequest {
            expression: 2,
            line_started: true,
        });
        morph.update(&preset, request, 0.1);
        // The hold was set to 0.5 by the request and then counted down by 0.1.
        assert_eq!(morph.hold(2, 0), 0.5 - 0.1);
    }

    #[test]
    #[should_panic(expected = "expression morph: row 7 is not a row of the preset")]
    fn a_row_of_the_block_the_preset_does_not_have_stops() {
        let mut bytes = part();
        let mut morph = MorphBlock::new(&mut bytes);
        morph.set_row(7);
        morph.update(&preset(), None, 0.1);
    }
}
