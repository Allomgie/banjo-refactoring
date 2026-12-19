//! Unit tests of the light actors and the electric sparks: a test world that logs every service call (the order of calls is
//! behaviour).

use super::demon::{
    DEMON_INTERRUPT, LIGHT_DEMON_PATH_SPEED, LightDemonServices, follow_path_with_light,
    interrupt_player_on_state, light_demon_entry, light_demon_first_update, light_demon_on_message,
    player_interrupt_entry,
};
use super::fader::{
    FadeFlags, FadeSample, LIGHT_FADER, LightFade, LightFadeServices, fade_light, fade_out_light,
    fade_out_light_later, light_fader_entry, light_fader_first_update,
};
use super::halo::{
    LightHaloServices, draw_halo, edge_fade, halo_colour, light_halo_entry,
    light_halo_first_update, light_halo_on_message, move_halo_probe, release_halo_probe,
};
use super::{LightServices, local_word};
use crate::actors::framework::array::{Actor, ActorIndex, Actors};
use crate::actors::framework::deferred::{DEFERRED_CAPACITY, DeferredCall, DeferredCalls};
use crate::actors::framework::kind::{ActorId, ActorInfo, KindRef};
use crate::actors::framework::markers::MarkerId;
use crate::actors::framework::messages::Message;
use crate::actors::framework::world::{
    ActorWorld, AssetRef, DeferredWorld, EmitterSetting, Framework, OcclusionWorld,
    ParticleScriptRef, ParticleWorld,
};
use crate::actors::player::PlayerSlot;
use crate::subsystems::effects::ambient_kit_test_world::install_sine_table;
use crate::subsystems::effects::electric_sparks::{
    ARC_SLOT, ElectricSparkScript, ElectricSparkServices, electric_arc, electric_zap,
};
use bt_core::math::color::IntRgb;
use bt_core::math::vec3::Vec3;
use bt_core::time::{FrameCounter, FrameTime};
use bt_render::gfx::display_list::DisplayList;
use bt_render::gfx::split_screen::ViewHandle;
use bt_render::lighting::light_list::LightId;
use bt_render::occlusion::{ProbeMode, ProbeResult, Visibility};
use bt_render::particles::manager::EmitterId;
use std::collections::VecDeque;

const ACTOR: ActorIndex = ActorIndex(0);
const HELPER: ActorIndex = ActorIndex(1);

/// A world with scripted answers and a log.
struct TestWorld {
    log: Vec<String>,
    framework: Framework,
    deferred: DeferredCalls<TestWorld>,
    next_light: i32,
    transition: bool,
    views: i32,
    /// Which players are present and have a view in use (bit per player), and which views see the sphere (bit per player).
    present: u32,
    in_use: u32,
    sees: u32,
    sees_current: bool,
    spawn_fails: bool,
    fade: LightFade,
    frame: FrameTime,
    counter: FrameCounter,
    visibility: Visibility,
    screen: [f32; 2],
    lights_in_map: bool,
    floats: VecDeque<f32>,
    chance: bool,
    contact: i32,
}

fn position() -> Vec3 {
    Vec3 {
        x: 10.0,
        y: 20.0,
        z: 30.0,
    }
}

fn new_fade() -> LightFade {
    LightFade {
        light: LightId(0),
        duration: 0.0,
        flags: FadeFlags(0),
        light_flags: 0,
        cull_radius: 0.0,
        start: FadeSample::default(),
        current: FadeSample::default(),
    }
}

