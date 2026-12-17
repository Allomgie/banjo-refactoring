//! The proximity egg (`overlays/ch/egg/proximity.c`): a mine that lands, arms, waits for a player
//! to come near (with rumble) and explodes.
//!
//! Step K1b ported the launch; wave 4c's rest of `g6/egg_kinds` ports the rest: the descriptor
//! ([`proximity_egg_entry`]), the states ([`proximity_update`], [`enter`]), the zones
//! ([`update_zones`], [`rumble_near`], [`pick_up`]), the messages and the draw.
//!
//! The egg's state is the six bits of `territory` at +0x70 ([`ProximityState`]); data block 0 is
//! [`EggState`](super::common::EggState) and data block 1 the [`ProximityZones`] (the world hands
//! it out through [`ProximityView`]).
//!
//! Equivalence decisions:
//! - The zone of a player is a [`Zone`] (the original's -1, 0, 1, 2); the best player is an
//!   `Option<PlayerSlot>` (the original's -1).
//! - The deferred burst of the armed mine is the plain egg's [`burst_later`]
//!   (`cheggproximity_entrypoint_2`).
//! - Glitch G-1 (kept): [`armed`] with no best player reads the zone of the slot -1, which is the
//!   word before the zones, the last distance's bits, and compares it with the zone `Near`.

use super::common::{
    EggActorBounds, EggFlags, EggLaunchBounds, EggLightExit, EggSound, bounce_sound, egg_sparkle,
    expired, first_update, hit_test, release_light, set_sprite_speed, spawn_egg, update as step,
    velocity,
};
use super::motion::{clip_launch, set_bounces, set_fall, set_velocity};
use super::plain::{EggKindBounds, SPRITE_SPEED, aimed_trail, burst_later};
use crate::actors::framework::array::ActorIndex;
use crate::actors::framework::kind::{ActorId, ActorInfo};
use crate::actors::framework::markers::{MarkerId, set_collidable};
use crate::actors::framework::messages::Message;
use crate::actors::player::EggKind;
use crate::actors::player::PlayerSlot;
use crate::actors::player::input::RumbleRequest;
use bt_core::math::trig::atan2_degrees;
use bt_core::math::vec3::{Vec3, distance_squared_xz, is_zero};
use bt_render::gfx::display_list::DisplayList;

/// How close a player is to a proximity egg.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Zone {
    /// Out of reach (-1).
    Out = -1,
    /// Far (0): within 400 units in height and 400 in distance.
    Far = 0,
    /// Near (1): the egg goes off when the best player is here.
    Near = 1,
    /// Close (2): the player picks the egg up.
    Close = 2,
}

/// The proximity egg's state (`territory`'s six bits).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ProximityState(pub u32);

impl ProximityState {
    /// Thrown and flying up.
    pub const THROWN: Self = Self(1);
    /// Falling.
    pub const FALLING: Self = Self(2);
    /// Landed: waits for the pick-up.
    pub const LANDED: Self = Self(3);
    /// Arming.
    pub const ARMING: Self = Self(4);
    /// Fading to its armed look.
    pub const FADING: Self = Self(5);
    /// Armed: goes off when a player comes near.
    pub const ARMED: Self = Self(6);
}

/// Data block 1 of the proximity egg: what it knows of the players (0xAC bytes).
#[derive(Clone, Debug, PartialEq)]
pub struct ProximityZones {
    /// +0x00: the height of each player over the egg.
    pub dy: [f32; 8],
    /// +0x20: the squared flat distance of each player.
    pub distance: [f32; 8],
    /// +0x40: the zone of each player.
    pub zone: [Zone; 8],
    /// +0x60: the zone of the frame before.
    pub previous: [Zone; 8],
    /// +0x80: each player's rumble timer.
    pub rumble: [f32; 8],
    /// +0xA0: the nearest player in a zone.
    pub best: Option<PlayerSlot>,
    /// +0xA4: whether the zones are paused (a message 0x45 or 0x78).
    pub paused: bool,
    /// +0xA8: whether the pick-up dialog is up.
    pub dialog: bool,
}

impl Default for ProximityZones {
    fn default() -> Self {
        Self {
            dy: [0.0; 8],
            distance: [0.0; 8],
            zone: [Zone::Out; 8],
            previous: [Zone::Out; 8],
            rumble: [0.0; 8],
            best: None,
            paused: false,
            dialog: false,
        }
    }
}

