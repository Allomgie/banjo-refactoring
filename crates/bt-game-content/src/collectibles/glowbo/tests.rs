//! Tests of the Glowbo and its kinds in a world that records the calls: the branches the oracle does not reach with
//! its cases (the exact boundaries, the order of the services of a step, the tables) and the direct calls of the kit
//! the oracle cannot run (rule 20). The world is the Jinjo's tests' world with the route kit's and the Glowbo's services
//! added (the Stop 'n' Swop kinds' tests extend it by theirs).

use std::collections::VecDeque;

use bt_core::math::color::IntRgb;
use bt_core::math::vec3::{ShortVec3, Vec3};
use bt_core::time::FrameTime;
use bt_game_core::actors::framework::animation::playback::{AnimationIndex, SpeedDuration};
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::deferred::DeferredHook;
use bt_game_core::actors::framework::kind::{ActorId, KindRef};
use bt_game_core::actors::framework::kit::route::{
    Headings, SteerBlock, SteerOptions, SteerResult,
};
use bt_game_core::actors::framework::kit::section::SectionOptions;
use bt_game_core::actors::framework::markers::MarkerId;
use bt_game_core::actors::framework::messages::Message;
use bt_game_core::actors::framework::props::node::{NodeProp, NodePropRef};
use bt_game_core::actors::framework::world::{ParticleScriptRef, SoundScriptRef};
use bt_game_core::actors::framework::{Actor, ActorInfo, ActorWorld, Actors, Framework};
use bt_game_core::actors::player::{AnchorId, InterruptId, PlayerSlot, TransformationId};
use bt_game_core::collectibles::inventory::ItemId;
use bt_game_core::collectibles::{CollectibleCategory, CollectibleRef};
use bt_game_core::subsystems::camera::pod::PodFlags;
use bt_game_core::subsystems::cutscene::DelayedSound;
use bt_game_core::subsystems::dialog::DialogHook;
use bt_game_core::subsystems::effects::lights::LightServices;
use bt_game_core::subsystems::physics::steps::{Motion, MoveResult, MoveSteps};
use bt_game_core::subsystems::progress::GameFlag;
use bt_game_core::subsystems::ui::HudItem;
use bt_game_core::world::manager::MapId;
use bt_game_core::world::spatial::SurfaceFlags;
use bt_render::gfx::display_list::DisplayList;
use bt_render::lighting::light_list::LightId;
use bt_render::particles::manager::EmitterId;

use super::shared::{GlowboServices, RouteBlock, RouteServices};
use super::{
    Glowbo, GlowboData, GlowboMotion, arc_speed, first_update, on_message, paid_update, pulse,
    queue_reward, release_to_host, reward_draw, reward_first_update, reward_on_message,
    reward_update, spawn_reward_at_player, update,
};
use crate::collectibles::jiggy::shared::{FollowAnimation, JiggyServices};
use crate::collectibles::jinjo::shared::JinjoServices;
use crate::collectibles::pickups::collect::CollectServices;
use crate::collectibles::pickups::shared::PickupKindsServices;
use crate::state::{Content, ContentWorld};
use bt_core::math::curve_lookup::CurvePoint;
use bt_core::math::trig::normalize_degrees;
use bt_core::math::vec3::add_assign_xz_direction;
use bt_core::math::vec3::set_xz_direction;
use bt_game_core::actors::framework::flags::FadeState;
use bt_render::gfx::display_list::DisplayList as List;

/// A world of one actor (actor 0, marker 0) that records every service call by name and arguments.
pub(crate) struct World {
    pub(crate) framework: Framework,
    pub(crate) content: Content,
    pub(crate) calls: Vec<String>,
    pub(crate) delta: f32,
    pub(crate) time: FrameTime,
    pub(crate) flags_set: Vec<u16>,
    pub(crate) floats: VecDeque<f32>,
    pub(crate) collected: i32,
    pub(crate) places: Vec<ShortVec3>,
    pub(crate) info: ActorInfo<World>,
    pub(crate) anim: f32,
    pub(crate) sphere_visible: bool,
    pub(crate) container: ActorIndex,
    pub(crate) camera: Vec3,
    pub(crate) sees: bool,
    pub(crate) faces: bool,
    pub(crate) found: i32,
    pub(crate) total: i32,
    pub(crate) map: MapId,
    pub(crate) counter: i32,
    pub(crate) passed: Vec<f32>,
    pub(crate) runs: bool,
    pub(crate) stopped: bool,
    pub(crate) stepped: Option<Motion>,
    pub(crate) last_motion: Motion,
    pub(crate) nobody_stands: bool,
    pub(crate) velocity: Vec3,
    /// What the Glowbo's and the route's services answer.
    pub(crate) answers: Answers,
}

/// The answers of the Glowbo's and the route kit's services.
pub(crate) struct Answers {
    pub(crate) turn_frame: bool,
    pub(crate) turns_randomly: bool,
    pub(crate) steers: bool,
    pub(crate) steer_block: SteerBlock,
    pub(crate) territory: bool,
    pub(crate) section: i32,
    pub(crate) followed: bool,
    pub(crate) present: i32,
    pub(crate) in_territory: bool,
    pub(crate) yaw: f32,
    pub(crate) move_result: MoveResult,
    pub(crate) deferred: Vec<DeferredHook<World>>,
}

impl Default for Answers {
    fn default() -> Self {
        Answers {
            turn_frame: false,
            turns_randomly: false,
            steers: false,
            steer_block: SteerBlock(0),
            territory: true,
            section: -1,
            followed: true,
            present: 1,
            in_territory: false,
            yaw: 0.0,
            move_result: MoveResult::NONE,
            deferred: Vec::new(),
        }
    }
}

impl World {
    pub(crate) fn new(actor: Actor) -> World {
        // The zero tables the crate's tests share: the directions are not what these tests check.
        bt_core::math::trig::SineTable::from_words(&[0u32; bt_core::math::trig::SINE_TABLE_LEN])
            .expect("a table of the right length")
            .install();
        bt_core::math::trig::ArcsineIndex::from_words(
            &[0u32; bt_core::math::trig::ARCSINE_INDEX_WORDS],
        )
        .expect("an index of the right length")
        .install();
        World {
            framework: Framework {
                actors: Actors::from_actors(vec![actor]),
                ..Framework::default()
            },
            content: Content::default(),
            calls: Vec::new(),
            delta: 0.5,
            time: FrameTime::from_parts(0.5, 0),
            flags_set: Vec::new(),
            floats: VecDeque::new(),
            collected: 5,
            places: Vec::new(),
            info: ActorInfo::default(),
            anim: 0.0,
            sphere_visible: false,
            container: ActorIndex(0),
            camera: Vec3::new(0.0, 0.0, 0.0),
            sees: true,
            faces: false,
            found: 5,
            total: 5,
            map: MapId(0x142),
            counter: 1,
            passed: Vec::new(),
            runs: false,
            stopped: false,
            stepped: None,
            last_motion: Motion::default(),
            nobody_stands: false,
            velocity: Vec3::new(0.0, 0.0, 0.0),
            answers: Answers::default(),
        }
    }

    pub(crate) fn log(&mut self, entry: String) {
        self.calls.push(entry);
    }

    pub(crate) fn take(&mut self) -> Vec<String> {
        std::mem::take(&mut self.calls)
    }

    pub(crate) fn actor(&mut self) -> &mut Actor {
        self.framework.actors.get_mut(A)
    }
}

pub(crate) const A: ActorIndex = ActorIndex(0);

impl ActorWorld for World {
    fn framework(&self) -> &Framework {
        &self.framework
    }
    fn framework_mut(&mut self) -> &mut Framework {
        &mut self.framework
    }
    fn kind_info(&mut self, _: KindRef) -> &ActorInfo<Self> {
        &self.info
    }
    fn kind_of(&mut self, _: ActorId) -> Option<KindRef> {
        Some(KindRef(0))
    }
}

impl ContentWorld for World {
    fn content(&self) -> &Content {
        &self.content
    }
    fn content_mut(&mut self) -> &mut Content {
        &mut self.content
    }
}

impl CollectServices for World {
    fn first_time_dialog(&mut self, topic: GameFlag, options: i32) {
        self.log(format!("first_time_dialog {} {options}", topic.0));
    }
    fn first_time_dialog_later(&mut self, delay: f32, topic: GameFlag) {
        self.log(format!("first_time_dialog_later {delay} {}", topic.0));
    }
    fn start_talk(
        &mut self,
        _: Option<MarkerId>,
        dialog: u32,
        options: u32,
        _: Option<&Vec3>,
        argument: i16,
    ) {
        self.log(format!("start_talk {dialog:#x} {options} {argument}"));
    }
    fn set_progress_flag(&mut self, flag: GameFlag) {
        self.log(format!("set_progress_flag {}", flag.0));
    }
    fn mark_collected(&mut self, item: CollectibleRef) {
        self.log(format!("mark_collected {} {}", item.index, item.category.0));
    }
    fn add_item(&mut self, item: ItemId) {
        self.log(format!("add_item {}", item.0));
    }
    fn start_track_if_free(&mut self, track: i32) {
        self.log(format!("start_track_if_free {track}"));
    }
    fn start_track(&mut self, track: i32) {
        self.log(format!("start_track {track}"));
    }
    fn start_track_at(&mut self, track: i32, volume: i32) {
        self.log(format!("start_track_at {track} {volume}"));
    }
    fn burst(&mut self, _: &Vec3, _: ParticleScriptRef) {
        self.log("burst".into());
    }
    fn play_one_shot(&mut self, _: ActorIndex, _: &Vec3, sound: SoundScriptRef) {
        self.log(format!("play_one_shot {}", sound.0));
    }
    fn sparkle(&mut self, _: &Vec3, kind: i32) {
        self.log(format!("sparkle {kind}"));
    }
    fn set_collidable(&mut self, _: ActorIndex, on: bool) {
        self.log(format!("set_collidable {on}"));
    }
    fn mark_for_deletion(&mut self, actor: ActorIndex) {
        self.log(format!("mark_for_deletion {}", actor.0));
    }
    fn mark_marker_for_deletion(&mut self, marker: MarkerId) {
        self.log(format!("mark_marker_for_deletion {}", marker.0));
    }
}

