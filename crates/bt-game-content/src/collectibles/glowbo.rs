//! The Glowbo (`overlays/ch/glowbo.c`, overlay `chglowbo`, 18 functions): the collectible of category 3, a
//! Glowbo that wanders along a route with a pulsing light and flees from the player, and the three kinds that
//! show a Glowbo in a reward: the paid Glowbo and the paid Mega Glowbo (what Mumbo and Humba hold while the
//! player pays) and the reward Glowbo that lands beside the player.
//!
//! | Original | Rust |
//! |---|---|
//! | `chglowbo_entrypoint_0` | [`glowbo_entry`], [`glowbo_info`] |
//! | `chglowbo_entrypoint_1` | [`paid_glowbo_entry`], [`paid_glowbo_info`] |
//! | `chglowbo_entrypoint_2` | [`paid_mega_glowbo_entry`], [`paid_mega_glowbo_info`] |
//! | `chglowbo_entrypoint_3` | [`reward_glowbo_entry`], [`reward_glowbo_info`] |
//! | `func_80800000_chglowbo` | [`pulse`] |
//! | `func_8080013C_chglowbo` | [`first_update`] |
//! | `func_808002F4_chglowbo` | [`update`] |
//! | `func_80800880_chglowbo` | [`on_message`] |
//! | `func_80800A48_chglowbo` | [`paid_first_update`] |
//! | `func_80800B10_chglowbo` | [`paid_update`] |
//! | `func_80800E28_chglowbo` | [`reward_first_update`] |
//! | `func_80800F64_chglowbo` | [`reward_update`] |
//! | `func_80801118_chglowbo` | [`reward_draw`] |
//! | `func_8080115C_chglowbo` | [`reward_on_message`] |
//! | `chglowbo_entrypoint_4` | [`spawn_reward_at_point`] |
//! | `chglowbo_entrypoint_5` | [`spawn_reward_at_player`] |
//! | `chglowbo_entrypoint_6` | [`queue_reward`] |
//! | `func_80801258_chglowbo` | [`arc_speed`] |
//!
//! # Equivalence decisions
//!
//! - **The kind's words** are views of the actor's own fields, named by what they mean here: the Mega Glowbo
//!   is the behaviour's bit 29 (`is_mega`); the animation's state is the kind state; the paid kinds wait for the
//!   host's release in the behaviour's talk latch (+0x74 bit 30, [`release_to_host`]) and end at the host with
//!   the lifecycle's bit 19, which the Glowbo of the Jolly Roger's Lagoon maps keeps as "has a section" (`unk64_19`);
//!   the paid kinds' frame count is the kind value of the ids; the circle's radius of a Glowbo that does not walk
//!   is the behaviour's placement value (+0x74 bits 15 to 7).
//! - **The inline block** (+0x18, the original's `GlowboActorData`) is the [`GlowboMotion`]: the target, the
//!   speed, the velocity and the gravity of the move steps' [`Motion`]. A Glowbo that does not walk keeps its home
//!   in the velocity's place (\[D\] the words are shared).
//! - **\[A\]** `arc_speed` loops for as long as the arc lasts: a step that never ends (gravity not below zero,
//!   a frame time of zero) would hang the original; the port stops at [`MAX_ARC_STEPS`].
//! - **\[A\]** The Glowbo's index is a row of the speed table (18 rows); a larger one stops the port where the
//!   original reads what follows the table.
//! - **The pulse's colour** converts floats to whole numbers: the row's channel times the pulse, truncated.

use bt_core::math::angle::yaw_between_points;
use bt_core::math::color::IntRgb;
use bt_core::math::curve_lookup::{CurvePoint, evaluate};
use bt_core::math::float::truncate_to_i32;
use bt_core::math::scalar::approach;
use bt_core::math::trig::normalize_degrees;
use bt_core::math::vec3::{
    Vec3, add_assign, add_assign_xz_direction, distance_xz, set_xz_direction,
    set_xz_direction_keep_y,
};
use bt_game_core::actors::framework::animation::playback::{AnimationIndex, SpeedDuration};
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::kind::{ActorId, ActorInfo};
use bt_game_core::actors::framework::kit::route::{Headings, SteerBlock, SteerOptions};
use bt_game_core::actors::framework::kit::section::SectionOptions;
use bt_game_core::actors::framework::markers::HandlersRef;
use bt_game_core::actors::framework::messages::Message;
use bt_game_core::actors::framework::player_sense::squared_distance_to_player;
use bt_game_core::actors::framework::spawn::spawn_at_point;
use bt_game_core::actors::framework::world::{ParticleScriptRef, SoundScriptRef};
use bt_game_core::actors::framework::{KindBlock, KindEntry};
use bt_game_core::actors::player::AnchorId;
use bt_game_core::collectibles::inventory::ItemId;
use bt_game_core::collectibles::{CollectibleCategory, CollectibleRef};
use bt_game_core::subsystems::cutscene::DelayedSound;
use bt_game_core::subsystems::physics::steps::{Motion, MoveResult, MoveSteps};
use bt_game_core::subsystems::progress::GameFlag;
use bt_game_core::world::manager::MapId;
use bt_render::gfx::display_list::DisplayList;
use bt_render::lighting::light_list::LightId;

use self::shared::{GlowboServices, RouteBlock};
use super::jiggy::shared::{follow_path_hook, standard_draw_hook};
use super::pickups::shared::kind_entry;
use crate::kind::{KindState, block, block_mut, local, local_mut};

pub mod shared;

#[cfg(test)]
pub(crate) mod tests;

