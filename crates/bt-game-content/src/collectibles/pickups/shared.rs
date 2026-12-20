//! What the simple collectibles (the doubloon, the big top ticket, the Cheato page, the empty
//! honeycomb, the invisibility pot, the bean seed) and the thrown pickups ask of the rest of the game.
//!
//! One narrow trait, [`PickupKindsServices`]: one method per original callee that leaves the content and
//! is not reached directly (5-0 §3.5, amendment 2026-12-20). Each method's doc names the original function
//! and the port item it stands for; `bt_game` forwards the methods to those items. The collection's steps
//! ([`CollectServices`]) are the helper's own callees and stay in the helper.
//!
//! The kinds reach the actor's own fields, the flag views, `Actor::set_active` and `Actor::start_fade_in`
//! directly, as free functions over the actor, and `bt_core`'s vector and angle functions.

use bt_core::math::vec3::Vec3;
use bt_game_core::actors::framework::animation::playback::AnimationIndex;
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::world::SoundScriptRef;
use bt_game_core::actors::framework::{ActorInfo, KindDataRef, KindEntry, OverlayRef};
use bt_game_core::actors::player::{InterruptId, PlayerSlot, TransformationId};
use bt_game_core::subsystems::progress::GameFlag;
use bt_game_core::world::manager::MapId;
use bt_render::gfx::display_list::DisplayList;

use super::collect::CollectServices;
use crate::state::ContentWorld;

/// What the simple collectibles and the thrown pickups ask of the game, one method per original callee
/// that the oracle replaces by a stub (R-reach). `bt_game` forwards them to the owners' functions.
pub trait PickupKindsServices: CollectServices + ContentWorld {
    /// `func_800D8FF8`: the time of the last frame in seconds (`bt_core::time::FrameTime::delta`).
    fn frame_delta(&mut self) -> f32;
    /// `func_800F54E4`: the main player's slot.
    fn main_player(&mut self) -> PlayerSlot;
    /// `func_800DA298`: whether a game flag is set (`ProgressWorld`'s flag read).
    fn flag_is_set(&mut self, flag: GameFlag) -> bool;
    /// `func_80101FDC`: starts the animation (the kind state) of an actor (`play_animation`).
    fn start_state(&mut self, actor: ActorIndex, state: AnimationIndex);
    /// `func_80101870`: the standard draw of an actor
    /// (`bt_game_core::actors::framework::model_draw::set_standard_draw`). The original's draw hooks pass
    /// their arguments through.
    fn set_standard_draw(&mut self, actor: ActorIndex, list: &mut DisplayList);
    /// `func_800E3980`: where the camera is (`ViewWorld::camera_position`).
    fn camera_position(&mut self) -> Vec3;
    /// `func_800DC0C0`: a float in 0 to 1 from the primary stream (`Rng::next_unit`).
    fn next_unit(&mut self) -> f32;
    /// `func_800DC178`: a float between two bounds from the primary stream (`Rng::next_float_in`).
    fn next_float_in(&mut self, low: f32, high: f32) -> f32;
    /// `func_800DC298`: true with a probability, from the primary stream (`Rng::chance`).
    fn chance(&mut self, probability: f32) -> bool;
    /// `_fxtwinkle_entrypoint_1`: one twinkle of a sprite
    /// (`subsystems::effects::sparkle::spawn_twinkle`).
    fn spawn_twinkle(&mut self, position: &Vec3, sprite: i32);
    /// `_fxtwinkle_entrypoint_0`: one twinkle of the gold sparkle's sprite
    /// (`subsystems::effects::sparkle::spawn_gold_twinkle`).
    fn spawn_gold_twinkle(&mut self, position: &Vec3);
    /// `func_80103DFC`: the centre of an actor's model in the world.
    fn model_centre(&mut self, actor: ActorIndex) -> Vec3;
    /// `func_800D9078`: counts a timer down by the frame's time; whether it ran out
    /// (`bt_core::time::FrameTime::step_timer`).
    fn step_timer(&mut self, timer: &mut f32) -> bool;
    /// `func_80101E4C`: the first of the animation times the actor's animation has passed
    /// (`actors::framework::animation::playback::first_passed`).
    fn first_passed(&mut self, actor: ActorIndex, times: &[f32]) -> Option<usize>;
    /// `func_8010A6B0`: whether the player sees the actor's centre
    /// (`subsystems::collision::area::player_sees_actor`).
    fn player_sees_actor(&mut self, actor: ActorIndex, player: PlayerSlot) -> bool;
    /// `func_800F4B4C`: whether the player's state lacks the trait 0x200000
    /// (`PlayerWorld::state_lacks_trait_200000`).
    fn state_lacks_trait_200000(&mut self, player: PlayerSlot) -> bool;
    /// `func_800F5410`: the player's transformation (`CommonState::transformation`).
    fn player_form(&mut self, player: PlayerSlot) -> TransformationId;
    /// `func_800F82D4`: locks or frees the player's controls (`PlayerWorld::set_control_lock`).
    fn set_control_lock(&mut self, player: PlayerSlot, lock: i32);
    /// `func_800F7C0C`: sends the player an interrupt with a value
    /// (`StateMachineWorld::send_interrupt_with_value`).
    fn send_interrupt_with_value(&mut self, player: PlayerSlot, interrupt: InterruptId, value: f32);
    /// `func_800D035C`: how many items of a category are collected (`CollectiblesWorld::collected_count`).
    fn collected_count(&mut self, category: i32) -> i32;
    /// `func_800DA9E4`: sets or clears a progress flag and returns what it was
    /// (`subsystems::progress::replace_progress_flag`).
    fn replace_progress_flag(&mut self, flag: GameFlag, on: bool) -> bool;
    /// `_glcutDll_entrypoint_6`: starts a cutscene of a map
    /// (`subsystems::cutscene::director::start_cutscene`).
    fn start_cutscene(&mut self, map: MapId, cutscene: i32);
    /// `func_800C4AF0`: runs a sound script on a new source, at a position
    /// (`SoundWorld::play_sound_script`).
    fn play_sound_script(&mut self, position: Option<&Vec3>, script: Option<SoundScriptRef>);
    /// `func_800C4140`: plays a packed sound at a position, muffled underwater
    /// (`SoundWorld::play_packed_positional_sound`); `packed_distances` holds the near distance in its low
    /// 16 bits and the far one in its high 16.
    fn play_packed_positional_sound(
        &mut self,
        packed_sound: i32,
        position: &Vec3,
        packed_distances: i32,
    );
}

/// Where the overlays are loaded: the descriptors' offsets count from it.
const OVERLAY_BASE: u32 = 0x8080_0000;

/// The registry's entry of a kind: the overlay's index in `overlays.us.toml` and the address of the
/// descriptor's symbol (D-W5-42), and the kind's hooks.
pub(crate) const fn kind_entry<W>(
    overlay: u16,
    descriptor: u32,
    info: fn() -> ActorInfo<W>,
) -> KindEntry<W> {
    KindEntry {
        data: KindDataRef {
            overlay: OverlayRef(overlay),
            offset: descriptor - OVERLAY_BASE,
        },
        info,
    }
}
