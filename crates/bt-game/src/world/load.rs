//! The ROM content of the world (`bt_game::world::load`, W2a; no translation
//! unit stands behind it).
//!
//! The game's initialised data is ROM content (R-1.10): the original has it in
//! place when its code segment is loaded, the port reads it from the user's ROM
//! at start-up. [`RomData`] inflates the code segments that hold the data once
//! (core1, core2 and the overlays), a [`LoadTable`] finds its table by the link
//! address its decomp symbol carries ([`TablePlace`]), parses it into the
//! table's type, and [`CoreTables`] holds the tables the world's services hand
//! out. The tables inside a state, and the content's `<Module>Data`, are filled
//! by [`load_embedded`].
//!
//! # Equivalence decisions
//!
//! * **Places are layout, not data.** A table's place is a link address and a
//!   length, a code constant beside its row with the symbol as its comment
//!   (C-L2). No value of a table is in the repository.
//! * **The overlay table is layout, too.** The word at [`OVERLAY_TABLE_POINTER`]
//!   (the symbol `table_addr_ROM_START`) holds the ROM offset of a table of
//!   offsets, one per overlay; [`RomData::read`] maps an
//!   [`OverlayRef`] (the overlay's
//!   index in `overlays.us.toml`, D-W5-42) to its range through it.
//! * **A byte outside a closed set is an error** ([`LoadFailure::Field`]), never
//!   a panic and never a default (C-L3).

pub mod assets;
pub mod audio;
pub mod core;
pub mod render;

use bt_game_core::actors::player::effects::shadow::ShadowTables;
use bt_game_core::actors::player::movement::MovementData;
use bt_game_core::actors::player::states::banjo::pack_whack::PackWhackTables;
use bt_game_core::actors::player::states::climb::ClimbSounds;
use bt_game_core::actors::player::states::ledge_hang::LedgeTables;
use bt_game_core::actors::player::states::ride::RideAnimation;
use bt_game_core::actors::player::vitals::air::AirRow;
use bt_game_core::actors::player::vitals::fall_damage::FallRow;
use bt_game_core::actors::transformations::mumbo::states::idle::IdleFidgets;
use bt_game_core::subsystems::cheats::CheatTables;
use bt_game_core::subsystems::cutscene::intro_sync::{
    IntroSpeedRow, IntroStartRow, SPEED_ROWS, START_ROWS,
};
use bt_game_core::subsystems::dialog::DialogTables;
use bt_game_core::subsystems::dialog::camera::DialogCameraTables;
use bt_game_core::subsystems::dialog::first_time::FirstTimeTexts;
use bt_game_core::subsystems::dialog::zoombox::tables::ZoomboxTables;
use bt_game_core::subsystems::effects::footsteps::{PairedStepRow, SingleStepRow};
use bt_game_core::subsystems::progress::global_settings::SaveTables;
use bt_game_core::subsystems::progress::world_unlocks::WorldTable;
use bt_game_core::subsystems::ui::intro_text::IntroTextTables;
use bt_game_core::world::manager::map_table::MapTable;
use bt_game_core::world::mesh_fx::MeshWaveTable;
use bt_game_core::world::mesh_fx::bounce::BounceTable;
use bt_game_core::world::mesh_fx::furnace_fire::FurnaceTables;
use bt_game_core::world::mesh_fx::twinkle::TwinklePalette;
use bt_game_core::world::mesh_fx::wibble::WibbleSettingsTable;

use super::World;
use bt_game_core::actors::framework::OverlayRef;
use bt_game_core::actors::framework::props::tables::{PropModelTable, PropSpriteTable};
use bt_game_core::actors::framework::state::PropertyDefaults;
use bt_game_core::subsystems::camera::dynamic::ModeFlags;
use bt_game_core::subsystems::camera::nodes::NodeStrides;
use bt_game_core::subsystems::collision::BoundFactors;
use bt_game_core::world::manager::level::LevelRule;
use bt_game_core::world::scene::sky::SkyTable;
use bt_game_core::world::spatial::world_bounds::{WorldBoundsMargin, WorldBoundsMargins};
use bt_game_core::world::transit::chuffy::ChuffyTables;
use bt_game_core::world::transit::map_exits::MapExitTables;
use bt_game_core::world::transit::{GotoTables, RestartTable};
use bt_game_core::world::triggers::TriggerMarkerRow;
use bt_rom::compression::{NO_LIMIT, inflate, inflated_size};
use bt_rom::read::RomSource;
use bt_rom::verify::CODE_SEGMENTS;

