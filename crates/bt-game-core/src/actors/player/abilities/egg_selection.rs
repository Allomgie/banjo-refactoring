//! The egg selection and the egg lists (`core2/1E6B900.c`).
//!
//! Declared by wave 4c's step K0-D; the plan `4c/g6/abilities.md` fills it in. Step K0-c ports
//! the six level-0 functions on the selection block and the lists: [`EggSelection::has`]
//! (`func_80094348`), [`EggSelection::set_option`] (`func_800947EC`), [`EggLists::burst`]
//! (`func_800944E0`), [`EggLists::rapid`] (`func_800944F8`), [`EggSelection::selected`]
//! (`func_80094510`) and [`EggSelection::kind_at`] (`func_80094C64`).
//!
//! Equivalence decisions:
//! - The original's option mask is an `int` and the options a byte; the port's mask is the byte
//!   (`EggOptions`): the bits above the low byte do not reach the byte in the original either.
//! - The lists are ROM content the caller owns (`Players::egg_lists`); the original reads them
//!   through pointers and a byte index with no test. A mode beyond the lists, an index beyond a
//!   list and a kind beyond the shot table read beside the table there (glitch candidates; the
//!   callers keep to the tables): the port panics, each with a message of its own.

use crate::actors::player::abilities::eggs::types::egg_available;
use crate::actors::player::lifecycle::LifecycleWorld;
use crate::actors::player::{EggKind, PlayerFlagId, PlayerSlot, PlayersState, TransformationId};
use crate::subsystems::progress::ProgressWorld;

/// U1 T2. +0x64 (4 bytes).
#[derive(Default)]
pub struct EggSelection {
    pub mode: EggMode,
    pub index: u8,
    pub options: EggOptions,
    pub hud_phase: EggHudPhase,
}

/// U1 T4. ROM content (`D_80117E30`, `D_80117E3C`).
#[derive(Default)]
pub struct EggLists {
    pub per_mode: Vec<Vec<EggKind>>,
    pub shots: Vec<EggShotRow>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
#[repr(u8)]
pub enum EggHudPhase {
    #[default]
    Closed = 0,
    Opening = 1,
    Open = 2,
}

/// U1 T3.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct EggMode(pub u8);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct EggOptions(pub u8);
impl EggOptions {
    pub const NO_CYCLE: Self = Self(0x1);
    pub const NO_COUNT_POPUP: Self = Self(0x2);
    pub const FREE: Self = Self(0x4);
    pub const SHOW_COUNT: Self = Self(0x8);
    pub const TIMED: Self = Self(0x10);
}

pub struct EggShotRow {
    pub burst: u8,
    pub rapid: u8,
}

impl EggSelection {
    /// Whether any bit of `option` is set in the options (`func_80094348`).
    #[doc(alias = "func_80094348")]
    pub fn has(&self, option: EggOptions) -> bool {
        self.options.0 & option.0 != 0
    }

    /// Sets or clears the bits of `option` in the options (`func_800947EC`).
    #[doc(alias = "func_800947EC")]
    pub fn set_option(&mut self, option: EggOptions, on: bool) {
        if on {
            self.options.0 |= option.0;
        } else {
            self.options.0 &= !option.0;
        }
    }

    /// The list of the selection's mode.
    ///
    /// # Panics
    ///
    /// For a mode beyond the lists (the original reads a pointer beside the table of lists).
    fn list<'a>(&self, lists: &'a EggLists) -> &'a [EggKind] {
        lists
            .per_mode
            .get(usize::from(self.mode.0))
            .unwrap_or_else(|| panic!("egg list: the mode {} has no list", self.mode.0))
    }

    /// The egg kind the selection points at: the entry of the mode's list at the selection's
    /// index (`func_80094510`).
    ///
    /// # Panics
    ///
    /// For a mode beyond the lists, and for an index beyond the end of the mode's list (the
    /// original reads beside the list; glitch candidate).
    #[doc(alias = "func_80094510")]
    pub fn selected(&self, lists: &EggLists) -> EggKind {
        self.kind_at(lists, self.index)
    }

    /// The egg kind at `index` of the mode's list (`func_80094C64`).
    ///
    /// # Panics
    ///
    /// As [`EggSelection::selected`].
    #[doc(alias = "func_80094C64")]
    pub fn kind_at(&self, lists: &EggLists, index: u8) -> EggKind {
        let list = self.list(lists);
        *list.get(usize::from(index)).unwrap_or_else(|| {
            panic!(
                "egg list: the index {index} lies beyond the list of the mode {}",
                self.mode.0
            )
        })
    }
}

