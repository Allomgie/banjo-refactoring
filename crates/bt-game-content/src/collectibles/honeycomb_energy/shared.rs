//! What the honeycomb energy kinds ask of the rest of the game.
//!
//! One narrow trait, [`HoneyServices`] (rule 19, 19a): one method per original callee that leaves the content and
//! whose port item is not bound by `ActorWorld`. Each method's doc names the original function, the port item it
//! stands for and its bound; `bt_game` forwards the methods to those items.
//!
//! The kinds reach the actor's own fields, the flag views, `Actor::set_active`, the kit's fade accessors, the
//! scalar `remap_clamped`, the vector helper `add_assign_direction`, `kit::find::actors_of_ids` and the services of
//! [`PickupKindsServices`] (the first-time text, the talk, the tracks, the sparkle, the quick sound, the timer, the
//! random draws, the progress flags) directly.

use bt_core::math::vec3::Vec3;
use bt_game_core::actors::framework::animation::shared::SharedAnimation;
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::world::{AssetRef, SoundScriptRef};
use bt_game_core::world::manager::LevelId;
use bt_render::gfx::display_list::DisplayList;

use crate::collectibles::pickups::shared::PickupKindsServices;

/// What the honeycomb energy kinds ask of the game, one method per original callee that the oracle replaces by a
/// stub (R-reach).
pub trait HoneyServices: PickupKindsServices {
    /// `func_8001211C`: the frames counted so far (`FrameCounter::frames`; bound `EngineWorld`).
    fn frame_count(&mut self) -> i32;
    /// `D_8012762C`: the level the game is in (`ManagerWorld::current_level`; state, not a call).
    fn current_level(&mut self) -> LevelId;
    /// `func_800DC128`: an integer from the first bound up to, not including, the second (`Rng::next_int_in`; bound
    /// `EngineWorld`).
    fn next_int_in(&mut self, low: i32, high: i32) -> i32;
    /// `_subaddieDll_entrypoint_4`: resets the actor's activity radius, to the whole map with `everywhere`
    /// (`kit::util::reset_activity_radius`; D-W5-52: the original reads the kind's descriptor through the actor's kind
    /// pointer, which the narrow case cannot hold).
    fn reset_activity_radius(&mut self, actor: ActorIndex, everywhere: bool);
    /// `func_8008FC50`: refills the main player's health (`main_player_gain_health`; bound `PartyWorld + PlayerWorld`).
    fn refill_health(&mut self);
    /// `func_8008FC00`: the health the main player shows (`main_player_health`; bound `PartyWorld + VitalsWorld`).
    fn shown_health(&mut self) -> i32;
    /// `func_8008FC28`: the main player's largest health (`main_player_max_health`; bound `PartyWorld + VitalsWorld`).
    fn max_health(&mut self) -> i32;
    /// `func_8008FC70`: sets the health the main player shows (`set_main_player_health`; bound `PartyWorld +
    /// VitalsWorld`).
    fn set_shown_health(&mut self, health: i32);
    /// `func_8008FBE0`: shows the health display for this frame (`show_health_display`; bound `UiWorld`).
    fn show_health_display(&mut self, show: bool);
    /// `func_80090708`: locks or frees the main player's controls (`set_main_player_control_lock`; bound `PartyWorld +
    /// PlayerWorld`).
    fn set_main_control_lock(&mut self, lock: i32);
    /// `func_80090080`: whether the main player's skip button is taken (`main_player_take_talk_button`; bound
    /// `PlayersState`).
    fn skip_allowed(&mut self) -> bool;
    /// `func_80016B30`: how many frames a button of a pad has been held (`Controller::hold_frames`; bound
    /// `InputWorld`).
    fn hold_frames(&mut self, pad: i32, button: i32) -> i32;
    /// `func_800CE8D8`: starts the HUD timer of a slot with a time and a display mode (`timers::start_timer`; bound
    /// `TimerState`).
    fn start_timer(&mut self, slot: i32, time: f32, display: i32);
    /// `func_800CE88C`: enables or stops the HUD timer of a slot (`timers::enable_timer`; bound `TimerState`).
    fn enable_timer(&mut self, slot: i32, enable: bool);
    /// `func_800CEAD0`: whether the HUD timer of a slot has run out (`timers::timer_expired`; bound `TimerState`).
    fn timer_expired(&mut self, slot: i32) -> bool;
    /// `func_800FA9F4`: sets the option of a HUD slot (`ui::set_slot_option`; bound `UiState + UiWorld`).
    fn set_hud_extra(&mut self, slot: i32, option: i32);
    /// `func_800C3FC0`: plays a sound with a pitch and a volume (`Sfx::play_with_pitch_and_volume`; bound
    /// `SoundWorld`).
    fn play_with_pitch_and_volume(&mut self, sound: i32, pitch: f32, volume: i32);
    /// `func_800C4B64`: sets the pitch the next sounds use (`Sfx::set_default_pitch`; bound `SoundWorld`).
    fn set_default_pitch(&mut self, pitch: f32);
    /// `func_8010CAC0`: whether a player is within a distance of a point (`PlayerSense::player_within`; bound
    /// `PlayerSenseWorld`).
    fn player_within(&mut self, centre: &Vec3, radius: u32) -> bool;
    /// `func_800EA068`: whether the map has an option (`manager::map_has`; bound `ManagerState + ManagerWorld`).
    fn map_has(&mut self, option: i32) -> bool;
    /// `_subaddieskeleton_entrypoint_0`: where a bone of the actor's model is, `None` for a model without the bone
    /// (`kit::skeleton::bone_position`; bound `ResourceWorld`).
    fn bone_position(&mut self, actor: ActorIndex, bone: i32) -> Option<Vec3>;
    /// `_subaddieaudioloop_entrypoint_4`: starts, keeps or stops the actor's loop sound at a position; whether it has
    /// one afterwards (`kit::audio::update_loop_sound`; bound `ActorWorld + SoundWorld`).
    fn update_loop_sound(
        &mut self,
        actor: ActorIndex,
        position: &Vec3,
        enable: bool,
        sound: SoundScriptRef,
    ) -> bool;
    /// `func_8010DC50`: one more actor uses a shared animation (`animation::shared::acquire_shared`; bound
    /// `AnimationWorld + EngineWorld + ModelRenderWorld + SharedAnimationTable`).
    fn acquire_shared(&mut self, animation: SharedAnimation);
    /// `func_8010DCB4`: one actor less uses a shared animation (`animation::shared::release_shared`; bound
    /// `AnimationWorld + EngineWorld + ModelRenderWorld`).
    fn release_shared(&mut self, animation: SharedAnimation);
    /// `func_8010DD20`: poses the actor's model with a shared animation (`animation::shared::apply_shared`; bound
    /// `DrawWorld + GfxWorld + SharedAnimationTable`).
    fn apply_shared(&mut self, actor: ActorIndex, animation: SharedAnimation, model: AssetRef);
    /// `func_800DF744`: sets a part selector of the model (`ModelSettings::set_part_selector`; bound
    /// `ModelRenderWorld`).
    fn set_part_selector(&mut self, part: i32, value: i32);
    /// `func_801018A4`: the draw of an actor whose kind sets itself up by message
    /// (`model_draw::draw_with_message_setup`; bound `DrawWorld + ManagerWorld`).
    fn draw_with_message_setup(&mut self, actor: ActorIndex, list: &mut DisplayList);
    /// `func_80105834`: moves an actor along its path (`bt_game_core::subsystems::paths::follower::follow_path`; bound
    /// `PathsEnv`).
    fn follow_path(&mut self, actor: ActorIndex);
}

