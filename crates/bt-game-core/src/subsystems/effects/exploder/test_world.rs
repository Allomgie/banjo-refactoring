//! A world for the unit tests of the exploders: a few actors with markers, the data blocks in
//! plain fields, the services logged by name (the order of calls is behaviour) and answered from
//! scripts (the frame times, the random draws, the casts).

use super::kind::{ExploderHead, ExploderPieces, ImpactSound};
use super::skeleton::{SkeletonExplosion, SkeletonPieces};
use super::{ExploderBlocks, ExploderData, ExploderServices, PoseRef, RayHit};
use crate::actors::framework::array::{Actor, ActorIndex, Actors};
use crate::actors::framework::components::BoneMatricesId;
use crate::actors::framework::deferred::DeferredCalls;
use crate::actors::framework::kind::{ActorId, ActorInfo, KindRef};
use crate::actors::framework::markers::MarkerId;
use crate::actors::framework::messages::Message;
use crate::actors::framework::world::{ActorWorld, DeferredWorld, Framework};
use crate::subsystems::combat::freeze::chunks::BoneListRef;
use bt_assets::model::skeleton::Skeleton;
use bt_core::math::matrix::Mat4;
use bt_core::math::trig::{ARCSINE_INDEX_WORDS, ArcsineIndex, SINE_TABLE_LEN, SineTable};
use bt_core::math::vec3::Vec3;
use bt_render::particles::manager::EmitterId;
use std::collections::VecDeque;

/// The first actor.
pub const ACTOR: ActorIndex = ActorIndex(0);
/// The source actor.
pub const SOURCE: ActorIndex = ActorIndex(1);

/// Installs a sine table that the tests compute.
fn install_sine_table() {
    let words: Vec<u32> = (0..SINE_TABLE_LEN)
        .map(|k| {
            let exact = match k {
                0 | 1024 => Some(0.0),
                512 => Some(1.0),
                1536 => Some(-1.0),
                _ => None,
            };
            exact
                .unwrap_or_else(|| (k as f32 * std::f32::consts::TAU / SINE_TABLE_LEN as f32).sin())
                .to_bits()
        })
        .collect();
    SineTable::from_words(&words).expect("2048 words").install();
    install_arcsine_index(&words);
}

/// A synthetic arcsine index over the synthetic sine table (one range, 512 steps over 0 to 1): it
/// is not the game's table, only enough for the Euler angles of the unit tests.
fn install_arcsine_index(sine: &[u32]) {
    // The layout of the index: 65 bucket bytes (the last two refined), the ranges at 0x84, the cells
    // at 0xF4.
    let mut words = vec![0u32; ARCSINE_INDEX_WORDS];
    let put_byte = |words: &mut [u32], offset: usize, value: u8| {
        let shift = 24 - 8 * (offset % 4);
        words[offset / 4] = (words[offset / 4] & !(0xFF << shift)) | (u32::from(value) << shift);
    };
    for bucket in 63..65 {
        put_byte(&mut words, bucket, 0xFF);
    }
    words[0x84 / 4 + 2] = 9;
    for index in 0..=513usize {
        let argument = index as f32 / 512.0;
        let cell = (0..512usize)
            .rev()
            .find(|&c| f32::from_bits(sine[c]) <= argument)
            .unwrap_or(0)
            .min(511);
        let offset = 0xF4 + 2 * index;
        let shift = 16 - 16 * ((offset / 2) % 2);
        words[offset / 4] = (words[offset / 4] & !(0xFFFF << shift)) | ((cell as u32) << shift);
    }
    ArcsineIndex::from_words(&words)
        .expect("a synthetic index")
        .install();
}

/// A skeleton of `count` joints with bone ids 10, 11, ...
pub fn skeleton_of(count: usize) -> Skeleton {
    let mut bytes = Vec::new();
    bytes.extend_from_slice(&2.0f32.to_be_bytes());
    bytes.extend_from_slice(&(count as i16).to_be_bytes());
    bytes.extend_from_slice(&[0, 0]);
    for n in 0..count {
        for value in [n as f32, 0.0, 0.0] {
            bytes.extend_from_slice(&value.to_be_bytes());
        }
        bytes.extend_from_slice(&(10 + n as i16).to_be_bytes());
        bytes.extend_from_slice(&(-1i16).to_be_bytes());
    }
    Skeleton::parse(&bytes).expect("a skeleton")
}