impl PickupKindsServices for World {
    fn frame_delta(&mut self) -> f32 {
        self.delta
    }
    fn main_player(&mut self) -> PlayerSlot {
        PlayerSlot(0)
    }
    fn flag_is_set(&mut self, flag: GameFlag) -> bool {
        self.log(format!("flag_is_set {}", flag.0));
        self.flags_set.contains(&flag.0)
    }
    fn start_state(&mut self, actor: ActorIndex, state: AnimationIndex) {
        self.log(format!("start_state {}", state.0));
        self.framework
            .actors
            .get_mut(actor)
            .territory
            .set_kind_state(state.0);
    }
    fn set_standard_draw(&mut self, _: ActorIndex, _: &mut DisplayList) {
        self.log("set_standard_draw".into());
    }
    fn camera_position(&mut self) -> Vec3 {
        self.log("camera_position".into());
        self.camera
    }
    fn next_unit(&mut self) -> f32 {
        self.floats.pop_front().expect("a drawn unit")
    }
    fn next_float_in(&mut self, _: f32, _: f32) -> f32 {
        self.floats.pop_front().expect("a drawn float")
    }
    fn chance(&mut self, _: f32) -> bool {
        self.floats.pop_front().expect("a drawn chance") != 0.0
    }
    fn spawn_twinkle(&mut self, at: &Vec3, sprite: i32) {
        self.log(format!("spawn_twinkle {sprite} {} {} {}", at.x, at.y, at.z));
    }
    fn spawn_gold_twinkle(&mut self, point: &Vec3) {
        self.log(format!("spawn_gold_twinkle {}", point.x));
    }
    fn model_centre(&mut self, _: ActorIndex) -> Vec3 {
        Vec3::new(0.0, 0.0, 0.0)
    }
    fn step_timer(&mut self, timer: &mut f32) -> bool {
        bt_core::time::countdown_step(timer, self.delta)
    }
    fn first_passed(&mut self, _: ActorIndex, times: &[f32]) -> Option<usize> {
        times.iter().position(|time| self.passed.contains(time))
    }
    fn player_sees_actor(&mut self, _: ActorIndex, _: PlayerSlot) -> bool {
        self.sees
    }
    fn state_lacks_trait_200000(&mut self, _: PlayerSlot) -> bool {
        false
    }
    fn player_form(&mut self, _: PlayerSlot) -> TransformationId {
        TransformationId(0)
    }
    fn set_control_lock(&mut self, player: PlayerSlot, lock: i32) {
        self.log(format!("set_control_lock {} {lock}", player.0));
    }
    fn send_interrupt_with_value(&mut self, _: PlayerSlot, _: InterruptId, _: f32) {}
    fn collected_count(&mut self, category: i32) -> i32 {
        self.log(format!("collected_count {category}"));
        self.collected
    }
    fn replace_progress_flag(&mut self, flag: GameFlag, on: bool) -> bool {
        self.log(format!("replace_progress_flag {:#x} {on}", flag.0));
        let was = self.flags_set.contains(&flag.0);
        if on && !was {
            self.flags_set.push(flag.0);
        }
        was
    }
    fn start_cutscene(&mut self, map: MapId, cutscene: i32) {
        self.log(format!("start_cutscene {:#x} {cutscene:#x}", map.0));
    }
    fn play_sound_script(&mut self, _: Option<&Vec3>, _: Option<SoundScriptRef>) {}
    fn play_packed_positional_sound(&mut self, sound: i32, at: &Vec3, distances: i32) {
        self.log(format!(
            "play_packed_positional_sound {sound:#x} {} {distances:#x}",
            at.x
        ));
    }
}

impl LightServices for World {
    fn allocate_light(&mut self) -> LightId {
        self.log("allocate_light".into());
        LightId(5)
    }
    fn set_light_position(&mut self, light: LightId, at: &Vec3) {
        self.log(format!(
            "set_light_position {} {} {} {}",
            light.0, at.x, at.y, at.z
        ));
    }
    fn set_light_radii(&mut self, _: LightId, _: [f32; 2]) {}
    fn set_light_radii_pair(&mut self, light: LightId, inner: f32, outer: f32) {
        self.log(format!("set_light_radii_pair {} {inner} {outer}", light.0));
    }
    fn set_light_colour(&mut self, light: LightId, colour: &IntRgb) {
        self.log(format!(
            "set_light_colour {} {} {} {}",
            light.0, colour.r, colour.g, colour.b
        ));
    }
    fn set_light_channels(&mut self, light: LightId, a: i32, b: i32, c: i32) {
        self.log(format!("set_light_channels {} {a} {b} {c}", light.0));
    }
    fn set_light_flags(&mut self, _: LightId, _: i32) {}
    fn set_light_lit(&mut self, _: LightId, _: i32) {}
    fn free_light(&mut self, light: LightId) {
        self.log(format!("free_light {}", light.0));
    }
    fn light_position(&mut self, _: LightId) -> Vec3 {
        Vec3::new(0.0, 0.0, 0.0)
    }
    fn light_flags(&mut self, _: LightId) -> i32 {
        0
    }
    fn light_colour(&mut self, _: LightId) -> IntRgb {
        IntRgb::default()
    }
    fn nearest_light(&mut self, _: &Vec3) -> Option<LightId> {
        None
    }
    fn light_radii(&mut self, _: LightId) -> [f32; 2] {
        [0.0, 0.0]
    }
}

impl JiggyServices for World {
    fn collected_state(&mut self, item: CollectibleRef) -> i32 {
        self.log(format!("collected_state {}", item.index));
        0
    }
    fn set_jiggy_marker(&mut self, item: CollectibleRef, _: Option<MarkerId>) {
        self.log(format!("set_jiggy_marker {}", item.index));
    }
    fn set_jiggy_position(&mut self, item: CollectibleRef, _: &Vec3) {
        self.log(format!("set_jiggy_position {}", item.index));
    }
    fn light_row(&mut self, _: CollectibleRef) -> Option<u8> {
        None
    }
    fn set_up_light(&mut self, item: CollectibleRef, light: LightId) {
        self.log(format!("set_up_light {} {}", item.index, light.0));
    }
    fn actor_of_marker(&mut self, _: MarkerId) -> ActorIndex {
        self.container
    }
    fn run_first_update(&mut self, _: ActorIndex) {
        self.log("run_first_update".into());
    }
    fn defer_message(&mut self, actor: ActorIndex, argument: u32) {
        self.log(format!("defer_message {} {argument}", actor.0));
    }
    fn announce_jiggies(&mut self) {
        self.log("announce_jiggies".into());
    }
    fn follow_path(&mut self, _: ActorIndex) {
        self.log("follow_path".into());
    }
    fn map_segment_hit(&mut self, _: &Vec3, _: &mut Vec3, _: &mut Vec3, _: SurfaceFlags) -> bool {
        false
    }
    fn slot_emitter(&mut self, _: u32) -> EmitterId {
        EmitterId(0)
    }
    fn jiggy_script(&mut self) -> ParticleScriptRef {
        ParticleScriptRef(0)
    }
    fn run_particle_script(
        &mut self,
        emitter: EmitterId,
        _: Option<&Vec3>,
        _: Option<&Vec3>,
        _: f32,
        _: ParticleScriptRef,
    ) -> EmitterId {
        emitter
    }
    fn spawn_particles(&mut self, _: EmitterId, count: i32) {
        self.log(format!("spawn_particles {count}"));
    }
    fn create_from_script(
        &mut self,
        _: &Vec3,
        _: Option<&Vec3>,
        _: f32,
        count: i32,
        _: ParticleScriptRef,
    ) -> EmitterId {
        self.log(format!("create_from_script {count}"));
        EmitterId(0)
    }
    fn fade_track(&mut self, track: i32, volume: i32, step: i32) {
        self.log(format!("fade_track {track} {volume} {step}"));
    }
    fn stop_track_when_silent(&mut self, track: i32) {
        self.log(format!("stop_track_when_silent {track}"));
    }
    fn track_playing(&mut self, _: i32) -> bool {
        true
    }
    fn set_default_pitch(&mut self, _: f32) {}
    fn fade_out_light(&mut self, light: LightId, _: f32, _: i32) -> i32 {
        self.log(format!("fade_out_light {}", light.0));
        0
    }
    fn player_position(&mut self, _: PlayerSlot) -> Vec3 {
        Vec3::new(0.0, 0.0, 0.0)
    }
    fn frame_time(&self) -> &FrameTime {
        &self.time
    }
    fn frame_masked(&mut self, _: i32) -> i32 {
        0
    }
    fn frame_count(&mut self) -> i32 {
        0
    }
    fn set_draw_distance_of(&mut self, _: ActorIndex) {}
    fn draw_actor_model(&mut self, _: ActorIndex, _: &Vec3) {}
    fn animation_timer(&mut self, _: ActorIndex) -> f32 {
        self.log("animation_timer".into());
        self.anim
    }
    fn main_player_anchor(&mut self, _: AnchorId) -> Vec3 {
        Vec3::new(0.0, 0.0, 0.0)
    }
    fn main_player_yaw(&mut self) -> f32 {
        0.0
    }
    fn follow_player_animation(&mut self, _: ActorIndex, _: FollowAnimation) {}
    fn play_animation_once(&mut self, _: ActorIndex) {}
    fn dialog_may_start(&mut self) -> bool {
        false
    }
    fn start_dialog(&mut self, _: Option<MarkerId>, _: u32, _: u32, _: &Vec3, _: i16) -> u32 {
        0
    }
    fn unlock_frontend_entry(&mut self, _: i32) {}
    fn in_replay_mode(&mut self) -> bool {
        false
    }
    fn sphere_is_visible(&mut self, _: &Vec3, _: f32) -> bool {
        self.sphere_visible
    }
    fn spawn_slow_twinkle(&mut self, _: &Vec3, sprite: i32) {
        self.log(format!("spawn_slow_twinkle {sprite}"));
    }
    fn props_with_id(&mut self, id: i32, limit: usize) -> Vec<NodePropRef> {
        self.log(format!("props_with_id {id} {limit}"));
        if self.framework.props.nodes.is_none() {
            self.framework.props.init();
        }
        let found: Vec<NodePropRef> = (0..self.places.len().min(limit))
            .map(|k| NodePropRef(k as u16))
            .collect();
        for (k, prop) in found.iter().enumerate() {
            let mut node = NodeProp::from_bytes(&[0; 0x14]);
            node.position = self.places[k];
            self.framework.props.set_node(*prop, &node);
        }
        found
    }
}

