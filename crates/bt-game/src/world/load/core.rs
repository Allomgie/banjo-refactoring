//! Load rows of the tables of `bt_game_core` and `bt_core`: one [`LoadTable`]
//! per table type, each with the place of its decomp symbol, its row layout
//! and its parse. No value of a table is here (C-L2).

use super::{LoadError, LoadFailure, LoadTable, RomData, Row, TablePlace, rows};
use bt_core::math::curve_lookup::CurvePoint;
use bt_game_core::subsystems::cheats::{CheatRow, CheatTables};
use bt_game_core::subsystems::dialog::DialogTables;
use bt_game_core::subsystems::dialog::camera::DialogCameraTables;
use bt_game_core::subsystems::dialog::first_time::{FirstTimeText, FirstTimeTexts};
use bt_game_core::subsystems::dialog::zoombox::tables::ZoomboxTables;
use bt_game_core::subsystems::progress::global_settings::{SaveTables, SoundModeRow};
use bt_game_core::subsystems::progress::world_unlocks::{HiddenRomValue, WorldRow, WorldTable};
use bt_game_core::subsystems::ui::intro_text::{IntroTextRecord, IntroTextTables, IntroTiming};
use bt_game_core::world::manager::map_table::{MapRecord, MapTable};
use bt_game_core::world::manager::{LevelId, MapId, MapOptions};

/// `D_8011A7C0`: the slide's steps, `s8[16]`.
const SLIDE_STEPS: TablePlace = TablePlace::core(0x8011_A7C0);

impl LoadTable for DialogTables {
    fn load(rom: &RomData) -> Result<Self, LoadError> {
        let bytes = rom.table("DialogTables", SLIDE_STEPS, 16)?;
        Ok(DialogTables {
            slide_steps: std::array::from_fn(|i| Row(bytes).i8(i)),
        })
    }
}

/// `D_80800210_gcsectionDll`: the map table (overlay 677), 229 rows of six
/// bytes.
const MAP_TABLE: TablePlace = TablePlace::overlay(677, 0x8080_0210);
const MAP_ROWS: usize = 229;
const MAP_ROW: usize = 6;

impl LoadTable for MapTable {
    fn load(rom: &RomData) -> Result<Self, LoadError> {
        let bytes = rom.table("MapTable", MAP_TABLE, MAP_ROWS * MAP_ROW)?;
        Ok(MapTable {
            rows: rows(bytes, MAP_ROW)
                .map(|row| MapRecord {
                    map: MapId(row.u16(0)),
                    // The halfword, sign-extended as the original reads it.
                    options: MapOptions(i32::from(row.i16(2)) as u32),
                    level: LevelId(row.u8(4)),
                })
                .collect(),
        })
    }
}

/// `D_808008E0_sujiggy`: the world table (overlay 849), eleven rows of 0x18
/// bytes.
const WORLD_TABLE: TablePlace = TablePlace::overlay(849, 0x8080_08E0);
const WORLD_ROWS: usize = 11;
const WORLD_ROW: usize = 0x18;

impl LoadTable for WorldTable {
    fn load(rom: &RomData) -> Result<Self, LoadError> {
        let bytes = rom.table("WorldTable", WORLD_TABLE, WORLD_ROWS * WORLD_ROW)?;
        Ok(WorldTable {
            rows: rows(bytes, WORLD_ROW)
                .map(|row| WorldRow {
                    cost: row.u8(0x00),
                    picture: HiddenRomValue(row.u32(0x04)),
                    challenge: row.u8(0x08),
                    time_limit: row.u8(0x09),
                    cutscene: HiddenRomValue(row.u32(0x0C)),
                    puzzle_counts: [row.u8(0x11), row.u8(0x12)],
                    door_style: row.u8(0x13),
                    door_target: row.u16(0x14),
                })
                .collect(),
        })
    }
}

/// `D_80800560_glglobalsettings`: the four sound modes (overlay 699), a
/// halfword output and a halfword volume each.
const SOUND_MODES: TablePlace = TablePlace::overlay(699, 0x8080_0560);

impl LoadTable for SaveTables {
    fn load(rom: &RomData) -> Result<Self, LoadError> {
        let bytes = rom.table("SaveTables", SOUND_MODES, 16)?;
        let mut modes = rows(bytes, 4).map(|row| SoundModeRow {
            output: row.i16(0),
            volume: row.i16(2),
        });
        Ok(SaveTables {
            sound_modes: std::array::from_fn(|_| modes.next().unwrap_or_default()),
        })
    }
}

/// `D_8011B5B8`: thirteen cheat rows of four halfwords, then (`D_8011B620`)
/// the seven pairs of the capacity cheats.
const CHEATS: TablePlace = TablePlace::core(0x8011_B5B8);
const CHEAT_ROWS: usize = 13;
const CHEAT_PAIRS: usize = 7;