/// The world of the tests.
pub struct TestWorld {
    /// A bone count the model's skeleton and the instance report instead of the pieces' number.
    pub bones: Option<i32>,
    /// Whether `bone_position` finds no position.
    pub no_bone_position: bool,
    pub framework: Framework,
    pub deferred: DeferredCalls<TestWorld>,
    pub head: ExploderHead,
    pub pieces: ExploderPieces,
    pub skeleton_pieces: SkeletonPieces,
    pub explosion: SkeletonExplosion,
    pub table: Vec<ImpactSound>,
    /// The calls, by name and arguments.
    pub log: Vec<String>,
    /// The answers of `frame_delta`, then `delta`.
    pub deltas: VecDeque<f32>,
    pub delta: f32,
    pub parity: i32,
    /// The answers of `random_between`, then its low bound.
    pub randoms: VecDeque<f32>,
    pub sphere: VecDeque<Option<Vec3>>,
    pub rays: VecDeque<Option<RayHit>>,
    pub animation: Option<u32>,
    pub model_flag: bool,
    pub spawn_ok: bool,
    pub message_answer: i32,
    pub reply: Vec3,
}

impl TestWorld {
    pub fn new() -> TestWorld {
        install_sine_table();
        let mut deferred = DeferredCalls::default();
        deferred.allocate();
        let mut actors = vec![Actor::default(), Actor::default(), Actor::default()];
        for (n, actor) in actors.iter_mut().enumerate() {
            actor.marker = Some(MarkerId(n as u8));
            actor.scale = 1.0;
        }
        TestWorld {
            bones: None,
            no_bone_position: false,
            framework: Framework {
                actors: Actors::from_actors(actors),
                ..Framework::default()
            },
            deferred,
            head: ExploderHead::default(),
            pieces: ExploderPieces::default(),
            skeleton_pieces: SkeletonPieces::default(),
            explosion: SkeletonExplosion::default(),
            table: Vec::new(),
            log: Vec::new(),
            deltas: VecDeque::new(),
            delta: 0.5,
            parity: 0,
            randoms: VecDeque::new(),
            sphere: VecDeque::new(),
            rays: VecDeque::new(),
            animation: None,
            model_flag: false,
            spawn_ok: true,
            message_answer: 0,
            reply: Vec3::new(7.0, 0.0, 0.0),
        }
    }