// ============================================================================ the jiggy's message that spawns the sequence

impl JinjoServices for World {
    fn jinjo_family(&mut self, jinjo: u32) -> u32 {
        self.log(format!("jinjo_family {jinjo}"));
        jinjo / 5
    }
    fn jinjos_total(&mut self, family: u32) -> i32 {
        self.log(format!("jinjos_total {family}"));
        self.total
    }
    fn jinjos_found(&mut self, family: u32) -> i32 {
        self.log(format!("jinjos_found {family}"));
        self.found
    }
    fn collect_jiggy(&mut self, jiggy: CollectibleRef, silent: bool) {
        self.log(format!(
            "collect_jiggy {:#x} {} {silent}",
            jiggy.index, jiggy.category.0
        ));
    }
    fn current_map(&mut self) -> MapId {
        self.log("current_map".into());
        self.map
    }
    fn progress_counter(&mut self, first: GameFlag, bits: i32) -> i32 {
        self.log(format!("progress_counter {:#x} {bits}", first.0));
        self.counter
    }
    fn set_progress_counter(&mut self, first: GameFlag, value: i32, bits: i32) {
        self.log(format!(
            "set_progress_counter {:#x} {value} {bits}",
            first.0
        ));
    }
    fn start_dialog_without_choice(
        &mut self,
        dialog: i32,
        options: u32,
        camera_target: Option<&Vec3>,
        owner: Option<MarkerId>,
        on_close: Option<DialogHook<Self>>,
        on_page: Option<DialogHook<Self>>,
        argument: i16,
    ) -> i32 {
        assert!(camera_target.is_none() && owner.is_none() && on_page.is_none());
        self.log(format!(
            "start_dialog {dialog:#x} {options:#x} {} {argument}",
            on_close.is_some()
        ));
        0
    }
    fn set_hud_counter(&mut self, item: HudItem, value: i32, extra: i32) -> bool {
        self.log(format!("set_hud_counter {:#x} {value} {extra}", item.0));
        true
    }
    fn defer_spawn(&mut self, actor_id: ActorId, _: &Vec3, yaw: f32, placement: u32) {
        self.log(format!(
            "defer_spawn {:#x} {yaw} {placement:#x}",
            actor_id.0
        ));
    }
    fn set_model(&mut self, _: ActorIndex, model: u16, animation: u16) -> u16 {
        self.log(format!("set_model {model:#x} {animation:#x}"));
        animation
    }
    fn acquire_expression(&mut self, _: ActorIndex, slot: usize, model: i16, yaw: f32, pitch: f32) {
        self.log(format!(
            "acquire_expression {slot} {model:#x} {yaw} {pitch}"
        ));
    }
    fn reset_activity_radius(&mut self, _: ActorIndex, everywhere: bool) {
        self.log(format!("reset_activity_radius {everywhere}"));
    }
    fn set_expression_limits(&mut self, _: ActorIndex, yaw: f32, pitch: f32) {
        self.log(format!("set_expression_limits {yaw} {pitch}"));
    }
    fn release_expression(&mut self, _: ActorIndex, slot: usize) {
        self.log(format!("release_expression {slot}"));
    }
    fn update_expression(&mut self, _: ActorIndex, target: Option<&Vec3>) {
        self.log(format!("update_expression {}", target.is_some()));
    }
    fn push_players_out_of_actor_scaled(&mut self, _: ActorIndex, centre: &Vec3) {
        self.log(format!("push_players_out {}", centre.x));
    }
    fn main_player_faces_away_from(&mut self, _: &Vec3, tolerance: f32) -> bool {
        self.log(format!("faces_away {tolerance}"));
        self.faces
    }
    fn main_player_velocity(&mut self) -> Vec3 {
        self.log("main_player_velocity".into());
        self.velocity
    }
    fn play_animation(&mut self, actor: ActorIndex, index: AnimationIndex) {
        self.log(format!("play_animation {}", index.0));
        self.framework
            .actors
            .get_mut(actor)
            .territory
            .set_kind_state(index.0);
    }
    fn animation_passed(&mut self, _: ActorIndex, time: f32) -> bool {
        self.log(format!("animation_passed {time}"));
        self.passed.contains(&time)
    }
    fn play_one_shot_at(
        &mut self,
        _: ActorIndex,
        position: Option<&Vec3>,
        sound: SoundScriptRef,
        time: f32,
    ) -> bool {
        assert!(position.is_some());
        self.log(format!("play_one_shot_at {} {time}", sound.0));
        true
    }
    fn bone_position(&mut self, _: ActorIndex, bone: i32) -> Option<Vec3> {
        self.log(format!("bone_position {bone}"));
        Some(Vec3::new(1.0, 2.0, 3.0))
    }
    fn update_loop_sound(
        &mut self,
        _: ActorIndex,
        _: &Vec3,
        enable: bool,
        sound: SoundScriptRef,
    ) -> bool {
        self.log(format!("update_loop_sound {enable} {}", sound.0));
        enable
    }
    fn stop_loop_sound(&mut self, _: ActorIndex) {
        self.log("stop_loop_sound".into());
    }
    fn play_positional_sound(
        &mut self,
        sound: i32,
        pitch: f32,
        volume: i32,
        _: &Vec3,
        near_distance: f32,
        far_distance: f32,
    ) {
        self.log(format!(
            "play_positional_sound {sound:#x} {pitch} {volume:#x} {near_distance} {far_distance}"
        ));
    }
    fn play_default_unaffected(&mut self, sound: i32) {
        self.log(format!("play_default_unaffected {sound:#x}"));
    }
    fn stop_track(&mut self, track: i32) {
        self.log(format!("stop_track {track:#x}"));
    }
    fn set_theme_phase(&mut self, phase: u32) {
        self.log(format!("set_theme_phase {phase:#x}"));
    }
    fn end_cutscene(&mut self) {
        self.log("end_cutscene".into());
    }
    fn cutscene_runs(&mut self, cutscene: i32) -> bool {
        self.log(format!("cutscene_runs {cutscene:#x}"));
        self.runs
    }
    fn start_cutscene_keeping_music(
        &mut self,
        cutscene_map: MapId,
        return_map: Option<MapId>,
        cutscene: Option<i32>,
    ) {
        self.log(format!(
            "start_cutscene_keeping_music {:#x} {:?} {cutscene:?}",
            cutscene_map.0,
            return_map.map(|map| map.0)
        ));
    }
    fn cutscene_return_map(&mut self) -> MapId {
        self.log("cutscene_return_map".into());
        MapId(0x150)
    }
    fn main_enter_pod_with_node_camera(
        &mut self,
        track: Option<MarkerId>,
        target: Option<MarkerId>,
        node: i32,
        flags: PodFlags,
    ) -> bool {
        assert!(target.is_none());
        self.log(format!(
            "enter_pod {} {node} {:#x}",
            track.is_some(),
            flags.0
        ));
        true
    }
    fn set_map_part(&mut self, part: i32, value: i32) {
        self.log(format!("set_map_part {part} {value}"));
    }
}

// ============================================================================ the route kit's and the Glowbo's services

impl RouteServices for World {
    fn acquire_route(&mut self, _: ActorIndex) {
        self.log("acquire_route".into());
    }
    fn is_turn_frame(&mut self, _: ActorIndex) -> bool {
        self.log("is_turn_frame".into());
        self.answers.turn_frame
    }
    fn turn_after_step(
        &mut self,
        _: ActorIndex,
        obstacle: &ShortVec3,
        block: SteerBlock,
        limit: f32,
        speed: f32,
        acceleration: f32,
    ) {
        self.log(format!(
            "turn_after_step ({},{},{}) {} {limit} {speed} {acceleration}",
            obstacle.x, obstacle.y, obstacle.z, block.0
        ));
    }
    fn turn_randomly_unless_blocked(
        &mut self,
        _: ActorIndex,
        block: SteerBlock,
        mask: u32,
        chance: f32,
        min_offset: i32,
        max_offset: i32,
    ) -> bool {
        self.log(format!(
            "turn_randomly {} {mask:#x} {chance} {min_offset} {max_offset}",
            block.0
        ));
        self.answers.turns_randomly
    }
    fn steer(
        &mut self,
        _: ActorIndex,
        result: &mut SteerResult,
        headings: Headings,
        distance: f32,
        options: SteerOptions,
        anchor: Option<&Vec3>,
    ) -> bool {
        self.log(format!(
            "steer {headings:?} {distance} {:#x} {}",
            options.0,
            anchor.is_some()
        ));
        result.block = self.answers.steer_block;
        self.answers.steers
    }
}

