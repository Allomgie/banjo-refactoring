//! A world for the unit tests of the golden statue: one actor, an effect in block 1, the services logged by name
//! and arguments (the order of calls is behaviour), the game's own random stream and frame time. A copy of the Mumbo
//! magic's test world with the statue's services in place of the spell bag's.

use super::{StatueServices, StatueSound, StatueTimes, StatueVector};
use crate::actors::framework::array::{Actor, ActorIndex, Actors};
use crate::actors::framework::deferred::DeferredCalls;
use crate::actors::framework::kind::{ActorId, ActorInfo, KindRef};
use crate::actors::framework::markers::MarkerId;
use crate::actors::framework::world::{ActorWorld, AssetRef, DeferredWorld, Framework};
use crate::actors::player::PlayerSlot;
use crate::actors::player::effects::freeze::EffectActorWorld;
use crate::subsystems::effects::mumbo_magic::effect::{MagicBlocks, MagicEffect, MagicServices};
use crate::subsystems::progress::GameFlag;
use bt_core::math::color::IntRgb;
use bt_core::math::rng::Rng;
use bt_core::math::trig::{SINE_TABLE_LEN, SineTable};
use bt_core::math::vec3::Vec3;
use bt_core::time::FrameTime;
use bt_render::gfx::display_list::DisplayList;
use std::collections::BTreeMap;

/// The actor of the world.
pub(crate) const ACTOR: ActorIndex = ActorIndex(0);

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
pub(crate) struct TestWorld {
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
    pub next_light: i16,
    pub spawned: Vec<(ActorId, Vec3, i32)>,
    /// The times the animation has passed (`has_passed` answers true for these).
    pub passed: Vec<f32>,
    /// The animation's timer.
    pub timer: f32,
    /// Whether each list of times has a time passed.
    pub list_passed: [bool; 2],
    pub stopped: bool,
    pub in_territory: bool,
    pub cutscene: bool,
    /// The source the loop's second sound answers with.
    pub source: Option<bt_audio::sfx::SourceId>,
    /// What the keep-out-of-cylinder moves the position to (none: stays).
    pub pushed_to: Option<Vec3>,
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
            next_light: 5,
            spawned: Vec::new(),
            passed: Vec::new(),
            timer: 1.0,
            list_passed: [false; 2],
            stopped: false,
            in_territory: false,
            cutscene: false,
            source: None,
            pushed_to: None,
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
        PlayerSlot(3)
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
        self.log.push("draw_model()".into());
    }
    fn fade_actor(&mut self, _: ActorIndex, _: i32) {
        unreachable!("the bag does not fade")
    }
}

