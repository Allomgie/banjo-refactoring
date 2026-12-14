//! `world::manager::level` (TU `overlays/gc/level.c`, overlay `gclevel`): the level of the current
//! map. Setting it from the map table when a map is entered, the work of entering a level (the
//! per-map store cleared, the health display, the timers, the air, a progress block, the player's
//! handover, the return point, the zone music) and of leaving one, the rule table that sets a
//! level's "entered" flag (for some levels only when it is entered from a given map and exit) and
//! answers whether a level is open, and the table of feature bits per level.
//!
//! | Original | Rust |
//! |---|---|
//! | `gclevel_entrypoint_0` | [`enter_level`] |
//! | `gclevel_entrypoint_1` | [`leave_level`] |
//! | `gclevel_entrypoint_2` | [`set_level_from_map`] |
//! | `gclevel_entrypoint_3` | [`level_is_open`] |
//! | `gclevel_entrypoint_4` | [`level_feature`] |
//! | `func_8080016C_gclevel` | [`update_return_point`] |
//! | `func_80800270_gclevel` | [`note_level_entry`] |
//! | `func_80800314_gclevel` | [`Levels::rule`] |
//!
//! State: [`Levels`] is a field of [`WorldManager`](super::WorldManager) (`D_8012762D` is
//! [`Levels::last_entered`]); the current level (`D_8012762C`) is the root's
//! [`WorldManager::level`](super::WorldManager::level), which [`set_level_from_map`] writes. The
//! two tables of the overlay are ROM content: the world builds [`Levels`] from the overlay's
//! bytes with [`Levels::from_tables`] and this file holds none of their values.
//!
//! Equivalence decisions:
//!
//! * The functions take the world through one narrow trait, [`LevelServices`], which names every
//!   call of the leaf to another module (the plan's bound alias of eleven wide traits would make
//!   every implementor carry hundreds of methods). The concrete world forwards each method to the
//!   module that owns the callee and binds the [`ManagerWorld`](super::ManagerWorld) methods
//!   `enter_level`, `leave_level`, `level_is_open`, `level_feature` and `set_level_from_map` to
//!   the free functions of this file.
//! * `func_8009EB8C` is [`Transit::reset_to_return_point`](crate::world::transit::Transit): it
//!   forgets every return point and holds the one it is given (the plan calls it a push).
//! * The original passes the map and the exit of a return point as halfwords: the exit is cut to
//!   16 bits, the map is the halfword it already is.
//! * `D_8012762D` is a signed byte: [`enter_level`] keeps the low byte of the level.
//! * A rule without a map (`-1` in the table) is [`LevelRule::from_map`] `None`; every other
//!   value is a map, compared with the entered map as the halfword the table holds.

use super::{LevelId, ManagerState, MapId};
use crate::actors::player::TransformationId;
use crate::subsystems::progress::GameFlag;
use crate::world::transit::ReturnPoint;
use crate::world::transit::map_exits::{CK_CAULDRON_KEEP, JV_JINJO_VILLAGE};

/// The number of rows of the rule table (`D_808003D0_gclevel`).
pub const RULE_COUNT: usize = 10;
/// The bytes of a rule row.
pub const RULE_SIZE: usize = 8;
/// The hub level (named by behaviour: its return point is never pushed).
pub const HUB: LevelId = LevelId(0xD);
/// The level whose return point is pushed only when it is not entered from the hub (named by behaviour).
pub const RETURNS_ONLY_FROM_AWAY: LevelId = LevelId(0x19);
/// The level whose return point is Jinjo Village (named by behaviour).
pub const RETURNS_TO_JINJO_VILLAGE: LevelId = LevelId(0x1A);
/// The last level with a feature byte; the first is [`HUB`].
pub const LAST_FEATURE_LEVEL: LevelId = LevelId(0x1B);
/// `MAP_194_CS_ABOUT_TO_BOB`: a map that is never a return point.
const CS_ABOUT_TO_BOB: MapId = MapId(0x194);
/// The exit of Jinjo Village a level 0x1A returns to.
const JINJO_VILLAGE_EXIT: i32 = 3;
/// The exit of Cauldron Keep that stands in for [`CS_ABOUT_TO_BOB`].
const CAULDRON_KEEP_EXIT: i32 = 1;

/// T8 \[fixed\]. A rule of `D_808003D0_gclevel` (8 bytes), `LevelRule1322` of the C file.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[doc(alias = "LevelRule1322")]
pub struct LevelRule {
    /// +0: the level the rule belongs to.
    pub level: i16,
    /// +2: the game flag that marks the level as entered (and tells whether it is open).
    pub flag: GameFlag,
    /// +4: the map the entry must come from; `None` (`-1`) for any.
    pub from_map: Option<MapId>,
    /// +6, +7: the two exits of that map that count.
    pub exits: [i8; 2],
}

