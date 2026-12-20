//! What the jiggy's kinds and the dummy jiggy ask of the rest of the game, and the helpers they share.
//!
//! One narrow trait, [`JiggyServices`] (5-0 §3.5, amendment 2026-12-20, rule 19a): a method for each
//! original callee whose port item has a bound outside `ActorWorld` and the services below it. Each
//! method's doc names the original function, the port item it stands for and that item's bound.
//! `bt_game` forwards the methods to those items. What the kinds can reach with `ActorWorld` alone
//! (the spawns, the deletions, `reset_activity_radius`, the actor of a marker, the maths of `bt_core`
//! and the kit's `Hop`) they call directly.

use bt_core::math::vec3::{Vec3, add_assign_direction};
use bt_core::time::FrameTime;
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::markers::MarkerId;
use bt_game_core::actors::framework::props::node::NodePropRef;
use bt_game_core::actors::framework::world::ParticleScriptRef;
use bt_game_core::actors::player::{AnchorId, PlayerSlot};
use bt_game_core::collectibles::CollectibleRef;
use bt_game_core::subsystems::effects::lights::LightServices;
use bt_game_core::world::spatial::SurfaceFlags;
use bt_render::lighting::light_list::LightId;
use bt_render::particles::manager::EmitterId;

use crate::collectibles::pickups::shared::PickupKindsServices;

