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
use bt_core::math::float::truncate_to_i32;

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

/// What the egg selection asks of other subsystems and no narrower trait carries: one call of
/// the original each (the original's callee in the method's doc).
pub trait EggCycleWorld {
    /// `func_800F6774`. Whether nothing keeps the player from interacting.
    fn interaction_allowed(&mut self, player: PlayerSlot) -> bool;
    /// `func_800C954C`. Whether the main screen transition is on.
    fn screen_transition_on(&mut self) -> bool;
    /// `func_800C0638`. Whether a dialog runs.
    fn dialog_running(&mut self) -> bool;
    /// `func_8009E674(player, 0x80000)`. Whether the player's current state has the trait that
    /// keeps the egg from being cycled.
    fn state_blocks_cycling(&mut self, player: PlayerSlot) -> bool;
    /// `bainput_func_80097C7C`. The R button tapped (`PlayerInputWorld::tapped_r` with 9 frames).
    fn r_tapped(&mut self, player: PlayerSlot) -> bool;
    /// `_batimer_decrement(player, 0xD)`. Counts the unlimited eggs' timer down; whether it ran
    /// out.
    fn unlimited_timer_ran_out(&mut self, player: PlayerSlot) -> bool;
    /// `_batimer_get(player, 0xD)`. The unlimited eggs' timer.
    fn unlimited_timer(&mut self, player: PlayerSlot) -> f32;
    /// `_batimer_set(player, 0xD, time)`. Sets it.
    fn set_unlimited_timer(&mut self, player: PlayerSlot, time: f32);
    /// `func_8009E964`. The egg kind the hand-over keeps.
    fn handover_egg(&mut self) -> u8;
    /// `func_8009E9E4`. Stores the egg kind.
    fn set_handover_egg(&mut self, egg: EggKind);
    /// `func_8009E970`. The time of the unlimited eggs the hand-over keeps.
    fn handover_egg_time(&mut self) -> f32;
    /// `func_8009E9F0`. Stores the time.
    fn set_handover_egg_time(&mut self, time: f32);
    /// `func_800D2498(0x105, seconds, 0)`. Shows the seconds of the unlimited eggs.
    fn show_unlimited_seconds(&mut self, seconds: i32);
    /// `func_80101180(0x1CD, 0x76, 0)`. Sends the end of the unlimited eggs to the actors.
    fn announce_unlimited_end(&mut self);
    /// `func_800D1A04`. How many of an item the player has.
    fn item_count(&mut self, item: i32) -> i32;
    /// `func_800D1C5C`. The counter an item is shown in.
    fn item_counter(&mut self, item: i32) -> i32;
    /// `func_800D27C8`. The slot a counter is shown in; negative when it has none.
    fn counter_slot(&mut self, counter: i32) -> i32;
    /// `func_800D27F4`. Whether a counter has come to rest.
    fn counter_settled(&mut self, counter: i32) -> bool;
    /// `func_800FAA34`. Highlights a counter slot.
    fn highlight_slot(&mut self, slot: i32);
}

/// The bounds of the egg selection's functions.
pub trait EggCycleBounds: PlayersState + ProgressWorld + EggItemsWorld + EggCycleWorld {}
impl<W: PlayersState + ProgressWorld + EggItemsWorld + EggCycleWorld> EggCycleBounds for W {}

/// The mode of the unlimited eggs (`func_80094430`).
const UNLIMITED_MODE: EggMode = EggMode(2);

impl EggSelection {
    /// Sets the mode and, for the modes 0, 1 and 2, the options it goes with: no option for the
    /// mode 0; the cycling lock, the pop-up lock and the free eggs, but no count, for the modes 1
    /// and 2. Starts the list at its first kind (`func_800946C4`).
    #[doc(alias = "func_800946C4")]
    pub fn set_mode(&mut self, mode: EggMode) {
        match mode.0 {
            0 => {
                for option in [
                    EggOptions::NO_CYCLE,
                    EggOptions::NO_COUNT_POPUP,
                    EggOptions::FREE,
                    EggOptions::SHOW_COUNT,
                ] {
                    self.set_option(option, false);
                }
            }
            1 | 2 => {
                for option in [
                    EggOptions::NO_CYCLE,
                    EggOptions::NO_COUNT_POPUP,
                    EggOptions::FREE,
                ] {
                    self.set_option(option, true);
                }
                self.set_option(EggOptions::SHOW_COUNT, false);
            }
            _ => {}
        }
        self.mode = mode;
        self.index = 0;
    }