impl GlowboServices for World {
    fn assign_territory_here(&mut self, _: ActorIndex) -> bool {
        self.log("assign_territory_here".into());
        self.answers.territory
    }
    fn section_of(&mut self, _: ActorIndex) -> i32 {
        self.log("section_of".into());
        self.answers.section
    }
    fn follow_section(&mut self, _: ActorIndex, section: i32, options: SectionOptions) -> bool {
        self.log(format!("follow_section {section} {:#x}", options.0));
        self.answers.followed
    }
    fn main_player_present(&mut self) -> i32 {
        self.log("main_player_present".into());
        self.answers.present
    }
    fn player_in_territory(&mut self, _: ActorIndex) -> bool {
        self.log("player_in_territory".into());
        self.answers.in_territory
    }
    fn yaw_to_player_of(&mut self, _: ActorIndex, player: PlayerSlot) -> f32 {
        self.log(format!("yaw_to_player_of {}", player.0));
        self.answers.yaw
    }
    fn move_actor(&mut self, _: ActorIndex, motion: &mut Motion, steps: MoveSteps) -> MoveResult {
        self.log(format!("move_actor {:#x}", steps.0));
        self.last_motion = *motion;
        if let Some(stepped) = self.stepped {
            *motion = stepped;
        }
        self.answers.move_result
    }
    fn move_actor_scaled(
        &mut self,
        _: ActorIndex,
        motion: &mut Motion,
        steps: MoveSteps,
        speed_scale: f32,
    ) -> MoveResult {
        self.log(format!("move_actor_scaled {:#x} {speed_scale}", steps.0));
        self.last_motion = *motion;
        if let Some(stepped) = self.stepped {
            *motion = stepped;
        }
        self.answers.move_result
    }
    fn set_duration_by_speed(&mut self, _: ActorIndex, duration: SpeedDuration, speed: f32) {
        self.log(format!(
            "set_duration_by_speed {} {} {} {speed}",
            duration.base, duration.per_unit, duration.minimum
        ));
    }
    fn play_positional_sound_later(&mut self, delay: f32, _: DelayedSound) {
        self.log(format!("play_positional_sound_later {delay}"));
    }
    fn set_env_colour(&mut self, red: u32, green: u32, blue: u32, alpha: i32) {
        self.log(format!("set_env_colour {red} {green} {blue} {alpha}"));
    }
    fn push_deferred(&mut self, hook: DeferredHook<Self>) {
        self.log("push_deferred".into());
        self.answers.deferred.push(hook);
    }
}

// ============================================================================ the pulse

/// A Glowbo with a light (number 5), the pulse at a value and rising or not.
fn glowbo_with_light(value: f32, rising: bool) -> World {
    let mut actor = Actor {
        marker: Some(MarkerId(0)),
        position: Vec3::new(0.0, 0.0, 0.0),
        kind: Some(KindRef(0)),
        ..Actor::default()
    };
    actor.local_data[0].set(Glowbo {
        index: 5,
        light: Some(LightId(7)),
        pulse: value,
        pulse_rising: rising,
        ..Glowbo::default()
    });
    actor.local_data[1].set(RouteBlock::default());
    actor.local.set(GlowboMotion::default());
    let mut world = World::new(actor);
    world.content.collectibles.glowbo = GlowboData {
        light_colour: [0xFF, 0x60, 0x40],
        ..GlowboData::default()
    };
    world
}

fn pulse_of(world: &mut World) -> (f32, bool) {
    let glow = world.framework.actors.get(A).local_data[0]
        .get::<Glowbo>()
        .expect("the Glowbo's block");
    (glow.pulse, glow.pulse_rising)
}

#[test]
fn a_rising_pulse_steps_up_by_a_fiftieth_and_colours_the_light_by_it() {
    let mut world = glowbo_with_light(0.8, true);
    pulse(&mut world, A);
    let (value, rising) = pulse_of(&mut world);
    assert!((value - 0.82).abs() < 1e-6 && rising);
    // 255 * 0.82 = 209.1, 96 * 0.82 = 78.72, 64 * 0.82 = 52.48: the colour truncates.
    assert_eq!(world.take(), ["set_light_colour 7 209 78 52"]);
}

#[test]
fn a_falling_pulse_steps_down_by_a_fiftieth() {
    let mut world = glowbo_with_light(0.8, false);
    pulse(&mut world, A);
    let (value, rising) = pulse_of(&mut world);
    assert!((value - 0.78).abs() < 1e-6 && !rising);
    assert_eq!(world.take(), ["set_light_colour 7 198 74 49"]);
}

#[test]
fn the_pulse_turns_at_one_and_at_six_tenths_and_stays_within_them() {
    let mut up = glowbo_with_light(0.99, true);
    pulse(&mut up, A);
    assert_eq!(pulse_of(&mut up), (1.0, false));
    assert_eq!(up.take(), ["set_light_colour 7 255 96 64"]);
    let mut down = glowbo_with_light(0.61, false);
    pulse(&mut down, A);
    assert_eq!(pulse_of(&mut down), (0.6, true));
    let mut low = glowbo_with_light(0.7, false);
    pulse(&mut low, A);
    assert!(!pulse_of(&mut low).1);
    // The step that lands exactly on a bound does not turn yet (0.62 - 0.02 is 0.6 in f32, 0.98 + 0.02 is 1).
    let mut at_low = glowbo_with_light(0.62, false);
    pulse(&mut at_low, A);
    assert_eq!(pulse_of(&mut at_low), (0.6, false));
    let mut at_high = glowbo_with_light(0.98, true);
    pulse(&mut at_high, A);
    assert_eq!(pulse_of(&mut at_high), (1.0, true));
}

#[test]
#[should_panic(expected = "the Glowbo has no light")]
fn a_pulse_without_a_light_stops_the_port() {
    let mut world = glowbo_with_light(0.8, true);
    world.framework.actors.get_mut(A).local_data[0].set(Glowbo::default());
    pulse(&mut world, A);
}

// ============================================================================ the arc's speed

fn motion_of(target: Vec3, vertical: f32, gravity: f32) -> GlowboMotion {
    GlowboMotion {
        target,
        velocity: Vec3::new(0.0, vertical, 0.0),
        gravity,
        ..GlowboMotion::default()
    }
}

#[test]
fn an_arc_that_starts_at_the_target_height_with_no_climb_has_no_steps_and_no_speed() {
    let motion = motion_of(Vec3::new(30.0, 0.0, 40.0), 0.0, -10.0);
    assert_eq!(arc_speed(&motion, &Vec3::new(0.0, 0.0, 0.0), 1.0), 0.0);
}

#[test]
fn a_falling_arc_is_the_distance_over_the_steps_it_takes_to_reach_the_target_height() {
    // 100 high, gravity -10 a step: 90, 70, 40, 0: four steps; the distance in the plane is 50.
    let motion = motion_of(Vec3::new(30.0, 0.0, 40.0), 0.0, -10.0);
    assert_eq!(arc_speed(&motion, &Vec3::new(0.0, 100.0, 0.0), 1.0), 12.5);
}

#[test]
fn the_frame_time_scales_the_gravity_of_each_step() {
    // Gravity -20 with half a second: the same -10 a step.
    let motion = motion_of(Vec3::new(30.0, 0.0, 40.0), 0.0, -20.0);
    assert_eq!(arc_speed(&motion, &Vec3::new(0.0, 100.0, 0.0), 0.5), 12.5);
}

#[test]
fn a_climbing_arc_goes_on_while_it_rises_even_at_the_target_height() {
    // Up 15 at -10 a step: 5 (5 high), then -5 (0 high): two steps.
    let motion = motion_of(Vec3::new(30.0, 0.0, 40.0), 15.0, -10.0);
    assert_eq!(arc_speed(&motion, &Vec3::new(0.0, 0.0, 0.0), 1.0), 25.0);
}

#[test]
fn the_target_is_reached_only_when_the_height_is_not_above_it() {
    // One step from 10 with -10 lands exactly on the target (0): the arc ends, one step.
    let motion = motion_of(Vec3::new(30.0, 0.0, 40.0), 0.0, -10.0);
    assert_eq!(arc_speed(&motion, &Vec3::new(0.0, 10.0, 0.0), 1.0), 50.0);
}

#[test]
#[should_panic(expected = "the arc does not end")]
fn an_arc_without_gravity_that_climbs_never_ends_and_the_port_stops() {
    let motion = motion_of(Vec3::new(30.0, 0.0, 40.0), 10.0, 0.0);
    arc_speed(&motion, &Vec3::new(0.0, 0.0, 0.0), 1.0);
}

// ============================================================================ the message hook

/// A Glowbo of the world's kind at (10, 0, 0) with its blocks, the pulse at 0.8 and a light 7.
fn glowbo_actor(id: ActorId) -> Actor {
    let mut actor = Actor {
        marker: Some(MarkerId(0)),
        position: Vec3::new(10.0, 0.0, 0.0),
        kind: Some(KindRef(0)),
        ..Actor::default()
    };
    actor.ids.set_actor_id(id);
    actor.local_data[0].set(Glowbo {
        index: 5,
        light: Some(LightId(7)),
        pulse: 0.8,
        pulse_rising: true,
        ..Glowbo::default()
    });
    actor.local_data[1].set(RouteBlock::default());
    actor.local.set(GlowboMotion::default());
    actor
}

fn glow_of(world: &World) -> &Glowbo {
    world.framework.actors.get(A).local_data[0]
        .get::<Glowbo>()
        .expect("the Glowbo's block")
}

#[test]
fn another_message_is_not_handled() {
    let mut world = World::new(glowbo_actor(super::GLOWBO));
    assert_eq!(on_message(&mut world, A, Message::PRE_DRAW, 0), 0);
    assert!(world.take().is_empty());
}