impl LoadTable for CheatTables {
    fn load(rom: &RomData) -> Result<Self, LoadError> {
        let bytes = rom.table("CheatTables", CHEATS, CHEAT_ROWS * 8 + CHEAT_PAIRS * 4)?;
        let (cheats, pairs) = bytes.split_at(CHEAT_ROWS * 8);
        let mut gating = rows(pairs, 4).map(|row| (row.i16(0), row.i16(2)));
        Ok(CheatTables {
            rows: rows(cheats, 8)
                .map(|row| CheatRow {
                    unlock: row.u16(0),
                    disabled: row.u16(2),
                    active: row.u16(4),
                    text: row.u16(6),
                })
                .collect(),
            gating: std::array::from_fn(|_| gating.next().unwrap_or_default()),
        })
    }
}

/// `D_80803E44_gczoombox`: the slide's curve, seven points of two floats
/// (overlay 654); `D_80803E30_gczoombox`: the icons' sprites, ten halfwords.
const SLIDE_CURVE: TablePlace = TablePlace::overlay(654, 0x8080_3E44);
const ICON_SPRITES: TablePlace = TablePlace::overlay(654, 0x8080_3E30);

impl LoadTable for ZoomboxTables {
    fn load(rom: &RomData) -> Result<Self, LoadError> {
        let curve = rom.table("ZoomboxTables", SLIDE_CURVE, 7 * 8)?;
        let icons = rom.table("ZoomboxTables", ICON_SPRITES, 20)?;
        Ok(ZoomboxTables {
            slide_curve: rows(curve, 8)
                .map(|row| CurvePoint {
                    x: row.f32(0),
                    y: row.f32(4),
                })
                .collect(),
            icon_sprites: rows(icons, 2).map(|row| row.i16(0)).collect(),
        })
    }
}

/// `D_808000E0_sudialog`: the first-time texts (overlay 833), rows of a flag
/// and a dialog halfword up to the first negative flag.
const FIRST_TIME: TablePlace = TablePlace::overlay(833, 0x8080_00E0);
const FIRST_TIME_ROWS: usize = 20;

impl LoadTable for FirstTimeTexts {
    fn load(rom: &RomData) -> Result<Self, LoadError> {
        let bytes = rom.table("FirstTimeTexts", FIRST_TIME, FIRST_TIME_ROWS * 4)?;
        Ok(FirstTimeTexts {
            rows: rows(bytes, 4)
                .map(|row| FirstTimeText {
                    flag: row.i16(0),
                    dialog: row.i16(2),
                })
                .take_while(|row| row.flag >= 0)
                .collect(),
        })
    }
}

/// `D_808007C0_gcdialogcamera`: 21 framings of four floats (overlay 669).
const FRAMINGS: TablePlace = TablePlace::overlay(669, 0x8080_07C0);

impl LoadTable for DialogCameraTables {
    fn load(rom: &RomData) -> Result<Self, LoadError> {
        let bytes = rom.table("DialogCameraTables", FRAMINGS, 21 * 16)?;
        Ok(DialogCameraTables {
            framings: rows(bytes, 16)
                .map(|row| std::array::from_fn(|i| row.f32(4 * i)))
                .collect(),
        })
    }
}

/// The intro text: `D_80800250_gcintrotext`, 199 packed words (overlay 671);
/// `D_8080056C_gcintrotext` and `D_80800570_gcintrotext`, the excluded maps
/// (two and 24 halfwords); `D_808007A0_chintrotext`, three timing rows
/// (overlay 285).
const INTRO_RECORDS: TablePlace = TablePlace::overlay(671, 0x8080_0250);
const INTRO_EXCLUDED: TablePlace = TablePlace::overlay(671, 0x8080_056C);
const INTRO_TIMINGS: TablePlace = TablePlace::overlay(285, 0x8080_07A0);
const INTRO_RECORD_COUNT: usize = 199;
const INTRO_EXCLUDED_COUNT: usize = 26;

impl LoadTable for IntroTextTables {
    fn load(rom: &RomData) -> Result<Self, LoadError> {
        let name = "IntroTextTables";
        let records = rom.table(name, INTRO_RECORDS, INTRO_RECORD_COUNT * 4)?;
        let excluded = rom.table(name, INTRO_EXCLUDED, INTRO_EXCLUDED_COUNT * 2)?;
        let timings = rom.table(name, INTRO_TIMINGS, 3 * 16)?;
        Ok(IntroTextTables {
            records: rows(records, 4)
                .map(|row| {
                    let word = row.u32(0);
                    IntroTextRecord {
                        map: MapId((word >> 22) as u16),
                        strings: ((word >> 6) & 0xFFFF) as u16,
                        index: (word & 0x3F) as u8,
                    }
                })
                .collect(),
            excluded: rows(excluded, 2).map(|row| MapId(row.u16(0))).collect(),
            timings: rows(timings, 16)
                .map(|row| IntroTiming {
                    fade_in: row.f32(0),
                    hold: row.f32(4),
                    fade_out: row.f32(8),
                    line_height: row.i32(12),
                })
                .collect(),
        })
    }
}