/// The ROM offset of the word that holds where the table of overlay ranges lies
/// (`table_addr_ROM_START`). The table has one word per overlay from index 1
/// on: the offset of the overlay's blob from the table's own start. An overlay
/// ends where the next one starts.
pub const OVERLAY_TABLE_POINTER: u32 = 0x50E0;

/// Where the overlays are linked: the address their data symbols are at.
pub const OVERLAY_BASE: u32 = 0x8080_0000;

/// The bytes of the header at the start of an overlay's blob.
const OVERLAY_HEADER_SIZE: usize = 0x10;

/// The header flag that says the blob after the header is compressed.
const OVERLAY_COMPRESSED: u8 = 0x80;

/// A code segment of the ROM.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum RomSegment {
    /// The first core segment (`bt_rom::verify::CODE_SEGMENTS[0]`).
    Core1,
    /// The second core segment (`CODE_SEGMENTS[1]`).
    Core2,
    /// An overlay, by its index in `overlays.us.toml`.
    Overlay(OverlayRef),
}

/// Where a table lies: a segment and a link address (T-L2).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TablePlace {
    /// The segment that holds the table.
    pub segment: RomSegment,
    /// The link address of the table's first byte: the address of its decomp
    /// symbol.
    pub address: u32,
}

impl TablePlace {
    /// A place in core1 or core2, found by its link address (the segments do
    /// not overlap).
    pub const fn core(address: u32) -> TablePlace {
        let segment = if address >= CODE_SEGMENTS[1].ram_address {
            RomSegment::Core2
        } else {
            RomSegment::Core1
        };
        TablePlace { segment, address }
    }

    /// A place in an overlay.
    pub const fn overlay(index: u16, address: u32) -> TablePlace {
        TablePlace {
            segment: RomSegment::Overlay(OverlayRef(index)),
            address,
        }
    }
}

/// Why a table could not be loaded.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LoadFailure {
    /// The segment's stream does not inflate, or the overlay is not in the
    /// ROM's table.
    Inflate(RomSegment),
    /// The table lies, with the length asked for, outside its segment.
    OutOfSegment(TablePlace, usize),
    /// A byte is outside the closed set of the field (the field's name).
    Field(&'static str),
}

/// A table that did not load: its name and why.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LoadError {
    /// The table's type.
    pub table: &'static str,
    /// What went wrong.
    pub reason: LoadFailure,
}

/// The segments of the ROM, inflated once (T-L3).
///
/// The core segments are what [`bt_rom::verify::LoadedCode`] holds, the
/// overlays are the images the game's overlay loader makes: the blob without
/// its header, inflated. Dropped after the world is built.
#[derive(Debug, Clone, Default)]
pub struct RomData {
    core: [Vec<u8>; CODE_SEGMENTS.len()],
    overlays: Vec<(u16, Vec<u8>)>,
}

impl RomData {
    /// Inflates core1, core2 and `overlays` (F-L1; C-L4: each once, in that
    /// order).
    ///
    /// # Errors
    ///
    /// [`LoadFailure::Inflate`] with the segment that is not in the ROM or does
    /// not inflate.
    pub fn read(rom: &impl RomSource, overlays: &[OverlayRef]) -> Result<RomData, LoadError> {
        let mut data = RomData::default();
        for (index, segment) in CODE_SEGMENTS.iter().enumerate() {
            let which = [RomSegment::Core1, RomSegment::Core2][index];
            let fail = |_| LoadError {
                table: "RomData",
                reason: LoadFailure::Inflate(which),
            };
            let mut stored = vec![0; (segment.rom_end - segment.rom_start) as usize];
            rom.read(segment.rom_start, &mut stored);
            let code = inflate(&stored, NO_LIMIT).map_err(fail)?;
            let table = inflate(&stored[code.input_len()..], NO_LIMIT).map_err(fail)?;
            let out = &mut data.core[index];
            out.extend_from_slice(code.data());
            out.resize(code.aligned_len(), 0);
            out.extend_from_slice(table.data());
        }
        for &OverlayRef(index) in overlays {
            let image = read_overlay(rom, index).map_err(|reason| LoadError {
                table: "RomData",
                reason,
            })?;
            data.overlays.push((index, image));
        }
        Ok(data)
    }

