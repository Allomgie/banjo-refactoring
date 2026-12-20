//! The jiggy-collect sequence (`overlays/ch/jigsaw/collect.c`, overlay `chjigsawcollect`, 7 functions,
//! actor id 0x4EF): the jiggy circles above the player on a rising arc with rising-pitch sounds and twinkles,
//! then spins up and vanishes in sparkles; the jingle plays and the music returns. [`start`] spawns it
//! (5-0 §5.2).
//!
//! | Original | Rust |
//! |---|---|
//! | `chjigsawcollect_entrypoint_0` | [`collect_entry`], [`collect_info`] |
//! | `func_8080000C_chjigsawcollect` | [`first_update`] |
//! | `func_808000CC_chjigsawcollect` | [`update`] |
//! | `func_80800524_chjigsawcollect` | [`on_remove`] |
//! | `func_808005A4_chjigsawcollect` | [`on_message`] |
//! | `func_808005B8_chjigsawcollect` | [`sparkle_at`] |
//! | `chjigsawcollect_entrypoint_1` | [`start`] |
//!
//! # Equivalence decisions
//!
//! - **\[D\]** The sparkle (`func_808005B8`) is declared `int` and returns nothing.
//! - **The state** is the actor's first data block (`JiggyCollect`); the light slot is stored whole there, not in
//!   the ids word.
//! - **The sequence's state is the actor's kind state** (bits 15 to 10 of the territory word): 1 circles, 2 spins
//!   up (`start_state` moves it from 1 to 2).
//! - **The latch** (`kind_latch`, bit 20 of the lifecycle word) says the jingle's track still ducks the music.
//! - **\[A\]** `territory_bit0` is written into bit 0 of the territory word of the new actor and read by no
//!   function of the unit.

use bt_core::math::angle::yaw_between_points;
use bt_core::math::scalar::{approach, remap_clamped};
use bt_core::math::trig::{normalize_degrees, normalize_degrees_signed};
use bt_core::math::vec3::{Vec3, add_assign_direction, copy};
use bt_game_core::actors::framework::KindEntry;
use bt_game_core::actors::framework::animation::playback::AnimationIndex;
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::kind::{ActorId, ActorInfo};
use bt_game_core::actors::framework::messages::Message;
use bt_game_core::actors::framework::spawn::spawn_at_point;
use bt_game_core::collectibles::{CollectibleCategory, CollectibleRef};
use bt_render::lighting::light_list::LightId;

use super::shared::{JiggyServices, Twinkle, follow_path_hook, standard_draw_hook, twinkle_around};
use crate::collectibles::pickups::shared::kind_entry;
use crate::kind::{KindState, block_mut, set_block};

/// The actor id of the collect sequence.
pub const JIGGY_COLLECT: ActorId = ActorId(0x4EF);

/// The overlay `chjigsawcollect`'s place in the overlay table.
const OVERLAY: u16 = 376;

/// Where the descriptor lies (`D_80800670_chjigsawcollect`).
const DESCRIPTOR: u32 = 0x8080_0670;

/// The kind states of the sequence.
const CIRCLING: u32 = 1;
const SPINNING_UP: u32 = 2;

/// The jingle's track, and the track of the music it ducks.
const JINGLE_TRACK: i32 = 0x1C;
const MUSIC_TRACK: i32 = 5;

/// How the jingle's track fades out (volume 0 over this many milliseconds).
const JINGLE_FADE_MS: i32 = 500;

/// Where the arc and the spin start, in degrees and degrees a second.
const START_ARC: f32 = -70.0;
const START_SPIN: f32 = 500.0;

/// How fast the orbit and the arc advance, in degrees a second.
const ORBIT_PER_SECOND: f32 = 600.0;
const ARC_PER_SECOND: f32 = 60.0;

/// The top of the arc.
const END_ARC: f32 = 90.0;

/// The arc below which the orbit's turns sound.
const SOUND_ARC_LIMIT: f32 = 70.0;

/// The pitch range of the turns' sounds.
const PITCH_LOW: f32 = 1.0;
const PITCH_HIGH: f32 = 1.2;

/// How high above the player's position the orbit's centre lies, and the radius the arc adds to.
const CENTRE_RISE: f32 = 120.0;
const RADIUS: f32 = 120.0;
const RADIUS_LOW: f32 = 10.0;
const RADIUS_HIGH: f32 = 40.0;

/// The distance of the sparkles from the jiggy's centre.
const SPARKLE_DISTANCE: f32 = 20.0;

/// The spin's top speed and how fast it grows (per second, in thousandths of the frame time).
const TOP_SPIN: f32 = 1600.0;
const SPIN_GROWTH: f32 = 1000.0;

/// The twinkles' chance and the sparkle kind of the end.
const TWINKLE_CHANCE: f32 = 0.08;
const END_SPARKLE: i32 = 0xA;

/// The light's fade at the end: the duration and the flags.
const LIGHT_FADE_DURATION: f32 = 2.2;
const LIGHT_FADE_FLAGS: i32 = 2;

/// How far above the jiggy its light hangs.
const LIGHT_RISE: f32 = 100.0;