#[test]
fn the_number_message_sets_the_number() {
    let mut world = World::new(glowbo_actor(super::GLOWBO));
    assert_eq!(
        on_message(&mut world, A, Message::COLLECTIBLE_NUMBER, 12),
        1
    );
    assert_eq!(glow_of(&world).index, 12);
}

#[test]
fn the_light_message_gives_the_glowbo_its_light_and_a_pulse_that_rises_from_a_half() {
    let mut world = World::new(glowbo_actor(super::GLOWBO));
    assert_eq!(on_message(&mut world, A, Message::COLLECTIBLE_LIGHT, 0), 1);
    assert_eq!(
        world.take(),
        ["allocate_light", "set_light_radii_pair 5 100 750"]
    );
    let glow = glow_of(&world);
    assert_eq!(glow.light, Some(LightId(5)));
    assert_eq!(glow.pulse, 0.5);
    assert!(glow.pulse_rising);
}

#[test]
fn activation_takes_the_route_and_makes_the_glowbo_collidable_once_the_flag_says_so() {
    for (set, on) in [(false, false), (true, true)] {
        let mut world = World::new(glowbo_actor(super::GLOWBO));
        if set {
            world.flags_set.push(0x64E);
        }
        assert_eq!(on_message(&mut world, A, Message::ACTIVATED, 0), 1);
        assert_eq!(
            world.take(),
            [
                "acquire_route".to_string(),
                "flag_is_set 1614".to_string(),
                format!("set_collidable {on}")
            ]
        );
    }
}

#[test]
fn the_touch_of_a_glowbo_shows_the_first_time_text_marks_it_and_gives_one() {
    let mut world = World::new(glowbo_actor(super::GLOWBO));
    assert_eq!(on_message(&mut world, A, Message::TOUCHED, 0), 1);
    assert_eq!(
        world.take(),
        [
            "sparkle 6".to_string(),
            "first_time_dialog 42 0".to_string(),
            format!("mark_collected 5 {}", CollectibleCategory::GLOWBOS.0),
            format!("add_item {}", ItemId::GLOWBOS.0),
            "play_one_shot 0".to_string(),
            "start_state 1".to_string(),
            "set_light_radii_pair 7 0 0".to_string(),
            "set_light_channels 7 0 0 0".to_string(),
        ]
    );
}

#[test]
fn the_touch_of_a_mega_glowbo_starts_its_dialog_sets_its_flag_and_gives_the_mega_item() {
    let mut actor = glowbo_actor(super::GLOWBO);
    actor.behaviour.set_kind_behaviour_bit_29(true);
    let mut world = World::new(actor);
    assert_eq!(on_message(&mut world, A, Message::TOUCHED, 0), 1);
    assert_eq!(
        world.take(),
        [
            "sparkle 6".to_string(),
            "start_talk 0xd03 0 0".to_string(),
            "set_progress_flag 86".to_string(),
            format!("add_item {}", ItemId::MEGA_GLOWBOS.0),
            "play_one_shot 0".to_string(),
            "start_state 1".to_string(),
            "set_light_radii_pair 7 0 0".to_string(),
            "set_light_channels 7 0 0 0".to_string(),
        ]
    );
}

#[test]
fn a_glowbo_without_a_light_touched_leaves_the_light_alone() {
    let mut actor = glowbo_actor(super::GLOWBO);
    actor.local_data[0].set(Glowbo::default());
    let mut world = World::new(actor);
    on_message(&mut world, A, Message::TOUCHED, 0);
    assert!(
        !world
            .take()
            .iter()
            .any(|call| call.starts_with("set_light"))
    );
}

// ============================================================================ the first update

/// A world whose speed table row `n` is `n * 10 + 1`.
fn world_with_speeds(actor: Actor) -> World {
    let mut world = World::new(actor);
    let mut speeds = [0.0; 18];
    for (row, speed) in speeds.iter_mut().enumerate() {
        *speed = row as f32 * 10.0 + 1.0;
    }
    world.content.collectibles.glowbo.speeds = speeds;
    world
}

fn route_of(world: &World) -> RouteBlock {
    *world.framework.actors.get(A).local_data[1]
        .get::<RouteBlock>()
        .expect("the route block")
}

#[test]
fn a_glowbo_with_a_territory_takes_the_speed_of_its_number_and_starts_at_a_hundred() {
    let mut actor = glowbo_actor(super::GLOWBO);
    actor.scale = 1.0;
    let mut world = world_with_speeds(actor);
    first_update(&mut world, A);
    let actor = world.framework.actors.get(A);
    assert_eq!(actor.scale, 0.4);
    assert_eq!(actor.timer, 51.0);
    assert!(!actor.behaviour.kind_behaviour_bit_29());
    assert_eq!(
        world
            .framework
            .actors
            .get(A)
            .local
            .get::<GlowboMotion>()
            .map(|m| m.speed),
        Some(100.0)
    );
    assert_eq!(world.take(), ["assign_territory_here", "current_map"]);
}

#[test]
fn a_mega_glowbo_is_scaled_flagged_for_the_snapshot_and_takes_the_first_speed() {
    let mut actor = glowbo_actor(super::GLOWBO);
    actor.scale = 2.0;
    let mut world = world_with_speeds(actor);
    first_update(&mut world, A);
    let actor = world.framework.actors.get(A);
    assert_eq!(actor.scale, 0.75);
    assert_eq!(actor.timer, 1.0);
    assert!(actor.behaviour.kind_behaviour_bit_29());
    assert!(actor.behaviour.in_snapshot());
    assert_eq!(
        world.take(),
        ["flag_is_set 86", "assign_territory_here", "current_map"]
    );
}

#[test]
fn a_mega_glowbo_the_player_has_is_deleted_at_once() {
    let mut actor = glowbo_actor(super::GLOWBO);
    actor.scale = 2.0;
    let mut world = world_with_speeds(actor);
    world.flags_set.push(0x56);
    first_update(&mut world, A);
    assert_eq!(world.take(), ["flag_is_set 86", "mark_for_deletion 0"]);
}

#[test]
fn a_glowbo_without_a_territory_circles_where_it_is() {
    let mut actor = glowbo_actor(super::GLOWBO);
    actor.timer = 9.0;
    let mut world = world_with_speeds(actor);
    world.answers.territory = false;
    first_update(&mut world, A);
    let actor = world.framework.actors.get(A);
    assert_eq!(actor.timer, 0.0);
    assert_eq!(actor.territory.kind_state(), 0xA);
    let motion = *actor.local.get::<GlowboMotion>().expect("the motion");
    assert_eq!(motion.velocity, Vec3::new(10.0, 0.0, 0.0));
    assert_eq!(motion.speed, 100.0);
}

#[test]
fn in_the_lagoon_the_glowbo_follows_the_map_section_its_place_lies_in() {
    for map in [0x1A7, 0x1A8, 0x1A9] {
        let mut world = world_with_speeds(glowbo_actor(super::GLOWBO));
        world.map = MapId(map);
        world.answers.section = 3;
        first_update(&mut world, A);
        let actor = world.framework.actors.get(A);
        assert!(actor.lifecycle.kind_latch_2(), "map {map:#x}");
        assert_eq!(glow_of(&world).section, 3);
    }
    for map in [0x1A6, 0x1AA, 0x142] {
        let mut world = world_with_speeds(glowbo_actor(super::GLOWBO));
        world.map = MapId(map);
        first_update(&mut world, A);
        assert!(
            !world.framework.actors.get(A).lifecycle.kind_latch_2(),
            "map {map:#x}"
        );
        assert!(!world.take().contains(&"section_of".to_string()));
    }
}

#[test]
fn the_first_update_clears_the_whole_route_block() {
    let mut actor = glowbo_actor(super::GLOWBO);
    actor.local_data[1].set(RouteBlock(SteerResult {
        obstacle_position: bt_core::math::vec3::ShortVec3 { x: 4, y: 5, z: 6 },
        block: SteerBlock(9),
        obstacle: Some(MarkerId(2)),
    }));
    let mut world = world_with_speeds(actor);
    first_update(&mut world, A);
    assert_eq!(route_of(&world), RouteBlock::default());
}

#[test]
#[should_panic]
fn a_number_past_the_speed_table_stops_the_port() {
    let mut actor = glowbo_actor(super::GLOWBO);
    actor.local_data[0].set(Glowbo {
        index: 18,
        ..Glowbo::default()
    });
    let mut world = world_with_speeds(actor);
    first_update(&mut world, A);
}

// ============================================================================ the update

/// A world for the update: the Glowbo in a state at (10, 0, 0) with a light and a cooldown that has not run out, the
/// speed curve of the ROM, sounds 1 to 3 and the animation a quarter through.
fn updater(state: u32) -> World {
    let mut actor = glowbo_actor(super::GLOWBO);
    actor.territory.set_kind_state(state);
    actor.local_data[0].set(Glowbo {
        index: 5,
        light: Some(LightId(7)),
        pulse: 0.8,
        pulse_rising: true,
        sound_cooldown: 3.0,
        ..Glowbo::default()
    });
    let mut world = World::new(actor);
    world.content.collectibles.glowbo = GlowboData {
        speed_curve: [
            CurvePoint { x: 0.0, y: 0.0 },
            CurvePoint { x: 0.5, y: 1.0 },
            CurvePoint { x: 1.0, y: 0.0 },
        ],
        notice_sound: SoundScriptRef(1),
        step_sounds: [SoundScriptRef(2), SoundScriptRef(3)],
        light_colour: [0xFF, 0x60, 0x40],
        movement: SpeedDuration {
            base: 1.0,
            per_unit: -0.002,
            minimum: 0.35,
        },
        ..GlowboData::default()
    };
    world.anim = 0.25;
    world
}