/// The actor id of the Glowbo.
pub const GLOWBO: ActorId = ActorId(0x21B);
/// The actor id of the paid Glowbo.
pub const PAID_GLOWBO: ActorId = ActorId(0x29F);
/// The actor id of the paid Mega Glowbo.
pub const PAID_MEGA_GLOWBO: ActorId = ActorId(0x523);
/// The actor id of the reward Glowbo.
pub const REWARD_GLOWBO: ActorId = ActorId(0x2A0);

/// The overlay `chglowbo`'s place in the overlay table.
const OVERLAY: u16 = 414;

/// Where the descriptors lie (`D_808014C0_chglowbo`, `D_80801540_chglowbo`, `D_80801588_chglowbo`,
/// `D_808015D0_chglowbo`).
const GLOWBO_DESCRIPTOR: u32 = 0x8080_14C0;
const PAID_DESCRIPTOR: u32 = 0x8080_1540;
const PAID_MEGA_DESCRIPTOR: u32 = 0x8080_1588;
const REWARD_DESCRIPTOR: u32 = 0x8080_15D0;

/// The animation states of the Glowbo's kinds (the kind state).
const DELETE: u32 = 1;
const WALK: u32 = 2;
const CIRCLE: u32 = 0xA;
const FALL: u32 = 3;
const WAIT_FOR_HOST: u32 = 4;
const ARC: u32 = 5;
const SINK: u32 = 6;
const END: u32 = 7;
const LAND: u32 = 8;
const REST: u32 = 9;

/// The flag of the Mega Glowbo (`FLAG_056_STATE_MEGA_GLOWBO`) and the flag that makes a Glowbo collidable.
const MEGA_GLOWBO_FLAG: GameFlag = GameFlag(0x56);
const COLLIDABLE_FLAG: GameFlag = GameFlag(0x64E);
/// The first-time text of a Glowbo and the dialog of a Mega Glowbo.
const FIRST_GLOWBO_TEXT: GameFlag = GameFlag(0x2A);
const MEGA_GLOWBO_DIALOG: u32 = 0xD03;
/// The item of a Mega Glowbo.
const MEGA_ITEM: ItemId = ItemId::MEGA_GLOWBOS;

/// Wumba's wigwam: the maps' Glowbos are Mega there.
const WUMBA_WIGWAM: MapId = MapId(0x157);
/// The maps of the Jolly Roger's Lagoon whose Glowbos belong to a section.
const JOLLY_ROGERS_LAGOON: MapId = MapId(0x1A7);
const ATLANTIS: MapId = MapId(0x1A8);
const SEA_BOTTOM: MapId = MapId(0x1A9);

/// The scale that marks a Mega Glowbo in the placement, and the scales of the kinds.
const MEGA_PLACEMENT_SCALE: f32 = 2.0;
const MEGA_SCALE: f32 = 0.75;
const GLOWBO_SCALE: f32 = 0.4;
const PAID_SCALE: f32 = 0.25;

/// The red sparkle of the Glowbo's twinkle and the sparkle of its collection.
const RED_SPARKLE: i32 = 0x9E4;
const COLLECTED_SPARKLE: i32 = 6;

/// The Glowbo's speed at the start and the speed the paid and reward kinds fly at.
const START_SPEED: f32 = 100.0;
/// The pulse's bounds and step.
const PULSE_STEP: f32 = 0.02;
const PULSE_MIN: f32 = 0.6;
const PULSE_MAX: f32 = 1.0;
const PULSE_START: f32 = 0.5;
/// The light's radii and the height it hangs above the Glowbo.
const LIGHT_INNER: f32 = 100.0;
const LIGHT_OUTER: f32 = 750.0;
const LIGHT_HEIGHT: f32 = 150.0;

/// The move words of the Glowbo's walk and of the reward Glowbo's rest.
const WALK_STEPS: MoveSteps = MoveSteps(0x30_5425);
const REST_STEPS: MoveSteps = MoveSteps(0x50_1105);
/// The result bits of the rest's move that make the reward fade: the route is blocked, a wall is hit.
const REST_FADE_BITS: MoveResult = MoveResult(0x24);
/// The options of a steering step: the player and the actors are avoided, the obstacle is searched first and the
/// headings are swapped.
const STEER_OPTIONS: SteerOptions = SteerOptions(0x4803);

/// How many steps an arc may take before the port stops it.
pub const MAX_ARC_STEPS: u32 = 100_000;

/// The Glowbo's block 0 (`glowboStruct`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Glowbo {
    /// +0x00: the Glowbo's number in the registry, from 1.
    pub index: u32,
    /// +0x04: the point light that hangs above the Glowbo, once it has one.
    pub light: Option<LightId>,
    /// +0x08: the light's pulse, 0.6 to 1.
    pub pulse: f32,
    /// +0x0C: the time that must pass before the Glowbo makes its sound again.
    pub sound_cooldown: f32,
    /// +0x10: the speed the Glowbo accelerates to.
    pub top_speed: f32,
    /// +0x14: why the last steering step refused headings.
    pub block: SteerBlock,
    /// +0x16: whether the pulse rises.
    pub pulse_rising: bool,
    /// +0x17: the map section the Glowbo belongs to.
    pub section: u8,
}

impl KindState for Glowbo {}

/// The actor's inline block (+0x18): the move steps' motion, the Glowbo's own names for its words.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct GlowboMotion {
    /// +0x18: the player's place (walking) or where the arc ends (paid and reward kinds).
    pub target: Vec3,
    /// +0x24: the speed.
    pub speed: f32,
    /// +0x28: the velocity; its y is the vertical speed. A Glowbo that circles keeps its home here.
    pub velocity: Vec3,
    /// +0x34: the gravity of the arc.
    pub gravity: f32,
}

impl KindState for GlowboMotion {}