    /// A `RomData` over segments that are already inflated, such as the memory
    /// of the matching build (the ROM test compares both).
    pub fn from_images(
        core1: Vec<u8>,
        core2: Vec<u8>,
        overlays: Vec<(OverlayRef, Vec<u8>)>,
    ) -> RomData {
        RomData {
            core: [core1, core2],
            overlays: overlays
                .into_iter()
                .map(|(OverlayRef(index), image)| (index, image))
                .collect(),
        }
    }

    /// The bytes of the table `table` (the name a [`LoadError`] carries): `len`
    /// bytes from the link address of `place`.
    ///
    /// # Errors
    ///
    /// As [`RomData::bytes`], with the table's name.
    pub fn table(
        &self,
        table: &'static str,
        place: TablePlace,
        len: usize,
    ) -> Result<&[u8], LoadError> {
        self.bytes(place, len)
            .map_err(|LoadError { reason, .. }| LoadError { table, reason })
    }

    /// The bytes of a table: `len` bytes from the link address of `place`
    /// (F-L2).
    ///
    /// # Errors
    ///
    /// [`LoadFailure::OutOfSegment`] if they do not lie in the segment, and
    /// [`LoadFailure::Inflate`] if an overlay was not read.
    pub fn bytes(&self, place: TablePlace, len: usize) -> Result<&[u8], LoadError> {
        let error = |reason| LoadError {
            table: "RomData",
            reason,
        };
        let (image, base) = match place.segment {
            RomSegment::Core1 => (&self.core[0], CODE_SEGMENTS[0].ram_address),
            RomSegment::Core2 => (&self.core[1], CODE_SEGMENTS[1].ram_address),
            RomSegment::Overlay(OverlayRef(index)) => {
                let (_, image) = self
                    .overlays
                    .iter()
                    .find(|(read, _)| *read == index)
                    .ok_or(error(LoadFailure::Inflate(place.segment)))?;
                (image, OVERLAY_BASE)
            }
        };
        let out = error(LoadFailure::OutOfSegment(place, len));
        let start = place.address.checked_sub(base).ok_or(out)? as usize;
        let end = start.checked_add(len).ok_or(out)?;
        image.get(start..end).ok_or(out)
    }
}

/// Reads one overlay: the blob from the overlay table, inflated if the header
/// says so. The image starts at the overlay's link address and ends with its
/// data.
fn read_overlay(rom: &impl RomSource, index: u16) -> Result<Vec<u8>, LoadFailure> {
    let segment = RomSegment::Overlay(OverlayRef(index));
    let broken = LoadFailure::Inflate(segment);
    let table = rom.read_word(OVERLAY_TABLE_POINTER);
    let slot = table + u32::from(index) * 4 - 4;
    let start = table + rom.read_word(slot);
    let end = table + rom.read_word(slot + 4);
    let size = end.checked_sub(start).ok_or(broken)? as usize;
    if size < OVERLAY_HEADER_SIZE {
        return Err(broken);
    }
    let mut blob = vec![0; size];
    rom.read(start, &mut blob);
    let mut header = [0u32; 4];
    for (word, bytes) in header.iter_mut().zip(blob.chunks(4)) {
        *word = u32::from_be_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]);
    }
    let flags = blob[OVERLAY_HEADER_SIZE - 1];
    let content = if flags & OVERLAY_COMPRESSED == 0 {
        blob.split_off(OVERLAY_HEADER_SIZE)
    } else {
        let inflated = inflate(&blob[OVERLAY_HEADER_SIZE..], NO_LIMIT).map_err(|_| broken)?;
        // The loader undoes the obfuscation of the header's first and third
        // word with the checksums of the inflated bytes.
        header[0] ^= inflated.checksums().sum;
        header[2] ^= inflated.checksums().mix;
        // The stream may end up to 15 bytes before the size its first halfword
        // announces; the original's buffer holds zeros there.
        let mut bytes = inflated.data().to_vec();
        bytes.resize(
            inflated_size(&blob[OVERLAY_HEADER_SIZE..]).max(bytes.len()),
            0,
        );
        bytes
    };
    // The header counts text, rodata and data in 16-byte units; the image is
    // the end of the inflated bytes, after the runtime fields and the tables of
    // entrypoints and relocations.
    let sizes = [header[0] >> 16, header[0] & 0xFFFF, header[1] >> 16];
    let image_len = sizes.iter().sum::<u32>() as usize * 16;
    let image_start = content.len().checked_sub(image_len).ok_or(broken)?;
    Ok(content[image_start..].to_vec())
}