/// An implementation of [`HoneyServices`] for a test world that never reaches the honey's services (the pickups'
/// registry test builds the family's kinds with it).
#[cfg(test)]
macro_rules! unreachable_honey_services {
    ($world:ty) => {
        const _: () = {
            use bt_core::math::vec3::Vec3;
            use bt_game_core::actors::framework::animation::shared::SharedAnimation;
            use bt_game_core::actors::framework::array::ActorIndex;
            use bt_game_core::actors::framework::world::{AssetRef, SoundScriptRef};
            use bt_game_core::world::manager::LevelId;
            use bt_render::gfx::display_list::DisplayList;

            impl $crate::collectibles::honeycomb_energy::shared::HoneyServices for $world {
                fn frame_count(&mut self) -> i32 {
                    unreachable!("the pickups' tests do not reach the honey's services")
                }
                fn current_level(&mut self) -> LevelId {
                    unreachable!("the pickups' tests do not reach the honey's services")
                }
                fn next_int_in(&mut self, _: i32, _: i32) -> i32 {
                    unreachable!("the pickups' tests do not reach the honey's services")
                }
                fn reset_activity_radius(&mut self, _: ActorIndex, _: bool) {
                    unreachable!("the pickups' tests do not reach the honey's services")
                }
                fn refill_health(&mut self) {
                    unreachable!("the pickups' tests do not reach the honey's services")
                }
                fn shown_health(&mut self) -> i32 {
                    unreachable!("the pickups' tests do not reach the honey's services")
                }
                fn max_health(&mut self) -> i32 {
                    unreachable!("the pickups' tests do not reach the honey's services")
                }
                fn set_shown_health(&mut self, _: i32) {
                    unreachable!("the pickups' tests do not reach the honey's services")
                }
                fn show_health_display(&mut self, _: bool) {
                    unreachable!("the pickups' tests do not reach the honey's services")
                }
                fn set_main_control_lock(&mut self, _: i32) {
                    unreachable!("the pickups' tests do not reach the honey's services")
                }
                fn skip_allowed(&mut self) -> bool {
                    unreachable!("the pickups' tests do not reach the honey's services")
                }
                fn hold_frames(&mut self, _: i32, _: i32) -> i32 {
                    unreachable!("the pickups' tests do not reach the honey's services")
                }
                fn start_timer(&mut self, _: i32, _: f32, _: i32) {
                    unreachable!("the pickups' tests do not reach the honey's services")
                }
                fn enable_timer(&mut self, _: i32, _: bool) {
                    unreachable!("the pickups' tests do not reach the honey's services")
                }
                fn timer_expired(&mut self, _: i32) -> bool {
                    unreachable!("the pickups' tests do not reach the honey's services")
                }
                fn set_hud_extra(&mut self, _: i32, _: i32) {
                    unreachable!("the pickups' tests do not reach the honey's services")
                }
                fn play_with_pitch_and_volume(&mut self, _: i32, _: f32, _: i32) {
                    unreachable!("the pickups' tests do not reach the honey's services")
                }
                fn set_default_pitch(&mut self, _: f32) {
                    unreachable!("the pickups' tests do not reach the honey's services")
                }
                fn player_within(&mut self, _: &Vec3, _: u32) -> bool {
                    unreachable!("the pickups' tests do not reach the honey's services")
                }
                fn map_has(&mut self, _: i32) -> bool {
                    unreachable!("the pickups' tests do not reach the honey's services")
                }
                fn bone_position(&mut self, _: ActorIndex, _: i32) -> Option<Vec3> {
                    unreachable!("the pickups' tests do not reach the honey's services")
                }
                fn update_loop_sound(
                    &mut self,
                    _: ActorIndex,
                    _: &Vec3,
                    _: bool,
                    _: SoundScriptRef,
                ) -> bool {
                    unreachable!("the pickups' tests do not reach the honey's services")
                }
                fn acquire_shared(&mut self, _: SharedAnimation) {
                    unreachable!("the pickups' tests do not reach the honey's services")
                }
                fn release_shared(&mut self, _: SharedAnimation) {
                    unreachable!("the pickups' tests do not reach the honey's services")
                }
                fn apply_shared(&mut self, _: ActorIndex, _: SharedAnimation, _: AssetRef) {
                    unreachable!("the pickups' tests do not reach the honey's services")
                }
                fn set_part_selector(&mut self, _: i32, _: i32) {
                    unreachable!("the pickups' tests do not reach the honey's services")
                }
                fn draw_with_message_setup(&mut self, _: ActorIndex, _: &mut DisplayList) {
                    unreachable!("the pickups' tests do not reach the honey's services")
                }
                fn follow_path(&mut self, _: ActorIndex) {
                    unreachable!("the pickups' tests do not reach the honey's services")
                }
            }
        };
    };
}
#[cfg(test)]
pub(crate) use unreachable_honey_services;
