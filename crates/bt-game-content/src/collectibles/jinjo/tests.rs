//! Tests of the Jinjo and the family cutscene's controller in a world that records the calls: the branches the
//! oracle does not reach with its cases (the exact boundaries of the update's chances and marks, the order of the
//! services of the touch and of the family's return, the tables) and the direct calls of the kit the oracle cannot
//! run (rule 20).

use std::collections::VecDeque;

use bt_core::math::color::IntRgb;
use bt_core::math::vec3::{ShortVec3, Vec3};
use bt_core::time::FrameTime;
use bt_game_core::actors::framework::animation::playback::AnimationIndex;
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::kind::{ActorId, KindRef};
use bt_game_core::actors::framework::markers::MarkerId;
use bt_game_core::actors::framework::messages::Message;
use bt_game_core::actors::framework::props::node::{NodeProp, NodePropRef};
use bt_game_core::actors::framework::world::{ParticleScriptRef, SoundScriptRef};
use bt_game_core::actors::framework::{Actor, ActorInfo, ActorWorld, Actors, Framework};
use bt_game_core::actors::player::{AnchorId, InterruptId, PlayerSlot, TransformationId};
use bt_game_core::collectibles::CollectibleRef;
use bt_game_core::collectibles::inventory::ItemId;
use bt_game_core::subsystems::camera::pod::PodFlags;
use bt_game_core::subsystems::dialog::DialogHook;
use bt_game_core::subsystems::effects::lights::LightServices;
use bt_game_core::subsystems::progress::GameFlag;
use bt_game_core::subsystems::ui::HudItem;
use bt_game_core::world::manager::MapId;
use bt_game_core::world::spatial::SurfaceFlags;
use bt_render::gfx::display_list::DisplayList;
use bt_render::lighting::light_list::LightId;
use bt_render::particles::manager::EmitterId;

use super::family_cutscene::{self, FamilyCutsceneData};
use super::shared::JinjoServices;
use super::{
    JINJO, JINJO_APPEAR, JinjoData, JinjoLocal, VILLAGE_JINJO, after_collect, award_family_jiggy,
    award_if_pending, character, family_character, family_dialog, family_of_map, first_update,
    idle_sound, map_of_family, on_message, on_remove, turn_sound, update, wave_sound,
};
use crate::collectibles::jiggy::shared::{FollowAnimation, JiggyServices};
use crate::collectibles::pickups::collect::CollectServices;
use crate::collectibles::pickups::shared::PickupKindsServices;
use crate::kind::local;
use crate::state::{Content, ContentWorld};

/// A world of one actor (actor 0, marker 0) that records every service call by name and arguments.
pub(crate) struct World {
    framework: Framework,
    content: Content,
    calls: Vec<String>,
    delta: f32,
    time: FrameTime,
    flags_set: Vec<u16>,
    floats: VecDeque<f32>,
    collected: i32,
    places: Vec<ShortVec3>,
    info: ActorInfo<World>,
    anim: f32,
    sphere_visible: bool,
    container: ActorIndex,
    camera: Vec3,
    sees: bool,
    faces: bool,
    found: i32,
    total: i32,
    map: MapId,
    counter: i32,
    passed: Vec<f32>,
    runs: bool,
    velocity: Vec3,
}

/// The map of the first family's house in the test's tables.
const HOUSE: MapId = MapId(0x145);

/// The tables of the controller's overlay (`D_80800470_chjinjovillagecamera1` and `D_80800488_chjinjovillagecamera1`).
const VILLAGE_SHOTS: [u8; 12] = [0x10, 0x18, 0, 0x16, 0xD, 6, 3, 0xA, 0x13, 0, 0, 0]; // lint: allow(data-literal) the test pins the overlay's table
const MAP_PARTS: [u8; 12] = [4, 5, 1, 9, 6, 8, 3, 7, 2, 0, 0, 0]; // lint: allow(data-literal) the test pins the overlay's table

impl World {
    fn new(actor: Actor) -> World {
        let mut content = Content::default();
        content.collectibles.jinjo = JinjoData {
            maps: vec![
                (MapId(0x145), 4),
                (MapId(0x146), 8),
                (MapId(0x147), 2),
                (MapId(0x148), 6),
                (MapId(0x14A), 3),
                (MapId(0x14B), 1),
                (MapId(0x14C), 7),
                (MapId(0x14D), 5),
                (MapId(0x14E), 0),
            ],
            characters: [0x72, 0x15, 0x11, 0x74, 0x12, 0x70, 0x13, 0x14, 0x73, 0],
            lines: [
                0x1525, 0x1526, 0x1527, 0x1528, 0x1529, 0x152A, 0x152B, 0x152C, 0x152D, 0,
            ],
            collect_sound: SoundScriptRef(1),
            wave_sound: SoundScriptRef(2),
            idle_sounds: [SoundScriptRef(3), SoundScriptRef(4)],
            turn_sound: SoundScriptRef(5),
            dance_loop: SoundScriptRef(6),
        };
        content.collectibles.family_cutscene = FamilyCutsceneData {
            village_shots: VILLAGE_SHOTS,
            house_shots: [0; 12],
            map_parts: MAP_PARTS,
        };
        World {
            framework: Framework {
                actors: Actors::from_actors(vec![actor]),
                ..Framework::default()
            },
            content,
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
            velocity: Vec3::new(0.0, 0.0, 0.0),
        }
    }

    fn log(&mut self, entry: String) {
        self.calls.push(entry);
    }

    fn take(&mut self) -> Vec<String> {
        std::mem::take(&mut self.calls)
    }

    fn actor(&mut self) -> &mut Actor {
        self.framework.actors.get_mut(A)
    }
}

const A: ActorIndex = ActorIndex(0);

/// A Jinjo (number 7, so family 1) in a state, with its resources there, at (10, 0, 0) turned to 0.
fn jinjo(state: u32) -> World {
    let mut actor = Actor {
        marker: Some(MarkerId(0)),
        position: Vec3::new(10.0, 0.0, 0.0),
        kind: Some(KindRef(0)),
        ..Actor::default()
    };
    actor.ids.set_actor_id(JINJO);
    actor.ids.set_kind_value(7);
    actor.territory.set_kind_state(state);
    actor.territory.set_resources_acquired(true);
    World::new(actor)
}

