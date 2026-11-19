//! Loading and switching maps.
//!
//! Nothing is ported here yet. The TUs this module receives are listed under
//! `bt_game::world::manager` in `docs/TU_MAP.md` and `docs/TU_MAP_OVERLAYS.md`.

/// A map: the original's `map_e` (`include/maps.h`).
///
/// **Provisional declaration of wave 4a's step K0-D.** The owner is 4b's
/// group 1 (`world::manager`, T1, which names the constants); 4a's
/// `ManagerWorld` up-calls take and return it. 4b completes it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct MapId(pub u16);

/// A level of the game (the original's `D_8012762C`): T2 of the 4b interface
/// plan. **Provisional declaration of wave 4a's step K0-D** (owner: 4b's
/// group 1).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct LevelId(pub u8);

/// The state of the world (the first halfword of its block): 1 holds the
/// actors, 2 plays. T3 of the 4b interface plan. **Provisional declaration
/// of wave 4a's step K0-D** (owner: 4b's group 1).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct WorldState(pub i16);

/// A mask of the options a map's record has (the test of
/// `_gcsectionDll_entrypoint_3`). T4 of the 4b interface plan.
/// **Provisional declaration of wave 4a's step K0-D** (owner: 4b's group 1,
/// which names the bits).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct MapOptions(pub u32);

/// A map's record in the map table (O14: the table and an index). T6 of the
/// 4b interface plan. **Provisional declaration of wave 4a's step K0-D**
/// (owner: 4b's group 1).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct MapRecordRef(pub u16);
