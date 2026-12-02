//! A world for the unit tests of the Mumbo magic: one actor, effects in blocks, the services logged by
//! name (the order of calls is behaviour), the game's own random stream and frame time.

use super::effect::{MagicBlocks, MagicEffect, MagicServices};
use super::spell_bag::{BagVectors, NpcMumboWorld, SpellBagServices};
use crate::actors::framework::array::{Actor, ActorIndex, Actors};
use crate::actors::framework::deferred::DeferredCalls;
use crate::actors::framework::kind::{ActorId, ActorInfo, KindRef};
use crate::actors::framework::markers::MarkerId;
use crate::actors::framework::world::{ActorWorld, AssetRef, DeferredWorld, Framework};
use crate::actors::player::PlayerSlot;
use crate::actors::player::effects::freeze::EffectActorWorld;
use crate::subsystems::progress::GameFlag;
use bt_core::math::color::IntRgb;
use bt_core::math::rng::Rng;
use bt_core::math::trig::{SINE_TABLE_LEN, SineTable};
use bt_core::math::vec3::Vec3;
use bt_core::time::FrameTime;
use bt_render::gfx::display_list::DisplayList;
use std::collections::BTreeMap;

/// The actor of the world.
pub const ACTOR: ActorIndex = ActorIndex(0);

/// Installs a sine table that the tests compute (the original's is read from the ROM at
/// start-up; a table of the same kind is installed by the other unit tests too).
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
}

/// The world of the tests.
pub struct TestWorld {
    pub framework: Framework,
    pub deferred: DeferredCalls<TestWorld>,
    pub rng: Rng,
    pub time: FrameTime,
    pub blocks: BTreeMap<(usize, u32), MagicEffect>,
    /// The calls, by name and arguments.
    pub log: Vec<String>,
    pub player: Vec3,
    pub camera: Vec3,
    pub transformation: i32,
    pub flags: Vec<u16>,
    pub nearest: Option<MarkerId>,
    pub bag_point: Vec3,
    pub next_light: i16,
    pub vectors: BagVectors,
    pub spawned: Vec<(ActorId, Vec3, i32)>,
}

impl TestWorld {
    pub fn new() -> TestWorld {
        install_sine_table();
        let mut deferred = DeferredCalls::default();
        deferred.allocate();
        TestWorld {
            framework: Framework {
                actors: Actors::from_actors(vec![Actor::default()]),
                ..Framework::default()
            },
            deferred,
            rng: Rng::default(),
            time: FrameTime::from_parts(0.5, 0),
            blocks: BTreeMap::new(),
            log: Vec::new(),
            player: Vec3::new(1.0, 2.0, 3.0),
            camera: Vec3::new(1.0, 2.0, 3.0),
            transformation: 0,
            flags: Vec::new(),
            nearest: Some(MarkerId(7)),
            bag_point: Vec3::new(10.0, 20.0, 30.0),
            next_light: 5,
            vectors: BagVectors {
                rotation: Vec3::new(0.0, 0.0, 0.0),
                offset: Vec3::new(0.0, -2.0, 0.0),
            },
            spawned: Vec::new(),
        }
    }

