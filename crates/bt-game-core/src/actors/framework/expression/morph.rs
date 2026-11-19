//! The morph presets of an expression (`su/expressmorph.c`): wave 4a, group 1
//! (`expression.md` T6, T7, T12; F29 to F37). Step K1 ports
//! `suexpressmorph_entrypoint_2` ([`apply_morph`], which is also
//! `suexpression_entrypoint_11`: that one only forwards to it) with the types
//! and the block's getters it needs; the rest of the unit is later steps'. Step
//! K1-c1b compares it against both originals (`expression_morph.toml` for
//! `suexpressmorph_entrypoint_2`, `expression_calls.toml` for
//! `suexpression_entrypoint_11`).
//!
//! - **\[G\]** A morph block whose preset index is not a preset of the table
//!   makes the original read the entry before or behind the table. Latent:
//!   the morph part is set up with the model's preset. The port panics
//!   ("expression morph: preset N is not a preset of the table").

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
/// weight): a view of the block's bytes from the part's start. The unit's
/// rest adds the setters.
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
                return 0.0;
            }
            let at = 8 + 4 * i;
            f32::from_be_bytes([
                self.bytes[at],
                self.bytes[at + 1],
                self.bytes[at + 2],
                self.bytes[at + 3],
            ])
        })
    }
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
fn preset_of(tables: &ExpressionTables, index: i16) -> &MorphPreset {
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