// --- The row tables of the player, the effects and the cutscenes ---

use bt_core::math::color::Rgb8;
use bt_core::math::vec3::Vec3;
use bt_game_core::actors::player::TransformationId;
use bt_game_core::actors::player::effects::shadow::ShadowTables;
use bt_game_core::actors::player::movement::MovementData;
use bt_game_core::actors::player::movement::climb_target::ClimbPropList;
use bt_game_core::actors::player::states::banjo::pack_whack::PackWhackTables;
use bt_game_core::actors::player::states::climb::{ClimbSoundRow, ClimbSounds};
use bt_game_core::actors::player::states::ledge_hang::LedgeTables;
use bt_game_core::actors::player::states::ride::RideAnimation;
use bt_game_core::actors::player::vitals::air::AirRow;
use bt_game_core::actors::player::vitals::fall_damage::FallRow;
use bt_game_core::actors::transformations::mumbo::states::idle::IdleFidgets;
use bt_game_core::subsystems::cutscene::intro_sync::{
    IntroSpeedRow, IntroStartRow, SPEED_ROWS, START_ROWS,
};
use bt_game_core::subsystems::effects::footsteps::{PairedStepRow, SingleStepRow};
use bt_game_core::world::mesh_fx::MeshWaveTable;
use bt_game_core::world::mesh_fx::bounce::{BounceSettings, BounceTable};
use bt_game_core::world::mesh_fx::furnace_fire::{FurnaceSettings, FurnaceTables};
use bt_game_core::world::mesh_fx::twinkle::TwinklePalette;
use bt_game_core::world::mesh_fx::vp::wibble::WibblePreset;
use bt_game_core::world::mesh_fx::wibble::{WIBBLE_ROWS, WibbleSettingsTable};

/// The words of the ROM a loader reads from the core segments, as one place
/// each: reads `len` bytes at the link address `address`.
fn core_bytes<'a>(
    rom: &'a RomData,
    table: &'static str,
    address: u32,
    len: usize,
) -> Result<&'a [u8], LoadError> {
    rom.table(table, TablePlace::core(address), len)
}

/// `D_8011AA80`: the air meter's rows of the eight waters, 0x14 bytes each.
impl LoadTable for Vec<AirRow> {
    fn load(rom: &RomData) -> Result<Self, LoadError> {
        let bytes = core_bytes(rom, "AirRow", 0x8011_AA80, 8 * 0x14)?;
        Ok(rows(bytes, 0x14)
            .map(|row| AirRow {
                air_per_piece: row.f32(0x00),
                sound: row.i16(0x04),
                sound_arg: row.i16(0x06),
                sound_value: row.f32(0x08),
                drown_interrupt: row.i16(0x0C),
                coughs: row.i16(0x0E),
                drown_interval: row.f32(0x10),
            })
            .collect())
    }
}

/// `D_80117E60`: the fall damage's rows, four bytes each (0x30 bytes).
impl LoadTable for Vec<FallRow> {
    fn load(rom: &RomData) -> Result<Self, LoadError> {
        let bytes = core_bytes(rom, "FallRow", 0x8011_7E60, 0x30)?;
        Ok(rows(bytes, 4)
            .map(|row| FallRow {
                height: row.i16(0),
                kind: row.u8(2),
                amount: row.u8(3),
            })
            .collect())
    }
}

/// `D_808009D0_bsride` (overlay 85): eight rows of the scripted ride, 0x14
/// bytes each.
impl LoadTable for [RideAnimation; 8] {
    fn load(rom: &RomData) -> Result<Self, LoadError> {
        let place = TablePlace::overlay(85, 0x8080_09D0);
        let bytes = rom.table("RideAnimation", place, 8 * 0x14)?;
        let mut rows = rows(bytes, 0x14).map(|row| RideAnimation {
            interrupt: row.i16(0x00),
            animation: row.i16(0x02),
            duration: row.f32(0x04),
            loops: row.u8(0x08),
            waits: row.u8(0x09),
            pose: row.u8(0x0A),
            pad: row.u8(0x0B),
            subrange_end: row.f32(0x0C),
            trigger_time: row.f32(0x10),
        });
        Ok(std::array::from_fn(|_| rows.next().unwrap_or_default()))
    }
}