impl GlowboMotion {
    /// The move steps' motion of the words.
    fn as_motion(&self) -> Motion {
        Motion {
            anchor: self.target,
            speed: self.speed,
            velocity: self.velocity,
            vertical: self.gravity,
        }
    }

    /// Takes the words of the motion the steps have changed.
    fn take_motion(&mut self, motion: &Motion) {
        self.target = motion.anchor;
        self.speed = motion.speed;
        self.velocity = motion.velocity;
        self.gravity = motion.vertical;
    }
}

/// The ROM content of the Glowbo's overlay.
#[derive(Clone, Debug, PartialEq)]
pub struct GlowboData {
    /// The curve from the animation's time to the speed's scale (`D_808013B0_chglowbo`, three points).
    pub speed_curve: [CurvePoint; 3],
    /// The sound of a Glowbo that notices the player (`D_80801420_chglowbo`).
    pub notice_sound: SoundScriptRef,
    /// The sounds of the steps, at 0.3 and 0.8 of the animation (`D_80801430_chglowbo`, `D_8080143C_chglowbo`).
    pub step_sounds: [SoundScriptRef; 2],
    /// The sound of the reward Glowbo's landing (`D_80801448_chglowbo`).
    pub landing_sound: SoundScriptRef,
    /// The sound of the collection (`D_80801454_chglowbo`).
    pub collect_sound: SoundScriptRef,
    /// The light's colour at full pulse (`D_80801460_chglowbo`).
    pub light_colour: [i32; 3],
    /// The speed the Glowbo of each number accelerates to (`D_8080146C_chglowbo`, 18 rows).
    pub speeds: [f32; 18],
    /// How the animation's duration follows the speed (`D_808014B4_chglowbo`).
    pub movement: SpeedDuration,
    /// The paid Glowbo's trail of particles (`D_80801508_chglowbo`).
    pub burst: ParticleScriptRef,
    /// Where the reward Glowbo spawns when it has no player to land beside (`D_80801618_chglowbo`).
    pub reward_point: Vec3,
}

impl Default for GlowboData {
    fn default() -> Self {
        GlowboData {
            speed_curve: [CurvePoint::default(); 3],
            notice_sound: SoundScriptRef::default(),
            step_sounds: [SoundScriptRef::default(); 2],
            landing_sound: SoundScriptRef::default(),
            collect_sound: SoundScriptRef::default(),
            light_colour: [0; 3],
            speeds: [0.0; 18],
            movement: SpeedDuration {
                base: 0.0,
                per_unit: 0.0,
                minimum: 0.0,
            },
            burst: ParticleScriptRef::default(),
            reward_point: Vec3::default(),
        }
    }
}

/// Block 0, made with the actor.
fn glowbo_block() -> KindBlock {
    let mut block = KindBlock::default();
    block.set(Glowbo::default());
    block
}

/// Block 1, made with the actor.
fn route_block() -> KindBlock {
    let mut block = KindBlock::default();
    block.set(RouteBlock::default());
    block
}

/// The Glowbo's block 0.
fn glowbo<W: GlowboServices>(world: &W, actor: ActorIndex) -> &Glowbo {
    block(world, actor, 0)
}

/// The Glowbo's block 0, to change.
fn glowbo_mut<W: GlowboServices>(world: &mut W, actor: ActorIndex) -> &mut Glowbo {
    block_mut(world, actor, 0)
}

/// The inline block.
fn motion<W: GlowboServices>(world: &W, actor: ActorIndex) -> &GlowboMotion {
    local(world, actor)
}

/// The inline block, to change.
fn motion_mut<W: GlowboServices>(world: &mut W, actor: ActorIndex) -> &mut GlowboMotion {
    local_mut(world, actor)
}

/// The animation's state (the kind state).
fn state<W: GlowboServices>(world: &W, actor: ActorIndex) -> u32 {
    world.actors().get(actor).territory.kind_state()
}

/// Whether the Glowbo is a Mega Glowbo (the behaviour's bit 29).
fn is_mega<W: GlowboServices>(world: &W, actor: ActorIndex) -> bool {
    world.actors().get(actor).behaviour.kind_behaviour_bit_29()
}

/// The light of a Glowbo that has one.
///
/// # Panics
///
/// If the Glowbo has no light yet (the original passes the 0 on to the light list).
fn light_of<W: GlowboServices>(world: &W, actor: ActorIndex) -> LightId {
    glowbo(world, actor)
        .light
        .expect("glowbo: the Glowbo has no light")
}

/// `func_80800000_chglowbo`: pulses the light's colour between 0.6 and 1 of the row's colour.
///
/// # Panics
///
/// If the Glowbo has no light.
#[doc(alias = "func_80800000_chglowbo")]
pub fn pulse<W: GlowboServices>(world: &mut W, actor: ActorIndex) {
    let row = world.content().collectibles.glowbo.light_colour;
    let light = light_of(world, actor);
    let this = glowbo_mut(world, actor);
    if this.pulse_rising {
        this.pulse += PULSE_STEP;
        if this.pulse > PULSE_MAX {
            this.pulse = PULSE_MAX;
            this.pulse_rising = false;
        }
    } else {
        this.pulse -= PULSE_STEP;
        if this.pulse < PULSE_MIN {
            this.pulse = PULSE_MIN;
            this.pulse_rising = true;
        }
    }
    let pulse = this.pulse;
    let colour = IntRgb {
        r: truncate_to_i32(row[0] as f32 * pulse),
        g: truncate_to_i32(row[1] as f32 * pulse),
        b: truncate_to_i32(row[2] as f32 * pulse),
    };
    world.set_light_colour(light, &colour);
}