#[test]
fn the_update_sets_the_players_place_as_the_target_and_ignores_other_states() {
    let mut world = updater(4);
    world.framework.player_sense.position = Vec3::new(1.0, 2.0, 3.0);
    update(&mut world, A);
    let motion = *world
        .framework
        .actors
        .get(A)
        .local
        .get::<GlowboMotion>()
        .expect("motion");
    assert_eq!(motion.target, Vec3::new(1.0, 2.0, 3.0));
    assert!(world.take().is_empty());
}

#[test]
fn state_one_frees_the_light_and_deletes_the_glowbo() {
    let mut world = updater(1);
    update(&mut world, A);
    assert_eq!(world.take(), ["free_light 7", "mark_for_deletion 0"]);
}

#[test]
fn state_one_without_a_light_only_deletes() {
    let mut world = updater(1);
    world.framework.actors.get_mut(A).local_data[0].set(Glowbo::default());
    update(&mut world, A);
    assert_eq!(world.take(), ["mark_for_deletion 0"]);
}

#[test]
fn a_glowbo_of_a_map_section_waits_while_the_section_is_not_there() {
    let mut world = updater(1);
    world.actor().lifecycle.set_kind_latch_2(true);
    world.framework.actors.get_mut(A).local_data[0].set(Glowbo {
        section: 4,
        ..Glowbo::default()
    });
    world.answers.followed = false;
    update(&mut world, A);
    assert_eq!(world.take(), ["follow_section 4 0xb"]);
    world.answers.followed = true;
    update(&mut world, A);
    assert_eq!(
        world.take(),
        ["follow_section 4 0xb", "mark_for_deletion 0"]
    );
}

#[test]
fn on_screen_the_glowbo_twinkles_within_thirty_and_between_25_and_55_above_its_place() {
    let mut world = updater(4);
    world.actor().activity.set_drawn_this_frame(true);
    world.floats.extend([1.0, 5.0, 40.0, -7.0]);
    update(&mut world, A);
    assert_eq!(world.take(), ["spawn_twinkle 2532 15 40 -7"]);
    assert!(world.floats.is_empty());
}

#[test]
fn a_glowbo_off_screen_does_not_twinkle() {
    let mut world = updater(4);
    update(&mut world, A);
    assert!(world.take().is_empty());
}

#[test]
fn the_circle_goes_around_the_home_by_the_placement_radius_and_turns_by_the_curve() {
    let mut world = updater(0xA);
    world.actor().behaviour.set_placement_value(50);
    world.actor().rotation.y = 90.0;
    world.framework.actors.get_mut(A).local.set(GlowboMotion {
        velocity: Vec3::new(100.0, 5.0, 200.0),
        ..GlowboMotion::default()
    });
    update(&mut world, A);
    let mut expected = Vec3::new(100.0, 5.0, 200.0);
    add_assign_xz_direction(&mut expected, 0.0, 50.0);
    let actor = world.framework.actors.get(A);
    assert_eq!(actor.position, expected);
    // 0.5 (delta) * 100 * 0.5 (the curve a quarter in) = 25 degrees.
    assert_eq!(actor.rotation.y, 115.0);
    let calls = world.take();
    assert_eq!(calls[0], "animation_timer");
    assert_eq!(
        calls[1],
        format!(
            "set_light_position 7 {} {} {}",
            expected.x,
            expected.y + 150.0,
            expected.z
        )
    );
    assert!(calls[2].starts_with("set_light_colour 7"));
    assert_eq!(calls[3], "animation_passed 0.3");
    assert_eq!(calls[4], "animation_passed 0.8");
    assert_eq!(calls.len(), 5);
}

#[test]
fn the_circle_plays_each_step_sound_once_the_animation_has_passed_its_time() {
    let mut world = updater(0xA);
    world.passed = vec![0.3];
    update(&mut world, A);
    assert!(world.take().contains(&"play_one_shot 2".to_string()));
    world.passed = vec![0.8];
    update(&mut world, A);
    let calls = world.take();
    assert!(calls.contains(&"play_one_shot 3".to_string()));
    assert!(!calls.contains(&"play_one_shot 2".to_string()));
}

#[test]
fn the_light_hangs_a_hundred_and_fifty_above_a_glowbo_that_has_one() {
    let mut world = updater(0xA);
    update(&mut world, A);
    assert!(
        world
            .take()
            .contains(&"set_light_position 7 0 150 0".to_string())
    );
}

// ============================================================================ the walk

/// The walking Glowbo: state 2, the speed 150, the timer (the speed of its number) 300, the player present.
fn walker() -> World {
    let mut world = updater(2);
    world.actor().timer = 300.0;
    world.framework.actors.get_mut(A).local.set(GlowboMotion {
        speed: 150.0,
        ..GlowboMotion::default()
    });
    world.framework.player_sense.present = 1;
    world.framework.player_sense.position = Vec3::new(5000.0, 0.0, 0.0);
    world
}

fn speed_of(world: &World) -> f32 {
    world
        .framework
        .actors
        .get(A)
        .local
        .get::<GlowboMotion>()
        .expect("motion")
        .speed
}

#[test]
fn a_walk_without_a_turn_frame_turns_after_the_step_accelerates_and_moves_by_the_curve() {
    let mut world = walker();
    update(&mut world, A);
    // Far from the player the Glowbo goes at 100: 150 less 0.5 * 250 reaches it.
    assert_eq!(speed_of(&world), 100.0);
    assert_eq!(glow_of(&world).top_speed, 100.0);
    assert_eq!(
        world.take(),
        [
            "is_turn_frame",
            "turn_after_step (0,0,0) 0 0.15 8 200",
            "set_duration_by_speed 1 -0.002 0.35 100",
            "animation_timer",
            "move_actor_scaled 0x305425 0.5",
            "set_light_position 7 10 150 0",
            "set_light_colour 7 209 78 52",
            "play_one_shot_at 2 0.3",
            "play_one_shot_at 3 0.8",
        ]
    );
}

#[test]
fn within_eight_hundred_of_the_player_the_glowbo_accelerates_to_the_speed_of_its_number() {
    let mut world = walker();
    // 700 away in the plane.
    world.framework.player_sense.position = Vec3::new(710.0, 90.0, 0.0);
    update(&mut world, A);
    assert_eq!(glow_of(&world).top_speed, 300.0);
    assert_eq!(speed_of(&world), 275.0);
}

#[test]
fn exactly_eight_hundred_away_is_not_within() {
    let mut world = walker();
    world.framework.player_sense.position = Vec3::new(810.0, 0.0, 0.0);
    update(&mut world, A);
    assert_eq!(glow_of(&world).top_speed, 100.0);
}

#[test]
fn a_player_who_is_not_present_is_never_within() {
    let mut world = walker();
    world.framework.player_sense.present = 0;
    world.framework.player_sense.position = Vec3::new(10.0, 0.0, 0.0);
    update(&mut world, A);
    assert_eq!(glow_of(&world).top_speed, 100.0);
}

#[test]
fn on_a_turn_frame_a_glowbo_that_has_the_player_in_its_territory_flees_from_the_player() {
    let mut world = walker();
    world.answers.turn_frame = true;
    world.answers.in_territory = true;
    world.answers.yaw = 100.0;
    update(&mut world, A);
    let calls = world.take();
    assert_eq!(
        &calls[..4],
        [
            "is_turn_frame",
            "main_player_present",
            "player_in_territory",
            "yaw_to_player_of 0"
        ]
    );
    assert_eq!(world.framework.actors.get(A).target_yaw, -80.0);
    assert!(calls[4].starts_with("steer "), "{calls:?}");
    assert!(calls[4].ends_with(" 75 0x4803 false"), "{calls:?}");
}

#[test]
fn on_a_turn_frame_a_glowbo_within_eight_hundred_flees_even_outside_its_territory() {
    let mut world = walker();
    world.answers.turn_frame = true;
    world.framework.player_sense.position = Vec3::new(809.0, 0.0, 0.0);
    update(&mut world, A);
    let calls = world.take();
    assert_eq!(
        &calls[..4],
        [
            "is_turn_frame",
            "main_player_present",
            "player_in_territory",
            "yaw_to_player_of 0"
        ]
    );
}

#[test]
fn on_a_turn_frame_a_glowbo_the_player_is_not_near_turns_at_random() {
    let mut world = walker();
    world.answers.turn_frame = true;
    world.framework.player_sense.position = Vec3::new(810.0, 0.0, 0.0);
    update(&mut world, A);
    let calls = world.take();
    assert_eq!(
        &calls[..4],
        [
            "is_turn_frame",
            "main_player_present",
            "player_in_territory",
            "turn_randomly 0 0x3f 0.4 20 40"
        ]
    );
}

#[test]
fn on_a_turn_frame_without_a_player_the_glowbo_turns_at_random_and_asks_nothing_more() {
    let mut world = walker();
    world.answers.turn_frame = true;
    world.answers.present = 0;
    update(&mut world, A);
    let calls = world.take();
    assert_eq!(
        &calls[..3],
        [
            "is_turn_frame",
            "main_player_present",
            "turn_randomly 0 0x3f 0.4 20 40"
        ]
    );
}

#[test]
fn the_steering_result_of_a_turn_frame_is_kept_in_the_route_block_and_the_glowbos_block() {
    let mut world = walker();
    world.answers.turn_frame = true;
    world.answers.steer_block = SteerBlock(6);
    update(&mut world, A);
    assert_eq!(route_of(&world).0.block, SteerBlock(6));
    assert_eq!(glow_of(&world).block, SteerBlock(6));
    assert!(
        world
            .take()
            .contains(&"turn_after_step (0,0,0) 6 0.15 8 200".to_string())
    );
}

