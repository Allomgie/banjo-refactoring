//! The Stop 'n' Swop items: the ice key (`overlays/ch/icekey.c`, overlay `chicekey`), the eggs
//! (`overlays/ch/secreteggs.c`, overlay `chsecreteggs`) and the cart that carries them (`overlays/ch/bkcart.c`,
//! overlay `chbkcart`), 11 functions. The modules are [`ice_key`], [`eggs`] and [`bk_cart`]; their services are
//! [`StopNSwopServices`].

use crate::collectibles::glowbo::shared::GlowboServices;
use bt_core::math::vec3::Vec3;
use bt_game_core::actors::framework::KindEntry;
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::kind::ActorId;
use bt_game_core::actors::framework::markers::MarkerId;
use bt_game_core::actors::player::{InterruptId, PlayerSlot};
use bt_render::particles::manager::EmitterId;

pub mod bk_cart;
pub mod eggs;
pub mod ice_key;

/// The kinds of the three overlays with the actor id each is registered under.
pub fn stop_n_swop_kinds<W: StopNSwopServices>() -> Vec<(ActorId, KindEntry<W>)> {
    vec![
        (ice_key::ICE_KEY, ice_key::ice_key_entry()),
        (eggs::EGG, eggs::egg_entry()),
        (bk_cart::BK_CART, bk_cart::bk_cart_entry()),
    ]
}

/// What the Stop 'n' Swop kinds ask of the game, beside [`GlowboServices`].
pub trait StopNSwopServices: GlowboServices {
    /// `func_800B53A4`: a new emitter of a capacity (`EmitterManager::add`; bound `ParticleWorld`).
    fn new_emitter(&mut self, capacity: i32) -> EmitterId;
    /// `func_800BA3FC`: sets the asset an emitter's particles show (`Emitter::set_asset`; bound `ParticleWorld`).
    fn set_emitter_asset(&mut self, emitter: EmitterId, asset: u16);
    /// `_plsu_entrypoint_3`: the stable player that stands on a marker, `PlayerSlot::NONE` for none
    /// (`PartyWorld::player_standing_on`; bound `PartyWorld`).
    fn player_standing_on(&mut self, marker: MarkerId) -> PlayerSlot;
    /// `func_800F7BC8`: sends an interrupt to a player with a marker set (`requests::send_interrupt_from`; bound
    /// `SendBounds`).
    fn send_interrupt_from(
        &mut self,
        player: PlayerSlot,
        interrupt: InterruptId,
        marker: Option<MarkerId>,
    );
    /// `func_800F7700`: pushes a player from a point; whether the state accepted it (`requests::push_from_point`;
    /// bound `SendBounds`).
    fn push_from_point(&mut self, player: PlayerSlot, kind: i32, point: &Vec3) -> bool;
    /// `func_80101DDC`: whether the actor's animation has stopped (`playback::is_stopped`; bound
    /// `AnimationWorld`).
    fn animation_stopped(&mut self, actor: ActorIndex) -> bool;
    /// `func_801015D0`: the standard preparation of a draw (`model_draw::standard_pre_draw`; bound `DrawWorld`).
    fn standard_pre_draw(&mut self, actor: ActorIndex);
    /// `func_800DF744`: sets a part selector of the model (`ModelSettings::set_part_selector`; bound
    /// `ModelRenderWorld`).
    fn set_part_selector(&mut self, index: i32, value: i32);
    /// `func_800D1A04`: how many of an item the player has (`Inventory::count`; reached through the collectibles'
    /// state, not `ActorWorld`).
    fn item_count(&mut self, item: i32) -> i32;
    /// `func_8010CEAC`: turns the actor to the player or the camera (`player_sense::turn_yaw_to_player_or_camera`;
    /// bound `ActorWorld + PlayerWorld + ViewWorld + EngineWorld`).
    fn turn_yaw_to_player_or_camera(&mut self, actor: ActorIndex);
    /// `_chbounce_entrypoint_3`: sets the yaw of the next thrown object (`BounceSpawner::set_yaw`; bound
    /// `PhysicsState`).
    fn set_bounce_yaw(&mut self, yaw: f32);
    /// `_chbounce_entrypoint_5`: throws the objects of a bounce row from an actor; the first object
    /// (`bounce::start_bounce`; bound `BounceEnv`).
    fn start_bounce(&mut self, row: usize, actor: ActorIndex) -> Option<ActorIndex>;
    /// `_chbounce_entrypoint_7`: throws the objects of a bounce row at a position as an actor id; the actor
    /// (`bounce::spawn_bounce_as`; bound `BounceEnv`).
    fn spawn_bounce_as(
        &mut self,
        row: usize,
        position: &Vec3,
        actor_id: ActorId,
    ) -> Option<ActorIndex>;
    /// `_gcdialogcamera_entrypoint_4`: sets the position of the dialog camera's first participant
    /// (`camera::set_shot_position`; bound `DialogCameraBounds`).
    fn set_shot_position(&mut self, position: &Vec3);
    /// `_gcdialogcamera_entrypoint_3`: sets the box of the dialog camera's first participant from a framing scaled
    /// (`camera::set_shot_scaled`; bound `DialogCameraBounds`).
    fn set_shot_scaled(&mut self, framing: &[f32; 4], scale: f32);
}

