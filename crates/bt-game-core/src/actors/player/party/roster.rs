//! The roster's accessors: the slots, the main player and the bookkeeping words of
//! `Players<W>` (plan `4c/g1/party_roster.md` F7, F8, F11 and F15 of `core2/1ECE0B0.c`).
//!
//! Wave 4c's step K0-E ports the nine accessors K0-a deferred for want of a constructible
//! roster: [`Players::get`] (`func_800F53D0`), [`Players::in_use`] (`func_800F6BE4`),
//! [`Players::main`] (`func_800F54E4`), [`Players::slot_count`] (`func_800F5898`),
//! [`Players::removing_all`] (`func_800F6B34`), [`Players::set_main`] (`func_800F80D8`),
//! [`Players::mark_leaving`] (`func_800F82C0`), [`Players::set_previous`] (`func_800F86C4`)
//! and [`Players::is_controlled_in`] (`func_800F65D0`). Wave 4c's step K1a adds
//! [`spawn_player`] (`func_800F6140`), [`remove_player`] (`func_800F759C`),
//! [`set_main_player`] (`func_800F8128`) and [`Players::slot_of`] (`plsu_entrypoint_1`). The
//! roster's other functions (the update, the draw) are later steps'. Wave 4c's step K1b adds
//! [`spawn_partner`] (`func_800F6224`) and the alias `func_800F6204` of [`spawn_player`], [`Players::both_apart`] (`plsu_entrypoint_2`) (the K&R
//! form, whose callers pass the controller in the register the original does not name).
//!
//! Equivalence decisions:
//! - `func_800F53D0` reads `D_80135490[slot]` without a test. The slot -1 reads the word before
//!   the roster, which is always 0 (the unnamed bss padding no instruction addresses; plan
//!   P1-21), so [`Players::get`] answers `None` for [`PlayerSlot::NONE`]. A slot outside -1 to 7
//!   reads beside the array: it panics in [`PlayerSlot::index`].
//! - `func_800F6BE4` tests the range first, so [`Players::in_use`] never panics.
//! - `func_800F80D8` stores any `int`: the main player's slot is stored as it comes, also one
//!   that holds no player.
//! - `func_800F82C0` writes `leaving[slot]` without a test: a slot outside 0 to 7 writes beside
//!   the array and panics in [`PlayerSlot::index`].
//! - `func_800F86C4` stores the low halfwords of its two `int`s.
//! - `func_800F6140` finds the first free slot; with the roster full it returns slot 0 and does
//!   nothing else (a defined, wrong answer: category G, Q-4c1-8, the original's own loop end).
//!   The controller is the quadrant its view binds to (-1: the first free one) and is handed to
//!   the buttons as the view answers it. The calls whose results the original drops (the pane of
//!   the quadrant, the slot's view and camera) are made, in the original's order, for the call
//!   log's sake.
//! - `func_800F759C` while the update runs only marks the slot as leaving; else the removal is
//!   announced to the actors (message 0xB5, the slot as its argument), the player is freed, its
//!   view released and the slot emptied.

use crate::actors::framework::messages::Message;
use crate::actors::framework::world::FrameworkWorld;
use crate::actors::player::Player;
use crate::actors::player::PlayerSlot;
use crate::actors::player::Players;
use crate::actors::player::PlayersState;
use crate::actors::player::TransformationId;
use crate::actors::player::lifecycle::LifecycleWorld;
use crate::actors::player::lifecycle::place;
use crate::subsystems::camera::CameraWorld;
use crate::world::manager::LevelId;
use crate::world::manager::WorldState;
use bt_render::animation::AnimationEvaluator;

/// The level in which every player counts as controlled (`func_800F65D0`).
const ALL_CONTROLLED_LEVEL: LevelId = LevelId(0x1B);

impl<W: AnimationEvaluator> Players<W> {
    /// The player of a slot, as the original reads `D_80135490[slot]` (no range test): `None` for
    /// an empty slot and for [`PlayerSlot::NONE`] (the word before the roster is always 0).
    ///
    /// # Panics
    ///
    /// For a slot outside -1 to 7, where the original reads beside the array.
    #[doc(alias = "func_800F53D0")]
    pub fn get(&self, slot: PlayerSlot) -> Option<&Player<W>> {
        if slot.is_none() {
            return None;
        }
        self.slots[slot.index()].as_deref()
    }

    /// [`Players::get`], mutably.
    ///
    /// # Panics
    ///
    /// As [`Players::get`].
    pub fn get_mut(&mut self, slot: PlayerSlot) -> Option<&mut Player<W>> {
        if slot.is_none() {
            return None;
        }
        self.slots[slot.index()].as_deref_mut()
    }

    /// Whether the slot is one of the eight and holds a player.
    #[doc(alias = "func_800F6BE4")]
    #[doc(alias = "func_800F53E4")]
    pub fn in_use(&self, slot: PlayerSlot) -> bool {
        usize::try_from(slot.0)
            .ok()
            .and_then(|index| self.slots.get(index))
            .is_some_and(Option::is_some)
    }

