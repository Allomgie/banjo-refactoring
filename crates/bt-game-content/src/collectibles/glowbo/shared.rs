//! What the Glowbo's kinds, the egg, the ice key and the cart ask of the rest of the game.
//!
//! Two narrow traits (rule 19, 19a): [`RouteServices`], the route kit's steps that the Glowbo and the cart share,
//! and [`GlowboServices`], the rest of what the Glowbo asks, beside the services the Jinjo (and with it the
//! jiggy, the pickups and the lights) already have. Each method's doc names the original function, the port item
//! it stands for and that item's bound; `bt_game` forwards the methods to those items. What the kinds reach with
//! `ActorWorld` alone (the spawn at a point, the actor's fade, the player sense's place, the maths of `bt_core`)
//! they call directly.

use bt_core::math::vec3::{ShortVec3, Vec3};
use bt_game_core::actors::framework::animation::playback::SpeedDuration;
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::deferred::DeferredHook;
use bt_game_core::actors::framework::kit::route::{
    Headings, SteerBlock, SteerOptions, SteerResult,
};
use bt_game_core::actors::framework::kit::section::SectionOptions;
use bt_game_core::actors::player::PlayerSlot;
use bt_game_core::subsystems::cutscene::DelayedSound;
use bt_game_core::subsystems::physics::steps::{Motion, MoveResult, MoveSteps};

use crate::collectibles::jinjo::shared::JinjoServices;
use crate::kind::KindState;

/// The route kit's block of a kind that walks a route: the steering result (the Glowbo's block 1, the cart's
/// block 0).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RouteBlock(pub SteerResult);

impl KindState for RouteBlock {}

/// What a kind that walks a route asks of the game: the route kit's steps.
pub trait RouteServices: JinjoServices {
    /// `_subaddierouteDll_entrypoint_1`: makes sure the actor's territory group has a route graph and counts the
    /// actor as a user (`kit::route::acquire_route`; bound `ActorWorld + SpatialWorld`).
    fn acquire_route(&mut self, actor: ActorIndex);
    /// `_subaddierouteDll_entrypoint_4`: whether this frame is one of the four the actor's marker number picks
    /// (`kit::route::is_turn_frame`; bound `ActorWorld + EngineWorld`).
    fn is_turn_frame(&mut self, actor: ActorIndex) -> bool;
    /// `_subaddierouteDll_entrypoint_5`: turns the actor after a steering step (`kit::route::turn_after_step`;
    /// bound `ActorWorld + EngineWorld`).
    fn turn_after_step(
        &mut self,
        actor: ActorIndex,
        obstacle: &ShortVec3,
        block: SteerBlock,
        limit: f32,
        speed: f32,
        acceleration: f32,
    );
    /// `_subaddierouteDll_entrypoint_6`: turns the actor to a random yaw unless the last step was blocked; whether
    /// it turned (`kit::route::turn_randomly_unless_blocked`; bound `ActorWorld + EngineWorld`).
    fn turn_randomly_unless_blocked(
        &mut self,
        actor: ActorIndex,
        block: SteerBlock,
        mask: u32,
        chance: f32,
        min_offset: i32,
        max_offset: i32,
    ) -> bool;
    /// `_subaddierouteDll_entrypoint_7`: steers the actor, the wanted heading first; whether a heading passed
    /// (`kit::route::steer`; bound `SteerWorld`).
    fn steer(
        &mut self,
        actor: ActorIndex,
        result: &mut SteerResult,
        headings: Headings,
        distance: f32,
        options: SteerOptions,
        anchor: Option<&Vec3>,
    ) -> bool;
}