/// `D_80800830_fxstep` (overlay 718): the paired footstep rows, 0x18 bytes
/// each (0x270 bytes).
impl LoadTable for Vec<PairedStepRow> {
    fn load(rom: &RomData) -> Result<Self, LoadError> {
        let place = TablePlace::overlay(718, 0x8080_0830);
        let bytes = rom.table("PairedStepRow", place, 0x270)?;
        Ok(rows(bytes, 0x18)
            .map(|row| PairedStepRow {
                surface: row.i16(0x00),
                sounds: [row.i16(0x02), row.i16(0x04)],
                pitches: [row.f32(0x08), row.f32(0x0C)],
                pitch_range: row.f32(0x10),
                volume: row.i16(0x14),
            })
            .collect())
    }
}

/// `D_80800AA0_fxstep` (overlay 718): the single footstep rows, 0x10 bytes
/// each (0x170 bytes).
impl LoadTable for Vec<SingleStepRow> {
    fn load(rom: &RomData) -> Result<Self, LoadError> {
        let place = TablePlace::overlay(718, 0x8080_0AA0);
        let bytes = rom.table("SingleStepRow", place, 0x170)?;
        Ok(rows(bytes, 0x10)
            .map(|row| SingleStepRow {
                surface: row.i16(0x00),
                sound: row.i16(0x02),
                pitch: row.f32(0x04),
                pitch_range: row.f32(0x08),
                volume: row.i16(0x0C),
            })
            .collect())
    }
}

/// `D_808004A0_glintrosyncDll` (overlay 695): the intro's start rows, a map
/// word and a time each.
impl LoadTable for [IntroStartRow; START_ROWS] {
    fn load(rom: &RomData) -> Result<Self, LoadError> {
        let place = TablePlace::overlay(695, 0x8080_04A0);
        let bytes = rom.table("IntroStartRow", place, START_ROWS * 8)?;
        let mut rows = rows(bytes, 8).map(|row| IntroStartRow {
            map: row.i32(0),
            time: row.f32(4),
        });
        Ok(std::array::from_fn(|_| rows.next().unwrap_or_default()))
    }
}

/// `D_808004F8_glintrosyncDll` (overlay 695): the intro's speed rows.
impl LoadTable for [IntroSpeedRow; SPEED_ROWS] {
    fn load(rom: &RomData) -> Result<Self, LoadError> {
        let place = TablePlace::overlay(695, 0x8080_04F8);
        let bytes = rom.table("IntroSpeedRow", place, SPEED_ROWS * 8)?;
        let mut rows = rows(bytes, 8).map(|row| IntroSpeedRow {
            map: row.i32(0),
            speed: row.f32(4),
        });
        Ok(std::array::from_fn(|_| rows.next().unwrap_or_default()))
    }
}

/// `D_80123580`: the mesh waves' rows of four halfwords (map, mesh, period,
/// amplitude), the last with map 0.
impl LoadTable for MeshWaveTable {
    fn load(rom: &RomData) -> Result<Self, LoadError> {
        let bytes = core_bytes(rom, "MeshWaveTable", 0x8012_3580, 0x10)?;
        Ok(MeshWaveTable {
            rows: rows(bytes, 8)
                .map(|row| std::array::from_fn(|i| row.i16(2 * i)))
                .collect(),
        })
    }
}

/// `D_8011A2E0`: the maps without a projected shadow, halfwords ended by -1
/// (0x18 bytes).
impl LoadTable for ShadowTables {
    fn load(rom: &RomData) -> Result<Self, LoadError> {
        let bytes = core_bytes(rom, "ShadowTables", 0x8011_A2E0, 0x18)?;
        Ok(ShadowTables {
            blob_only_maps: rows(bytes, 2).map(|row| row.i16(0)).collect(),
        })
    }
}

/// `D_808008C0_bsclimb` (overlay 34): three rows of 20 bytes: a halfword that
/// is not read, the sound, and the pitch and volume of two steps.
impl LoadTable for ClimbSounds {
    fn load(rom: &RomData) -> Result<Self, LoadError> {
        let place = TablePlace::overlay(34, 0x8080_08C0);
        let bytes = rom.table("ClimbSounds", place, 3 * 20)?;
        Ok(ClimbSounds {
            rows: rows(bytes, 20)
                .map(|row| ClimbSoundRow {
                    sound: row.i16(0x02),
                    steps: [
                        (row.f32(0x04), row.i32(0x08)),
                        (row.f32(0x0C), row.i32(0x10)),
                    ],
                })
                .collect(),
        })
    }
}

