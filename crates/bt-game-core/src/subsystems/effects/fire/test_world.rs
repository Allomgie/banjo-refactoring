//! A world for the unit tests of the fire kinds: a few actors with markers, the data blocks in plain fields, the
//! services logged by name (the order of calls is behaviour) and answered from scripts.

use super::flamer::FlamerServices;
use super::static_torch::{TorchFlameStart, TorchServices};
use super::{FireBlocks, FireFlame, FireServices, FireSoundLimiter, FireState, FlamerState};
use crate::actors::framework::array::{Actor, ActorIndex, Actors};
use crate::actors::framework::deferred::DeferredCalls;
use crate::actors::framework::kind::{ActorId, ActorInfo, KindRef};
use crate::actors::framework::markers::MarkerId;
use crate::actors::framework::messages::Message;
use crate::actors::framework::world::{ActorWorld, DeferredWorld, Framework};
use bt_audio::sfx::SourceId;
use bt_core::math::color::IntRgb;
use bt_core::math::rng::Rng;
use bt_core::math::vec3::Vec3;
use bt_core::time::FrameTime;
use bt_render::gfx::display_list::DisplayList;
use std::collections::VecDeque;

/// The first actor (the one under test).
pub const ACTOR: ActorIndex = ActorIndex(0);
/// The second actor (a victim, a fire, a source).
pub const OTHER: ActorIndex = ActorIndex(1);
/// The third actor.
pub const THIRD: ActorIndex = ActorIndex(2);

/// The world of the tests.
pub struct TestWorld {
    pub framework: Framework,
    pub deferred: DeferredCalls<TestWorld>,
    pub rng: Rng,
    pub time: FrameTime,
    pub fire: FireState,
    pub limiter: FireSoundLimiter,
    pub flamer: FlamerState,
    pub point: Vec3,
    pub flame_exists: bool,
    /// The calls, by name and arguments.
    pub log: Vec<String>,
    /// What `lights_on` answers.
    pub lights: bool,
    /// What `victim_dying` answers.
    pub dying: bool,
    /// The answers of `sphere_visible`.
    pub visible: VecDeque<bool>,
    /// The source the sound lookup answers.
    pub source_answer: u8,
    /// The answers of `surface_points`: the points, then the count it returns.
    pub surfaces: VecDeque<(Vec<Vec3>, i32)>,
    pub spawn_ok: bool,
    pub map: i32,
}

impl TestWorld {
    pub fn new() -> TestWorld {
        let mut deferred = DeferredCalls::default();
        deferred.allocate();
        let mut framework = Framework {
            actors: Actors::from_actors((0..4).map(|_| Actor::default()).collect()),
            ..Framework::default()
        };
        for number in 0..4u8 {
            let marker = MarkerId(number);
            framework
                .actors
                .get_mut(ActorIndex(usize::from(number)))
                .marker = Some(marker);
            framework
                .markers
                .get_mut(marker)
                .set_actor_index(ActorIndex(usize::from(number)));
        }
        TestWorld {
            framework,
            deferred,
            rng: Rng::new(),
            time: FrameTime::from_parts(0.5, 1),
            fire: FireState::default(),
            limiter: FireSoundLimiter::default(),
            flamer: FlamerState::default(),
            point: Vec3::ZERO,
            flame_exists: true,
            log: Vec::new(),
            lights: true,
            dying: false,
            visible: VecDeque::new(),
            source_answer: 5,
            surfaces: VecDeque::new(),
            spawn_ok: true,
            map: 0,
        }
    }

    /// The names of the logged calls.
    pub fn calls(&self) -> Vec<&str> {
        self.log
            .iter()
            .map(|entry| entry.split('(').next().unwrap_or(entry))
            .collect()
    }

    /// An actor, to change.
    pub fn actor(&mut self, actor: ActorIndex) -> &mut Actor {
        self.framework.actors.get_mut(actor)
    }

    fn rec(&mut self, entry: impl Into<String>) {
        self.log.push(entry.into());
    }
}

