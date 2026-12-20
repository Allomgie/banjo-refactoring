//! Grunty Industries' plate and what holds it (`overlays/ch/billdrillplate.c`, overlay
//! `chbilldrillplate`): the bolts, the plate and the cover.
//!
//! Each drilled bolt spins out and falls; when three are left and when none is, a cutscene runs.
//! On the cutscene's step the plate lifts (spawning and later detonating the exploding chain
//! links on two maps), waits or falls to the floor, and carries an actor with it. The cover
//! explodes. One row of [`PlateRow`] per map holds what differs between the maps.
//!
//! | Original | Rust |
//! |---|---|
//! | `chbilldrillplate_entrypoint_0` | [`bolt_info`] |
//! | `chbilldrillplate_entrypoint_1` | [`plate_info`] |
//! | `chbilldrillplate_entrypoint_2` | [`cover_info`] |
//! | `func_80800024_chbilldrillplate` | [`bolt_first_update`] |
//! | `func_808000B0_chbilldrillplate` | [`bolt_update`] |
//! | `func_80800240_chbilldrillplate` | [`bolt_on_message`] |
//! | `func_808002A0_chbilldrillplate` | [`count_bolts`] |
//! | `func_80800358_chbilldrillplate` | [`plate_first_update`] |
//! | `func_80800408_chbilldrillplate` | [`plate_update`] |
//! | `func_80800738_chbilldrillplate` | [`plate_on_message`] |
//! | `func_80800924_chbilldrillplate` | [`plate_draw`] |
//! | `func_80800978_chbilldrillplate` | [`spawn_chain_links`] |
//! | `func_80800B9C_chbilldrillplate` | [`detonate_chain_links`] |
//! | `func_80800C98_chbilldrillplate` | [`floor_below`] |
//! | `func_80800D5C_chbilldrillplate` | [`cover_first_update`] |
//! | `func_80800DA4_chbilldrillplate` | [`cover_update`] |
//! | `func_80800F24_chbilldrillplate` | [`cover_on_message`] |
//! | `func_80800FCC_chbilldrillplate` | [`row_of_bolts`] |
//! | `func_80801020_chbilldrillplate` | [`row_of_plate`] |

use super::bill_drill_boulder::BillDrillServices;
use super::breakables::destroyed_exploder;
use crate::interactables::kind_data;
use crate::kind::{ActorInfo, KindEntry, KindState, local, local_mut};
use bt_core::math::trig::normalize_degrees;
use bt_core::math::vec3::{Vec3, add_assign, add_assign_xz_direction, copy};
use bt_game_core::actors::framework::animation::playback::AnimationIndex;
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::draw::DrawHook;
use bt_game_core::actors::framework::kind::{ActorHook, ActorId, MessageHook};
use bt_game_core::actors::framework::kit::find::{actors_of_id, nearest_to_point};
use bt_game_core::actors::framework::kit::link::TrackedActor;
use bt_game_core::actors::framework::markers::{
    MarkerId, clear_prop_flag, set_collidable, set_prop_flag,
};
use bt_game_core::actors::framework::messages::{Message, send_to_actor_id};
use bt_game_core::actors::framework::spawn::spawn_at_point;
use bt_game_core::actors::framework::world::{ParticleScriptRef, SoundScriptRef};
use bt_game_core::subsystems::camera::pod::PodFlags;
use bt_game_core::subsystems::effects::exploder::kind::ExploderOptions;
use bt_game_core::subsystems::progress::GameFlag;
use bt_game_core::world::manager::MapId;
use bt_game_core::world::spatial::SurfaceFlags;
use bt_render::gfx::display_list::DisplayList;

/// The actor id of the bolts.
pub const BOLT: ActorId = ActorId(0x3DC);
/// The actor id of the plate.
pub const PLATE: ActorId = ActorId(0x3DD);
/// The actor id of the cover.
pub const COVER: ActorId = ActorId(0x3DE);
/// The actor id of the chain links of the exploding chain links kind.
const CHAIN_LINKS: ActorId = ActorId(0x473);

/// The hall of Grunty Industries, where the plate is lifted on chains.
const HALL_MAP: u16 = 0x101;
/// The chamber, the other map with chain links.
const CHAMBER_MAP: u16 = 0x107;
/// How many rows the table has.
const ROW_COUNT: usize = 3;

/// The state of a bolt that is drilled, spinning out and falling.
const SPINNING: u32 = 2;
/// The state of a bolt that has fallen; the bolts at this state or beyond are not in place.
const FALLEN: u32 = 3;
/// The state of the plate while it is lifted, while it waits and while it falls.
const LIFTING: u32 = 2;
const WAITING: u32 = 3;
const FALLING: u32 = 4;
/// The state of the cover while it counts down.
const COUNTING_DOWN: u32 = 2;

