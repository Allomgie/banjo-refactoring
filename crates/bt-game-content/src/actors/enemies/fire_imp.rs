//! The fire imp (`ch/fire/imp.c`, overlay `chfireimp`, 3 functions): the
//! [flyer] with a smaller collision that chatters now and then.
//!
//! | Original | Rust |
//! |---|---|
//! | `chfireimp_entrypoint_0` | [`info`] |
//! | `func_8080000C_chfireimp` | [`first_update`] |
//! | `func_8080005C_chfireimp` | [`update`] |
//!
//! The descriptor's standard slots (the path follower, the spawn) are not named here.

use super::ai::flyer::{self, Flyer, FlyerServices, member_mut, state};
use crate::handlers::FIRE_IMP_HIT;
use crate::interactables::kind_data;
use crate::kind::{ActorInfo, Embeds, KindDataRef, KindEntry, KindState};
use bt_core::math::geometry::is_point_in_sphere;
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::kind::ActorId;
use bt_game_core::actors::framework::kit::audio::SoundDesc;

/// The overlay `chfireimp`'s place in the overlay table.
pub const OVERLAY: u16 = 343;
/// The fire imp's descriptor (`D_808001F8_chfireimp`).
pub const FIRE_IMP_DATA: KindDataRef = kind_data(OVERLAY, 0x8080_01F8);
/// The fire imp's actor id.
pub const FIRE_IMP: ActorId = ActorId(0x462);

/// The scale of the fire imp's collision.
const COLLISION_SCALE: f32 = 0.65;
/// The seconds until the first chatter, and those between two.
const FIRST_CHATTER: f32 = 3.4;
const CHATTER_PAUSE: [f32; 2] = [2.4, 3.4];
/// How far from the player (or the camera) the fire imp still chatters.
const CHATTER_RANGE: f32 = 1800.0;

/// The fire imp's data block 0 (0x20 bytes).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FireImp {
    /// +0x00: the flyer's part.
    pub flyer: Flyer,
    /// +0x1C: the seconds until the next chatter.
    pub chatter_timer: f32,
}

impl KindState for FireImp {}

impl Embeds<Flyer> for FireImp {
    fn part(&self) -> &Flyer {
        &self.flyer
    }

    fn part_mut(&mut self) -> &mut Flyer {
        &mut self.flyer
    }
}

/// The fire imp's ROM content.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FireImpData {
    /// `D_80800240_chfireimp`: the chatter.
    pub chatter: SoundDesc,
}

/// What the fire imp reaches of the rest of the game besides the flyer's services.
pub trait FireImpServices: FlyerServices {
    /// `func_800D90A4`: counts a timer down by the frame's time; whether it is at or below 0
    /// (`FrameTime::step_timer_or_expire`; bound `EngineWorld`).
    fn step_timer_or_expire(&mut self, timer: &mut f32) -> bool;
}

/// What the fire imp's functions need of the world.
pub trait FireImpWorld: FireImpServices {}

impl<W: FireImpServices> FireImpWorld for W {}

/// The kind of the module.
pub fn fire_imp_kinds<W: FireImpWorld>() -> Vec<(ActorId, KindEntry<W>)> {
    let entry = KindEntry {
        data: FIRE_IMP_DATA,
        info: info::<W>,
    };
    vec![(FIRE_IMP, entry)]
}

/// The fire imp's descriptor: the flyer's hooks over the fire imp's own block, and the first update
/// and the update of its own.
#[doc(alias = "chfireimp_entrypoint_0")]
pub fn info<W: FireImpWorld>() -> ActorInfo<W> {
    ActorInfo {
        update: Some(update::<W>),
        first_update: Some(first_update::<W>),
        ..flyer::member_info::<W, FireImp>(FIRE_IMP_HIT)
    }
}

/// The first update: starts the flyer and the timer, and sets the scale of the collision.
#[doc(alias = "func_8080000C_chfireimp")]
pub fn first_update<W: FireImpWorld>(world: &mut W, actor: ActorIndex) {
    if flyer::start::<W, FireImp>(world, actor) {
        member_mut::<W, FireImp>(world, actor).chatter_timer = FIRST_CHATTER;
    }
    let body = world.actors_mut().get_mut(actor);
    body.set_collision_scale(COLLISION_SCALE);
}

/// A frame: the flyer's, then the chatter of a fire imp that is not hit: when its timer has run out
/// and the player is near. Far from the player the timer stays at 0.
#[doc(alias = "func_8080005C_chfireimp")]
pub fn update<W: FireImpWorld>(world: &mut W, actor: ActorIndex) {
    flyer::update::<W, FireImp>(world, actor);
    let kind_state = world.actors().get(actor).territory.kind_state();
    if (state::FLINCH.0..=state::AWAY.0).contains(&kind_state) {
        return;
    }
    let mut timer = member_mut::<W, FireImp>(world, actor).chatter_timer;
    let expired = world.step_timer_or_expire(&mut timer);
    member_mut::<W, FireImp>(world, actor).chatter_timer = timer;
    if !expired {
        return;
    }
    let listener = world.player_or_camera_position_in_play();
    let position = world.actors().get(actor).position;
    if is_point_in_sphere(&position, CHATTER_RANGE, &listener) {
        let pause = world.next_float_in(CHATTER_PAUSE[0], CHATTER_PAUSE[1]);
        member_mut::<W, FireImp>(world, actor).chatter_timer = pause;
        let chatter = world.content().enemies.fire_imp.chatter;
        world.play_one_shot(actor, &position, chatter);
    }
}
