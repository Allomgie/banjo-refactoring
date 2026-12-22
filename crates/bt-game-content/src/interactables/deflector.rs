//! The deflector (TU `ch/deflect.c`, overlay `chdeflect`, 3 functions): an invisible cylinder that
//! keeps the players out of an area until the Grip Grab is learned.
//!
//! | Original | Rust |
//! |---|---|
//! | `func_80800000_chdeflect` | [`first_update`] |
//! | `func_80800034_chdeflect` | [`update`] |
//! | `chdeflect_entrypoint_0` | [`info`], [`entry`] |
//!
//! # Equivalence decisions
//!
//! - **\[D\] The first update** has no `return` in the C; its value is unused.
//! - **\[D\] The services.** One method per callee that leaves the content ([`DeflectorServices`]).

use crate::interactables::kind_data;
use crate::kind::{ActorInfo, KindEntry};
use bt_core::math::vec3::Vec3;
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::kind::{ActorHook, ActorId};
use bt_game_core::actors::framework::world::ActorWorld;
use bt_game_core::actors::player::AbilityId;
use bt_game_core::subsystems::physics::deflect::KeepOutMask;

/// The deflector's actor id.
pub const DEFLECTOR: ActorId = ActorId(0x535);
/// The overlay `chdeflect`'s place in the overlay table and where the descriptor lies in it
/// (`D_80800090_chdeflect`).
const OVERLAY: u16 = 633;
const DESCRIPTOR: u32 = 0x8080_0090;

/// The distance the cylinder reaches per unit of the actor's scale.
const RADIUS_PER_SCALE: f32 = 100.0;

/// What the deflector asks of the game outside the content, one method per original callee that
/// leaves it (D-W5-41).
pub trait DeflectorServices: ActorWorld {
    /// `func_800C6E38`: whether the player has learned an ability (`ProgressWorld::ability_learned`).
    fn ability_learned(&mut self, ability: AbilityId) -> bool;

    /// `_sudeflect_entrypoint_0`: pushes what the mask selects out of a sphere
    /// (`deflect::keep_out_of_sphere`; bound `DeflectWorld`).
    fn keep_out_of_sphere(
        &mut self,
        centre: &Vec3,
        y_offset: f32,
        radius: f32,
        mask: KeepOutMask,
    ) -> KeepOutMask;
}

/// The deflector's entry for the registry.
pub fn entry<W: DeflectorServices>() -> KindEntry<W> {
    KindEntry {
        data: kind_data(OVERLAY, DESCRIPTOR),
        info: info::<W>,
    }
}

/// The kinds of this module with their actor ids.
pub fn deflector_kinds<W: DeflectorServices>() -> Vec<(ActorId, KindEntry<W>)> {
    vec![(DEFLECTOR, entry::<W>())]
}

/// The deflector's descriptor: the hooks of this module.
#[doc(alias = "chdeflect_entrypoint_0")]
pub fn info<W: DeflectorServices>() -> ActorInfo<W> {
    ActorInfo {
        update: Some(update::<W> as ActorHook<W>),
        first_update: Some(first_update::<W> as ActorHook<W>),
        ..ActorInfo::default()
    }
}

/// The first update: the deflector removes itself once the Grip Grab is learned.
#[doc(alias = "func_80800000_chdeflect")]
pub fn first_update<W: DeflectorServices>(world: &mut W, actor: ActorIndex) {
    if world.ability_learned(AbilityId::GRIP_GRAB) {
        world.framework_mut().mark_for_deletion(actor);
    }
}

/// A frame: the players are pushed out of the cylinder around the deflector, its radius the
/// actor's scale times 100.
#[doc(alias = "func_80800034_chdeflect")]
pub fn update<W: DeflectorServices>(world: &mut W, actor: ActorIndex) {
    let (position, scale) = {
        let this = world.actors().get(actor);
        (this.position, this.scale)
    };
    world.keep_out_of_sphere(
        &position,
        0.0,
        scale * RADIUS_PER_SCALE,
        KeepOutMask::PLAYERS,
    );
}