/// The part of a list of animation times before its -1.0 terminator.
pub(crate) fn before_terminator(times: &[f32]) -> &[f32] {
    let end = times
        .iter()
        .position(|&time| time == -1.0)
        .unwrap_or(times.len());
    &times[..end]
}

/// An implementation of [`StopNSwopServices`] for a test world that never reaches it (the pickups' registry test
/// builds the family's kinds with it).
#[cfg(test)]
macro_rules! unreachable_stop_n_swop_services {
    ($world:ty) => {
        const _: () = {
            use bt_core::math::vec3::Vec3;
            use bt_game_core::actors::framework::array::ActorIndex;
            use bt_game_core::actors::framework::kind::ActorId;
            use bt_game_core::actors::framework::markers::MarkerId;
            use bt_game_core::actors::player::{InterruptId, PlayerSlot};
            use bt_render::particles::manager::EmitterId;

            impl $crate::collectibles::stop_n_swop::StopNSwopServices for $world {
                fn new_emitter(&mut self, _: i32) -> EmitterId {
                    unreachable!("the pickups' tests do not reach the Stop 'n' Swop services")
                }
                fn set_emitter_asset(&mut self, _: EmitterId, _: u16) {
                    unreachable!("the pickups' tests do not reach the Stop 'n' Swop services")
                }
                fn player_standing_on(&mut self, _: MarkerId) -> PlayerSlot {
                    unreachable!("the pickups' tests do not reach the Stop 'n' Swop services")
                }
                fn send_interrupt_from(
                    &mut self,
                    _: PlayerSlot,
                    _: InterruptId,
                    _: Option<MarkerId>,
                ) {
                    unreachable!("the pickups' tests do not reach the Stop 'n' Swop services")
                }
                fn push_from_point(&mut self, _: PlayerSlot, _: i32, _: &Vec3) -> bool {
                    unreachable!("the pickups' tests do not reach the Stop 'n' Swop services")
                }
                fn animation_stopped(&mut self, _: ActorIndex) -> bool {
                    unreachable!("the pickups' tests do not reach the Stop 'n' Swop services")
                }
                fn standard_pre_draw(&mut self, _: ActorIndex) {
                    unreachable!("the pickups' tests do not reach the Stop 'n' Swop services")
                }
                fn set_part_selector(&mut self, _: i32, _: i32) {
                    unreachable!("the pickups' tests do not reach the Stop 'n' Swop services")
                }
                fn item_count(&mut self, _: i32) -> i32 {
                    unreachable!("the pickups' tests do not reach the Stop 'n' Swop services")
                }
                fn turn_yaw_to_player_or_camera(&mut self, _: ActorIndex) {
                    unreachable!("the pickups' tests do not reach the Stop 'n' Swop services")
                }
                fn set_bounce_yaw(&mut self, _: f32) {
                    unreachable!("the pickups' tests do not reach the Stop 'n' Swop services")
                }
                fn start_bounce(&mut self, _: usize, _: ActorIndex) -> Option<ActorIndex> {
                    unreachable!("the pickups' tests do not reach the Stop 'n' Swop services")
                }
                fn spawn_bounce_as(
                    &mut self,
                    _: usize,
                    _: &Vec3,
                    _: ActorId,
                ) -> Option<ActorIndex> {
                    unreachable!("the pickups' tests do not reach the Stop 'n' Swop services")
                }
                fn set_shot_position(&mut self, _: &Vec3) {
                    unreachable!("the pickups' tests do not reach the Stop 'n' Swop services")
                }
                fn set_shot_scaled(&mut self, _: &[f32; 4], _: f32) {
                    unreachable!("the pickups' tests do not reach the Stop 'n' Swop services")
                }
            }
        };
    };
}
#[cfg(test)]
pub(crate) use unreachable_stop_n_swop_services;