/// The movement's ROM content: the physics' defaults (`D_80117EF0` and the
/// word after it), the climb's prop kinds (`D_80117EB0`, four words), the
/// normal of a tracker without a floor (`D_8011A890`, three floats) and the
/// splash's pitch (`D_80125490`).
impl LoadTable for MovementData {
    fn load(rom: &RomData) -> Result<Self, LoadError> {
        let name = "MovementData";
        let normal = Row(core_bytes(rom, name, 0x8011_A890, 12)?);
        let props = Row(core_bytes(rom, name, 0x8011_7EB0, 16)?);
        let splash = Row(core_bytes(rom, name, 0x8012_5490, 4)?);
        let physics = Row(core_bytes(rom, name, 0x8011_7EF0, 8)?);
        Ok(MovementData {
            no_floor_normal: Vec3 {
                x: normal.f32(0),
                y: normal.f32(4),
                z: normal.f32(8),
            },
            climb_props: ClimbPropList(std::array::from_fn(|i| props.i32(4 * i))),
            splash_pitch: splash.f32(0),
            default_gravity: physics.f32(0),
            default_terminal_velocity: physics.f32(4),
        })
    }
}

/// The ledge hang's tables in overlay 74 (`bsledge`): the shimmy's three
/// sounds (`D_80801340_bsledge`, halfwords) and the two fidget lists
/// (`D_80801388_bsledge`: eight bytes, `D_80801390_bsledge`: five).
impl LoadTable for LedgeTables {
    fn load(rom: &RomData) -> Result<Self, LoadError> {
        let name = "LedgeTables";
        let sounds = rom.table(name, TablePlace::overlay(74, 0x8080_1340), 6)?;
        let pair = rom.table(name, TablePlace::overlay(74, 0x8080_1388), 8)?;
        let banjo = rom.table(name, TablePlace::overlay(74, 0x8080_1390), 5)?;
        Ok(LedgeTables {
            fidget_sounds: rows(sounds, 2).map(|row| row.i16(0)).collect(),
            pair_fidgets: pair.to_vec(),
            banjo_fidgets: banjo.to_vec(),
        })
    }
}

/// `D_808004D0_bsbanpackwhack` (overlay 6): the impact's particle script,
/// 15 words read as 30 halfwords.
impl LoadTable for PackWhackTables {
    fn load(rom: &RomData) -> Result<Self, LoadError> {
        let place = TablePlace::overlay(6, 0x8080_04D0);
        let bytes = rom.table("PackWhackTables", place, 60)?;
        let mut halves = rows(bytes, 2).map(|row| row.i16(0));
        Ok(PackWhackTables {
            impact_script: std::array::from_fn(|_| halves.next().unwrap_or_default()),
        })
    }
}

/// `D_80800400_bsmumstill` (overlay 80): the phase of each step of Mumbo's
/// fidget cycle, four bytes.
impl LoadTable for IdleFidgets {
    fn load(rom: &RomData) -> Result<Self, LoadError> {
        let place = TablePlace::overlay(80, 0x8080_0400);
        let bytes = rom.table("IdleFidgets", place, 4)?;
        Ok(IdleFidgets {
            modes: std::array::from_fn(|i| bytes[i]),
        })
    }
}

/// `D_80800D00_chboilerid` (overlay 276): three rows of 15 halfwords, then
/// `D_80800DFC_chboilerid`: the colour the glow blends towards.
impl LoadTable for FurnaceTables {
    fn load(rom: &RomData) -> Result<Self, LoadError> {
        let name = "FurnaceTables";
        let settings = rom.table(name, TablePlace::overlay(276, 0x8080_0D00), 3 * 30)?;
        let colour = Row(rom.table(name, TablePlace::overlay(276, 0x8080_0DFC), 3)?);
        let mut rows = rows(settings, 30).map(|row| FurnaceSettings {
            glow_wave: std::array::from_fn(|i| row.i16(2 * i)),
            height_wave: std::array::from_fn(|i| row.i16(8 + 2 * i)),
            ripple_wave: std::array::from_fn(|i| row.i16(16 + 2 * i)),
            ripple_amplitude: row.i16(24),
            texture_shift: row.i16(26),
            height_amplitude: row.i16(28),
        });
        Ok(FurnaceTables {
            settings: std::array::from_fn(|_| rows.next().unwrap_or_default()),
            fire_color: Rgb8 {
                r: colour.u8(0),
                g: colour.u8(1),
                b: colour.u8(2),
            },
        })
    }
}

/// `D_80800E50_idbounce` (overlay 733): 15 rows of 0x20 bytes.
impl LoadTable for BounceTable {
    fn load(rom: &RomData) -> Result<Self, LoadError> {
        let place = TablePlace::overlay(733, 0x8080_0E50);
        let bytes = rom.table("BounceTable", place, 15 * 0x20)?;
        Ok(BounceTable {
            rows: rows(bytes, 0x20)
                .map(|row| BounceSettings {
                    mesh_id: row.i32(0x00),
                    strength: row.f32(0x04),
                    inner_radius: row.f32(0x08),
                    outer_radius: row.f32(0x0C),
                    spring: row.f32(0x10),
                    damping: row.f32(0x14),
                    launch_threshold: row.f32(0x18),
                    launch_scale: row.f32(0x1C),
                })
                .collect(),
        })
    }
}

