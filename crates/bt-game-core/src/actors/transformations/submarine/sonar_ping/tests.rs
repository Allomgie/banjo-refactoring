//! Unit tests of the sonar ping: block 0's layout, the update's order and windows, the draw's rings, the spawn and
//! the descriptor's hooks. The oracle (`actors_transformations_submarine_sonar_ping`) compares each function with
//! the original.

use super::*;
use crate::actors::framework::kind::KindRef;
use crate::actors::framework::world::Framework;
use bt_core::math::trig::{SINE_TABLE_LEN, SineTable};
use std::ptr::fn_addr_eq;

/// Installs the synthetic sine table of the tests (not the game's).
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

const ACTOR: ActorIndex = ActorIndex(0);
const MARKER: MarkerId = MarkerId(3);
const OWNER: PlayerSlot = PlayerSlot(1);

/// A world with one actor that has a marker, and what the services were asked, in order.
struct World {
    framework: Framework,
    life: PingLife,
    delta: f32,
    owner_at: Vec3,
    calls: Vec<String>,
    /// Whether the actor's collidable bit was on while the area hit ran.
    on_during_hit: Option<bool>,
    /// The spawn's answer.
    spawns: bool,
}

impl PingServices for World {
    fn ping_life(&mut self, actor: ActorIndex) -> PingLife {
        assert_eq!(actor, ACTOR);
        self.calls.push("life".into());
        self.life
    }
    fn store_ping_life(&mut self, actor: ActorIndex, life: &PingLife) {
        assert_eq!(actor, ACTOR);
        self.calls.push("store".into());
        self.life = *life;
    }
    fn frame_delta(&mut self) -> f32 {
        self.calls.push("delta".into());
        self.delta
    }
    fn owner_position(&mut self, owner: PlayerSlot) -> Vec3 {
        assert_eq!(owner, OWNER);
        self.calls.push("owner".into());
        self.owner_at
    }
    fn pane_of(&mut self, owner: PlayerSlot) -> i32 {
        assert_eq!(owner, OWNER);
        self.calls.push("pane".into());
        7
    }
    fn add_wobble(&mut self, pane: i32, left: f32, right: f32) {
        assert_eq!(pane, 7);
        self.calls.push(format!("wobble {left} {right}"));
    }
    fn set_querier(&mut self, mode: i16, actor: ActorIndex) {
        assert_eq!(actor, ACTOR);
        self.calls.push(format!("querier {mode}"));
    }
    fn clear_querier(&mut self) {
        self.calls.push("clear".into());
    }
    fn hit_other_kinds(&mut self, point: &Vec3, radius: f32, attacker: MarkerId) {
        assert_eq!(attacker, MARKER);
        self.on_during_hit = Some(crate::actors::framework::markers::is_collidable(
            &self.framework,
            ACTOR,
        ));
        self.calls
            .push(format!("hit {} {} {} {radius}", point.x, point.y, point.z));
    }
    fn delete_marker_actor(&mut self, marker: MarkerId) {
        assert_eq!(marker, MARKER);
        self.calls.push("delete".into());
    }
    fn spawn_ping_actor(&mut self, position: &Vec3) -> Option<ActorIndex> {
        self.calls.push(format!(
            "spawn {} {} {}",
            position.x, position.y, position.z
        ));
        self.spawns.then_some(ACTOR)
    }
    fn ping_model(&mut self, marker: MarkerId) -> Option<AssetRef> {
        assert_eq!(marker, MARKER);
        self.calls.push("model".into());
        Some(AssetRef(9))
    }
    fn view_rotation(&mut self) -> Vec3 {
        self.calls.push("view".into());
        Vec3 {
            x: 1.0,
            y: 2.0,
            z: 3.0,
        }
    }
    fn set_ping_alpha(&mut self, alpha: i32) {
        self.calls.push(format!("alpha {alpha}"));
    }
    fn set_ping_render_mode(&mut self, mode: i32) {
        self.calls.push(format!("mode {mode}"));
    }
    fn draw_ping_model(
        &mut self,
        position: &Vec3,
        rotation: &Vec3,
        scale: f32,
        model: Option<AssetRef>,
    ) {
        assert_eq!(model, Some(AssetRef(9)));
        self.calls.push(format!(
            "draw {} {} {} / {} {} {} / {scale}",
            position.x, position.y, position.z, rotation.x, rotation.y, rotation.z
        ));
    }
}