/// Reads the fields of one row of a table: big-endian, at byte offsets (the
/// offsets are the row layout, named once in the load row, R-4.8).
#[derive(Clone, Copy, Debug)]
pub struct Row<'a>(pub &'a [u8]);

impl Row<'_> {
    /// The byte at `at`.
    pub fn u8(&self, at: usize) -> u8 {
        self.0[at]
    }

    /// The signed byte at `at`.
    pub fn i8(&self, at: usize) -> i8 {
        self.0[at] as i8
    }

    /// The halfword at `at`.
    pub fn u16(&self, at: usize) -> u16 {
        u16::from_be_bytes([self.0[at], self.0[at + 1]])
    }

    /// The signed halfword at `at`.
    pub fn i16(&self, at: usize) -> i16 {
        self.u16(at) as i16
    }

    /// The word at `at`.
    pub fn u32(&self, at: usize) -> u32 {
        u32::from_be_bytes([self.0[at], self.0[at + 1], self.0[at + 2], self.0[at + 3]])
    }

    /// The signed word at `at`.
    pub fn i32(&self, at: usize) -> i32 {
        self.u32(at) as i32
    }

    /// The float at `at`.
    pub fn f32(&self, at: usize) -> f32 {
        f32::from_bits(self.u32(at))
    }
}

/// The rows of a table: `bytes` cut in rows of `stride` bytes (a trailing
/// partial row is dropped).
pub fn rows(bytes: &[u8], stride: usize) -> impl Iterator<Item = Row<'_>> {
    bytes.chunks_exact(stride).map(Row)
}

/// A table type the loader reads from the ROM: the place, the row layout and
/// the parse (F-L3, N-L3).
pub trait LoadTable: Sized {
    /// Reads the table out of the segments.
    ///
    /// # Errors
    ///
    /// A [`LoadError`] naming the table: the bytes are not in their segment, or
    /// one is outside a closed set (C-L3).
    fn load(rom: &RomData) -> Result<Self, LoadError>;
}

/// The overlays whose data the load rows read: [`RomData::read`] inflates them
/// with core1 and core2 (C-L4). A row that reads another overlay adds it here.
pub const OVERLAYS: &[OverlayRef] = &[
    OverlayRef(6),
    OverlayRef(34),
    OverlayRef(74),
    OverlayRef(80),
    OverlayRef(85),
    OverlayRef(276),
    OverlayRef(285),
    OverlayRef(405),
    OverlayRef(432),
    OverlayRef(433),
    OverlayRef(652),
    OverlayRef(653),
    OverlayRef(654),
    OverlayRef(669),
    OverlayRef(671),
    OverlayRef(677),
    OverlayRef(695),
    OverlayRef(667),
    OverlayRef(676),
    OverlayRef(699),
    OverlayRef(718),
    OverlayRef(733),
    OverlayRef(732),
    OverlayRef(745),
    OverlayRef(747),
    OverlayRef(833),
    OverlayRef(849),
    OverlayRef(851),
];

/// Declares [`CoreTables`] and its load: one field per table type, loaded in
/// the order written.
macro_rules! core_tables {
    ($($field:ident: $ty:ty,)*) => {
        /// The tables the world's services hand out, one field per table type
        /// outside the states (T-L5).
        #[derive(Debug)]
        pub struct CoreTables {
            $(
                #[doc = concat!("The [`", stringify!($ty), "`].")]
                pub $field: $ty,
            )*
        }

        impl LoadTable for CoreTables {
            fn load(rom: &RomData) -> Result<Self, LoadError> {
                Ok(CoreTables { $($field: <$ty>::load(rom)?,)* })
            }
        }

        impl CoreTables {
            /// The fields' names and their `Debug` forms, for the ROM test.
            pub fn debug_fields(&self) -> Vec<(&'static str, String)> {
                vec![$((stringify!($field), format!("{:?}", self.$field)),)*]
            }
        }
    };
}