impl StatueServices for TestWorld {
    fn spell_target(&mut self, pad: i32) -> i32 {
        self.log.push(format!("spell_target({pad})"));
        2532
    }
    fn game_flag(&mut self, flag: GameFlag) -> bool {
        self.log.push(format!("flag({:#x})", flag.0));
        self.flags.contains(&flag.0)
    }
    fn set_game_flag_to(&mut self, flag: GameFlag, on: bool) {
        self.log.push(format!("set_flag_to({:#x}, {on})", flag.0));
        self.flags.retain(|set| *set != flag.0);
        if on {
            self.flags.push(flag.0);
        }
    }
    fn set_game_flag(&mut self, flag: GameFlag) {
        self.log.push(format!("set_flag({:#x})", flag.0));
        self.flags.push(flag.0);
    }
    fn clear_game_flag(&mut self, flag: GameFlag) {
        self.log.push(format!("clear_flag({:#x})", flag.0));
        self.flags.retain(|set| *set != flag.0);
    }
    fn play_animation(&mut self, actor: ActorIndex, state: i32) {
        self.log.push(format!("play_animation({state})"));
        self.framework
            .actors
            .get_mut(actor)
            .territory
            .set_kind_state(state as u32);
    }
    fn enable_kit_model(&mut self, _: ActorIndex, enable: bool) {
        self.log.push(format!("kit_model({enable})"));
    }
    fn set_model_keeping_animation(&mut self, _: ActorIndex, model: u16) {
        self.log.push(format!("model({model:#x})"));
    }
    fn enter_node_camera(
        &mut self,
        track: MarkerId,
        node: i32,
        flags: crate::subsystems::camera::pod::PodFlags,
    ) {
        self.log
            .push(format!("node_camera({}, {node}, {:#x})", track.0, flags.0));
    }
    fn release_pod(&mut self) {
        self.log.push("release_pod()".into());
    }
    fn send_to_actor_id(
        &mut self,
        actor_id: i32,
        message: crate::actors::framework::messages::Message,
        argument: i32,
    ) {
        self.log.push(format!(
            "send_to_actor({actor_id:#x}, {:#x}, {argument})",
            message.0
        ));
    }
    fn lock_main_player_at(&mut self, lock: i32, position: &Vec3) {
        self.log.push(format!(
            "lock({lock}, {}, {}, {})",
            position.x, position.y, position.z
        ));
    }
    fn send_interrupt_at_with_value(
        &mut self,
        player: PlayerSlot,
        interrupt: crate::actors::player::InterruptId,
        position: &Vec3,
        value: f32,
    ) {
        self.log.push(format!(
            "interrupt_at({}, {:#x}, {}, {}, {}, {value})",
            player.0, interrupt.0, position.x, position.y, position.z
        ));
    }
    fn send_interrupt(
        &mut self,
        player: PlayerSlot,
        interrupt: crate::actors::player::InterruptId,
    ) {
        self.log
            .push(format!("interrupt({}, {:#x})", player.0, interrupt.0));
    }
    fn release_resources(&mut self, _: ActorIndex) {
        self.log.push("release_resources()".into());
    }
    fn route_at_position(&mut self, _: ActorIndex) {
        self.log.push("route()".into());
    }
    fn main_player_transformation(&mut self) -> i32 {
        self.log.push("transformation()".into());
        self.transformation
    }
    fn cutscene_started(&mut self) -> bool {
        self.log.push("cutscene()".into());
        self.cutscene
    }
    fn glowbo_appears(&mut self) {
        self.log.push("glowbo()".into());
    }
    fn bone_position(&mut self, marker: MarkerId, bone: i32) -> Vec3 {
        self.log.push(format!("bone({}, {bone})", marker.0));
        self.camera
    }
    fn has_passed(&mut self, _: ActorIndex, time: f32) -> bool {
        self.log.push(format!("passed({time})"));
        self.passed.contains(&time)
    }
    fn animation_timer(&mut self, _: ActorIndex) -> f32 {
        self.log.push("timer()".into());
        self.timer
    }
    fn first_passed(&mut self, _: ActorIndex, times: StatueTimes) -> bool {
        self.log.push(format!("first_passed({times:?})"));
        self.list_passed[times as usize]
    }
    fn is_stopped(&mut self, _: ActorIndex) -> bool {
        self.log.push("stopped()".into());
        self.stopped
    }
    fn play_one_shot(&mut self, _: ActorIndex, position: &Vec3, sound: StatueSound) {
        self.log
            .push(format!("one_shot({}, {sound:?})", position.x));
    }
    fn play_one_shot_from(
        &mut self,
        _: ActorIndex,
        position: &Vec3,
        sound: StatueSound,
        time: f32,
    ) {
        self.log
            .push(format!("one_shot_from({}, {sound:?}, {time})", position.x));
    }
    fn update_loop_sound(
        &mut self,
        _: ActorIndex,
        position: &Vec3,
        enable: bool,
        sound: StatueSound,
    ) {
        self.log
            .push(format!("loop({}, {enable}, {sound:?})", position.x));
    }
    fn update_source(
        &mut self,
        source: Option<bt_audio::sfx::SourceId>,
        position: &Vec3,
        enable: bool,
        sound: StatueSound,
        positional: bool,
    ) -> Option<bt_audio::sfx::SourceId> {
        self.log.push(format!(
            "source({:?}, {}, {enable}, {sound:?}, {positional})",
            source.map(|s| s.0),
            position.x
        ));
        self.source
    }
    fn set_environment_colour(&mut self, red: i32, green: i32, blue: i32, alpha: i32) {
        self.log
            .push(format!("environment({red}, {green}, {blue}, {alpha})"));
    }
    fn keep_out_of_cylinder(
        &mut self,
        position: &mut Vec3,
        radius: f32,
        bottom: f32,
        top: f32,
        mask: i32,
    ) {
        self.log
            .push(format!("keep_out({radius}, {bottom}, {top}, {mask})"));
        if let Some(to) = self.pushed_to {
            *position = to;
        }
    }
    fn player_in_territory(&mut self, _: ActorIndex) -> bool {
        self.log.push("in_territory()".into());
        self.in_territory
    }
    fn vector(&mut self, which: StatueVector) -> Vec3 {
        match which {
            StatueVector::Zero => Vec3::new(0.0, 0.0, 0.0),
            StatueVector::Up => Vec3::new(0.0, 1.0, 0.0),
            StatueVector::Mid => Vec3::new(0.0, 2.0, 0.0),
            StatueVector::Down => Vec3::new(0.0, 3.0, 0.0),
        }
    }
}