impl ActorWorld for World {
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

fn world(age: f32) -> World {
    install_sine_table();
    let mut framework = Framework::default();
    framework.actors.init();
    let at = framework.actors.push();
    assert_eq!(at, ACTOR);
    framework.actors.get_mut(at).marker = Some(MARKER);
    framework.actors.get_mut(at).position = Vec3 {
        x: 100.0,
        y: 200.0,
        z: 300.0,
    };
    World {
        framework,
        life: PingLife { owner: OWNER, age },
        delta: 0.5,
        owner_at: Vec3 {
            x: 10.0,
            y: 20.0,
            z: 30.0,
        },
        calls: Vec::new(),
        on_during_hit: None,
        spawns: true,
    }
}

fn update(age: f32) -> World {
    let mut world = world(age);
    ping_update(&mut world, ACTOR);
    world
}

fn collidable(world: &World) -> bool {
    crate::actors::framework::markers::is_collidable(&world.framework, ACTOR)
}

#[test]
fn the_block_is_an_owner_word_and_an_age() {
    let life = PingLife {
        owner: PlayerSlot(0x0102_0304),
        age: 1.5,
    };
    let mut block = [0u8; PingLife::BYTES];
    life.write(&mut block);
    assert_eq!(block[..4], [1, 2, 3, 4]);
    assert_eq!(block[4..], 1.5f32.to_be_bytes());
    assert_eq!(PingLife::read(&block), life);
    assert_eq!(PingLife::BYTES, 8);
}

#[test]
fn the_update_follows_the_owner_sixty_above() {
    let world = update(1.0);
    let position = world.framework.actors.get(ACTOR).position;
    assert_eq!((position.x, position.y, position.z), (10.0, 80.0, 30.0));
}

#[test]
fn the_update_asks_in_the_original_s_order_and_stores_the_new_age() {
    let world = update(0.0);
    assert_eq!(world.calls[0], "life");
    assert_eq!(world.calls[1], "owner");
    assert_eq!(world.calls[2], "pane");
    assert!(world.calls[3].starts_with("wobble "));
    assert_eq!(
        world.calls[4..],
        ["querier 5", "hit 10 80 30 14", "clear", "delta", "store"]
    );
    assert_eq!(world.life.age, 0.5);
    assert!(
        !collidable(&world),
        "the area hit ends with the bit cleared"
    );
    assert_eq!(world.on_during_hit, Some(true));
    assert!(!world.calls.is_empty());
}

#[test]
fn the_wobble_is_a_counter_phase_pair_that_fades() {
    // age 0: phase 0, strength 3: sin 0 = 0, sin 180 = 0
    assert_eq!(update(0.0).calls[3], "wobble 0 0");
    // a quarter of the pulse period: sin 90 = 1, sin 270 = -1, strength 3 - 2.99 * (0.125 / 3)
    let world = update(0.125);
    let strength = remap_clamped(0.125, 0.0, 3.0, 3.0, 0.01);
    assert_eq!(world.calls[3], format!("wobble {} {}", strength, -strength));
}

#[test]
fn the_area_hit_runs_while_younger_than_three_seconds() {
    let world = update(2.9);
    assert!(world.calls.iter().any(|call| call == "querier 5"));
    let world = update(3.0);
    assert!(!world.calls.iter().any(|call| call.starts_with("hit ")));
    assert_eq!(world.on_during_hit, None);
    assert!(
        !world.calls.iter().any(|call| call == "clear"),
        "no querier outside the window"
    );
}

#[test]
fn the_radius_grows_from_fourteen_to_eight_hundred_forty() {
    let near_end = update(2.999);
    let radius: f32 = near_end.calls[5]
        .rsplit(' ')
        .next()
        .and_then(|word| word.parse().ok())
        .expect("a radius");
    assert!(radius > 839.0 && radius < 840.0, "{radius}");
}

#[test]
fn the_ping_is_deleted_past_four_point_two_seconds_only() {
    assert!(
        !update(3.5).calls.iter().any(|call| call == "delete"),
        "3.5 + 0.5 = 4.0"
    );
    let mut world = world(3.8);
    world.delta = 0.5;
    ping_update(&mut world, ACTOR);
    assert_eq!(world.calls.last().map(String::as_str), Some("delete"));
    // exactly the limit stays
    let mut at_limit = world_with_age_that_reaches(LIFETIME);
    ping_update(&mut at_limit, ACTOR);
    assert!(!at_limit.calls.iter().any(|call| call == "delete"));
}

/// A world whose update ends with an age of exactly the limit.
fn world_with_age_that_reaches(limit: f32) -> World {
    let mut world = world(0.0);
    world.delta = 0.0;
    world.life.age = limit;
    world
}

#[test]
fn the_draw_shows_one_ring_per_started_window() {
    let rings = |age: f32| {
        let mut world = world(age);
        ping_draw(&mut world, ACTOR, &mut DisplayList::default());
        world
            .calls
            .iter()
            .filter(|call| call.starts_with("draw "))
            .count()
    };
    assert_eq!(rings(0.0), 1);
    assert_eq!(rings(0.39), 1);
    assert_eq!(rings(0.4), 2);
    assert_eq!(rings(0.8), 3);
    assert_eq!(rings(3.0), 3);
    assert_eq!(rings(3.2), 2, "the first ring is past its three seconds");
    assert_eq!(rings(3.6), 1);
    assert_eq!(rings(3.9), 0);
}

#[test]
fn the_draw_asks_the_block_the_model_and_the_view_first_and_sets_alpha_and_mode_per_ring() {
    let mut world = world(0.0);
    ping_draw(&mut world, ACTOR, &mut DisplayList::default());
    assert_eq!(
        world.calls,
        [
            "life",
            "model",
            "view",
            // age 0: b = 40, sin 0 = 0: 10 + 40 + 0
            "alpha 50",
            "mode 2",
            "draw 100 200 300 / 1 2 3 / 0.5"
        ]
    );
}

#[test]
fn the_ring_scale_grows_with_its_own_age() {
    let mut world = world(1.0);
    ping_draw(&mut world, ACTOR, &mut DisplayList::default());
    let scale = remap_clamped(1.0, 0.0, 3.0, 0.5, 30.0);
    assert!(
        world
            .calls
            .iter()
            .any(|call| call.ends_with(&format!("/ {scale}")))
    );
    // the second ring is 0.4 younger
    let second = remap_clamped(0.6, 0.0, 3.0, 0.5, 30.0);
    assert!(
        world
            .calls
            .iter()
            .any(|call| call.ends_with(&format!("/ {second}")))
    );
}

#[test]
fn the_spawn_starts_at_the_owner_aged_zero_and_not_collidable() {
    let mut world = world(2.0);
    world.life = PingLife::default();
    set_collidable(&mut world, ACTOR, true);
    let marker = spawn_sonar_ping(&mut world, OWNER);
    assert_eq!(marker, MARKER);
    assert_eq!(
        world.life,
        PingLife {
            owner: OWNER,
            age: 0.0
        }
    );
    assert_eq!(world.calls[0], "owner");
    assert_eq!(world.calls[1], "spawn 10 20 30");
    assert_eq!(world.calls[2..], ["life", "store"]);
    assert!(!collidable(&world));
}

#[test]
#[should_panic(expected = "sonar ping: the spawn finds no actor")]
fn a_spawn_that_finds_no_actor_panics() {
    let mut world = world(0.0);
    world.spawns = false;
    spawn_sonar_ping(&mut world, OWNER);
}

#[test]
fn the_descriptor_holds_the_update_and_the_draw() {
    let info = sonar_ping_entry::<World>();
    assert_eq!(info.actor_id, ActorId(0x169));
    assert_eq!(PING_ACTOR, ActorId(0x169));
    assert!(fn_addr_eq(
        info.update.expect("an update"),
        ping_update::<World> as crate::actors::framework::kind::ActorHook<World>
    ));
    assert!(fn_addr_eq(
        info.draw.expect("a draw"),
        ping_draw::<World> as crate::actors::framework::draw::DrawHook<World>
    ));
    assert!(info.on_remove.is_none());
    assert!(info.first_update.is_none());
}