/// How many bolts a plate has, and the numbers of bolts left that run the cutscene.
const BOLT_LIMIT: usize = 4;
const BOLTS_LEFT_FIRST: usize = 3;
const BOLTS_LEFT_LAST: usize = 0;

/// What a bolt does while it spins out, per second: yaw and height gained.
const SPIN_TURN: f32 = 600.0;
const SPIN_RISE: f32 = 50.0;
/// The speed a bolt is spun to be, either way.
const BOLT_SPIN: f32 = 200.0;
/// The seconds between the sounds of the spinning bolt, and how long it falls before the plate
/// is told.
const BOLT_TICK: f32 = 0.4;
const BOLT_FALL: f32 = 1.2;
/// How much a drilled bolt shakes.
const BOLT_SHAKE: i32 = 11;
/// The bounce's row of a bolt that is released.
const BOLT_BOUNCE: usize = 0x1B;
/// The animations of the bolt: struck, released, ended.
const BOLT_STRUCK: AnimationIndex = AnimationIndex(2);
const BOLT_RELEASED: AnimationIndex = AnimationIndex(3);
const BOLT_ENDED: AnimationIndex = AnimationIndex(4);

/// How much the plate and what it carries shake, and the animations of the plate: waiting, lifted
/// (counting down), counting down to its fall, fallen.
const PLATE_SHAKE: i32 = 8;
const PLATE_IDLE: AnimationIndex = AnimationIndex(1);
const PLATE_LIFTED: AnimationIndex = AnimationIndex(2);
const PLATE_WAITING: AnimationIndex = AnimationIndex(3);
const PLATE_FALLING: AnimationIndex = AnimationIndex(4);
const PLATE_FALLEN: AnimationIndex = AnimationIndex(5);
/// The speed of the plate's fall at the start and at each landing, and how fast it grows.
const FALL_SPEED: f32 = 600.0;
const FALL_ACCELERATION: f32 = 2500.0;
/// The seconds the plate waits, and its creak interval at the start of the waiting branch.
const START_DELAY: f32 = 1.0;
const WAITING_CREAK: f32 = 0.5;
/// The height of an actor the plate carries, above the plate.
const CARRIED_HEIGHT: f32 = 25.0;
/// The music track the lifting starts.
const LIFT_TRACK: i32 = 16;
/// The pod's options of the plate's shots.
const SHOT_OPTIONS: PodFlags = PodFlags(0x900);
/// The depth of the floor query: above and below the plate.
const FLOOR_ABOVE: f32 = 20.0;
const FLOOR_BELOW: f32 = 20.0;
/// What the floor query ignores.
const FLOOR_SKIP: SurfaceFlags = SurfaceFlags(0x20020);
/// The dust of the landing: how many bursts, the angle between them, how far they start, and the
/// scale, the capacity of the emitter.
const LANDING_BURSTS: i32 = 8;
const LANDING_ANGLE: f32 = 45.0;
const DUST_DISTANCE: (f32, f32) = (100.0, 120.0);
const LANDING_SCALE: f32 = 1.5;
const LANDING_EMITTER: i32 = 8;
const LANDING_SHAKE: (i32, f32, f32) = (0, 30.0, 0.9);
const LANDING_RUMBLE: (usize, f32, f32) = (0, 2.0, 0.3);

/// The chain links of the hall and of the chamber: where they hang, relative to the plate, in the
/// order they are spawned.
const HALL_LINKS: [(f32, f32, f32); 4] = [
    (180.0, 480.0, 180.0),
    (-180.0, 480.0, 180.0),
    (180.0, 480.0, -180.0),
    (-180.0, 480.0, -180.0),
];
const CHAMBER_LINKS: [(f32, f32, f32); 4] = [
    (130.0, 20.0, 130.0),
    (-130.0, 20.0, 130.0),
    (130.0, 20.0, -130.0),
    (-130.0, 20.0, -130.0),
];
/// Where the chain links are detonated, relative to the plate, in the hall and in the chamber.
const HALL_DETONATION: (f32, f32, f32) = (180.0, 680.0, 180.0);
const CHAMBER_DETONATION: (f32, f32, f32) = (130.0, 220.0, 130.0);

/// The cover's countdown after its activation, the dust of its explosion and what it explodes
/// with.
const COVER_DELAY: f32 = 0.16;
const COVER_DROP: f32 = 150.0;
const COVER_BURSTS: i32 = 5;
const COVER_ANGLE: f32 = 72.0;
const COVER_SCALE: f32 = 1.4;
const COVER_EMITTER: i32 = 5;
const COVER_EXPLOSION: ExploderOptions = ExploderOptions(8);
/// The speed of the cover's pieces.
const COVER_SPEED: (f32, f32) = (500.0, 600.0);