/// `func_8080013C_chglowbo`: the first update of the Glowbo. A placement scaled 2 is a Mega Glowbo (scale 0.75; deleted
/// once the player has it), the others have scale 0.4. A Glowbo without a territory circles in place with its
/// animation's state 0xA; the others take the speed of their number (a Mega Glowbo's of the first row). In the
/// Jolly Roger's Lagoon the Glowbo belongs to the map section its place lies in.
///
/// # Panics
///
/// If the number is past the speed table's 18 rows.
#[doc(alias = "func_8080013C_chglowbo")]
pub fn first_update<W: GlowboServices>(world: &mut W, actor: ActorIndex) {
    let mega = world.actors().get(actor).scale == MEGA_PLACEMENT_SCALE;
    let this = world.actors_mut().get_mut(actor);
    this.behaviour.set_kind_behaviour_bit_29(mega);
    if mega {
        this.behaviour.set_in_snapshot(true);
        this.scale = MEGA_SCALE;
    } else {
        this.scale = GLOWBO_SCALE;
    }
    if mega && world.flag_is_set(MEGA_GLOWBO_FLAG) {
        world.mark_for_deletion(actor);
        return;
    }
    if world.assign_territory_here(actor) {
        let speeds = world.content().collectibles.glowbo.speeds;
        let index = glowbo(world, actor).index as usize;
        world.actors_mut().get_mut(actor).timer = if mega { speeds[0] } else { speeds[index] };
    } else {
        world.actors_mut().get_mut(actor).timer = 0.0;
        world.start_state(actor, AnimationIndex(CIRCLE));
        let position = world.actors().get(actor).position;
        motion_mut(world, actor).velocity = position;
    }
    motion_mut(world, actor).speed = START_SPEED;
    let map = world.current_map();
    if map == JOLLY_ROGERS_LAGOON || map == ATLANTIS || map == SEA_BOTTOM {
        world
            .actors_mut()
            .get_mut(actor)
            .lifecycle
            .set_kind_latch_2(true);
        let section = world.section_of(actor);
        glowbo_mut(world, actor).section = section as u8;
    }
    block_mut::<_, RouteBlock>(world, actor, 1).0.reset();
}

/// The place the light hangs: above the Glowbo.
fn light_place(position: &Vec3) -> Vec3 {
    Vec3 {
        y: position.y + LIGHT_HEIGHT,
        ..*position
    }
}

/// `func_808002F4_chglowbo`: the update of the Glowbo. The Glowbo of a map section runs only while the section is
/// there. On screen it twinkles now and then. State 2, the walk: on the turn frames it flees from the player when
/// the player is present and in its territory or within 800 units, else it turns at random; it steers, turns,
/// accelerates to its speed (the number's within 800 units of the player, 100 else), moves by the curve of its
/// animation, carries its light and makes its sounds. State 0xA circles at the home. State 1 frees the light and
/// deletes the Glowbo.
///
/// # Panics
///
/// If a Glowbo that carries no light has one to free, and as the services do.
#[doc(alias = "func_808002F4_chglowbo")]
pub fn update<W: GlowboServices>(world: &mut W, actor: ActorIndex) {
    let section = glowbo(world, actor).section;
    if world.actors().get(actor).lifecycle.kind_latch_2()
        && !world.follow_section(actor, i32::from(section), SectionOptions(0xB))
    {
        return;
    }
    let delta = world.frame_delta();
    let on_screen = world.actors().get(actor).activity.drawn_this_frame();
    if on_screen && world.chance(0.05) {
        let position = world.actors().get(actor).position;
        let x = position.x + world.next_float_in(-30.0, 30.0);
        let y = position.y + world.next_float_in(25.0, 55.0);
        let z = position.z + world.next_float_in(-30.0, 30.0);
        world.spawn_twinkle(&Vec3 { x, y, z }, RED_SPARKLE);
    }
    let player = world.framework().player_sense.position();
    motion_mut(world, actor).target = player;
    match state(world, actor) {
        DELETE => {
            if let Some(light) = glowbo(world, actor).light {
                world.free_light(light);
            }
            world.mark_for_deletion(actor);
        }
        WALK => walk(world, actor, delta),
        CIRCLE => circle(world, actor, delta),
        _ => {}
    }
}

/// The settings of the data that the walk and the circle read.
fn curve_scale<W: GlowboServices>(world: &mut W, actor: ActorIndex) -> f32 {
    let time = world.animation_timer(actor);
    evaluate(&world.content().collectibles.glowbo.speed_curve, time)
}

/// The light's place and the pulse, for a Glowbo that has a light.
fn carry_light<W: GlowboServices>(world: &mut W, actor: ActorIndex) {
    if let Some(light) = glowbo(world, actor).light {
        let position = world.actors().get(actor).position;
        world.set_light_position(light, &light_place(&position));
        pulse(world, actor);
    }
}