/// T7 \[fixed\]. The leaf's state.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Levels {
    /// `D_8012762D` \[O4: an `s8` that the pause menu reads as a byte\]: the level last entered
    /// (its low byte).
    pub last_entered: i8,
    /// `D_808003D0_gclevel`: the rules, in the table's order.
    pub rules: Vec<LevelRule>,
    /// `D_808003C0_gclevel`: the feature bits of the levels [`HUB`] to [`LAST_FEATURE_LEVEL`].
    pub features: Vec<u8>,
}

impl Levels {
    /// The state of a world from the bytes of the overlay's two tables (big endian rows of
    /// [`RULE_SIZE`] bytes; at most [`RULE_COUNT`] rows are read).
    pub fn from_tables(rules: &[u8], features: &[u8]) -> Levels {
        let half = |row: &[u8], at: usize| i16::from_be_bytes([row[at], row[at + 1]]);
        let rules = rules
            .chunks_exact(RULE_SIZE)
            .take(RULE_COUNT)
            .map(|row| LevelRule {
                level: half(row, 0),
                flag: GameFlag(half(row, 2) as u16),
                from_map: match half(row, 4) {
                    -1 => None,
                    map => Some(MapId(map as u16)),
                },
                exits: [row[6] as i8, row[7] as i8],
            })
            .collect();
        Levels {
            last_entered: 0,
            rules,
            features: features.to_vec(),
        }
    }

    /// F3 \[fixed\]. The first rule of a level.
    #[doc(alias = "func_80800314_gclevel")]
    pub fn rule(&self, level: LevelId) -> Option<&LevelRule> {
        self.rules
            .iter()
            .find(|rule| rule.level == i16::from(level.0))
    }
}

/// Every call of the leaf to another module, one method per original callee. State, not a call:
/// the rules and the features ([`Levels`]) and the current level (the root's).
pub trait LevelServices {
    /// `func_800A824C`: the halfword as it is (the next change of map neither leaves nor enters a level).
    fn keep_level(&mut self) -> i16;
    /// `func_800A8240`.
    fn clear_keep_level(&mut self);
    /// `_gcsectionDll_entrypoint_4`: the level of a map.
    fn level_of_map(&mut self, map: MapId) -> LevelId;
    /// `_cosectionstor_entrypoint_0`: forgets what the maps kept.
    fn clear_map_states(&mut self);
    /// `func_800A13A0`: the health display is told that a level was entered.
    fn note_level_entered(&mut self);
    /// `func_800CE524`: every timer cleared.
    fn clear_timers(&mut self);
    /// `func_800CEF7C`: the air set up for the map.
    fn init_air(&mut self);
    /// `func_800DA104`: the third block of the progress flags reset.
    fn reset_third_block(&mut self);
    /// `func_8009E9A8`: the time left on the boots and the trainers ended.
    fn clear_shoe_times(&mut self);
    /// `func_800C75E8`: the zone music reset.
    fn reset_zone_music(&mut self);
    /// `func_8009E9A0`: the player's entry of a level (empty).
    fn player_level_entered(&mut self);
    /// `func_800CF2B0`: the air kept over the change.
    fn save_air(&mut self);
    /// `func_800CE7DC`: the alarm and the tick stopped.
    fn stop_timer_sounds(&mut self);
    /// `_cosectionstor_entrypoint_1`: what the maps kept freed.
    fn free_map_states(&mut self);
    /// `func_800C75C0`: the zone music ended.
    fn end_zone_music(&mut self);
    /// `func_8009E958`: the transformation the next player starts as.
    fn starting_transformation(&mut self) -> TransformationId;
    /// `func_800D395C`: whether the game runs a replay.
    fn in_replay_mode(&mut self) -> bool;
    /// `func_8009EB8C`: forgets every return point and holds this one.
    fn reset_to_return_point(&mut self, point: ReturnPoint);
    /// `func_8009EC7C`: the number of return points.
    fn return_point_count(&mut self) -> i32;
    /// `func_800DA298`: whether a game flag is set.
    fn level_flag(&mut self, flag: GameFlag) -> bool;
    /// `func_800DA544`: sets a game flag.
    fn set_level_flag(&mut self, flag: GameFlag);
}

/// The world of the leaf's functions.
pub trait LevelWorld: ManagerState + LevelServices {}
impl<W: ManagerState + LevelServices> LevelWorld for W {}

/// Forgets the return points and holds the map and the exit, both as halfwords.
fn reset_to(world: &mut impl LevelServices, map: MapId, exit: i32) {
    world.reset_to_return_point(ReturnPoint {
        map,
        entrance: exit as i16,
    });
}

