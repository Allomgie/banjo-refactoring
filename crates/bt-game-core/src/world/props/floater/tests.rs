//! Unit tests of the floater's update and of block 0's layout. The first update and the descriptor need the whole
//! resource world and are compared with the original by the oracle (`world_props_floater`).

use super::*;
use crate::actors::framework::array::Actor;
use crate::actors::framework::kind::{ActorId, KindRef};
use crate::actors::framework::world::Framework;
use bt_core::math::trig::{SINE_TABLE_LEN, SineTable, normalize_degrees};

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

/// A world with one actor and a frame time that grows with every ask.
struct World {
    framework: Framework,
    asked: u32,
    block: FloaterWaves,
    /// How often the block was asked for and stored.
    block_asked: u32,
    stored: u32,
}

impl FloaterServices for World {
    fn waves(&mut self, actor: ActorIndex) -> FloaterWaves {
        assert_eq!(actor, ACTOR);
        self.block_asked += 1;
        self.block
    }
    fn set_waves(&mut self, actor: ActorIndex, waves: &FloaterWaves) {
        assert_eq!(actor, ACTOR);
        self.stored += 1;
        self.block = *waves;
    }
    fn frame_delta(&mut self) -> f32 {
        self.asked += 1;
        self.asked as f32 * 0.125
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

const ACTOR: ActorIndex = ActorIndex(0);

fn waves() -> FloaterWaves {
    let mut waves = FloaterWaves {
        pitch: Wave::new(40.0, 30.0),
        roll: Wave::new(50.0, 20.0),
        height: Wave::new(60.0, 10.0),
    };
    waves.pitch.phase = 3.0;
    waves.roll.phase = 11.0;
    waves.height.phase = 17.0;
    waves
}

fn world(waves: &FloaterWaves, roll: f32, pitch: f32, height: f32) -> World {
    install_sine_table();
    let mut framework = Framework::default();
    framework.actors.init();
    let at = framework.actors.push();
    assert_eq!(at, ACTOR);
    let actor = framework.actors.get_mut(at);
    set_local_float(actor, BASE_ROLL, roll);
    set_local_float(actor, BASE_PITCH, pitch);
    set_local_float(actor, BASE_HEIGHT, height);
    World {
        framework,
        asked: 0,
        block: *waves,
        block_asked: 0,
        stored: 0,
    }
}

#[test]
fn the_block_round_trips_and_is_three_waves_of_seven_words() {
    let mut block = [0u8; FloaterWaves::BYTES];
    let source = waves();
    source.write(&mut block);
    assert_eq!(FloaterWaves::read(&block), source);
    assert_eq!(FloaterWaves::BYTES, 0x54);
    assert_eq!(&block[0x08..0x0C], &40.0f32.to_be_bytes(), "pitch's period");
    assert_eq!(&block[0x1C + 0x08..0x1C + 0x0C], &50.0f32.to_be_bytes());
    assert_eq!(&block[0x38 + 0x08..0x38 + 0x0C], &60.0f32.to_be_bytes());
    assert_eq!(&block[0x38..0x3C], &17.0f32.to_be_bytes(), "height's phase");
    assert_eq!(FloaterWaves::read(&[0; 0x54]), FloaterWaves::ZEROED);
}

#[test]
fn the_update_steps_each_wave_by_its_own_ask_and_drives_roll_pitch_and_height() {
    let start = waves();
    let mut world = world(&start, 4.0, 30.0, 100.0);
    floater_update(&mut world, ACTOR);
    let mut expected = start;
    expected.pitch.update(0.125);
    expected.roll.update(0.25);
    expected.height.update(0.375);
    assert_eq!(world.asked, 3);
    assert_eq!(
        world.block, expected,
        "pitch first, roll second, height third"
    );
    assert_eq!(
        (world.block_asked, world.stored),
        (1, 3),
        "one ask, one store per wave"
    );
    let actor = world.framework.actors.get(ACTOR);
    assert_eq!(
        actor.rotation.z,
        normalize_degrees(4.0 + expected.roll.sample(-7.5, 7.5))
    );
    assert_eq!(
        actor.rotation.x,
        normalize_degrees(30.0 + expected.pitch.sample(-3.0, 3.0))
    );
    assert_eq!(
        actor.position.y,
        100.0 + expected.height.sample(-20.0, 20.0)
    );
}

#[test]
fn the_update_wraps_the_angles_into_degrees_and_leaves_the_other_axes() {
    let start = waves();
    let mut world = world(&start, -400.0, 359.0, 0.0);
    {
        let actor = world.framework.actors.get_mut(ACTOR);
        actor.rotation.y = 77.0;
        actor.position.x = 5.0;
        actor.position.z = 6.0;
    }
    floater_update(&mut world, ACTOR);
    let actor = world.framework.actors.get(ACTOR);
    assert!((0.0..=360.0).contains(&actor.rotation.z));
    assert!((0.0..=360.0).contains(&actor.rotation.x));
    assert_eq!(
        (actor.rotation.y, actor.position.x, actor.position.z),
        (77.0, 5.0, 6.0)
    );
}

#[test]
#[should_panic]
fn a_zeroed_floater_stops_at_its_first_step() {
    let mut world = world(&FloaterWaves::ZEROED, 0.0, 0.0, 0.0);
    floater_update(&mut world, ACTOR);
}

#[test]
fn the_local_floats_are_the_state_words_after_the_block_pointers() {
    let mut actor = Actor::default();
    set_local_float(&mut actor, BASE_PITCH, 2.5);
    assert_eq!(&actor.local_raw()[0x14..0x18], &2.5f32.to_be_bytes());
    assert_eq!(local_float(&actor, BASE_PITCH), 2.5);
    assert_eq!((BASE_ROLL, BASE_PITCH, BASE_HEIGHT), (0x10, 0x14, 0x18));
}