/// The world's view of the proximity egg's data block 1.
pub trait ProximityView {
    /// The egg's zones.
    fn zones(&self, actor: ActorIndex) -> &ProximityZones;
    /// The egg's zones, to change.
    fn zones_mut(&mut self, actor: ActorIndex) -> &mut ProximityZones;
}

/// What the proximity egg asks of the lower crates, one method per original callee.
pub trait ProximityServices {
    /// `func_80101FDC`: starts a state of an actor (the state word and its timers).
    fn start_state(&mut self, actor: ActorIndex, state: ProximityState);
    /// `func_80101180`: sends a message to the actor with an id, from a marker.
    fn send_to_actor_id(&mut self, id: u32, message: Message, marker: MarkerId);
    /// `_subaddiedraw25d_entrypoint_1`: draws the actor's sprite.
    fn draw_25d(&mut self, actor: ActorIndex, list: &mut DisplayList);
}

/// What the proximity egg's functions need of the world.
pub trait ProximityBounds:
    EggKindBounds + EggLightExit + ProximityView + ProximityServices
{
}

impl<W> ProximityBounds for W where
    W: EggKindBounds + EggLightExit + ProximityView + ProximityServices
{
}

/// The proximity egg's descriptor (`cheggproximity_entrypoint_0`): its actor id and hooks; the rest
/// of the descriptor is initialised data of the build.
#[doc(alias = "cheggproximity_entrypoint_0")]
pub fn proximity_egg_entry<W: ProximityBounds>() -> ActorInfo<W> {
    ActorInfo {
        actor_id: ACTOR_ID,
        update: Some(proximity_update::<W>),
        draw: Some(proximity_draw::<W>),
        on_remove: Some(release_light::<W>),
        first_update: Some(first_update::<W>),
        on_message: Some(proximity_on_message::<W>),
        ..ActorInfo::default()
    }
}

fn marker_of<W: EggActorBounds>(world: &W, actor: ActorIndex) -> MarkerId {
    world
        .actors()
        .get(actor)
        .marker
        .expect("eggs: the actor has no marker")
}

fn state_of<W: EggActorBounds>(world: &W, actor: ActorIndex) -> u32 {
    world.actors().get(actor).territory.kind_state()
}

/// The proximity egg's messages (`func_808000A8_cheggproximity`): 0x4F removes the egg (1), 0x45
/// and 0x78 pause the zones, 0x40 arms it and finishes it; any other message gives 0.
#[doc(alias = "func_808000A8_cheggproximity")]
pub fn proximity_on_message<W: ProximityBounds>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    _argument: i32,
) -> i32 {
    match message.0 {
        0x4F => {
            world.framework_mut().mark_for_deletion(actor);
            return 1;
        }
        0x45 | 0x78 => world.zones_mut(actor).paused = true,
        0x40 => {
            enter(world, actor, ProximityState::ARMED);
            world.egg_state_mut(actor).flags.0 |= EggFlags::FINISHED.0;
        }
        _ => return 0,
    }
    1
}

/// The render mode of a translucent egg.
const TRANSLUCENT_MODE: u32 = 1;

/// Draws the egg; while its alpha is not full the render mode is 1 for the draw
/// (`func_80800164_cheggproximity`).
#[doc(alias = "func_80800164_cheggproximity")]
pub fn proximity_draw<W: ProximityBounds>(
    world: &mut W,
    actor: ActorIndex,
    list: &mut DisplayList,
) {
    let saved = world.actors().get(actor).presentation.render_mode();
    if world.actors().get(actor).alpha != 0xFF {
        world
            .actors_mut()
            .get_mut(actor)
            .presentation
            .set_render_mode(TRANSLUCENT_MODE);
    }
    world.draw_25d(actor, list);
    world
        .actors_mut()
        .get_mut(actor)
        .presentation
        .set_render_mode(saved);
}