impl ActorWorld for TestWorld {
    fn framework(&self) -> &Framework {
        &self.framework
    }
    fn framework_mut(&mut self) -> &mut Framework {
        &mut self.framework
    }
    fn kind_info(&mut self, _: KindRef) -> &ActorInfo<Self> {
        unreachable!("the tests make no kind")
    }
    fn kind_of(&mut self, _: ActorId) -> Option<KindRef> {
        unreachable!("the tests make no kind")
    }
}

impl DeferredWorld for TestWorld {
    fn deferred(&self) -> &DeferredCalls<Self> {
        &self.deferred
    }
    fn deferred_mut(&mut self) -> &mut DeferredCalls<Self> {
        &mut self.deferred
    }
}

impl FireBlocks for TestWorld {
    fn allocate_fire_state(&mut self, _: ActorIndex, capacity: usize) {
        self.rec(format!("allocate_fire_state({capacity})"));
        self.fire = FireState::default();
    }
    fn fire_state(&mut self, _: ActorIndex) -> &mut FireState {
        &mut self.fire
    }
    fn limiter_state(&mut self, _: ActorIndex) -> &mut FireSoundLimiter {
        &mut self.limiter
    }
    fn flamer_state(&mut self, _: ActorIndex) -> &mut FlamerState {
        &mut self.flamer
    }
}

