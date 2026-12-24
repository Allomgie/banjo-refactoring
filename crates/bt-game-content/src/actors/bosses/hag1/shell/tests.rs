//! The shell's flight as a whole, and what the oracle's cases cannot reach (rule 20): the spawn that
//! fails, and a move step that changes the motion. The world answers with values that are made up.

use super::{ARENA_FLOOR, BOMBLET_HEIGHT, MOVING, ShellServices, bomblet_update, split, update};
use crate::actor_ids::HAG1_BOMBLET;
use crate::kind::{local, local_mut};
use crate::state::{Content, ContentWorld};
use bt_core::math::color::IntRgb;
use bt_core::math::vec3::{IntVec3, Vec3};
use bt_core::time::FrameTime;
use bt_game_core::actors::framework::animation::playback::AnimationIndex;
use bt_game_core::actors::framework::array::{Actor, ActorIndex};
use bt_game_core::actors::framework::kind::{ActorId, ActorInfo, KindRef, SpawnArgument};
use bt_game_core::actors::framework::kit::audio::SoundDesc;
use bt_game_core::actors::framework::markers::MarkerId;
use bt_game_core::actors::framework::world::{ActorWorld, ParticleScriptRef};
use bt_game_core::actors::framework::{Actors, Framework};
use bt_game_core::subsystems::camera::shakes::{ShakeAxis, ShakeRef};
use bt_game_core::subsystems::effects::lights::LightServices;
use bt_game_core::subsystems::physics::steps::{Motion, MoveResult, MoveSteps};
use bt_render::gfx::display_list::DisplayList;
use bt_render::lighting::light_list::LightId;
use bt_render::particles::manager::EmitterId;

const SHELL: ActorIndex = ActorIndex(0);
const DELTA: f32 = 0.001;

/// A world with a shell (or a bomblet) and room for what it spawns.
struct TestWorld {
    framework: Framework,
    content: Content,
    time: FrameTime,
    kinds: ActorInfo<Self>,
    /// Where the bomblets were spawned, and their yaws.
    spawned: Vec<(IntVec3, i32)>,
    models: Vec<u16>,
    /// The shell's animations.
    started: Vec<AnimationIndex>,
}

impl TestWorld {
    /// A world of five actors, whose bomblets are spawned if `room`.
    fn new(room: bool) -> TestWorld {
        let actors = (0..5).map(|slot| {
            let mut actor = Actor {
                marker: Some(MarkerId(slot)),
                ..Actor::default()
            };
            actor.territory.set_kind_state(MOVING);
            actor.local.set(Motion::default());
            actor
        });
        let mut time = FrameTime::new();
        time.set_delta(DELTA);
        let spawn = if room { spawn_next } else { spawn_none };
        TestWorld {
            framework: Framework {
                actors: Actors::from_actors(actors.collect()),
                ..Framework::default()
            },
            content: Content::default(),
            time,
            kinds: ActorInfo {
                spawn: Some(spawn),
                ..ActorInfo::default()
            },
            spawned: Vec::new(),
            models: Vec::new(),
            started: Vec::new(),
        }
    }

    fn shell(&mut self) -> &mut Actor {
        self.framework.actors.get_mut(SHELL)
    }
}

fn spawn_next(
    world: &mut TestWorld,
    position: &IntVec3,
    yaw: i32,
    kind: KindRef,
    _: SpawnArgument,
) -> Option<ActorIndex> {
    assert_eq!(kind.0, HAG1_BOMBLET.0);
    world.spawned.push((*position, yaw));
    Some(ActorIndex(world.spawned.len()))
}

fn spawn_none(
    _: &mut TestWorld,
    _: &IntVec3,
    _: i32,
    _: KindRef,
    _: SpawnArgument,
) -> Option<ActorIndex> {
    None
}

impl ActorWorld for TestWorld {
    fn framework(&self) -> &Framework {
        &self.framework
    }
    fn framework_mut(&mut self) -> &mut Framework {
        &mut self.framework
    }
    fn kind_info(&mut self, _: KindRef) -> &ActorInfo<Self> {
        &self.kinds
    }
    fn kind_of(&mut self, id: ActorId) -> Option<KindRef> {
        Some(KindRef(id.0))
    }
}

impl ContentWorld for TestWorld {
    fn content(&self) -> &Content {
        &self.content
    }
    fn content_mut(&mut self) -> &mut Content {
        &mut self.content
    }
}

