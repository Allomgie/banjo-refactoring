//! The ammunition of a deathmatch (`DeathmatchAmmo`, `overlays/ba/deathmatch.c`).
//!
//! Declared by wave 4c's step K0-D; the plan `4c/g6/abilities.md` fills it in. Step K0-c ports
//! [`DeathmatchAmmo::egg_of_item`] (`badeathmatch_entrypoint_4`, level 0), which needs no block.
//! The rest of the overlay (wave 4c's rest of `g6/abilities`) is ported from the disassembly: the
//! overlay has no C in the decomp.
//!
//! Equivalence decisions:
//! - The block is behind `Option<Box<…>>` (`Player::deathmatch`, the word at +0x158): the init
//!   makes it only in a map with the option 0x40 and the free drops it. Every other function
//!   reads through the word with no test; with no block the port panics (N-5, glitch candidate:
//!   the player states that call them run in other maps).
//! - The cycle table is ROM content (`Players::deathmatch_cycle`). Its entry of the kind 0 lies
//!   in front of the table in the original (N-6); a kind beyond the table or the block's arrays
//!   reads beside them (N-7): the port panics, each with a message of its own.
//! - The original stores the flags as bytes and tests them for non-zero: `bool`.

use crate::actors::player::abilities::egg_selection::EggCycleWorld;
use crate::actors::player::{EggKind, PlayerSlot, PlayerStateId, PlayersState, TransformationId};
use bt_core::math::float::truncate_to_i32;
use bt_core::math::scalar::clamp_i32;

/// U1 T5. +0x158 (0x30 bytes), behind `Option<Box<…>>`.
pub struct DeathmatchAmmo {
    pub max: [i16; 8],
    pub ammo: [i16; 8],
    pub current: EggKind,
    pub unlimited: bool,
    pub timed: bool,
    pub locks: DeathmatchLocks,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DeathmatchLocks(pub u8);

/// U1 T6. ROM content of `ba/deathmatch` (`D_80800550_badeathmatch`, 16 bytes): the kind after a
/// kind, for the kinds 1 and up.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DeathmatchCycle(pub Vec<EggKind>);

impl DeathmatchCycle {
    /// The kind after `kind` in the cycle (`func_80800028_badeathmatch`).
    ///
    /// # Panics
    ///
    /// "deathmatch cycle: kind 0" for the kind 0 (the original reads the byte in front of the
    /// table; N-6, glitch candidate) and "deathmatch cycle: kind N beyond the table" for a kind
    /// the table has no entry for (N-7).
    #[doc(alias = "func_80800028_badeathmatch")]
    pub fn next(&self, kind: EggKind) -> EggKind {
        let at = usize::from(kind.0)
            .checked_sub(1)
            .unwrap_or_else(|| panic!("deathmatch cycle: kind 0"));
        *self
            .0
            .get(at)
            .unwrap_or_else(|| panic!("deathmatch cycle: kind {} beyond the table", kind.0))
    }
}

/// What the deathmatch's ammunition asks of other subsystems and no narrower trait carries: one
/// call of the original each.
pub trait DeathmatchWorld {
    /// `func_800EA068(0x40)`. Whether the map's record has the deathmatch option.
    fn map_is_deathmatch(&mut self) -> bool;
    /// `func_800C968C(func_800A4C68(player), 9)`. Lets go of the player's pane.
    fn release_pane(&mut self, player: PlayerSlot);
    /// `bainput_func_80097D28`. The R button tapped (`PlayerInputWorld::tapped_r` with 7 frames).
    fn r_tapped_quickly(&mut self, player: PlayerSlot) -> bool;
    /// `func_800FC6B0`. Plays the sound of an egg kind's selection.
    fn play_cycle_sound(&mut self, sound: i32);
    /// `func_80101238(0x72, egg * 16 + slot)`. Tells the actors a player got an egg's ammunition.
    fn announce_ammo(&mut self, egg: EggKind, player: PlayerSlot);
}

/// The bounds of the deathmatch's functions.
pub trait DeathmatchBounds: PlayersState + EggCycleWorld + DeathmatchWorld {}
impl<W: PlayersState + EggCycleWorld + DeathmatchWorld> DeathmatchBounds for W {}

/// The kind `shown_egg` gives while the eggs are unlimited.
const UNLIMITED_SHOWN_KIND: EggKind = EggKind(7);
/// The state in which the update does nothing (`bs_getCurrentState` is 0xD7).
const NO_CYCLE_STATE: PlayerStateId = PlayerStateId(0xD7);
/// The transformation for which the update does nothing (the clockwork Kazooie).
const CLOCKWORK_KAZOOIE: TransformationId = TransformationId(0x11);

impl DeathmatchAmmo {
    /// A new block: no ammunition and no maximum, the kind 1 (`func_80800000_badeathmatch`
    /// sets these on a block the init has cleared).
    #[doc(alias = "func_80800000_badeathmatch")]
    pub fn new() -> Self {
        Self {
            max: [0; 8],
            ammo: [0; 8],
            current: EggKind(1),
            unlimited: false,
            timed: false,
            locks: DeathmatchLocks(0),
        }
    }