/// State 2 of the update: the walk.
fn walk<W: GlowboServices>(world: &mut W, actor: ActorIndex, delta: f32) {
    if world.is_turn_frame(actor) {
        let near = world.main_player_present() != 0
            && (world.player_in_territory(actor)
                || squared_distance_to_player(world.framework(), actor) < 0x9C400);
        if near {
            let player = world.main_player();
            world.actors_mut().get_mut(actor).target_yaw =
                world.yaw_to_player_of(actor, player) - 180.0;
        } else {
            let block = glowbo(world, actor).block;
            world.turn_randomly_unless_blocked(actor, block, 0x3F, 0.4, 0x14, 0x28);
        }
        let mut route = block::<_, RouteBlock>(world, actor, 1).0;
        let this = world.actors().get(actor);
        let headings = Headings {
            wanted: this.rotation.y,
            goal: this.target_yaw,
        };
        world.steer(actor, &mut route, headings, 75.0, STEER_OPTIONS, None);
        block_mut::<_, RouteBlock>(world, actor, 1).0 = route;
        glowbo_mut(world, actor).block = route.block;
    }
    let route = block::<_, RouteBlock>(world, actor, 1).0;
    let block = glowbo(world, actor).block;
    world.turn_after_step(actor, &route.obstacle_position, block, 0.15, 8.0, 200.0);
    let position = world.actors().get(actor).position;
    let top_speed = if world
        .framework()
        .player_sense
        .player_within_circle(&position, 0x320)
    {
        world.actors().get(actor).timer
    } else {
        START_SPEED
    };
    glowbo_mut(world, actor).top_speed = top_speed;
    let speed = approach(motion(world, actor).speed, top_speed, delta * 250.0);
    motion_mut(world, actor).speed = speed;
    let movement = world.content().collectibles.glowbo.movement;
    world.set_duration_by_speed(actor, movement, speed);
    let scale = curve_scale(world, actor);
    let mut moved = motion(world, actor).as_motion();
    world.move_actor_scaled(actor, &mut moved, WALK_STEPS, scale);
    motion_mut(world, actor).take_motion(&moved);
    carry_light(world, actor);
    let position = world.actors().get(actor).position;
    if glowbo(world, actor).sound_cooldown <= 0.0
        && world.chance(0.1)
        && world
            .framework()
            .player_sense
            .player_within(&position, 0x5DC)
    {
        glowbo_mut(world, actor).sound_cooldown = 4.0;
        let sound = world.content().collectibles.glowbo.notice_sound;
        world.play_one_shot(actor, &position, sound);
    } else {
        let delta = world.frame_delta();
        glowbo_mut(world, actor).sound_cooldown -= delta;
    }
    step_sounds_at(world, actor);
}

/// The two step sounds, each once the animation has passed its time (0.3, 0.8).
fn step_sounds_at<W: GlowboServices>(world: &mut W, actor: ActorIndex) {
    let sounds = world.content().collectibles.glowbo.step_sounds;
    let position = world.actors().get(actor).position;
    world.play_one_shot_at(actor, Some(&position), sounds[0], 0.3);
    world.play_one_shot_at(actor, Some(&position), sounds[1], 0.8);
}

/// State 0xA of the update: the circle around the home.
fn circle<W: GlowboServices>(world: &mut W, actor: ActorIndex, delta: f32) {
    let home = motion(world, actor).velocity;
    let this = world.actors_mut().get_mut(actor);
    this.position = home;
    let radius = this.behaviour.placement_value() as f32;
    let yaw = this.rotation.y;
    add_assign_xz_direction(&mut this.position, yaw - 90.0, radius);
    let scale = curve_scale(world, actor);
    world.actors_mut().get_mut(actor).rotation.y += (delta * 100.0) * scale;
    carry_light(world, actor);
    let sounds = world.content().collectibles.glowbo.step_sounds;
    let position = world.actors().get(actor).position;
    if world.animation_passed(actor, 0.3) {
        world.play_one_shot(actor, &position, sounds[0]);
    }
    if world.animation_passed(actor, 0.8) {
        world.play_one_shot(actor, &position, sounds[1]);
    }
}

/// `func_80800880_chglowbo`: the message hook of the Glowbo. Activated: the Glowbo takes its route and is
/// collidable once the flag says so. Touched: sparkles; a Mega Glowbo starts its dialog, sets its flag and gives
/// the Mega Glowbo item, the others show the first-time text, mark the registry's entry and give a Glowbo; the sound,
/// the animation's state 1 and the light's end. The number message sets the number, the light message gives
/// the Glowbo its light (radii 100 and 750, pulse rising from 0.5). Others are not handled.
///
/// # Panics
///
/// If the touched Glowbo has no marker, and as the services do.
#[doc(alias = "func_80800880_chglowbo")]
pub fn on_message<W: GlowboServices>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    argument: i32,
) -> i32 {
    match message {
        Message::ACTIVATED => {
            world.acquire_route(actor);
            let on = world.flag_is_set(COLLIDABLE_FLAG);
            world.set_collidable(actor, on);
        }
        Message::TOUCHED => collected(world, actor),
        Message::COLLECTIBLE_NUMBER => glowbo_mut(world, actor).index = argument as u32,
        Message::COLLECTIBLE_LIGHT => {
            let light = world.allocate_light();
            world.set_light_radii_pair(light, LIGHT_INNER, LIGHT_OUTER);
            let this = glowbo_mut(world, actor);
            this.light = Some(light);
            this.pulse_rising = true;
            this.pulse = PULSE_START;
        }
        _ => return 0,
    }
    1
}

/// The touch of a Glowbo.
fn collected<W: GlowboServices>(world: &mut W, actor: ActorIndex) {
    let position = world.actors().get(actor).position;
    world.sparkle(&position, COLLECTED_SPARKLE);
    if is_mega(world, actor) {
        let marker = world.actors().get(actor).marker;
        world.start_talk(marker, MEGA_GLOWBO_DIALOG, 0, Some(&position), 0);
        world.set_progress_flag(MEGA_GLOWBO_FLAG);
        world.add_item(MEGA_ITEM);
    } else {
        world.first_time_dialog(FIRST_GLOWBO_TEXT, 0);
        let index = glowbo(world, actor).index;
        world.mark_collected(CollectibleRef::new(index, CollectibleCategory::GLOWBOS));
        world.add_item(ItemId::GLOWBOS);
    }
    let sound = world.content().collectibles.glowbo.collect_sound;
    world.play_one_shot(actor, &position, sound);
    world.start_state(actor, AnimationIndex(DELETE));
    if let Some(light) = glowbo(world, actor).light {
        world.set_light_radii_pair(light, 0.0, 0.0);
        world.set_light_channels(light, 0, 0, 0);
    }
}