/// One row of the table of maps (`D_808010A0_chbilldrillplate`, 0x14 bytes): what differs between
/// the maps the plate is in.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PlateRow {
    /// The map the bolts and the cover are in (+0x00).
    pub bolts_map: u16,
    /// The map the plate is in and the cutscene plays in (+0x02).
    pub plate_map: u16,
    /// How far the plate is lifted above where it is placed (+0x04).
    pub lift: u16,
    /// The plate's model (+0x06).
    pub model: u16,
    /// The node camera of the shot when the plate rises (+0x08).
    pub shot_open: u16,
    /// The node camera of the shot when it waits (+0x0A).
    pub shot_waiting: u16,
    /// The flag that is set when the bolts are drilled (+0x0C).
    pub flag: u16,
    /// The cutscene (+0x0E).
    pub cutscene: u16,
    /// The actor id of the actor the plate carries; 0 for none (+0x10).
    pub carried: u16,
    /// Whether the plate leaves the cube grid when it is activated (+0x12).
    pub leaves_grid: bool,
    /// Whether the model's part is fixed at 0 (+0x13).
    pub fixed_part: bool,
}

/// The bolts', the plate's and the cover's ROM content.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BillDrillPlateData {
    /// `D_808010A0_chbilldrillplate`: the table of maps.
    pub rows: [PlateRow; ROW_COUNT],
    /// `D_808011B4_chbilldrillplate`: the sound of a spinning bolt.
    pub bolt_sound: SoundScriptRef,
    /// `D_808011C4_chbilldrillplate`: the sound the plate starts to move with.
    pub start_sound: SoundScriptRef,
    /// `D_808011D4_chbilldrillplate`: the plate's creak.
    pub creak_sound: SoundScriptRef,
    /// `D_808011E0_chbilldrillplate`: the sound of the landing.
    pub landing_sound: SoundScriptRef,
    /// `D_808011F0_chbilldrillplate`: the dust of the landing.
    pub landing_dust: ParticleScriptRef,
    /// `D_80801220_chbilldrillplate`: the sound of the chain links' detonation.
    pub detonation_sound: SoundScriptRef,
    /// `D_80801234_chbilldrillplate`: the sound of the cover's explosion.
    pub cover_sound: SoundScriptRef,
    /// `D_80801244_chbilldrillplate`: the dust of the cover's explosion.
    pub cover_dust: ParticleScriptRef,
}

/// The bolt's local state: the pitch speed it was given, the seconds to the next sound and to the
/// end of the fall (words 4 to 6).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Bolt {
    /// How fast the pitch turns, either way (word 4).
    pub spin: f32,
    /// The seconds to the next sound (word 5).
    pub tick: f32,
    /// The seconds of the fall left (word 6).
    pub fall_time: f32,
}

impl KindState for Bolt {}

/// The plate's local state (words 4 to 7).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Plate {
    /// The height the plate rests at, as it is placed (word 4).
    pub rest_height: f32,
    /// The part of the model that is shown (word 5).
    pub part: i32,
    /// The seconds to the next creak (word 6).
    pub creak: f32,
    /// How fast the plate falls (word 7).
    pub fall_speed: f32,
}

impl KindState for Plate {}

/// The plate's data block 0: the actor it carries and how far above the plate that one is.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Carried {
    /// The tracked actor.
    pub link: TrackedActor,
    /// Its height above the plate.
    pub height: f32,
}

impl KindState for Carried {}

/// The bolt's entry for the registry.
pub fn bolt_entry<W: BillDrillServices>() -> KindEntry<W> {
    KindEntry {
        data: kind_data(304, 0x808010DC),
        info: bolt_info::<W>,
    }
}

/// The plate's entry for the registry.
pub fn plate_entry<W: BillDrillServices>() -> KindEntry<W> {
    KindEntry {
        data: kind_data(304, 0x80801124),
        info: plate_info::<W>,
    }
}

/// The cover's entry for the registry.
pub fn cover_entry<W: BillDrillServices>() -> KindEntry<W> {
    KindEntry {
        data: kind_data(304, 0x8080116C),
        info: cover_info::<W>,
    }
}

/// The bolt's descriptor: the hooks of this module.
#[doc(alias = "chbilldrillplate_entrypoint_0")]
pub fn bolt_info<W: BillDrillServices>() -> ActorInfo<W> {
    ActorInfo {
        update: Some(bolt_update::<W> as ActorHook<W>),
        first_update: Some(bolt_first_update::<W> as ActorHook<W>),
        on_message: Some(bolt_on_message::<W> as MessageHook<W>),
        ..ActorInfo::default()
    }
}