/// F1 \[fixed\]. Pushes or updates the return point after a level change.
#[doc(alias = "func_8080016C_gclevel")]
pub fn update_return_point<W: LevelServices>(
    world: &mut W,
    old: LevelId,
    new: LevelId,
    map: MapId,
    exit: i32,
) {
    let (mut map, mut exit) = (map, exit);
    let changed = old != new
        && (world.starting_transformation() == TransformationId(1) || world.in_replay_mode());
    if changed {
        match new {
            HUB => return,
            RETURNS_ONLY_FROM_AWAY if old == HUB => return,
            RETURNS_TO_JINJO_VILLAGE => (map, exit) = (JV_JINJO_VILLAGE, JINJO_VILLAGE_EXIT),
            _ => {}
        }
        reset_to(world, map, exit);
    }
    if world.return_point_count() == 0 {
        if map == CS_ABOUT_TO_BOB {
            (map, exit) = (CK_CAULDRON_KEEP, CAULDRON_KEEP_EXIT);
        }
        reset_to(world, map, exit);
    }
}

/// F2 \[fixed\]. Sets the level's "entered" flag if its rule applies; whether the level counts as
/// entered (a rule that does not apply answers with the flag it would have set).
#[doc(alias = "func_80800270_gclevel")]
pub fn note_level_entry<W: LevelWorld>(
    world: &mut W,
    map: MapId,
    exit: i32,
    level: LevelId,
) -> bool {
    let Some(rule) = world.manager().levels.rule(level).copied() else {
        return true;
    };
    let applies = match rule.from_map {
        None => true,
        Some(from) => map == from && rule.exits.iter().any(|&e| exit == i32::from(e)),
    };
    if !applies {
        return world.level_flag(rule.flag);
    }
    world.set_level_flag(rule.flag);
    true
}

/// F4 \[fixed\]. Stores the level of a map as the current level and returns it. The original's
/// caller in the map table passes the map in a register without naming it (a decomp form).
#[doc(alias = "gclevel_entrypoint_2")]
#[doc(alias = "_gclevel_entrypoint_2")]
pub fn set_level_from_map<W: LevelWorld>(world: &mut W, map: MapId) -> LevelId {
    let level = world.level_of_map(map);
    world.manager_mut().level = level;
    level
}

/// F5 \[fixed\]. A map is entered: unless the change keeps the level, the level's flag, the
/// per-map store, the health display, the timers, the air, the progress block, the handover, the
/// return point and the zone music.
#[doc(alias = "gclevel_entrypoint_0")]
#[doc(alias = "_gclevel_entrypoint_0")]
pub fn enter_level<W: LevelWorld>(world: &mut W, map: MapId, exit: i32) {
    let old = world.manager().level;
    let new = set_level_from_map(world, map);
    if world.keep_level() != 0 {
        world.clear_keep_level();
        return;
    }
    if note_level_entry(world, map, exit, new) {
        world.manager_mut().levels.last_entered = new.0 as i8;
    }
    world.clear_map_states();
    world.note_level_entered();
    world.clear_timers();
    world.init_air();
    world.reset_third_block();
    world.clear_shoe_times();
    update_return_point(world, old, new, map, exit);
    world.reset_zone_music();
}

/// F6 \[fixed\]. A map is left: unless the change keeps the level, the player, the air, the timers,
/// the per-map store and the zone music.
#[doc(alias = "gclevel_entrypoint_1")]
#[doc(alias = "_gclevel_entrypoint_1")]
pub fn leave_level<W: LevelWorld>(world: &mut W) {
    if world.keep_level() != 0 {
        return;
    }
    world.player_level_entered();
    world.save_air();
    world.stop_timer_sounds();
    world.free_map_states();
    world.end_zone_music();
}

/// F7 \[fixed\]. Whether a level is open: the flag of its rule, or `true` without a rule.
#[doc(alias = "gclevel_entrypoint_3")]
#[doc(alias = "_gclevel_entrypoint_3")]
pub fn level_is_open<W: LevelWorld>(world: &mut W, level: LevelId) -> bool {
    match world.manager().levels.rule(level).copied() {
        None => true,
        Some(rule) => world.level_flag(rule.flag),
    }
}

/// F8 \[fixed\]. The feature bits of the current level that are in the mask; 0 outside the levels
/// [`HUB`] to [`LAST_FEATURE_LEVEL`].
#[doc(alias = "gclevel_entrypoint_4")]
#[doc(alias = "_gclevel_entrypoint_4")]
pub fn level_feature(levels: &Levels, level: LevelId, mask: i32) -> i32 {
    if !(HUB..=LAST_FEATURE_LEVEL).contains(&level) {
        return 0;
    }
    i32::from(levels.features[usize::from(level.0 - HUB.0)]) & mask
}

#[cfg(test)]
mod tests;