/// Makes the actor a Mega Glowbo on Wumba's wigwam's map, and sets its scale (0.75, else the kind's).
fn set_paid_scale<W: GlowboServices>(world: &mut W, actor: ActorIndex) {
    let mega = world.current_map() == WUMBA_WIGWAM;
    let this = world.actors_mut().get_mut(actor);
    this.behaviour.set_kind_behaviour_bit_29(mega);
    this.scale = if mega { MEGA_SCALE } else { PAID_SCALE };
}

/// `func_80800A48_chglowbo`: the first update of the paid kinds: a Mega Glowbo in Wumba's wigwam, scale 0.75 or
/// 0.25, speed 100, the light with radii 100 and 750 and a pulse that rises from 0.5.
#[doc(alias = "func_80800A48_chglowbo")]
pub fn paid_first_update<W: GlowboServices>(world: &mut W, actor: ActorIndex) {
    set_paid_scale(world, actor);
    motion_mut(world, actor).speed = START_SPEED;
    let light = world.allocate_light();
    glowbo_mut(world, actor).light = Some(light);
    world.set_light_radii_pair(light, LIGHT_INNER, LIGHT_OUTER);
    let this = glowbo_mut(world, actor);
    this.pulse = PULSE_START;
    this.pulse_rising = true;
}

/// `func_80800B10_chglowbo`: the update of the paid kinds. A trail of particles every frame. State 4 waits for the
/// host's release ([`release_to_host`]) and starts the fall (3): the Glowbo turns to the target, finds its speed along
/// the arc ([`arc_speed`]), takes a vertical speed of 50 and plays a sound after a delay (state 5). The arc runs
/// until the target is reached; a Glowbo that ends at the host is deleted (state 1), the others sink (6, 7). The
/// frame count is the kind value of the ids.
///
/// # Panics
///
/// If the Glowbo has no light to turn off or free, and as [`arc_speed`].
#[doc(alias = "func_80800B10_chglowbo")]
pub fn paid_update<W: GlowboServices>(world: &mut W, actor: ActorIndex) {
    let position = world.actors().get(actor).position;
    let script = world.content().collectibles.glowbo.burst;
    world.create_from_script(&position, None, 1.0, 1, script);
    match state(world, actor) {
        WAIT_FOR_HOST => {
            if world.actors().get(actor).behaviour.talk_latched() {
                world.start_state(actor, AnimationIndex(FALL));
            }
        }
        FALL => {
            let target = motion(world, actor).target;
            let this = world.actors_mut().get_mut(actor);
            this.target_yaw = yaw_between_points(&this.position, &target);
            let distance = distance_xz(&this.position, &target);
            motion_mut(world, actor).velocity.y = distance / 25.0;
            motion_mut(world, actor).gravity = -80.0;
            apply_arc_speed(world, actor);
            motion_mut(world, actor).velocity.y = 50.0;
            world.actors_mut().get_mut(actor).ids.set_kind_value(0);
            let position = world.actors().get(actor).position;
            world.play_positional_sound_later(
                0.25,
                DelayedSound {
                    sound: 0x4DE,
                    pitch: 1.0,
                    volume: 0x4650,
                    position,
                    near: 500.0,
                    far: 2500.0,
                },
            );
            world.start_state(actor, AnimationIndex(ARC));
        }
        ARC => {
            apply_arc_speed(world, actor);
            let delta = world.frame_delta();
            let target = motion(world, actor).target;
            let position = world.actors().get(actor).position;
            if target.y < position.y || motion(world, actor).velocity.y > 0.0 {
                let this = motion_mut(world, actor);
                this.velocity.y += this.gravity * delta;
                let yaw = world.actors().get(actor).target_yaw;
                let this = motion_mut(world, actor);
                set_xz_direction_keep_y(&mut this.velocity, yaw, this.speed);
                let velocity = this.velocity;
                let this = world.actors_mut().get_mut(actor);
                add_assign(&mut this.position, &velocity);
                let count = this.ids.kind_value() + 1;
                this.ids.set_kind_value(count);
            } else if world.actors().get(actor).lifecycle.kind_latch_2() {
                world.start_state(actor, AnimationIndex(DELETE));
            } else {
                motion_mut(world, actor).target.y -= 75.0;
                world.start_state(actor, AnimationIndex(SINK));
            }
            world.actors_mut().get_mut(actor).rotation.x += 18.0;
            pulse(world, actor);
        }
        SINK => {
            let light = light_of(world, actor);
            world.set_light_channels(light, 0, 0, 0);
            let target = motion(world, actor).target;
            let this = world.actors_mut().get_mut(actor);
            if this.alpha >= 0xF {
                this.alpha -= 0xF;
            }
            if target.y < this.position.y {
                this.position.y += -6.0;
                return;
            }
            // The original tests the same condition twice; the second can only repeat the first.
            world.start_state(actor, AnimationIndex(END));
        }
        END => world.start_state(actor, AnimationIndex(DELETE)),
        DELETE => {
            let light = light_of(world, actor);
            world.free_light(light);
            world.mark_for_deletion(actor);
        }
        _ => {}
    }
}

/// Stores the arc's speed in the motion.
fn apply_arc_speed<W: GlowboServices>(world: &mut W, actor: ActorIndex) {
    let delta = world.frame_delta();
    let position = world.actors().get(actor).position;
    let this = motion_mut(world, actor);
    this.speed = arc_speed(this, &position, delta);
}

