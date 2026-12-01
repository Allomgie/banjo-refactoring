//! The two passes over the roster in the frame's draw, and the three steps that go over every
//! player in play before and after it.
//!
//! Wave 4c's rest of `4c/g1/party_roster.md` (F4, F5) ports `func_800F5008` ([`draw_players`]),
//! `func_800F50D0` ([`draw_players_last`]), `func_800F5184` ([`prepare_player_models`]),
//! `func_800F51A8` ([`finish_player_models`]) and `func_800F51CC` ([`draw_player_overlays`]) of
//! `core2/1ECE0B0.c`.
//!
//! Equivalence decisions:
//! - The first pass draws the players whose model is opaque (its alpha is 0xFF) and collects the
//!   others in `drawn_last`, as many as there are; the entries behind the count keep what they
//!   held. The second pass sorts the collected players farthest first by their distance to the
//!   view's position and draws them. The sort writes the list it is given (O8): the port copies
//!   `drawn_last` out, sorts, and copies it back.
//! - The view the second pass takes its position from is the one of the pane that is drawn. The
//!   original asks the split screen for the pane and the pane for its view without a test; a
//!   frame is drawn inside a pane that has a view, so the port panics when there is none (glitch
//!   candidate, [`draw_players_last`]).
//! - The original passes an 8-byte local where the view's position (three floats) is written,
//!   and again to the sort; the port's local is a point.
//! - The three model steps are the visitor of [`for_each_active`] each: a step is a call of the
//!   model's owner (group 5), so it goes through [`RosterDrawWorld`].

use crate::actors::framework::world::GfxWorld;
use crate::actors::player::PlayerSlot;
use crate::actors::player::PlayersState;
use crate::actors::player::appearance::AppearanceWorld;
use crate::actors::player::lifecycle::LifecycleWorld;
use crate::actors::player::party::roster::for_each_active;
use crate::subsystems::camera::ViewWorld;
use bt_core::math::vec3::Vec3;
use bt_render::gfx::display_list::DisplayList;

/// The opaque alpha: a model with it is drawn in the first pass.
const OPAQUE: i32 = 0xFF;

/// What the roster's draw asks of the model's owner and of the split screen, one method per
/// original callee (D-4b-5; the concrete `World` implements it by calling the owners).
pub trait RosterDrawWorld {
    /// `func_800A89F8` (`SplitScreen::current`). The pane that is drawn now; `None` for the
    /// original's -1.
    fn drawn_pane(&mut self) -> Option<usize>;
    /// `_bainvisible_entrypoint_9` (`appearance::invisibility::sort_by_distance`). Sorts the
    /// slots by the distance of their players to a point, farthest first.
    fn sort_by_distance(&mut self, slots: &mut [PlayerSlot], from: &Vec3);
    /// `func_80093528` (`appearance::model::reset_model_marks`). Starts a frame of the player's
    /// model.
    fn reset_model_marks(&mut self, player: PlayerSlot);
    /// `func_80093584` (`PlayerModel::clear_skin_matrices`). Forgets the matrices of the
    /// player's skin.
    fn clear_skin_matrices(&mut self, player: PlayerSlot);
}

/// Draws the players in play whose model is opaque and collects the others in `drawn_last`
/// (`func_800F5008`).
#[doc(alias = "func_800F5008")]
pub fn draw_players<W: PlayersState + AppearanceWorld + LifecycleWorld>(
    world: &mut W,
    list: &mut DisplayList,
) {
    let mut collected: u8 = 0;
    for slot in PlayerSlot::all() {
        if world
            .players()
            .get(slot)
            .is_none_or(|player| player.active == 0)
        {
            continue;
        }
        if world.model_alpha(slot) == OPAQUE {
            world.draw_player(slot, list);
        } else {
            world.players_mut().drawn_last[usize::from(collected)] = slot;
            collected += 1;
        }
    }
    world.players_mut().drawn_last_count = collected;
}

/// Draws the players the first pass collected, the farthest from the view first
/// (`func_800F50D0`).
///
/// # Panics
///
/// "draw_players_last: no pane is drawn" and "draw_players_last: the pane has no view" outside a
/// pane that has a view, where the original reads beside the split screen's panes or through a
/// NULL view (glitch candidate: the frame draws inside its panes), and "draw_players_last: the
/// count is above eight" for a count the first pass cannot leave.
#[doc(alias = "func_800F50D0")]
pub fn draw_players_last<W>(world: &mut W, list: &mut DisplayList)
where
    W: PlayersState + LifecycleWorld + GfxWorld + ViewWorld + RosterDrawWorld,
{
    let count = usize::from(world.players().drawn_last_count);
    if count == 0 {
        return;
    }
    assert!(
        count <= PlayerSlot::COUNT as usize,
        "draw_players_last: the count is above eight"
    );
    let pane = world
        .drawn_pane()
        .expect("draw_players_last: no pane is drawn");
    let view = world
        .pane_view(pane as i32)
        .expect("draw_players_last: the pane has no view");
    let from = world.view_position(view);
    let mut slots = world.players().drawn_last;
    world.sort_by_distance(&mut slots[..count], &from);
    world.players_mut().drawn_last = slots;
    for index in 0..count {
        let slot = world.players().drawn_last[index];
        world.draw_player(slot, list);
    }
}

/// Starts a frame of the model of every player in play (`func_800F5184`).
#[doc(alias = "func_800F5184")]
pub fn prepare_player_models<W: PlayersState + RosterDrawWorld>(world: &mut W) {
    for_each_active(world, |world, slot| world.reset_model_marks(slot));
}

/// Forgets the skin matrices of the model of every player in play (`func_800F51A8`).
#[doc(alias = "func_800F51A8")]
pub fn finish_player_models<W: PlayersState + RosterDrawWorld>(world: &mut W) {
    for_each_active(world, |world, slot| world.clear_skin_matrices(slot));
}

/// Draws the overlays of every player in play (`func_800F51CC`).
#[doc(alias = "func_800F51CC")]
pub fn draw_player_overlays<W: PlayersState + LifecycleWorld>(world: &mut W) {
    for_each_active(world, |world, slot| world.draw_overlays(slot));
}
