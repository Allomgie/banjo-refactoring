//! `subsystems::progress::fixups` (TU `gc/gamefix.c`, overlay `gcgamefix`): the save fix-ups. When a game starts the three
//! checks below set the follow-up flags an older save may lack and award the jiggies it missed, and two inventory items
//! are zeroed; when a map starts the nine Jinjo families' jiggies are awarded for every colour whose Jinjos are all found.
//!
//! # What is ported
//!
//! All five functions of the TU (`l4/world_unlocks.md` C1, C2): [`on_game_start`] and its three steps
//! (`canary_mary_flags`, `follow_up_flags`, `dippy_jiggy`) and [`award_jinjo_family_jiggies`]. The overlay's eight-byte
//! jump stubs are not functions of the port.
//!
//! # Equivalence decisions
//!
//! - **The services** are one narrow trait, [`FixupServices`], with one method per callee of the original; the concrete world
//!   forwards each to the owner of the callee. The literals the original passes along (the second word of the jiggy calls)
//!   are the owner's: the port does not carry them.
//! - **`gcgamefix_entrypoint_1` takes an unused argument** (its callers pass one): the port drops it.
//! - **The flags 0x4FC to 0x500** have no known meaning; they are named by number.

use crate::subsystems::progress::GameFlag;

/// The flag set when Canary Mary was freed (`FLAG_066`).
const CANARY_MARY_FREED: GameFlag = GameFlag(0x066);
/// The flag that makes Canary Mary ready to race (`FLAG_507`).
const CANARY_MARY_READY: GameFlag = GameFlag(0x507);
/// The flag that puts Canary Mary in Cloud Cuckoo Land (`FLAG_504`).
const CANARY_MARY_IN_CCL: GameFlag = GameFlag(0x504);
/// The level and page of the Cheato page Canary Mary's second race spawns.
const CANARY_MARY_PAGE: (i32, i32) = (4, 4);
/// The flag that is set when Dippy was given water (`FLAG_327`).
const DIPPY_WATERED: GameFlag = GameFlag(0x327);
/// Dippy's jiggy (`TDL_DIPPY`).
const DIPPY_JIGGY: i32 = 0x2A;
/// The first Jinjo family's jiggy (`IoH_JV_JINJO_FAMILY_WHITE`); the nine colours follow it.
const JINJO_FAMILY_FIRST: i32 = 0x51;
/// The number of Jinjo colours.
const JINJO_COLOURS: i32 = 9;
/// The two items that are zeroed when a game starts.
const RESET_ITEMS: [i32; 2] = [0x4B, 0x4C];

/// What the fix-ups need of the world: the progress flags and the collectibles.
pub trait FixupServices {
    /// `func_800DA298`. A progress flag.
    fn progress_flag(&mut self, flag: GameFlag) -> bool;
    /// `func_800DA544`. Sets a progress flag.
    fn set_progress_flag(&mut self, flag: GameFlag);
    /// `func_800D0A9C`. Whether a level's Cheato page was spawned.
    fn cheato_page_spawned(&mut self, level: i32, page: i32) -> bool;
    /// `func_800D0B68`. Whether a jiggy is collected.
    fn jiggy_collected(&mut self, jiggy: i32) -> bool;
    /// `func_800D0C78`. Collects a jiggy.
    fn collect_jiggy(&mut self, jiggy: i32);
    /// `func_800D1338`. The Jinjos of a colour the player has found.
    fn jinjos_found(&mut self, colour: i32) -> i32;
    /// `func_800D129C`. The Jinjos of a colour in all.
    fn jinjos_total(&mut self, colour: i32) -> i32;
    /// `func_800D1864`. Sets an item's count without showing it.
    fn set_item_count(&mut self, item: i32, count: u32, show: bool);
}

/// F1. `gcgamefix_entrypoint_0`: the fix-ups of a starting game, in order: Canary Mary's flags, the follow-up flags, Dippy's
/// jiggy, then the two items zeroed.
#[doc(alias = "gcgamefix_entrypoint_0")]
pub fn on_game_start<W: FixupServices>(world: &mut W) {
    canary_mary_flags(world);
    follow_up_flags(world);
    dippy_jiggy(world);
    for item in RESET_ITEMS {
        world.set_item_count(item, 0, false);
    }
}

/// F2. `func_808000D0_gcgamefix`: Canary Mary freed makes her ready to race; her second race's Cheato page makes her live in Cloud
/// Cuckoo Land.
#[doc(alias = "func_808000D0_gcgamefix")]
fn canary_mary_flags<W: FixupServices>(world: &mut W) {
    if world.progress_flag(CANARY_MARY_FREED) {
        world.set_progress_flag(CANARY_MARY_READY);
    }
    if world.cheato_page_spawned(CANARY_MARY_PAGE.0, CANARY_MARY_PAGE.1) {
        world.set_progress_flag(CANARY_MARY_IN_CCL);
    }
}

/// F2. `func_8080011C_gcgamefix`: flag 0x4FC sets 0x4FD and flag 0x4FF sets 0x500.
#[doc(alias = "func_8080011C_gcgamefix")]
fn follow_up_flags<W: FixupServices>(world: &mut W) {
    if world.progress_flag(GameFlag(0x4FC)) {
        world.set_progress_flag(GameFlag(0x4FD));
    }
    if world.progress_flag(GameFlag(0x4FF)) {
        world.set_progress_flag(GameFlag(0x500));
    }
}

/// F2. `func_80800164_gcgamefix`: Dippy was given water but his jiggy is missing: it is awarded.
#[doc(alias = "func_80800164_gcgamefix")]
fn dippy_jiggy<W: FixupServices>(world: &mut W) {
    if world.progress_flag(DIPPY_WATERED) && !world.jiggy_collected(DIPPY_JIGGY) {
        world.collect_jiggy(DIPPY_JIGGY);
    }
}

/// F3. `gcgamefix_entrypoint_1`: for each of the nine Jinjo colours whose Jinjos are all found, the family's jiggy is awarded if it
/// is missing.
#[doc(alias = "gcgamefix_entrypoint_1")]
pub fn award_jinjo_family_jiggies<W: FixupServices>(world: &mut W) {
    for colour in 0..JINJO_COLOURS {
        if world.jinjos_found(colour) == world.jinjos_total(colour) {
            let jiggy = colour + JINJO_FAMILY_FIRST;
            if !world.jiggy_collected(jiggy) {
                world.collect_jiggy(jiggy);
            }
        }
    }
}

#[cfg(test)]
mod tests;