/// `D_80800970_idtwinklecolour` (overlay 747): five colours of three bytes.
impl LoadTable for TwinklePalette {
    fn load(rom: &RomData) -> Result<Self, LoadError> {
        let place = TablePlace::overlay(747, 0x8080_0970);
        let bytes = rom.table("TwinklePalette", place, 15)?;
        Ok(TwinklePalette {
            colors: bytes.chunks_exact(3).map(|c| [c[0], c[1], c[2]]).collect(),
        })
    }
}

/// `D_80800770_idwibble` (overlay 745): six rows of 16 bytes.
impl LoadTable for WibbleSettingsTable {
    fn load(rom: &RomData) -> Result<Self, LoadError> {
        let place = TablePlace::overlay(745, 0x8080_0770);
        let bytes = rom.table("WibbleSettingsTable", place, WIBBLE_ROWS * 16)?;
        let mut rows = rows(bytes, 16).map(|row| WibblePreset {
            wavelength: row.f32(0x00),
            height: row.f32(0x04),
            speed: row.f32(0x08),
            shade: row.u8(0x0C),
            wobble: row.u8(0x0D),
            id: row.i16(0x0E),
        });
        Ok(WibbleSettingsTable {
            rows: std::array::from_fn(|_| rows.next().unwrap_or_default()),
        })
    }
}

// --- The tables inside states, filled by `load_embedded` ---

use bt_game_core::actors::framework::state::{PropertyDefault, PropertyDefaults};
use bt_game_core::subsystems::collision::BoundFactors;
use bt_game_core::subsystems::progress::GameFlag;
use bt_game_core::world::manager::level::LevelRule;
use bt_game_core::world::spatial::world_bounds::WorldBoundsMargin;
use bt_game_core::world::triggers::TriggerMarkerRow;

/// `D_8011B960`: eleven property defaults of eight bytes.
impl LoadTable for PropertyDefaults {
    fn load(rom: &RomData) -> Result<Self, LoadError> {
        let bytes = core_bytes(rom, "PropertyDefaults", 0x8011_B960, 11 * 8)?;
        Ok(PropertyDefaults(
            rows(bytes, 8)
                .map(|row| PropertyDefault {
                    flags: row.u8(1),
                    value: row.f32(4),
                })
                .collect(),
        ))
    }
}

/// `D_801259A0`: the sweep's and the spheres' reach.
impl LoadTable for BoundFactors {
    fn load(rom: &RomData) -> Result<Self, LoadError> {
        let bytes = core_bytes(rom, "BoundFactors", 0x8012_59A0, 8)?;
        Ok(BoundFactors {
            sweep: Row(bytes).f32(0),
            spheres: Row(bytes).f32(4),
        })
    }
}

/// `D_80117EC0`: three rows of seven halfwords (map, three below, three above).
impl LoadTable for Vec<WorldBoundsMargin> {
    fn load(rom: &RomData) -> Result<Self, LoadError> {
        let bytes = core_bytes(rom, "WorldBoundsMargin", 0x8011_7EC0, 3 * 14)?;
        Ok(rows(bytes, 14)
            .map(|row| WorldBoundsMargin {
                map: row.i16(0),
                below: [row.i16(2), row.i16(4), row.i16(6)],
                above: [row.i16(8), row.i16(10), row.i16(12)],
            })
            .collect())
    }
}

/// `D_8011AA10`: seven rows of a marker kind and a trigger kind.
impl LoadTable for Vec<TriggerMarkerRow> {
    fn load(rom: &RomData) -> Result<Self, LoadError> {
        let bytes = core_bytes(rom, "TriggerMarkerRow", 0x8011_AA10, 7 * 4)?;
        Ok(rows(bytes, 4)
            .map(|row| TriggerMarkerRow {
                marker_kind: row.u16(0),
                trigger_kind: row.u16(2),
            })
            .collect())
    }
}

/// `D_808003D0_gclevel` (overlay 676): ten rules of eight bytes. The level's
/// "from map" is -1 for any.
impl LoadTable for Vec<LevelRule> {
    fn load(rom: &RomData) -> Result<Self, LoadError> {
        let place = TablePlace::overlay(676, 0x8080_03D0);
        let bytes = rom.table("LevelRule", place, 10 * 8)?;
        Ok(rows(bytes, 8)
            .map(|row| LevelRule {
                level: row.i16(0),
                flag: GameFlag(row.u16(2)),
                from_map: match row.i16(4) {
                    -1 => None,
                    map => Some(MapId(map as u16)),
                },
                exits: [row.i8(6), row.i8(7)],
            })
            .collect())
    }
}

/// `D_808003C0_gclevel` (overlay 676): the feature bits of the levels, 15
/// bytes.
pub fn level_features(rom: &RomData) -> Result<Vec<u8>, LoadError> {
    let place = TablePlace::overlay(676, 0x8080_03C0);
    Ok(rom.table("LevelFeatures", place, 15)?.to_vec())
}