impl FireServices for TestWorld {
    fn first_actor_of_id(&mut self, id: i32) -> Option<MarkerId> {
        self.rec(format!("first_actor_of_id({id:#x})"));
        None
    }
    fn rng_mut(&mut self) -> &mut Rng {
        &mut self.rng
    }
    fn frame_time(&self) -> &FrameTime {
        &self.time
    }
    fn current_map(&mut self) -> i32 {
        self.map
    }
    fn progress_value(&mut self, index: i32) -> i32 {
        self.rec(format!("progress_value({index})"));
        0
    }
    fn main_player(&mut self) -> i32 {
        self.rec("main_player()");
        0
    }
    fn player_in_pool(&mut self, player: i32) -> bool {
        self.rec(format!("player_in_pool({player})"));
        true
    }
    fn player_under_water(&mut self, player: i32) -> bool {
        self.rec(format!("player_under_water({player})"));
        false
    }
    fn player_wading(&mut self, player: i32) -> bool {
        self.rec(format!("player_wading({player})"));
        true
    }
    fn player_near_actor(&mut self, actor: ActorIndex, distance: i32) -> bool {
        self.rec(format!("player_near_actor({}, {distance})", actor.0));
        true
    }
    fn player_state_query(&mut self, player: i32, query: i32) -> i32 {
        self.rec(format!("player_state_query({player}, {query:#x})"));
        2
    }
    fn steam_burst(&mut self, actor: ActorIndex, scale: f32) {
        self.rec(format!("steam_burst({}, {scale})", actor.0));
    }
    fn camera_position(&mut self) -> Vec3 {
        self.rec("camera_position()");
        Vec3::new(0.0, 0.0, 100.0)
    }
    fn listener_position(&mut self) -> Vec3 {
        self.rec("listener_position()");
        Vec3::ZERO
    }
    fn main_player_position(&mut self) -> Vec3 {
        self.rec("main_player_position()");
        Vec3::ZERO
    }
    fn actor_sphere_visible(&mut self, actor: ActorIndex, radius: f32) -> bool {
        self.rec(format!("actor_sphere_visible({}, {radius})", actor.0));
        self.visible.pop_front().unwrap_or(true)
    }
    fn player_near_point(&mut self, actor: ActorIndex, distance: i32) -> bool {
        self.rec(format!("player_near_point({}, {distance})", actor.0));
        true
    }
    fn zone_shows(&mut self, actor: ActorIndex) -> bool {
        self.rec(format!("zone_shows({})", actor.0));
        true
    }
    fn allocate_light(&mut self) -> i32 {
        self.rec("allocate_light()");
        7
    }
    fn set_light_kind(&mut self, light: i32, kind: i32) {
        self.rec(format!("set_light_kind({light}, {kind})"));
    }
    fn set_light_radii(&mut self, light: i32, inner: f32, outer: f32) {
        self.rec(format!("set_light_radii({light}, {inner}, {outer})"));
    }
    fn set_light_position(&mut self, light: i32, position: &Vec3) {
        self.rec(format!("set_light_position({light}, {position:?})"));
    }
    fn set_light_colour(&mut self, light: i32, colour: &IntRgb) {
        self.rec(format!("set_light_colour({light}, {colour:?})"));
    }
    fn fade_out_light(&mut self, light: i32, duration: f32, flags: i32) -> i32 {
        self.rec(format!("fade_out_light({light}, {duration}, {flags})"));
        0
    }
    fn loop_sound_at(&mut self, actor: ActorIndex, source: u8, sounds: bool) -> u8 {
        let position = self.actor(actor).position;
        self.rec(format!("loop_sound_at({source}, {position:?}, {sounds})"));
        self.source_answer
    }
    fn set_source_range(&mut self, source: u8, near: f32, far: f32) {
        self.rec(format!("set_source_range({source}, {near}, {far})"));
    }
    fn play_source(&mut self, source: u8) {
        self.rec(format!("play_source({source})"));
    }
    fn stop_loop_sound(&mut self, actor: ActorIndex) {
        self.rec(format!("stop_loop_sound({})", actor.0));
    }
    fn set_update_bit(&mut self, actor: ActorIndex, on: bool) {
        self.rec(format!("set_update_bit({}, {on})", actor.0));
    }
    fn sprite(&mut self, id: i32) -> i32 {
        self.rec(format!("sprite({id:#x})"));
        id
    }
    fn set_combine_mode(&mut self, mode: i32) {
        self.rec(format!("set_combine_mode({mode})"));
    }
    fn begin_batch(&mut self, _: &mut DisplayList, sprite: i32) {
        self.rec(format!("begin_batch({sprite:#x})"));
    }
    fn set_batch_culling(&mut self, mode: i32) {
        self.rec(format!("set_batch_culling({mode})"));
    }
    fn draw_billboard(
        &mut self,
        _: &mut DisplayList,
        frame: i32,
        flip: i16,
        position: &Vec3,
        scale: &Vec3,
        alpha: i32,
    ) {
        self.rec(format!(
            "draw_billboard({frame}, {flip}, {position:?}, {scale:?}, {alpha:#x})"
        ));
    }
    fn end_batch(&mut self, _: &mut DisplayList) {
        self.rec("end_batch()");
    }
    fn fire_light_colour(&self) -> IntRgb {
        IntRgb {
            r: 200,
            g: 100,
            b: 50,
        }
    }
}

