//! The expression of an actor's face (`overlays/su/expression.c`,
//! `expressjoint.c`, `expressmorph.c`): wave 4a, group 1 (`expression.md`,
//! §6). Filled by that unit: the model table, the header of an actor's
//! expression block, the look-at and the component's acquire, release and
//! update. [`joint`] and [`morph`] hold the two kinds of presets.
//!
//! Step K0-g1 ports `func_80800CF4_suexpression` ([`ExpressionModels::get`])
//! and `suexpression_entrypoint_20` ([`Actor::expression`]). The block's
//! fields are the rest's: [`ExpressionBlock`] is declared here with its bytes
//! only, which `Actor::expression` needs to hand it out.
//!
//! - **\[E\]** The model table `D_80800D60_suexpression` is ROM content (200
//!   rows of 6 bytes in the overlay's data); `bt_game` loads it into
//!   [`ExpressionModels`] (Q-g1-13). The original's rows past `MODEL_COUNT`
//!   are not rows: `get` answers `None` for a model outside
//!   `FIRST_MODEL..FIRST_MODEL + MODEL_COUNT`.
//! - **\[A\]** The loaded table holds at least `MODEL_COUNT` rows; the
//!   original reads its data table without a bound check of its own.

use super::array::Actor;

pub mod joint;
pub mod morph;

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

/// A view of an actor's expression block, the local-data block the kind keeps
/// its expression in. The fields' views are the unit's rest.
pub struct ExpressionBlock<'a> {
    bytes: &'a mut [u8],
}

impl<'a> ExpressionBlock<'a> {
    /// The view of a block's bytes.
    pub fn new(bytes: &'a mut [u8]) -> ExpressionBlock<'a> {
        ExpressionBlock { bytes }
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