/// The proximity egg's frame (`func_80800330_cheggproximity`): the state's step; then a finished,
/// not quiet egg tells the dialog's owner to close it (when up) and either bursts later (armed) or
/// is removed.
#[doc(alias = "func_80800330_cheggproximity")]
pub fn proximity_update<W: ProximityBounds>(world: &mut W, actor: ActorIndex) {
    let state = ProximityState(state_of(world, actor));
    match state {
        ProximityState::THROWN | ProximityState::FALLING => {
            if !hit_test(world, actor) {
                fly(world, actor, state == ProximityState::FALLING);
            }
        }
        ProximityState::LANDED => count_down(world, actor, ProximityState::ARMING),
        ProximityState::ARMING => count_down(world, actor, ProximityState::FADING),
        ProximityState::FADING => fade(world, actor),
        ProximityState::ARMED => armed(world, actor),
        _ => {}
    }
    let flags = world.egg_state(actor).flags;
    if flags.0 & EggFlags::FINISHED.0 != 0 && flags.0 & EggFlags::QUIET.0 == 0 {
        let marker = marker_of(world, actor);
        if world.zones(actor).dialog {
            world.send_to_actor_id(DIALOG_ACTOR, EGG_GONE, marker);
        }
        if state_of(world, actor) == ProximityState::ARMED.0 {
            world
                .deferred_mut()
                .push(burst_later::<W>, &[u32::from(marker.0) + 1]);
        } else {
            world.framework_mut().mark_for_deletion(actor);
        }
    }
}

/// How long a thrown egg flies before it falls.
const FALL_AGE: f32 = 0.199_996_95;

/// A flying egg (`func_8080048C_cheggproximity` thrown, `func_80800510_cheggproximity` falling):
/// at rest it lands; else the trail runs and the egg steps; a thrown egg older than
/// 0.2 seconds starts falling and a fallen egg that has expired is finished.
#[doc(alias = "func_8080048C_cheggproximity")]
#[doc(alias = "func_80800510_cheggproximity")]
pub fn fly<W: ProximityBounds>(world: &mut W, actor: ActorIndex, falling: bool) {
    if is_zero(&velocity(world, actor)) {
        enter(world, actor, ProximityState::LANDED);
        return;
    }
    aimed_trail(world, actor);
    step(world, actor);
    if falling {
        if expired(world, actor) {
            world.egg_state_mut(actor).flags.0 |= EggFlags::FINISHED.0;
        }
    } else if world.egg_state(actor).age > FALL_AGE {
        enter(world, actor, ProximityState::FALLING);
    }
}

/// The counting of a landed or arming egg (`func_80800588_cheggproximity`,
/// `func_808005EC_cheggproximity`): unless paused the zones are updated and, when nobody picks
/// the egg up and the timer runs out, the next state starts.
#[doc(alias = "func_80800588_cheggproximity")]
#[doc(alias = "func_808005EC_cheggproximity")]
pub fn count_down<W: ProximityBounds>(world: &mut W, actor: ActorIndex, next: ProximityState) {
    if !world.zones(actor).paused {
        update_zones(world, actor);
        if !pick_up(world, actor) {
            let mut timer = world.egg_state(actor).age;
            let done = world.frame_time().step_timer(&mut timer);
            world.egg_state_mut(actor).age = timer;
            if done {
                enter(world, actor, next);
            }
        }
    }
}

/// How much alpha the fading egg loses in a frame, and where it ends.
const FADE_STEP: u8 = 8;
const FADE_END: u8 = 0x79;

/// The fade to the armed look (`func_80800650_cheggproximity`): the zones and the rumble, then the
/// alpha drops by 8 a frame; below 0x79 the egg is armed.
#[doc(alias = "func_80800650_cheggproximity")]
pub fn fade<W: ProximityBounds>(world: &mut W, actor: ActorIndex) {
    update_zones(world, actor);
    rumble_near(world, actor);
    let alpha = world.actors().get(actor).alpha;
    if alpha < FADE_END {
        enter(world, actor, ProximityState::ARMED);
        return;
    }
    world.actors_mut().get_mut(actor).alpha = alpha.wrapping_sub(FADE_STEP);
}

/// The armed egg (`func_808006A4_cheggproximity`): with the best player of the frame before,
/// the zones and the rumble are updated; the egg is finished when that player is `Near`.
///
/// Glitch G-1: with no best player the original reads the word before the zones, the bits of the
/// last distance.
#[doc(alias = "func_808006A4_cheggproximity")]
pub fn armed<W: ProximityBounds>(world: &mut W, actor: ActorIndex) {
    let best = world.zones(actor).best;
    update_zones(world, actor);
    rumble_near(world, actor);
    let zones = world.zones(actor);
    let near = match best {
        Some(player) => zones.zone[player.0 as usize] as i32 == Zone::Near as i32,
        None => zones.distance[7].to_bits() == Zone::Near as u32,
    };
    if near {
        world.egg_state_mut(actor).flags.0 |= EggFlags::FINISHED.0;
    }
}

