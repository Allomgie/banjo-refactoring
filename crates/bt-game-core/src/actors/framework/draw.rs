//! The kind's draw hook and the actors' entry into the draw (`core2/1EE27C0.c`
//! and `core2/1EE4020.c`): wave 4a, group 3 (`damage_targets.md`, §6).
//! **Step K0-D declares the hook's type**; the functions (`draw_with_kind`,
//! `draw_actor`, the two no-op hooks and `collect_actors_for_draw`) are the
//! unit's. The draw of an actor's model (`func_801015D0` and its neighbours,
//! group 1) is in [`model_draw`](super::model_draw).

use super::array::ActorIndex;
use bt_render::gfx::display_list::DisplayList;

/// The draw hook of a kind (descriptor +0x14): the actor and the frame's
/// display list.
pub type DrawHook<W> = fn(&mut W, ActorIndex, &mut DisplayList);