/// `D_8011B640`: the health display's icon of each of the 21 transformations
/// (the first byte of each three; the healths are game state).
pub fn health_icons(rom: &RomData) -> Result<[u8; 21], LoadError> {
    let bytes = core_bytes(rom, "HealthTable", 0x8011_B640, 21 * 3)?;
    Ok(std::array::from_fn(|i| bytes[3 * i]))
}

// --- The transit tables ---

use bt_game_core::world::scene::sky::SkyTable;
use bt_game_core::world::transit::chuffy::{
    ChuffyStation, ChuffyTables, StationFlags, TimetableRow,
};
use bt_game_core::world::transit::map_exits::MapExitTables;
use bt_game_core::world::transit::restart::RestartRow;
use bt_game_core::world::transit::{GotoTables, RestartTable};

/// `D_808000D0_surestart` (overlay 851): 20 rows of six bytes.
impl LoadTable for RestartTable {
    fn load(rom: &RomData) -> Result<Self, LoadError> {
        let place = TablePlace::overlay(851, 0x8080_00D0);
        let bytes = rom.table("RestartTable", place, 20 * 6)?;
        Ok(RestartTable {
            rows: rows(bytes, 6)
                .map(|row| RestartRow {
                    respawn_map: MapId(row.u16(0)),
                    home_map: MapId(row.u16(2)),
                    transformation: TransformationId(row.u8(4)),
                    entrance: row.u8(5),
                })
                .collect(),
        })
    }
}

/// `D_80801040_gcsectionskip` (overlay 653): sixteen bytes.
impl LoadTable for MapExitTables {
    fn load(rom: &RomData) -> Result<Self, LoadError> {
        let place = TablePlace::overlay(653, 0x8080_1040);
        let bytes = rom.table("MapExitTables", place, 16)?;
        Ok(MapExitTables {
            counter_exits: std::array::from_fn(|i| bytes[i]),
        })
    }
}

/// The game's flags are halfwords; a flag of -1 in a row is no flag.
fn optional_flag(value: i32) -> Option<GameFlag> {
    (value != -1).then_some(GameFlag(value as u16))
}

/// The Chuffy tables: the controls' stations (`D_80800B20_chchuffycont`,
/// overlay 433: seven rows of five halfwords), the engine's flags
/// (`D_8080247C_chchuffy`, overlay 432: seven rows of four halfwords) and its
/// map offsets (`D_808024B4_chchuffy`: seven words), the boards' timetable
/// (`D_80800730_chtimetable`, overlay 405: seven rows of five words) and its
/// camera (`D_808007BC_chtimetable`: four floats), and the engine's sound
/// (`D_80800B78_chchuffycont`: a position; `D_80800B68_chchuffycont`: four
/// words).
impl LoadTable for ChuffyTables {
    fn load(rom: &RomData) -> Result<Self, LoadError> {
        let name = "ChuffyTables";
        let at = |overlay: u16, address: u32, len: usize| {
            rom.table(name, TablePlace::overlay(overlay, address), len)
        };
        let stations = at(433, 0x8080_0B20, 7 * 10)?;
        let flags = at(432, 0x8080_247C, 7 * 8)?;
        let offsets = at(432, 0x8080_24B4, 7 * 4)?;
        let timetable = at(405, 0x8080_0730, 7 * 20)?;
        let camera = Row(at(405, 0x8080_07BC, 16)?);
        let position = Row(at(433, 0x8080_0B78, 12)?);
        let sound = Row(at(433, 0x8080_0B68, 16)?);
        Ok(ChuffyTables {
            stations: rows(stations, 10)
                .map(|row| ChuffyStation {
                    map: MapId(row.u16(0)),
                    here_flag: GameFlag(row.u16(2)),
                    destination_flag: GameFlag(row.u16(4)),
                    unlock_flag: optional_flag(i32::from(row.i16(6))),
                    menu_text: row.i16(8),
                })
                .collect(),
            station_flags: rows(flags, 8)
                .map(|row| StationFlags {
                    here_flag: GameFlag(row.u16(0)),
                    destination_flag: GameFlag(row.u16(2)),
                    camera_pods: [row.i16(4), row.i16(6)],
                })
                .collect(),
            station_map_offsets: rows(offsets, 4).map(|row| row.u32(0)).collect(),
            timetable: rows(timetable, 20)
                .map(|row| TimetableRow {
                    map: MapId(row.u32(0) as u16),
                    here_flag: GameFlag(row.u32(4) as u16),
                    dialog: row.i32(8),
                    destination_flag: GameFlag(row.u32(12) as u16),
                    unlock_flag: optional_flag(row.i32(16)),
                })
                .collect(),
            board_camera: std::array::from_fn(|i| camera.f32(4 * i)),
            engine_sound_position: Vec3 {
                x: position.f32(0),
                y: position.f32(4),
                z: position.f32(8),
            },
            engine_sound: std::array::from_fn(|i| sound.u32(4 * i)),
        })
    }
}