/// The dialog's actor id.
const DIALOG_ACTOR: u32 = 0x2C4;
/// The message an egg that has landed sends the dialog actor (`ch/egg/proximity.c`: the sender's
/// own landing branch; the argument is the egg's marker). Named from the sender; the receivers
/// (`bs/firstp.c`, `ch/fpsgame.c`) are not read.
const EGG_LANDED: Message = Message(0x73);
/// The message an egg that is finished, or that the player picks up, sends the dialog actor
/// (`ch/egg/proximity.c`; the argument is the egg's marker). Named from the sender.
const EGG_GONE: Message = Message(0x74);
/// The fall the egg starts falling with.
const FALL: (f32, f32) = (-3000.0, -22_000.0);
/// The timer of a landed egg (age): a second; the timer of an arming egg: 3.5 seconds.
const LANDED_TIME: f32 = 1.0;
const ARMING_TIME: f32 = 3.5;
/// The pool of the arming sound.
const ARMING_POOL: i32 = 4;

/// Enters a state and runs its setup (`func_80800718_cheggproximity`).
#[doc(alias = "func_80800718_cheggproximity")]
pub fn enter<W: ProximityBounds>(world: &mut W, actor: ActorIndex, state: ProximityState) {
    world.start_state(actor, state);
    let marker = marker_of(world, actor);
    match state {
        ProximityState::THROWN => world.zones_mut(actor).dialog = false,
        ProximityState::FALLING => set_fall(world, actor, FALL.0, FALL.1),
        ProximityState::LANDED => {
            set_collidable(world, actor, true);
            world.zones_mut(actor).dialog = true;
            bounce_sound(world, actor);
            world.egg_state_mut(actor).age = LANDED_TIME;
            world.send_to_actor_id(DIALOG_ACTOR, EGG_LANDED, marker);
        }
        ProximityState::ARMING => world.egg_state_mut(actor).age = ARMING_TIME,
        ProximityState::FADING => {
            let zones = world.zones_mut(actor);
            zones.previous = [Zone::Out; 8];
            zones.zone = [Zone::Out; 8];
            let this = world.actors().get(actor);
            let (positional, at) = (this.territory.sounds_are_positional(), this.position);
            world.play_pooled_sound(ARMING_POOL, positional, &at, EggSound::Arming);
        }
        _ => {}
    }
}

/// The squared distances the zones start at: out of reach, far, near.
const REACH: f32 = 160_000.0;
const FAR: f32 = 90_000.0;
const NEAR: f32 = 3600.0;

/// The zone of a squared distance and a height difference (the heights narrow it down).
fn zone_of(distance: f32, dy: f32) -> Zone {
    let mut zone = if REACH < distance {
        Zone::Out
    } else if FAR < distance {
        Zone::Far
    } else if NEAR < distance {
        Zone::Near
    } else {
        Zone::Close
    };
    if zone == Zone::Close {
        if -dy < 175.0 && dy < 100.0 {
            return zone;
        }
        zone = Zone::Near;
    }
    if zone == Zone::Near {
        if -dy < 300.0 && dy < 300.0 {
            return zone;
        }
        zone = Zone::Far;
    }
    if zone == Zone::Far {
        if -dy < 400.0 && dy < 400.0 {
            return zone;
        }
        zone = Zone::Out;
    }
    zone
}