/// The plate's descriptor: the hooks of this module.
#[doc(alias = "chbilldrillplate_entrypoint_1")]
pub fn plate_info<W: BillDrillServices>() -> ActorInfo<W> {
    let draw: DrawHook<W> = plate_draw::<W>;
    ActorInfo {
        update: Some(plate_update::<W> as ActorHook<W>),
        draw: Some(draw),
        first_update: Some(plate_first_update::<W> as ActorHook<W>),
        on_message: Some(plate_on_message::<W> as MessageHook<W>),
        ..ActorInfo::default()
    }
}

/// The cover's descriptor: the hooks of this module.
#[doc(alias = "chbilldrillplate_entrypoint_2")]
pub fn cover_info<W: BillDrillServices>() -> ActorInfo<W> {
    ActorInfo {
        update: Some(cover_update::<W> as ActorHook<W>),
        first_update: Some(cover_first_update::<W> as ActorHook<W>),
        on_message: Some(cover_on_message::<W> as MessageHook<W>),
        ..ActorInfo::default()
    }
}

/// The row of the map the bolts and the cover are in.
///
/// # Panics
///
/// If no row is for the current map (every caller reads through the original's null).
#[doc(alias = "func_80800FCC_chbilldrillplate")]
pub fn row_of_bolts<W: BillDrillServices>(world: &mut W) -> PlateRow {
    let map = world.current_map();
    world
        .content()
        .interactables
        .bill_drill_plate
        .rows
        .iter()
        .find(|row| MapId(row.bolts_map) == map)
        .copied()
        .expect("a row is for the map of the bolts (the original reads through null)")
}

/// The row of the map the plate is in.
///
/// # Panics
///
/// If no row is for the current map (every caller reads through the original's null).
#[doc(alias = "func_80801020_chbilldrillplate")]
pub fn row_of_plate<W: BillDrillServices>(world: &mut W) -> PlateRow {
    let map = world.current_map();
    world
        .content()
        .interactables
        .bill_drill_plate
        .rows
        .iter()
        .find(|row| MapId(row.plate_map) == map)
        .copied()
        .expect("a row is for the map of the plate (the original reads through null)")
}

/// A bolt whose flag is set is gone; the others are lit by the map and take a spin either way.
#[doc(alias = "func_80800024_chbilldrillplate")]
pub fn bolt_first_update<W: BillDrillServices>(world: &mut W, actor: ActorIndex) {
    let row = row_of_bolts(world);
    if world.progress_flag(GameFlag(row.flag)) {
        world.mark_for_deletion(actor);
    } else {
        world.set_tint_from_ambient(actor);
        let sign = if world.chance(0.5) { -1.0 } else { 1.0 };
        local_mut::<W, Bolt>(world, actor).spin = sign * BOLT_SPIN;
    }
}

/// A drilled bolt spins out of the plate; when the drill leaves it, it falls, and when its fall
/// has run the plate counts the bolts.
#[doc(alias = "func_808000B0_chbilldrillplate")]
pub fn bolt_update<W: BillDrillServices>(world: &mut W, actor: ActorIndex) {
    match world.actors().get(actor).territory.kind_state() {
        SPINNING => bolt_spins(world, actor),
        FALLEN => bolt_falls(world, actor),
        _ => {}
    }
}

/// The bolt's state of spinning out.
fn bolt_spins<W: BillDrillServices>(world: &mut W, actor: ActorIndex) {
    let mut tick = local::<W, Bolt>(world, actor).tick;
    let due = world.step_timer_or_expire(&mut tick);
    local_mut::<W, Bolt>(world, actor).tick = tick;
    if due {
        let position = world.actors().get(actor).position;
        let sound = world.content().interactables.bill_drill_plate.bolt_sound;
        world.play_one_shot(actor, &position, sound);
        local_mut::<W, Bolt>(world, actor).tick = BOLT_TICK;
    }
    let delta = world.frame_delta();
    let yaw = normalize_degrees(world.actors().get(actor).rotation.y + delta * SPIN_TURN);
    world.actors_mut().get_mut(actor).rotation.y = yaw;
    let delta = world.frame_delta();
    world.actors_mut().get_mut(actor).position.y += delta * SPIN_RISE;
    if world.shake_if_drilled(actor, BOLT_SHAKE) {
        world.set_bounce_yaw(yaw);
        world.start_bounce(BOLT_BOUNCE, actor);
        world.start_animation(actor, BOLT_RELEASED);
        clear_prop_flag(world, actor);
        set_collidable(world, actor, false);
        let position = world.actors().get(actor).position;
        let sound = world.content().interactables.bill_drill_plate.bolt_sound;
        world.play_one_shot(actor, &position, sound);
        local_mut::<W, Bolt>(world, actor).fall_time = BOLT_FALL;
    }
}