    /// Sets the mode 0 (`func_80094370`).
    #[doc(alias = "func_80094370")]
    pub fn reset_mode(&mut self) {
        self.set_mode(EggMode(0));
    }
}

/// Starts (`time` above zero) or ends (zero or below) the unlimited eggs: the mode 2 and the
/// timer for a time, the mode 0 and no timer otherwise. A time below zero sets the mode 2 too, as
/// the original (`func_80094430`).
#[doc(alias = "func_80094430")]
pub fn set_unlimited_eggs<W: EggCycleBounds>(world: &mut W, player: PlayerSlot, time: f32) {
    let selection = &mut world.player_mut(player).egg_selection;
    if time != 0.0 {
        selection.set_mode(UNLIMITED_MODE);
    } else {
        selection.reset_mode();
    }
    if time > 0.0 {
        selection.set_option(EggOptions::TIMED, true);
        world.set_unlimited_timer(player, time);
    } else {
        selection.set_option(EggOptions::TIMED, false);
        world.set_unlimited_timer(player, 0.0);
    }
}

/// Counts the unlimited eggs' timer down while the player can act and no screen transition runs;
/// when it ran out, ends the eggs and tells the actors. Shows the seconds left unless a dialog
/// runs (`func_80094390`).
///
/// # Panics
///
/// As [`truncate_to_i32`] for a timer of 2^31 or more (the console stops at the conversion).
#[doc(alias = "func_80094390")]
pub fn update_unlimited_timer<W: EggCycleBounds>(world: &mut W, player: PlayerSlot) {
    if !world.screen_transition_on()
        && world.interaction_allowed(player)
        && world.unlimited_timer_ran_out(player)
    {
        world.set_handover_egg_time(0.0);
        set_unlimited_eggs(world, player, 0.0);
        world.announce_unlimited_end();
    }
    if !world.dialog_running() {
        let seconds = world.unlimited_timer(player);
        world.show_unlimited_seconds(truncate_to_i32(seconds));
    }
}

/// Keeps the selected egg kind and the time of the unlimited eggs in the hand-over
/// (`func_80094538`).
#[doc(alias = "func_80094538")]
pub fn save_egg_selection<W: EggCycleBounds>(world: &mut W, player: PlayerSlot) {
    let selected = world
        .player(player)
        .egg_selection
        .selected(&world.players().egg_lists);
    world.set_handover_egg(selected);
    let time = world.unlimited_timer(player);
    world.set_handover_egg_time(time);
}

/// Points the selection at the egg kind `wanted` when the player has it, else at the first kind
/// the player has, else at the first entry (`func_80094574`).
///
/// # Panics
///
/// As [`EggSelection::kind_at`], for a list with no end (the original reads beside the list).
#[doc(alias = "func_80094574")]
pub fn select_egg<W: EggCycleBounds>(world: &mut W, player: PlayerSlot, wanted: EggKind) {
    for anything in [false, true] {
        world.player_mut(player).egg_selection.index = 0;
        loop {
            let egg = world
                .player(player)
                .egg_selection
                .selected(&world.players().egg_lists);
            if egg == EggKind::NONE {
                break;
            }
            if egg_available(world, egg) && (anything || egg == wanted) {
                return;
            }
            world.player_mut(player).egg_selection.index += 1;
        }
    }
    world.player_mut(player).egg_selection.index = 0;
}

/// Starts a player's egg selection: no options, the mode 0, the egg kind and the unlimited time
/// the hand-over kept, a closed HUD (`func_80094644`).
///
/// # Panics
///
/// As [`select_egg`], and as [`truncate_to_i32`] for a handed-over time of 2^31 or more.
#[doc(alias = "func_80094644")]
pub fn init_egg_selection<W: EggCycleBounds>(world: &mut W, player: PlayerSlot) {
    let selection = &mut world.player_mut(player).egg_selection;
    selection.options = EggOptions(0);
    selection.reset_mode();
    let wanted = EggKind(world.handover_egg());
    select_egg(world, player, wanted);
    // The original truncates the time to whole seconds.
    let seconds = truncate_to_i32(world.handover_egg_time());
    if seconds != 0 {
        set_unlimited_eggs(world, player, seconds as f32);
    }
    world.player_mut(player).egg_selection.hud_phase = EggHudPhase::Closed;
}