/// The recording world of the Stop 'n' Swop kinds' tests: the Glowbo's tests' world with the family's services.
#[cfg(test)]
mod test_world {
    use bt_core::math::vec3::Vec3;
    use bt_game_core::actors::framework::Actor;
    use bt_game_core::actors::framework::array::ActorIndex;
    use bt_game_core::actors::framework::kind::{ActorId, KindRef};
    use bt_game_core::actors::framework::markers::MarkerId;
    use bt_game_core::actors::player::{InterruptId, PlayerSlot};
    use bt_render::particles::manager::EmitterId;

    use super::StopNSwopServices;
    use crate::collectibles::glowbo::tests::World;

    impl StopNSwopServices for World {
        fn new_emitter(&mut self, capacity: i32) -> EmitterId {
            self.log(format!("new_emitter {capacity}"));
            EmitterId(3)
        }
        fn set_emitter_asset(&mut self, emitter: EmitterId, asset: u16) {
            self.log(format!("set_emitter_asset {} {asset:#x}", emitter.0));
        }
        fn player_standing_on(&mut self, marker: MarkerId) -> PlayerSlot {
            self.log(format!("player_standing_on {}", marker.0));
            if self.nobody_stands {
                PlayerSlot::NONE
            } else {
                PlayerSlot(0)
            }
        }
        fn send_interrupt_from(
            &mut self,
            player: PlayerSlot,
            interrupt: InterruptId,
            marker: Option<MarkerId>,
        ) {
            self.log(format!(
                "send_interrupt_from {} {:#x} {}",
                player.0,
                interrupt.0,
                marker.map_or(-1, |marker| i32::from(marker.0))
            ));
        }
        fn push_from_point(&mut self, player: PlayerSlot, kind: i32, point: &Vec3) -> bool {
            self.log(format!("push_from_point {} {kind} {}", player.0, point.x));
            true
        }
        fn animation_stopped(&mut self, _: ActorIndex) -> bool {
            self.log("animation_stopped".into());
            self.stopped
        }
        fn standard_pre_draw(&mut self, _: ActorIndex) {
            self.log("standard_pre_draw".into());
        }
        fn set_part_selector(&mut self, index: i32, value: i32) {
            self.log(format!("set_part_selector {index} {value}"));
        }
        fn item_count(&mut self, item: i32) -> i32 {
            self.log(format!("item_count {item:#x}"));
            0
        }
        fn turn_yaw_to_player_or_camera(&mut self, _: ActorIndex) {
            self.log("turn_yaw_to_player_or_camera".into());
        }
        fn set_bounce_yaw(&mut self, yaw: f32) {
            self.log(format!("set_bounce_yaw {yaw}"));
        }
        fn start_bounce(&mut self, row: usize, _: ActorIndex) -> Option<ActorIndex> {
            self.log(format!("start_bounce {row}"));
            Some(ActorIndex(0))
        }
        fn spawn_bounce_as(
            &mut self,
            row: usize,
            _: &Vec3,
            actor_id: ActorId,
        ) -> Option<ActorIndex> {
            self.log(format!("spawn_bounce_as {row} {:#x}", actor_id.0));
            Some(ActorIndex(0))
        }
        fn set_shot_position(&mut self, position: &Vec3) {
            self.log(format!("set_shot_position {}", position.x));
        }
        fn set_shot_scaled(&mut self, framing: &[f32; 4], scale: f32) {
            self.log(format!("set_shot_scaled {framing:?} {scale}"));
        }
    }

    /// An actor of a kind at (10, 0, 0) with a marker.
    pub(crate) fn actor_of(id: ActorId) -> Actor {
        let mut actor = Actor {
            marker: Some(MarkerId(0)),
            position: Vec3::new(10.0, 0.0, 0.0),
            kind: Some(KindRef(0)),
            ..Actor::default()
        };
        actor.ids.set_actor_id(id);
        actor
    }
}