/// What the Glowbo's kinds ask of the game, beside [`RouteServices`] and the Jinjo's services (the frame time, the
/// random numbers, the flags, the collection's steps, the lights, the animation's time, the current map).
pub trait GlowboServices: RouteServices {
    /// `_subaddieDll_entrypoint_1`: gives the actor the territory its place lies in; whether the actor has one
    /// (`kit::util::assign_territory_here`; bound `ActorWorld + SpatialWorld`).
    fn assign_territory_here(&mut self, actor: ActorIndex) -> bool;
    /// `_subaddiesect_entrypoint_1`: the map section whose box holds the actor's position, -1 for none
    /// (`kit::section::section_of`; bound `ActorWorld + SpatialWorld`).
    fn section_of(&mut self, actor: ActorIndex) -> i32;
    /// `_subaddiesect_entrypoint_0`: follows a map section with the options; whether it is loaded
    /// (`kit::section::follow_section`; bound `ResourceWorld + SpatialWorld`).
    fn follow_section(&mut self, actor: ActorIndex, section: i32, options: SectionOptions) -> bool;
    /// `func_80090128`: whether the main player is present, as the word (`main_player_present`; bound
    /// `PlayersState`).
    fn main_player_present(&mut self) -> i32;
    /// `func_8010C500`: whether the player is in the actor's territory (`player_sense::player_in_territory`;
    /// bound `ActorWorld + SpatialWorld`).
    fn player_in_territory(&mut self, actor: ActorIndex) -> bool;
    /// `func_8010CD50`: the yaw from the actor to a player (`player_sense::yaw_to_player_of`; bound
    /// `ActorWorld + PlayerWorld`).
    fn yaw_to_player_of(&mut self, actor: ActorIndex, player: PlayerSlot) -> f32;
    /// `func_8010B990`: moves the actor by the steps of the word (`steps::move_actor`; bound `StepsEnv`).
    fn move_actor(
        &mut self,
        actor: ActorIndex,
        motion: &mut Motion,
        steps: MoveSteps,
    ) -> MoveResult;
    /// `func_8010C3A8`: moves the actor with the motion's speed scaled (`steps::move_actor_scaled`; bound
    /// `StepsEnv`).
    fn move_actor_scaled(
        &mut self,
        actor: ActorIndex,
        motion: &mut Motion,
        steps: MoveSteps,
        speed_scale: f32,
    ) -> MoveResult;
    /// `func_801026CC`: sets the duration of the actor's animation from a speed
    /// (`playback::set_duration_by_speed`; bound `AnimationWorld + CheatWorld`).
    fn set_duration_by_speed(&mut self, actor: ActorIndex, duration: SpeedDuration, speed: f32);
    /// `func_800C9C70`: plays a sound at a position after a delay (`cutscene::play_positional_sound_later`; bound
    /// `EngineWorld + SoundWorld`).
    fn play_positional_sound_later(&mut self, delay: f32, sound: DelayedSound);
    /// `func_800DF5D8`: sets the environment colour and its alpha (`ModelSettings::set_env_color`; bound
    /// `ModelRenderWorld`).
    fn set_env_colour(&mut self, red: u32, green: u32, blue: u32, alpha: i32);
    /// `_chbaddiesetup_entrypoint_0`: queues a deferred call of a hook without words
    /// (`DeferredCalls::push`; bound `DeferredWorld`).
    fn push_deferred(&mut self, hook: DeferredHook<Self>);
}