/// `func_80801258_chglowbo`: the speed along the arc: the distance to the target divided by the steps the arc takes
/// from the position, a step adding the gravity times the frame time to the vertical speed and the vertical speed to
/// the height, until the height is not above the target's and the vertical speed is not rising. 0 for an arc of no step.
///
/// # Panics
///
/// If the arc does not end within [`MAX_ARC_STEPS`] steps (a gravity that is not below zero, or a frame time of zero:
/// the original hangs).
#[doc(alias = "func_80801258_chglowbo")]
pub fn arc_speed(motion: &GlowboMotion, position: &Vec3, delta: f32) -> f32 {
    let mut height = position.y;
    let mut vertical = motion.velocity.y;
    let mut steps = 0u32;
    while motion.target.y < height || vertical > 0.0 {
        vertical += motion.gravity * delta;
        steps += 1;
        height += vertical;
        assert!(steps <= MAX_ARC_STEPS, "glowbo: the arc does not end");
    }
    let distance = distance_xz(position, &motion.target);
    if steps > 0 {
        distance / steps as f32
    } else {
        0.0
    }
}

/// `func_80800E28_chglowbo`: the first update of the reward Glowbo: the paid kinds' scale, a yaw within 110 degrees of
/// the player's, a target 400 units along it and 20 above the player's height, a vertical speed of 30 and a
/// gravity of -80, and a sound after a delay.
#[doc(alias = "func_80800E28_chglowbo")]
pub fn reward_first_update<W: GlowboServices>(world: &mut W, actor: ActorIndex) {
    set_paid_scale(world, actor);
    let player_yaw = world.main_player_yaw();
    let yaw = player_yaw + world.next_float_in(-110.0, 110.0);
    world.actors_mut().get_mut(actor).rotation.y = yaw;
    let player = world.framework().player_sense.position();
    let position = world.actors().get(actor).position;
    let this = motion_mut(world, actor);
    set_xz_direction(&mut this.target, yaw, 400.0);
    add_assign(&mut this.target, &position);
    this.target.y = player.y + 20.0;
    this.gravity = -80.0;
    this.velocity.y = 30.0;
    world.play_positional_sound_later(
        0.25,
        DelayedSound {
            sound: 0x4DE,
            pitch: 0.5,
            volume: 0x4650,
            position,
            near: 500.0,
            far: 2500.0,
        },
    );
}

/// `func_80800F64_chglowbo`: the update of the reward Glowbo. State 8 flies the arc, turning, and lands on the
/// target with a sound; state 9 settles upright, and the Glowbo fades out when it is blocked or hit a wall, or
/// when the player is not within 300 units.
#[doc(alias = "func_80800F64_chglowbo")]
pub fn reward_update<W: GlowboServices>(world: &mut W, actor: ActorIndex) {
    match state(world, actor) {
        LAND => {
            apply_arc_speed(world, actor);
            world.actors_mut().get_mut(actor).rotation.x += 18.0;
            let delta = world.frame_delta();
            let target = motion(world, actor).target;
            let position = world.actors().get(actor).position;
            if target.y < position.y || motion(world, actor).velocity.y > 0.0 {
                let this = motion_mut(world, actor);
                this.velocity.y += this.gravity * delta;
                let (speed, vertical) = (this.speed, this.velocity.y);
                let this = world.actors_mut().get_mut(actor);
                let yaw = this.rotation.y;
                add_assign_xz_direction(&mut this.position, yaw, speed);
                this.position.y += vertical;
            }
            let position = world.actors().get(actor).position;
            if position.y <= target.y && motion(world, actor).velocity.y <= 0.0 {
                let sound = world.content().collectibles.glowbo.landing_sound;
                world.play_one_shot(actor, &position, sound);
                let this = motion_mut(world, actor);
                this.velocity.y = 0.0;
                this.speed = START_SPEED;
                let this = world.actors_mut().get_mut(actor);
                this.position.y = target.y;
                this.rotation.x = normalize_degrees(this.rotation.x);
                this.timer = 6.0;
                world.start_state(actor, AnimationIndex(REST));
            }
        }
        REST => {
            let this = world.actors_mut().get_mut(actor);
            this.rotation.x += (360.0 - this.rotation.x) * 0.1;
            let mut moved = motion(world, actor).as_motion();
            let result = world.move_actor(actor, &mut moved, REST_STEPS);
            motion_mut(world, actor).take_motion(&moved);
            if result.any(REST_FADE_BITS) {
                world
                    .actors_mut()
                    .get_mut(actor)
                    .start_fade_out_and_delete();
            }
            let position = world.actors().get(actor).position;
            if !world
                .framework()
                .player_sense
                .player_within(&position, 0x12C)
            {
                world
                    .actors_mut()
                    .get_mut(actor)
                    .start_fade_out_and_delete();
            }
        }
        _ => {}
    }
}

/// `func_80801118_chglowbo`: the draw of the reward Glowbo: the environment colour grey with the actor's alpha, then
/// the standard draw.
#[doc(alias = "func_80801118_chglowbo")]
pub fn reward_draw<W: GlowboServices>(world: &mut W, actor: ActorIndex, list: &mut DisplayList) {
    let alpha = i32::from(world.actors().get(actor).alpha());
    world.set_env_colour(0x80, 0x80, 0x80, alpha);
    world.set_standard_draw(actor, list);
}

/// `func_8080115C_chglowbo`: the message hook of the reward Glowbo: a fall out of the world marks its marker for
/// deletion.
///
/// # Panics
///
/// If the actor has no marker.
#[doc(alias = "func_8080115C_chglowbo")]
pub fn reward_on_message<W: GlowboServices>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    _argument: i32,
) -> i32 {
    if message != Message::FELL_OUT {
        return 0;
    }
    let marker = world
        .actors()
        .get(actor)
        .marker
        .expect("glowbo: the reward Glowbo has a marker");
    world.mark_marker_for_deletion(marker);
    1
}