/// The bolt's state of falling.
fn bolt_falls<W: BillDrillServices>(world: &mut W, actor: ActorIndex) {
    let delta = world.frame_delta();
    let spin = local::<W, Bolt>(world, actor).spin;
    let pitch = normalize_degrees(world.actors().get(actor).rotation.x + delta * spin);
    world.actors_mut().get_mut(actor).rotation.x = pitch;
    let mut fall_time = local::<W, Bolt>(world, actor).fall_time;
    let over = world.step_timer(&mut fall_time);
    local_mut::<W, Bolt>(world, actor).fall_time = fall_time;
    if over {
        count_bolts(world);
    }
    if !world.actors().get(actor).presentation.bounces() {
        world
            .actors_mut()
            .get_mut(actor)
            .start_fade_out_and_delete();
        world.start_animation(actor, BOLT_ENDED);
        world.actors_mut().get_mut(actor).set_active(false);
    }
}

/// A drill strikes the bolt: it starts to spin out.
#[doc(alias = "func_80800240_chbilldrillplate")]
pub fn bolt_on_message<W: BillDrillServices>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    argument: i32,
) -> i32 {
    if message != Message::STRUCK {
        return 0;
    }
    if world.is_drilled_by(actor, MarkerId(argument as u8)) {
        world.actors_mut().get_mut(actor).set_active(true);
        world.start_animation(actor, BOLT_STRUCK);
    }
    1
}

/// Counts the bolts still in place; at three and at none the cutscene runs, and at none the
/// flag is set.
#[doc(alias = "func_808002A0_chbilldrillplate")]
pub fn count_bolts<W: BillDrillServices>(world: &mut W) {
    let bolts = actors_of_id(world.framework(), i32::from(BOLT.0), BOLT_LIMIT);
    let fallen = bolts
        .iter()
        .filter(|bolt| world.actors().get(**bolt).territory.kind_state() >= FALLEN)
        .count();
    let remaining = bolts.len() - fallen;
    if remaining == BOLTS_LEFT_FIRST || remaining == BOLTS_LEFT_LAST {
        let row = row_of_bolts(world);
        if remaining == BOLTS_LEFT_LAST {
            world.set_progress_flag(GameFlag(row.flag));
        }
        world.start_cutscene(MapId(row.plate_map), i32::from(row.cutscene));
    }
}

/// The plate is lifted above where it is placed, lit by the map, and takes the actor it carries
/// along.
#[doc(alias = "func_80800358_chbilldrillplate")]
pub fn plate_first_update<W: BillDrillServices>(world: &mut W, actor: ActorIndex) {
    let row = row_of_plate(world);
    world.fetch_data_block(actor, 0);
    let base = world.actors().get(actor).position.y;
    {
        let plate = local_mut::<W, Plate>(world, actor);
        plate.fall_speed = FALL_SPEED;
        plate.rest_height = base;
    }
    world.actors_mut().get_mut(actor).position.y = base + f32::from(row.lift);
    carried_mut(world, actor).link.clear();
    world.set_tint_from_ambient(actor);
    if row.carried != 0 {
        carried_mut(world, actor).height = CARRIED_HEIGHT;
    }
}

/// The data block of the plate that holds the actor it carries.
fn carried_mut<W: BillDrillServices>(world: &mut W, actor: ActorIndex) -> &mut Carried {
    world.actors_mut().get_mut(actor).local_data[0].or_default()
}

/// The plate's states: lifted and waiting (shaking, until the time is up) and falling.
#[doc(alias = "func_80800408_chbilldrillplate")]
pub fn plate_update<W: BillDrillServices>(world: &mut W, actor: ActorIndex) {
    world.fetch_data_block(actor, 0);
    match world.actors().get(actor).territory.kind_state() {
        LIFTING => {
            start_moving(world, actor);
            shake_with_carried(world, actor);
            if step_actor_timer(world, actor) {
                detonate_chain_links(world, actor);
                world.start_animation(actor, PLATE_FALLING);
            }
        }
        WAITING => {
            start_moving(world, actor);
            let mut creak = local::<W, Plate>(world, actor).creak;
            let creaks = world.step_timer(&mut creak);
            local_mut::<W, Plate>(world, actor).creak = creak;
            if creaks {
                let position = world.actors().get(actor).position;
                let sound = world.content().interactables.bill_drill_plate.creak_sound;
                world.play_one_shot(actor, &position, sound);
            }
            shake_with_carried(world, actor);
            if step_actor_timer(world, actor) {
                world.start_animation(actor, PLATE_IDLE);
                world.actors_mut().get_mut(actor).set_active(false);
            }
        }
        FALLING => plate_falls(world, actor),
        _ => {}
    }
}

/// The plate's sound when it starts to move, once.
fn start_moving<W: BillDrillServices>(world: &mut W, actor: ActorIndex) {
    if !world.actors().get(actor).lifecycle.kind_latch() {
        let position = world.actors().get(actor).position;
        let sound = world.content().interactables.bill_drill_plate.start_sound;
        world.play_one_shot(actor, &position, sound);
        world
            .actors_mut()
            .get_mut(actor)
            .lifecycle
            .set_kind_latch(true);
    }
}