impl ShellServices for TestWorld {
    fn frame_time(&self) -> &FrameTime {
        &self.time
    }
    fn create_from_script(
        &mut self,
        _: &Vec3,
        _: Option<&Vec3>,
        _: f32,
        _: i32,
        _: ParticleScriptRef,
    ) -> EmitterId {
        EmitterId(1)
    }
    fn set_standard_draw(&mut self, _: ActorIndex, _: &mut DisplayList) {}
    fn spawn_egg_smoke(&mut self, _: &Vec3, _: Option<&Vec3>, _: f32) -> EmitterId {
        EmitterId(1)
    }
    fn explosion_script(&mut self) -> ParticleScriptRef {
        ParticleScriptRef(1)
    }
    fn play_one_shot(&mut self, _: ActorIndex, _: Option<&Vec3>, _: SoundDesc) {}
    fn start_shake_at(&mut self, _: ShakeAxis, _: f32, _: f32, _: &Vec3) -> ShakeRef {
        ShakeRef(1)
    }
    fn request_constant(&mut self, _: usize, _: f32, _: f32) {}
    fn fade_out_light(&mut self, _: LightId, _: f32, _: i32) -> i32 {
        0
    }
    fn start_animation(&mut self, actor: ActorIndex, index: AnimationIndex) {
        let this = self.framework.actors.get_mut(actor);
        this.territory.set_kind_state(index.0);
        self.started.push(index);
    }
    fn defer_message(&mut self, _: ActorIndex, _: u32) {}
    fn set_model(&mut self, _: ActorIndex, model: u16, _: u16) -> u16 {
        self.models.push(model);
        0
    }
    fn move_actor(&mut self, _: ActorIndex, motion: &mut Motion, _: MoveSteps) -> MoveResult {
        motion.vertical += 1.0;
        MoveResult::NONE
    }
}

/// Services of the lights the shell does not reach.
macro_rules! never {
    ($($name:ident($($ty:ty),*) $(-> $ret:ty)?;)*) => {
        $(
            fn $name(&mut self, $(_: $ty),*) $(-> $ret)? {
                unreachable!(concat!(stringify!($name), " is not reached by the unit tests"))
            }
        )*
    };
}

impl LightServices for TestWorld {
    fn allocate_light(&mut self) -> LightId {
        LightId(3)
    }
    fn set_light_position(&mut self, _: LightId, _: &Vec3) {}
    fn set_light_radii_pair(&mut self, _: LightId, _: f32, _: f32) {}
    fn set_light_colour(&mut self, _: LightId, _: &IntRgb) {}
    never! {
        set_light_radii(LightId, [f32; 2]);
        set_light_channels(LightId, i32, i32, i32);
        set_light_flags(LightId, i32);
        set_light_lit(LightId, i32);
        free_light(LightId);
        light_position(LightId) -> Vec3;
        light_flags(LightId) -> i32;
        light_colour(LightId) -> IntRgb;
        nearest_light(&Vec3) -> Option<LightId>;
        light_radii(LightId) -> [f32; 2];
    }
}

#[test]
fn a_shell_that_comes_down_to_its_anchor_explodes_once_and_stays() {
    let mut world = TestWorld::new(true);
    // Straight up: such a direction needs none of the ROM's sine tables.
    *local_mut::<_, Motion>(&mut world, SHELL) = Motion {
        anchor: Vec3::new(0.0, -200.0, 0.0),
        velocity: Vec3::new(0.0, 1400.0, 0.0),
        ..Motion::default()
    };
    let mut highest = 0.0_f32;
    let mut frames = 0;
    for _ in 0..1000 {
        frames += usize::from(world.started.is_empty());
        update(&mut world, SHELL);
        highest = highest.max(world.shell().position.y);
    }
    assert_eq!(world.started, [AnimationIndex(2)]);
    assert_eq!(world.shell().position.y, -200.0);
    // 1400 up against the gravity of 9800: a seventh of a second to the top, 100 units above.
    assert!((highest - 100.0).abs() < 2.0, "{highest}");
    assert!((380..=400).contains(&frames), "{frames}");
}

#[test]
fn the_bomblets_start_in_a_cross_above_the_arenas_floor() {
    let mut world = TestWorld::new(true);
    world.shell().target_yaw = 30.0;
    world.framework.player_sense.position = Vec3::new(0.0, 0.0, 500.0);
    local_mut::<_, Motion>(&mut world, SHELL).speed = 77.0;
    split(&mut world, SHELL);
    let first = world.spawned[0].1;
    for (turn, (position, yaw)) in world.spawned.iter().enumerate() {
        assert_eq!(position.y as f32, ARENA_FLOOR + BOMBLET_HEIGHT);
        assert_eq!((yaw - first).rem_euclid(360), 90 * turn as i32);
        let bomblet = ActorIndex(turn + 1);
        assert_eq!(local::<_, Motion>(&world, bomblet).speed, 77.0);
    }
    assert_eq!(world.spawned.len(), 4);
    world.models.dedup();
    assert_eq!(world.models.len(), 4, "each has a model of its own");
}

#[test]
#[should_panic(expected = "shell: bomblet spawn failed")]
fn a_bomblet_that_is_not_spawned_stops_the_game() {
    split(&mut TestWorld::new(false), SHELL);
}

#[test]
fn a_bomblet_keeps_what_the_move_steps_make_of_its_motion() {
    let mut world = TestWorld::new(true);
    world.shell().timer = 1.0;
    bomblet_update(&mut world, SHELL);
    bomblet_update(&mut world, SHELL);
    assert_eq!(local::<_, Motion>(&world, SHELL).vertical, 2.0);
}