/// What the jiggy, its collect sequence, its dance double, its pieces and the dummy ask of the game, beside
/// [`PickupKindsServices`] (the frame time, the random numbers, the flags, the standard draw, the
/// twinkles, the collection's steps) and the point lights ([`LightServices`]).
pub trait JiggyServices: PickupKindsServices + LightServices {
    /// `func_800D0B68`: 1 if the registry's item is collected, 0 if not, -1 if it has no flag
    /// (`bt_game_core::collectibles::registry::collected_state`; bound `CollectibleServices`).
    fn collected_state(&mut self, item: CollectibleRef) -> i32;
    /// `func_800D05E4`: stores the marker of a movable jiggy's actor in its slot
    /// (`Collectibles::set_marker`; reached through `CollectiblesState`, not `ActorWorld`).
    fn set_jiggy_marker(&mut self, item: CollectibleRef, marker: Option<MarkerId>);
    /// `func_800D0778`: stores the position of a movable jiggy's slot (`Collectibles::set_position`;
    /// reached through `CollectiblesState`).
    fn set_jiggy_position(&mut self, item: CollectibleRef, position: &Vec3);
    /// `func_800CFA70`: the row of the light table an item has, `None` for -1
    /// (`CollectiblesData::light_row`; reached through `CollectiblesState`).
    fn light_row(&mut self, item: CollectibleRef) -> Option<u8>;
    /// `func_800CF9E4`: sets a light up from the row of its item
    /// (`bt_game_core::collectibles::registry::set_up_light`; bound `CollectibleServices`).
    fn set_up_light(&mut self, item: CollectibleRef, light: LightId);
    /// `func_80106790`: the actor of a marker (`Actors::of_marker`, which reads the vector of the actor array
    /// and the marker pool; a service because the oracle stubs the vector, as `PickupsServices::actor_of_marker` does).
    fn actor_of_marker(&mut self, marker: MarkerId) -> ActorIndex;
    /// `func_80100120`: runs the kind's first update of an actor, once
    /// (`bt_game_core::actors::framework::manager::run_first_update`; bound `ResourceWorld`).
    fn run_first_update(&mut self, actor: ActorIndex);
    /// `func_80108B04`: queues the message of the first deferred call for an actor
    /// (`bt_game_core::actors::framework::spawn::defer_message`; bound `DeferredWorld`).
    fn defer_message(&mut self, actor: ActorIndex, argument: u32);
    /// `_suautobaddies_entrypoint_3`: spawns the jiggies' auto-spawn actor
    /// (`bt_game_core::actors::framework::auto_spawn::spawn_all_jiggies_actor`; bound `SessionWorld +
    /// CutsceneWorld + CollectiblesWorld + DeferredWorld`).
    fn announce_jiggies(&mut self);
    /// `func_80105834`: moves an actor along its path
    /// (`bt_game_core::subsystems::paths::follower::follow_path`; bound `PathsEnv`).
    fn follow_path(&mut self, actor: ActorIndex);
    /// `func_800BEF00`: the first surface the segment `from` to `to` meets, but those `skip` names; `to`
    /// becomes the point of the hit (`bt_game_core::world::spatial::map_query::map_segment_hit`; bound
    /// `MapQueryWorld`). Whether there was a hit.
    fn map_segment_hit(
        &mut self,
        from: &Vec3,
        to: &mut Vec3,
        normal: &mut Vec3,
        skip: SurfaceFlags,
    ) -> bool;
    /// `func_800B5BE4`: the emitter of a slot (`ParticleWorld::slot_emitter`; bound `ParticleWorld`).
    fn slot_emitter(&mut self, slot: u32) -> EmitterId;
    /// `_fxgenlist_entrypoint_1`: the jiggy's generic particle script
    /// (`bt_game_core::subsystems::effects::generic_presets::jiggy_script`; bound `GenericPresets`).
    fn jiggy_script(&mut self) -> ParticleScriptRef;
    /// `func_800BABB8`: runs a particle script on an emitter (`ParticleWorld::run_particle_script`; bound
    /// `ParticleWorld`).
    fn run_particle_script(
        &mut self,
        emitter: EmitterId,
        position: Option<&Vec3>,
        point: Option<&Vec3>,
        scale: f32,
        script: ParticleScriptRef,
    ) -> EmitterId;
    /// `func_800BA22C`: spawns particles from an emitter (`ParticleWorld::spawn_particles`; bound
    /// `ParticleWorld`).
    fn spawn_particles(&mut self, emitter: EmitterId, count: i32);
    /// `func_800BBCB8`: makes an emitter from a script at a position and spawns `count` particles
    /// (`ParticleWorld::create_from_script`; bound `ParticleWorld`).
    fn create_from_script(
        &mut self,
        position: &Vec3,
        point: Option<&Vec3>,
        scale: f32,
        count: i32,
        script: ParticleScriptRef,
    ) -> EmitterId;
    /// `func_800FCAE0`: fades a music track to a volume over `step` milliseconds (`MusicWorld::fade_track`;
    /// bound `MusicWorld`).
    fn fade_track(&mut self, track: i32, volume: i32, step: i32);
    /// `func_800FCA90`: stops the track once its volume is 0 (the owners' `stop_track_when_silent`; bound
    /// `MusicWorld`).
    fn stop_track_when_silent(&mut self, track: i32);
    /// `func_800FCCD4`: whether the track plays (`Music::is_track_playing`; bound `MusicWorld`).
    fn track_playing(&mut self, track: i32) -> bool;
    /// `func_800C4B64`: sets the pitch the next script plays at (`SoundWorld::set_default_pitch`; bound
    /// `SoundWorld`).
    fn set_default_pitch(&mut self, pitch: f32);
    /// `_chlightfader_entrypoint_1`: fades a light out over a time (`EffectsWorld::fade_out_light`; bound
    /// `EffectsWorld`). The light the original stores back is always 0.
    fn fade_out_light(&mut self, light: LightId, duration: f32, flags: i32) -> i32;
    /// `func_800F5A00`: where a player is (`PlayerWorld::player_position`; bound `PlayerWorld`).
    fn player_position(&mut self, player: PlayerSlot) -> Vec3;
    /// The frame's time, which the kit's bounce functions read (`EngineWorld::frame_time`; bound
    /// `EngineWorld`).
    fn frame_time(&self) -> &FrameTime;
    /// `func_8001210C`: the frame counter masked (`FrameCounter::masked`; bound `EngineWorld`).
    fn frame_masked(&mut self, mask: i32) -> i32;
    /// `func_8001211C`: the frames counted so far (`FrameCounter::frames`; bound `EngineWorld`).
    fn frame_count(&mut self) -> i32;
    /// `func_80101970`: sets the draw distance of an actor
    /// (`bt_game_core::actors::framework::model_draw::set_draw_distance_of`; bound `DrawWorld +
    /// ManagerWorld`).
    fn set_draw_distance_of(&mut self, actor: ActorIndex);
    /// `func_800DF47C` with `func_801015D0`, `func_8010347C` and `func_800DE448`: draws the actor's model at its
    /// position turned by `rotation`, scaled by its scale, after the standard pre-draw
    /// (`ModelSettings::set_pre_draw_hook`, `prepare_model_override`, `ModelDraw::draw`; bound
    /// `ModelRenderWorld + DrawWorld`).
    fn draw_actor_model(&mut self, actor: ActorIndex, rotation: &Vec3);
    /// `func_80101F24`: how far the actor's animation has run, 0 to 1 (`animation::playback::timer`; bound
    /// `AnimationWorld`).
    fn animation_timer(&mut self, actor: ActorIndex) -> f32;
    /// `func_8008FE94`: the position of an anchor of the main player (`main_player_anchor`; bound
    /// `PartyWorld + PlayerWorld`).
    fn main_player_anchor(&mut self, anchor: AnchorId) -> Vec3;
    /// `func_80090010`: the main player's yaw (`main_player_yaw`; bound `PlayersState`).
    fn main_player_yaw(&mut self) -> f32;
    /// `func_8008FD20`, `func_80104248` and the `anctrl_*` calls of the dance (`anctrl_setSmoothTransition`,
    /// `anctrl_setIndex`, `anctrl_getIndex`, `anctrl_setStart`, `anctrl_getAnimTimer`, `anctrl_setDuration`,
    /// `anctrl_start`): makes the actor's animation controller play what the main player's plays, from the
    /// player's time on, with a duration of 1000 (`AnimationController` methods; the controllers are reached
    /// through `AnimationWorld` and `PartyWorld + PlayerWorld`). `how` says which of the original's three orders
    /// of the calls.
    fn follow_player_animation(&mut self, actor: ActorIndex, how: FollowAnimation);
    /// `func_80104248` and `anctrl_setPlaybackType`: sets the playback type of the actor's animation
    /// controller to 1, once (`AnimationController::set_playback_type`; reached through `AnimationWorld`).
    fn play_animation_once(&mut self, actor: ActorIndex);
    /// `_subaddiedialog_entrypoint_16`: whether a dialog may start
    /// (`bt_game_core::actors::framework::kit::talk::dialog_may_start`; bound `PlayerWorld + PartyWorld +
    /// CutsceneWorld + DialogWorld`).
    fn dialog_may_start(&mut self) -> bool;
    /// `_subaddiedialog_entrypoint_11`: starts a dialog spoken by a marker, the camera at a point; nonzero when
    /// it started (`bt_game_core::actors::framework::kit::talk::start_dialog`; bound `DialogWorld`).
    fn start_dialog(
        &mut self,
        owner: Option<MarkerId>,
        dialog: u32,
        options: u32,
        camera_target: &Vec3,
        argument: i16,
    ) -> u32;
    /// `_gcfrontend_entrypoint_9`: unlocks an entry of the front end's replay list
    /// (`SessionWorld::unlock_frontend_entry`; bound `SessionWorld`).
    fn unlock_frontend_entry(&mut self, entry: i32);
    /// `func_800D395C`: whether the game replays a finished one (`SessionWorld::in_replay_mode`; bound
    /// `SessionWorld`).
    fn in_replay_mode(&mut self) -> bool;
    /// `func_800E3E8C`: whether a sphere may be seen from the camera
    /// (`bt_render::camera::current::sphere_is_visible`; bound the view and the mirror state).
    fn sphere_is_visible(&mut self, centre: &Vec3, radius: f32) -> bool;
    /// `_fxtwinkle_entrypoint_2`: one slow twinkle of a sprite
    /// (`bt_game_core::subsystems::effects::sparkle::spawn_slow_twinkle`; bound `SparkleBounds`).
    fn spawn_slow_twinkle(&mut self, position: &Vec3, sprite: i32);
    /// `_gccubesearch_entrypoint_9`: the node props with an id over all cubes, at most `limit`
    /// (`SpatialState::props_with_id`; bound `SpatialState`).
    fn props_with_id(&mut self, id: i32, limit: usize) -> Vec<NodePropRef>;
}