/// Shakes the plate and, if it still holds one, the actor it carries.
fn shake_with_carried<W: BillDrillServices>(world: &mut W, actor: ActorIndex) {
    world.shake(actor, PLATE_SHAKE);
    if let Some(carried) = carried_actor(world, actor) {
        world.shake(carried, PLATE_SHAKE);
    }
}

/// The actor the plate carries, if the link still holds it: the link is validated first, as the
/// original's two calls do (a stale link is cleared).
fn carried_actor<W: BillDrillServices>(world: &mut W, actor: ActorIndex) -> Option<ActorIndex> {
    let mut link = carried_mut(world, actor).link;
    let found = if link.validate(world.framework()) {
        link.actor(world.framework())
    } else {
        None
    };
    carried_mut(world, actor).link = link;
    found
}

/// The actor the plate carries, asking the link once (the original's one call).
fn carried_actor_once<W: BillDrillServices>(
    world: &mut W,
    actor: ActorIndex,
) -> Option<ActorIndex> {
    let mut link = carried_mut(world, actor).link;
    let found = link.actor(world.framework());
    carried_mut(world, actor).link = link;
    found
}

/// Counts the actor's timer down; true when it is up.
fn step_actor_timer<W: BillDrillServices>(world: &mut W, actor: ActorIndex) -> bool {
    let mut timer = world.actors().get(actor).timer;
    let up = world.step_timer(&mut timer);
    world.actors_mut().get_mut(actor).timer = timer;
    up
}

/// The plate falls, faster each frame; on the floor it lands in dust and shaking.
fn plate_falls<W: BillDrillServices>(world: &mut W, actor: ActorIndex) {
    let delta = world.frame_delta();
    let speed = local::<W, Plate>(world, actor).fall_speed;
    world.actors_mut().get_mut(actor).position.y -= speed * delta;
    let speed = speed + FALL_ACCELERATION * delta;
    local_mut::<W, Plate>(world, actor).fall_speed = speed;
    if let Some(floor) = floor_below(world, actor, speed * delta)
        && world.actors().get(actor).position.y < floor
    {
        land(world, actor, floor);
    }
    if let Some(carried) = carried_actor(world, actor) {
        let height = carried_mut(world, actor).height;
        let y = world.actors().get(actor).position.y;
        world.actors_mut().get_mut(carried).position.y = height + y;
        world.sync_marker_rotation(carried);
    }
}

/// The plate lands on the floor.
fn land<W: BillDrillServices>(world: &mut W, actor: ActorIndex, floor: f32) {
    world.actors_mut().get_mut(actor).position.y = floor;
    local_mut::<W, Plate>(world, actor).fall_speed = FALL_SPEED;
    let position = world.actors().get(actor).position;
    let (sound, dust) = {
        let data = &world.content().interactables.bill_drill_plate;
        (data.landing_sound, data.landing_dust)
    };
    world.play_one_shot(actor, &position, sound);
    let emitter = world.add_emitter(LANDING_EMITTER);
    for burst in 0..LANDING_BURSTS {
        let mut point = Vec3::ZERO;
        copy(&mut point, &position);
        let distance = world.next_float_in(DUST_DISTANCE.0, DUST_DISTANCE.1);
        add_assign_xz_direction(&mut point, burst as f32 * LANDING_ANGLE, distance);
        world.run_particle_script(emitter, Some(&point), Some(&position), LANDING_SCALE, dust);
    }
    world.start_shake(LANDING_SHAKE.0, LANDING_SHAKE.1, LANDING_SHAKE.2);
    world.start_rumble(LANDING_RUMBLE.0, LANDING_RUMBLE.1, LANDING_RUMBLE.2);
    world.start_animation(actor, PLATE_FALLEN);
    world.actors_mut().get_mut(actor).set_active(false);
}

/// The plate's messages: the map's load starts the cutscene's step, its activation sets it up.
#[doc(alias = "func_80800738_chbilldrillplate")]
pub fn plate_on_message<W: BillDrillServices>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    argument: i32,
) -> i32 {
    match message {
        Message::MAP_LOADED => {
            let row = row_of_plate(world);
            if argument != i32::from(row.cutscene) {
                return 0;
            }
            world.actors_mut().get_mut(actor).set_active(true);
            let marker = world.actors().get(actor).marker;
            if world.progress_flag(GameFlag(row.flag)) {
                world.start_animation(actor, PLATE_LIFTED);
                world.actors_mut().get_mut(actor).timer = START_DELAY;
                world.start_track(LIFT_TRACK);
                spawn_chain_links(world, actor);
                local_mut::<W, Plate>(world, actor).part = 0;
                world.enter_pod_with_node_camera(
                    marker,
                    None,
                    i32::from(row.shot_open),
                    SHOT_OPTIONS,
                );
            } else {
                {
                    let plate = local_mut::<W, Plate>(world, actor);
                    plate.part = 1;
                    plate.creak = WAITING_CREAK;
                }
                world.start_animation(actor, PLATE_WAITING);
                world.actors_mut().get_mut(actor).timer = START_DELAY;
                world.enter_pod_with_node_camera(
                    marker,
                    None,
                    i32::from(row.shot_waiting),
                    SHOT_OPTIONS,
                );
            }
            1
        }
        Message::ACTIVATED => {
            activated(world, actor);
            0
        }
        _ => 0,
    }
}