impl EggLists {
    /// The row of the shot table of a kind.
    ///
    /// # Panics
    ///
    /// For a kind beyond the table (the original reads beside it; glitch candidate).
    fn shot_row(&self, kind: EggKind) -> &EggShotRow {
        self.shots
            .get(usize::from(kind.0))
            .unwrap_or_else(|| panic!("egg shot table: kind out of range"))
    }

    /// The first byte of the kind's shot row, the burst (`func_800944E0`).
    ///
    /// # Panics
    ///
    /// For a kind beyond the shot table.
    #[doc(alias = "func_800944E0")]
    pub fn burst(&self, kind: EggKind) -> u8 {
        self.shot_row(kind).burst
    }

    /// The second byte of the kind's shot row, the rapid fire (`func_800944F8`).
    ///
    /// # Panics
    ///
    /// For a kind beyond the shot table.
    #[doc(alias = "func_800944F8")]
    pub fn rapid(&self, kind: EggKind) -> u8 {
        self.shot_row(kind).rapid
    }
}

/// The item counters the egg selection shows and spends (`collectibles`).
pub trait EggItemsWorld {
    /// Shows an item's counter (`func_800D1824`).
    fn show_item(&mut self, item: i32);
    /// Spends one of an item (`func_800D1804`).
    fn use_item(&mut self, item: i32);
    /// Whether the player has none of an item (`func_800D1C38`; step K1b).
    fn item_is_empty(&mut self, item: i32) -> bool;
    /// Plays a sound of the interface (`func_800FC660`; step K1b).
    fn play_interface_sound(&mut self, sound: i32);
}

/// The interface sound of a refused egg.
const REFUSED_SOUND: i32 = 0xF;

/// Shows the counter of the selected egg kind: nothing when the options say no count pop-up, the
/// selected kind is none or the player does not have it (`func_80094AB4`).
///
/// # Panics
///
/// As [`EggSelection::selected`] and [`crate::actors::player::abilities::eggs::types::EggTypes::row`].
#[doc(alias = "func_80094AB4")]
pub fn show_current_egg_count<W: PlayersState + ProgressWorld + EggItemsWorld>(
    world: &mut W,
    player: PlayerSlot,
) {
    let selection = &world.player(player).egg_selection;
    if selection.has(EggOptions::NO_COUNT_POPUP) {
        return;
    }
    let egg = selection.kind_at(&world.players().egg_lists, selection.index);
    if egg == EggKind::NONE || !egg_available(world, egg) {
        return;
    }
    let item = world.players().egg_types.item(egg);
    world.show_item(i32::from(item));
}

/// Spends one of an egg kind's item unless the eggs are free; the fire egg is not spent while
/// Kazooie is a dragon (`func_80094C0C`; the original is declared `int` without a `return`).
///
/// # Panics
///
/// As [`crate::actors::player::abilities::eggs::types::EggTypes::row`].
#[doc(alias = "func_80094C0C")]
pub fn spend_egg<W: PlayersState + LifecycleWorld + EggItemsWorld>(
    world: &mut W,
    player: PlayerSlot,
    egg: EggKind,
) {
    if world.player(player).egg_selection.has(EggOptions::FREE) {
        return;
    }
    if egg != EggKind::FIRE || !world.is_dragon_kazooie() {
        let item = world.players().egg_types.item(egg);
        world.use_item(i32::from(item));
    }
}