    /// The main player's slot (`D_801354DC`) as the last [`Players::set_main`] stored it (0 in the
    /// zeroed roster).
    #[doc(alias = "func_800F54E4")]
    pub fn main(&self) -> PlayerSlot {
        self.main
    }

    /// The number of slots, 8.
    #[doc(alias = "func_800F5898")]
    pub fn slot_count(&self) -> i32 {
        PlayerSlot::COUNT
    }

    /// The byte "every player is being removed" (`D_801354DA`), as it is.
    #[doc(alias = "func_800F6B34")]
    pub fn removing_all(&self) -> u8 {
        self.removing_all
    }

    /// Stores the main player's slot, as it comes (it need not hold a player).
    #[doc(alias = "func_800F80D8")]
    pub fn set_main(&mut self, slot: PlayerSlot) {
        self.main = slot;
    }

    /// Marks the slot's player as leaving at the end of the update.
    ///
    /// # Panics
    ///
    /// For a slot outside 0 to 7, where the original writes beside the array.
    #[doc(alias = "func_800F82C0")]
    pub fn mark_leaving(&mut self, slot: PlayerSlot) {
        self.leaving[slot.index()] = true;
    }

    /// Stores the main player and its transformation of the last update, each as its low
    /// halfword.
    #[doc(alias = "func_800F86C4")]
    pub fn set_previous(&mut self, main: i32, transformation: i32) {
        self.previous_main = main as i16;
        self.previous_transformation = transformation as i16;
    }

    /// Whether the slot is the main player's; in the level 0x1B every slot is. The level is the
    /// caller's (`ManagerWorld::current_level`).
    #[doc(alias = "func_800F65D0")]
    pub fn is_controlled_in(&self, slot: PlayerSlot, level: LevelId) -> bool {
        level == ALL_CONTROLLED_LEVEL || self.main == slot
    }
}

impl<W: AnimationEvaluator> Players<W> {
    /// The first slot whose player has the transformation, `NONE` (-1) if there is none.
    #[doc(alias = "plsu_entrypoint_1")]
    #[doc(alias = "_plsu_entrypoint_1")]
    pub fn slot_of(&self, who: TransformationId) -> PlayerSlot {
        PlayerSlot::all()
            .find(|&slot| {
                self.get(slot)
                    .is_some_and(|player| player.common.transformation() == who)
            })
            .unwrap_or(PlayerSlot::NONE)
    }

    /// Whether the party is split up in the roster: a player of Banjo and a player of Kazooie both
    /// exist.
    #[doc(alias = "plsu_entrypoint_2")]
    #[doc(alias = "_plsu_entrypoint_2")]
    pub fn both_apart(&self) -> bool {
        self.slot_of(TransformationId::BANJO) != PlayerSlot::NONE
            && self.slot_of(TransformationId::KAZOOIE) != PlayerSlot::NONE
    }
}

/// The message that tells the actors a player's slot is being removed (`func_800F759C`).
const PLAYER_REMOVED: Message = Message(0xB5);

/// Puts a new player in the first free slot and returns the slot; `controller` is the quadrant
/// the player's view binds to (-1: the first free one). With the roster full nothing happens and
/// slot 0 is returned (category G).
#[doc(alias = "func_800F6140")]
#[doc(alias = "func_800F6204")]
pub fn spawn_player<W: PlayersState + CameraWorld + LifecycleWorld>(
    world: &mut W,
    controller: i32,
) -> PlayerSlot {
    let Some(index) = world.players().slots.iter().position(Option::is_none) else {
        return PlayerSlot(0);
    };
    let slot = PlayerSlot(index as i32);
    let quadrant = usize::try_from(controller).ok();
    let mapped = world
        .bind_slot(index, quadrant, None)
        .map_or(-1, |quadrant| quadrant as i32);
    world.pane_of_quadrant(mapped);
    world.slot_view(index);
    world.view_camera(index);
    world.new_player(slot);
    let players = world.players_mut();
    players.leaving[index] = false;
    world.player_mut(slot).buttons.set_controller(mapped);
    slot
}

/// Puts a copy of a player in the first free slot and returns the slot: the new player binds the
/// view's quadrant of the original's controller, stands where the original stands and turns the
/// way the original is about to turn; the cameras are told the world plays. With the roster full
/// nothing happens and slot 0 is returned (category G, as [`spawn_player`]).
///
/// # Panics
///
/// For a slot `of` that holds no player (the original reads through NULL).
#[doc(alias = "func_800F6224")]
pub fn spawn_partner<W: PlayersState + CameraWorld + LifecycleWorld>(
    world: &mut W,
    of: PlayerSlot,
) -> PlayerSlot {
    let Some(index) = world.players().slots.iter().position(Option::is_none) else {
        return PlayerSlot(0);
    };
    let slot = PlayerSlot(index as i32);
    let controller = world.player(of).buttons.controller();
    let bound = world
        .bind_slot(index, usize::try_from(controller).ok(), None)
        .map_or(-1, |quadrant| quadrant as i32);
    world.new_player(slot);
    world.player_mut(slot).buttons.set_controller(bound);
    let position = world.player(of).position();
    place(world, slot, &position);
    let ideal = world.player(of).yaw.ideal();
    let yaw = &mut world.player_mut(slot).yaw;
    yaw.set_ideal(ideal);
    yaw.apply_ideal();
    world.world_state_changed(WorldState::PLAYING, WorldState::PLAYING);
    slot
}