    /// The index of a kind in the arrays.
    ///
    /// # Panics
    ///
    /// "deathmatch ammo: kind N has no entry" for a kind of 8 and up (the original reads beside
    /// the arrays; N-7).
    fn at(egg: EggKind) -> usize {
        let at = usize::from(egg.0);
        assert!(at < 8, "deathmatch ammo: kind {} has no entry", egg.0);
        at
    }

    /// The egg kind an item gives in a deathmatch (`badeathmatch_entrypoint_4`): the items 0x40
    /// to 0x45 give the kinds 1 to 6, any other item no kind.
    #[doc(alias = "badeathmatch_entrypoint_4")]
    pub fn egg_of_item(item: i32) -> EggKind {
        match item.wrapping_sub(0x40) {
            // The match arm's range keeps the cast to a byte exact.
            offset @ 0..=5 => EggKind(offset as u8 + 1),
            _ => EggKind::NONE,
        }
    }

    /// The kind the HUD shows: the kind 7 while the eggs are unlimited, else the current kind
    /// (`badeathmatch_entrypoint_6`).
    #[doc(alias = "badeathmatch_entrypoint_6")]
    pub fn shown_egg(&self) -> EggKind {
        if self.unlimited {
            UNLIMITED_SHOWN_KIND
        } else {
            self.current
        }
    }

    /// Selects a kind (`badeathmatch_entrypoint_7`).
    #[doc(alias = "badeathmatch_entrypoint_7")]
    pub fn set_current(&mut self, egg: EggKind) {
        self.current = egg;
    }

    /// Sets a kind's ammunition and maximum (`badeathmatch_entrypoint_10`).
    ///
    /// # Panics
    ///
    /// For a kind of 8 and up.
    #[doc(alias = "badeathmatch_entrypoint_10")]
    pub fn set_ammo(&mut self, egg: EggKind, ammo: i16, max: i16) {
        let at = Self::at(egg);
        self.ammo[at] = ammo;
        self.max[at] = max;
    }

    /// Sets or clears the bits of `locks`; any bit stops the cycling (`badeathmatch_entrypoint_11`).
    #[doc(alias = "badeathmatch_entrypoint_11")]
    pub fn set_locks(&mut self, locks: DeathmatchLocks, on: bool) {
        if on {
            self.locks.0 |= locks.0;
        } else {
            self.locks.0 &= !locks.0;
        }
    }