    /// The names of the logged calls.
    pub fn calls(&self) -> Vec<&str> {
        self.log
            .iter()
            .map(|entry| entry.split('(').next().unwrap_or(entry))
            .collect()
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

impl ExploderBlocks for TestWorld {
    fn exploder_head(&mut self, _: ActorIndex) -> &mut ExploderHead {
        &mut self.head
    }
    fn exploder_pieces(&mut self, _: ActorIndex) -> &mut ExploderPieces {
        &mut self.pieces
    }
    fn resize_exploder_pieces(&mut self, _: ActorIndex, count: usize) {
        self.rec(format!("resize_exploder_pieces({count})"));
        self.pieces.0.resize(count, Default::default());
    }
    fn skeleton_pieces(&mut self, _: ActorIndex) -> &mut SkeletonPieces {
        &mut self.skeleton_pieces
    }
    fn resize_skeleton_pieces(&mut self, _: ActorIndex, count: usize) {
        self.rec(format!("resize_skeleton_pieces({count})"));
        self.skeleton_pieces.0.resize(count, Default::default());
    }
    fn skeleton_explosion(&mut self, _: ActorIndex) -> &mut SkeletonExplosion {
        &mut self.explosion
    }
}

impl ExploderData for TestWorld {
    fn impact_sound_row(&self, index: usize) -> Option<ImpactSound> {
        self.table.get(index).copied()
    }
}

impl ExploderServices for TestWorld {
    fn frame_delta(&mut self) -> f32 {
        let delta = self.deltas.pop_front().unwrap_or(self.delta);
        self.rec(format!("frame_delta({delta})"));
        delta
    }
    fn frame_parity(&mut self, divisor: i32) -> i32 {
        self.rec(format!("frame_parity({divisor})"));
        self.parity
    }
    fn random_between(&mut self, low: f32, high: f32) -> f32 {
        self.rec(format!("random_between({low}, {high})"));
        self.randoms.pop_front().unwrap_or(low)
    }
    fn sphere_cast(&mut self, from: &Vec3, to: &Vec3, filter: u32, radius: f32) -> Option<Vec3> {
        self.rec(format!(
            "sphere_cast({from:?}, {to:?}, {filter:#x}, {radius})"
        ));
        self.sphere.pop_front().flatten()
    }
    fn ray_cast(&mut self, from: &Vec3, to: &Vec3, filter: u32) -> Option<RayHit> {
        self.rec(format!("ray_cast({from:?}, {to:?}, {filter:#x})"));
        self.rays.pop_front().flatten()
    }
    fn set_default_sound(&mut self, sound: i32) {
        self.rec(format!("set_default_sound({sound})"));
    }
    fn set_default_pitch(&mut self, pitch: f32) {
        self.rec(format!("set_default_pitch({pitch})"));
    }
    fn set_default_volume(&mut self, volume: i32) {
        self.rec(format!("set_default_volume({volume})"));
    }
    fn play_impact_sound(&mut self, positional: i32, position: &Vec3) {
        self.rec(format!("play_impact_sound({positional}, {position:?})"));
    }
    fn play_bounce_sound(&mut self, _: ActorIndex, position: &Vec3, set: u8) {
        self.rec(format!("play_bounce_sound({set}, {position:?})"));
    }
    fn dust_emitter(&mut self, slot: i32) -> EmitterId {
        self.rec(format!("dust_emitter({slot})"));
        EmitterId(5)
    }
    fn run_dust_script(&mut self, emitter: EmitterId, position: &Vec3, scale: f32, kind: u8) {
        self.rec(format!(
            "run_dust_script({}, {position:?}, {scale}, {kind})",
            emitter.0
        ));
    }
    fn start_shake_at(&mut self, amplitude: f32, decay: f32, at: &Vec3) {
        self.rec(format!("start_shake_at({amplitude}, {decay}, {at:?})"));
    }
    fn start_rumble(&mut self, channel: usize, intensity: f32, duration: f32) {
        self.rec(format!("start_rumble({channel}, {intensity}, {duration})"));
    }
    fn new_model_instance(&mut self) -> BoneMatricesId {
        self.rec("new_model_instance()");
        BoneMatricesId::from_raw(9).expect("non-zero")
    }
    fn free_model_instance(&mut self, id: BoneMatricesId) {
        self.rec(format!("free_model_instance({})", id.0));
    }
    fn instance_bones(&mut self, _: BoneMatricesId) -> BoneListRef {
        self.rec("instance_bones()");
        BoneListRef(1)
    }
    fn instance_bone_count(&mut self, _: BoneMatricesId) -> i32 {
        self.rec("instance_bone_count()");
        self.bones.unwrap_or(self.pieces.0.len() as i32)
    }
    fn set_instance_skeleton(&mut self, _: BoneMatricesId, _: &Skeleton) {
        self.rec("set_instance_skeleton()");
    }
    fn set_bone_matrix(&mut self, _: BoneListRef, _: &Skeleton, bone: i32, _: &Mat4) {
        self.rec(format!("set_bone_matrix({bone})"));
    }
    fn bone_matrix(&mut self, _: BoneListRef, _: &Skeleton, bone: i32) -> Option<Mat4> {
        self.rec(format!("bone_matrix({bone})"));
        Some(Mat4::default())
    }
    fn bone_position(&mut self, _: BoneListRef, _: &Skeleton, bone: i32) -> Option<Vec3> {
        self.rec(format!("bone_position({bone})"));
        if self.no_bone_position {
            return None;
        }
        Some(Vec3::new(bone as f32, 0.0, 0.0))
    }
    fn use_bone_list(&mut self, _: BoneListRef) {
        self.rec("use_bone_list()");
    }
    fn set_section(&mut self, index: i32, shown: u8) {
        self.rec(format!("set_section({index}, {shown})"));
    }
    fn set_section_list(&mut self, count: i32, values: &[i32]) {
        self.rec(format!("set_section_list({count}, {})", values.len()));
    }
    fn set_light_group(&mut self, group: u8, alpha: u8) {
        self.rec(format!("set_light_group({group}, {alpha})"));
    }
    fn skeleton_of_model(&mut self, model: i32) -> Skeleton {
        self.rec(format!("skeleton_of_model({model})"));
        match self.bones {
            Some(count) if count >= 0 => skeleton_of(count as usize),
            Some(count) => {
                let mut bytes = 2.0f32.to_be_bytes().to_vec();
                bytes.extend_from_slice(&(count as i16).to_be_bytes());
                bytes.extend_from_slice(&[0, 0]);
                Skeleton::parse(&bytes).expect("a skeleton without bones")
            }
            None => skeleton_of(self.pieces.0.len().max(self.skeleton_pieces.0.len()).max(2)),
        }
    }
    fn actor_model(&mut self, _: ActorIndex) -> i32 {
        self.rec("actor_model()");
        77
    }
    fn set_models(&mut self, _: ActorIndex, model: u16, animation: u16) {
        self.rec(format!("set_models({model}, {animation})"));
    }
    fn model_has_flag(&mut self, model: i32) -> bool {
        self.rec(format!("model_has_flag({model})"));
        self.model_flag
    }
    fn animation_of(&mut self, _: ActorIndex) -> Option<u32> {
        self.rec("animation_of()");
        self.animation
    }
    fn pose_of(&mut self, animation: u32) -> PoseRef {
        self.rec(format!("pose_of({animation})"));
        PoseRef(animation)
    }
    fn copy_pose_to_instance(&mut self, _: BoneMatricesId, _: &Skeleton, _: PoseRef) {
        self.rec("copy_pose_to_instance()");
    }
    fn apply_pose_to_instance(&mut self, _: BoneMatricesId, _: &Skeleton, _: PoseRef) {
        self.rec("apply_pose_to_instance()");
    }
    fn pose_points(&mut self, pose: PoseRef) -> PoseRef {
        self.rec("pose_points()");
        pose
    }
    fn pose_point(&mut self, _: PoseRef, bone: i32) -> Vec3 {
        self.rec(format!("pose_point({bone})"));
        Vec3::ZERO
    }
    fn actor_of_marker(&mut self, marker: MarkerId) -> ActorIndex {
        self.rec(format!("actor_of_marker({})", marker.0));
        ActorIndex(usize::from(marker.0))
    }
    fn spawn_at_source(&mut self, actor_id: u16, source: ActorIndex) -> Option<ActorIndex> {
        self.rec(format!("spawn_at_source({actor_id:#x}, {})", source.0));
        self.spawn_ok.then_some(ACTOR)
    }
    fn spawn_at_point(&mut self, actor_id: u16, position: &Vec3, yaw: i32) -> Option<ActorIndex> {
        self.rec(format!(
            "spawn_at_point({actor_id:#x}, {position:?}, {yaw})"
        ));
        self.spawn_ok.then_some(ACTOR)
    }
    fn copy_lighting_options(&mut self, to: ActorIndex, from: ActorIndex) {
        self.rec(format!("copy_lighting_options({}, {})", to.0, from.0));
    }
    fn start_state(&mut self, _: ActorIndex, state: i32) {
        self.rec(format!("start_state({state})"));
    }
    fn fade_out(&mut self, _: ActorIndex) {
        self.rec("fade_out()");
    }
    fn set_draw_layer(&mut self, _: ActorIndex, layer: i32) {
        self.rec(format!("set_draw_layer({layer})"));
    }
    fn make_uncollidable(&mut self, actor: ActorIndex) {
        self.rec(format!("make_uncollidable({})", actor.0));
    }
    fn remove_actor(&mut self, actor: ActorIndex) {
        self.rec(format!("remove_actor({})", actor.0));
    }
    fn model_centre(&mut self, _: ActorIndex) -> Vec3 {
        self.rec("model_centre()");
        Vec3::new(1.0, 2.0, 3.0)
    }
    fn set_reply_marker(&mut self, actor: ActorIndex) {
        self.rec(format!("set_reply_marker({})", actor.0));
    }
    fn send_message(&mut self, actor: ActorIndex, message: Message, argument: i32) -> i32 {
        self.rec(format!(
            "send_message({}, {:#x}, {argument})",
            actor.0, message.0
        ));
        self.message_answer
    }
    fn send_message_to_marker(&mut self, marker: MarkerId, message: Message, argument: i32) {
        self.rec(format!(
            "send_message_to_marker({}, {:#x}, {argument})",
            marker.0, message.0
        ));
    }
    fn reply_vector(&mut self) -> Vec3 {
        self.rec("reply_vector()");
        self.reply
    }
    fn draw_with_message_list(&mut self, _: ActorIndex) {
        self.rec("draw_with_message_list()");
    }
    fn pre_draw(&mut self, _: ActorIndex) {
        self.rec("pre_draw()");
    }
}

impl TestWorld {
    /// The first actor, to change.
    pub fn actors_mut_for_test(&mut self) -> &mut Actor {
        self.framework.actors.get_mut(ACTOR)
    }
    /// An actor, to change.
    pub fn actors_mut_for_test_at(&mut self, actor: ActorIndex) -> &mut Actor {
        self.framework.actors.get_mut(actor)
    }
}