    /// The names of the logged calls.
    pub fn calls(&self) -> Vec<&str> {
        self.log
            .iter()
            .map(|entry| entry.split('(').next().unwrap_or(entry))
            .collect()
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

impl MagicBlocks for TestWorld {
    fn allocate_magic_block(&mut self, actor: ActorIndex, block: u32, sparkles: usize) {
        self.log.push(format!("allocate({block}, {sparkles})"));
        self.blocks
            .insert((actor.0, block), MagicEffect::with_sparkles(sparkles));
    }
    fn free_magic_block(&mut self, actor: ActorIndex, block: u32) {
        self.log.push(format!("free({block})"));
        self.blocks.remove(&(actor.0, block));
    }
    fn magic_effect_mut(&mut self, actor: ActorIndex, block: u32) -> Option<&mut MagicEffect> {
        self.log.push(format!("fetch({block})"));
        self.blocks.get_mut(&(actor.0, block))
    }
    fn detach_magic_effect(&mut self, actor: ActorIndex, block: u32) -> MagicEffect {
        self.blocks
            .remove(&(actor.0, block))
            .expect("the block is there")
    }
    fn attach_magic_effect(&mut self, actor: ActorIndex, block: u32, effect: MagicEffect) {
        self.blocks.insert((actor.0, block), effect);
    }
}

impl MagicServices for TestWorld {
    fn rng_mut(&mut self) -> &mut Rng {
        &mut self.rng
    }
    fn frame_time(&self) -> &FrameTime {
        &self.time
    }
    fn main_player_position(&mut self) -> Vec3 {
        self.log.push("player_position()".into());
        self.player
    }
    fn main_player(&mut self) -> PlayerSlot {
        self.log.push("main_player()".into());
        PlayerSlot(0)
    }
    fn position_of_player(&mut self, _: PlayerSlot) -> Vec3 {
        self.log.push("position_of_player()".into());
        self.camera
    }
    fn fade_music_track(&mut self, track: i32, volume: i32, step: i32) {
        self.log
            .push(format!("fade_music({track}, {volume}, {step})"));
    }
    fn stop_track_at_zero(&mut self, track: i32) {
        self.log.push(format!("stop_track({track})"));
    }
    fn allocate_light(&mut self) -> i16 {
        self.log.push("allocate_light()".into());
        self.next_light
    }
    fn reset_light(&mut self, light: i16) {
        self.log.push(format!("reset_light({light})"));
    }
    fn set_light_position(&mut self, light: i16, position: &Vec3) {
        self.log
            .push(format!("light_position({light}, {})", position.x));
    }
    fn set_light_radii(&mut self, light: i16, radii: &[f32; 2]) {
        self.log
            .push(format!("light_radii({light}, {}, {})", radii[0], radii[1]));
    }
    fn set_light_colour(&mut self, light: i16, colour: &IntRgb) {
        self.log.push(format!(
            "light_colour({light}, {}, {}, {})",
            colour.r, colour.g, colour.b
        ));
    }
    fn sprite_asset(&mut self, sprite: i32) -> Option<AssetRef> {
        self.log.push(format!("sprite({sprite})"));
        Some(AssetRef(1))
    }
    fn set_sprite_combine_mode(&mut self, mode: u32) {
        self.log.push(format!("combine({mode})"));
    }
    fn begin_sprite_batch(&mut self, _: &mut DisplayList, _: Option<AssetRef>) {
        self.log.push("begin_batch()".into());
    }
    fn set_sprite_keep_small(&mut self, value: u32) {
        self.log.push(format!("keep_small({value})"));
    }
    fn draw_sprite_billboard(
        &mut self,
        _: &mut DisplayList,
        position: &Vec3,
        scale: &Vec3,
        alpha: i32,
    ) {
        self.log.push(format!(
            "billboard({}, {}, {}, {}, {alpha})",
            position.x, position.y, position.z, scale.x
        ));
    }
    fn end_sprite_batch(&mut self, _: &mut DisplayList) {
        self.log.push("end_batch()".into());
    }
    fn tint_pane(&mut self, _: &mut DisplayList, alpha: i32, colour: &IntRgb) {
        self.log.push(format!(
            "tint({alpha}, {}, {}, {})",
            colour.r, colour.g, colour.b
        ));
    }
}

impl EffectActorWorld for TestWorld {
    fn spawn_actor(&mut self, actor_id: ActorId, position: &Vec3, yaw: i32) -> Option<ActorIndex> {
        self.log.push("spawn()".into());
        self.spawned.push((actor_id, *position, yaw));
        Some(ACTOR)
    }
    fn start_state(&mut self, actor: ActorIndex, state: i32) {
        self.log.push(format!("start_state({state})"));
        self.framework
            .actors
            .get_mut(actor)
            .territory
            .set_kind_state(state as u32);
    }
    fn draw_actor_model(&mut self, _: ActorIndex, _: &mut DisplayList) {
        unreachable!("the bag draws no model")
    }
    fn fade_actor(&mut self, _: ActorIndex, _: i32) {
        unreachable!("the bag does not fade")
    }
}

impl NpcMumboWorld for TestWorld {
    fn npc_mumbo_bag_point(&mut self, _: ActorIndex) -> Vec3 {
        self.log.push("npc_bag_point()".into());
        self.bag_point
    }
}

impl SpellBagServices for TestWorld {
    fn bag_vectors(&self) -> &BagVectors {
        &self.vectors
    }
    fn main_player_transformation(&mut self) -> i32 {
        self.log.push("transformation()".into());
        self.transformation
    }
    fn main_player_anchor(&mut self, anchor: i32) -> Vec3 {
        self.log.push(format!("anchor({anchor})"));
        self.player
    }
    fn nearest_actor_marker(&mut self, _: &Vec3, actor_id: ActorId) -> Option<MarkerId> {
        self.log.push(format!("nearest({})", actor_id.0));
        self.nearest
    }
    fn actor_of_marker(&mut self, _: MarkerId) -> ActorIndex {
        self.log.push("actor_of_marker()".into());
        ACTOR
    }
    fn game_flag(&mut self, flag: GameFlag) -> bool {
        self.log.push(format!("flag({:#x})", flag.0));
        self.flags.contains(&flag.0)
    }
    fn clear_game_flag(&mut self, flag: GameFlag) {
        self.log.push(format!("clear_flag({:#x})", flag.0));
        self.flags.retain(|set| *set != flag.0);
    }
}