/// The plate is activated: it sets its model, finds the actor it carries and goes into the state
/// the flag and the cutscene say.
fn activated<W: BillDrillServices>(world: &mut W, actor: ActorIndex) {
    world.fetch_data_block(actor, 0);
    let row = row_of_plate(world);
    if row.leaves_grid {
        world.leave_cube_grid(actor);
    }
    let marker = world.actors().get(actor).marker;
    let animation = world
        .markers()
        .get(marker.expect("the plate has a marker"))
        .animation;
    world.set_model(actor, row.model, animation);
    carried_mut(world, actor).link.clear();
    if row.carried != 0 {
        let position = world.actors().get(actor).position;
        let found = nearest_to_point(
            world.framework(),
            &position,
            Some(ActorId(row.carried)),
            None,
        )
        .actor;
        if let Some(found) = found {
            let marker = world.actors().get(found).marker;
            let mut link = carried_mut(world, actor).link;
            link.track(world.framework(), marker);
            carried_mut(world, actor).link = link;
        }
    }
    if !world.cutscene_runs(i32::from(row.cutscene)) {
        if world.progress_flag(GameFlag(row.flag)) {
            local_mut::<W, Plate>(world, actor).part = 0;
            let rest = local::<W, Plate>(world, actor).rest_height;
            world.actors_mut().get_mut(actor).position.y = rest;
        } else {
            local_mut::<W, Plate>(world, actor).part = 1;
        }
    }
    if let Some(carried) = carried_actor_once(world, actor) {
        let height = carried_mut(world, actor).height;
        let y = world.actors().get(actor).position.y;
        world.actors_mut().get_mut(carried).position.y = height + y;
        world.sync_marker_rotation(carried);
    }
}

/// The plate selects the part of its model, and is drawn as every actor.
#[doc(alias = "func_80800924_chbilldrillplate")]
pub fn plate_draw<W: BillDrillServices>(world: &mut W, actor: ActorIndex, list: &mut DisplayList) {
    let row = row_of_plate(world);
    let part = if row.fixed_part {
        0
    } else {
        local::<W, Plate>(world, actor).part
    };
    world.set_part_selector(1, part);
    world.draw_standard(actor, list);
}

/// Spawns the chain links around the plate: four in the hall, four in the chamber, none on the
/// other maps.
#[doc(alias = "func_80800978_chbilldrillplate")]
pub fn spawn_chain_links<W: BillDrillServices>(world: &mut W, plate: ActorIndex) {
    let position = world.actors().get(plate).position;
    for point in chain_link_points(world.current_map(), &position) {
        spawn_at_point(world, CHAIN_LINKS, &point, 0);
    }
}

/// The points the chain links are spawned at: the map's corners around the plate's position; none
/// in the other maps.
fn chain_link_points(map: MapId, position: &Vec3) -> Vec<Vec3> {
    let offsets = match map {
        MapId(HALL_MAP) => &HALL_LINKS,
        MapId(CHAMBER_MAP) => &CHAMBER_LINKS,
        _ => return Vec::new(),
    };
    offsets
        .iter()
        .map(|&(x, y, z)| {
            let mut point = Vec3 { x, y, z };
            add_assign(&mut point, position);
            point
        })
        .collect()
}

/// The chain links are set off at the plate, with a sound: in the hall and in the chamber.
#[doc(alias = "func_80800B9C_chbilldrillplate")]
pub fn detonate_chain_links<W: BillDrillServices>(world: &mut W, plate: ActorIndex) {
    let (x, y, z) = match world.current_map() {
        MapId(HALL_MAP) => HALL_DETONATION,
        MapId(CHAMBER_MAP) => CHAMBER_DETONATION,
        _ => return,
    };
    let position = world.actors().get(plate).position;
    let mut point = Vec3 { x, y, z };
    add_assign(&mut point, &position);
    world.replies_mut().set_vector(&point);
    send_to_actor_id(world, i32::from(CHAIN_LINKS.0), Message::TARGET_DETONATE, 0);
    let sound = world
        .content()
        .interactables
        .bill_drill_plate
        .detonation_sound;
    world.play_one_shot(plate, &point, sound);
}