impl FlamerServices for TestWorld {
    fn lights_on(&mut self) -> bool {
        self.rec("lights_on()");
        self.lights
    }
    fn victim_dying(&mut self, victim: ActorIndex) -> bool {
        self.rec(format!("victim_dying({})", victim.0));
        self.dying
    }
    fn victim_radius(&mut self, victim: ActorIndex) -> f32 {
        self.rec(format!("victim_radius({})", victim.0));
        120.0
    }
    fn victim_sphere(&mut self, victim: ActorIndex, centre: &mut Vec3) -> f32 {
        self.rec(format!("victim_sphere({})", victim.0));
        *centre = Vec3::new(1.0, 2.0, 3.0);
        80.0
    }
    fn loop_sound_in_range(&mut self, actor: ActorIndex, position: &Vec3) {
        self.rec(format!("loop_sound_in_range({}, {position:?})", actor.0));
    }
    fn remove_marker_actor(&mut self, marker: MarkerId) {
        self.rec(format!("remove_marker_actor({})", marker.0));
    }
    fn surface_points(
        &mut self,
        _: ActorIndex,
        victim: Option<ActorIndex>,
        density: i32,
        wanted: i32,
        cursor: &mut i32,
        points: &mut Vec<Vec3>,
    ) -> i32 {
        self.rec(format!(
            "surface_points({:?}, {density}, {wanted}, {cursor})",
            victim.map(|v| v.0)
        ));
        let (found, count) = self.surfaces.pop_front().unwrap_or_default();
        *points = found;
        *cursor += 1;
        count
    }
    fn send_message(&mut self, actor: ActorIndex, message: Message, argument: i32) {
        self.rec(format!(
            "send_message({}, {:#x}, {argument})",
            actor.0, message.0
        ));
    }
    fn send_message_to_marker(&mut self, marker: MarkerId, message: Message, argument: i32) {
        self.rec(format!(
            "send_message_to_marker({}, {:#x}, {argument})",
            marker.0, message.0
        ));
    }
    fn actor_of_marker(&mut self, marker: MarkerId) -> Option<ActorIndex> {
        self.rec(format!("actor_of_marker({})", marker.0));
        Some(ActorIndex(usize::from(marker.0)))
    }
    fn spawn_actor_at(&mut self, id: ActorId, at: ActorIndex) -> Option<ActorIndex> {
        self.rec(format!("spawn_actor_at({:#x}, {})", id.0, at.0));
        self.spawn_ok.then_some(THIRD)
    }
    fn block_sphere_visible(&mut self, actor: ActorIndex, centre: &Vec3, radius: f32) -> bool {
        self.rec(format!(
            "block_sphere_visible({}, {centre:?}, {radius})",
            actor.0
        ));
        self.visible.pop_front().unwrap_or(true)
    }
    fn flamer_light_colour(&self) -> IntRgb {
        IntRgb {
            r: 255,
            g: 128,
            b: 0,
        }
    }
}

impl TorchServices for TestWorld {
    fn torch_point(&mut self, _: ActorIndex) -> &mut Vec3 {
        &mut self.point
    }
    fn draw_actor(&mut self, actor: ActorIndex, _: &mut DisplayList) {
        self.rec(format!("draw_actor({})", actor.0));
    }
    fn bone_position(&mut self, bone: i32) -> Vec3 {
        self.rec(format!("bone_position({bone})"));
        Vec3::new(1.0, 2.0, 3.0)
    }
    fn has_flame(&mut self, _: ActorIndex) -> bool {
        self.rec("has_flame()");
        self.flame_exists
    }
    fn draw_flame(&mut self, actor: ActorIndex, _: &mut DisplayList) {
        self.rec(format!("draw_flame({})", actor.0));
    }
    fn update_flame(&mut self, actor: ActorIndex, point: &Vec3) {
        self.rec(format!("update_flame({}, {point:?})", actor.0));
    }
    fn free_flame(&mut self, actor: ActorIndex) {
        self.rec(format!("free_flame({})", actor.0));
    }
    fn create_flame(&mut self, actor: ActorIndex, block: i32, particles: i32, sprite: i32) {
        self.rec(format!(
            "create_flame({}, {block}, {particles}, {sprite:#x})",
            actor.0
        ));
    }
    fn start_flame(&mut self, actor: ActorIndex, position: &Vec3, start: &TorchFlameStart) {
        self.rec(format!("start_flame({}, {position:?}, {start:?})", actor.0));
    }
    fn poke_player(&mut self, position: &Vec3, radius: f32, low: f32, high: f32) {
        self.rec(format!(
            "poke_player({position:?}, {radius}, {low}, {high})"
        ));
    }
    fn loop_sound_with_table(&mut self, actor: ActorIndex, position: &Vec3) {
        self.rec(format!("loop_sound_with_table({}, {position:?})", actor.0));
    }
    fn finish_source(&mut self, source: SourceId) {
        self.rec(format!("finish_source({})", source.0));
    }
}

/// A flame with a frame and a point height, for the ageing tests.
pub fn flame(frame: f32, rise_speed: i16, y: i16) -> FireFlame {
    let mut flame = FireFlame {
        frame,
        rise_speed,
        ..FireFlame::default()
    };
    flame.point.y = y;
    flame
}