    /// The next kind of the cycle the player has ammunition for, and failing that the next with a
    /// maximum: up to seven steps along the cycle for ammunition, then on for a maximum.
    ///
    /// The second search does not end when no kind has a maximum, as in the original.
    ///
    /// # Panics
    ///
    /// As [`DeathmatchCycle::next`] and for a kind of 8 and up.
    fn next_kind(&self, cycle: &DeathmatchCycle) -> EggKind {
        let mut kind = self.current;
        for _ in 1..8 {
            kind = cycle.next(kind);
            if self.ammo[Self::at(kind)] != 0 {
                break;
            }
        }
        while self.max[Self::at(kind)] == 0 {
            kind = cycle.next(kind);
        }
        kind
    }
}

impl Default for DeathmatchAmmo {
    fn default() -> Self {
        Self::new()
    }
}

/// The player's block.
///
/// # Panics
///
/// "deathmatch ammo: `function` without the block" for a player with none (N-5, glitch candidate).
fn block<'a, W: PlayersState>(
    world: &'a mut W,
    player: PlayerSlot,
    function: &str,
) -> &'a mut DeathmatchAmmo {
    world
        .player_mut(player)
        .deathmatch
        .as_deref_mut()
        .unwrap_or_else(|| panic!("deathmatch ammo: {function} without the block"))
}

/// Makes the player's block in a map with the deathmatch option (`badeathmatch_entrypoint_1`).
#[doc(alias = "badeathmatch_entrypoint_1")]
pub fn init_deathmatch_ammo<W: DeathmatchBounds>(world: &mut W, player: PlayerSlot) {
    if world.map_is_deathmatch() {
        world.player_mut(player).deathmatch = Some(Box::new(DeathmatchAmmo::new()));
    }
}

/// Drops the player's block, if any, and lets go of the player's pane (`badeathmatch_entrypoint_2`).
#[doc(alias = "badeathmatch_entrypoint_2")]
pub fn free_deathmatch_ammo<W: DeathmatchBounds>(world: &mut W, player: PlayerSlot) {
    if world.player_mut(player).deathmatch.take().is_some() {
        world.release_pane(player);
    }
}

/// Steps the current kind along the cycle to the next one with ammunition (else the next with a
/// maximum), sounds its selection and gives it (`badeathmatch_entrypoint_0`). Does not return when
/// no kind has a maximum, as the original.
///
/// # Panics
///
/// As [`DeathmatchCycle::next`], for a kind of 8 and up and "deathmatch ammo: … without the block".
#[doc(alias = "badeathmatch_entrypoint_0")]
pub fn cycle_deathmatch_egg<W: DeathmatchBounds>(world: &mut W, player: PlayerSlot) -> EggKind {
    let kind = world
        .player(player)
        .deathmatch
        .as_deref()
        .unwrap_or_else(|| panic!("deathmatch ammo: badeathmatch_entrypoint_0 without the block"))
        .next_kind(&world.players().deathmatch_cycle);
    block(world, player, "badeathmatch_entrypoint_0").current = kind;
    let sound = world.players().egg_types.selection_sound(kind);
    world.play_cycle_sound(i32::from(sound));
    kind
}

/// The deathmatch's frame (`badeathmatch_entrypoint_3`): nothing for the clockwork Kazooie or in
/// the state 0xD7; with limited eggs and no lock a quick tap of R cycles the kind; with unlimited
/// eggs on a timer the timer counts down and ends them.
///
/// # Panics
///
/// As [`cycle_deathmatch_egg`].
#[doc(alias = "badeathmatch_entrypoint_3")]
pub fn update_deathmatch_ammo<W: DeathmatchBounds>(world: &mut W, player: PlayerSlot) {
    let block_of = world.player(player);
    if block_of.common.transformation() == CLOCKWORK_KAZOOIE
        || block_of.state.current == NO_CYCLE_STATE
    {
        return;
    }
    let state = block(world, player, "badeathmatch_entrypoint_3");
    if !state.unlimited {
        if state.locks.0 == 0 && world.r_tapped_quickly(player) {
            cycle_deathmatch_egg(world, player);
        }
    } else if state.timed && world.unlimited_timer_ran_out(player) {
        set_deathmatch_unlimited(world, player, 0.0);
    }
}

