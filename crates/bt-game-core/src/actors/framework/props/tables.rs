//! The tables of the prop overlays (`gs/propctrl.c`, `gs/proplookup.c`):
//! ROM content (R-1.10), loaded at run time by the loader of `bt_game` into
//! `Framework::props.tables`. Wave 4a, group 2 (`props.md` T31).
//!
//! **The rest, part `props_overlays_b`, adds** the two lookups of
//! `gs/proplookup.c` ([`prop_model`], [`prop_sprite`]; the plan's F104). The
//! tables are ROM content: the lookups take them as arguments.

use super::cube_prop::CubeProp;

/// The table of a prop type's model asset (`D_80800040_gsproplookup`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PropModelTable(pub Vec<i16>);

/// The table of a prop type's sprite asset (`D_808000F4_gsproplookup`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PropSpriteTable(pub Vec<i16>);

/// The tables of the prop overlays.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PropTables {
    /// The draw distances of the node props (`D_80800140_gspropctrl`).
    pub distances: Vec<i16>,
    /// The models of the prop types.
    pub models: PropModelTable,
    /// The sprites of the prop types.
    pub sprites: PropSpriteTable,
}

/// The model asset of a cube prop's type (`gsproplookup_entrypoint_0`): the
/// model table's entry at the prop's type index (the first halfword's upper
/// twelve bits), as the table holds it, sign-extended.
///
/// # Panics
///
/// If the type index lies beyond the table: the original reads the memory
/// behind the table (a glitch candidate; the table has 90 entries, and the map
/// data holds no larger index).
#[doc(alias = "gsproplookup_entrypoint_0")]
pub fn prop_model(table: &PropModelTable, prop: &CubeProp) -> i32 {
    entry_of(&table.0, prop, "model")
}

/// The sprite asset of a cube prop's type (`gsproplookup_entrypoint_1`): the
/// sprite table's entry at the prop's type index, as the table holds it,
/// sign-extended.
///
/// # Panics
///
/// As [`prop_model`], for the sprite table (62 entries).
#[doc(alias = "gsproplookup_entrypoint_1")]
pub fn prop_sprite(table: &PropSpriteTable, prop: &CubeProp) -> i32 {
    entry_of(&table.0, prop, "sprite")
}

/// The entry of a lookup table at a prop's type index.
fn entry_of(table: &[i16], prop: &CubeProp, what: &str) -> i32 {
    let index = usize::from(prop.type_index());
    let entry = table.get(index).unwrap_or_else(|| {
        panic!("a prop's type index lies inside the {what} table (the original reads past it)")
    });
    i32::from(*entry)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn prop_of_type(type_index: u32) -> CubeProp {
        CubeProp {
            head: type_index << 20 | 0x000F_FFFF,
            ..CubeProp::default()
        }
    }

    #[test]
    fn a_prop_is_looked_up_by_the_upper_twelve_bits_of_its_head() {
        let table = PropModelTable(vec![10, 20, -30, 40]);
        assert_eq!(prop_model(&table, &prop_of_type(0)), 10);
        assert_eq!(prop_model(&table, &prop_of_type(2)), -30);
        assert_eq!(prop_model(&table, &prop_of_type(3)), 40);
        let table = PropSpriteTable(vec![i16::MIN, 1, i16::MAX]);
        assert_eq!(prop_sprite(&table, &prop_of_type(0)), -32768);
        assert_eq!(prop_sprite(&table, &prop_of_type(2)), 32767);
    }

    #[test]
    #[should_panic(expected = "a prop's type index lies inside the model table")]
    fn a_type_index_past_the_model_table_is_a_read_beside_it() {
        prop_model(&PropModelTable(vec![1, 2]), &prop_of_type(2));
    }

    #[test]
    #[should_panic(expected = "a prop's type index lies inside the model table")]
    fn the_type_index_has_all_twelve_bits() {
        // 0x803 is not 3: the index is not masked to eleven bits.
        prop_model(&PropModelTable(vec![0; 90]), &prop_of_type(0x803));
    }

    #[test]
    #[should_panic(expected = "a prop's type index lies inside the sprite table")]
    fn a_type_index_past_the_sprite_table_is_a_read_beside_it() {
        prop_sprite(&PropSpriteTable(vec![1, 2]), &prop_of_type(0xFFF));
    }
}
