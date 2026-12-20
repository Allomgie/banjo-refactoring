//! The dummy jiggy (`overlays/ch/dummyjigsaw.c`, overlay `chdummyjigsaw`, 3 functions, actor id 0x298): a
//! jiggy that only turns and twinkles; the touch removes it.
//!
//! | Original | Rust |
//! |---|---|
//! | `chdummyjigsaw_entrypoint_0` | [`dummy_entry`], [`dummy_info`] |
//! | `func_80800000_chdummyjigsaw` | [`update`] |
//! | `func_80800128_chdummyjigsaw` | [`on_message`] |
//!
//! - **\[D\]** The update is declared `int` and returns nothing.

use bt_core::math::trig::normalize_degrees;
use bt_game_core::actors::framework::KindEntry;
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::kind::{ActorId, ActorInfo};
use bt_game_core::actors::framework::messages::Message;

use super::jiggy::shared::{
    JiggyServices, Twinkle, follow_path_hook, standard_draw_hook, twinkle_around,
};
use super::pickups::shared::kind_entry;

/// The actor id of the dummy jiggy.
pub const DUMMY_JIGGY: ActorId = ActorId(0x298);

/// The overlay `chdummyjigsaw`'s place in the overlay table.
const OVERLAY: u16 = 567;

/// Where the descriptor lies (`D_80800190_chdummyjigsaw`).
const DESCRIPTOR: u32 = 0x8080_0190;

/// The twinkles' chance, distance and sprite; and the turn in degrees a second.
const TWINKLE_CHANCE: f32 = 0.015;
const TWINKLE_DISTANCE: f32 = 40.0;
const TWINKLE_SPRITE: i32 = 0x9E2;
const SPIN_PER_SECOND: f32 = 230.0;

/// `func_80800000_chdummyjigsaw`: the update: a jiggy on screen twinkles; it turns.
#[doc(alias = "func_80800000_chdummyjigsaw")]
pub fn update<W: JiggyServices>(world: &mut W, actor: ActorIndex) {
    let delta = world.frame_delta();
    if world.actors().get(actor).activity.drawn_this_frame() {
        twinkle_around(
            world,
            actor,
            TWINKLE_CHANCE,
            TWINKLE_DISTANCE,
            Twinkle::Slow(TWINKLE_SPRITE),
        );
    }
    let this = world.actors_mut().get_mut(actor);
    this.rotation.y = normalize_degrees(this.rotation.y + delta * SPIN_PER_SECOND);
}

/// `func_80800128_chdummyjigsaw`: the message hook: a touch of a latched jiggy deletes its marker's actor.
#[doc(alias = "func_80800128_chdummyjigsaw")]
pub fn on_message<W: JiggyServices>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    _argument: i32,
) -> i32 {
    if message == Message::TOUCHED && world.actors().get(actor).lifecycle.kind_latch() {
        if let Some(marker) = world.actors().get(actor).marker {
            world.mark_marker_for_deletion(marker);
        }
        1
    } else {
        0
    }
}

/// The dummy's descriptor entry.
pub fn dummy_info<W: JiggyServices>() -> ActorInfo<W> {
    ActorInfo {
        actor_id: DUMMY_JIGGY,
        update: Some(update::<W>),
        alternative_update: Some(follow_path_hook::<W>),
        draw: Some(standard_draw_hook::<W>),
        on_message: Some(on_message::<W>),
        ..ActorInfo::default()
    }
}

/// `chdummyjigsaw_entrypoint_0`: the dummy's entry of the family's list.
#[doc(alias = "chdummyjigsaw_entrypoint_0")]
pub fn dummy_entry<W: JiggyServices>() -> KindEntry<W> {
    kind_entry(OVERLAY, DESCRIPTOR, dummy_info::<W>)
}
