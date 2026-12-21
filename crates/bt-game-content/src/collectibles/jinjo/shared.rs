//! What the Jinjo's kinds and the family cutscene's controller ask of the rest of the game.
//!
//! One narrow trait, [`JinjoServices`] (5-0 §3.5, amendment 2026-12-20, rule 19a): a method for each
//! original callee whose port item has a bound outside `ActorWorld` and the services below it. Each method's
//! doc names the original function, the port item it stands for and that item's bound. `bt_game` forwards the
//! methods to those items. What the kinds can reach with `ActorWorld` alone (the deletions, the activity radius,
//! the expression block's methods, the message to every actor of an id, the player sense's place, the maths of
//! `bt_core`) they call directly. The services the jiggy and the simple collectibles already have
//! ([`JiggyServices`] and below) are reused.

use bt_core::math::vec3::Vec3;
use bt_game_core::actors::framework::animation::playback::AnimationIndex;
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::kind::ActorId;
use bt_game_core::actors::framework::markers::MarkerId;
use bt_game_core::actors::framework::world::SoundScriptRef;
use bt_game_core::collectibles::CollectibleRef;
use bt_game_core::subsystems::camera::pod::PodFlags;
use bt_game_core::subsystems::dialog::DialogHook;
use bt_game_core::subsystems::progress::GameFlag;
use bt_game_core::subsystems::ui::HudItem;
use bt_game_core::world::manager::MapId;

use crate::collectibles::jiggy::shared::JiggyServices;