/// An implementation of [`RouteServices`] and [`GlowboServices`] for a test world that never reaches them (the
/// pickups' registry test builds the family's kinds with it).
#[cfg(test)]
macro_rules! unreachable_glowbo_services {
    ($world:ty) => {
        const _: () = {
            use bt_core::math::vec3::{ShortVec3, Vec3};
            use bt_game_core::actors::framework::animation::playback::SpeedDuration;
            use bt_game_core::actors::framework::array::ActorIndex;
            use bt_game_core::actors::framework::deferred::DeferredHook;
            use bt_game_core::actors::framework::kit::route::{
                Headings, SteerBlock, SteerOptions, SteerResult,
            };
            use bt_game_core::actors::framework::kit::section::SectionOptions;
            use bt_game_core::actors::player::PlayerSlot;
            use bt_game_core::subsystems::cutscene::DelayedSound;
            use bt_game_core::subsystems::physics::steps::{Motion, MoveResult, MoveSteps};

            impl $crate::collectibles::glowbo::shared::RouteServices for $world {
                fn acquire_route(&mut self, _: ActorIndex) {
                    unreachable!("the pickups' tests do not reach the route services")
                }
                fn is_turn_frame(&mut self, _: ActorIndex) -> bool {
                    unreachable!("the pickups' tests do not reach the route services")
                }
                fn turn_after_step(
                    &mut self,
                    _: ActorIndex,
                    _: &ShortVec3,
                    _: SteerBlock,
                    _: f32,
                    _: f32,
                    _: f32,
                ) {
                    unreachable!("the pickups' tests do not reach the route services")
                }
                fn turn_randomly_unless_blocked(
                    &mut self,
                    _: ActorIndex,
                    _: SteerBlock,
                    _: u32,
                    _: f32,
                    _: i32,
                    _: i32,
                ) -> bool {
                    unreachable!("the pickups' tests do not reach the route services")
                }
                fn steer(
                    &mut self,
                    _: ActorIndex,
                    _: &mut SteerResult,
                    _: Headings,
                    _: f32,
                    _: SteerOptions,
                    _: Option<&Vec3>,
                ) -> bool {
                    unreachable!("the pickups' tests do not reach the route services")
                }
            }

            impl $crate::collectibles::glowbo::shared::GlowboServices for $world {
                fn assign_territory_here(&mut self, _: ActorIndex) -> bool {
                    unreachable!("the pickups' tests do not reach the Glowbo's services")
                }
                fn section_of(&mut self, _: ActorIndex) -> i32 {
                    unreachable!("the pickups' tests do not reach the Glowbo's services")
                }
                fn follow_section(&mut self, _: ActorIndex, _: i32, _: SectionOptions) -> bool {
                    unreachable!("the pickups' tests do not reach the Glowbo's services")
                }
                fn main_player_present(&mut self) -> i32 {
                    unreachable!("the pickups' tests do not reach the Glowbo's services")
                }
                fn player_in_territory(&mut self, _: ActorIndex) -> bool {
                    unreachable!("the pickups' tests do not reach the Glowbo's services")
                }
                fn yaw_to_player_of(&mut self, _: ActorIndex, _: PlayerSlot) -> f32 {
                    unreachable!("the pickups' tests do not reach the Glowbo's services")
                }
                fn move_actor(
                    &mut self,
                    _: ActorIndex,
                    _: &mut Motion,
                    _: MoveSteps,
                ) -> MoveResult {
                    unreachable!("the pickups' tests do not reach the Glowbo's services")
                }
                fn move_actor_scaled(
                    &mut self,
                    _: ActorIndex,
                    _: &mut Motion,
                    _: MoveSteps,
                    _: f32,
                ) -> MoveResult {
                    unreachable!("the pickups' tests do not reach the Glowbo's services")
                }
                fn set_duration_by_speed(&mut self, _: ActorIndex, _: SpeedDuration, _: f32) {
                    unreachable!("the pickups' tests do not reach the Glowbo's services")
                }
                fn play_positional_sound_later(&mut self, _: f32, _: DelayedSound) {
                    unreachable!("the pickups' tests do not reach the Glowbo's services")
                }
                fn set_env_colour(&mut self, _: u32, _: u32, _: u32, _: i32) {
                    unreachable!("the pickups' tests do not reach the Glowbo's services")
                }
                fn push_deferred(&mut self, _: DeferredHook<Self>) {
                    unreachable!("the pickups' tests do not reach the Glowbo's services")
                }
            }
        };
    };
}
#[cfg(test)]
pub(crate) use unreachable_glowbo_services;