/// How the dance jiggy follows the player's animation: the original has three spellings of the calls.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FollowAnimation {
    /// The update's state 2: the player's controller first, the index follows too.
    WithIndex,
    /// The update's states 3 and 4: the player's controller first, the time only.
    Timer,
    /// The signal that follows once: the jiggy's controller first and the player's controller asked when its time is read.
    TimerPlayerLater,
}

/// Which twinkle the tries make.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Twinkle {
    /// The gold sparkle's twinkle (`_fxtwinkle_entrypoint_0`).
    Gold,
    /// The slow twinkle of a sprite (`_fxtwinkle_entrypoint_2`).
    Slow(i32),
}

/// The four tries per frame of a twinkle around the centre of an actor's model, which the jiggy, its
/// collect sequence and the dummy make, with the chance and the distance of their own. The draws are the
/// original's: the chance, then (only when it hits) the pitch and the yaw.
pub fn twinkle_around<W: JiggyServices>(
    world: &mut W,
    actor: ActorIndex,
    chance: f32,
    distance: f32,
    twinkle: Twinkle,
) {
    for _ in 0..TRIES {
        if world.next_unit() < chance {
            let mut point = world.model_centre(actor);
            let pitch = world.next_float_in(0.0, 360.0);
            let yaw = world.next_float_in(0.0, 360.0);
            add_assign_direction(&mut point, pitch, yaw, distance);
            match twinkle {
                Twinkle::Gold => world.spawn_gold_twinkle(&point),
                Twinkle::Slow(sprite) => world.spawn_slow_twinkle(&point, sprite),
            }
        }
    }
}

