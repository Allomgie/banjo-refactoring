//! The panel of Banjo's Bob (TU `ch/bobpanel.c`, overlay `chbobpanel`, 3 functions): a panel
//! that keeps the players, the camera, the eggs and projectiles out of its cylinder and shows three parts of its model.
//!
//! | Original | Rust |
//! |---|---|
//! | `func_80800000_chbobpanel` | [`first_update`] |
//! | `func_8080004C_chbobpanel` | [`on_message`] |
//! | `chbobpanel_entrypoint_0` | [`info`], [`entry`] |
//!
//! # Equivalence decisions
//!
//! - **\[D\] The model's height** (`func_80103EF4`) is called by the original without an
//!   argument: the actor stays in the argument register from the first update's own call, so the
//!   call measures the same actor.
//! - **\[D\] The services.** One method per callee that leaves the content ([`BobPanelServices`]).

use crate::interactables::kind_data;
use crate::kind::{ActorInfo, KindEntry};
use bt_core::math::vec3::Vec3;
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::kind::{ActorHook, ActorId, MessageHook};
use bt_game_core::actors::framework::messages::Message;
use bt_game_core::actors::framework::world::ActorWorld;
use bt_game_core::subsystems::physics::deflect::KeepOutMask;

/// The panel's actor id.
pub const BOB_PANEL: ActorId = ActorId(0x532);
/// The overlay `chbobpanel`'s place in the overlay table and where the descriptor lies in it
/// (`D_808000C0_chbobpanel`).
const OVERLAY: u16 = 632;
const DESCRIPTOR: u32 = 0x8080_00C0;

/// What the panel keeps out of its cylinder: the players, the camera, the eggs and the projectiles.
const KEPT_OUT: KeepOutMask = KeepOutMask(
    KeepOutMask::PLAYERS.0
        | KeepOutMask::CAMERA.0
        | KeepOutMask::EGGS.0
        | KeepOutMask::PROJECTILES.0,
);

/// The parts of the model the draw shows, as (part selector, value).
const PARTS: [(i32, i32); 3] = [(2, 3), (3, 1), (4, 1)];

/// What the panel asks of the game outside the content, one method per original callee that
/// leaves it (D-W5-41).
pub trait BobPanelServices: ActorWorld {
    /// `func_80103EF4`: the actor's model height at its scale (`metrics::scaled_model_height`;
    /// bound `ActorWorld + ModelWorld`).
    fn scaled_model_height(&mut self, actor: ActorIndex) -> f32;

    /// `func_80103EAC`: the actor's model radius at its scale (`metrics::scaled_model_radius`;
    /// bound `ActorWorld + ModelWorld`).
    fn scaled_model_radius(&mut self, actor: ActorIndex) -> f32;

    /// `_sudeflect_entrypoint_1`: pushes what the mask selects out of a cylinder
    /// (`deflect::keep_out_of_cylinder`; bound `DeflectWorld`).
    fn keep_out_of_cylinder(
        &mut self,
        centre: &Vec3,
        y_max: f32,
        y_min: f32,
        radius: f32,
        mask: KeepOutMask,
    ) -> KeepOutMask;

    /// `func_801015D0`: the standard preparation of a draw (`model_draw::standard_pre_draw`; bound
    /// `DrawWorld`).
    fn standard_pre_draw(&mut self, actor: ActorIndex);

    /// `func_800DF744`: sets a part selector of the model (`ModelRenderWorld::set_part_selector`).
    fn set_part_selector(&mut self, part: i32, value: i32);
}

/// The panel's entry for the registry.
pub fn entry<W: BobPanelServices>() -> KindEntry<W> {
    KindEntry {
        data: kind_data(OVERLAY, DESCRIPTOR),
        info: info::<W>,
    }
}

/// The kinds of this module with their actor ids.
pub fn bob_panel_kinds<W: BobPanelServices>() -> Vec<(ActorId, KindEntry<W>)> {
    vec![(BOB_PANEL, entry::<W>())]
}

/// The panel's descriptor: the hooks of this module.
#[doc(alias = "chbobpanel_entrypoint_0")]
pub fn info<W: BobPanelServices>() -> ActorInfo<W> {
    ActorInfo {
        first_update: Some(first_update::<W> as ActorHook<W>),
        on_message: Some(on_message::<W> as MessageHook<W>),
        ..ActorInfo::default()
    }
}

/// The first update: the players, the camera, the eggs and the projectiles are kept out of the
/// cylinder of the panel's model height and
/// radius.
#[doc(alias = "func_80800000_chbobpanel")]
pub fn first_update<W: BobPanelServices>(world: &mut W, actor: ActorIndex) {
    let height = world.scaled_model_height(actor);
    let radius = world.scaled_model_radius(actor);
    let position = world.actors().get(actor).position;
    world.keep_out_of_cylinder(&position, height, 0.0, radius, KEPT_OUT);
}

/// The messages: the draw's preparation shows the three parts and answers 1; the others answer 0.
#[doc(alias = "func_8080004C_chbobpanel")]
pub fn on_message<W: BobPanelServices>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    _argument: i32,
) -> i32 {
    if message != Message::PRE_DRAW {
        return 0;
    }
    world.standard_pre_draw(actor);
    for (part, value) in PARTS {
        world.set_part_selector(part, value);
    }
    1
}