#[test]
fn the_notice_sound_plays_when_the_cooldown_is_over_the_chance_comes_up_and_the_player_is_near() {
    let mut world = walker();
    world.framework.actors.get_mut(A).local_data[0].set(Glowbo {
        sound_cooldown: 0.0,
        light: None,
        ..Glowbo::default()
    });
    world.floats.push_back(1.0);
    world.framework.player_sense.position = Vec3::new(1500.0, 0.0, 0.0);
    update(&mut world, A);
    assert!(world.take().contains(&"play_one_shot 1".to_string()));
    assert_eq!(glow_of(&world).sound_cooldown, 4.0);
}

#[test]
fn no_notice_sound_when_the_chance_fails_the_player_is_out_of_reach_or_the_cooldown_runs() {
    // The chance fails: the cooldown counts down.
    let mut world = walker();
    world.framework.actors.get_mut(A).local_data[0].set(Glowbo {
        sound_cooldown: 0.0,
        ..Glowbo::default()
    });
    world.floats.push_back(0.0);
    update(&mut world, A);
    assert_eq!(glow_of(&world).sound_cooldown, -0.5);
    // The player is out of the 1500 sphere.
    let mut far = walker();
    far.framework.actors.get_mut(A).local_data[0].set(Glowbo {
        sound_cooldown: 0.0,
        ..Glowbo::default()
    });
    far.floats.push_back(1.0);
    update(&mut far, A);
    assert!(!far.take().contains(&"play_one_shot 1".to_string()));
    assert_eq!(glow_of(&far).sound_cooldown, -0.5);
    // The cooldown has not run out: the chance is not drawn.
    let mut waiting = walker();
    update(&mut waiting, A);
    assert_eq!(glow_of(&waiting).sound_cooldown, 2.5);
}

// ============================================================================ the paid kinds' update

/// A paid Glowbo in a state at (0, `height`, 0), its target at (30, `target_height`, 40), the vertical speed and
/// the gravity of the arc.
fn paid(state: u32, height: f32, target_height: f32, vertical: f32) -> World {
    let mut world = updater(state);
    world.actor().position = Vec3::new(0.0, height, 0.0);
    world.framework.actors.get_mut(A).local.set(GlowboMotion {
        target: Vec3::new(30.0, target_height, 40.0),
        velocity: Vec3::new(0.0, vertical, 0.0),
        gravity: -80.0,
        ..GlowboMotion::default()
    });
    world
}

fn motion_after(world: &World) -> GlowboMotion {
    *world
        .framework
        .actors
        .get(A)
        .local
        .get::<GlowboMotion>()
        .expect("motion")
}

#[test]
fn the_paid_glowbo_leaves_a_trail_every_frame() {
    let mut world = paid(9, 0.0, 0.0, 0.0);
    paid_update(&mut world, A);
    assert_eq!(world.take(), ["create_from_script 1"]);
}

#[test]
fn the_paid_glowbo_waits_for_the_hosts_latch_and_then_falls() {
    let mut world = paid(4, 0.0, 0.0, 0.0);
    paid_update(&mut world, A);
    assert_eq!(world.take(), ["create_from_script 1"]);
    world.actor().behaviour.set_talk_latched(true);
    paid_update(&mut world, A);
    assert_eq!(world.take(), ["create_from_script 1", "start_state 3"]);
}

#[test]
fn the_fall_aims_at_the_target_finds_the_arcs_speed_and_starts_the_arc() {
    let mut world = paid(3, 100.0, 0.0, 0.0);
    world
        .framework
        .actors
        .get_mut(A)
        .local
        .get_mut::<GlowboMotion>()
        .expect("motion")
        .target = Vec3::new(0.0, 0.0, 50.0);
    world.actor().ids.set_kind_value(9);
    paid_update(&mut world, A);
    let motion = motion_after(&world);
    // The distance in the plane is 50: its 25th is the first climb, which gives 2 steps and the speed 25.
    assert_eq!(motion.speed, 25.0);
    assert_eq!(motion.velocity.y, 50.0);
    assert_eq!(motion.gravity, -80.0);
    let actor = world.framework.actors.get(A);
    assert_eq!(actor.ids.kind_value(), 0);
    assert_eq!(
        actor.target_yaw,
        bt_core::math::angle::yaw_between_points(
            &Vec3::new(0.0, 100.0, 0.0),
            &Vec3::new(0.0, 0.0, 50.0)
        )
    );
    assert_eq!(
        world.take(),
        [
            "create_from_script 1",
            "play_positional_sound_later 0.25",
            "start_state 5"
        ]
    );
}

#[test]
fn the_arc_moves_the_glowbo_counts_its_frames_turns_it_and_pulses_while_it_is_above_the_target() {
    let mut world = paid(5, 100.0, 0.0, 0.0);
    paid_update(&mut world, A);
    let actor = world.framework.actors.get(A);
    // The speed is 25 (two steps, 50 over them); the vertical speed falls by 40.
    assert_eq!(motion_after(&world).velocity.y, -40.0);
    assert_eq!(actor.position.y, 60.0);
    assert_eq!(actor.ids.kind_value(), 1);
    assert_eq!(actor.rotation.x, 18.0);
    let calls = world.take();
    assert_eq!(calls[0], "create_from_script 1");
    assert!(calls[1].starts_with("set_light_position") || calls[1].starts_with("set_light_colour"));
}

#[test]
fn the_arc_goes_on_below_the_target_while_the_glowbo_still_rises() {
    let mut world = paid(5, -10.0, 0.0, 0.5);
    paid_update(&mut world, A);
    assert_eq!(motion_after(&world).velocity.y, -39.5);
    assert_eq!(world.framework.actors.get(A).ids.kind_value(), 1);
}

#[test]
fn an_arc_that_is_not_above_the_target_and_does_not_rise_ends_in_the_sink() {
    for (height, target, vertical) in [(0.0, 0.0, 0.0), (-10.0, 0.0, 0.0)] {
        let mut world = paid(5, height, target, vertical);
        paid_update(&mut world, A);
        assert_eq!(
            motion_after(&world).target.y,
            target - 75.0,
            "{height} {target} {vertical}"
        );
        assert_eq!(world.framework.actors.get(A).territory.kind_state(), 6);
        assert_eq!(world.framework.actors.get(A).ids.kind_value(), 0);
    }
}

#[test]
fn a_glowbo_of_a_map_section_ends_the_arc_by_deleting_itself_without_the_sink() {
    let mut world = paid(5, 0.0, 0.0, 0.0);
    world.actor().lifecycle.set_kind_latch_2(true);
    paid_update(&mut world, A);
    assert_eq!(world.framework.actors.get(A).territory.kind_state(), 1);
    assert_eq!(motion_after(&world).target.y, 0.0);
}

#[test]
fn the_sink_fades_the_glowbo_and_its_light_and_lowers_it_while_it_is_above_the_target() {
    let mut world = paid(6, 10.0, 0.0, 0.0);
    world.actor().alpha = 0xFF;
    paid_update(&mut world, A);
    let actor = world.framework.actors.get(A);
    assert_eq!(actor.alpha, 0xF0);
    assert_eq!(actor.position.y, 4.0);
    assert_eq!(
        world.take(),
        ["create_from_script 1", "set_light_channels 7 0 0 0"]
    );
}

#[test]
fn the_sink_ends_when_the_glowbo_reaches_the_target_and_keeps_an_alpha_below_fifteen() {
    let mut world = paid(6, 0.0, 0.0, 0.0);
    world.actor().alpha = 14;
    paid_update(&mut world, A);
    assert_eq!(world.framework.actors.get(A).alpha, 14);
    assert_eq!(world.framework.actors.get(A).territory.kind_state(), 7);
    let mut at_fifteen = paid(6, 0.0, 0.0, 0.0);
    at_fifteen.actor().alpha = 15;
    paid_update(&mut at_fifteen, A);
    assert_eq!(at_fifteen.framework.actors.get(A).alpha, 0);
}

#[test]
fn the_end_state_goes_to_the_delete_state_which_frees_the_light_and_deletes() {
    let mut world = paid(7, 0.0, 0.0, 0.0);
    paid_update(&mut world, A);
    assert_eq!(world.framework.actors.get(A).territory.kind_state(), 1);
    let mut gone = paid(1, 0.0, 0.0, 0.0);
    paid_update(&mut gone, A);
    assert_eq!(
        gone.take(),
        [
            "create_from_script 1",
            "free_light 7",
            "mark_for_deletion 0"
        ]
    );
}

// ============================================================================ the reward Glowbo

#[test]
fn the_reward_glowbo_is_scaled_by_the_map_and_aims_four_hundred_along_a_yaw_near_the_players() {
    for (map, mega, scale) in [(0x157, true, 0.75), (0x142, false, 0.25)] {
        let mut world = updater(0);
        world.map = MapId(map);
        world.floats.push_back(50.0);
        world.framework.player_sense.position = Vec3::new(0.0, 5.0, 0.0);
        reward_first_update(&mut world, A);
        let actor = world.framework.actors.get(A);
        assert_eq!(actor.scale, scale);
        assert_eq!(actor.behaviour.kind_behaviour_bit_29(), mega);
        assert_eq!(actor.rotation.y, 50.0);
        let motion = motion_after(&world);
        let mut target = Vec3::default();
        set_xz_direction(&mut target, 50.0, 400.0);
        assert_eq!(motion.target, Vec3::new(target.x + 10.0, 25.0, target.z));
        assert_eq!(motion.gravity, -80.0);
        assert_eq!(motion.velocity.y, 30.0);
        assert_eq!(
            world.take(),
            ["current_map", "play_positional_sound_later 0.25"]
        );
    }
}

#[test]
fn the_reward_glowbo_answers_only_a_fall_out_of_the_world() {
    let mut world = updater(0);
    assert_eq!(reward_on_message(&mut world, A, Message::FELL_OUT, 0), 1);
    assert_eq!(world.take(), ["mark_marker_for_deletion 0"]);
    assert_eq!(reward_on_message(&mut world, A, Message::TOUCHED, 0), 0);
    assert!(world.take().is_empty());
}