/// How many times a frame the twinkles are tried.
const TRIES: usize = 4;

/// The hook of the descriptors whose second update is the path follower (`func_80105834`).
pub fn follow_path_hook<W: JiggyServices>(world: &mut W, actor: ActorIndex) {
    world.follow_path(actor);
}

/// The draw hook of the descriptors whose draw is the standard one (`func_80101870`).
pub fn standard_draw_hook<W: JiggyServices>(
    world: &mut W,
    actor: ActorIndex,
    list: &mut bt_render::gfx::display_list::DisplayList,
) {
    world.set_standard_draw(actor, list);
}

/// An implementation of [`JiggyServices`] for a test world that never reaches the jiggy's services (the pickups'
/// registry test builds the family's kinds with it).
#[cfg(test)]
macro_rules! unreachable_jiggy_services {
    ($world:ty) => {
        const _: () = {
            use bt_core::math::vec3::Vec3;
            use bt_core::time::FrameTime;
            use bt_game_core::actors::framework::array::ActorIndex;
            use bt_game_core::actors::framework::markers::MarkerId;
            use bt_game_core::actors::framework::props::node::NodePropRef;
            use bt_game_core::actors::framework::world::ParticleScriptRef;
            use bt_game_core::actors::player::{AnchorId, PlayerSlot};
            use bt_game_core::collectibles::CollectibleRef;
            use bt_game_core::world::spatial::SurfaceFlags;
            use bt_render::lighting::light_list::LightId;
            use bt_render::particles::manager::EmitterId;
            use $crate::collectibles::jiggy::shared::FollowAnimation;

            impl $crate::collectibles::jiggy::shared::JiggyServices for $world {
                fn collected_state(&mut self, _: CollectibleRef) -> i32 {
                    unreachable!("the pickups' tests do not reach the jiggy's services")
                }
                fn set_jiggy_marker(&mut self, _: CollectibleRef, _: Option<MarkerId>) {
                    unreachable!("the pickups' tests do not reach the jiggy's services")
                }
                fn set_jiggy_position(&mut self, _: CollectibleRef, _: &Vec3) {
                    unreachable!("the pickups' tests do not reach the jiggy's services")
                }
                fn light_row(&mut self, _: CollectibleRef) -> Option<u8> {
                    unreachable!("the pickups' tests do not reach the jiggy's services")
                }
                fn set_up_light(&mut self, _: CollectibleRef, _: LightId) {
                    unreachable!("the pickups' tests do not reach the jiggy's services")
                }
                fn actor_of_marker(&mut self, _: MarkerId) -> ActorIndex {
                    unreachable!("the pickups' tests do not reach the jiggy's services")
                }
                fn run_first_update(&mut self, _: ActorIndex) {
                    unreachable!("the pickups' tests do not reach the jiggy's services")
                }
                fn defer_message(&mut self, _: ActorIndex, _: u32) {
                    unreachable!("the pickups' tests do not reach the jiggy's services")
                }
                fn announce_jiggies(&mut self) {
                    unreachable!("the pickups' tests do not reach the jiggy's services")
                }
                fn follow_path(&mut self, _: ActorIndex) {
                    unreachable!("the pickups' tests do not reach the jiggy's services")
                }
                fn map_segment_hit(
                    &mut self,
                    _: &Vec3,
                    _: &mut Vec3,
                    _: &mut Vec3,
                    _: SurfaceFlags,
                ) -> bool {
                    unreachable!("the pickups' tests do not reach the jiggy's services")
                }
                fn slot_emitter(&mut self, _: u32) -> EmitterId {
                    unreachable!("the pickups' tests do not reach the jiggy's services")
                }
                fn jiggy_script(&mut self) -> ParticleScriptRef {
                    unreachable!("the pickups' tests do not reach the jiggy's services")
                }
                fn run_particle_script(
                    &mut self,
                    _: EmitterId,
                    _: Option<&Vec3>,
                    _: Option<&Vec3>,
                    _: f32,
                    _: ParticleScriptRef,
                ) -> EmitterId {
                    unreachable!("the pickups' tests do not reach the jiggy's services")
                }
                fn spawn_particles(&mut self, _: EmitterId, _: i32) {
                    unreachable!("the pickups' tests do not reach the jiggy's services")
                }
                fn create_from_script(
                    &mut self,
                    _: &Vec3,
                    _: Option<&Vec3>,
                    _: f32,
                    _: i32,
                    _: ParticleScriptRef,
                ) -> EmitterId {
                    unreachable!("the pickups' tests do not reach the jiggy's services")
                }
                fn fade_track(&mut self, _: i32, _: i32, _: i32) {
                    unreachable!("the pickups' tests do not reach the jiggy's services")
                }
                fn stop_track_when_silent(&mut self, _: i32) {
                    unreachable!("the pickups' tests do not reach the jiggy's services")
                }
                fn track_playing(&mut self, _: i32) -> bool {
                    unreachable!("the pickups' tests do not reach the jiggy's services")
                }
                fn set_default_pitch(&mut self, _: f32) {
                    unreachable!("the pickups' tests do not reach the jiggy's services")
                }
                fn fade_out_light(&mut self, _: LightId, _: f32, _: i32) -> i32 {
                    unreachable!("the pickups' tests do not reach the jiggy's services")
                }
                fn player_position(&mut self, _: PlayerSlot) -> Vec3 {
                    unreachable!("the pickups' tests do not reach the jiggy's services")
                }
                fn frame_time(&self) -> &FrameTime {
                    unreachable!("the pickups' tests do not reach the jiggy's services")
                }
                fn frame_masked(&mut self, _: i32) -> i32 {
                    unreachable!("the pickups' tests do not reach the jiggy's services")
                }
                fn frame_count(&mut self) -> i32 {
                    unreachable!("the pickups' tests do not reach the jiggy's services")
                }
                fn set_draw_distance_of(&mut self, _: ActorIndex) {
                    unreachable!("the pickups' tests do not reach the jiggy's services")
                }
                fn draw_actor_model(&mut self, _: ActorIndex, _: &Vec3) {
                    unreachable!("the pickups' tests do not reach the jiggy's services")
                }
                fn animation_timer(&mut self, _: ActorIndex) -> f32 {
                    unreachable!("the pickups' tests do not reach the jiggy's services")
                }
                fn main_player_anchor(&mut self, _: AnchorId) -> Vec3 {
                    unreachable!("the pickups' tests do not reach the jiggy's services")
                }
                fn main_player_yaw(&mut self) -> f32 {
                    unreachable!("the pickups' tests do not reach the jiggy's services")
                }
                fn follow_player_animation(&mut self, _: ActorIndex, _: FollowAnimation) {
                    unreachable!("the pickups' tests do not reach the jiggy's services")
                }
                fn play_animation_once(&mut self, _: ActorIndex) {
                    unreachable!("the pickups' tests do not reach the jiggy's services")
                }
                fn dialog_may_start(&mut self) -> bool {
                    unreachable!("the pickups' tests do not reach the jiggy's services")
                }
                fn start_dialog(
                    &mut self,
                    _: Option<MarkerId>,
                    _: u32,
                    _: u32,
                    _: &Vec3,
                    _: i16,
                ) -> u32 {
                    unreachable!("the pickups' tests do not reach the jiggy's services")
                }
                fn unlock_frontend_entry(&mut self, _: i32) {
                    unreachable!("the pickups' tests do not reach the jiggy's services")
                }
                fn in_replay_mode(&mut self) -> bool {
                    unreachable!("the pickups' tests do not reach the jiggy's services")
                }
                fn sphere_is_visible(&mut self, _: &Vec3, _: f32) -> bool {
                    unreachable!("the pickups' tests do not reach the jiggy's services")
                }
                fn spawn_slow_twinkle(&mut self, _: &Vec3, _: i32) {
                    unreachable!("the pickups' tests do not reach the jiggy's services")
                }
                fn props_with_id(&mut self, _: i32, _: usize) -> Vec<NodePropRef> {
                    unreachable!("the pickups' tests do not reach the jiggy's services")
                }
            }
        };
    };
}
#[cfg(test)]
pub(crate) use unreachable_jiggy_services;