/// Whether an egg may be fired: not while the flag 0x34 is set, and (unless the eggs are free)
/// not with none of the selected kind, which shows its counter and sounds the refusal; the
/// clockwork egg only while no clockwork Kazooie is in a slot (`func_80094B14`).
///
/// # Panics
///
/// As [`EggSelection::selected`] and [`crate::actors::player::abilities::eggs::types::EggTypes::row`].
#[doc(alias = "func_80094B14")]
pub fn can_fire_egg<W: PlayersState + EggItemsWorld>(world: &mut W, player: PlayerSlot) -> bool {
    let selected = world
        .player(player)
        .egg_selection
        .selected(&world.players().egg_lists);
    let item = i32::from(world.players().egg_types.item(selected));
    let block = world.player(player);
    let free = block.egg_selection.has(EggOptions::FREE);
    if block.flags.get(PlayerFlagId::CLOCKWORK_LAUNCH) != 0 || (!free && world.item_is_empty(item))
    {
        world.show_item(item);
        world.play_interface_sound(REFUSED_SOUND);
        return false;
    }
    let selected = world
        .player(player)
        .egg_selection
        .selected(&world.players().egg_lists);
    !(selected == EggKind::CLOCKWORK
        && world.players().slot_of(TransformationId::CLOCKWORK_KAZOOIE) != PlayerSlot::NONE)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn selection(mode: u8, index: u8, options: u8) -> EggSelection {
        EggSelection {
            mode: EggMode(mode),
            index,
            options: EggOptions(options),
            hud_phase: EggHudPhase::Closed,
        }
    }

    fn lists() -> EggLists {
        EggLists {
            per_mode: vec![
                vec![
                    EggKind(1),
                    EggKind(2),
                    EggKind(4),
                    EggKind(3),
                    EggKind(5),
                    EggKind(0),
                ],
                vec![EggKind(1), EggKind(0)],
                vec![EggKind(7), EggKind(0)],
            ],
            shots: vec![
                EggShotRow { burst: 0, rapid: 0 },
                EggShotRow { burst: 3, rapid: 1 },
            ],
        }
    }

    #[test]
    fn options_are_tested_and_changed_by_mask() {
        let mut block = selection(0, 0, 0x05);
        assert!(block.has(EggOptions::NO_CYCLE));
        assert!(!block.has(EggOptions::NO_COUNT_POPUP));
        assert!(block.has(EggOptions(0x06)));
        block.set_option(EggOptions::NO_COUNT_POPUP, true);
        assert_eq!(block.options, EggOptions(0x07));
        block.set_option(EggOptions(0x03), false);
        assert_eq!(block.options, EggOptions(0x04));
    }

    #[test]
    fn the_selection_reads_the_list_of_its_mode() {
        let lists = lists();
        assert_eq!(selection(0, 2, 0).selected(&lists), EggKind(4));
        assert_eq!(selection(2, 0, 0).selected(&lists), EggKind(7));
        assert_eq!(selection(0, 0, 0).kind_at(&lists, 4), EggKind(5));
        assert_eq!(selection(1, 0, 0).kind_at(&lists, 1), EggKind(0));
    }

    #[test]
    #[should_panic(expected = "egg list: the mode 3 has no list")]
    fn a_mode_beyond_the_lists_panics() {
        selection(3, 0, 0).selected(&lists());
    }

    #[test]
    #[should_panic(expected = "egg list: the index 2 lies beyond the list of the mode 1")]
    fn an_index_beyond_the_list_panics() {
        selection(1, 0, 0).kind_at(&lists(), 2);
    }

    #[test]
    fn the_shot_table_gives_both_bytes() {
        let lists = lists();
        assert_eq!((lists.burst(EggKind(1)), lists.rapid(EggKind(1))), (3, 1));
    }

    #[test]
    #[should_panic(expected = "egg shot table: kind out of range")]
    fn a_kind_beyond_the_shot_table_panics_in_burst() {
        lists().burst(EggKind(2));
    }

    #[test]
    #[should_panic(expected = "egg shot table: kind out of range")]
    fn a_kind_beyond_the_shot_table_panics_in_rapid() {
        lists().rapid(EggKind(2));
    }
}