/// Changes a kind's ammunition by `delta`, within 0 and the kind's maximum, and gives the count
/// (`badeathmatch_entrypoint_5`). A kind with a negative maximum has no limit: nothing changes
/// and the count is 1. A gain selects the kind when the current kind has none and tells the
/// actors.
///
/// # Panics
///
/// For a kind of 8 and up, and "deathmatch ammo: … without the block".
#[doc(alias = "badeathmatch_entrypoint_5")]
pub fn change_ammo<W: DeathmatchBounds>(
    world: &mut W,
    player: PlayerSlot,
    egg: EggKind,
    delta: i32,
) -> i16 {
    let state = block(world, player, "badeathmatch_entrypoint_5");
    let at = DeathmatchAmmo::at(egg);
    let max = state.max[at];
    if max < 0 {
        return 1;
    }
    let count = clamp_i32(
        i32::from(state.ammo[at]).wrapping_add(delta),
        0,
        i32::from(max),
    );
    // The original stores the low halfword.
    state.ammo[at] = count as i16;
    if delta > 0 {
        let current = DeathmatchAmmo::at(state.current);
        if state.ammo[current] == 0 {
            state.current = egg;
        }
        world.announce_ammo(egg, player);
    }
    block(world, player, "badeathmatch_entrypoint_5").ammo[at]
}

/// Starts or ends the unlimited eggs: unlimited for a time other than 0, timed for a time above
/// 0; sets the timer and, when no longer unlimited, tells the actors (`badeathmatch_entrypoint_8`).
///
/// # Panics
///
/// "deathmatch ammo: … without the block".
#[doc(alias = "badeathmatch_entrypoint_8")]
pub fn set_deathmatch_unlimited<W: DeathmatchBounds>(world: &mut W, player: PlayerSlot, time: f32) {
    let state = block(world, player, "badeathmatch_entrypoint_8");
    state.unlimited = time != 0.0;
    state.timed = time > 0.0;
    world.set_unlimited_timer(player, time);
    if !block(world, player, "badeathmatch_entrypoint_8").unlimited {
        world.announce_unlimited_end();
    }
}