/// What the Jinjo, the village Jinjo and the family cutscene's controller ask of the game, beside
/// [`JiggyServices`] (and with it the pickups' services: the frame time, the random numbers, the flags, the
/// collection's steps, the tracks, the one-shot sounds, the animation's time, the music, the dialogs of the kit).
pub trait JinjoServices: JiggyServices {
    /// `func_800D0CC8`: the family (0 to 8) of a Jinjo (`Collectibles::jinjo_family`; reached through
    /// `CollectiblesState`, not `ActorWorld`).
    fn jinjo_family(&mut self, jinjo: u32) -> u32;
    /// `func_800D129C`: how many Jinjos a family has (`Collectibles::jinjos_total`; reached through
    /// `CollectiblesState`).
    fn jinjos_total(&mut self, family: u32) -> i32;
    /// `func_800D1338`: how many Jinjos of a family are collected (`registry::jinjos_found`; bound
    /// `CollectibleServices`).
    fn jinjos_found(&mut self, family: u32) -> i32;
    /// `func_800D0C78`: collects a jiggy of the registry, with the sound of the collection or without
    /// (`registry::collect_jiggy`; bound `CollectibleServices`).
    fn collect_jiggy(&mut self, jiggy: CollectibleRef, silent: bool);
    /// `func_800EA05C`: the map the game is in (`ManagerWorld::current_map`; the world manager's state).
    fn current_map(&mut self) -> MapId;
    /// `func_800DA564`: a counter kept in the bits of consecutive progress flags
    /// (`Progress::counter`; reached through `ProgressWorld`).
    fn progress_counter(&mut self, first: GameFlag, bits: i32) -> i32;
    /// `func_800DA7A8`: stores a counter in the bits of consecutive progress flags
    /// (`Progress::set_counter`; reached through `ProgressWorld`).
    fn set_progress_counter(&mut self, first: GameFlag, value: i32, bits: i32);
    /// `func_800C05B8`: starts a dialog of the dialog system, with a hook for its close and one for its pages;
    /// the dialog's number when it started (`subsystems::dialog::start_dialog_without_choice`; bound
    /// `DialogState + DialogWorld`).
    #[allow(clippy::too_many_arguments)]
    fn start_dialog_without_choice(
        &mut self,
        dialog: i32,
        options: u32,
        camera_target: Option<&Vec3>,
        owner: Option<MarkerId>,
        on_close: Option<DialogHook<Self>>,
        on_page: Option<DialogHook<Self>>,
        argument: i16,
    ) -> i32;
    /// `func_800D24E8`: shows a counter of the HUD (`subsystems::ui::set_counter`; bound `UiState + UiWorld`).
    fn set_hud_counter(&mut self, item: HudItem, value: i32, extra: i32) -> bool;
    /// `func_80108A30`: asks for an actor of an id at a position, once the actors have run
    /// (`bt_game_core::actors::framework::spawn::defer_spawn`; bound `DeferredWorld`).
    fn defer_spawn(&mut self, actor_id: ActorId, position: &Vec3, yaw: f32, placement_value: u32);
    /// `func_80103140`: sets the model and the animation asset of an actor
    /// (`bt_game_core::actors::framework::model::set_model`; bound `ResourceWorld`).
    fn set_model(&mut self, actor: ActorIndex, model: u16, animation: u16) -> u16;
    /// `_suexpression_entrypoint_7`, `_suexpression_entrypoint_20` and `_suexpression_entrypoint_12`: makes the actor's
    /// expression block in a slot for a model and sets its limits of the look (`Actor::acquire_expression`, which needs the
    /// tables of `ExpressionWorld`, and `ExpressionBlock::set_look_limits`; D-W5-52: the original's `_20` and `_12` need the
    /// block the stub of `_7` made, which the narrow case cannot hold).
    fn acquire_expression(
        &mut self,
        actor: ActorIndex,
        slot: usize,
        model: i16,
        yaw_limit: f32,
        pitch_limit: f32,
    );
    /// `func_80100094` and `_suexpression_entrypoint_12`: sets the limits of the look of the actor's expression block
    /// (`ExpressionBlock::set_look_limits` of `Actor::expression`; D-W5-52: the block is the handle table's).
    fn set_expression_limits(&mut self, actor: ActorIndex, yaw_limit: f32, pitch_limit: f32);
    /// `_suexpression_entrypoint_8`: releases the actor's expression block of a slot (`Actor::release_expression`;
    /// D-W5-52: the original frees the block of the handle table).
    fn release_expression(&mut self, actor: ActorIndex, slot: usize);
    /// `_subaddieDll_entrypoint_4`: resets the actor's activity radius, to the whole map with `everywhere`
    /// (`kit::util::reset_activity_radius`; D-W5-52: the original reads the kind's descriptor through the actor's kind pointer,
    /// which the narrow case cannot hold).
    fn reset_activity_radius(&mut self, actor: ActorIndex, everywhere: bool);
    /// `_suexpression_entrypoint_10`: one frame of the actor's expression, the head turned towards a target
    /// when there is one (`expression::update_expression`; bound `ActorWorld + ExpressionWorld + ModelWorld +
    /// EngineWorld + DialogWorld + PlayerWorld`).
    fn update_expression(&mut self, actor: ActorIndex, target: Option<&Vec3>);
    /// `func_8010C908`: pushes the players out of the actor, scaled, around a centre
    /// (`subsystems::physics::push_out::push_players_out_of_actor_scaled`; bound `PhysicsEnv`).
    fn push_players_out_of_actor_scaled(&mut self, actor: ActorIndex, centre: &Vec3);
    /// `func_800901CC`: whether the main player faces away from a target within a tolerance
    /// (`main_player_faces_away_from`; bound `PartyWorld + PlayerInputWorld`).
    fn main_player_faces_away_from(&mut self, target: &Vec3, tolerance: f32) -> bool;
    /// `func_8008FFBC`: the main player's velocity (`main_player_velocity`; bound `PlayersState`).
    fn main_player_velocity(&mut self) -> Vec3;
    /// `func_80102424`: plays an entry of the kind's animation table with its flags
    /// (`animation::playback::play_animation`; bound `AnimationWorld + EngineWorld`).
    fn play_animation(&mut self, actor: ActorIndex, index: AnimationIndex);
    /// `func_80101E14`: whether the actor's animation has passed a time since the last update
    /// (`animation::playback::has_passed`; bound `AnimationWorld`).
    fn animation_passed(&mut self, actor: ActorIndex, time: f32) -> bool;
    /// `_subaddieaudioquick_entrypoint_3`: plays a one-shot sound once the actor's animation has passed a time;
    /// whether it did (`kit::audio::play_one_shot_at`; bound `AnimationWorld + SoundWorld`).
    fn play_one_shot_at(
        &mut self,
        actor: ActorIndex,
        position: Option<&Vec3>,
        sound: SoundScriptRef,
        time: f32,
    ) -> bool;
    /// `_subaddieskeleton_entrypoint_0`: where a bone of the actor's model is, `None` for a model without the
    /// bone (`kit::skeleton::bone_position`; bound `ResourceWorld`).
    fn bone_position(&mut self, actor: ActorIndex, bone: i32) -> Option<Vec3>;
    /// `_subaddieaudioloop_entrypoint_4`: starts, keeps or stops the actor's loop sound at a position; whether it
    /// has one afterwards (`kit::audio::update_loop_sound`; bound `ActorWorld + SoundWorld`).
    fn update_loop_sound(
        &mut self,
        actor: ActorIndex,
        position: &Vec3,
        enable: bool,
        sound: SoundScriptRef,
    ) -> bool;
    /// `_subaddieaudioloop_entrypoint_2`: stops the actor's loop sound (`kit::audio::stop_loop_sound`; bound
    /// `ActorWorld + SoundWorld`).
    fn stop_loop_sound(&mut self, actor: ActorIndex);
    /// `func_800C4244`: plays a sound at a position with a pitch and a volume, heard from a near distance to a
    /// far one (`Sfx::play_positional`; bound `SoundWorld`).
    fn play_positional_sound(
        &mut self,
        sound: i32,
        pitch: f32,
        volume: i32,
        position: &Vec3,
        near_distance: f32,
        far_distance: f32,
    );
    /// `func_800C3EB8`: plays a sound by its number with the defaults, unaffected by the surroundings
    /// (`Sfx::play_default_unaffected`; bound `SoundWorld`).
    fn play_default_unaffected(&mut self, sound: i32);
    /// `func_800FC74C`: stops a music track (`Music::stop_track`; bound `MusicWorld`).
    fn stop_track(&mut self, track: i32);
    /// `func_800FDC28`: sets the phase of the music's theme, which starts a fanfare for the phases that have
    /// one (`Theme::set_theme_phase`; bound `MusicWorld`).
    fn set_theme_phase(&mut self, phase: u32);
    /// `_glcutDll_entrypoint_17`: ends the cutscene (`cutscene::director::end_cutscene`; bound
    /// `DirectorBounds`).
    fn end_cutscene(&mut self);
    /// `_glcutDll_entrypoint_19`: whether a cutscene of the map's set runs and has reached its step
    /// (`cutscene::director::cutscene_runs`; bound `DirectorBounds`).
    fn cutscene_runs(&mut self, cutscene: i32) -> bool;
    /// `_glcutDll_entrypoint_24`: starts a cutscene of a map, keeping the music, with the map the game returns to
    /// (`cutscene::director::start_cutscene_keeping_music`; bound `DirectorBounds`).
    fn start_cutscene_keeping_music(
        &mut self,
        cutscene_map: MapId,
        return_map: Option<MapId>,
        cutscene: Option<i32>,
    );
    /// `_glcutDll_entrypoint_9`: the map the cutscene returns to (`Director::return_map`; the director's state).
    fn cutscene_return_map(&mut self) -> MapId;
    /// `_capod_entrypoint_13`: puts the main camera into a pod with a node camera; whether it did
    /// (`camera::pod::main_enter_pod_with_node_camera`; bound `PodWorld`).
    fn main_enter_pod_with_node_camera(
        &mut self,
        track: Option<MarkerId>,
        target: Option<MarkerId>,
        node: i32,
        flags: PodFlags,
    ) -> bool;
    /// `func_800BF744`: shows or hides a part of the map (`MapLayers::set`; reached through the scene's state).
    fn set_map_part(&mut self, part: i32, value: i32);
}