impl TestWorld {
    fn new() -> TestWorld {
        install_sine_table();
        let mut actors = vec![Actor::default(), Actor::default()];
        for actor in &mut actors {
            actor.marker = Some(MarkerId(0));
            actor.position = position();
        }
        let mut framework = Framework {
            actors: Actors::from_actors(actors),
            ..Framework::default()
        };
        framework.markers.get_mut(MarkerId(0)).set_model(0x123);
        let deferred = DeferredCalls {
            calls: Some(Box::new([DeferredCall::default(); DEFERRED_CAPACITY])),
            ..DeferredCalls::default()
        };
        TestWorld {
            log: Vec::new(),
            framework,
            deferred,
            next_light: 5,
            transition: false,
            views: 1,
            present: 0,
            in_use: 0,
            sees: 0,
            sees_current: false,
            spawn_fails: false,
            fade: new_fade(),
            frame: FrameTime::default(),
            counter: FrameCounter::default(),
            visibility: Visibility::Occluded,
            screen: [0.0; 2],
            lights_in_map: true,
            floats: VecDeque::new(),
            chance: false,
            contact: 0,
        }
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
        unreachable!()
    }
    fn kind_of(&mut self, _: ActorId) -> Option<KindRef> {
        unreachable!()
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

impl LightServices for TestWorld {
    fn allocate_light(&mut self) -> LightId {
        self.next_light += 1;
        self.log.push(format!("allocate {}", self.next_light));
        LightId(self.next_light)
    }
    fn set_light_position(&mut self, light: LightId, at: &Vec3) {
        self.log
            .push(format!("position {} {} {} {}", light.0, at.x, at.y, at.z));
    }
    fn set_light_radii(&mut self, light: LightId, radii: [f32; 2]) {
        self.log.push(format!("radii {} {radii:?}", light.0));
    }
    fn set_light_radii_pair(&mut self, light: LightId, inner: f32, outer: f32) {
        self.log.push(format!("pair {} {inner} {outer}", light.0));
    }
    fn set_light_colour(&mut self, light: LightId, colour: &IntRgb) {
        self.log.push(format!(
            "colour {} {} {} {}",
            light.0, colour.r, colour.g, colour.b
        ));
    }
    fn set_light_channels(&mut self, light: LightId, r: i32, g: i32, b: i32) {
        self.log.push(format!("channels {} {r} {g} {b}", light.0));
    }
    fn set_light_flags(&mut self, light: LightId, flags: i32) {
        self.log.push(format!("flags {} {flags}", light.0));
    }
    fn set_light_lit(&mut self, light: LightId, lit: i32) {
        self.log.push(format!("lit {} {lit}", light.0));
    }
    fn free_light(&mut self, light: LightId) {
        self.log.push(format!("free {}", light.0));
    }
    fn light_position(&mut self, _: LightId) -> Vec3 {
        position()
    }
    fn light_flags(&mut self, _: LightId) -> i32 {
        0x77
    }
    fn light_colour(&mut self, _: LightId) -> IntRgb {
        IntRgb {
            r: 200,
            g: 100,
            b: 50,
        }
    }
    fn light_radii(&mut self, _: LightId) -> [f32; 2] {
        [40.0, 80.0]
    }
    fn nearest_light(&mut self, _: &Vec3) -> Option<LightId> {
        None
    }
}

impl LightDemonServices for TestWorld {
    fn follow_path(&mut self, actor: ActorIndex) {
        self.log.push(format!("path {}", actor.0));
    }
    fn set_path_speed(&mut self, actor: ActorIndex, speed: f32) {
        self.log.push(format!("speed {} {speed}", actor.0));
    }
    fn set_demon_light_radii(&mut self, light: LightId) {
        self.log.push(format!("demon-radii {}", light.0));
    }
    fn set_demon_light_colour(&mut self, light: LightId) {
        self.log.push(format!("demon-colour {}", light.0));
    }
    fn main_player(&mut self) -> PlayerSlot {
        PlayerSlot(2)
    }
    fn player_contact_flags(&mut self, player: PlayerSlot) -> i32 {
        assert_eq!(player, PlayerSlot(2));
        self.contact
    }
    fn hit_player(&mut self, player: PlayerSlot, kind: i32) {
        self.log.push(format!("hit {} {kind}", player.0));
    }
}

impl LightFadeServices for TestWorld {
    fn fade_state(&mut self, _: ActorIndex) -> &mut LightFade {
        &mut self.fade
    }
    fn frame_time(&self) -> &FrameTime {
        &self.frame
    }
    fn frame_masked(&mut self, mask: i32) -> i32 {
        self.counter.masked(mask)
    }
    fn transition_active(&mut self) -> bool {
        self.transition
    }
    fn view_count(&mut self) -> i32 {
        self.views
    }
    fn player_present(&mut self, player: i32) -> bool {
        self.present >> player & 1 != 0
    }
    fn view_in_use(&mut self, player: i32) -> bool {
        self.in_use >> player & 1 != 0
    }
    fn view_of(&mut self, player: i32) -> Option<ViewHandle> {
        Some(ViewHandle(player as u32))
    }
    fn view_sees_sphere(&mut self, view: ViewHandle, _: &Vec3, radius: f32) -> bool {
        self.log.push(format!("sees {} {radius}", view.0));
        self.sees >> view.0 & 1 != 0
    }
    fn current_view_sees_sphere(&mut self, _: &Vec3, radius: f32) -> bool {
        self.log.push(format!("sees-current {radius}"));
        self.sees_current
    }
    fn spawn_at_point(&mut self, id: ActorId, at: &Vec3, yaw: i32) -> Option<ActorIndex> {
        self.log.push(format!("spawn {:#x} {} {yaw}", id.0, at.x));
        (!self.spawn_fails).then_some(HELPER)
    }
    fn delete_actor_of(&mut self, marker: MarkerId) {
        self.log.push(format!("delete {}", marker.0));
    }
}

impl OcclusionWorld for TestWorld {
    fn register_probe(&mut self, mode: ProbeMode) -> u8 {
        self.log.push(format!("probe {}", mode.0));
        9
    }
    fn set_probe_tolerance(&mut self, handle: u8, tolerance: f32) {
        self.log.push(format!("tolerance {handle} {tolerance}"));
    }
    fn unregister_probe(&mut self, handle: u8) {
        self.log.push(format!("unregister {handle}"));
    }
    fn set_probe_position(&mut self, handle: u8, at: &Vec3) {
        self.log
            .push(format!("probe-at {handle} {} {} {}", at.x, at.y, at.z));
    }
    fn probe_visibility(&mut self, handle: u8, pane: i32) -> ProbeResult {
        self.log.push(format!("visibility {handle} {pane}"));
        ProbeResult {
            visibility: self.visibility,
            screen: self.screen,
            hit_position: Vec3::ZERO,
        }
    }
}

impl LightHaloServices for TestWorld {
    fn current_pane(&mut self) -> i32 {
        3
    }
    fn lights_in_map(&mut self) -> bool {
        self.lights_in_map
    }
    fn halo_light_radii(&mut self) -> [f32; 2] {
        [3.0, 5.0]
    }
    fn halo_asset(&mut self, model: u16) -> Option<AssetRef> {
        self.log.push(format!("asset {model:#x}"));
        Some(AssetRef(7))
    }
    fn set_halo_combine_mode(&mut self, mode: u32) {
        self.log.push(format!("combine {mode}"));
    }
    fn set_halo_colour(&mut self, r: u8, g: u8, b: u8) {
        self.log.push(format!("sprite-colour {r} {g} {b}"));
    }
    fn set_halo_alpha(&mut self, alpha: u8) {
        self.log.push(format!("sprite-alpha {alpha}"));
    }
    fn draw_halo_billboard(
        &mut self,
        _: &mut DisplayList,
        asset: Option<AssetRef>,
        at: &Vec3,
        scale: &Vec3,
    ) {
        self.log.push(format!(
            "billboard {:?} {} {} {} {}",
            asset.map(|a| a.0),
            at.x,
            scale.x,
            scale.y,
            scale.z
        ));
    }
}

impl ElectricSparkServices for TestWorld {
    fn random_chance(&mut self, chance: f32) -> bool {
        self.log.push(format!("chance {chance}"));
        self.chance
    }
    fn random_float(&mut self, low: f32, high: f32) -> f32 {
        self.log.push(format!("float {low} {high}"));
        self.floats.pop_front().expect("a scripted float")
    }
    fn play_zap_sound(&mut self, actor: ActorIndex, at: &Vec3) {
        self.log.push(format!("sound {} {}", actor.0, at.x));
    }
    fn set_zap_light_colour(&mut self, light: LightId) {
        self.log.push(format!("zap-colour {}", light.0));
    }
    fn fade_light_out(&mut self, light: LightId, duration: f32, flags: i32) {
        self.log
            .push(format!("fade {} {duration} {flags}", light.0));
    }
    fn spark_script(&mut self, script: ElectricSparkScript) -> ParticleScriptRef {
        ParticleScriptRef(script as u16 + 0x10)
    }
}

impl ParticleWorld for TestWorld {
    fn slot_emitter(&mut self, slot: u32) -> EmitterId {
        self.log.push(format!("slot {slot}"));
        EmitterId(0x40)
    }
    fn set_emitter_asset(&mut self, _: EmitterId, _: u16) {
        unreachable!()
    }
    fn run_particle_script(
        &mut self,
        emitter: EmitterId,
        at: Option<&Vec3>,
        point: Option<&Vec3>,
        scale: f32,
        script: ParticleScriptRef,
    ) -> EmitterId {
        let at = at.map(|p| (p.x, p.y, p.z));
        self.log.push(format!(
            "run {} {at:?} {} {scale} {:#x}",
            emitter.0,
            point.is_some(),
            script.0
        ));
        emitter
    }
    fn update_weather(&mut self) {
        unreachable!()
    }
    fn update_shared_emitters(&mut self) {
        unreachable!()
    }
    fn update_emitters(&mut self) {
        unreachable!()
    }
    fn add_emitter(&mut self, _: i32) -> EmitterId {
        unreachable!()
    }
    fn debris_emitter(&mut self, _: u8) -> EmitterId {
        unreachable!()
    }
    fn create_from_script(
        &mut self,
        at: &Vec3,
        point: Option<&Vec3>,
        scale: f32,
        count: i32,
        script: ParticleScriptRef,
    ) -> EmitterId {
        self.log.push(format!(
            "create {} {} {} {scale} {count} {:#x}",
            at.x,
            at.y,
            point.is_some(),
            script.0
        ));
        EmitterId(0)
    }
    fn spawn_particles(&mut self, emitter: EmitterId, count: i32) {
        self.log
            .push(format!("spawn-particles {} {count}", emitter.0));
    }
    fn configure_emitter(&mut self, emitter: EmitterId, setting: EmitterSetting) {
        self.log
            .push(format!("configure {} {setting:?}", emitter.0));
    }
    fn draw_emitters_second_pass(&mut self, _: &mut DisplayList) {
        unreachable!()
    }
    fn draw_emitters_first_pass(&mut self, _: &mut DisplayList) {
        unreachable!()
    }
    fn draw_weather(&mut self) {
        unreachable!()
    }
}

fn is(hook: ActorInfoHook, expected: ActorInfoHook) -> bool {
    std::ptr::fn_addr_eq(hook, expected)
}

type ActorInfoHook = fn(&mut TestWorld, ActorIndex);

// ---- the descriptors ----

#[test]
fn demon_descriptors_hold_the_hooks_of_the_file() {
    let first = light_demon_entry::<TestWorld>();
    assert!(is(
        first.alternative_update.expect("path step"),
        follow_path_with_light::<TestWorld>
    ));
    assert!(is(
        first.first_update.expect("first update"),
        light_demon_first_update::<TestWorld>
    ));
    assert!(std::ptr::fn_addr_eq(
        first.on_message.expect("message"),
        light_demon_on_message::<TestWorld> as fn(&mut TestWorld, ActorIndex, Message, i32) -> i32
    ));
    assert!(first.update.is_none() && first.draw.is_none());
    let second = player_interrupt_entry::<TestWorld>();
    assert!(is(
        second.update.expect("update"),
        interrupt_player_on_state::<TestWorld>
    ));
    assert!(second.on_message.is_none() && second.alternative_update.is_none());
}

#[test]
fn fader_descriptor_holds_the_hooks_of_the_file() {
    let info = light_fader_entry::<TestWorld>();
    assert_eq!(info.actor_id, LIGHT_FADER);
    assert!(is(info.update.expect("update"), fade_light::<TestWorld>));
    assert!(is(
        info.first_update.expect("first update"),
        light_fader_first_update::<TestWorld>
    ));
}

#[test]
fn halo_descriptor_holds_the_hooks_of_the_file() {
    let info = light_halo_entry::<TestWorld>();
    assert!(is(
        info.update.expect("update"),
        move_halo_probe::<TestWorld>
    ));
    assert!(is(
        info.on_remove.expect("removal"),
        release_halo_probe::<TestWorld>
    ));
    assert!(is(
        info.first_update.expect("first update"),
        light_halo_first_update::<TestWorld>
    ));
    assert!(std::ptr::fn_addr_eq(
        info.draw.expect("draw"),
        draw_halo::<TestWorld> as fn(&mut TestWorld, ActorIndex, &mut DisplayList)
    ));
    assert!(std::ptr::fn_addr_eq(
        info.on_message.expect("message"),
        light_halo_on_message::<TestWorld> as fn(&mut TestWorld, ActorIndex, Message, i32) -> i32
    ));
}

// ---- the demons ----

#[test]
fn demon_activation_makes_the_light_and_keeps_its_id() {
    let mut world = TestWorld::new();
    assert_eq!(
        light_demon_on_message(&mut world, ACTOR, Message::ACTIVATED, 0),
        1
    );
    assert_eq!(
        world.log,
        [
            "allocate 6",
            "demon-radii 6",
            "position 6 10 20 30",
            "demon-colour 6"
        ]
    );
    assert_eq!(local_word(world.actors().get(ACTOR), 0x10), 6);
    world.log.clear();
    assert_eq!(
        light_demon_on_message(&mut world, ACTOR, Message(0x96), 0),
        0
    );
    assert!(world.log.is_empty());
}

#[test]
fn demon_follows_the_path_then_moves_its_light() {
    let mut world = TestWorld::new();
    super::set_local_word(world.actors_mut().get_mut(ACTOR), 0x10, 8);
    follow_path_with_light(&mut world, ACTOR);
    assert_eq!(world.log, ["path 0", "position 8 10 20 30"]);
    world.log.clear();
    light_demon_first_update(&mut world, ACTOR);
    assert_eq!(world.log, [format!("speed 0 {LIGHT_DEMON_PATH_SPEED}")]);
}

#[test]
fn demon_interrupt_follows_bit_27_of_the_contact_flags() {
    let mut world = TestWorld::new();
    world.contact = !(1 << 27);
    interrupt_player_on_state(&mut world, ACTOR);
    assert!(world.log.is_empty());
    world.contact = 1 << 27;
    interrupt_player_on_state(&mut world, ACTOR);
    assert_eq!(world.log, [format!("hit 2 {DEMON_INTERRUPT}")]);
}

// ---- the fader ----

#[test]
fn fade_out_light_frees_at_once_during_a_transition_and_defers_otherwise() {
    let mut world = TestWorld::new();
    world.transition = true;
    assert_eq!(fade_out_light(&mut world, LightId(4), 0.8, FadeFlags(5)), 0);
    assert_eq!(world.log, ["free 4"]);
    assert_eq!(world.deferred.count, 0);
    world.transition = false;
    assert_eq!(fade_out_light(&mut world, LightId(4), 0.8, FadeFlags(5)), 0);
    assert_eq!(world.deferred.count, 1);
    let call = world.deferred.calls.as_ref().expect("queue")[0];
    assert_eq!(call.words[..3], [4, 0.8f32.to_bits(), 5]);
    assert_eq!(call.count, 3);
    assert!(std::ptr::fn_addr_eq(
        call.hook.expect("hook"),
        fade_out_light_later::<TestWorld> as fn(&mut TestWorld, &[u32])
    ));
}

#[test]
fn the_deferred_spawn_copies_the_light_twice() {
    let mut world = TestWorld::new();
    fade_out_light_later(&mut world, &[4, 2.0f32.to_bits(), 3]);
    assert_eq!(world.log, ["spawn 0x33c 10 0"]);
    let fade = world.fade;
    assert_eq!(fade.light, LightId(4));
    assert_eq!(fade.duration, 2.0);
    assert_eq!(fade.flags, FadeFlags(3));
    assert_eq!(fade.light_flags, 0x77);
    assert_eq!(fade.cull_radius, 80.0);
    assert_eq!(fade.start, fade.current);
    assert_eq!(fade.start.radii, [40.0, 80.0]);
    assert_eq!(
        fade.start.colour,
        IntRgb {
            r: 200,
            g: 100,
            b: 50
        }
    );
    assert_eq!(world.actors().get(HELPER).timer, 2.0);
}

#[test]
#[should_panic(expected = "the light fader's helper actor could not be spawned")]
fn the_deferred_spawn_panics_without_a_helper() {
    let mut world = TestWorld::new();
    world.spawn_fails = true;
    fade_out_light_later(&mut world, &[4, 2.0f32.to_bits(), 3]);
}

fn armed_fade(flags: i32) -> TestWorld {
    let mut world = TestWorld::new();
    world.fade = LightFade {
        light: LightId(4),
        duration: 2.0,
        flags: FadeFlags(flags),
        light_flags: 0,
        cull_radius: 77.0,
        start: FadeSample {
            radii: [100.0, 200.0],
            colour: IntRgb {
                r: 100,
                g: 200,
                b: 50,
            },
        },
        current: FadeSample {
            radii: [100.0, 200.0],
            colour: IntRgb {
                r: 100,
                g: 200,
                b: 50,
            },
        },
    };
    world.actors_mut().get_mut(ACTOR).timer = 1.0;
    world.sees_current = true;
    world
}

#[test]
fn fade_light_resizes_dims_and_colours_a_visible_light() {
    let mut world = armed_fade(3);
    fade_light(&mut world, ACTOR);
    assert_eq!(world.log[0], "sees-current 77");
    assert_eq!(world.fade.cull_radius, world.fade.current.radii[1]);
    assert!(world.log.iter().any(|l| l.starts_with("radii 4 ")));
    assert!(world.log.iter().any(|l| l.starts_with("colour 4 ")));
    assert!(!world.log.iter().any(|l| l.starts_with("free")));
}

#[test]
fn fade_light_without_the_resize_flag_leaves_the_radii() {
    let mut world = armed_fade(2);
    fade_light(&mut world, ACTOR);
    assert!(!world.log.iter().any(|l| l.starts_with("radii")));
    assert_eq!(world.fade.current.radii, [100.0, 200.0]);
}

#[test]
fn fade_light_skips_the_light_out_of_view() {
    let mut world = armed_fade(1);
    world.sees_current = false;
    fade_light(&mut world, ACTOR);
    assert_eq!(world.log, ["sees-current 77"]);
    assert_eq!(world.fade.cull_radius, 77.0);
}

#[test]
fn fade_light_looks_through_the_views_of_present_players() {
    let mut world = armed_fade(1);
    world.views = 2;
    world.present = 0b1110;
    world.in_use = 0b0111;
    world.sees = 0b1111;
    fade_light(&mut world, ACTOR);
    assert_eq!(world.log[0], "sees 1 77");
    assert!(world.log[1].starts_with("colour 4"));
    assert!(world.log[2].starts_with("radii 4"));
}

#[test]
fn fade_light_ends_by_freeing_the_light_and_deleting_the_helper() {
    let mut world = armed_fade(0);
    world.actors_mut().get_mut(ACTOR).timer = 0.25;
    world.frame = FrameTime::from_parts(0.5, 0);
    fade_light(&mut world, ACTOR);
    assert!(world.log.iter().any(|l| l == "free 4"));
    assert_eq!(world.log.last().unwrap(), "delete 0");
}

#[test]
fn fade_light_flicker_follows_the_frame_parity() {
    let mut odd = armed_fade(4);
    odd.counter = FrameCounter::default();
    fade_light(&mut odd, ACTOR);
    let mut dim = armed_fade(4);
    dim.counter = FrameCounter::from_frames(1);
    fade_light(&mut dim, ACTOR);
    assert_ne!(odd.log, dim.log);
}

// ---- the halo ----

#[test]
fn halo_colours_follow_the_bands() {
    let white = IntRgb {
        r: 255,
        g: 255,
        b: 255,
    };
    assert_eq!(halo_colour(50), halo_colour(60));
    assert_eq!(halo_colour(53), halo_colour(64));
    assert_eq!(
        halo_colour(50),
        IntRgb {
            r: 255,
            g: 255,
            b: 32
        }
    );
    assert_eq!(
        halo_colour(51),
        IntRgb {
            r: 32,
            g: 255,
            b: 0
        }
    );
    assert_eq!(
        halo_colour(52),
        IntRgb {
            r: 255,
            g: 32,
            b: 32
        }
    );
    assert_eq!(
        halo_colour(54),
        IntRgb {
            r: 32,
            g: 255,
            b: 255
        }
    );
    assert_eq!(
        halo_colour(55),
        IntRgb {
            r: 255,
            g: 128,
            b: 32
        }
    );
    assert_eq!(
        halo_colour(66),
        IntRgb {
            r: 255,
            g: 96,
            b: 255
        }
    );
    assert_eq!(halo_colour(57), white);
    assert_eq!(halo_colour(0), white);
    assert_eq!(halo_colour(68), white);
}

#[test]
fn halo_activation_with_a_light() {
    let mut world = TestWorld::new();
    world.actors_mut().get_mut(ACTOR).scale = 2.0;
    world
        .actors_mut()
        .get_mut(ACTOR)
        .behaviour
        .set_placement_value(51);
    assert_eq!(
        light_halo_on_message(&mut world, ACTOR, Message::ACTIVATED, 0),
        1
    );
    assert_eq!(
        world.log,
        [
            "allocate 6",
            "channels 6 32 255 0",
            "position 6 10 20 30",
            "flags 6 5",
            "radii 6 [6.0, 10.0]",
            "lit 6 1",
            "probe 1",
            "probe-at 9 10 20 30",
            "tolerance 9 50",
        ]
    );
    let this = world.actors().get(ACTOR);
    assert_eq!(local_word(this, 0x0C), 6);
    assert_eq!(this.local_raw()[0x1C], 9);
    assert_eq!(this.rotation.y, 50.0);
    assert_eq!(this.alpha, 0);
}

#[test]
fn halo_activation_without_a_light_for_high_variants_or_no_lights() {
    for (variant, lights) in [(60, true), (51, false)] {
        let mut world = TestWorld::new();
        world.lights_in_map = lights;
        world
            .actors_mut()
            .get_mut(ACTOR)
            .behaviour
            .set_placement_value(variant);
        light_halo_on_message(&mut world, ACTOR, Message::ACTIVATED, 0);
        assert_eq!(world.log.first().map(String::as_str), Some("probe 1"));
    }
    let mut world = TestWorld::new();
    assert_eq!(
        light_halo_on_message(&mut world, ACTOR, Message(0x96), 0),
        0
    );
    assert!(world.log.is_empty());
}

#[test]
fn halo_probe_follows_and_is_released() {
    let mut world = TestWorld::new();
    move_halo_probe(&mut world, ACTOR);
    release_halo_probe(&mut world, ACTOR);
    assert!(world.log.is_empty());
    world.actors_mut().get_mut(ACTOR).local_raw_mut()[0x1C] = 9;
    move_halo_probe(&mut world, ACTOR);
    release_halo_probe(&mut world, ACTOR);
    assert_eq!(world.log, ["probe-at 9 10 20 30", "unregister 9"]);
    assert_eq!(world.actors().get(ACTOR).local_raw()[0x1C], 0);
}

#[test]
fn edge_fade_bands() {
    assert_eq!(edge_fade(100.0, 0.0, 304.0, 1.0), 1.0);
    assert_eq!(edge_fade(-31.0, 0.0, 304.0, 1.0), -1.0);
    assert_eq!(edge_fade(335.0, 0.0, 304.0, 1.0), -1.0);
    assert_eq!(edge_fade(-15.0, 0.0, 304.0, 1.0), 0.5);
    assert_eq!(edge_fade(319.0, 0.0, 304.0, 1.0), 0.5);
    assert_eq!(edge_fade(0.0, 0.0, 304.0, 1.0), 1.0);
    assert_eq!(edge_fade(304.0, 0.0, 304.0, 1.0), 1.0);
}

fn drawn_halo(visibility: Visibility, screen: [f32; 2], alpha: u8, was_drawn: bool) -> TestWorld {
    let mut world = TestWorld::new();
    world.visibility = visibility;
    world.screen = screen;
    let this = world.actors_mut().get_mut(ACTOR);
    this.alpha = alpha;
    this.scale = 1.0;
    this.local_raw_mut()[0x1C] = 9;
    this.tint = bt_core::math::color::Rgb8::new(1, 2, 3);
    this.lifecycle.0 = if was_drawn { 1 << 20 } else { 0 };
    world
}

fn draw(world: &mut TestWorld) {
    draw_halo(world, ACTOR, &mut DisplayList::default());
}

#[test]
fn halo_draws_when_the_probe_sees() {
    let mut world = drawn_halo(Visibility::Visible, [0.0; 2], 100, false);
    draw(&mut world);
    assert_eq!(world.actors().get(ACTOR).alpha, 177);
    assert_eq!(
        world.log,
        [
            "visibility 9 3",
            "combine 0",
            "sprite-colour 1 2 3",
            "sprite-alpha 177",
            "asset 0x123",
            "billboard Some(7) 10 1 1 1",
        ]
    );
    assert_ne!(world.actors().get(ACTOR).lifecycle.0 & (1 << 20), 0);
}

#[test]
fn halo_hidden_fades_down_and_stops_at_zero() {
    let mut world = drawn_halo(Visibility::Occluded, [0.0; 2], 200, true);
    draw(&mut world);
    assert_eq!(world.actors().get(ACTOR).alpha, 130);
    assert!(world.log.iter().any(|l| l == "sprite-alpha 130"));
    let mut world = drawn_halo(Visibility::Occluded, [0.0; 2], 3, true);
    draw(&mut world);
    assert_eq!(world.actors().get(ACTOR).alpha, 1);
    assert_eq!(world.log, ["visibility 9 3"]);
    assert_eq!(world.actors().get(ACTOR).lifecycle.0 & (1 << 20), 0);
}

#[test]
fn halo_unknown_fades_by_the_edges_only_if_drawn_before() {
    let mut world = drawn_halo(Visibility::Unknown, [100.0, 100.0], 100, true);
    draw(&mut world);
    assert_eq!(world.actors().get(ACTOR).alpha, 177);
    let mut world = drawn_halo(Visibility::Unknown, [100.0, 100.0], 100, false);
    draw(&mut world);
    assert_eq!(world.actors().get(ACTOR).alpha, 65);
    assert!(world.log.iter().any(|l| l == "billboard Some(7) 10 1 1 1"));
}

#[test]
fn halo_unknown_past_the_vertical_margin_falls_back_to_the_hidden_rule() {
    let mut world = drawn_halo(Visibility::Unknown, [100.0, -40.0], 100, true);
    draw(&mut world);
    assert_eq!(world.actors().get(ACTOR).alpha, 65);
}

/// \[G\] Only the vertical band is tested for -1: past the left margin the target is negative and the byte wraps.
#[test]
fn halo_past_the_horizontal_margin_wraps_the_alpha() {
    let mut world = drawn_halo(Visibility::Unknown, [-40.0, 100.0], 100, true);
    draw(&mut world);
    // target = (-1 + 1) * 0.5 * 255 = 0: the alpha halves.
    assert_eq!(world.actors().get(ACTOR).alpha, 50);
    let mut world = drawn_halo(Visibility::Unknown, [-40.0, 228.0 + 15.0], 100, true);
    draw(&mut world);
    // target = (-1 + 0.5) * 0.5 * 255 = -63: (100 - 63) >> 1.
    assert_eq!(world.actors().get(ACTOR).alpha, 18);
    let mut world = drawn_halo(Visibility::Unknown, [-40.0, 228.0 + 15.0], 0, true);
    draw(&mut world);
    // (0 - 63) >> 1 = -32, the byte 224.
    assert_eq!(world.actors().get(ACTOR).alpha, 224);
}

// ---- the electric sparks ----

#[test]
fn zap_makes_two_bursts_a_sound_and_a_fading_light() {
    let mut world = TestWorld::new();
    electric_zap(&mut world, ACTOR, &position());
    assert_eq!(
        world.log,
        [
            "create 10 20 true 1 3 0x10",
            "create 10 20 true 1 12 0x11",
            "sound 0 10",
            "allocate 6",
            "position 6 10 20 30",
            "zap-colour 6",
            "pair 6 300 600",
            "fade 6 0.8 5",
        ]
    );
}

#[test]
fn arc_draws_in_order_and_flies_along_the_direction() {
    let mut world = TestWorld::new();
    world.chance = true;
    world.floats = VecDeque::from([0.0, 0.0, 300.0, 0.0]);
    let (low, high) = (
        Vec3 {
            x: 0.0,
            y: 0.0,
            z: 1.0,
        },
        Vec3 {
            x: 1.0,
            y: 1.0,
            z: 2.0,
        },
    );
    electric_arc(&mut world, ACTOR, &low, &high);
    assert_eq!(
        world.log[..5],
        [
            "chance 0.5",
            "float 0 1",
            "float 0 1",
            "float 0 1",
            "float 0 1"
        ]
    );
    assert_eq!(world.log[5], format!("slot {ARC_SLOT}"));
    assert!(world.log[6].starts_with("run 64 Some((10.0, 20.0, 31.0)) false 1.8 0x12"));
    assert_eq!(
        world.log[7],
        "configure 64 VelocityBox([400, 0, 0], [400, 0, 0])"
    );
    assert!(world.log[8].starts_with("configure 64 LifetimeRange(0.6, 0.6)"));
    assert_eq!(world.log[9], "spawn-particles 64 1");
}

#[test]
fn arc_far_side_uses_the_larger_z() {
    let mut world = TestWorld::new();
    world.chance = false;
    world.floats = VecDeque::from([0.0, 0.0, 300.0, 0.0]);
    let (low, high) = (
        Vec3::ZERO,
        Vec3 {
            x: 1.0,
            y: 1.0,
            z: 2.0,
        },
    );
    electric_arc(&mut world, ACTOR, &low, &high);
    assert!(world.log[6].contains("(10.0, 20.0, 32.0)"));
}