/// Whether the egg may not be cycled now: the state has the trait, or the first person aims eggs
/// with a shot under way (`func_800949BC`).
#[doc(alias = "func_800949BC")]
pub fn cycling_blocked<W: EggCycleBounds>(world: &mut W, player: PlayerSlot) -> bool {
    world.state_blocks_cycling(player) || {
        let block = world.player(player);
        block.first_person.is_aiming_eggs() && block.egg_fire.shot_pending()
    }
}

/// Plays the sound of an egg kind's selection (`func_80094E40`; the original takes the kind in
/// the register its caller left, as it declares no parameter).
#[doc(alias = "func_80094E40")]
pub fn play_selection_sound<W: EggCycleBounds>(world: &mut W, egg: EggKind) {
    let sound = world.players().egg_types.selection_sound(egg);
    world.play_interface_sound(i32::from(sound));
}

/// Steps the selection to the next egg kind the player has (the list wraps at its end) and
/// plays its sound when the kind changed; nothing while the cycling is blocked. Gives the
/// selected kind (`func_80094A10`). Does not return when the player has no egg kind of the list,
/// as the original (the callers keep the first entry available).
///
/// # Panics
///
/// As [`select_egg`].
#[doc(alias = "func_80094A10")]
pub fn cycle_egg<W: EggCycleBounds>(world: &mut W, player: PlayerSlot) -> EggKind {
    let before = world
        .player(player)
        .egg_selection
        .selected(&world.players().egg_lists);
    if cycling_blocked(world, player) {
        return before;
    }
    let egg = loop {
        world.player_mut(player).egg_selection.index += 1;
        let mut egg = world
            .player(player)
            .egg_selection
            .selected(&world.players().egg_lists);
        if egg == EggKind::NONE {
            world.player_mut(player).egg_selection.index = 0;
            egg = world
                .player(player)
                .egg_selection
                .selected(&world.players().egg_lists);
        }
        if egg_available(world, egg) {
            break egg;
        }
    };
    if egg != before {
        play_selection_sound(world, egg);
    }
    egg
}

/// The egg kinds of the selection's list, up to its end (the kind none).
///
/// # Panics
///
/// As [`EggSelection::kind_at`].
fn list_kinds<W: EggCycleBounds>(world: &W, player: PlayerSlot) -> Vec<EggKind> {
    let selection = &world.player(player).egg_selection;
    let lists = &world.players().egg_lists;
    (0..=u8::MAX)
        .map(|index| selection.kind_at(lists, index))
        .take_while(|&egg| egg != EggKind::NONE)
        .collect()
}

/// Shows the counter of every egg kind of the list the player has (`func_80094C88`).
///
/// # Panics
///
/// As [`EggSelection::kind_at`].
#[doc(alias = "func_80094C88")]
pub fn show_egg_counts<W: EggCycleBounds>(world: &mut W, player: PlayerSlot) {
    for egg in list_kinds(world, player) {
        if egg_available(world, egg) {
            let item = world.players().egg_types.item(egg);
            world.show_item(i32::from(item));
        }
    }
}

/// Hides the counters of the egg kinds the player has, except the selected entry's
/// (`func_80094D04`).
///
/// # Panics
///
/// As [`EggSelection::kind_at`].
#[doc(alias = "func_80094D04")]
pub fn hide_other_egg_counts<W: EggCycleBounds>(world: &mut W, player: PlayerSlot) {
    let selected = usize::from(world.player(player).egg_selection.index);
    for (at, egg) in list_kinds(world, player).into_iter().enumerate() {
        if at != selected && egg_available(world, egg) {
            let item = world.players().egg_types.item(egg);
            let counter = world.item_counter(i32::from(item));
            let slot = world.counter_slot(counter);
            if slot >= 0 {
                world.highlight_slot(slot);
            }
        }
    }
}