/// The height of the floor under the plate, from a little above it (plus `extra_height`) to a
/// little below, ignoring the plate's own solid; none without a floor.
#[doc(alias = "func_80800C98_chbilldrillplate")]
pub fn floor_below<W: BillDrillServices>(
    world: &mut W,
    plate: ActorIndex,
    extra_height: f32,
) -> Option<f32> {
    let position = world.actors().get(plate).position;
    let mut top = Vec3::ZERO;
    copy(&mut top, &position);
    let mut bottom = Vec3::ZERO;
    copy(&mut bottom, &position);
    top.y += FLOOR_ABOVE + extra_height;
    bottom.y -= FLOOR_BELOW;
    clear_prop_flag(world, plate);
    let mut normal = Vec3::ZERO;
    let hit = world
        .segment_hit(&top, &mut bottom, &mut normal, FLOOR_SKIP)
        .is_some();
    set_prop_flag(world, plate);
    hit.then_some(bottom.y)
}

/// The cover is gone once the bolts are drilled; else it is lit by the map.
#[doc(alias = "func_80800D5C_chbilldrillplate")]
pub fn cover_first_update<W: BillDrillServices>(world: &mut W, actor: ActorIndex) {
    let row = row_of_bolts(world);
    if world.progress_flag(GameFlag(row.flag)) {
        world.mark_for_deletion(actor);
    } else {
        world.set_tint_from_ambient(actor);
    }
}

/// The cover explodes when its countdown is up: dust around it, and the exploder below it.
#[doc(alias = "func_80800DA4_chbilldrillplate")]
pub fn cover_update<W: BillDrillServices>(world: &mut W, actor: ActorIndex) {
    if world.actors().get(actor).territory.kind_state() != COUNTING_DOWN
        || !step_actor_timer(world, actor)
    {
        return;
    }
    let position = world.actors().get(actor).position;
    let mut origin = Vec3::ZERO;
    copy(&mut origin, &position);
    origin.y -= COVER_DROP;
    let (sound, dust) = {
        let data = &world.content().interactables.bill_drill_plate;
        (data.cover_sound, data.cover_dust)
    };
    world.play_one_shot(actor, &position, sound);
    let emitter = world.add_emitter(COVER_EMITTER);
    for burst in 0..COVER_BURSTS {
        let mut point = Vec3::ZERO;
        copy(&mut point, &position);
        let distance = world.next_float_in(DUST_DISTANCE.0, DUST_DISTANCE.1);
        add_assign_xz_direction(&mut point, burst as f32 * COVER_ANGLE, distance);
        world.run_particle_script(emitter, Some(&point), Some(&origin), COVER_SCALE, dust);
    }
    world.explode(actor, &origin, COVER_EXPLOSION);
}

/// The cover's messages: its activation starts the countdown if the bolts are drilled, the
/// exploder's speeds the pieces.
#[doc(alias = "func_80800F24_chbilldrillplate")]
pub fn cover_on_message<W: BillDrillServices>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    _argument: i32,
) -> i32 {
    match message {
        Message::ACTIVATED => {
            let row = row_of_bolts(world);
            if world.progress_flag(GameFlag(row.flag)) {
                world.start_animation(actor, PLATE_LIFTED);
                world.actors_mut().get_mut(actor).timer = COVER_DELAY;
                world.actors_mut().get_mut(actor).set_active(true);
            }
        }
        Message::EXPLODED => {
            let exploder = destroyed_exploder(world);
            world.set_exploder_speed(exploder, COVER_SPEED.0, COVER_SPEED.1);
        }
        _ => return 0,
    }
    1
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The chain links hang at the corners of the hall's and the chamber's plate, in the order the
    /// original spawns them (`func_80800978_chbilldrillplate`); in the other maps there are none.
    #[test]
    fn the_chain_links_hang_at_the_corners_of_the_plate() {
        let plate = Vec3 {
            x: 10.0,
            y: 20.0,
            z: 30.0,
        };
        let corner = |[x, y, z]: [f32; 3]| Vec3 {
            x: 10.0 + x,
            y: 20.0 + y,
            z: 30.0 + z,
        };
        assert_eq!(
            chain_link_points(MapId(0x101), &plate),
            [
                corner([180.0, 480.0, 180.0]),
                corner([-180.0, 480.0, 180.0]),
                corner([180.0, 480.0, -180.0]),
                corner([-180.0, 480.0, -180.0]),
            ]
        );
        assert_eq!(
            chain_link_points(MapId(0x107), &plate),
            [
                corner([130.0, 20.0, 130.0]),
                corner([-130.0, 20.0, 130.0]),
                corner([130.0, 20.0, -130.0]),
                corner([-130.0, 20.0, -130.0]),
            ]
        );
        assert!(chain_link_points(MapId(0x10B), &plate).is_empty());
    }
}