/// The goto tables in overlay 652 (`gcgoto`): four lists of exit bytes from
/// `D_80800710_gcgoto` (16, 12, 16 and 4 bytes, each up to its byte of -1),
/// and the markers' ids from `D_80800740_gcgoto` (four words up to a -1).
impl LoadTable for GotoTables {
    fn load(rom: &RomData) -> Result<Self, LoadError> {
        let name = "GotoTables";
        let lists = rom.table(name, TablePlace::overlay(652, 0x8080_0710), 48)?;
        let ids = rom.table(name, TablePlace::overlay(652, 0x8080_0740), 16)?;
        let mut rest = lists;
        let lagoon_exits = [16, 12, 16, 4].map(|size| {
            let (list, tail) = rest.split_at(size);
            rest = tail;
            list.iter()
                .map(|&byte| byte as i8)
                .take_while(|&byte| byte != -1)
                .collect()
        });
        Ok(GotoTables {
            lagoon_exits,
            warp_marker_ids: rows(ids, 4)
                .map(|row| row.i32(0))
                .take_while(|&id| id != -1)
                .collect(),
        })
    }
}

// --- The props' lookup tables ---

use bt_game_core::actors::framework::props::tables::{PropModelTable, PropSpriteTable};

/// `D_80800040_gsproplookup` (overlay 732): 90 halfwords, the model asset of
/// each prop type.
impl LoadTable for PropModelTable {
    fn load(rom: &RomData) -> Result<Self, LoadError> {
        let place = TablePlace::overlay(732, 0x8080_0040);
        let bytes = rom.table("PropModelTable", place, 0xB4)?;
        Ok(PropModelTable(
            rows(bytes, 2).map(|row| row.i16(0)).collect(),
        ))
    }
}

/// `D_808000F4_gsproplookup` (overlay 732): 62 halfwords, the sprite asset of
/// each prop type.
impl LoadTable for PropSpriteTable {
    fn load(rom: &RomData) -> Result<Self, LoadError> {
        let place = TablePlace::overlay(732, 0x8080_00F4);
        let bytes = rom.table("PropSpriteTable", place, 0x7C)?;
        Ok(PropSpriteTable(
            rows(bytes, 2).map(|row| row.i16(0)).collect(),
        ))
    }
}

/// `D_80800510_gcskyDll` (overlay 667): rows of 0x24 bytes up to and with the
/// row of map 0. A table without that row is a [`LoadFailure::Field`].
impl LoadTable for SkyTable {
    fn load(rom: &RomData) -> Result<Self, LoadError> {
        let place = TablePlace::overlay(667, 0x8080_0510);
        let bytes = rom.table("SkyTable", place, 0x610)?;
        if !rows(bytes, 0x24).any(|row| row.i16(0) == 0) {
            return Err(LoadError {
                table: "SkyTable",
                reason: LoadFailure::Field("a row of map 0 ends the table"),
            });
        }
        Ok(SkyTable::from_bytes(bytes))
    }
}

// --- The camera's tables ---

use bt_game_core::subsystems::camera::dynamic::{ModeFlagRow, ModeFlags};
use bt_game_core::subsystems::camera::nodes::NodeStrides;

/// `D_801247A0`: 27 rows of 0x10 bytes; the two halfwords at +0xC and +0xE
/// are the flags.
impl LoadTable for ModeFlags {
    fn load(rom: &RomData) -> Result<Self, LoadError> {
        let bytes = core_bytes(rom, "ModeFlags", 0x8012_47A0, 27 * 0x10)?;
        Ok(ModeFlags {
            rows: rows(bytes, 0x10)
                .map(|row| ModeFlagRow {
                    turnable: row.i16(0xC),
                    reset: row.i16(0xE),
                })
                .collect(),
        })
    }
}

/// `D_8011951C`: the record size of each of the nine node kinds.
impl LoadTable for NodeStrides {
    fn load(rom: &RomData) -> Result<Self, LoadError> {
        let bytes = core_bytes(rom, "NodeStrides", 0x8011_951C, 9 * 4)?;
        Ok(NodeStrides(rows(bytes, 4).map(|row| row.i32(0)).collect()))
    }
}

/// `D_80041730`: the time a running rumble effect may have left and still be
/// replaced by any new request.
pub fn rumble_threshold(rom: &RomData) -> Result<f32, LoadError> {
    let bytes = core_bytes(rom, "RumbleThreshold", 0x8004_1730, 4)?;
    Ok(Row(bytes).f32(0))
}