/// Whether the counters of the egg kinds the player has are at rest (`func_80094DA8`).
///
/// # Panics
///
/// As [`EggSelection::kind_at`].
#[doc(alias = "func_80094DA8")]
pub fn egg_counters_settled<W: EggCycleBounds>(world: &mut W, player: PlayerSlot) -> bool {
    for egg in list_kinds(world, player) {
        if egg_available(world, egg) {
            let item = world.players().egg_types.item(egg);
            let counter = world.item_counter(i32::from(item));
            if !world.counter_settled(counter) {
                return false;
            }
        }
    }
    true
}

/// The cycling a tap of R asks for: the next egg, its counters shown; the other counters
/// highlighted either way (`func_80094824`).
///
/// # Panics
///
/// As [`cycle_egg`].
#[doc(alias = "func_80094824")]
pub fn update_egg_hud<W: EggCycleBounds>(world: &mut W, player: PlayerSlot) {
    if world.r_tapped(player) {
        cycle_egg(world, player);
        show_egg_counts(world, player);
    }
    hide_other_egg_counts(world, player);
}

/// The player's egg selection of a frame (`func_80094864`): the unlimited eggs' timer, the
/// selected egg's counter, and the cycling of the egg HUD (opened by a tap of R, shown while the
/// counters move, closed when they are at rest).
///
/// # Panics
///
/// As [`cycle_egg`].
#[doc(alias = "func_80094864")]
pub fn update_egg_selection<W: EggCycleBounds>(world: &mut W, player: PlayerSlot) {
    if !world.interaction_allowed(player) {
        return;
    }
    let has = |world: &W, option| world.player(player).egg_selection.has(option);
    if has(world, EggOptions::TIMED) {
        update_unlimited_timer(world, player);
    }
    if has(world, EggOptions::SHOW_COUNT) {
        let selected = world
            .player(player)
            .egg_selection
            .selected(&world.players().egg_lists);
        let item = i32::from(world.players().egg_types.item(selected));
        if !has(world, EggOptions::FREE) {
            world.show_item(item);
        }
    }
    if has(world, EggOptions::NO_CYCLE) {
        return;
    }
    match world.player(player).egg_selection.hud_phase {
        EggHudPhase::Closed => {
            if world.r_tapped(player) {
                world.player_mut(player).egg_selection.hud_phase = EggHudPhase::Opening;
                let selected = world
                    .player(player)
                    .egg_selection
                    .selected(&world.players().egg_lists);
                play_selection_sound(world, selected);
                show_egg_counts(world, player);
            }
        }
        EggHudPhase::Opening => {
            update_egg_hud(world, player);
            if egg_counters_settled(world, player) {
                world.player_mut(player).egg_selection.hud_phase = EggHudPhase::Open;
                show_egg_counts(world, player);
            }
        }
        EggHudPhase::Open => {
            update_egg_hud(world, player);
            if !egg_counters_settled(world, player) {
                world.player_mut(player).egg_selection.hud_phase = EggHudPhase::Closed;
            }
        }
    }
}

/// How many of the selected egg kind's item the player has: one while the eggs are free
/// (`func_80094BC0`).
///
/// # Panics
///
/// As [`EggSelection::selected`].
#[doc(alias = "func_80094BC0")]
pub fn egg_supply<W: EggCycleBounds>(world: &mut W, player: PlayerSlot) -> i32 {
    if world.player(player).egg_selection.has(EggOptions::FREE) {
        return 1;
    }
    let selected = world
        .player(player)
        .egg_selection
        .selected(&world.players().egg_lists);
    let item = world.players().egg_types.item(selected);
    world.item_count(i32::from(item))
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

    #[test]
    fn the_modes_set_their_options_and_start_the_list() {
        for (mode, options) in [(0, 0x00), (1, 0x07), (2, 0x07)] {
            let mut block = selection(5, 3, 0xFF);
            block.set_mode(EggMode(mode));
            assert_eq!(block.options, EggOptions(0xF0 | options), "mode {mode}");
            assert_eq!((block.mode, block.index), (EggMode(mode), 0));
        }
    }

    #[test]
    fn another_mode_only_stores_the_mode() {
        let mut block = selection(1, 3, 0x1F);
        block.set_mode(EggMode(3));
        assert_eq!(block.options, EggOptions(0x1F));
        assert_eq!((block.mode, block.index), (EggMode(3), 0));
        block.reset_mode();
        assert_eq!(block.options, EggOptions(0x10));
        assert_eq!(block.mode, EggMode(0));
    }
}
