//! `subsystems::cutscene::sequence_tables` (TUs `seq/dat.c` and `seq/define.c`, the data
//! overlays `seqdat` and `seqdefine`): the two tables that map a cutscene script's animation
//! index to an animation and a sequence number to a game flag.
//!
//! # What is ported
//!
//! The 2 functions (`l2/director.md` F38 and F39): [`sequence_animation`] and
//! [`sequence_flag`]. Both tables are ROM content (`D_80800030_seqdat`, 256 halfwords, and
//! `D_80800020_seqdefine`, 72 halfwords): the world hands them out ([`SequenceTables`]); no
//! value is written here.
//!
//! # Equivalence decisions
//!
//! - **A row past the table** panics (the original reads beside the table; a glitch candidate,
//!   Q-4dL2-12): the messages are `sequence animation index outside the table` and `sequence
//!   flag index outside the table`. The indices come from path and spline node data.
//! - **`seqdat_entrypoint_0`'s second word** is only tested (`!= 0` suppresses the lookup);
//!   the port takes a `bool` (Q-4dL2-6).

/// The rows of the animation table.
pub const ANIMATION_ROWS: usize = 256;
/// The rows of the flag table.
pub const FLAG_ROWS: usize = 72;

/// Where the world keeps the two ROM tables.
pub trait SequenceTables {
    /// The animation of each script index (`D_80800030_seqdat`).
    fn sequence_animations(&self) -> &[i16; ANIMATION_ROWS];
    /// The game flag of each sequence number (`D_80800020_seqdefine`).
    fn sequence_flags(&self) -> &[i16; FLAG_ROWS];
}

/// The animation of a cutscene script's index; 0 when `suppress` is set (`seqdat_entrypoint_0`).
#[doc(alias = "seqdat_entrypoint_0")]
#[doc(alias = "_seqdat_entrypoint_0")]
pub fn sequence_animation<W: SequenceTables>(world: &W, index: i32, suppress: bool) -> i32 {
    if suppress {
        return 0;
    }
    let row = usize::try_from(index)
        .ok()
        .and_then(|index| world.sequence_animations().get(index))
        .expect("sequence animation index outside the table");
    i32::from(*row)
}

/// The game flag of a sequence number (`seqdefine_entrypoint_0`).
#[doc(alias = "seqdefine_entrypoint_0")]
#[doc(alias = "_seqdefine_entrypoint_0")]
pub fn sequence_flag<W: SequenceTables>(world: &W, sequence: i32) -> i32 {
    let row = usize::try_from(sequence)
        .ok()
        .and_then(|sequence| world.sequence_flags().get(sequence))
        .expect("sequence flag index outside the table");
    i32::from(*row)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Tables of made-up rows (the row's index and its double), not the game's.
    struct Made {
        animations: [i16; ANIMATION_ROWS],
        flags: [i16; FLAG_ROWS],
    }

    impl SequenceTables for Made {
        fn sequence_animations(&self) -> &[i16; ANIMATION_ROWS] {
            &self.animations
        }
        fn sequence_flags(&self) -> &[i16; FLAG_ROWS] {
            &self.flags
        }
    }

    fn made() -> Made {
        Made {
            animations: std::array::from_fn(|row| row as i16 - 100),
            flags: std::array::from_fn(|row| 2 * row as i16),
        }
    }

    #[test]
    fn the_rows_are_read_with_their_sign() {
        let tables = made();
        assert_eq!(sequence_animation(&tables, 0, false), -100);
        assert_eq!(sequence_animation(&tables, 255, false), 155);
        assert_eq!(sequence_flag(&tables, 0), 0);
        assert_eq!(sequence_flag(&tables, 71), 142);
    }

    #[test]
    fn a_suppressed_lookup_reads_nothing() {
        // Not even a row past the table: the original does not read it either.
        assert_eq!(sequence_animation(&made(), 1000, true), 0);
    }

    #[test]
    #[should_panic(expected = "sequence animation index outside the table")]
    fn an_animation_row_past_the_table_panics() {
        sequence_animation(&made(), 256, false);
    }

    #[test]
    #[should_panic(expected = "sequence animation index outside the table")]
    fn a_negative_animation_row_panics() {
        sequence_animation(&made(), -1, false);
    }

    #[test]
    #[should_panic(expected = "sequence flag index outside the table")]
    fn a_flag_row_past_the_table_panics() {
        sequence_flag(&made(), 72);
    }
}
