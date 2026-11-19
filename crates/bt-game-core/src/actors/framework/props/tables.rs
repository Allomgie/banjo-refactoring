//! The tables of the prop overlays (`gs/propctrl.c`, `gs/proplookup.c`):
//! ROM content (R-1.10), loaded at run time by the loader of `bt_game` into
//! `Framework::props.tables`. Wave 4a, group 2 (`props.md` T31).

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
