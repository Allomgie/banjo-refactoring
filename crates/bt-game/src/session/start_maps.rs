//! The two maps a game starts on (`overlays/co/section.c`, module
//! `session::start_maps`): the original's two entry points return code
//! literals.

use bt_game_core::world::manager::MapId;

/// Spiral Mountain (`MAP_AF_SM_SPIRAL_MOUNTAIN`): where a new game starts.
pub const NEW_GAME_MAP: MapId = MapId(0xAF);

/// The intro cutscene's map (`MAP_18B_CS_STARTUP_INTRO`): where the boot
/// starts.
pub const INTRO_MAP: MapId = MapId(0x18B);

/// The map a new game starts on (`_cosection_entrypoint_0`).
#[doc(alias = "_cosection_entrypoint_0")]
#[doc(alias = "cosection_entrypoint_0")]
pub const fn new_game_map() -> MapId {
    NEW_GAME_MAP
}

/// The map of the boot's intro (`_cosection_entrypoint_1`).
#[doc(alias = "_cosection_entrypoint_1")]
#[doc(alias = "cosection_entrypoint_1")]
pub const fn intro_map() -> MapId {
    INTRO_MAP
}