/// How many eggs the HUD shows of a kind (`badeathmatch_entrypoint_9`): the timer's seconds,
/// rounded, while unlimited; 1 for a kind with no limit; else the kind's ammunition.
///
/// # Panics
///
/// For a kind of 8 and up, "deathmatch ammo: … without the block", and as [`truncate_to_i32`] for
/// a timer of 2^31 or more (the console stops at the conversion).
#[doc(alias = "badeathmatch_entrypoint_9")]
pub fn deathmatch_count<W: DeathmatchBounds>(
    world: &mut W,
    player: PlayerSlot,
    egg: EggKind,
) -> i32 {
    let state = block(world, player, "badeathmatch_entrypoint_9");
    if state.unlimited {
        return truncate_to_i32(world.unlimited_timer(player) + 0.5);
    }
    let at = DeathmatchAmmo::at(egg);
    if state.max[at] >= 0 {
        i32::from(state.ammo[at])
    } else {
        1
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_six_items_give_the_kinds_one_to_six() {
        for (item, kind) in (0x40..=0x45).zip(1..=6) {
            assert_eq!(DeathmatchAmmo::egg_of_item(item), EggKind(kind));
        }
    }

    #[test]
    fn other_items_give_no_kind() {
        for item in [0x3F, 0x46, 0, -1, i32::MAX, i32::MIN] {
            assert_eq!(DeathmatchAmmo::egg_of_item(item), EggKind::NONE);
        }
    }
}

#[cfg(test)]
mod block_tests {
    use super::*;
    use crate::actors::player::{Player, Players};
    use bt_render::animation::{AnimationEvaluator, PoseBuffers, PoseHandle};

    /// A world with one player in slot 0 that logs what the ammunition asks of it.
    #[derive(Default)]
    struct Probe {
        players: Players<Probe>,
        log: Vec<String>,
        timer: f32,
        timer_ran_out: bool,
        tapped: bool,
        deathmatch_map: bool,
    }

    impl PoseBuffers for Probe {
        type Buffer = ();
        fn allocate_pose(&mut self) -> bt_render::animation::PoseHandle {
            unreachable!()
        }
        fn release_pose(&mut self, _: PoseHandle) {
            unreachable!()
        }
        fn pose_buffer(&mut self, _: PoseHandle) -> Self::Buffer {
            unreachable!()
        }
        fn reset_pose_to_identity(&mut self, _: Self::Buffer) {
            unreachable!()
        }
        fn blend_poses(&mut self, _: Self::Buffer, _: Self::Buffer, _: Self::Buffer, _: f32) {
            unreachable!()
        }
    }

    impl AnimationEvaluator for Probe {
        type Asset = ();
        fn animation_asset(&mut self, _: i16) -> Self::Asset {
            unreachable!()
        }
        fn evaluate_animation(&mut self, _: Self::Asset, _: f32, _: bool, _: Self::Buffer) {
            unreachable!()
        }
    }

    impl PlayersState for Probe {
        fn players(&self) -> &Players<Self> {
            &self.players
        }
        fn players_mut(&mut self) -> &mut Players<Self> {
            &mut self.players
        }
    }

    impl EggCycleWorld for Probe {
        fn interaction_allowed(&mut self, _: PlayerSlot) -> bool {
            unreachable!()
        }
        fn screen_transition_on(&mut self) -> bool {
            unreachable!()
        }
        fn dialog_running(&mut self) -> bool {
            unreachable!()
        }
        fn state_blocks_cycling(&mut self, _: PlayerSlot) -> bool {
            unreachable!()
        }
        fn r_tapped(&mut self, _: PlayerSlot) -> bool {
            unreachable!()
        }
        fn unlimited_timer_ran_out(&mut self, _: PlayerSlot) -> bool {
            self.log.push("decrement".into());
            self.timer_ran_out
        }
        fn unlimited_timer(&mut self, _: PlayerSlot) -> f32 {
            self.timer
        }
        fn set_unlimited_timer(&mut self, _: PlayerSlot, time: f32) {
            self.timer = time;
            self.log.push(format!("timer {time}"));
        }
        fn handover_egg(&mut self) -> u8 {
            unreachable!()
        }
        fn set_handover_egg(&mut self, _: EggKind) {
            unreachable!()
        }
        fn handover_egg_time(&mut self) -> f32 {
            unreachable!()
        }
        fn set_handover_egg_time(&mut self, _: f32) {
            unreachable!()
        }
        fn show_unlimited_seconds(&mut self, _: i32) {
            unreachable!()
        }
        fn announce_unlimited_end(&mut self) {
            self.log.push("end".into());
        }
        fn item_count(&mut self, _: i32) -> i32 {
            unreachable!()
        }
        fn item_counter(&mut self, _: i32) -> i32 {
            unreachable!()
        }
        fn counter_slot(&mut self, _: i32) -> i32 {
            unreachable!()
        }
        fn counter_settled(&mut self, _: i32) -> bool {
            unreachable!()
        }
        fn highlight_slot(&mut self, _: i32) {
            unreachable!()
        }
    }

    impl DeathmatchWorld for Probe {
        fn map_is_deathmatch(&mut self) -> bool {
            self.deathmatch_map
        }
        fn release_pane(&mut self, _: PlayerSlot) {
            self.log.push("pane".into());
        }
        fn r_tapped_quickly(&mut self, _: PlayerSlot) -> bool {
            self.tapped
        }
        fn play_cycle_sound(&mut self, sound: i32) {
            self.log.push(format!("sound {sound}"));
        }
        fn announce_ammo(&mut self, egg: EggKind, player: PlayerSlot) {
            self.log.push(format!("ammo {} {}", egg.0, player.0));
        }
    }

    const SLOT: PlayerSlot = PlayerSlot(0);

    fn probe() -> Probe {
        let mut world = Probe::default();
        world.players.slots[0] = Some(Box::new(Player::<Probe>::new(SLOT)));
        world
    }

    fn with_block(world: &mut Probe) -> &mut DeathmatchAmmo {
        world.players.slots[0]
            .as_mut()
            .unwrap()
            .deathmatch
            .insert(Box::new(DeathmatchAmmo::new()))
    }

    /// The cycle 1 -> 2 -> 3 -> 1 and three more entries, as a table of 6.
    fn cycle() -> DeathmatchCycle {
        DeathmatchCycle([2, 3, 1, 5, 6, 4].map(EggKind).to_vec())
    }

    #[test]
    fn a_new_block_has_the_kind_one_and_nothing_else() {
        let block = DeathmatchAmmo::new();
        assert_eq!(block.current, EggKind(1));
        assert!(!block.unlimited && !block.timed);
        assert_eq!(block.locks, DeathmatchLocks(0));
        assert_eq!((block.max, block.ammo), ([0; 8], [0; 8]));
    }

    #[test]
    fn the_cycle_gives_the_kind_after_a_kind() {
        let cycle = cycle();
        assert_eq!(cycle.next(EggKind(1)), EggKind(2));
        assert_eq!(cycle.next(EggKind(6)), EggKind(4));
    }

    #[test]
    #[should_panic(expected = "deathmatch cycle: kind 0")]
    fn the_cycle_has_no_entry_for_the_kind_zero() {
        cycle().next(EggKind(0));
    }

    #[test]
    #[should_panic(expected = "deathmatch cycle: kind 7 beyond the table")]
    fn the_cycle_has_no_entry_beyond_its_end() {
        cycle().next(EggKind(7));
    }

    #[test]
    fn the_shown_egg_is_seven_while_unlimited() {
        let mut block = DeathmatchAmmo::new();
        block.current = EggKind(3);
        assert_eq!(block.shown_egg(), EggKind(3));
        block.unlimited = true;
        assert_eq!(block.shown_egg(), EggKind(7));
    }

    #[test]
    fn locks_are_set_and_cleared_by_mask() {
        let mut block = DeathmatchAmmo::new();
        block.set_locks(DeathmatchLocks(0x5), true);
        block.set_locks(DeathmatchLocks(0x2), true);
        assert_eq!(block.locks, DeathmatchLocks(0x7));
        block.set_locks(DeathmatchLocks(0x3), false);
        assert_eq!(block.locks, DeathmatchLocks(0x4));
    }

    #[test]
    fn set_ammo_stores_the_ammunition_and_the_maximum() {
        let mut block = DeathmatchAmmo::new();
        block.set_ammo(EggKind(7), 4, -1);
        assert_eq!((block.ammo[7], block.max[7]), (4, -1));
    }

    #[test]
    #[should_panic(expected = "deathmatch ammo: kind 8 has no entry")]
    fn a_kind_beyond_the_arrays_panics() {
        DeathmatchAmmo::new().set_ammo(EggKind(8), 0, 0);
    }

    #[test]
    fn the_next_kind_has_ammunition_and_a_maximum() {
        let cycle = cycle();
        let mut block = DeathmatchAmmo::new();
        block.max = [0, 9, 9, 9, 9, 9, 9, 0];
        block.ammo[3] = 1;
        assert_eq!(
            block.next_kind(&cycle),
            EggKind(3),
            "the first with ammunition"
        );
        // No ammunition anywhere: seven steps from 1 (2, 3, 1, 2, 3, 1, 2) end on the kind 2,
        // whose maximum is not zero.
        block.ammo = [0; 8];
        assert_eq!(block.next_kind(&cycle), EggKind(2));
    }

    #[test]
    fn the_next_kind_goes_on_to_a_kind_with_a_maximum() {
        let cycle = cycle();
        let mut block = DeathmatchAmmo::new();
        block.ammo[2] = 1;
        block.max = [0, 0, 0, 5, 0, 0, 0, 0];
        // 1 -> 2 has ammunition but no maximum: on 2 -> 3 (maximum).
        assert_eq!(block.next_kind(&cycle), EggKind(3));
    }

    #[test]
    fn a_negative_maximum_counts_as_one_and_changes_nothing() {
        let mut world = probe();
        with_block(&mut world).max[2] = -1;
        assert_eq!(change_ammo(&mut world, SLOT, EggKind(2), 5), 1);
        assert!(world.log.is_empty());
        assert_eq!(
            world.players.slots[0]
                .as_ref()
                .unwrap()
                .deathmatch
                .as_ref()
                .unwrap()
                .ammo[2],
            0
        );
    }

    #[test]
    fn a_gain_is_clamped_and_selects_the_kind_when_the_current_has_none() {
        let mut world = probe();
        {
            let block = with_block(&mut world);
            block.max[2] = 5;
            block.ammo[2] = 4;
            block.current = EggKind(1);
        }
        assert_eq!(change_ammo(&mut world, SLOT, EggKind(2), 3), 5);
        assert_eq!(world.log, ["ammo 2 0"]);
        let block = world.players.slots[0]
            .as_ref()
            .unwrap()
            .deathmatch
            .as_ref()
            .unwrap();
        assert_eq!(block.current, EggKind(2), "the current kind had none");
    }

    #[test]
    fn a_loss_is_clamped_at_zero_and_tells_nobody() {
        let mut world = probe();
        {
            let block = with_block(&mut world);
            block.max[1] = 5;
            block.ammo[1] = 1;
        }
        assert_eq!(change_ammo(&mut world, SLOT, EggKind(1), -3), 0);
        assert!(world.log.is_empty());
    }

    #[test]
    fn a_gain_keeps_the_current_kind_when_it_has_ammunition() {
        let mut world = probe();
        {
            let block = with_block(&mut world);
            block.max = [0, 5, 5, 0, 0, 0, 0, 0];
            block.ammo[1] = 2;
        }
        assert_eq!(change_ammo(&mut world, SLOT, EggKind(2), 1), 1);
        let block = world.players.slots[0]
            .as_ref()
            .unwrap()
            .deathmatch
            .as_ref()
            .unwrap();
        assert_eq!(block.current, EggKind(1));
    }

    #[test]
    fn the_count_is_the_ammunition_one_without_limit_and_the_rounded_timer_while_unlimited() {
        let mut world = probe();
        {
            let block = with_block(&mut world);
            block.max = [0, 5, -1, 0, 0, 0, 0, 0];
            block.ammo[1] = 3;
        }
        assert_eq!(deathmatch_count(&mut world, SLOT, EggKind(1)), 3);
        assert_eq!(deathmatch_count(&mut world, SLOT, EggKind(2)), 1);
        world.players.slots[0]
            .as_mut()
            .unwrap()
            .deathmatch
            .as_mut()
            .unwrap()
            .unlimited = true;
        for (timer, count) in [(7.49, 7), (7.5, 8), (0.0, 0)] {
            world.timer = timer;
            assert_eq!(deathmatch_count(&mut world, SLOT, EggKind(1)), count);
        }
    }

    #[test]
    #[should_panic(expected = "out of range")]
    fn a_timer_beyond_the_integers_stops_the_count() {
        let mut world = probe();
        with_block(&mut world).unlimited = true;
        world.timer = 3.0e9;
        deathmatch_count(&mut world, SLOT, EggKind(1));
    }

    #[test]
    fn the_unlimited_eggs_start_with_a_time_and_end_with_the_announcement() {
        let mut world = probe();
        with_block(&mut world);
        set_deathmatch_unlimited(&mut world, SLOT, 30.0);
        let block = world.players.slots[0]
            .as_ref()
            .unwrap()
            .deathmatch
            .as_ref()
            .unwrap();
        assert!(block.unlimited && block.timed);
        assert_eq!(world.log, ["timer 30"]);
        set_deathmatch_unlimited(&mut world, SLOT, -1.0);
        let block = world.players.slots[0]
            .as_ref()
            .unwrap()
            .deathmatch
            .as_ref()
            .unwrap();
        assert!(
            block.unlimited && !block.timed,
            "a negative time is unlimited, not timed"
        );
        set_deathmatch_unlimited(&mut world, SLOT, 0.0);
        let block = world.players.slots[0]
            .as_ref()
            .unwrap()
            .deathmatch
            .as_ref()
            .unwrap();
        assert!(!block.unlimited && !block.timed);
        assert_eq!(world.log, ["timer 30", "timer -1", "timer 0", "end"]);
    }

    #[test]
    fn the_init_makes_the_block_only_in_a_deathmatch_map_and_the_free_drops_it() {
        let mut world = probe();
        init_deathmatch_ammo(&mut world, SLOT);
        assert!(
            world.players.slots[0]
                .as_ref()
                .unwrap()
                .deathmatch
                .is_none()
        );
        world.deathmatch_map = true;
        init_deathmatch_ammo(&mut world, SLOT);
        assert!(
            world.players.slots[0]
                .as_ref()
                .unwrap()
                .deathmatch
                .is_some()
        );
        free_deathmatch_ammo(&mut world, SLOT);
        assert!(
            world.players.slots[0]
                .as_ref()
                .unwrap()
                .deathmatch
                .is_none()
        );
        free_deathmatch_ammo(&mut world, SLOT);
        assert_eq!(world.log, ["pane"], "no block, no second release");
    }

    #[test]
    #[should_panic(expected = "deathmatch ammo: badeathmatch_entrypoint_5 without the block")]
    fn changing_the_ammunition_without_the_block_panics() {
        change_ammo(&mut probe(), SLOT, EggKind(1), 1);
    }

    #[test]
    #[should_panic(expected = "deathmatch ammo: badeathmatch_entrypoint_9 without the block")]
    fn counting_without_the_block_panics() {
        deathmatch_count(&mut probe(), SLOT, EggKind(1));
    }

    #[test]
    #[should_panic(expected = "deathmatch ammo: badeathmatch_entrypoint_8 without the block")]
    fn setting_the_unlimited_eggs_without_the_block_panics() {
        set_deathmatch_unlimited(&mut probe(), SLOT, 1.0);
    }

    #[test]
    #[should_panic(expected = "deathmatch ammo: badeathmatch_entrypoint_0 without the block")]
    fn cycling_without_the_block_panics() {
        cycle_deathmatch_egg(&mut probe(), SLOT);
    }

    #[test]
    #[should_panic(expected = "deathmatch ammo: badeathmatch_entrypoint_3 without the block")]
    fn the_update_without_the_block_panics() {
        update_deathmatch_ammo(&mut probe(), SLOT);
    }

    #[test]
    fn the_update_does_nothing_for_the_clockwork_kazooie_and_the_state_0xd7() {
        let mut world = probe();
        with_block(&mut world);
        world.tapped = true;
        world.players.slots[0]
            .as_mut()
            .unwrap()
            .common
            .transformation = TransformationId(0x11);
        update_deathmatch_ammo(&mut world, SLOT);
        world.players.slots[0]
            .as_mut()
            .unwrap()
            .common
            .transformation = TransformationId(1);
        world.players.slots[0].as_mut().unwrap().state.current = PlayerStateId(0xD7);
        update_deathmatch_ammo(&mut world, SLOT);
        assert!(world.log.is_empty());
    }

    #[test]
    fn the_update_cycles_on_a_quick_tap_unless_locked_and_counts_the_timer_down() {
        let mut world = probe();
        world.players.deathmatch_cycle = cycle();
        {
            let block = with_block(&mut world);
            block.max = [0, 5, 5, 5, 0, 0, 0, 0];
            block.ammo[2] = 1;
        }
        update_deathmatch_ammo(&mut world, SLOT);
        assert!(world.log.is_empty(), "no tap");
        world.tapped = true;
        world.players.slots[0]
            .as_mut()
            .unwrap()
            .deathmatch
            .as_mut()
            .unwrap()
            .locks = DeathmatchLocks(4);
        update_deathmatch_ammo(&mut world, SLOT);
        assert!(world.log.is_empty(), "locked");
        world.players.slots[0]
            .as_mut()
            .unwrap()
            .deathmatch
            .as_mut()
            .unwrap()
            .locks = DeathmatchLocks(0);
        // The sound reads the egg table; with no rows the port panics, so only the timer branch runs here.
        let block = world.players.slots[0]
            .as_mut()
            .unwrap()
            .deathmatch
            .as_mut()
            .unwrap();
        block.unlimited = true;
        block.timed = true;
        world.timer_ran_out = true;
        update_deathmatch_ammo(&mut world, SLOT);
        assert_eq!(world.log, ["decrement", "timer 0", "end"]);
        let block = world.players.slots[0]
            .as_ref()
            .unwrap()
            .deathmatch
            .as_ref()
            .unwrap();
        assert!(!block.unlimited && !block.timed);
    }
}