/// The village Jinjo in a state.
fn village(state: u32) -> World {
    let mut world = jinjo(state);
    world.actor().ids.set_actor_id(VILLAGE_JINJO);
    world
}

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
    fn spawn_twinkle(&mut self, _: &Vec3, sprite: i32) {
        self.log(format!("spawn_twinkle {sprite}"));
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
    fn first_passed(&mut self, _: ActorIndex, _: &[f32]) -> Option<usize> {
        None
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
    fn play_packed_positional_sound(&mut self, _: i32, _: &Vec3, _: i32) {}
}

impl LightServices for World {
    fn allocate_light(&mut self) -> LightId {
        self.log("allocate_light".into());
        LightId(5)
    }
    fn set_light_position(&mut self, light: LightId, _: &Vec3) {
        self.log(format!("set_light_position {}", light.0));
    }
    fn set_light_radii(&mut self, _: LightId, _: [f32; 2]) {}
    fn set_light_radii_pair(&mut self, _: LightId, _: f32, _: f32) {}
    fn set_light_colour(&mut self, _: LightId, _: &IntRgb) {}
    fn set_light_channels(&mut self, _: LightId, _: i32, _: i32, _: i32) {}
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

// ============================================================================ the tables

#[test]
fn the_tables_tie_each_family_to_its_house() {
    let mut world = jinjo(1);
    for (house, family) in [
        (0x145, 4),
        (0x146, 8),
        (0x147, 2),
        (0x148, 6),
        (0x14A, 3),
        (0x14B, 1),
        (0x14C, 7),
        (0x14D, 5),
        (0x14E, 0),
    ] {
        assert_eq!(family_of_map(&mut world, Some(MapId(house))), family);
        let data = &world.content.collectibles.jinjo;
        assert_eq!(map_of_family(data, family as u32), i32::from(house));
    }
    assert!(world.take().is_empty(), "a named map asks for no map");
    assert_eq!(family_of_map(&mut world, Some(MapId(0x142))), -1);
    assert_eq!(map_of_family(&world.content.collectibles.jinjo, 9), -1);
    world.map = MapId(0x14B);
    assert_eq!(family_of_map(&mut world, None), 1);
    assert_eq!(world.take(), ["current_map"]);
}

#[test]
fn a_family_has_its_character_and_a_jinjo_asks_the_registry_for_its_family() {
    let mut world = jinjo(1);
    assert_eq!(family_character(&world.content.collectibles.jinjo, 1), 0x15);
    assert_eq!(
        family_character(&world.content.collectibles.jinjo, 9),
        0,
        "the padding row"
    );
    assert_eq!(character(&mut world, A), 0x15);
    assert_eq!(world.take(), ["jinjo_family 7"]);
}

#[test]
#[should_panic]
fn a_family_past_the_tables_stops_the_port() {
    family_character(&World::new(Actor::default()).content.collectibles.jinjo, 10);
}

// ============================================================================ the first update and the removal

#[test]
fn the_first_update_starts_the_turn_count_at_one() {
    let mut world = jinjo(0);
    world.actor().presentation.set_kind_index(9);
    first_update(&mut world, A);
    assert_eq!(world.actor().presentation.kind_index(), 1);
    assert_eq!(world.take(), ["flag_is_set 1619", "jinjo_family 7"]);
}

#[test]
fn a_jinjo_whose_world_is_done_with_is_deleted_and_a_sparkling_one_starts_the_track() {
    let mut world = jinjo(0);
    world.flags_set.push(0x653);
    world.actor().lifecycle.set_kind_latch(true);
    first_update(&mut world, A);
    assert_eq!(
        world.take(),
        [
            "flag_is_set 1619",
            "mark_for_deletion 0",
            "jinjo_family 7",
            "start_track 16"
        ]
    );
}

#[test]
fn the_village_jinjo_goes_when_its_families_count_reaches_its_place() {
    for (found, deleted) in [(4, true), (5, false), (3, true)] {
        let mut world = village(0);
        world.map = HOUSE;
        world.found = found;
        world.actor().rotation.y = 4.0;
        first_update(&mut world, A);
        let mut expected = vec![
            "flag_is_set 1619".to_string(),
            "current_map".into(),
            format!("jinjos_found 4"),
        ];
        if deleted {
            expected.push("mark_for_deletion 0".into());
        }
        assert_eq!(world.take(), expected, "found {found}");
    }
}

#[test]
fn a_village_jinjo_outside_a_house_asks_for_the_count_of_family_minus_one() {
    let mut world = village(0);
    world.found = 0;
    first_update(&mut world, A);
    assert_eq!(
        world.take(),
        [
            "flag_is_set 1619",
            "current_map",
            "jinjos_found 4294967295",
            "mark_for_deletion 0"
        ]
    );
}

#[test]
fn the_removal_stops_the_dance_track_and_gives_the_award_that_waits() {
    let mut world = jinjo(1);
    on_remove(&mut world, A);
    assert_eq!(world.take(), ["release_expression 1"]);
    world.actor().local.set(JinjoLocal {
        toucher: PlayerSlot(0),
        loop_running: true,
    });
    world.actor().behaviour.set_talk_latched(true);
    on_remove(&mut world, A);
    assert_eq!(
        world.take(),
        [
            "stop_track 0x1c",
            "jinjo_family 7",
            "collect_jiggy 0x52 1 true",
            "release_expression 1"
        ]
    );
    assert!(!local::<World, JinjoLocal>(&world, A).loop_running);
    assert!(!world.actor().behaviour.talk_latched());
}

#[test]
fn the_removal_releases_the_expression_of_slot_one() {
    let mut world = jinjo(1);
    on_remove(&mut world, A);
    assert_eq!(world.take(), ["release_expression 1"]);
}

#[test]
fn the_award_goes_to_the_jiggy_of_the_family() {
    let mut world = jinjo(1);
    award_family_jiggy(&mut world, 3, false);
    award_family_jiggy(&mut world, u32::MAX, true);
    assert_eq!(
        world.take(),
        ["collect_jiggy 0x54 1 false", "collect_jiggy 0x50 1 true"]
    );
    assert!(!award_if_pending(&mut world, A, false));
    world.actor().behaviour.set_talk_latched(true);
    assert!(award_if_pending(&mut world, A, false));
    assert!(!world.actor().behaviour.talk_latched());
}

// ============================================================================ the messages

const TOUCH: i32 = 1;

#[test]
fn the_resources_make_the_expression_with_the_characters_model_and_its_limits() {
    let mut world = jinjo(1);
    assert_eq!(on_message(&mut world, A, Message::RESOURCES_ACQUIRED, 0), 1);
    assert_eq!(
        world.take(),
        ["jinjo_family 7", "acquire_expression 1 0x15 65 30"]
    );
    assert_eq!(on_message(&mut world, A, Message::RESOURCES_RELEASED, 0), 1);
    assert_eq!(world.take(), ["release_expression 1"]);
}

#[test]
fn a_touch_runs_the_sound_the_jump_the_registry_the_counter_and_the_award_in_order() {
    let mut world = jinjo(1);
    assert_eq!(on_message(&mut world, A, Message::TOUCHED, TOUCH), 1);
    assert_eq!(
        world.take(),
        [
            "jinjo_family 7",
            "play_one_shot 1",
            "play_animation 6",
            "reset_activity_radius true",
            "set_collidable false",
            "replace_progress_flag 0x35 true",
            "jinjo_family 7",
            "start_dialog 0xcda 0xc true 21",
            "mark_collected 7 0",
            "jinjos_found 1",
            "jinjos_total 1",
            "set_hud_counter 0xe2 5 5",
            "jinjo_family 7",
            "jinjos_found 1",
            "jinjos_total 1",
            "collected_count 0",
            "flag_is_set 1085",
            "set_control_lock 0 2",
        ]
    );
    let this = world.actor();
    assert!(this.behaviour.talk_latched() && this.lifecycle.kind_latch_2());
    assert_eq!(local::<World, JinjoLocal>(&world, A).toucher, PlayerSlot(0));
}

#[test]
fn the_first_jinjo_dialog_comes_once() {
    let mut world = jinjo(1);
    world.flags_set.push(0x35);
    on_message(&mut world, A, Message::TOUCHED, TOUCH);
    let calls = world.take();
    assert!(
        calls.iter().all(|call| !call.starts_with("start_dialog")),
        "{calls:?}"
    );
}

#[test]
fn only_a_jinjo_below_state_five_that_the_player_sees_is_collected() {
    for (state, sees) in [(5, true), (9, true), (1, false)] {
        let mut world = jinjo(state);
        world.sees = sees;
        assert_eq!(on_message(&mut world, A, Message::TOUCHED, TOUCH), 1);
        assert!(world.take().is_empty(), "state {state}, sees {sees}");
    }
    for state in [0, 1, 4] {
        let mut world = jinjo(state);
        on_message(&mut world, A, Message::TOUCHED, TOUCH);
        assert_eq!(world.actor().territory.kind_state(), 6, "state {state}");
    }
}

#[test]
fn a_touch_from_no_marker_stops_the_port() {
    let result = std::panic::catch_unwind(|| {
        let mut world = jinjo(1);
        on_message(&mut world, A, Message::TOUCHED, 0);
    });
    assert!(result.is_err());
}

#[test]
fn the_registry_number_is_the_actors_and_number_30_looks_at_the_camera() {
    let mut world = jinjo(1);
    on_message(&mut world, A, Message::COLLECTIBLE_NUMBER, 0x1E);
    assert_eq!(world.actor().ids.kind_value(), 0x1E);
    assert!(world.actor().behaviour.kind_behaviour_bit_29());
    let mut world = jinjo(1);
    on_message(&mut world, A, Message::COLLECTIBLE_NUMBER, 0x201);
    assert_eq!(world.actor().ids.kind_value(), 1, "nine bits");
    assert!(!world.actor().behaviour.kind_behaviour_bit_29());
}

#[test]
fn the_village_jinjo_spawns_its_sparkle_only_at_yaw_zero() {
    let mut world = village(1);
    assert_eq!(on_message(&mut world, A, JINJO_APPEAR, 0), 1);
    assert_eq!(world.take(), ["defer_spawn 0x4d6 0 0x32"]);
    world.actor().rotation.y = 90.0;
    assert_eq!(on_message(&mut world, A, JINJO_APPEAR, 0), 1);
    assert!(world.take().is_empty());
    world.actor().rotation.y = -0.0;
    on_message(&mut world, A, JINJO_APPEAR, 0);
    assert_eq!(world.take().len(), 1, "minus zero is zero");
}

#[test]
fn the_sparkles_message_sets_the_latch_and_an_unknown_message_is_not_handled() {
    let mut world = jinjo(1);
    assert_eq!(
        on_message(&mut world, A, Message::COLLECTIBLE_SPARKLES, 1),
        1
    );
    assert!(world.actor().lifecycle.kind_latch());
    assert_eq!(on_message(&mut world, A, Message(0x77), 1), 0);
}

#[test]
fn the_activation_sets_the_texture_of_the_families_colour() {
    let mut world = jinjo(1);
    on_message(&mut world, A, Message::ACTIVATED, 0);
    assert_eq!(world.take(), ["jinjo_family 7", "set_model 0x643 0xc32"]);
    let mut world = village(1);
    world.map = HOUSE;
    on_message(&mut world, A, Message::ACTIVATED, 0);
    assert_eq!(world.take(), ["current_map", "set_model 0x643 0xc35"]);
    let mut world = village(1);
    on_message(&mut world, A, Message::ACTIVATED, 0);
    assert_eq!(
        world.take(),
        ["current_map", "set_model 0x643 0xc30"],
        "no house: family -1"
    );
}

// ============================================================================ the award and the family's return

#[test]
fn the_first_jinjo_of_the_game_stores_its_family_as_the_last() {
    let mut world = jinjo(1);
    world.collected = 1;
    assert!(!after_collect(&mut world, A, PlayerSlot(2)));
    assert_eq!(
        world.take(),
        [
            "jinjo_family 7",
            "jinjos_found 1",
            "jinjos_total 1",
            "collected_count 0",
            "jinjo_family 7",
            "set_progress_counter 0x6d0 1 4",
        ]
    );
    assert_eq!(local::<World, JinjoLocal>(&world, A).toucher, PlayerSlot(2));
}

#[test]
fn a_family_that_is_not_complete_waits_for_nothing() {
    let mut world = jinjo(1);
    world.found = 4;
    assert!(!after_collect(&mut world, A, PlayerSlot(0)));
    assert_eq!(world.take().len(), 4);
}

#[test]
fn a_complete_family_returns_by_the_cutscene_the_first_time_and_by_the_dialog_after() {
    let mut world = jinjo(1);
    assert!(after_collect(&mut world, A, PlayerSlot(1)));
    assert!(world.actor().lifecycle.kind_latch_2());
    assert_eq!(
        &world.take()[4..],
        ["flag_is_set 1085", "set_control_lock 1 2"]
    );
    let mut world = jinjo(1);
    world.flags_set.push(0x43D);
    assert!(after_collect(&mut world, A, PlayerSlot(1)));
    assert!(!world.actor().lifecycle.kind_latch_2());
    assert_eq!(
        &world.take()[4..],
        [
            "flag_is_set 1085",
            "jinjo_family 7",
            "jinjo_family 7",
            "start_dialog 0x1526 0x44 false 21"
        ]
    );
}

#[test]
fn the_family_dialog_is_the_families_line_spoken_by_its_character() {
    let mut world = jinjo(1);
    family_dialog(&mut world, A);
    assert_eq!(
        world.take(),
        [
            "jinjo_family 7",
            "jinjo_family 7",
            "start_dialog 0x1526 0x44 false 21"
        ]
    );
}

#[test]
fn the_dialogs_hook_starts_the_cutscene_in_the_village() {
    let mut world = jinjo(1);
    super::start_family_cutscene(&mut world, None, 0, 0);
    assert_eq!(world.take(), ["start_cutscene 0x142 0x84"]);
}

// ============================================================================ the sounds

#[test]
fn the_look_around_sound_plays_after_the_marks_of_the_animation_and_the_village_jinjo_has_its_own()
{
    let mut world = jinjo(2);
    idle_sound(&mut world, A);
    assert_eq!(world.take(), ["animation_passed 0.2"]);
    world.passed = vec![0.2];
    idle_sound(&mut world, A);
    assert_eq!(world.take(), ["animation_passed 0.2", "play_one_shot 3"]);
    let mut world = village(2);
    world.passed = vec![0.2];
    idle_sound(&mut world, A);
    assert_eq!(world.take(), ["animation_passed 0.2", "play_one_shot 4"]);
}

#[test]
fn the_wave_and_turn_sounds_ask_the_kit_and_the_village_jinjo_does_not_wave_aloud() {
    let mut world = jinjo(3);
    wave_sound(&mut world, A);
    turn_sound(&mut world, A);
    assert_eq!(
        world.take(),
        ["play_one_shot_at 2 0.2", "play_one_shot_at 5 0.6"]
    );
    let mut world = village(3);
    wave_sound(&mut world, A);
    assert!(world.take().is_empty());
}

// ============================================================================ the update

/// The yaw the Jinjo at (10, 0, 0) must have to face the player at the origin (the difference is 0).
const FACING: f32 = 270.0;

fn facing(state: u32) -> World {
    let mut world = jinjo(state);
    world.actor().rotation.y = FACING;
    world
}

fn run(world: &mut World) -> Vec<String> {
    update(world, A);
    world.take()
}

#[test]
fn an_actor_without_its_resources_only_reads_the_frame() {
    let mut world = facing(1);
    world.actor().territory.set_resources_acquired(false);
    assert!(run(&mut world).is_empty());
}

#[test]
fn an_idle_jinjo_looks_around_below_a_chance_of_fifteen_thousandths_and_waves_when_faced() {
    for (draw, expected) in [
        (0.016, vec!["update_expression false"]),
        (0.015, vec!["update_expression false"]),
        (
            0.014,
            vec![
                "update_expression false",
                "faces_away 55",
                "play_animation 2",
            ],
        ),
    ] {
        let mut world = facing(1);
        world.floats.push_back(draw);
        assert_eq!(run(&mut world), expected, "draw {draw}");
    }
    let mut world = facing(1);
    world.faces = true;
    world.floats.push_back(0.0);
    assert_eq!(run(&mut world)[2], "play_animation 3");
}

#[test]
fn the_look_the_wave_and_the_turn_play_their_sounds_and_return_to_idle_at_the_end() {
    let mut world = facing(2);
    world.passed = vec![0.2, 0.999];
    assert_eq!(
        run(&mut world),
        [
            "update_expression false",
            "animation_passed 0.2",
            "play_one_shot 3",
            "animation_passed 0.999",
            "play_animation 1",
        ]
    );
    let mut world = facing(3);
    world.passed = vec![0.999];
    assert_eq!(
        run(&mut world),
        [
            "update_expression false",
            "play_one_shot_at 2 0.2",
            "animation_passed 0.999",
            "play_animation 1"
        ]
    );
    let mut world = facing(4);
    world.passed = vec![0.999];
    assert_eq!(
        run(&mut world),
        [
            "update_expression false",
            "play_one_shot_at 5 0.6",
            "animation_passed 0.999",
            "play_animation 1"
        ]
    );
}

#[test]
fn the_turn_state_turns_towards_the_player_by_eighty_degrees_a_second() {
    // The player lies at yaw 270: a Jinjo at 280 turns back, one at 260 turns forward.
    let mut world = facing(4);
    world.actor().rotation.y = 280.0;
    run(&mut world);
    assert_eq!(world.actor().rotation.y, 240.0);
    let mut world = facing(4);
    world.actor().rotation.y = 260.0;
    run(&mut world);
    assert_eq!(world.actor().rotation.y, 300.0);
    let mut world = facing(4);
    run(&mut world);
    assert_eq!(
        world.actor().rotation.y,
        230.0,
        "a difference of 0 turns back too"
    );
    let mut world = facing(4);
    world.passed = vec![0.999];
    run(&mut world);
    assert_eq!(
        world.actor().rotation.y,
        FACING,
        "the end of the animation does not turn"
    );
}

#[test]
fn the_jump_turns_fast_counts_the_turns_down_and_dances_when_they_are_used() {
    for (turns, dances) in [(2, false), (1, true), (0, false)] {
        let mut world = facing(6);
        world.actor().presentation.set_kind_index(turns);
        world.passed = vec![0.0];
        world.actor().behaviour.set_marker_fixed(true);
        let calls = run(&mut world);
        assert_eq!(world.actor().rotation.y, 210.0, "turns {turns}");
        let mut expected = vec![
            "update_expression false".to_string(),
            "play_one_shot_at 5 0.6".into(),
            "animation_passed 0".into(),
        ];
        if dances {
            expected.push("play_animation 7".into());
            expected.push("start_track_at 2 28000".into());
        }
        assert_eq!(calls, expected, "turns {turns}");
        assert_eq!(world.actor().behaviour.marker_fixed(), !dances);
        assert_eq!(
            world.actor().presentation.kind_index(),
            (turns.wrapping_sub(1)) & 0xF
        );
    }
    let mut world = facing(6);
    world.actor().presentation.set_kind_index(1);
    run(&mut world);
    assert_eq!(
        world.actor().territory.kind_state(),
        6,
        "the animation has not passed 0"
    );
}

/// A dancing Jinjo with its expression.
fn dancing(state: u32, anim: f32) -> World {
    let mut world = facing(state);
    world.anim = anim;
    world
}

#[test]
fn the_first_dance_state_waits_for_a_tenth_of_the_animation_before_it_drifts() {
    let mut world = dancing(7, 0.05);
    assert_eq!(
        run(&mut world),
        [
            "update_expression false",
            "set_expression_limits 0 0",
            "animation_timer",
            "animation_timer",
            "animation_passed 0.1",
            "animation_passed 0.434",
            "animation_passed 0.811",
            "animation_passed 0.96",
            "animation_passed 0.999",
        ]
    );
    assert_eq!(
        world.actor().rotation.y,
        210.0,
        "turning while the animation is below 0.2"
    );
}

#[test]
fn the_first_dance_state_drifts_to_the_player_and_starts_the_loop_at_a_tenth() {
    let mut world = dancing(7, 0.15);
    world.passed = vec![0.1];
    world.floats.extend([0.5; 4]);
    assert_eq!(
        run(&mut world),
        [
            "update_expression false",
            "set_expression_limits 0 0",
            "animation_timer",
            "main_player_velocity",
            "animation_timer",
            "animation_passed 0.1",
            "update_loop_sound true 6",
            "start_track_at 28 32767",
            "stop_track_when_silent 28",
            "play_positional_sound 0x4a2 0.8 0x7fff 300 2000",
            "animation_passed 0.96",
            "animation_passed 0.999",
        ]
    );
    assert_eq!(
        world.actor().position.x,
        -5.0,
        "(0 + target - position) * 1.5 added"
    );
    assert!(local::<World, JinjoLocal>(&world, A).loop_running);
}

#[test]
fn the_stomps_of_the_first_dance_state_are_at_three_marks() {
    for (mark, pitch) in [(0.434, 0.9), (0.811, 0.9)] {
        let mut world = dancing(7, 0.5);
        world.passed = vec![mark];
        world.floats.extend([0.5; 4]);
        let calls = run(&mut world);
        let stomp = format!("play_positional_sound 0x4a2 {pitch} 0x7fff 300 2000");
        assert!(calls.contains(&stomp), "{mark}: {calls:?}");
    }
}

#[test]
fn a_twinkle_needs_a_draw_below_three_tenths_and_draws_its_direction_after_the_bone() {
    bt_core::math::trig::SineTable::from_words(&[0u32; bt_core::math::trig::SINE_TABLE_LEN])
        .expect("a table of the right length")
        .install();
    let mut world = dancing(8, 0.5);
    world.floats.extend([0.3; 4]);
    assert!(
        !run(&mut world)
            .iter()
            .any(|call| call.starts_with("bone_position"))
    );
    assert!(world.floats.is_empty(), "four tries, one draw each");
    let mut world = dancing(8, 0.5);
    world.floats.extend([0.29, 100.0, 200.0, 0.9, 0.9, 0.9]);
    let calls = run(&mut world);
    let at = calls
        .iter()
        .position(|call| call == "bone_position 3")
        .expect("a twinkle");
    assert!(calls[at + 1].starts_with("spawn_gold_twinkle"));
    assert!(world.floats.is_empty());
}

#[test]
fn the_second_dance_state_stops_twinkling_from_eight_tenths() {
    let mut world = dancing(8, 0.8);
    let calls = run(&mut world);
    assert!(!calls.iter().any(|call| call.starts_with("bone_position")));
    assert!(world.floats.is_empty(), "not even a draw");
    let mut world = dancing(8, 0.79);
    world.floats.extend([0.9; 4]);
    run(&mut world);
    assert!(world.floats.is_empty());
}

#[test]
fn the_second_dance_state_plays_one_mark_at_most() {
    let cases: [(f32, &[&str]); 4] = [
        (0.214, &["play_positional_sound 0x4a2 1.1 0x7fff 300 2000"]),
        (0.55, &["play_positional_sound 0x43a 1.5 0x7fff 300 2000"]),
        (0.75, &["fade_track 2 0 4000", "stop_track_when_silent 2"]),
        (
            0.85,
            &[
                "stop_loop_sound",
                "play_default_unaffected 0x411",
                "stop_track 0x1c",
            ],
        ),
    ];
    for (mark, played) in cases {
        let mut world = dancing(8, 0.5);
        world.passed = vec![mark];
        world.floats.extend([0.9; 4]);
        world.actor().local.set(JinjoLocal {
            toucher: PlayerSlot(0),
            loop_running: true,
        });
        let calls = run(&mut world);
        let heard: Vec<&str> = calls
            .iter()
            .map(String::as_str)
            .filter(|call| {
                !call.starts_with("animation_")
                    && !call.starts_with("update_")
                    && !call.starts_with("set_expression")
                    && !call.starts_with("main_")
            })
            .collect();
        assert_eq!(heard, played, "mark {mark}");
        assert_eq!(
            local::<World, JinjoLocal>(&world, A).loop_running,
            mark != 0.85,
            "{mark}"
        );
    }
}

#[test]
fn the_alpha_fades_by_seven_a_frame_after_three_quarters_and_by_twenty_eight_after_nine_tenths() {
    for (alpha, anim, expected) in [
        (100, 0.74, 100),
        (100, 0.75, 100),
        (100, 0.76, 93),
        (5, 0.76, 5),
        (7, 0.76, 0),
        (100, 0.9, 93),
        (100, 0.91, 72),
        (10, 0.91, 0),
        (5, 0.91, 0),
        (28, 0.91, 0),
        (29, 0.91, 1),
    ] {
        let mut world = dancing(8, anim);
        world.floats.extend([0.9; 4]);
        world.actor().alpha = alpha;
        run(&mut world);
        assert_eq!(world.actor().alpha(), expected, "alpha {alpha} at {anim}");
    }
}

#[test]
fn the_end_of_the_dance_hides_the_jinjo_and_sends_it_away() {
    let mut world = dancing(8, 0.5);
    world.passed = vec![0.999];
    world.floats.extend([0.9; 4]);
    world.actor().behaviour.set_has_blob_shadow(true);
    world.actor().lifecycle.set_visible(true);
    let calls = run(&mut world);
    assert!(calls.contains(&"play_animation 9".to_string()));
    assert_eq!(world.actor().territory.kind_state(), 9);
    assert!(!world.actor().behaviour.has_blob_shadow());
    assert!(!world.actor().lifecycle.visible());
}

#[test]
fn the_first_dance_state_goes_on_to_the_second_at_ninety_six_hundredths_or_at_the_end() {
    let mut world = dancing(7, 0.5);
    world.passed = vec![0.96];
    world.floats.extend([0.9; 4]);
    run(&mut world);
    assert_eq!(world.actor().territory.kind_state(), 8);
    // At the end of the animation the first half goes on to the second; only the second half sends the Jinjo away.
    let mut world = dancing(7, 0.5);
    world.passed = vec![0.999];
    world.floats.extend([0.9; 4]);
    let calls = run(&mut world);
    let sent: Vec<&String> = calls
        .iter()
        .filter(|call| call.starts_with("play_animation"))
        .collect();
    assert_eq!(sent, ["play_animation 8"]);
    assert_eq!(world.actor().territory.kind_state(), 8);
}

#[test]
fn the_last_state_starts_the_cutscene_of_a_family_that_completed_and_deletes_the_jinjo() {
    let mut world = facing(9);
    world.actor().behaviour.set_talk_latched(true);
    world.actor().lifecycle.set_kind_latch_2(true);
    world.actor().local.set(JinjoLocal {
        toucher: PlayerSlot(3),
        loop_running: false,
    });
    assert_eq!(
        run(&mut world),
        [
            "update_expression false",
            "jinjo_family 7",
            "set_control_lock 3 0",
            "set_progress_counter 0x6d0 1 4",
            "start_cutscene 0x142 0x84",
            "mark_for_deletion 0",
        ]
    );
    let this = world.actor();
    assert!(!this.behaviour.talk_latched() && !this.lifecycle.kind_latch_2());
}

#[test]
fn the_last_state_gives_the_award_by_the_dialog_when_the_cutscene_is_not_chosen_and_deletes() {
    let mut world = facing(9);
    world.actor().behaviour.set_talk_latched(true);
    assert_eq!(
        run(&mut world),
        [
            "update_expression false",
            "jinjo_family 7",
            "jinjo_family 7",
            "collect_jiggy 0x52 1 false",
            "mark_for_deletion 0",
        ]
    );
    let mut world = facing(9);
    assert_eq!(
        run(&mut world),
        ["update_expression false", "mark_for_deletion 0"]
    );
}

#[test]
fn a_jinjo_below_state_four_turns_when_it_is_more_than_forty_five_degrees_off() {
    for (yaw, turns) in [
        (FACING - 45.0, false),
        (FACING - 46.0, true),
        (FACING + 45.0, false),
        (FACING + 46.0, true),
    ] {
        let mut world = facing(1);
        world.actor().rotation.y = yaw;
        world.floats.push_back(0.9);
        let calls = run(&mut world);
        assert_eq!(
            calls.contains(&"play_animation 4".to_string()),
            turns,
            "yaw {yaw}"
        );
    }
    let mut world = facing(4);
    world.actor().rotation.y = FACING - 90.0;
    assert!(
        !run(&mut world).contains(&"play_animation 4".to_string()),
        "state 4 is not below 4"
    );
}

#[test]
fn the_village_jinjo_is_pushed_clear_of_the_players_and_a_numbered_jinjo_looks_at_the_camera() {
    let mut world = village(1);
    world.actor().rotation.y = FACING;
    world.floats.push_back(0.9);
    assert_eq!(
        run(&mut world),
        ["update_expression false", "push_players_out 10"]
    );
    let mut world = facing(1);
    world.actor().behaviour.set_kind_behaviour_bit_29(true);
    world.camera = Vec3::new(30.0, 0.0, 0.0);
    world.floats.push_back(0.9);
    let calls = run(&mut world);
    assert_eq!(
        calls,
        [
            "update_expression false",
            "camera_position",
            "play_animation 4"
        ]
    );
}

// ============================================================================ the descriptors

#[test]
fn the_descriptors_name_the_overlays_places_and_hooks() {
    let jinjo = super::jinjo_entry::<World>();
    assert_eq!((jinjo.data.overlay.0, jinjo.data.offset), (425, 0x13A4));
    let info = (jinjo.info)();
    assert_eq!(info.actor_id, JINJO);
    assert!(info.first_update.is_some() && info.update.is_some() && info.on_remove.is_some());
    assert!(info.alternative_update.is_some() && info.draw.is_some() && info.on_message.is_some());
    let village = super::village_jinjo_entry::<World>();
    assert_eq!((village.data.overlay.0, village.data.offset), (425, 0x13EC));
    let info = (village.info)();
    assert_eq!(info.actor_id, VILLAGE_JINJO);
    assert!(info.on_remove.is_none(), "the village Jinjo has no removal");
    assert!(info.update.is_some() && info.on_message.is_some());
    let camera = family_cutscene::family_cutscene_entry::<World>();
    assert_eq!((camera.data.overlay.0, camera.data.offset), (515, 0x494));
    let info = (camera.info)();
    assert_eq!(info.actor_id, family_cutscene::FAMILY_CUTSCENE);
    assert!(info.first_update.is_some() && info.update.is_some() && info.on_message.is_some());
}

// ============================================================================ the family cutscene's controller

fn controller(state: u32) -> World {
    let mut actor = Actor {
        marker: Some(MarkerId(0)),
        kind: Some(KindRef(0)),
        ..Actor::default()
    };
    actor.ids.set_actor_id(family_cutscene::FAMILY_CUTSCENE);
    actor.territory.set_kind_state(state);
    let mut world = World::new(actor);
    world.counter = 4;
    world.map = HOUSE;
    world
}

#[test]
fn the_reply_to_the_dialog_ends_the_cutscene_or_makes_the_controller_speak() {
    let mut world = controller(0);
    family_cutscene::on_dialog_reply(&mut world, A, 0x1522, 0);
    assert_eq!(world.take(), ["end_cutscene"]);
    for dialog in [0x1523, 0x1524, 0x1565] {
        family_cutscene::on_dialog_reply(&mut world, A, dialog, 0);
        assert_eq!(world.take(), ["start_state 2"], "{dialog:#x}");
        assert_eq!(world.actor().timer, 1.5);
        world.actor().timer = 0.0;
    }
    family_cutscene::on_dialog_reply(&mut world, A, 0x1521, 0);
    assert!(world.take().is_empty());
}

#[test]
fn the_end_of_a_shot_in_the_village_starts_the_cutscene_in_the_families_house() {
    let mut world = controller(0);
    world.map = MapId(0x142);
    assert_eq!(
        family_cutscene::on_message(&mut world, A, Message::SHOT_END, 0),
        3
    );
    assert_eq!(
        world.take(),
        [
            "progress_counter 0x6d0 4",
            "current_map",
            "cutscene_return_map",
            "start_cutscene_keeping_music 0x145 Some(336) Some(132)",
        ]
    );
}

#[test]
fn the_end_of_a_shot_in_a_house_sets_the_flag_for_the_shot_of_the_family() {
    let mut world = controller(0);
    assert_eq!(
        family_cutscene::on_message(&mut world, A, Message::SHOT_END, 0),
        3
    );
    assert_eq!(
        world.take(),
        [
            "progress_counter 0x6d0 4",
            "current_map",
            "set_progress_flag 926"
        ]
    );
    assert_eq!(
        family_cutscene::on_message(&mut world, A, Message::SHOT_END, 1),
        3
    );
    assert_eq!(world.take(), ["progress_counter 0x6d0 4", "current_map"]);
}

#[test]
fn a_loaded_map_without_the_cutscene_is_not_handled() {
    let mut world = controller(0);
    assert_eq!(
        family_cutscene::on_message(&mut world, A, Message::MAP_LOADED, 0),
        0
    );
    assert_eq!(
        world.take(),
        ["progress_counter 0x6d0 4", "cutscene_runs 0x84"]
    );
}

#[test]
fn a_loaded_map_in_the_village_frames_the_house_from_the_village() {
    let mut world = controller(0);
    world.runs = true;
    world.map = MapId(0x142);
    assert_eq!(
        family_cutscene::on_message(&mut world, A, Message::MAP_LOADED, 0),
        1
    );
    assert_eq!(
        world.take(),
        [
            "progress_counter 0x6d0 4",
            "cutscene_runs 0x84",
            "current_map",
            "enter_pod true 13 0x810"
        ]
    );
}

#[test]
fn the_first_visit_to_a_house_speaks_the_complete_or_the_incomplete_thanks() {
    for (found, flag, dialog) in [
        (5, Some("set_progress_flag 1085"), "0x1524"),
        (4, None, "0x1522"),
    ] {
        let mut world = controller(0);
        world.runs = true;
        world.found = found;
        assert_eq!(
            family_cutscene::on_message(&mut world, A, Message::MAP_LOADED, 0),
            1
        );
        let mut expected = vec![
            "progress_counter 0x6d0 4".to_string(),
            "cutscene_runs 0x84".into(),
            "current_map".into(),
            "enter_pod true 0 0x2830".into(),
            "replace_progress_flag 0x43c true".into(),
            "jinjos_found 4".into(),
            "jinjos_total 4".into(),
        ];
        expected.extend(flag.map(String::from));
        expected.push(format!("start_talk {dialog} 4 18"));
        assert_eq!(world.take(), expected, "found {found}");
    }
}

#[test]
fn a_later_visit_speaks_the_first_thanks_once_with_the_first_familys_own() {
    for (counter, dialog) in [(4, "0x1523 4 18"), (0, "0x1565 4 114")] {
        let mut world = controller(0);
        world.runs = true;
        world.counter = counter;
        world.flags_set.push(0x43C);
        family_cutscene::on_message(&mut world, A, Message::MAP_LOADED, 0);
        let calls = world.take();
        assert_eq!(
            calls[4..],
            [
                "replace_progress_flag 0x43c true".to_string(),
                "replace_progress_flag 0x43d true".into(),
                format!("start_talk {dialog}"),
            ],
            "family {counter}"
        );
        family_cutscene::on_message(&mut world, A, Message::MAP_LOADED, 0);
        assert!(
            !world
                .take()
                .iter()
                .any(|call| call.starts_with("start_talk")),
            "once"
        );
    }
}

#[test]
fn the_ended_dialog_is_the_reply_of_its_two_halves() {
    let mut world = controller(0);
    assert_eq!(
        family_cutscene::on_message(&mut world, A, Message::DIALOG_ENDED, 0x1522_0005),
        1
    );
    assert_eq!(world.take(), ["end_cutscene"]);
    assert_eq!(
        family_cutscene::on_message(&mut world, A, Message::DIALOG_ENDED, 0x1523_0000),
        1
    );
    assert_eq!(world.take(), ["start_state 2"]);
    assert_eq!(
        family_cutscene::on_message(&mut world, A, Message(0x55), 0),
        0
    );
}

#[test]
fn the_house_of_the_family_is_shown_and_the_other_part_hidden() {
    let mut world = controller(0);
    family_cutscene::show_family_house(&mut world);
    assert_eq!(
        world.take(),
        ["current_map", "set_map_part 9 0", "set_map_part 6 1"]
    );
    world.map = MapId(0x142);
    family_cutscene::show_family_house(&mut world);
    assert_eq!(world.take(), ["current_map"]);
}

#[test]
fn the_first_update_in_a_house_sends_the_village_jinjos_while_the_cutscene_runs() {
    let mut world = controller(0);
    world.runs = true;
    world.found = 4;
    // A village Jinjo whose message hook records what it gets.
    let mut other = Actor {
        kind: Some(KindRef(0)),
        ..Actor::default()
    };
    other.ids.set_actor_id(VILLAGE_JINJO);
    other.behaviour.set_accepts_messages(true);
    let slot = world.framework.actors.push();
    *world.framework.actors.get_mut(slot) = other;
    world.info.on_message = Some(|world, actor, message, argument| {
        world.log(format!("message {} {:#x} {argument}", actor.0, message.0));
        1
    });
    family_cutscene::first_update(&mut world, A);
    let calls = world.take();
    assert_eq!(
        calls[calls.len() - 2..],
        [
            "cutscene_runs 0x84".to_string(),
            "message 1 0x7e 0".to_string()
        ]
    );
}

#[test]
fn the_first_update_sends_nothing_for_a_complete_family_and_plays_the_fanfare_without_the_cutscene()
{
    let mut world = controller(0);
    world.runs = true;
    family_cutscene::first_update(&mut world, A);
    assert_eq!(world.take().last().expect("a call"), "cutscene_runs 0x84");
    world.runs = false;
    family_cutscene::first_update(&mut world, A);
    assert_eq!(world.take().last().expect("a call"), "set_theme_phase 0x12");
    world.found = 4;
    family_cutscene::first_update(&mut world, A);
    assert_eq!(world.take().last().expect("a call"), "cutscene_runs 0x84");
}

#[test]
fn a_family_of_one_still_sends_the_village_jinjos_when_complete() {
    let mut world = controller(0);
    world.runs = true;
    world.total = 1;
    world.found = 1;
    let mut other = Actor {
        kind: Some(KindRef(0)),
        ..Actor::default()
    };
    other.ids.set_actor_id(VILLAGE_JINJO);
    other.behaviour.set_accepts_messages(true);
    let slot = world.framework.actors.push();
    *world.framework.actors.get_mut(slot) = other;
    world.info.on_message = Some(|world, _, _, _| {
        world.log("message".into());
        1
    });
    family_cutscene::first_update(&mut world, A);
    assert_eq!(world.take().last().expect("a call"), "message");
}

#[test]
fn the_speaking_state_gives_the_jiggy_and_waits_and_the_waiting_state_ends_the_cutscene() {
    let mut world = controller(2);
    world.actor().timer = 5.0;
    family_cutscene::update(&mut world, A);
    assert!(world.take().is_empty());
    assert_eq!(world.actor().timer, 4.5);
    world.actor().timer = 0.2;
    family_cutscene::update(&mut world, A);
    assert_eq!(
        world.take(),
        ["current_map", "collect_jiggy 0x55 1 false", "start_state 3"]
    );
    assert_eq!(world.actor().timer, 2.5);
    let mut world = controller(3);
    world.actor().timer = 0.2;
    family_cutscene::update(&mut world, A);
    assert_eq!(world.take(), ["end_cutscene"]);
    let mut world = controller(1);
    family_cutscene::update(&mut world, A);
    assert!(world.take().is_empty());
}

#[test]
fn the_first_dance_state_drifts_from_just_above_a_tenth_and_turns_only_below_a_fifth() {
    for (anim, drifts, turns) in [
        (0.095, false, true),
        (0.1, false, true),
        (0.105, true, true),
        (0.195, true, true),
        (0.2, true, false),
        (0.205, true, false),
        (0.25, true, false),
    ] {
        let mut world = dancing(7, anim);
        world.floats.extend([0.5; 4]);
        let calls = run(&mut world);
        assert_eq!(
            calls.contains(&"main_player_velocity".to_string()),
            drifts,
            "drift at {anim}"
        );
        assert_eq!(world.actor().rotation.y != FACING, turns, "turn at {anim}");
    }
}

#[test]
fn a_jinjo_on_its_target_takes_the_yaw_of_zero() {
    // The target and the Jinjo at one place have no yaw between them: the original stores 0.0, which is just over 45
    // degrees from the Jinjo's yaw, so it turns (a yaw of 0.01 would be just under).
    let mut world = facing(1);
    world.actor().position = Vec3::ZERO;
    world.actor().rotation.y = 45.005;
    world.floats.push_back(0.9);
    assert!(run(&mut world).contains(&"play_animation 4".to_string()));
}