core_tables! {
    dialog_tables: DialogTables,
    map_table: MapTable,
    world_table: WorldTable,
    save_tables: SaveTables,
    cheat_tables: CheatTables,
    zoombox_tables: ZoomboxTables,
    first_time_texts: FirstTimeTexts,
    dialog_camera_tables: DialogCameraTables,
    intro_text_tables: IntroTextTables,
    air_rows: Vec<AirRow>,
    fall_rows: Vec<FallRow>,
    ride_animations: [RideAnimation; 8],
    paired_step_rows: Vec<PairedStepRow>,
    single_step_rows: Vec<SingleStepRow>,
    intro_start_rows: [IntroStartRow; START_ROWS],
    intro_speed_rows: [IntroSpeedRow; SPEED_ROWS],
    mesh_wave_table: MeshWaveTable,
    climb_sounds: ClimbSounds,
    movement_data: MovementData,
    ledge_tables: LedgeTables,
    pack_whack_tables: PackWhackTables,
    idle_fidgets: IdleFidgets,
    furnace_tables: FurnaceTables,
    bounce_table: BounceTable,
    twinkle_palette: TwinklePalette,
    wibble_settings: WibbleSettingsTable,
}

/// Fills the ROM content that lies inside states, after their `Default`
/// (F-L4): the tables a state holds as a field, with the rest of the state
/// left as it is.
///
/// # Errors
///
/// The first [`LoadError`] of a table.
pub fn load_embedded(world: &mut World, rom: &RomData) -> Result<(), LoadError> {
    world.framework.body.property_defaults = PropertyDefaults::load(rom)?;
    world.collision.bound_factors = BoundFactors::load(rom)?;
    world.spatial.bounds_margins = WorldBoundsMargins(Vec::<WorldBoundsMargin>::load(rom)?);
    world.triggers.marker_kinds = Vec::<TriggerMarkerRow>::load(rom)?;
    world.manager.levels.rules = Vec::<LevelRule>::load(rom)?;
    world.manager.levels.features = core::level_features(rom)?;
    world.players.effects.shadow = ShadowTables::load(rom)?;
    world.framework.props.tables.models = PropModelTable::load(rom)?;
    world.framework.props.tables.sprites = PropSpriteTable::load(rom)?;
    world.engine.rumble.replace_threshold = core::rumble_threshold(rom)?;
    world.cameras.mode_flags = ModeFlags::load(rom)?;
    world.cameras.node_strides = NodeStrides::load(rom)?;
    world.scene.sky_table = SkyTable::load(rom)?;
    world.transit.restart_table = RestartTable::load(rom)?;
    world.transit.chuffy_tables = ChuffyTables::load(rom)?;
    world.transit.goto_tables = GotoTables::load(rom)?;
    world.transit.map_exit_tables = MapExitTables::load(rom)?;
    for (entry, icon) in world
        .players
        .health
        .entries
        .iter_mut()
        .zip(core::health_icons(rom)?)
    {
        entry.hud_icon = icon;
    }
    Ok(())
}

/// The tables [`load_embedded`] fills, by name and `Debug` form, for the ROM
/// test.
pub fn embedded_debug_fields(world: &World) -> Vec<(&'static str, String)> {
    let icons: Vec<u8> = world
        .players
        .health
        .entries
        .iter()
        .map(|e| e.hud_icon)
        .collect();
    vec![
        (
            "property_defaults",
            format!("{:?}", world.framework.body.property_defaults),
        ),
        (
            "bound_factors",
            format!("{:?}", world.collision.bound_factors),
        ),
        (
            "bounds_margins",
            format!("{:?}", world.spatial.bounds_margins),
        ),
        ("marker_kinds", format!("{:?}", world.triggers.marker_kinds)),
        ("level_rules", format!("{:?}", world.manager.levels.rules)),
        (
            "level_features",
            format!("{:?}", world.manager.levels.features),
        ),
        ("shadow", format!("{:?}", world.players.effects.shadow)),
        ("health_icons", format!("{icons:?}")),
        (
            "rumble_threshold",
            format!("{:?}", world.engine.rumble.replace_threshold),
        ),
        (
            "prop_models",
            format!("{:?}", world.framework.props.tables.models),
        ),
        (
            "prop_sprites",
            format!("{:?}", world.framework.props.tables.sprites),
        ),
        ("mode_flags", format!("{:?}", world.cameras.mode_flags)),
        ("node_strides", format!("{:?}", world.cameras.node_strides)),
        ("sky_table", format!("{:?}", world.scene.sky_table)),
        (
            "restart_table",
            format!("{:?}", world.transit.restart_table),
        ),
        (
            "chuffy_tables",
            format!("{:?}", world.transit.chuffy_tables),
        ),
        ("goto_tables", format!("{:?}", world.transit.goto_tables)),
        (
            "map_exit_tables",
            format!("{:?}", world.transit.map_exit_tables),
        ),
    ]
}