/// A random yaw of a reward Glowbo's spawn, whole degrees.
fn random_yaw<W: GlowboServices>(world: &mut W) -> i32 {
    truncate_to_i32(world.next_float_in(0.0, 359.0))
}

/// `chglowbo_entrypoint_4`: spawns a reward Glowbo at the fixed point, with a random yaw.
#[doc(alias = "chglowbo_entrypoint_4")]
pub fn spawn_reward_at_point<W: GlowboServices>(world: &mut W) {
    let point = world.content().collectibles.glowbo.reward_point;
    let yaw = random_yaw(world);
    spawn_at_point(world, REWARD_GLOWBO, &point, yaw);
}

/// `chglowbo_entrypoint_5`: the deferred hook that spawns a reward Glowbo at the main player's place, with a random
/// yaw.
#[doc(alias = "chglowbo_entrypoint_5")]
pub fn spawn_reward_at_player<W: GlowboServices>(world: &mut W, _words: &[u32]) {
    let point = world.main_player_anchor(AnchorId(1));
    let yaw = random_yaw(world);
    spawn_at_point(world, REWARD_GLOWBO, &point, yaw);
}

/// `chglowbo_entrypoint_6` (`queue_glowbo_reward`): queues the spawn of a reward Glowbo beside the player.
#[doc(alias = "chglowbo_entrypoint_6")]
pub fn queue_reward<W: GlowboServices>(world: &mut W) {
    world.push_deferred(spawn_reward_at_player::<W>);
}

/// The host's writes of a paid Glowbo (Mumbo's and Humba's): the target of the arc, the release (the behaviour's
/// talk latch, which state 4 waits for) and the end at the host (the lifecycle's bit 19).
pub fn release_to_host<W: GlowboServices>(world: &mut W, glowbo: ActorIndex, point: &Vec3) {
    motion_mut(world, glowbo).target = *point;
    let this = world.actors_mut().get_mut(glowbo);
    this.behaviour.set_talk_latched(true);
    this.lifecycle.set_kind_latch_2(true);
}

/// The Glowbo's descriptor entry's hooks: the first update, the update, the path follower, the standard draw and
/// the message hook.
pub fn glowbo_info<W: GlowboServices>() -> ActorInfo<W> {
    ActorInfo {
        actor_id: GLOWBO,
        first_update: Some(first_update::<W>),
        update: Some(update::<W>),
        alternative_update: Some(follow_path_hook::<W>),
        draw: Some(standard_draw_hook::<W>),
        handlers: Some(HandlersRef::DAMAGEABLE),
        on_message: Some(on_message::<W>),
        data_blocks: [Some(glowbo_block), Some(route_block)],
        ..ActorInfo::default()
    }
}

/// The paid kinds' hooks.
fn paid_info<W: GlowboServices>(actor_id: ActorId) -> ActorInfo<W> {
    ActorInfo {
        actor_id,
        first_update: Some(paid_first_update::<W>),
        update: Some(paid_update::<W>),
        alternative_update: Some(follow_path_hook::<W>),
        draw: Some(standard_draw_hook::<W>),
        data_blocks: [Some(glowbo_block), None],
        ..ActorInfo::default()
    }
}

/// The paid Glowbo's hooks.
pub fn paid_glowbo_info<W: GlowboServices>() -> ActorInfo<W> {
    paid_info(PAID_GLOWBO)
}

/// The paid Mega Glowbo's hooks.
pub fn paid_mega_glowbo_info<W: GlowboServices>() -> ActorInfo<W> {
    paid_info(PAID_MEGA_GLOWBO)
}

/// The reward Glowbo's hooks.
pub fn reward_glowbo_info<W: GlowboServices>() -> ActorInfo<W> {
    ActorInfo {
        actor_id: REWARD_GLOWBO,
        first_update: Some(reward_first_update::<W>),
        update: Some(reward_update::<W>),
        alternative_update: Some(follow_path_hook::<W>),
        draw: Some(reward_draw::<W>),
        on_message: Some(reward_on_message::<W>),
        ..ActorInfo::default()
    }
}

/// `chglowbo_entrypoint_0`: the Glowbo's entry of the family's list.
#[doc(alias = "chglowbo_entrypoint_0")]
pub fn glowbo_entry<W: GlowboServices>() -> KindEntry<W> {
    kind_entry(OVERLAY, GLOWBO_DESCRIPTOR, glowbo_info::<W>)
}

/// `chglowbo_entrypoint_1`: the paid Glowbo's entry of the family's list.
#[doc(alias = "chglowbo_entrypoint_1")]
pub fn paid_glowbo_entry<W: GlowboServices>() -> KindEntry<W> {
    kind_entry(OVERLAY, PAID_DESCRIPTOR, paid_glowbo_info::<W>)
}

/// `chglowbo_entrypoint_2`: the paid Mega Glowbo's entry of the family's list.
#[doc(alias = "chglowbo_entrypoint_2")]
pub fn paid_mega_glowbo_entry<W: GlowboServices>() -> KindEntry<W> {
    kind_entry(OVERLAY, PAID_MEGA_DESCRIPTOR, paid_mega_glowbo_info::<W>)
}

/// `chglowbo_entrypoint_3`: the reward Glowbo's entry of the family's list.
#[doc(alias = "chglowbo_entrypoint_3")]
pub fn reward_glowbo_entry<W: GlowboServices>() -> KindEntry<W> {
    kind_entry(OVERLAY, REWARD_DESCRIPTOR, reward_glowbo_info::<W>)
}