/// The state of the sequence, the actor's first data block (0x14 bytes).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct JiggyCollect {
    /// The arc's angle, -70 to 90.
    pub arc: f32,
    /// The orbit's angle.
    pub orbit: f32,
    /// The jiggy's spin in degrees a second.
    pub spin: f32,
    /// The number of the jiggy being collected.
    pub jiggy: u32,
    /// The light, if the jiggy has one.
    pub light: Option<LightId>,
}

impl KindState for JiggyCollect {}

/// The registry item the sequence collects.
fn item_of(state: &JiggyCollect) -> CollectibleRef {
    CollectibleRef::new(state.jiggy, CollectibleCategory::JIGGIES)
}

/// `func_8080000C_chjigsawcollect`: the first update: a jiggy with a light row gets a light, the angles start,
/// the jingle and the music's track start.
#[doc(alias = "func_8080000C_chjigsawcollect")]
pub fn first_update<W: JiggyServices>(world: &mut W, actor: ActorIndex) {
    let (item, position) = {
        let state = *block_mut::<W, JiggyCollect>(world, actor, 0);
        (item_of(&state), world.actors().get(actor).position)
    };
    let light = if world.light_row(item).is_some() {
        let light = world.allocate_light();
        world.set_up_light(item, light);
        world.set_light_position(light, &position);
        Some(light)
    } else {
        None
    };
    let state = block_mut::<W, JiggyCollect>(world, actor, 0);
    state.light = light;
    state.orbit = 0.0;
    state.arc = START_ARC;
    state.spin = START_SPIN;
    world.start_track(JINGLE_TRACK);
    world.start_track(MUSIC_TRACK);
    world
        .actors_mut()
        .get_mut(actor)
        .lifecycle
        .set_kind_latch(true);
}

/// `func_808000CC_chjigsawcollect`: the update: state 1 circles the jiggy above the player on an arc, state 2
/// spins it up and sparkles it away; in both the jiggy sits on the arc around the player and its light
/// follows.
#[doc(alias = "func_808000CC_chjigsawcollect")]
pub fn update<W: JiggyServices>(world: &mut W, actor: ActorIndex) {
    let delta = world.frame_delta();
    let player = world.main_player();
    let mut player_position = world.player_position(player);
    player_position.y += CENTRE_RISE;
    match world.actors().get(actor).territory.kind_state() {
        CIRCLING => circle(world, actor, delta, &player_position),
        SPINNING_UP => spin_up(world, actor, delta),
        _ => {}
    }
    let state = *block_mut::<W, JiggyCollect>(world, actor, 0);
    let mut position = Vec3::ZERO;
    copy(&mut position, &player_position);
    let height = remap_clamped(state.arc, START_ARC, END_ARC, RADIUS_LOW, RADIUS_HIGH);
    add_assign_direction(&mut position, state.arc, state.orbit, RADIUS + height);
    world.actors_mut().get_mut(actor).position = position;
    if let Some(light) = state.light {
        let mut above = position;
        above.y += LIGHT_RISE;
        world.set_light_position(light, &above);
    }
}

/// State 1 of the update: the orbit and the arc advance; at the top of the arc the jiggy switches to state 2
/// and the music returns; at each turn of the orbit below the arc's limit a sound plays at a pitch the arc
/// sets; the jiggy faces the player and sparkles.
fn circle<W: JiggyServices>(world: &mut W, actor: ActorIndex, delta: f32, player: &Vec3) {
    let sounds = world.content().collectibles.jiggy.collect_sounds;
    let position = world.actors().get(actor).position;
    let state = block_mut::<W, JiggyCollect>(world, actor, 0);
    let previous_orbit = state.orbit;
    state.orbit += ORBIT_PER_SECOND * delta;
    state.arc += ARC_PER_SECOND * delta;
    let (arc, orbit) = (state.arc, state.orbit);
    if END_ARC <= arc {
        state.arc = END_ARC;
        world.start_state(actor, AnimationIndex(SPINNING_UP));
        if world.actors().get(actor).lifecycle.kind_latch() {
            end_music(world, actor);
        }
        world.play_one_shot(actor, &position, sounds[0]);
    } else if normalize_degrees_signed(previous_orbit) <= 0.0
        && 0.0 < normalize_degrees_signed(orbit)
        && normalize_degrees_signed(arc) < SOUND_ARC_LIMIT
    {
        let pitch = remap_clamped(
            normalize_degrees_signed(arc),
            -SOUND_ARC_LIMIT,
            SOUND_ARC_LIMIT,
            PITCH_LOW,
            PITCH_HIGH,
        );
        world.set_default_pitch(pitch);
        world.play_one_shot(actor, &position, sounds[1]);
    }
    let state = block_mut::<W, JiggyCollect>(world, actor, 0);
    state.arc = normalize_degrees_signed(state.arc);
    state.orbit = normalize_degrees_signed(state.orbit);
    let position = world.actors().get(actor).position;
    world.actors_mut().get_mut(actor).rotation.y =
        normalize_degrees(yaw_between_points(&position, player));
    let mut point = world.model_centre(actor);
    let pitch = world.next_float_in(0.0, 360.0);
    let yaw = world.next_float_in(0.0, 360.0);
    add_assign_direction(&mut point, pitch, yaw, SPARKLE_DISTANCE);
    sparkle_at(world, &point);
}