#[test]
fn the_reward_glowbo_draws_grey_with_its_alpha() {
    let mut world = updater(0);
    world.actor().alpha = 0x90;
    reward_draw(&mut world, A, &mut List::default());
    assert_eq!(
        world.take(),
        ["set_env_colour 128 128 128 144", "set_standard_draw"]
    );
}

#[test]
fn the_host_releases_a_paid_glowbo_with_a_target_the_latch_and_the_end_at_the_host() {
    let mut world = updater(4);
    release_to_host(&mut world, A, &Vec3::new(1.0, 2.0, 3.0));
    assert_eq!(motion_after(&world).target, Vec3::new(1.0, 2.0, 3.0));
    let actor = world.framework.actors.get(A);
    assert!(actor.behaviour.talk_latched());
    assert!(actor.lifecycle.kind_latch_2());
}

#[test]
fn queueing_the_reward_pushes_the_spawn_at_the_player_as_a_deferred_hook() {
    let mut world = updater(0);
    queue_reward(&mut world);
    assert_eq!(world.take(), ["push_deferred"]);
    assert_eq!(world.answers.deferred.len(), 1);
    assert!(std::ptr::fn_addr_eq(
        world.answers.deferred[0],
        spawn_reward_at_player::<World> as DeferredHook<World>
    ));
}

/// The reward Glowbo in a state at (0, `height`, 0), its target at (30, `target_height`, 40).
fn reward(state: u32, height: f32, target_height: f32, vertical: f32) -> World {
    let mut world = paid(state, height, target_height, vertical);
    world.actor().rotation.x = 400.0;
    world
}

#[test]
fn the_flight_moves_along_the_yaw_by_the_speed_and_down_by_the_vertical_speed() {
    let mut world = reward(8, 100.0, 0.0, 0.0);
    world.actor().rotation.y = 90.0;
    reward_update(&mut world, A);
    let actor = world.framework.actors.get(A);
    let mut expected = Vec3::new(0.0, 100.0, 0.0);
    add_assign_xz_direction(&mut expected, 90.0, 25.0);
    assert_eq!(actor.position, Vec3::new(expected.x, 60.0, expected.z));
    assert_eq!(actor.rotation.x, 418.0);
    assert_eq!(motion_after(&world).velocity.y, -40.0);
    assert!(world.take().is_empty());
}

#[test]
fn the_flight_goes_on_below_the_target_while_the_vertical_speed_rises() {
    let mut world = reward(8, -10.0, 0.0, 0.5);
    reward_update(&mut world, A);
    // It flew down to -49.5, below the target, and landed on it.
    assert_eq!(world.framework.actors.get(A).position.y, 0.0);
    assert_eq!(world.framework.actors.get(A).territory.kind_state(), 9);
}

#[test]
fn the_landing_plays_its_sound_settles_the_state_and_starts_the_rest() {
    let mut world = reward(8, 0.0, 0.0, 0.0);
    reward_update(&mut world, A);
    let actor = world.framework.actors.get(A);
    assert_eq!(actor.position.y, 0.0);
    assert_eq!(actor.rotation.x, normalize_degrees(418.0));
    assert_eq!(actor.timer, 6.0);
    assert_eq!(actor.territory.kind_state(), 9);
    let motion = motion_after(&world);
    assert_eq!((motion.velocity.y, motion.speed), (0.0, 100.0));
    assert_eq!(world.take(), ["play_one_shot 0", "start_state 9"]);
}

#[test]
fn a_glowbo_below_the_target_that_does_not_rise_lands_on_the_target_height() {
    let mut world = reward(8, -30.0, -10.0, 0.0);
    reward_update(&mut world, A);
    assert_eq!(world.framework.actors.get(A).position.y, -10.0);
    assert_eq!(world.framework.actors.get(A).territory.kind_state(), 9);
}

#[test]
fn a_glowbo_above_the_target_does_not_land_yet() {
    let mut world = reward(8, 100.0, 0.0, 0.0);
    reward_update(&mut world, A);
    assert_eq!(world.framework.actors.get(A).territory.kind_state(), 8);
}

#[test]
fn the_rest_settles_upright_and_stays_while_the_player_is_within_three_hundred() {
    let mut world = reward(9, 0.0, 0.0, 0.0);
    world.actor().rotation.x = 0.0;
    world.framework.player_sense.present = 1;
    world.framework.player_sense.position = Vec3::new(10.0, 0.0, 200.0);
    reward_update(&mut world, A);
    let actor = world.framework.actors.get(A);
    assert_eq!(actor.rotation.x, 36.0);
    assert_eq!(actor.presentation.fade_state(), FadeState::None);
    assert_eq!(world.take(), ["move_actor 0x501105"]);
}

#[test]
fn the_rest_fades_out_when_the_player_is_away_or_the_glowbo_is_blocked() {
    let mut away = reward(9, 0.0, 0.0, 0.0);
    away.framework.player_sense.present = 1;
    away.framework.player_sense.position = Vec3::new(10.0, 0.0, 400.0);
    reward_update(&mut away, A);
    assert_eq!(
        away.framework.actors.get(A).presentation.fade_state(),
        FadeState::OutAndDelete
    );
    for bits in [0x20, 0x04] {
        let mut blocked = reward(9, 0.0, 0.0, 0.0);
        blocked.framework.player_sense.present = 1;
        blocked.framework.player_sense.position = Vec3::new(10.0, 0.0, 200.0);
        blocked.answers.move_result = MoveResult(bits);
        reward_update(&mut blocked, A);
        assert_eq!(
            blocked.framework.actors.get(A).presentation.fade_state(),
            FadeState::OutAndDelete,
            "{bits:#x}"
        );
    }
    let mut other = reward(9, 0.0, 0.0, 0.0);
    other.framework.player_sense.present = 1;
    other.framework.player_sense.position = Vec3::new(10.0, 0.0, 200.0);
    other.answers.move_result = MoveResult(0x01);
    reward_update(&mut other, A);
    assert_eq!(
        other.framework.actors.get(A).presentation.fade_state(),
        FadeState::None
    );
}

#[test]
fn another_state_does_nothing_in_the_reward_update() {
    let mut world = reward(3, 0.0, 0.0, 0.0);
    reward_update(&mut world, A);
    assert!(world.take().is_empty());
}

// ============================================================================ the motion's words and the placeholders

const STEPPED: Motion = Motion {
    anchor: Vec3 {
        x: 1.0,
        y: 2.0,
        z: 3.0,
    },
    speed: 7.0,
    velocity: Vec3 {
        x: 4.0,
        y: 5.0,
        z: 6.0,
    },
    vertical: 8.0,
};

#[test]
fn the_walk_hands_its_words_to_the_steps_and_takes_back_what_they_changed() {
    let mut world = walker();
    world.framework.actors.get_mut(A).local.set(GlowboMotion {
        target: Vec3::new(1.0, 1.5, 2.0),
        speed: 150.0,
        velocity: Vec3::new(3.0, 3.5, 4.0),
        gravity: -9.0,
    });
    world.stepped = Some(STEPPED);
    update(&mut world, A);
    assert_eq!(world.last_motion.velocity, Vec3::new(3.0, 3.5, 4.0));
    assert_eq!(world.last_motion.vertical, -9.0);
    let motion = motion_after(&world);
    assert_eq!(motion.target, STEPPED.anchor);
    assert_eq!(motion.speed, STEPPED.speed);
    assert_eq!(motion.velocity, STEPPED.velocity);
    assert_eq!(motion.gravity, STEPPED.vertical);
}

#[test]
fn the_rest_takes_back_the_words_the_steps_changed() {
    let mut world = reward(9, 0.0, 0.0, 0.0);
    world.framework.player_sense.present = 1;
    world.framework.player_sense.position = Vec3::new(10.0, 0.0, 200.0);
    world.stepped = Some(STEPPED);
    reward_update(&mut world, A);
    let motion = motion_after(&world);
    assert_eq!(motion.target, STEPPED.anchor);
    assert_eq!(motion.velocity, STEPPED.velocity);
    assert_eq!(motion.gravity, STEPPED.vertical);
}

#[test]
fn the_placeholder_content_is_all_zero() {
    let data = GlowboData::default();
    assert_eq!(data.speed_curve, [CurvePoint::default(); 3]);
    assert_eq!(data.light_colour, [0; 3]);
    assert_eq!(data.speeds, [0.0; 18]);
    assert_eq!(
        (
            data.movement.base,
            data.movement.per_unit,
            data.movement.minimum
        ),
        (0.0, 0.0, 0.0)
    );
    assert_eq!(data.reward_point, Vec3::default());
    assert_eq!(data.notice_sound, SoundScriptRef::default());
    assert_eq!(data.step_sounds, [SoundScriptRef::default(); 2]);
}

/// The ROM's arc: the steps the original's loop counts for a target at `height` below the start, starting still
/// under the gravity -1 at the frame time 1 (the sum of 1 to the count, negated).
fn steps_to_reach(count: u32) -> f32 {
    let (mut height, mut vertical) = (0.0f32, 0.0f32);
    for _ in 0..count {
        vertical += -1.0;
        height += vertical;
    }
    height
}

#[test]
fn an_arc_of_exactly_the_bound_still_ends_and_one_step_more_is_refused() {
    let bound = super::MAX_ARC_STEPS;
    let mut motion = GlowboMotion {
        gravity: -1.0,
        target: Vec3::new(10.0, steps_to_reach(bound), 0.0),
        ..GlowboMotion::default()
    };
    motion.target.y = steps_to_reach(bound);
    let speed = arc_speed(&motion, &Vec3::new(0.0, 0.0, 0.0), 1.0);
    assert_eq!(speed, 10.0 / bound as f32);
}