/// An implementation of [`JinjoServices`] for a test world that never reaches the Jinjo's services (the
/// registry test of the family's kinds builds them with it).
#[cfg(test)]
macro_rules! unreachable_jinjo_services {
    ($world:ty) => {
        const _: () = {
            use bt_core::math::vec3::Vec3;
            use bt_game_core::actors::framework::animation::playback::AnimationIndex;
            use bt_game_core::actors::framework::array::ActorIndex;
            use bt_game_core::actors::framework::kind::ActorId;
            use bt_game_core::actors::framework::markers::MarkerId;
            use bt_game_core::actors::framework::world::SoundScriptRef;
            use bt_game_core::collectibles::CollectibleRef;
            use bt_game_core::subsystems::camera::pod::PodFlags;
            use bt_game_core::subsystems::dialog::DialogHook;
            use bt_game_core::subsystems::progress::GameFlag;
            use bt_game_core::subsystems::ui::HudItem;
            use bt_game_core::world::manager::MapId;

            impl $crate::collectibles::jinjo::shared::JinjoServices for $world {
                fn jinjo_family(&mut self, _: u32) -> u32 {
                    unreachable!("the registry test does not reach the Jinjo's services")
                }
                fn jinjos_total(&mut self, _: u32) -> i32 {
                    unreachable!("the registry test does not reach the Jinjo's services")
                }
                fn jinjos_found(&mut self, _: u32) -> i32 {
                    unreachable!("the registry test does not reach the Jinjo's services")
                }
                fn collect_jiggy(&mut self, _: CollectibleRef, _: bool) {
                    unreachable!("the registry test does not reach the Jinjo's services")
                }
                fn current_map(&mut self) -> MapId {
                    unreachable!("the registry test does not reach the Jinjo's services")
                }
                fn progress_counter(&mut self, _: GameFlag, _: i32) -> i32 {
                    unreachable!("the registry test does not reach the Jinjo's services")
                }
                fn set_progress_counter(&mut self, _: GameFlag, _: i32, _: i32) {
                    unreachable!("the registry test does not reach the Jinjo's services")
                }
                fn start_dialog_without_choice(
                    &mut self,
                    _: i32,
                    _: u32,
                    _: Option<&Vec3>,
                    _: Option<MarkerId>,
                    _: Option<DialogHook<Self>>,
                    _: Option<DialogHook<Self>>,
                    _: i16,
                ) -> i32 {
                    unreachable!("the registry test does not reach the Jinjo's services")
                }
                fn set_hud_counter(&mut self, _: HudItem, _: i32, _: i32) -> bool {
                    unreachable!("the registry test does not reach the Jinjo's services")
                }
                fn defer_spawn(&mut self, _: ActorId, _: &Vec3, _: f32, _: u32) {
                    unreachable!("the registry test does not reach the Jinjo's services")
                }
                fn set_model(&mut self, _: ActorIndex, _: u16, _: u16) -> u16 {
                    unreachable!("the registry test does not reach the Jinjo's services")
                }
                fn acquire_expression(&mut self, _: ActorIndex, _: usize, _: i16, _: f32, _: f32) {
                    unreachable!("the registry test does not reach the Jinjo's services")
                }
                fn reset_activity_radius(&mut self, _: ActorIndex, _: bool) {
                    unreachable!("the registry test does not reach the Jinjo's services")
                }
                fn set_expression_limits(&mut self, _: ActorIndex, _: f32, _: f32) {
                    unreachable!("the registry test does not reach the Jinjo's services")
                }
                fn release_expression(&mut self, _: ActorIndex, _: usize) {
                    unreachable!("the registry test does not reach the Jinjo's services")
                }
                fn update_expression(&mut self, _: ActorIndex, _: Option<&Vec3>) {
                    unreachable!("the registry test does not reach the Jinjo's services")
                }
                fn push_players_out_of_actor_scaled(&mut self, _: ActorIndex, _: &Vec3) {
                    unreachable!("the registry test does not reach the Jinjo's services")
                }
                fn main_player_faces_away_from(&mut self, _: &Vec3, _: f32) -> bool {
                    unreachable!("the registry test does not reach the Jinjo's services")
                }
                fn main_player_velocity(&mut self) -> Vec3 {
                    unreachable!("the registry test does not reach the Jinjo's services")
                }
                fn play_animation(&mut self, _: ActorIndex, _: AnimationIndex) {
                    unreachable!("the registry test does not reach the Jinjo's services")
                }
                fn animation_passed(&mut self, _: ActorIndex, _: f32) -> bool {
                    unreachable!("the registry test does not reach the Jinjo's services")
                }
                fn play_one_shot_at(
                    &mut self,
                    _: ActorIndex,
                    _: Option<&Vec3>,
                    _: SoundScriptRef,
                    _: f32,
                ) -> bool {
                    unreachable!("the registry test does not reach the Jinjo's services")
                }
                fn bone_position(&mut self, _: ActorIndex, _: i32) -> Option<Vec3> {
                    unreachable!("the registry test does not reach the Jinjo's services")
                }
                fn update_loop_sound(
                    &mut self,
                    _: ActorIndex,
                    _: &Vec3,
                    _: bool,
                    _: SoundScriptRef,
                ) -> bool {
                    unreachable!("the registry test does not reach the Jinjo's services")
                }
                fn stop_loop_sound(&mut self, _: ActorIndex) {
                    unreachable!("the registry test does not reach the Jinjo's services")
                }
                fn play_positional_sound(
                    &mut self,
                    _: i32,
                    _: f32,
                    _: i32,
                    _: &Vec3,
                    _: f32,
                    _: f32,
                ) {
                    unreachable!("the registry test does not reach the Jinjo's services")
                }
                fn play_default_unaffected(&mut self, _: i32) {
                    unreachable!("the registry test does not reach the Jinjo's services")
                }
                fn stop_track(&mut self, _: i32) {
                    unreachable!("the registry test does not reach the Jinjo's services")
                }
                fn set_theme_phase(&mut self, _: u32) {
                    unreachable!("the registry test does not reach the Jinjo's services")
                }
                fn end_cutscene(&mut self) {
                    unreachable!("the registry test does not reach the Jinjo's services")
                }
                fn cutscene_runs(&mut self, _: i32) -> bool {
                    unreachable!("the registry test does not reach the Jinjo's services")
                }
                fn start_cutscene_keeping_music(
                    &mut self,
                    _: MapId,
                    _: Option<MapId>,
                    _: Option<i32>,
                ) {
                    unreachable!("the registry test does not reach the Jinjo's services")
                }
                fn cutscene_return_map(&mut self) -> MapId {
                    unreachable!("the registry test does not reach the Jinjo's services")
                }
                fn main_enter_pod_with_node_camera(
                    &mut self,
                    _: Option<MarkerId>,
                    _: Option<MarkerId>,
                    _: i32,
                    _: PodFlags,
                ) -> bool {
                    unreachable!("the registry test does not reach the Jinjo's services")
                }
                fn set_map_part(&mut self, _: i32, _: i32) {
                    unreachable!("the registry test does not reach the Jinjo's services")
                }
            }
        };
    };
}
#[cfg(test)]
pub(crate) use unreachable_jinjo_services;