/// Removes the player of a slot: while the update runs it only leaves at the end of it.
///
/// # Panics
///
/// For a slot outside 0 to 7 (where the original writes beside the roster; [`PlayerSlot::index`]).
#[doc(alias = "func_800F759C")]
pub fn remove_player<W: PlayersState + FrameworkWorld + LifecycleWorld + CameraWorld>(
    world: &mut W,
    player: PlayerSlot,
) {
    if world.players().updating != 0 {
        world.players_mut().mark_leaving(player);
        return;
    }
    world.broadcast_message(PLAYER_REMOVED, player.0);
    world.free_player(player);
    world.release_slot(player.0);
    let players = world.players_mut();
    players.slots[player.index()] = None;
    players.leaving[player.index()] = false;
}

/// Makes a slot the main player and shows its view.
#[doc(alias = "func_800F8128")]
pub fn set_main_player<W: PlayersState + CameraWorld>(world: &mut W, player: PlayerSlot) {
    world.players_mut().set_main(player);
    world.show_slot_view(player.0);
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::actors::player::test_world::TestWorld;

    fn roster() -> Players<TestWorld> {
        Players::new()
    }

    #[test]
    fn an_empty_roster_has_no_player_anywhere() {
        let players = roster();
        assert!(players.get(PlayerSlot::NONE).is_none());
        for slot in PlayerSlot::all() {
            assert!(players.get(slot).is_none());
            assert!(!players.in_use(slot));
        }
        assert_eq!(players.slot_count(), 8);
        assert_eq!(players.removing_all(), 0);
    }

    #[test]
    fn a_slot_holding_a_player_is_in_use_and_answers_it() {
        let mut players = roster();
        players.slots[3] = Some(Box::new(Player::new(PlayerSlot(3))));
        assert!(players.in_use(PlayerSlot(3)));
        assert_eq!(
            players.get(PlayerSlot(3)).map(|p| p.slot),
            Some(PlayerSlot(3))
        );
        assert!(!players.in_use(PlayerSlot(2)));
    }

    #[test]
    fn in_use_is_false_outside_the_roster() {
        let mut players = roster();
        players.slots[0] = Some(Box::new(Player::new(PlayerSlot(0))));
        for slot in [-2, -1, 8, 9, i32::MAX, i32::MIN] {
            assert!(!players.in_use(PlayerSlot(slot)), "slot {slot}");
        }
    }

    #[test]
    #[should_panic(expected = "outside the roster of eight")]
    fn get_beside_the_roster_panics() {
        let _ = roster().get(PlayerSlot(8));
    }

    #[test]
    fn the_main_slot_is_stored_as_it_comes() {
        let mut players = roster();
        for slot in [5, -1, 99] {
            players.set_main(PlayerSlot(slot));
            assert_eq!(players.main(), PlayerSlot(slot));
        }
    }

    #[test]
    fn marking_a_slot_sets_its_leaving_flag_only() {
        let mut players = roster();
        players.mark_leaving(PlayerSlot(6));
        assert_eq!(
            players.leaving,
            [false, false, false, false, false, false, true, false]
        );
    }

    #[test]
    #[should_panic(expected = "outside the roster of eight")]
    fn marking_a_slot_beside_the_roster_panics() {
        roster().mark_leaving(PlayerSlot(-1));
    }

    #[test]
    fn the_previous_pair_keeps_the_low_halfwords() {
        let mut players = roster();
        players.set_previous(65536 + 5, -1);
        assert_eq!(
            (players.previous_main, players.previous_transformation),
            (5, -1)
        );
        players.set_previous(0x1_8000, i32::MIN);
        assert_eq!(
            (players.previous_main, players.previous_transformation),
            (i16::MIN, 0)
        );
    }

    #[test]
    fn every_slot_is_controlled_in_level_0x1b_and_only_the_main_one_elsewhere() {
        let mut players = roster();
        players.set_main(PlayerSlot(2));
        assert!(players.is_controlled_in(PlayerSlot(2), LevelId(1)));
        assert!(!players.is_controlled_in(PlayerSlot(3), LevelId(1)));
        assert!(players.is_controlled_in(PlayerSlot(3), LevelId(0x1B)));
        assert!(players.is_controlled_in(PlayerSlot::NONE, LevelId(0x1B)));
        assert!(!players.is_controlled_in(PlayerSlot::NONE, LevelId(0x1C)));
    }
}