/// State 2 of the update: the spin grows to its top speed with twinkles and, every fourth frame, a sparkle; at
/// the top speed the jiggy bursts into sparkles, its light fades and the sequence is over.
fn spin_up<W: JiggyServices>(world: &mut W, actor: ActorIndex, delta: f32) {
    let state = block_mut::<W, JiggyCollect>(world, actor, 0);
    state.spin = approach(state.spin, TOP_SPIN, delta * SPIN_GROWTH);
    let spin = state.spin;
    world.actors_mut().get_mut(actor).rotation.y += delta * spin;
    twinkle_around(
        world,
        actor,
        TWINKLE_CHANCE,
        SPARKLE_DISTANCE,
        Twinkle::Gold,
    );
    if world.frame_masked(3) == 0 {
        let point = world.model_centre(actor);
        sparkle_at(world, &point);
    }
    if spin == TOP_SPIN {
        let position = world.actors().get(actor).position;
        world.sparkle(&position, END_SPARKLE);
        let light = block_mut::<W, JiggyCollect>(world, actor, 0).light;
        if let Some(light) = light {
            world.fade_out_light(light, LIGHT_FADE_DURATION, LIGHT_FADE_FLAGS);
            block_mut::<W, JiggyCollect>(world, actor, 0).light = None;
        }
        world.mark_for_deletion(actor);
    }
}

/// The jingle's track fades out and the music's returns; the latch is cleared.
fn end_music<W: JiggyServices>(world: &mut W, actor: ActorIndex) {
    world.fade_track(JINGLE_TRACK, 0, JINGLE_FADE_MS);
    world.stop_track_when_silent(JINGLE_TRACK);
    world
        .actors_mut()
        .get_mut(actor)
        .lifecycle
        .set_kind_latch(false);
}

/// `func_80800524_chjigsawcollect`: the removal: the light is freed and, if the jingle still ducks the music,
/// the music returns.
#[doc(alias = "func_80800524_chjigsawcollect")]
pub fn on_remove<W: JiggyServices>(world: &mut W, actor: ActorIndex) {
    let light = block_mut::<W, JiggyCollect>(world, actor, 0).light;
    if let Some(light) = light {
        world.free_light(light);
        block_mut::<W, JiggyCollect>(world, actor, 0).light = None;
    }
    if world.actors().get(actor).lifecycle.kind_latch() {
        end_music(world, actor);
    }
}

/// `func_808005A4_chjigsawcollect`: the message hook: no message is handled.
#[doc(alias = "func_808005A4_chjigsawcollect")]
pub fn on_message<W: JiggyServices>(
    _world: &mut W,
    _actor: ActorIndex,
    _message: Message,
    _argument: i32,
) -> i32 {
    0
}

/// `func_808005B8_chjigsawcollect`: a sparkle of the sequence's particle script at a point.
#[doc(alias = "func_808005B8_chjigsawcollect")]
pub fn sparkle_at<W: JiggyServices>(world: &mut W, point: &Vec3) {
    let script = world.content().collectibles.jiggy.collect_sparkle;
    world.create_from_script(point, None, 1.0, 1, script);
}

/// `chjigsawcollect_entrypoint_1`: spawns the collect sequence where the spawner is, for a jiggy; the
/// spawner's territory bit 0 is passed on.
///
/// # Panics
///
/// If the spawn makes no actor (the original writes through the result).
#[doc(alias = "chjigsawcollect_entrypoint_1")]
pub fn start<W: JiggyServices>(
    world: &mut W,
    spawner: ActorIndex,
    jiggy: CollectibleRef,
    territory_bit0: bool,
) {
    let position = world.actors().get(spawner).position;
    let actor = spawn_at_point(world, JIGGY_COLLECT, &position, 0)
        .expect("the jiggy-collect sequence is spawned");
    world
        .actors_mut()
        .get_mut(actor)
        .territory
        .set_sounds_are_positional(territory_bit0);
    set_block(
        world,
        actor,
        0,
        JiggyCollect {
            jiggy: jiggy.index,
            ..JiggyCollect::default()
        },
    );
}

/// The sequence's descriptor entry.
pub fn collect_info<W: JiggyServices>() -> ActorInfo<W> {
    ActorInfo {
        actor_id: JIGGY_COLLECT,
        first_update: Some(first_update::<W>),
        update: Some(update::<W>),
        alternative_update: Some(follow_path_hook::<W>),
        draw: Some(standard_draw_hook::<W>),
        on_remove: Some(on_remove::<W>),
        on_message: Some(on_message::<W>),
        ..ActorInfo::default()
    }
}

/// `chjigsawcollect_entrypoint_0`: the sequence's entry of the family's list.
#[doc(alias = "chjigsawcollect_entrypoint_0")]
pub fn collect_entry<W: JiggyServices>() -> KindEntry<W> {
    kind_entry(OVERLAY, DESCRIPTOR, collect_info::<W>)
}
