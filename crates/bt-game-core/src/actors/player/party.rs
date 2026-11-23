//! The roster of playable characters, splitting up and swapping.
//!
//! Nothing is ported here yet. The TUs this module receives are listed under
//! `bt_game::actors::player::party` in `docs/TU_MAP.md` and `docs/TU_MAP_OVERLAYS.md`.

use crate::actors::player::PlayerSlot;
use bt_core::math::vec3::Vec3;
use bt_render::gfx::display_list::DisplayList;

/// Up-calls into the party (4c's `PartyWorld`, `actors/player/party.rs`;
/// Q-4b-2: a service trait lives in the root file of the module it calls
/// into). **Declared by 4b's `world::transit`** (`g1/transit.md` F11, D-4b-5)
/// with the five methods `return_to_map` calls; 4c's group 1 completes it.
///
/// The members are named by the transformation's number as an `i32`, as the
/// committed `PlayerWorld::character_is_parked` does: 4c's `TransformationId`
/// is not on main yet.
pub trait PartyWorld {
    /// Whether the party is split up (`func_8008E23C`; 4c's `is_split_up`).
    /// The original is called with the player's slot, which it does not read.
    fn is_split_up(&mut self) -> bool;

    /// Stores the party's byte `D_801354FD` (`func_800F9110`; 4c's
    /// `set_party_byte_fd`).
    fn set_party_byte_fd(&mut self, value: i32);

    /// While split up: gives the parked Banjo and Kazooie the places they
    /// were left at (`func_800F8F3C`; 4c's `place_parked_pair`).
    fn place_parked_pair(&mut self);

    /// Where a parked member was left, and its map (`func_800F89E4`; 4c's
    /// `left_at`). The map is the `int` the original returns.
    fn left_at(&mut self, who: i32) -> (Vec3, i32);

    /// The entrance of a parked member (`func_800F8A80`; 4c's
    /// `parked_entrance`).
    fn parked_entrance(&mut self, who: i32) -> u8;

    /// A frame of the players (`func_800F84FC`; added by `g1/manager.md`
    /// F11, D-4b-5).
    fn update_players(&mut self);

    /// Draws the opaque players and collects the others (`func_800F5008`;
    /// 4c's `draw_players`; added by `g1/scene_draw.md` F1, D-4b-5).
    fn draw_players(&mut self, list: &mut DisplayList);

    /// Draws the collected players, the farthest from the view first
    /// (`func_800F50D0`; 4c's `draw_players_last`; added by
    /// `g1/scene_draw.md` F1, D-4b-5).
    fn draw_players_last(&mut self, list: &mut DisplayList);

    /// Each active player's overlays (`func_800F51CC`; 4c's
    /// `draw_player_overlays`; added by `g1/scene_draw.md` F1, D-4b-5).
    fn draw_player_overlays(&mut self);

    /// The first slot in use whose player has the transformation;
    /// [`PlayerSlot::NONE`] without one (`_plsu_entrypoint_1`; 4c's
    /// `slot_of_transformation`). `g2/physics.md` F16, step `rest_physics`,
    /// D-4b-5; owner: 4c group 1.
    fn slot_of_transformation(&mut self, transformation: i32) -> PlayerSlot;

    /// Whether the player is the one the controller drives (`func_8008DAA8`;
    /// 4c's `is_controlled`: the main player, and in level 0x1B every
    /// player). Added by `g1/spatial_map.md` F17, D-4b-5; owner: 4c group 1.
    fn is_controlled(&mut self, player: PlayerSlot) -> bool;
}
