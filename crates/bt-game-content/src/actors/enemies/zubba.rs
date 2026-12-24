//! The free Zubba of Cloud Cuckooland (`ch/zubba.c`, overlay `chzubba`, 3 functions): the
//! [flyer] with a smaller collision and a buzz while it flies.
//!
//! | Original | Rust |
//! |---|---|
//! | `chzubba_entrypoint_0` | [`info`] |
//! | `func_8080000C_chzubba` | [`first_update`] |
//! | `func_80800040_chzubba` | [`update`] |
//!
//! The descriptor's standard slots (the path follower, the spawn) are not named here.

use super::ai::flyer::{self, Flyer, FlyerServices, state};
use crate::handlers::FLYER_HIT;
use crate::interactables::kind_data;
use crate::kind::{ActorInfo, KindDataRef, KindEntry};
use bt_core::math::vec3::Vec3;
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::kind::ActorId;
use bt_game_core::actors::framework::kit::audio::SoundDesc;

/// The overlay `chzubba`'s place in the overlay table.
pub const OVERLAY: u16 = 342;
/// The Zubba's descriptor (`D_80800178_chzubba`).
pub const ZUBBA_DATA: KindDataRef = kind_data(OVERLAY, 0x8080_0178);
/// The Zubba's actor id.
pub const ZUBBA: ActorId = ActorId(0x213);

/// The scale of the Zubba's collision.
const COLLISION_SCALE: f32 = 0.65;

/// The Zubba's ROM content.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ZubbaData {
    /// `D_808001C0_chzubba`: the buzz.
    pub buzz: SoundDesc,
}

/// What the Zubba reaches of the rest of the game besides the flyer's services.
pub trait ZubbaServices: FlyerServices {
    /// `_subaddieaudioloop_entrypoint_5`: keeps the actor's loop sound going while it is enabled
    /// and the listener is within the range, the standard one for `None`
    /// (`kit::audio::update_loop_sound_in_range`; bound `ActorWorld + SoundWorld + PlayerWorld +
    /// CutsceneWorld + ViewWorld`).
    fn update_loop_sound_in_range(
        &mut self,
        actor: ActorIndex,
        position: &Vec3,
        enable: bool,
        range: Option<i32>,
        sound: SoundDesc,
    );
}

/// What the Zubba's functions need of the world.
pub trait ZubbaWorld: ZubbaServices {}

impl<W: ZubbaServices> ZubbaWorld for W {}

/// The kind of the module.
pub fn zubba_kinds<W: ZubbaWorld>() -> Vec<(ActorId, KindEntry<W>)> {
    let entry = KindEntry {
        data: ZUBBA_DATA,
        info: info::<W>,
    };
    vec![(ZUBBA, entry)]
}

/// The Zubba's descriptor: the flyer's hooks, and the first update and the update of its own.
#[doc(alias = "chzubba_entrypoint_0")]
pub fn info<W: ZubbaWorld>() -> ActorInfo<W> {
    ActorInfo {
        update: Some(update::<W>),
        first_update: Some(first_update::<W>),
        ..flyer::member_info::<W, Flyer>(FLYER_HIT)
    }
}

/// The first update: starts the flyer and sets the scale of the collision.
#[doc(alias = "func_8080000C_chzubba")]
pub fn first_update<W: ZubbaWorld>(world: &mut W, actor: ActorIndex) {
    flyer::start::<W, Flyer>(world, actor);
    let body = world.actors_mut().get_mut(actor);
    body.set_collision_scale(COLLISION_SCALE);
}

/// A frame: the flyer's, then the buzz, which only a Zubba in flight makes.
#[doc(alias = "func_80800040_chzubba")]
pub fn update<W: ZubbaWorld>(world: &mut W, actor: ActorIndex) {
    flyer::update::<W, Flyer>(world, actor);
    let body = world.actors().get(actor);
    let flies = (state::HOVER.0..=state::HOME_IN.0).contains(&body.territory.kind_state());
    let position = body.position;
    let buzz = world.content().enemies.zubba.buzz;
    world.update_loop_sound_in_range(actor, &position, flies, None, buzz);
}