/// Updates each player's zone and picks the nearest player in one (`func_80800874_cheggproximity`).
/// Players that are absent or busy are `Out`; the owner of a landed egg and every player while the
/// zones are paused keep their zones (and their previous ones). The best player is assigned after
/// the loop even when paused.
#[doc(alias = "func_80800874_cheggproximity")]
pub fn update_zones<W: ProximityBounds>(world: &mut W, actor: ActorIndex) {
    let owner = world.egg_state(actor).owner;
    let mut best: Option<usize> = None;
    let mut i = 0;
    while i < world.slot_count() {
        let player = PlayerSlot(i);
        let mut zone = Zone::Out;
        let landed = state_of(world, actor) == ProximityState::LANDED.0;
        if (!landed || player != owner) && !world.zones(actor).paused {
            if world.is_present(player) && !world.is_busy(player) {
                let at = world.player_position_of(player);
                let egg = world.actors().get(actor).position;
                let distance = distance_squared_xz(&at, &egg);
                let dy = at.y - egg.y;
                let zones = world.zones_mut(actor);
                zones.distance[i as usize] = distance;
                zones.dy[i as usize] = dy;
                zone = zone_of(distance, dy);
            }
            if zone != Zone::Out {
                let zones = world.zones(actor);
                if best.is_none_or(|b| zones.distance[i as usize] < zones.distance[b]) {
                    best = Some(i as usize);
                }
            }
            let zones = world.zones_mut(actor);
            zones.previous[i as usize] = zones.zone[i as usize];
            zones.zone[i as usize] = zone;
        }
        i += 1;
    }
    world.zones_mut(actor).best = best.map(|b| PlayerSlot(b as i32));
}

/// The rumble of a player in a zone: when it enters one and then once a second
/// (`func_80800AFC_cheggproximity`).
#[doc(alias = "func_80800AFC_cheggproximity")]
pub fn rumble_near<W: ProximityBounds>(world: &mut W, actor: ActorIndex) {
    if world.zones(actor).paused {
        return;
    }
    let mut i = 0;
    while i < world.slot_count() {
        let index = i as usize;
        if world.zones(actor).zone[index] != Zone::Out {
            let entered = world.zones(actor).previous[index] == Zone::Out;
            let mut timer = world.zones(actor).rumble[index];
            let due = entered || world.frame_time().step_timer(&mut timer);
            if !entered {
                world.zones_mut(actor).rumble[index] = timer;
            }
            if due {
                world.zones_mut(actor).rumble[index] = 1.0;
                world.rumble(
                    PlayerSlot(i),
                    RumbleRequest::Constant {
                        intensity: 1.0,
                        duration: 0.25,
                    },
                );
            }
        }
        i += 1;
    }
}

/// The item a player picks the egg up as.
const PICKUP_ITEM: i32 = 0x45;

/// The pick-up (`func_80800BF4_cheggproximity`): when the best player is `Close` the dialog is
/// closed, the player gets the egg, the sparkle plays and the egg goes; `true` then.
#[doc(alias = "func_80800BF4_cheggproximity")]
pub fn pick_up<W: ProximityBounds>(world: &mut W, actor: ActorIndex) -> bool {
    let zones = world.zones(actor);
    let Some(best) = zones.best else {
        return false;
    };
    if zones.zone[best.0 as usize] != Zone::Close {
        return false;
    }
    let marker = marker_of(world, actor);
    if world.zones(actor).dialog {
        world.send_to_actor_id(DIALOG_ACTOR, EGG_GONE, marker);
    }
    world.give_item(best, PICKUP_ITEM, 1);
    let at = world.actors().get(actor).position;
    egg_sparkle(world, &at, EggKind(6));
    world.framework_mut().mark_for_deletion(actor);
    true
}

/// The proximity egg's actor id.
const ACTOR_ID: ActorId = ActorId(0x160);

/// Launches a proximity egg for a player: the end point is clipped against the map (`from` to
/// `at`), the egg spawns there facing the way it flies, falls without bouncing and keeps the
/// state the spawn gave it (`cheggproximity_entrypoint_1`).
///
/// # Panics
/// As [`spawn_egg`].
#[doc(alias = "cheggproximity_entrypoint_1")]
pub fn launch<W: EggLaunchBounds>(
    world: &mut W,
    from: &Vec3,
    at: &Vec3,
    velocity: &Vec3,
    owner: PlayerSlot,
) -> ActorIndex {
    let end = clip_launch(world, from, *at);
    let egg = spawn_egg(world, ACTOR_ID, &end, owner);
    let this = world.actors_mut().get_mut(egg);
    this.scale = 0.25;
    this.rotation.y = atan2_degrees(velocity.x, velocity.z);
    set_bounces(world, egg, 0);
    set_fall(world, egg, 0.0, -22_000.0);
    set_velocity(world, egg, velocity);
    set_sprite_speed(world, egg, SPRITE_SPEED);
    egg
}
