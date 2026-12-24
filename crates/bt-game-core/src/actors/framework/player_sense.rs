//! What the actors know of the players (`core2/1EE5DF0.c`, the framework's
//! 38 functions): wave 4a, group 3 (`player_sense.md`). **Step K0-D
//! declares [`PlayerSense`]** (T9, a field of `Framework`) and the list of
//! players in range; the functions are the unit's.
//!
//! **Step K0-g3 ported five of the 38** (the level-0 core of the plan):
//! [`refresh_player_sense`] (`func_8010D1E8`), [`PlayerSense::present`]
//! (`func_8010D23C`), [`PlayerSense::position`] (`func_8010D254`),
//! [`PlayerSense::player_within`] (`func_8010CAC0`) and
//! [`PlayerSense::player_within_cylinder`] (`func_8010CB0C`); step K1 ported
//! [`player_or_camera_position_in_play`] (`func_8010D640`).
//!
//! **The rest of the plan (wave 4a, worker w5)** ports the other 32:
//!
//! - the readers of the copy: [`PlayerSense::noticeable`],
//!   [`PlayerSense::transformation`], [`PlayerSense::movement_class`];
//! - the range tests that finish the six:
//!   [`PlayerSense::player_within_circle`] and the three that ask the
//!   "noticeable" word instead of the "present" one
//!   ([`PlayerSense::noticeable_player_within`] and its cylinder and circle);
//! - the territory: [`player_in_territory`], [`player_of_slot_in_territory`],
//!   [`player_in_territory_near_height`], [`player_in_territory_between`];
//! - distances and angles: [`squared_distance_to_player`],
//!   [`distance_to_player`], [`yaw_to_player`], [`yaw_to_player_of`],
//!   [`pitch_and_yaw_to_player`] (`func_8010CE28`, a K&R definition that the
//!   unit's list of functions missed; [`faces_player`] needs it),
//!   [`faces_player`], [`turn_to_player_and_animate`],
//!   [`turn_yaw_to_player_or_camera`];
//! - the party's slots: [`player_body_sphere`], [`collect_players_within`]
//!   with [`PlayersInRange::rewind`] and [`PlayersInRange::next_player`],
//!   [`player_touches_actor`], [`player_touches_sphere`],
//!   [`predicted_position`], [`predicted_anchor_position`],
//!   [`first_player_outside_transformations`], [`player_crossed_by`],
//!   [`nearest_player_in_cone`];
//! - the position the actors look at: [`player_or_camera_position`] and the
//!   hook [`forward_player_notice`].
//!
//! The eight functions of the TU that push players out of an actor
//! (`func_8010C788` to `func_8010C964`, `func_8010D690`, `func_8010D6E0`) are
//! `subsystems::physics`' and not ported here. No entry of
//! `mapping/deferred.toml` waits for this unit.
//!
//! **Original global to field.** `D_80136F50` (the position),
//! `D_80136F5C`, `D_80136F5E`, `D_80136F60` and `D_80136F64` are the first
//! five fields of [`PlayerSense`], `D_80136F68` to `D_80136F8C` its
//! `in_range` (written by [`collect_players_within`], read and advanced by
//! [`PlayersInRange::next_player`]). The frame's time step the predictions
//! read is `EngineWorld::frame_time`.
//!
//! **Equivalence decisions.**
//!
//! - \[E\] The range tests convert their integer arguments to float as the
//!   original does (`(f32)(s32)`), so an argument above `i32::MAX` reads as
//!   negative, as it does in the original (the `u32` parameter of
//!   `player_within` is the plan's, §5.4; its callers pass small constants).
//! - \[E\] The refresh stores each value as soon as the up-call returns it,
//!   in the original's order (position, present, noticeable, transformation,
//!   movement class); the up-calls read nothing of the sense, so the order
//!   cannot be seen, but it is the original's.
//! - \[E\] `present` and `noticeable` keep the low half of the word the
//!   up-call returns (the original stores into an `s16`, O1); the two
//!   getters hand the half back as a number.
//! - \[D\] `func_8010C9B0` and `func_8010CA74` have no `return` for the
//!   callee's result in the C ("the last call has no return statement");
//!   the value stays in the result register, so the port returns it, as
//!   the plan's C5 says (checked in the machine code of both, and compared
//!   in the oracle for all three).
//! - \[E\] The loops over the roster ask `slot_count` before every step, as
//!   the original's loop condition does.
//! - \[E\] [`player_crossed_by`]: the cylinder's height is one variable that
//!   grows with every present player tested, as in the original.
//! - \[G\] [`nearest_player_in_cone`]: the original hands `func_800F5BF0` a
//!   local point it never wrote, and the callee adds the player's aim offset
//!   to it. The port hands in the zero vector (the plan's decision; DEVIATIONS
//!   glitch candidate).
//! - \[G\] [`collect_players_within`]: a ninth hit would write the original's
//!   count word; the roster has eight slots, and the port panics
//!   ([`PlayersInRange::ROOM`], R-4.11).
//! - \[A\] [`predicted_position`] and [`predicted_anchor_position`]: a frame
//!   time of 0 makes the factor infinite, and a zero component of the move
//!   then stops the console (0 times infinity); the port yields NaN there.
//!   The specification's frame time is above 0 (the game's never is 0).
//! - The bridge: this module replaces `PhysicsWorld::refresh_player_sense`
//!   and `PhysicsWorld::player_sense_position`; the manager's call sites
//!   call [`refresh_player_sense`] and read [`PlayerSense::position`]. The
//!   rest of the unit replaces no method of the bridge.

use super::animation::playback::AnimationIndex;
use super::array::ActorIndex;
use super::markers::MarkerId;
use super::messages::{Message, send_to_marker};
use super::rotation::{turn_towards_and_animate, turn_yaw, yaw_towards};
use super::world::{
    ActorWorld, AnimationWorld, CutsceneWorld, EngineWorld, Framework, PlayerWorld, SpatialWorld,
    ViewWorld,
};
use crate::actors::player::AnchorId;
use crate::actors::player::PlayerSlot;
use crate::actors::player::TransformationMask;
use crate::actors::player::party::PartyWorld;
use bt_core::math::angle::{pitch_and_yaw_between_points, yaw_between_points};
use bt_core::math::float::truncate_to_i32;
use bt_core::math::geometry::{
    is_in_cone, is_point_in_circle_xz, is_point_in_cylinder, is_point_in_sphere,
    normalize_axis_and_cone_cosine, segment_cylinder_intersection_shared_output, spheres_overlap,
};
use bt_core::math::scalar::abs_f32;
use bt_core::math::trig::normalize_degrees_signed;
use bt_core::math::vec3::{self, Vec3};

/// The anchor of [`PlayerWorld::anchor_position`] that is the player's
/// position of the last frame.
pub const PREVIOUS_POSITION: i32 = 8;

/// What the actors know of the players (`D_80136F50` to `D_80136F8C`); the
/// frame's refresh fills it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PlayerSense {
    /// Where the main player was at the refresh (`D_80136F50`).
    pub position: Vec3,
    /// The low half of the word `PlayerWorld::main_player_present` hands
    /// out (`D_80136F5C`; O1). 0 while the sense is inactive.
    pub present: i16,
    /// The low half of the word `PlayerWorld::main_player_noticeable` hands
    /// out (`D_80136F5E`; O1).
    pub noticeable: i16,
    /// The main player's transformation (`D_80136F60`).
    pub transformation: i32,
    /// The main player's movement class (`D_80136F64`).
    pub movement_class: i32,
    /// The players the last range query found (`D_80136F68`).
    pub in_range: PlayersInRange,
}

/// The result of the last range query and the place its reader has reached
/// (`D_80136F68`: eight slots, the count, and the cursor `D_80136F8C`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PlayersInRange {
    /// The slots found, in ascending order.
    pub slots: [i32; PlayersInRange::ROOM],
    /// How many were found.
    pub count: i32,
    /// The next slot the reader takes.
    pub cursor: i32,
}

impl PlayerSense {
    /// Whether the main player is in play, as the refresh stored it (the
    /// halfword, sign-extended by the caller as the original's `int`
    /// result).
    #[doc(alias = "func_8010D23C")]
    pub fn present(&self) -> i16 {
        self.present
    }

    /// Where the main player was at the refresh.
    #[doc(alias = "func_8010D254")]
    pub fn position(&self) -> Vec3 {
        self.position
    }

    /// Whether the main player is in play and within `radius` of `centre`
    /// (on the sphere counts as within). False while the sense says the
    /// player is not present. The radius is read as the original's `int`.
    #[doc(alias = "func_8010CAC0")]
    pub fn player_within(&self, centre: &Vec3, radius: u32) -> bool {
        if self.present == 0 {
            return false;
        }
        is_point_in_sphere(centre, radius as i32 as f32, &self.position)
    }

    /// Whether the main player is in play and inside the upright cylinder
    /// around `centre`: `top` and `bottom` are heights relative to the
    /// centre (the lower may be negative), the radius excludes its circle.
    /// False while the sense says the player is not present.
    #[doc(alias = "func_8010CB0C")]
    pub fn player_within_cylinder(
        &self,
        centre: &Vec3,
        radius: i32,
        top: i32,
        bottom: i32,
    ) -> bool {
        if self.present == 0 {
            return false;
        }
        is_point_in_cylinder(
            centre,
            radius as f32,
            top as f32,
            bottom as f32,
            &self.position,
        )
    }

    /// Whether the main player is in play and strictly inside the circle
    /// around `centre` in the XZ plane (the heights are ignored). False
    /// while the sense says the player is not present. The radius is read
    /// as the original's `int`.
    #[doc(alias = "func_8010CB84")]
    pub fn player_within_circle(&self, centre: &Vec3, radius: i32) -> bool {
        if self.present == 0 {
            return false;
        }
        is_point_in_circle_xz(centre, radius as f32, &self.position)
    }

    /// As [`player_within`](Self::player_within), but false while the
    /// sense says the player may not be noticed (`noticeable` is 0), and
    /// the radius is the original's signed `int`.
    #[doc(alias = "func_8010C9B0")]
    pub fn noticeable_player_within(&self, centre: &Vec3, radius: i32) -> bool {
        if self.noticeable == 0 {
            return false;
        }
        is_point_in_sphere(centre, radius as f32, &self.position)
    }

    /// As [`player_within_cylinder`](Self::player_within_cylinder), but
    /// false while the player may not be noticed.
    #[doc(alias = "func_8010C9FC")]
    pub fn noticeable_player_within_cylinder(
        &self,
        centre: &Vec3,
        radius: i32,
        top: i32,
        bottom: i32,
    ) -> bool {
        if self.noticeable == 0 {
            return false;
        }
        is_point_in_cylinder(
            centre,
            radius as f32,
            top as f32,
            bottom as f32,
            &self.position,
        )
    }

    /// As [`player_within_circle`](Self::player_within_circle), but false
    /// while the player may not be noticed.
    #[doc(alias = "func_8010CA74")]
    pub fn noticeable_player_within_circle(&self, centre: &Vec3, radius: i32) -> bool {
        if self.noticeable == 0 {
            return false;
        }
        is_point_in_circle_xz(centre, radius as f32, &self.position)
    }

    /// Whether the actors may notice the main player, as the refresh stored
    /// it (the halfword, sign-extended by the caller as the original's
    /// `int` result).
    #[doc(alias = "func_8010D248")]
    pub fn noticeable(&self) -> i16 {
        self.noticeable
    }

    /// The main player's transformation at the refresh.
    #[doc(alias = "func_8010D278")]
    pub fn transformation(&self) -> i32 {
        self.transformation
    }

    /// The main player's movement class at the refresh.
    #[doc(alias = "func_8010D284")]
    pub fn movement_class(&self) -> i32 {
        self.movement_class
    }
}

/// Copies what the actors need to know of the main player into the sense:
/// the position and the words for "in play", "may be noticed", the
/// transformation and the movement class. The frame's update runs it before
/// the actors.
#[doc(alias = "func_8010D1E8")]
pub fn refresh_player_sense<W: ActorWorld + PlayerWorld>(world: &mut W) {
    let position = world.player_position();
    world.framework_mut().player_sense.position = position;
    let present = world.main_player_present();
    world.framework_mut().player_sense.present = present as i16;
    let noticeable = world.main_player_noticeable();
    world.framework_mut().player_sense.noticeable = noticeable as i16;
    let transformation = world.main_player_transformation();
    world.framework_mut().player_sense.transformation = i32::from(transformation.0);
    let movement_class = world.main_player_movement_class();
    world.framework_mut().player_sense.movement_class = movement_class.0;
}

impl PlayersInRange {
    /// R-4.11: the original writes past the eight slots into its own count
    /// if more players are found; the port panics.
    pub const ROOM: usize = 8;

    /// Starts the reader over: the next [`next_player`](Self::next_player)
    /// hands out the first player found.
    #[doc(alias = "func_8010CCE0")]
    pub fn rewind(&mut self) {
        self.cursor = 0;
    }

    /// The next player the last [`collect_players_within`] found; `None`
    /// (the original's -1) once the cursor has reached the count. The cursor
    /// advances only when a player is handed out.
    ///
    /// # Panics
    ///
    /// If the cursor, still below the count, lies outside the eight slots:
    /// the original reads beside its block there (R-4.11). The cursor starts
    /// at 0 and never passes the count, which is at most 8.
    #[doc(alias = "func_8010CCEC")]
    pub fn next_player(&mut self) -> Option<PlayerSlot> {
        if self.cursor >= self.count {
            return None;
        }
        let at = usize::try_from(self.cursor)
            .ok()
            .filter(|at| *at < Self::ROOM)
            .expect("players in range: the cursor lies outside the eight slots");
        self.cursor += 1;
        Some(PlayerSlot(self.slots[at]))
    }

    /// The players found, in ascending slot order.
    pub fn found(&self) -> impl Iterator<Item = PlayerSlot> + '_ {
        let count = usize::try_from(self.count).unwrap_or(0).min(Self::ROOM);
        self.slots.iter().take(count).map(|slot| PlayerSlot(*slot))
    }
}

/// Where the camera should look for the player: the player's position when
/// the sense says the main player is present and no cutscene runs, else the
/// camera's position. The cutscene is asked only when the player is present.
#[doc(alias = "func_8010D640")]
pub fn player_or_camera_position_in_play<W>(world: &mut W) -> Vec3
where
    W: ActorWorld + PlayerWorld + CutsceneWorld + ViewWorld,
{
    if world.framework().player_sense.present() != 0 && !world.in_cutscene() {
        world.player_position()
    } else {
        world.camera_position()
    }
}

// ---- the territory ----

/// Whether the player's position, taken at `point`, lies in the actor's
/// territory volume: the up-call with the actor's group and volume. The
/// volume index is passed as it is (-1 when the field is 0).
fn territory_holds<W: ActorWorld + SpatialWorld>(
    world: &mut W,
    actor: ActorIndex,
    point: &Vec3,
) -> bool {
    let territory = world.actors().get(actor).territory;
    world.territory_volume_at(
        point,
        territory.territory_group(),
        territory.territory_volume(),
    ) != -1
}

/// Whether the main player, as the sense has it, is inside the actor's
/// territory; true for an actor without one (group field 0).
#[doc(alias = "func_8010C500")]
pub fn player_in_territory<W: ActorWorld + SpatialWorld>(world: &mut W, actor: ActorIndex) -> bool {
    if world.actors().get(actor).territory.territory_group() == -1 {
        return true;
    }
    let position = world.framework().player_sense.position;
    territory_holds(world, actor, &position)
}

/// As [`player_in_territory`], for the player of a slot (its position is
/// asked only for an actor with a territory). The original passes a fourth
/// argument, the actor, that the callee does not read.
#[doc(alias = "func_8010C550")]
pub fn player_of_slot_in_territory<W>(world: &mut W, actor: ActorIndex, slot: PlayerSlot) -> bool
where
    W: ActorWorld + SpatialWorld + PlayerWorld,
{
    if world.actors().get(actor).territory.territory_group() == -1 {
        return true;
    }
    let position = world.player_position_of(slot);
    territory_holds(world, actor, &position)
}

/// As [`player_in_territory`], and the main player's height is strictly
/// within `range` of the actor's own. The territory is asked only when both
/// height tests hold. No caller in the game.
#[doc(alias = "func_8010C5C0")]
pub fn player_in_territory_near_height<W>(world: &mut W, actor: ActorIndex, range: f32) -> bool
where
    W: ActorWorld + SpatialWorld,
{
    let this = world.actors().get(actor);
    if this.territory.territory_group() == -1 {
        return true;
    }
    let (height, player) = (this.position.y, world.framework().player_sense.position);
    player.y < height + range && height - range < player.y && territory_holds(world, actor, &player)
}

/// As [`player_in_territory`], and the main player's height is strictly
/// below `reference.y + above` and strictly above `reference.y + below`
/// (both offsets are added, so a lower bound is a negative `below`). The
/// territory is asked only when both height tests hold.
#[doc(alias = "func_8010C668")]
pub fn player_in_territory_between<W>(
    world: &mut W,
    actor: ActorIndex,
    reference: &Vec3,
    above: f32,
    below: f32,
) -> bool
where
    W: ActorWorld + SpatialWorld,
{
    if world.actors().get(actor).territory.territory_group() == -1 {
        return true;
    }
    let player = world.framework().player_sense.position;
    player.y < reference.y + above
        && reference.y + below < player.y
        && territory_holds(world, actor, &player)
}

// ---- distances and angles ----

/// The squared distance from the actor to the main player, as an integer
/// (the sum of squares converted by truncation).
///
/// # Panics
///
/// If the squared distance does not fit an `i32` (from 2^31, a distance of
/// about 46341): the console stops there ([`truncate_to_i32`]).
#[doc(alias = "func_8010C710")]
pub fn squared_distance_to_player(framework: &Framework, actor: ActorIndex) -> i32 {
    let mut difference = Vec3::ZERO;
    vec3::subtract(
        &mut difference,
        &framework.actors.get(actor).position,
        &framework.player_sense.position,
    );
    truncate_to_i32(vec3::dot(&difference, &difference))
}

/// The distance from the actor to the main player, truncated to an integer
/// (the square root of [`squared_distance_to_player`] as a float).
///
/// # Panics
///
/// As [`squared_distance_to_player`].
#[doc(alias = "func_8010C754")]
pub fn distance_to_player(framework: &Framework, actor: ActorIndex) -> i32 {
    let squared = squared_distance_to_player(framework, actor);
    truncate_to_i32((squared as f32).sqrt())
}

/// The yaw from the actor to the main player, as the sense has it.
///
/// # Panics
///
/// As [`yaw_between_points`].
#[doc(alias = "func_8010CD28")]
pub fn yaw_to_player(framework: &Framework, actor: ActorIndex) -> f32 {
    yaw_between_points(
        &framework.actors.get(actor).position,
        &framework.player_sense.position,
    )
}

/// The yaw from the actor to the player of a slot (the slot as it comes).
///
/// # Panics
///
/// As [`yaw_between_points`].
#[doc(alias = "func_8010CD50")]
pub fn yaw_to_player_of<W: ActorWorld + PlayerWorld>(
    world: &mut W,
    actor: ActorIndex,
    slot: PlayerSlot,
) -> f32 {
    let position = world.player_position_of(slot);
    yaw_between_points(&world.actors().get(actor).position, &position)
}

/// The pitch and the yaw from the actor to the main player, as the sense has
/// it. The pitch is 360 minus the angle of the callee.
///
/// # Panics
///
/// As [`pitch_and_yaw_between_points`]. The original stores the yaw before
/// the pitch is computed, so a stop in the pitch leaves the yaw stored.
#[doc(alias = "func_8010CE28")]
pub fn pitch_and_yaw_to_player(framework: &Framework, actor: ActorIndex) -> (f32, f32) {
    let mut angles = Vec3::ZERO;
    pitch_and_yaw_between_points(
        &framework.actors.get(actor).position,
        &framework.player_sense.position,
        &mut angles,
    );
    (360.0 - angles.x, angles.y)
}

/// Whether the actor's pitch and yaw are strictly within the two tolerances
/// of the direction to the main player ([`pitch_and_yaw_to_player`]); the
/// differences are wrapped into -180 to 180 and taken in magnitude.
///
/// # Panics
///
/// As [`pitch_and_yaw_to_player`] and [`normalize_degrees_signed`].
#[doc(alias = "func_8010CD88")]
pub fn faces_player(
    framework: &Framework,
    actor: ActorIndex,
    pitch_tolerance: f32,
    yaw_tolerance: f32,
) -> bool {
    let (pitch, yaw) = pitch_and_yaw_to_player(framework, actor);
    let rotation = framework.actors.get(actor).rotation;
    let pitch_difference = abs_f32(normalize_degrees_signed(rotation.x - pitch));
    let yaw_difference = abs_f32(normalize_degrees_signed(rotation.y - yaw));
    yaw_difference < yaw_tolerance && pitch_difference < pitch_tolerance
}

/// Turns the actor towards the main player as the sense has it, by at most
/// `max_step` degrees, and plays the animation once it faces the player
/// ([`turn_towards_and_animate`]); the result of that is dropped.
///
/// # Panics
///
/// As [`turn_towards_and_animate`].
#[doc(alias = "func_8010CE70")]
pub fn turn_to_player_and_animate<W>(
    world: &mut W,
    actor: ActorIndex,
    max_step: i32,
    animation: Option<AnimationIndex>,
) where
    W: AnimationWorld + EngineWorld,
{
    let position = world.framework().player_sense.position;
    turn_towards_and_animate(world, actor, max_step as f32, animation, &position);
}

/// Sets the actor's target yaw to the yaw towards the player (or towards the
/// camera when no player is present, [`player_or_camera_position`]) and
/// turns the yaw towards it, damped ([`turn_yaw`] with 0.1, 4.0 and 180.0).
/// The target is stored as it is, not wrapped.
///
/// # Panics
///
/// As [`yaw_towards`] and [`turn_yaw`].
#[doc(alias = "func_8010CEAC")]
pub fn turn_yaw_to_player_or_camera<W>(world: &mut W, actor: ActorIndex)
where
    W: ActorWorld + PlayerWorld + ViewWorld + EngineWorld,
{
    let position = player_or_camera_position(world);
    let yaw = yaw_towards(world.actors().get(actor), &position);
    world.actors_mut().get_mut(actor).target_yaw = yaw;
    turn_yaw(world, actor, 0.1, 4.0, 180.0);
}

// ---- the players of all slots ----

/// The sphere that stands for a player's body: the player's position raised
/// by 60 and the radius 90.
#[doc(alias = "func_8010CBD0")]
pub fn player_body_sphere<W: PlayerWorld>(world: &mut W, slot: PlayerSlot) -> (Vec3, f32) {
    let mut centre = world.player_position_of(slot);
    centre.y += 60.0;
    (centre, 90.0)
}

/// Collects the players whose body sphere touches the sphere around
/// `centre` (the radii added) into the sense's `in_range`, in ascending slot
/// order, and returns how many were found. The count and the cursor are
/// cleared first. `slot_count` is asked before every step.
///
/// # Panics
///
/// If more than eight players are found: the original would write past its
/// eight slots into the count (R-4.11; the roster has eight slots).
#[doc(alias = "func_8010CC10")]
pub fn collect_players_within<W: ActorWorld + PlayerWorld + PartyWorld>(
    world: &mut W,
    centre: &Vec3,
    radius: f32,
) -> i32 {
    let found = &mut world.framework_mut().player_sense.in_range;
    found.count = 0;
    found.cursor = 0;
    let mut index = 0;
    while index < world.slot_count() {
        let slot = PlayerSlot(index);
        if world.is_present(slot) {
            let (body, body_radius) = player_body_sphere(world, slot);
            if is_point_in_sphere(centre, radius + body_radius, &body) {
                let found = &mut world.framework_mut().player_sense.in_range;
                let at = usize::try_from(found.count).expect("the count starts at 0");
                assert!(
                    at < PlayersInRange::ROOM,
                    "players in range: a ninth player would be written past the eight slots"
                );
                found.slots[at] = index;
                found.count += 1;
            }
        }
        index += 1;
    }
    world.framework().player_sense.in_range.count
}

/// Whether one of the main player's hit spheres overlaps the sphere around
/// `centre` with `radius`.
fn main_player_touches<W: PlayerWorld + PartyWorld>(
    world: &mut W,
    centre: &Vec3,
    radius: f32,
) -> bool {
    let player = world.main_player();
    let count = world.hit_sphere_count(player);
    let mut index = 0;
    while index < count {
        let (sphere_centre, sphere_radius) = world.hit_sphere(player, index);
        if spheres_overlap(centre, radius, &sphere_centre, sphere_radius) {
            return true;
        }
        index += 1;
    }
    false
}

/// Whether one of the main player's hit spheres overlaps the sphere of
/// `radius` around the actor.
#[doc(alias = "func_8010CEF8")]
pub fn player_touches_actor<W: ActorWorld + PlayerWorld + PartyWorld>(
    world: &mut W,
    actor: ActorIndex,
    radius: i32,
) -> bool {
    let centre = world.actors().get(actor).position;
    main_player_touches(world, &centre, radius as f32)
}

/// Whether one of the main player's hit spheres overlaps the sphere of
/// `radius` around `centre` raised by `height_offset`.
#[doc(alias = "func_8010CFBC")]
pub fn player_touches_sphere<W: PlayerWorld + PartyWorld>(
    world: &mut W,
    centre: &Vec3,
    height_offset: i32,
    radius: i32,
) -> bool {
    let mut raised = *centre;
    raised.y += height_offset as f32;
    main_player_touches(world, &raised, radius as f32)
}

/// A player's position and its move over `seconds` at the speed of its last
/// frame (the position less the last frame's, times `seconds` over the
/// frame's time step).
///
/// The time step is above 0 in play; at 0 the factor is infinite, and the
/// console stops where the port yields NaN (\[A\]).
fn position_and_lead<W: PlayerWorld + EngineWorld>(
    world: &mut W,
    slot: PlayerSlot,
    seconds: f32,
) -> (Vec3, Vec3) {
    let per_second = 1.0 / world.frame_time().delta();
    let position = world.player_position_of(slot);
    let previous = world.anchor_position(slot, AnchorId(PREVIOUS_POSITION));
    let mut lead = Vec3::ZERO;
    vec3::subtract(&mut lead, &position, &previous);
    vec3::scale_assign(&mut lead, seconds * per_second);
    (position, lead)
}

/// Where the player of a slot will be after `seconds` if it keeps the move
/// of its last frame.
#[doc(alias = "func_8010D09C")]
pub fn predicted_position<W: PlayerWorld + EngineWorld>(
    world: &mut W,
    slot: PlayerSlot,
    seconds: f32,
) -> Vec3 {
    let (position, lead) = position_and_lead(world, slot, seconds);
    let mut predicted = Vec3::ZERO;
    vec3::add(&mut predicted, &position, &lead);
    predicted
}

/// As [`predicted_position`], plus the offset of one of the player's anchor
/// points from its position.
#[doc(alias = "func_8010D12C")]
pub fn predicted_anchor_position<W: PlayerWorld + EngineWorld>(
    world: &mut W,
    slot: PlayerSlot,
    seconds: f32,
    anchor: i32,
) -> Vec3 {
    let (position, lead) = position_and_lead(world, slot, seconds);
    // The offset is asked after the last frame's position, as in the
    // original; the vector steps between the two queries read nothing the
    // party can see.
    let mut offset = world.anchor_position(slot, AnchorId(anchor));
    vec3::subtract_assign(&mut offset, &position);
    let mut predicted = Vec3::ZERO;
    vec3::add(&mut predicted, &position, &lead);
    vec3::add_assign(&mut predicted, &offset);
    predicted
}

/// The first player in play whose transformation is not in the mask: the
/// main player first, then the slots 0 to 7 in order without it; `None` (the
/// original's -1) for none, and without asking the party when there is no
/// main player.
#[doc(alias = "func_8010D290")]
pub fn first_player_outside_transformations<W: PlayerWorld + PartyWorld>(
    world: &mut W,
    transformations: u32,
) -> Option<PlayerSlot> {
    let main = world.main_player();
    if main.is_none() {
        return None;
    }
    if world.is_present(main)
        && !world.has_transformation_in(main, TransformationMask(transformations))
    {
        return Some(main);
    }
    PlayerSlot::all().find(|slot| {
        *slot != main
            && world.is_present(*slot)
            && !world.has_transformation_in(*slot, TransformationMask(transformations))
    })
}

/// The first player in play, in slot order and but for `skip`, that the
/// segment from `start` to `end` crosses: each player is a cylinder around
/// its position lowered by `margin`, of radius 55 plus `margin`.
///
/// The cylinder's height is one variable that starts at 120 and grows by
/// twice `margin` with every present player tested, as in the original, so
/// a later player is tested with a taller cylinder.
#[doc(alias = "func_8010D350")]
pub fn player_crossed_by<W: PlayerWorld + PartyWorld>(
    world: &mut W,
    start: &Vec3,
    end: &Vec3,
    margin: f32,
    skip: Option<PlayerSlot>,
) -> Option<PlayerSlot> {
    let mut height = 120.0;
    let mut index = 0;
    while index < world.slot_count() {
        let slot = PlayerSlot(index);
        if world.is_present(slot) && Some(slot) != skip {
            let growth = margin * 2.0;
            let radius = 55.0 + margin;
            let mut base = world.player_position_of(slot);
            base.y -= margin;
            height += growth;
            // The original's `hit` array is both outputs and never read.
            let mut hit = Vec3::ZERO;
            if segment_cylinder_intersection_shared_output(
                start, end, &base, radius, height, &mut hit,
            ) {
                return Some(slot);
            }
        }
        index += 1;
    }
    None
}

/// The nearest player in play, but for `skip`, inside the cone from `origin`
/// along `direction` (`length` long, `radius` wide at its end); `None` (the
/// original's -1) for none. A player counts only when nearer than the best
/// so far; the distance is the squared length of the offset from `origin` to
/// the player's aimed-at point.
///
/// \[G\] The original hands `add_aim_offset` a local point it never wrote;
/// the callee overwrites it before it adds to it, so its content does not
/// matter. The port hands in the zero vector.
#[doc(alias = "func_8010D490")]
pub fn nearest_player_in_cone<W: PlayerWorld + PartyWorld>(
    world: &mut W,
    origin: &Vec3,
    direction: &Vec3,
    length: f32,
    radius: f32,
    skip: Option<PlayerSlot>,
) -> Option<PlayerSlot> {
    let mut axis = *direction;
    let cosine = normalize_axis_and_cone_cosine(&mut axis, length, radius);
    let mut best = None;
    let mut best_distance = 1e8;
    let mut index = 0;
    while index < world.slot_count() {
        let slot = PlayerSlot(index);
        if world.is_present(slot) && Some(slot) != skip {
            let mut point = Vec3::ZERO;
            world.add_aim_offset(slot, &mut point);
            let mut to_player = Vec3::ZERO;
            vec3::subtract(&mut to_player, &point, origin);
            let distance = vec3::length_squared(&to_player);
            if distance < best_distance && is_in_cone(&to_player, &axis, length, cosine) {
                best = Some(slot);
                best_distance = distance;
            }
        }
        index += 1;
    }
    best
}

// ---- the point the actors look at ----

/// Where the actors look for a player: the main player's position when the
/// sense says the player is present, else the camera's.
#[doc(alias = "func_8010D600")]
pub fn player_or_camera_position<W>(world: &mut W) -> Vec3
where
    W: ActorWorld + PlayerWorld + ViewWorld,
{
    if world.framework().player_sense.present() != 0 {
        world.player_position()
    } else {
        world.camera_position()
    }
}

/// The hook the player's code is given: sends the player's notice
/// ([`Message::PLAYER_NOTICE`]) to the actor of a marker and passes the reply
/// on.
#[doc(alias = "func_8010D5DC")]
pub fn forward_player_notice<W: ActorWorld>(world: &mut W, marker: MarkerId, argument: i32) -> i32 {
    send_to_marker(world, marker, Message::PLAYER_NOTICE, argument)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_players_found_are_the_first_count_slots() {
        let mut range = PlayersInRange::default();
        assert_eq!(range.found().count(), 0);
        range.slots = [3, 5, 7, 0, 0, 0, 0, 0];
        range.count = 3;
        assert_eq!(
            range.found().collect::<Vec<_>>(),
            [PlayerSlot(3), PlayerSlot(5), PlayerSlot(7)]
        );
        range.count = -2;
        assert_eq!(range.found().count(), 0);
        range.count = 99;
        assert_eq!(range.found().count(), PlayersInRange::ROOM);
        assert_eq!(PlayersInRange::ROOM, 8);
    }

    use crate::actors::framework::kind::{ActorId, ActorInfo, KindRef};
    use crate::actors::framework::world::Framework;

    fn sense(present: i16, position: Vec3) -> PlayerSense {
        PlayerSense {
            present,
            position,
            ..PlayerSense::default()
        }
    }

    #[test]
    fn nobody_is_within_anything_while_the_player_is_not_present() {
        let sense = sense(0, Vec3::new(1.0, 2.0, 3.0));
        let here = Vec3::new(1.0, 2.0, 3.0);
        assert!(!sense.player_within(&here, 100));
        assert!(!sense.player_within_cylinder(&here, 100, 100, -100));
        let sense = PlayerSense {
            present: 1,
            ..sense
        };
        assert!(sense.player_within(&here, 0));
        assert!(sense.player_within_cylinder(&here, 1, 0, 0));
    }

    #[test]
    fn the_sphere_includes_its_surface_and_the_cylinder_excludes_its_circle() {
        let sense = sense(-1, Vec3::new(10.0, 0.0, 0.0));
        let at = |x: f32| Vec3::new(x, 0.0, 0.0);
        // Distance 5 from the centre: on the sphere, but not inside the circle.
        assert!(sense.player_within(&at(5.0), 5));
        assert!(!sense.player_within(&at(5.0), 4));
        assert!(!sense.player_within_cylinder(&at(5.0), 5, 10, -10));
        assert!(sense.player_within_cylinder(&at(5.0), 6, 10, -10));
        // The heights are inclusive and relative to the centre.
        let sense = self::sense(1, Vec3::new(10.0, 3.0, 0.0));
        let centre = Vec3::new(10.0, 0.0, 0.0);
        assert!(sense.player_within_cylinder(&centre, 1, 3, 0));
        assert!(!sense.player_within_cylinder(&centre, 1, 2, 0));
        assert!(sense.player_within_cylinder(&centre, 1, 4, 3));
        assert!(!sense.player_within_cylinder(&centre, 1, 4, 4));
    }

    #[test]
    fn a_radius_is_read_as_a_signed_integer() {
        let sense = sense(1, Vec3::default());
        // 0xFFFFFFFF is -1: radius squared 1, so the player at distance 1 is within.
        assert!(sense.player_within(&Vec3::new(1.0, 0.0, 0.0), u32::MAX));
        assert!(!sense.player_within(&Vec3::new(2.0, 0.0, 0.0), u32::MAX));
    }

    /// A world of the main player: the up-calls answer fixed values and are
    /// logged.
    #[derive(Default)]
    struct Party {
        framework: Framework,
        log: Vec<&'static str>,
    }

    impl ActorWorld for Party {
        fn framework(&self) -> &Framework {
            &self.framework
        }
        fn framework_mut(&mut self) -> &mut Framework {
            &mut self.framework
        }
        fn kind_info(&mut self, _: KindRef) -> &ActorInfo<Self> {
            unreachable!("the sense asks no kind")
        }
        fn kind_of(&mut self, _: ActorId) -> Option<KindRef> {
            unreachable!("the sense asks no kind")
        }
    }

    impl PlayerWorld for Party {
        #[allow(unused_variables)]
        fn set_main_player_control_lock(&mut self, lock: crate::actors::player::ControlLock) {
            unreachable!(
                "PlayerWorld::set_main_player_control_lock is not called by this test world"
            )
        }
        #[allow(unused_variables)]
        fn transformation_of(
            &mut self,
            slot: crate::actors::player::PlayerSlot,
        ) -> crate::actors::player::TransformationId {
            unreachable!("PlayerWorld::player_transformation is not called by this test world")
        }
        unreached_player_world!("the player sense test world");
        fn player_position(&mut self) -> Vec3 {
            self.log.push("position");
            Vec3::new(4.0, 5.0, 6.0)
        }
        fn player_position_of(&mut self, _: PlayerSlot) -> Vec3 {
            unreachable!("the refresh asks no slot")
        }
        fn main_player_present(&mut self) -> i32 {
            self.log.push("present");
            0x1_0001
        }
        fn main_player_noticeable(&mut self) -> i32 {
            self.log.push("noticeable");
            -1
        }
        fn main_player_transformation(&mut self) -> crate::actors::player::TransformationId {
            self.log.push("transformation");
            crate::actors::player::TransformationId(7)
        }
        fn main_player_movement_class(&mut self) -> crate::actors::player::MovementClass {
            self.log.push("movement_class");
            crate::actors::player::MovementClass(0x10)
        }
        k0d_player_world_stubs!("the player sense test world");
    }

    impl crate::actors::player::state_machine::StateTableWorld for Party {
        k0d_state_table_world_stubs!("the player sense test world");
    }

    impl crate::actors::player::party::PartyWorld for Party {
        #[allow(unused_variables)]
        fn controlled_member(&mut self) -> crate::actors::player::TransformationId {
            unreachable!("PlayerWorld::controlled_member is not called by this test world")
        }
        #[allow(unused_variables)]
        fn follower_transformation(&mut self) -> crate::actors::player::TransformationId {
            unreachable!("PlayerWorld::follower_transformation is not called by this test world")
        }
        #[allow(unused_variables)]
        fn park_member(&mut self, slot: crate::actors::player::PlayerSlot) {
            unreachable!("PlayerWorld::park_member is not called by this test world")
        }
        #[allow(unused_variables)]
        fn parked_map(&mut self, member: crate::actors::player::TransformationId) -> i16 {
            unreachable!("PlayerWorld::parked_map is not called by this test world")
        }
        #[allow(unused_variables)]
        fn set_member_controlled(
            &mut self,
            member: crate::actors::player::TransformationId,
            controlled: i32,
        ) {
            unreachable!("PlayerWorld::set_member_controlled is not called by this test world")
        }
        #[allow(unused_variables)]
        fn unpark_member(&mut self, member: crate::actors::player::TransformationId) {
            unreachable!("PlayerWorld::unpark_member is not called by this test world")
        }
        #[allow(unused_variables)]
        fn slot_in_use(&mut self, slot: crate::actors::player::PlayerSlot) -> bool {
            unreachable!("PlayerWorld::slot_in_use is not called by this test world")
        }
        #[allow(unused_variables)]
        fn party_mode(&mut self) -> crate::actors::player::PartyMode {
            unreachable!("PlayerWorld::party_mode is not called by this test world")
        }
        #[allow(unused_variables)]
        fn member_is_parked(&mut self, character: crate::actors::player::TransformationId) -> bool {
            unreachable!("PlayerWorld::character_is_parked is not called by this test world")
        }
        unreached_player_world__party_world!("the player sense test world");
        fn main_player(&mut self) -> PlayerSlot {
            unreachable!("the refresh asks no slot")
        }
        k0d_party_world_stubs!("the player sense test world");
        k0d_party_world_committed_stubs!("the player sense test world");
    }

    impl crate::actors::player::input::PlayerInputWorld for Party {
        unreached_player_world__player_input_world!("the player sense test world");
        k0d_player_input_world_stubs!("the player sense test world");
    }

    impl crate::actors::player::vitals::VitalsWorld for Party {
        unreached_player_world__vitals_world!("the player sense test world");
        k0d_vitals_world_stubs!("the player sense test world");
        k0d_vitals_world_committed_stubs!("the player sense test world");
    }

    impl crate::actors::player::lifecycle::LifecycleWorld for Party {
        unreached_player_world__lifecycle_world!("the player sense test world");
        k0d_lifecycle_world_stubs!("the player sense test world");
    }

    impl crate::actors::player::state_machine::StateMachineWorld for Party {
        #[allow(unused_variables)]
        fn send_interrupt_with_word(
            &mut self,
            slot: crate::actors::player::PlayerSlot,
            interrupt: crate::actors::player::InterruptId,
            word: i32,
        ) -> crate::actors::player::InterruptReply {
            unreachable!("PlayerWorld::send_interrupt_with_word is not called by this test world")
        }
        #[allow(unused_variables)]
        fn send_interrupt(
            &mut self,
            slot: crate::actors::player::PlayerSlot,
            interrupt: crate::actors::player::InterruptId,
        ) -> crate::actors::player::InterruptReply {
            unreachable!("PlayerWorld::interrupt_player is not called by this test world")
        }
        unreached_player_world__state_machine_world!("the player sense test world");
        k0d_state_machine_world_stubs!("the player sense test world");
    }

    impl crate::actors::player::movement::MovementWorld for Party {
        #[allow(unused_variables)]
        fn player_own_position(
            &mut self,
            slot: crate::actors::player::PlayerSlot,
        ) -> bt_core::math::vec3::Vec3 {
            unreachable!("PlayerWorld::player_own_position is not called by this test world")
        }
        unreached_player_world__movement_world!("the player sense test world");
        k0d_movement_world_stubs!("the player sense test world");
        k0d_movement_world_committed_stubs!("the player sense test world");
    }

    impl crate::actors::player::collision::PlayerCollisionWorld for Party {
        unreached_player_world__player_collision_world!("the player sense test world");
        k0d_player_collision_world_stubs!("the player sense test world");
    }

    impl crate::actors::player::appearance::AppearanceWorld for Party {
        unreached_player_world__appearance_world!("the player sense test world");
        k0d_appearance_world_stubs!("the player sense test world");
    }

    impl crate::actors::player::effects::PlayerEffectsWorld for Party {
        unreached_player_world__player_effects_world!("the player sense test world");
        k0d_player_effects_world_stubs!("the player sense test world");
    }

    impl crate::actors::player::abilities::AbilitiesWorld for Party {
        unreached_player_world__abilities_world!("the player sense test world");
        k0d_abilities_world_stubs!("the player sense test world");
    }

    impl crate::actors::player::states::PlayerStatesWorld for Party {
        k0d_player_states_world_stubs!("the player sense test world");
    }

    #[test]
    fn the_refresh_keeps_the_low_half_of_the_two_words_and_asks_in_order() {
        let mut world = Party::default();
        world.framework.player_sense.in_range.count = 3;
        refresh_player_sense(&mut world);
        let sense = &world.framework.player_sense;
        assert_eq!(sense.position(), Vec3::new(4.0, 5.0, 6.0));
        assert_eq!((sense.present(), sense.noticeable), (1, -1));
        assert_eq!((sense.transformation, sense.movement_class), (7, 0x10));
        // The list of players in range is not the refresh's.
        assert_eq!(sense.in_range.count, 3);
        assert_eq!(
            world.log,
            [
                "position",
                "present",
                "noticeable",
                "transformation",
                "movement_class"
            ]
        );
    }

    #[test]
    fn the_sense_starts_inactive() {
        let sense = PlayerSense::default();
        assert_eq!((sense.present, sense.noticeable), (0, 0));
        assert_eq!(sense.in_range.count, 0);
    }
}

/// Unit tests of the rest of the unit (`player_sense.md`, wave 4a): the
/// functions that ask the party, the world's camera and the sense. The
/// territory, the predictions and the turns are compared in the oracle test
/// only (their worlds need the whole of `SpatialWorld`, `EngineWorld` and
/// `AnimationWorld`).
#[cfg(test)]
mod rest_tests {

    use super::*;
    use crate::actors::framework::kind::{ActorId, ActorInfo, KindRef};

    /// The part of `unreached_rest_of_player_world` that moved to `PartyWorld` (4c K0-D: the split of `PlayerWorld`, INTERFACE §5.2.3).
    #[allow(unused_macros)]
    macro_rules! unreached_rest_of_player_world__party_world {
        ($who:literal) => {
            #[allow(unused_variables)]
            fn velocity_of(
                &mut self,
                player: crate::actors::player::PlayerSlot,
            ) -> bt_core::math::vec3::Vec3 {
                unreachable!(concat!("PartyWorld::velocity_of is not called by ", $who))
            }
            #[allow(unused_variables)]
            fn is_controlled(&mut self, player: crate::actors::player::PlayerSlot) -> bool {
                unreachable!(concat!("PartyWorld::is_controlled is not called by ", $who))
            }
        };
    }

    #[allow(unused_macros)]
    macro_rules! unreached_rest_of_player_world {
        ($who:literal) => {
            #[allow(unused_variables)]
            fn main_player_anchor(
                &mut self,
                anchor: crate::actors::player::AnchorId,
            ) -> bt_core::math::vec3::Vec3 {
                unreachable!(concat!(
                    "PlayerWorld::main_player_anchor is not called by ",
                    $who
                ))
            }
            #[allow(unused_variables)]
            fn main_player_hit_sphere(&mut self) -> (bt_core::math::vec3::Vec3, f32) {
                unreachable!(concat!(
                    "PlayerWorld::main_player_hit_sphere is not called by ",
                    $who
                ))
            }
            #[allow(unused_variables)]
            fn can_interact(&mut self, player: crate::actors::player::PlayerSlot) -> bool {
                unreachable!(concat!("PlayerWorld::can_interact is not called by ", $who))
            }
            #[allow(unused_variables)]
            fn can_talk(
                &mut self,
                player: crate::actors::player::PlayerSlot,
                transformations: crate::actors::player::TransformationMask,
                classes: u32,
            ) -> bool {
                unreachable!(concat!("PlayerWorld::can_talk is not called by ", $who))
            }
            #[allow(unused_variables)]
            fn can_talk_on_button(
                &mut self,
                player: crate::actors::player::PlayerSlot,
                transformations: crate::actors::player::TransformationMask,
                classes: u32,
            ) -> bool {
                unreachable!(concat!(
                    "PlayerWorld::can_talk_on_button is not called by ",
                    $who
                ))
            }
            #[allow(unused_variables)]
            fn yaw_of(&mut self, player: crate::actors::player::PlayerSlot) -> f32 {
                unreachable!(concat!("PlayerWorld::yaw_of is not called by ", $who))
            }
            #[allow(unused_variables)]
            fn cancel_talk(&mut self, player: crate::actors::player::PlayerSlot) -> bool {
                unreachable!(concat!("PlayerWorld::cancel_talk is not called by ", $who))
            }
            #[allow(unused_variables)]
            fn attack_on(
                &mut self,
                player: crate::actors::player::PlayerSlot,
                target: Option<crate::actors::framework::markers::MarkerId>,
            ) -> crate::actors::player::AttackKind {
                unreachable!(concat!("PlayerWorld::attack_on is not called by ", $who))
            }
            #[allow(unused_variables)]
            fn standing_on(
                &mut self,
                player: crate::actors::player::PlayerSlot,
            ) -> Option<crate::actors::framework::markers::MarkerId> {
                unreachable!(concat!("PlayerWorld::standing_on is not called by ", $who))
            }
            #[allow(unused_variables)]
            fn set_control_lock(
                &mut self,
                player: crate::actors::player::PlayerSlot,
                lock: crate::actors::player::ControlLock,
            ) {
                unreachable!(concat!(
                    "PlayerWorld::set_control_lock is not called by ",
                    $who
                ))
            }
            #[allow(unused_variables)]
            fn set_control_lock_at(
                &mut self,
                player: crate::actors::player::PlayerSlot,
                lock: crate::actors::player::ControlLock,
                target: Option<&bt_core::math::vec3::Vec3>,
            ) {
                unreachable!(concat!(
                    "PlayerWorld::set_control_lock_at is not called by ",
                    $who
                ))
            }
            #[allow(unused_variables)]
            fn place(
                &mut self,
                player: crate::actors::player::PlayerSlot,
                position: &bt_core::math::vec3::Vec3,
            ) {
                unreachable!(concat!("PlayerWorld::place is not called by ", $who))
            }
            #[allow(unused_variables)]
            fn set_rotation(
                &mut self,
                player: crate::actors::player::PlayerSlot,
                rotation: &bt_core::math::vec3::Vec3,
            ) {
                unreachable!(concat!("PlayerWorld::set_rotation is not called by ", $who))
            }
            #[allow(unused_variables)]
            fn move_to(
                &mut self,
                player: crate::actors::player::PlayerSlot,
                position: &bt_core::math::vec3::Vec3,
            ) {
                unreachable!(concat!("PlayerWorld::move_to is not called by ", $who))
            }
            #[allow(unused_variables)]
            fn camera_of(
                &mut self,
                player: crate::actors::player::PlayerSlot,
            ) -> Option<crate::subsystems::camera::CameraRef> {
                unreachable!(concat!("PlayerWorld::camera_of is not called by ", $who))
            }
            #[allow(unused_variables)]
            fn offers_item(
                &mut self,
                position: &bt_core::math::vec3::Vec3,
                radius: f32,
                item: i32,
                receiver: crate::actors::framework::markers::MarkerId,
            ) -> bool {
                unreachable!(concat!("PlayerWorld::offers_item is not called by ", $who))
            }
            #[allow(unused_variables)]
            fn held_item(&mut self) -> i32 {
                unreachable!(concat!("PlayerWorld::held_item is not called by ", $who))
            }
            #[allow(unused_variables)]
            fn held_item_marker(&mut self) -> Option<crate::actors::framework::markers::MarkerId> {
                unreachable!(concat!(
                    "PlayerWorld::held_item_marker is not called by ",
                    $who
                ))
            }
            #[allow(unused_variables)]
            fn held_item_ready(&mut self) -> bool {
                unreachable!(concat!(
                    "PlayerWorld::held_item_ready is not called by ",
                    $who
                ))
            }
            #[allow(unused_variables)]
            fn hand_over_to(&mut self, position: &bt_core::math::vec3::Vec3) {
                unreachable!(concat!("PlayerWorld::hand_over_to is not called by ", $who))
            }
            #[allow(unused_variables)]
            fn set_input_frozen(&mut self, frozen: bool) {
                unreachable!(concat!(
                    "PlayerWorld::set_input_frozen is not called by ",
                    $who
                ))
            }
            #[allow(unused_variables)]
            fn aim_offset(
                &mut self,
                player: crate::actors::player::PlayerSlot,
            ) -> (bt_core::math::vec3::Vec3, f32) {
                unreachable!(concat!("PlayerWorld::aim_offset is not called by ", $who))
            }
            #[allow(unused_variables)]
            fn pitch_of(&mut self, player: crate::actors::player::PlayerSlot) -> f32 {
                unreachable!(concat!("PlayerWorld::pitch_of is not called by ", $who))
            }
            #[allow(unused_variables)]
            fn stick_angle_of(&mut self, player: crate::actors::player::PlayerSlot) -> f32 {
                unreachable!(concat!(
                    "PlayerWorld::stick_angle_of is not called by ",
                    $who
                ))
            }
            #[allow(unused_variables)]
            fn stick_distance_of(&mut self, player: crate::actors::player::PlayerSlot) -> f32 {
                unreachable!(concat!(
                    "PlayerWorld::stick_distance_of is not called by ",
                    $who
                ))
            }
            #[allow(unused_variables)]
            fn control_lock_of(
                &mut self,
                player: crate::actors::player::PlayerSlot,
            ) -> crate::actors::player::ControlLock {
                unreachable!(concat!(
                    "PlayerWorld::control_lock_of is not called by ",
                    $who
                ))
            }
            #[allow(unused_variables)]
            fn ideal_yaw_of(&mut self, player: crate::actors::player::PlayerSlot) -> f32 {
                unreachable!(concat!("PlayerWorld::ideal_yaw_of is not called by ", $who))
            }
            #[allow(unused_variables)]
            fn climb_bottom_of(
                &mut self,
                player: crate::actors::player::PlayerSlot,
            ) -> bt_core::math::vec3::Vec3 {
                unreachable!(concat!(
                    "PlayerWorld::climb_bottom_of is not called by ",
                    $who
                ))
            }
            #[allow(unused_variables)]
            fn model_to_world(
                &mut self,
                player: crate::actors::player::PlayerSlot,
                vector: &bt_core::math::vec3::Vec3,
            ) -> bt_core::math::vec3::Vec3 {
                unreachable!(concat!(
                    "PlayerWorld::model_to_world is not called by ",
                    $who
                ))
            }
            #[allow(unused_variables)]
            fn player_facing_of(
                &mut self,
                slot: crate::actors::player::PlayerSlot,
            ) -> bt_core::math::vec3::Vec3 {
                unreachable!(concat!(
                    "PlayerWorld::player_facing_of is not called by ",
                    $who
                ))
            }
            #[allow(unused_variables)]
            fn is_drawn(&mut self, player: crate::actors::player::PlayerSlot) -> bool {
                unreachable!(concat!("PlayerWorld::is_drawn is not called by ", $who))
            }
            #[allow(unused_variables)]
            fn model_shown_in_own_view(
                &mut self,
                player: crate::actors::player::PlayerSlot,
            ) -> i32 {
                unreachable!(concat!(
                    "PlayerWorld::model_shown_in_own_view is not called by ",
                    $who
                ))
            }
            #[allow(unused_variables)]
            fn player_camera_blocks(
                &mut self,
                slot: crate::actors::player::PlayerSlot,
            ) -> (
                crate::subsystems::camera::region_tracker::RegionTracker,
                crate::subsystems::camera::player_control::PlayerCameraControl,
            ) {
                unreachable!(concat!(
                    "PlayerWorld::player_camera_blocks is not called by ",
                    $who
                ))
            }
            #[allow(unused_variables)]
            fn store_player_camera_control(
                &mut self,
                slot: crate::actors::player::PlayerSlot,
                control: crate::subsystems::camera::player_control::PlayerCameraControl,
            ) {
                unreachable!(concat!(
                    "PlayerWorld::store_player_camera_control is not called by ",
                    $who
                ))
            }
            #[allow(unused_variables)]
            fn water_byte_of(&mut self, player: crate::actors::player::PlayerSlot) -> u8 {
                unreachable!(concat!(
                    "PlayerWorld::water_byte_of is not called by ",
                    $who
                ))
            }
        };
    }

    /// The part of `unreached_rest_of_player_world` that moved to `PlayerInputWorld` (4c K0-D: the split of `PlayerWorld`, INTERFACE §5.2.3).
    #[allow(unused_macros)]
    macro_rules! unreached_rest_of_player_world__player_input_world {
        ($who:literal) => {
            #[allow(unused_variables)]
            fn holds_r(&mut self, player: crate::actors::player::PlayerSlot) -> bool {
                unreachable!(concat!("PlayerInputWorld::holds_r is not called by ", $who))
            }
            #[allow(unused_variables)]
            fn wants(
                &mut self,
                player: crate::actors::player::PlayerSlot,
                intent: crate::actors::player::input::Intent,
            ) -> bool {
                unreachable!(concat!("PlayerInputWorld::wants is not called by ", $who))
            }
        };
    }

    /// The part of `unreached_rest_of_player_world` that moved to `LifecycleWorld` (4c K0-D: the split of `PlayerWorld`, INTERFACE §5.2.3).
    #[allow(unused_macros)]
    macro_rules! unreached_rest_of_player_world__lifecycle_world {
        ($who:literal) => {
            #[allow(unused_variables)]
            fn size_factor(&mut self, player: crate::actors::player::PlayerSlot) -> f32 {
                unreachable!(concat!(
                    "LifecycleWorld::size_factor is not called by ",
                    $who
                ))
            }
            #[allow(unused_variables)]
            fn movement_class(
                &mut self,
                player: crate::actors::player::PlayerSlot,
            ) -> crate::actors::player::MovementClass {
                unreachable!(concat!(
                    "LifecycleWorld::movement_class is not called by ",
                    $who
                ))
            }
            #[allow(unused_variables)]
            fn medium_class(
                &mut self,
                player: crate::actors::player::PlayerSlot,
            ) -> crate::actors::player::MediumClass {
                unreachable!(concat!(
                    "LifecycleWorld::medium_class is not called by ",
                    $who
                ))
            }
        };
    }

    /// The part of `unreached_rest_of_player_world` that moved to `StateMachineWorld` (4c K0-D: the split of `PlayerWorld`, INTERFACE §5.2.3).
    #[allow(unused_macros)]
    macro_rules! unreached_rest_of_player_world__state_machine_world {
        ($who:literal) => {
            #[allow(unused_variables)]
            fn force_state(&mut self, player: crate::actors::player::PlayerSlot, way: i32) {
                unreachable!(concat!(
                    "StateMachineWorld::force_state is not called by ",
                    $who
                ))
            }
            #[allow(unused_variables)]
            fn current_state(
                &mut self,
                player: crate::actors::player::PlayerSlot,
            ) -> crate::actors::player::PlayerStateId {
                unreachable!(concat!(
                    "StateMachineWorld::current_state is not called by ",
                    $who
                ))
            }
            #[allow(unused_variables)]
            fn state_has(
                &mut self,
                player: crate::actors::player::PlayerSlot,
                state: crate::actors::player::PlayerStateId,
                traits: crate::actors::player::StateTraits,
            ) -> bool {
                unreachable!(concat!(
                    "StateMachineWorld::state_has is not called by ",
                    $who
                ))
            }
            #[allow(unused_variables)]
            fn step_timer(
                &mut self,
                player: crate::actors::player::PlayerSlot,
                timer: crate::actors::player::StepTimerId,
            ) -> f32 {
                unreachable!(concat!(
                    "StateMachineWorld::step_timer is not called by ",
                    $who
                ))
            }
            #[allow(unused_variables)]
            fn set_step_timer(
                &mut self,
                player: crate::actors::player::PlayerSlot,
                timer: crate::actors::player::StepTimerId,
                value: f32,
            ) {
                unreachable!(concat!(
                    "StateMachineWorld::set_step_timer is not called by ",
                    $who
                ))
            }
            #[allow(unused_variables)]
            fn decrement_step_timer(
                &mut self,
                player: crate::actors::player::PlayerSlot,
                timer: crate::actors::player::StepTimerId,
            ) {
                unreachable!(concat!(
                    "StateMachineWorld::decrement_step_timer is not called by ",
                    $who
                ))
            }
        };
    }

    /// The part of `unreached_rest_of_player_world` that moved to `MovementWorld` (4c K0-D: the split of `PlayerWorld`, INTERFACE §5.2.3).
    #[allow(unused_macros)]
    macro_rules! unreached_rest_of_player_world__movement_world {
        ($who:literal) => {
            #[allow(unused_variables)]
            fn turn_mode(
                &mut self,
                player: crate::actors::player::PlayerSlot,
            ) -> crate::actors::player::TurnMode {
                unreachable!(concat!("MovementWorld::turn_mode is not called by ", $who))
            }
            #[allow(unused_variables)]
            fn physics_mode(
                &mut self,
                player: crate::actors::player::PlayerSlot,
            ) -> crate::actors::player::PlayerPhysicsMode {
                unreachable!(concat!(
                    "MovementWorld::physics_mode is not called by ",
                    $who
                ))
            }
        };
    }

    /// The part of `unreached_rest_of_player_world` that moved to `AppearanceWorld` (4c K0-D: the split of `PlayerWorld`, INTERFACE §5.2.3).
    #[allow(unused_macros)]
    macro_rules! unreached_rest_of_player_world__appearance_world {
        ($who:literal) => {
            #[allow(unused_variables)]
            fn set_appearance_camera_switch(
                &mut self,
                slot: crate::actors::player::PlayerSlot,
                on: bool,
            ) {
                unreachable!(concat!(
                    "AppearanceWorld::set_appearance_camera_switch is not called by ",
                    $who
                ))
            }
            #[allow(unused_variables)]
            fn appearance_heading(
                &mut self,
                slot: crate::actors::player::PlayerSlot,
            ) -> Option<f32> {
                unreachable!(concat!(
                    "AppearanceWorld::appearance_heading is not called by ",
                    $who
                ))
            }
        };
    }

    /// The part of `unreached_rest_of_player_world` that moved to `PlayerEffectsWorld` (4c K0-D: the split of `PlayerWorld`, INTERFACE §5.2.3).
    #[allow(unused_macros)]
    macro_rules! unreached_rest_of_player_world__player_effects_world {
        ($who:literal) => {
            #[allow(unused_variables)]
            fn play_sound(
                &mut self,
                player: crate::actors::player::PlayerSlot,
                sound: i32,
                pitch: f32,
                volume: i32,
            ) {
                unreachable!(concat!(
                    "PlayerEffectsWorld::play_sound is not called by ",
                    $who
                ))
            }
        };
    }

    /// The part of `unreached_rest_of_player_world` that moved to `AbilitiesWorld` (4c K0-D: the split of `PlayerWorld`, INTERFACE §5.2.3).
    #[allow(unused_macros)]
    macro_rules! unreached_rest_of_player_world__abilities_world {
        ($who:literal) => {
            #[allow(unused_variables)]
            fn is_egg(&mut self, marker: crate::actors::framework::markers::MarkerId) -> bool {
                unreachable!(concat!("AbilitiesWorld::is_egg is not called by ", $who))
            }
            #[allow(unused_variables)]
            fn egg_owner(
                &mut self,
                egg: crate::actors::framework::markers::MarkerId,
            ) -> crate::actors::player::PlayerSlot {
                unreachable!(concat!("AbilitiesWorld::egg_owner is not called by ", $who))
            }
            #[allow(unused_variables)]
            fn init_taxi_pack(&mut self) {
                unreachable!(concat!(
                    "AbilitiesWorld::init_taxi_pack is not called by ",
                    $who
                ))
            }
            #[allow(unused_variables)]
            fn free_taxi_pack(&mut self) {
                unreachable!(concat!(
                    "AbilitiesWorld::free_taxi_pack is not called by ",
                    $who
                ))
            }
        };
    }

    /// A party of eight slots: which are present, where they are, what the
    /// up-calls were asked, in order.
    #[derive(Default)]
    struct Party {
        framework: Framework,
        present: [bool; 8],
        positions: [Vec3; 8],
        slots_asked: u32,
        main: i32,
        log: Vec<String>,
        spheres: Vec<(Vec3, f32)>,
        outside_mask: u32,
    }

    impl ActorWorld for Party {
        fn framework(&self) -> &Framework {
            &self.framework
        }
        fn framework_mut(&mut self) -> &mut Framework {
            &mut self.framework
        }
        fn kind_info(&mut self, _: KindRef) -> &ActorInfo<Self> {
            unreachable!("the sense asks no kind")
        }
        fn kind_of(&mut self, _: ActorId) -> Option<KindRef> {
            unreachable!("the sense asks no kind")
        }
    }

    impl ViewWorld for Party {
        #[allow(unused_variables)]
        fn camera_grid_position(&mut self) -> bt_core::math::vec3::ShortVec3 {
            unreachable!("ViewWorld::camera_grid_position is not called by the K0-D test world")
        }
        #[allow(unused_variables)]
        fn camera_yaw(&mut self) -> f32 {
            unreachable!("ViewWorld::camera_yaw is not called by the K0-D test world")
        }
        k0d_view_world_stubs!("the K0-D additions");
        fn camera_position(&mut self) -> Vec3 {
            self.log.push("camera".into());
            Vec3::new(-1.0, -2.0, -3.0)
        }
        fn current_view_rotation(&mut self) -> bt_core::math::vec3::Vec3 {
            unreachable!("ViewWorld::current_view_rotation is not called by the K0-D test world")
        }
        fn current_view_sees_sphere(&mut self, _: &bt_core::math::vec3::Vec3, _: f32) -> bool {
            unreachable!("ViewWorld::current_view_sees_sphere is not called by the K0-D test world")
        }
    }

    impl crate::actors::framework::world::CameraWorld for Party {
        k0d_camera_world_stubs!("the K0-D additions");

        fn fix_camera(&mut self, _: Option<crate::subsystems::camera::CameraRef>, _: i32) {
            unreachable!("the sense fixes no camera")
        }
        fn snap_player_camera(&mut self, _: PlayerSlot) {
            unreachable!("the sense moves no camera")
        }
    }

    impl PlayerWorld for Party {
        #[allow(unused_variables)]
        fn set_main_player_control_lock(&mut self, lock: crate::actors::player::ControlLock) {
            unreachable!(
                "PlayerWorld::set_main_player_control_lock is not called by this test world"
            )
        }
        unreached_player_health!("the player sense test world");
        unreached_player_volumes!("the party test world of player_sense");
        unreached_player_effects!("the party test world of player_sense");
        unreached_player_gates!("this unit-test world");
        unreached_player_triggers!("this unit-test world");
        unreached_player_slope!("this unit-test world");
        unreached_player_main_camera!("this unit-test world");
        #[allow(unused_variables)]
        fn transformation_of(
            &mut self,
            slot: crate::actors::player::PlayerSlot,
        ) -> crate::actors::player::TransformationId {
            unreachable!("PlayerWorld::player_transformation is not called by this test world")
        }
        unreached_rest_of_player_world!("the player sense tests");
        fn player_position(&mut self) -> Vec3 {
            self.log.push("position".into());
            Vec3::new(4.0, 5.0, 6.0)
        }
        fn player_position_of(&mut self, slot: PlayerSlot) -> Vec3 {
            self.positions[slot.0 as usize]
        }
        fn main_player_present(&mut self) -> i32 {
            unreachable!("not the refresh")
        }
        fn main_player_noticeable(&mut self) -> i32 {
            unreachable!("not the refresh")
        }
        fn main_player_transformation(&mut self) -> crate::actors::player::TransformationId {
            unreachable!("not the refresh")
        }
        fn main_player_movement_class(&mut self) -> crate::actors::player::MovementClass {
            unreachable!("not the refresh")
        }
        fn is_present(&mut self, slot: PlayerSlot) -> bool {
            self.log.push(format!("present {}", slot.0));
            self.present[slot.0 as usize]
        }
        fn hit_sphere_count(&mut self, _: PlayerSlot) -> i32 {
            self.spheres.len() as i32
        }
        fn hit_sphere(&mut self, _: PlayerSlot, index: i32) -> (Vec3, f32) {
            self.log.push(format!("sphere {index}"));
            self.spheres[index as usize]
        }
        fn anchor_position(&mut self, _: PlayerSlot, _: crate::actors::player::AnchorId) -> Vec3 {
            unreachable!("not the predictions")
        }
        fn has_transformation_in(
            &mut self,
            slot: PlayerSlot,
            mask: crate::actors::player::TransformationMask,
        ) -> bool {
            let mask = mask.0;
            self.log.push(format!("mask {}", slot.0));
            self.outside_mask & mask != 0 && slot.0 != 3
        }
        fn add_aim_offset(&mut self, slot: PlayerSlot, point: &mut Vec3) -> f32 {
            // The callee adds the offset to the point it is given.
            self.log.push(format!("aim {} from {:?}", slot.0, point));
            vec3::add_assign(point, &self.positions[slot.0 as usize]);
            0.0
        }
        k0d_player_world_stubs!("the player sense test world");
    }

    impl crate::actors::player::state_machine::StateTableWorld for Party {
        k0d_state_table_world_stubs!("the player sense test world");
    }

    impl crate::actors::player::party::PartyWorld for Party {
        #[allow(unused_variables)]
        fn controlled_member(&mut self) -> crate::actors::player::TransformationId {
            unreachable!("PlayerWorld::controlled_member is not called by this test world")
        }
        #[allow(unused_variables)]
        fn follower_transformation(&mut self) -> crate::actors::player::TransformationId {
            unreachable!("PlayerWorld::follower_transformation is not called by this test world")
        }
        #[allow(unused_variables)]
        fn park_member(&mut self, slot: crate::actors::player::PlayerSlot) {
            unreachable!("PlayerWorld::park_member is not called by this test world")
        }
        #[allow(unused_variables)]
        fn parked_map(&mut self, member: crate::actors::player::TransformationId) -> i16 {
            unreachable!("PlayerWorld::parked_map is not called by this test world")
        }
        #[allow(unused_variables)]
        fn set_member_controlled(
            &mut self,
            member: crate::actors::player::TransformationId,
            controlled: i32,
        ) {
            unreachable!("PlayerWorld::set_member_controlled is not called by this test world")
        }
        #[allow(unused_variables)]
        fn unpark_member(&mut self, member: crate::actors::player::TransformationId) {
            unreachable!("PlayerWorld::unpark_member is not called by this test world")
        }
        unreached_player_health__party_world!("the player sense test world");
        unreached_player_volumes__party_world!("the party test world of player_sense");
        #[allow(unused_variables)]
        fn slot_in_use(&mut self, slot: crate::actors::player::PlayerSlot) -> bool {
            unreachable!("PlayerWorld::slot_in_use is not called by this test world")
        }
        #[allow(unused_variables)]
        fn party_mode(&mut self) -> crate::actors::player::PartyMode {
            unreachable!("PlayerWorld::party_mode is not called by this test world")
        }
        #[allow(unused_variables)]
        fn member_is_parked(&mut self, character: crate::actors::player::TransformationId) -> bool {
            unreachable!("PlayerWorld::character_is_parked is not called by this test world")
        }
        unreached_rest_of_player_world__party_world!("the player sense tests");
        fn main_player(&mut self) -> PlayerSlot {
            self.log.push("main_player".into());
            PlayerSlot(self.main)
        }
        fn slot_count(&mut self) -> i32 {
            self.slots_asked += 1;
            8
        }
        k0d_party_world_stubs!("the player sense test world");
        k0d_party_world_committed_stubs!("the player sense test world");
    }

    impl crate::actors::player::input::PlayerInputWorld for Party {
        unreached_rest_of_player_world__player_input_world!("the player sense tests");
        k0d_player_input_world_stubs!("the player sense test world");
    }

    impl crate::actors::player::vitals::VitalsWorld for Party {
        unreached_player_health__vitals_world!("the player sense test world");
        k0d_vitals_world_stubs!("the player sense test world");
        k0d_vitals_world_committed_stubs!("the player sense test world");
    }

    impl crate::actors::player::lifecycle::LifecycleWorld for Party {
        unreached_player_health__lifecycle_world!("the player sense test world");
        unreached_player_volumes__lifecycle_world!("the party test world of player_sense");
        unreached_rest_of_player_world__lifecycle_world!("the player sense tests");
        k0d_lifecycle_world_stubs!("the player sense test world");
    }

    impl crate::actors::player::state_machine::StateMachineWorld for Party {
        #[allow(unused_variables)]
        fn send_interrupt_with_word(
            &mut self,
            slot: crate::actors::player::PlayerSlot,
            interrupt: crate::actors::player::InterruptId,
            word: i32,
        ) -> crate::actors::player::InterruptReply {
            unreachable!("PlayerWorld::send_interrupt_with_word is not called by this test world")
        }
        unreached_player_volumes__state_machine_world!("the party test world of player_sense");
        #[allow(unused_variables)]
        fn send_interrupt(
            &mut self,
            slot: crate::actors::player::PlayerSlot,
            interrupt: crate::actors::player::InterruptId,
        ) -> crate::actors::player::InterruptReply {
            unreachable!("PlayerWorld::interrupt_player is not called by this test world")
        }
        unreached_rest_of_player_world__state_machine_world!("the player sense tests");
        k0d_state_machine_world_stubs!("the player sense test world");
    }

    impl crate::actors::player::movement::MovementWorld for Party {
        unreached_player_effects__movement_world!("the party test world of player_sense");
        #[allow(unused_variables)]
        fn player_own_position(
            &mut self,
            slot: crate::actors::player::PlayerSlot,
        ) -> bt_core::math::vec3::Vec3 {
            unreachable!("PlayerWorld::player_own_position is not called by this test world")
        }
        unreached_rest_of_player_world__movement_world!("the player sense tests");
        k0d_movement_world_stubs!("the player sense test world");
        k0d_movement_world_committed_stubs!("the player sense test world");
    }

    impl crate::actors::player::collision::PlayerCollisionWorld for Party {
        unreached_player_volumes__player_collision_world!("the party test world of player_sense");
        unreached_player_effects__player_collision_world!("the party test world of player_sense");
        k0d_player_collision_world_stubs!("the player sense test world");
    }

    impl crate::actors::player::appearance::AppearanceWorld for Party {
        unreached_player_effects__appearance_world!("the party test world of player_sense");
        unreached_rest_of_player_world__appearance_world!("the player sense tests");
        k0d_appearance_world_stubs!("the player sense test world");
    }

    impl crate::actors::player::effects::PlayerEffectsWorld for Party {
        unreached_rest_of_player_world__player_effects_world!("the player sense tests");
        k0d_player_effects_world_stubs!("the player sense test world");
    }

    impl crate::actors::player::abilities::AbilitiesWorld for Party {
        unreached_rest_of_player_world__abilities_world!("the player sense tests");
        k0d_abilities_world_stubs!("the player sense test world");
    }

    impl crate::actors::player::states::PlayerStatesWorld for Party {
        k0d_player_states_world_stubs!("the player sense test world");
    }

    fn party(present: [bool; 8]) -> Party {
        let mut party = Party {
            present,
            main: -1,
            ..Party::default()
        };
        for (i, p) in party.positions.iter_mut().enumerate() {
            *p = Vec3::new(i as f32 * 100.0, 0.0, 0.0);
        }
        party
    }

    #[test]
    fn the_players_in_range_are_collected_in_order_and_read_back() {
        let mut world = party([true, false, true, true, false, false, true, false]);
        world.framework.player_sense.in_range.count = 5;
        world.framework.player_sense.in_range.cursor = 4;
        // The body sphere is 60 up with radius 90: the player at x = 200 is 200
        // from the origin, and within 110 + 90 of it; x = 300 and 600 are not.
        let centre = Vec3::new(0.0, 60.0, 0.0);
        assert_eq!(collect_players_within(&mut world, &centre, 110.0), 2);
        let range = &mut world.framework.player_sense.in_range;
        assert_eq!((range.count, range.cursor), (2, 0));
        assert_eq!(
            range.found().collect::<Vec<_>>(),
            [PlayerSlot(0), PlayerSlot(2)]
        );
        // `slot_count` was asked before every step, and once more at the end.
        assert_eq!(world.slots_asked, 9);
        assert_eq!(range.next_player(), Some(PlayerSlot(0)));
        assert_eq!(range.next_player(), Some(PlayerSlot(2)));
        assert_eq!(range.next_player(), None);
        // At the end the cursor stays where it is.
        assert_eq!(range.cursor, 2);
        range.rewind();
        assert_eq!(range.next_player(), Some(PlayerSlot(0)));
    }

    #[test]
    fn the_body_sphere_is_raised_and_sums_the_radii_inclusively() {
        let mut world = party([true; 8]);
        world.positions[0] = Vec3::new(0.0, 0.0, 0.0);
        assert_eq!(
            player_body_sphere(&mut world, PlayerSlot(0)),
            (Vec3::new(0.0, 60.0, 0.0), 90.0)
        );
        // The body of slot 0 is at the centre, and the body of slot 1 is 100 away
        // on x: with a radius of 0 only the first is within 0 + 90.
        let on = Vec3::new(0.0, 60.0, 0.0);
        assert_eq!(collect_players_within(&mut world, &on, 0.0), 1);
        // Exactly on the sum: the body of slot 1 is 100 from `on` on x, and
        // 10 + 90 = 100.
        let mut world = party([false, true, false, false, false, false, false, false]);
        assert_eq!(collect_players_within(&mut world, &on, 10.0), 1);
        assert_eq!(collect_players_within(&mut world, &on, 9.0), 0);
    }

    #[test]
    #[should_panic(expected = "a ninth player would be written past the eight slots")]
    fn a_ninth_player_found_panics() {
        // The roster has eight slots, so the panic cannot be reached through
        // the world; the sense's own room is what the assertion guards.
        struct Nine(Party);
        impl ActorWorld for Nine {
            fn framework(&self) -> &Framework {
                self.0.framework()
            }
            fn framework_mut(&mut self) -> &mut Framework {
                self.0.framework_mut()
            }
            fn kind_info(&mut self, _: KindRef) -> &ActorInfo<Self> {
                unreachable!("no kind")
            }
            fn kind_of(&mut self, _: ActorId) -> Option<KindRef> {
                unreachable!("no kind")
            }
        }
        impl PlayerWorld for Nine {
            #[allow(unused_variables)]
            fn set_main_player_control_lock(&mut self, lock: crate::actors::player::ControlLock) {
                unreachable!(
                    "PlayerWorld::set_main_player_control_lock is not called by this test world"
                )
            }
            unreached_player_health!("the player sense test world");
            unreached_player_volumes!("the nine-player test world of player_sense");
            unreached_player_effects!("the nine-player test world of player_sense");
            unreached_player_gates!("this unit-test world");
            unreached_player_triggers!("this unit-test world");
            unreached_player_slope!("this unit-test world");
            unreached_player_main_camera!("this unit-test world");
            #[allow(unused_variables)]
            fn transformation_of(
                &mut self,
                slot: crate::actors::player::PlayerSlot,
            ) -> crate::actors::player::TransformationId {
                unreachable!("PlayerWorld::player_transformation is not called by this test world")
            }
            unreached_rest_of_player_world!("the ninth player");
            fn player_position(&mut self) -> Vec3 {
                unreachable!("not asked")
            }
            fn player_position_of(&mut self, _: PlayerSlot) -> Vec3 {
                Vec3::ZERO
            }
            fn main_player_present(&mut self) -> i32 {
                unreachable!("not asked")
            }
            fn main_player_noticeable(&mut self) -> i32 {
                unreachable!("not asked")
            }
            fn main_player_transformation(&mut self) -> crate::actors::player::TransformationId {
                unreachable!("not asked")
            }
            fn main_player_movement_class(&mut self) -> crate::actors::player::MovementClass {
                unreachable!("not asked")
            }
            fn is_present(&mut self, _: PlayerSlot) -> bool {
                true
            }
            fn hit_sphere_count(&mut self, _: PlayerSlot) -> i32 {
                unreachable!("not asked")
            }
            fn hit_sphere(&mut self, _: PlayerSlot, _: i32) -> (Vec3, f32) {
                unreachable!("not asked")
            }
            fn anchor_position(
                &mut self,
                _: PlayerSlot,
                _: crate::actors::player::AnchorId,
            ) -> Vec3 {
                unreachable!("not asked")
            }
            fn has_transformation_in(
                &mut self,
                _: PlayerSlot,
                _: crate::actors::player::TransformationMask,
            ) -> bool {
                unreachable!("not asked")
            }
            fn add_aim_offset(&mut self, _: PlayerSlot, _: &mut Vec3) -> f32 {
                unreachable!("not asked")
            }
            k0d_player_world_stubs!("the player sense test world");
        }

        impl crate::actors::player::state_machine::StateTableWorld for Nine {
            k0d_state_table_world_stubs!("the player sense test world");
        }

        impl crate::actors::player::party::PartyWorld for Nine {
            #[allow(unused_variables)]
            fn controlled_member(&mut self) -> crate::actors::player::TransformationId {
                unreachable!("PlayerWorld::controlled_member is not called by this test world")
            }
            #[allow(unused_variables)]
            fn follower_transformation(&mut self) -> crate::actors::player::TransformationId {
                unreachable!(
                    "PlayerWorld::follower_transformation is not called by this test world"
                )
            }
            #[allow(unused_variables)]
            fn park_member(&mut self, slot: crate::actors::player::PlayerSlot) {
                unreachable!("PlayerWorld::park_member is not called by this test world")
            }
            #[allow(unused_variables)]
            fn parked_map(&mut self, member: crate::actors::player::TransformationId) -> i16 {
                unreachable!("PlayerWorld::parked_map is not called by this test world")
            }
            #[allow(unused_variables)]
            fn set_member_controlled(
                &mut self,
                member: crate::actors::player::TransformationId,
                controlled: i32,
            ) {
                unreachable!("PlayerWorld::set_member_controlled is not called by this test world")
            }
            #[allow(unused_variables)]
            fn unpark_member(&mut self, member: crate::actors::player::TransformationId) {
                unreachable!("PlayerWorld::unpark_member is not called by this test world")
            }
            unreached_player_health__party_world!("the player sense test world");
            unreached_player_volumes__party_world!("the nine-player test world of player_sense");
            #[allow(unused_variables)]
            fn slot_in_use(&mut self, slot: crate::actors::player::PlayerSlot) -> bool {
                unreachable!("PlayerWorld::slot_in_use is not called by this test world")
            }
            #[allow(unused_variables)]
            fn party_mode(&mut self) -> crate::actors::player::PartyMode {
                unreachable!("PlayerWorld::party_mode is not called by this test world")
            }
            #[allow(unused_variables)]
            fn member_is_parked(
                &mut self,
                character: crate::actors::player::TransformationId,
            ) -> bool {
                unreachable!("PlayerWorld::character_is_parked is not called by this test world")
            }
            unreached_rest_of_player_world__party_world!("the ninth player");
            fn main_player(&mut self) -> PlayerSlot {
                unreachable!("not asked")
            }
            fn slot_count(&mut self) -> i32 {
                9
            }
            k0d_party_world_stubs!("the player sense test world");
            k0d_party_world_committed_stubs!("the player sense test world");
        }

        impl crate::actors::player::input::PlayerInputWorld for Nine {
            unreached_rest_of_player_world__player_input_world!("the ninth player");
            k0d_player_input_world_stubs!("the player sense test world");
        }

        impl crate::actors::player::vitals::VitalsWorld for Nine {
            unreached_player_health__vitals_world!("the player sense test world");
            k0d_vitals_world_stubs!("the player sense test world");
            k0d_vitals_world_committed_stubs!("the player sense test world");
        }

        impl crate::actors::player::lifecycle::LifecycleWorld for Nine {
            unreached_player_health__lifecycle_world!("the player sense test world");
            unreached_player_volumes__lifecycle_world!(
                "the nine-player test world of player_sense"
            );
            unreached_rest_of_player_world__lifecycle_world!("the ninth player");
            k0d_lifecycle_world_stubs!("the player sense test world");
        }

        impl crate::actors::player::state_machine::StateMachineWorld for Nine {
            #[allow(unused_variables)]
            fn send_interrupt_with_word(
                &mut self,
                slot: crate::actors::player::PlayerSlot,
                interrupt: crate::actors::player::InterruptId,
                word: i32,
            ) -> crate::actors::player::InterruptReply {
                unreachable!(
                    "PlayerWorld::send_interrupt_with_word is not called by this test world"
                )
            }
            unreached_player_volumes__state_machine_world!(
                "the nine-player test world of player_sense"
            );
            #[allow(unused_variables)]
            fn send_interrupt(
                &mut self,
                slot: crate::actors::player::PlayerSlot,
                interrupt: crate::actors::player::InterruptId,
            ) -> crate::actors::player::InterruptReply {
                unreachable!("PlayerWorld::interrupt_player is not called by this test world")
            }
            unreached_rest_of_player_world__state_machine_world!("the ninth player");
            k0d_state_machine_world_stubs!("the player sense test world");
        }

        impl crate::actors::player::movement::MovementWorld for Nine {
            unreached_player_effects__movement_world!("the nine-player test world of player_sense");
            #[allow(unused_variables)]
            fn player_own_position(
                &mut self,
                slot: crate::actors::player::PlayerSlot,
            ) -> bt_core::math::vec3::Vec3 {
                unreachable!("PlayerWorld::player_own_position is not called by this test world")
            }
            unreached_rest_of_player_world__movement_world!("the ninth player");
            k0d_movement_world_stubs!("the player sense test world");
            k0d_movement_world_committed_stubs!("the player sense test world");
        }

        impl crate::actors::player::collision::PlayerCollisionWorld for Nine {
            unreached_player_volumes__player_collision_world!(
                "the nine-player test world of player_sense"
            );
            unreached_player_effects__player_collision_world!(
                "the nine-player test world of player_sense"
            );
            k0d_player_collision_world_stubs!("the player sense test world");
        }

        impl crate::actors::player::appearance::AppearanceWorld for Nine {
            unreached_player_effects__appearance_world!(
                "the nine-player test world of player_sense"
            );
            unreached_rest_of_player_world__appearance_world!("the ninth player");
            k0d_appearance_world_stubs!("the player sense test world");
        }

        impl crate::actors::player::effects::PlayerEffectsWorld for Nine {
            unreached_rest_of_player_world__player_effects_world!("the ninth player");
            k0d_player_effects_world_stubs!("the player sense test world");
        }

        impl crate::actors::player::abilities::AbilitiesWorld for Nine {
            unreached_rest_of_player_world__abilities_world!("the ninth player");
            k0d_abilities_world_stubs!("the player sense test world");
        }

        impl crate::actors::player::states::PlayerStatesWorld for Nine {
            k0d_player_states_world_stubs!("the player sense test world");
        }
        collect_players_within(&mut Nine(Party::default()), &Vec3::ZERO, 100.0);
    }

    #[test]
    fn the_cursor_hands_out_a_player_only_below_the_count() {
        let mut range = PlayersInRange {
            slots: [5, 6, 7, 0, 0, 0, 0, 0],
            count: 3,
            cursor: 2,
        };
        assert_eq!(range.next_player(), Some(PlayerSlot(7)));
        assert_eq!(range.cursor, 3);
        assert_eq!(range.next_player(), None);
        assert_eq!(range.cursor, 3);
        // A cursor beyond a count of 0 or less hands out nothing.
        let mut empty = PlayersInRange {
            cursor: 0,
            count: -1,
            ..PlayersInRange::default()
        };
        assert_eq!(empty.next_player(), None);
        assert_eq!(empty.cursor, 0);
    }

    #[test]
    #[should_panic(expected = "the cursor lies outside the eight slots")]
    fn a_cursor_beside_the_slots_panics() {
        let mut range = PlayersInRange {
            count: 9,
            cursor: 8,
            ..PlayersInRange::default()
        };
        range.next_player();
    }

    #[test]
    fn the_first_player_outside_the_mask_starts_with_the_main_player() {
        // Without a main player nothing else is asked.
        let mut world = party([true; 8]);
        assert_eq!(first_player_outside_transformations(&mut world, 1), None);
        assert_eq!(world.log, ["main_player"]);

        // The main player (slot 5) is in the mask: the others follow in order,
        // slot 3 is outside the mask.
        let mut world = party([true; 8]);
        world.main = 5;
        world.outside_mask = 1;
        assert_eq!(
            first_player_outside_transformations(&mut world, 1),
            Some(PlayerSlot(3))
        );
        assert_eq!(
            world.log,
            [
                "main_player",
                "present 5",
                "mask 5",
                "present 0",
                "mask 0",
                "present 1",
                "mask 1",
                "present 2",
                "mask 2",
                "present 3",
                "mask 3"
            ]
        );

        // An absent main player is not asked for its transformation; the main
        // slot is skipped in the loop.
        let mut world = party([false, true, false, false, false, false, false, false]);
        world.main = 1;
        world.outside_mask = 1;
        assert_eq!(
            first_player_outside_transformations(&mut world, 0),
            Some(PlayerSlot(1))
        );
        let mut world = party([true, false, false, false, false, false, false, false]);
        world.main = 3;
        world.outside_mask = 1;
        assert_eq!(first_player_outside_transformations(&mut world, 1), None);
        assert_eq!(
            first_player_outside_transformations(&mut world, 0),
            Some(PlayerSlot(0))
        );
    }

    #[test]
    fn the_cylinder_grows_with_every_present_player_tested() {
        // The segment runs along x at height 150 through the players, which
        // stand at x = 0, 100, ... The cylinders are 55 + margin wide; the
        // height is 120 + 2 * margin for the first player tested, and the margin
        // more for each later one. With margin 0 the height stays 120 and the
        // segment at 150 is above every cylinder.
        let start = Vec3::new(-10.0, 150.0, 0.0);
        let end = Vec3::new(1000.0, 150.0, 0.0);
        let mut world = party([true; 8]);
        assert_eq!(player_crossed_by(&mut world, &start, &end, 0.0, None), None);
        // With margin 10: the base is 10 lower and the height is 140, 160, 180,
        // 200, ...: the segment at 150 (-10 relative to 150) lies inside the
        // cylinder of the second present player (height 160 above base -10:
        // up to 150 excluded) ... the third (180 -> 170) is the first it hits.
        let hit = player_crossed_by(&mut world, &start, &end, 10.0, None);
        assert_eq!(hit, Some(PlayerSlot(2)));
        // Skipping that player moves the hit on to the next; a skip outside the
        // roster skips nobody.
        let hit = player_crossed_by(&mut world, &start, &end, 10.0, Some(PlayerSlot(2)));
        assert_eq!(hit, Some(PlayerSlot(3)));
        let hit = player_crossed_by(&mut world, &start, &end, 10.0, Some(PlayerSlot(9)));
        assert_eq!(hit, Some(PlayerSlot(2)));
        // An absent player does not add to the height.
        let mut world = party([false, false, true, false, false, false, false, false]);
        assert_eq!(
            player_crossed_by(&mut world, &start, &end, 10.0, None),
            None
        );
    }

    #[test]
    fn the_nearest_player_in_the_cone_gets_the_aim_offset_added_to_zero() {
        let origin = Vec3::new(0.0, 0.0, 0.0);
        let direction = Vec3::new(10.0, 0.0, 0.0);
        let mut world = party([false, true, true, false, false, false, false, false]);
        let found = nearest_player_in_cone(&mut world, &origin, &direction, 1000.0, 50.0, None);
        assert_eq!(found, Some(PlayerSlot(1)));
        assert!(
            world
                .log
                .contains(&"aim 1 from Vec3 { x: 0.0, y: 0.0, z: 0.0 }".to_string())
        );
        // Skipping the nearer one hands the cone to the other; a player no
        // nearer than the best is not tested for the cone.
        let found = nearest_player_in_cone(
            &mut world,
            &origin,
            &direction,
            1000.0,
            50.0,
            Some(PlayerSlot(1)),
        );
        assert_eq!(found, Some(PlayerSlot(2)));
        // Nobody in range: none.
        let found = nearest_player_in_cone(
            &mut world,
            &origin,
            &direction,
            150.0,
            50.0,
            Some(PlayerSlot(1)),
        );
        assert_eq!(found, None);
    }

    #[test]
    fn a_hit_sphere_of_the_main_player_decides_at_the_first_overlap() {
        let mut world = party([true; 8]);
        world.main = 0;
        world.spheres = vec![
            (Vec3::new(100.0, 0.0, 0.0), 10.0),
            (Vec3::new(20.0, 0.0, 0.0), 10.0),
        ];
        let centre = Vec3::new(0.0, 5.0, 0.0);
        // The second sphere overlaps (20 away, 10 + 10) ... the first does not.
        assert!(player_touches_sphere(&mut world, &centre, -5, 10));
        assert_eq!(world.log, ["main_player", "sphere 0", "sphere 1"]);
        world.log.clear();
        assert!(!player_touches_sphere(&mut world, &centre, -5, 9));
        // The height offset and the radius are integers.
        assert!(player_touches_sphere(
            &mut world,
            &Vec3::new(0.0, 0.0, 0.0),
            0,
            10
        ));
        world.spheres.clear();
        assert!(!player_touches_sphere(&mut world, &centre, 0, 1000));
    }

    #[test]
    fn the_position_is_the_players_while_present_else_the_cameras() {
        let mut world = party([true; 8]);
        world.framework.player_sense.present = 1;
        assert_eq!(
            player_or_camera_position(&mut world),
            Vec3::new(4.0, 5.0, 6.0)
        );
        world.framework.player_sense.present = 0;
        assert_eq!(
            player_or_camera_position(&mut world),
            Vec3::new(-1.0, -2.0, -3.0)
        );
        assert_eq!(world.log, ["position", "camera"]);
    }

    #[test]
    fn the_readers_hand_the_halves_back_and_the_noticeable_guard_is_its_own() {
        let sense = PlayerSense {
            present: 0,
            noticeable: -1,
            transformation: 7,
            movement_class: 0x10,
            position: Vec3::new(3.0, 0.0, 4.0),
            ..PlayerSense::default()
        };
        assert_eq!((sense.noticeable(), sense.present()), (-1, 0));
        assert_eq!((sense.transformation(), sense.movement_class()), (7, 0x10));
        let at = Vec3::ZERO;
        // The present guard holds the "present" tests back, the noticeable guard
        // the "noticeable" ones.
        assert!(!sense.player_within_circle(&at, 100));
        assert!(sense.noticeable_player_within(&at, 5));
        assert!(!sense.noticeable_player_within(&at, 4));
        assert!(sense.noticeable_player_within_cylinder(&at, 6, 10, -10));
        // The circle excludes its rim and ignores the height.
        assert!(!sense.noticeable_player_within_circle(&at, 5));
        assert!(sense.noticeable_player_within_circle(&at, 6));
        let sense = PlayerSense {
            present: 1,
            noticeable: 0,
            ..sense
        };
        assert!(sense.player_within_circle(&at, 6));
        assert!(!sense.noticeable_player_within(&at, 100));
        assert!(!sense.noticeable_player_within_cylinder(&at, 100, 100, -100));
        assert!(!sense.noticeable_player_within_circle(&at, 100));
    }

    #[test]
    fn the_distance_and_the_direction_to_the_player_read_the_sense() {
        use crate::actors::framework::array::{Actor, Actors};
        let mut framework = Framework {
            actors: Actors::from_actors(vec![Actor {
                position: Vec3::new(0.0, 0.0, 0.0),
                rotation: Vec3::new(10.0, 90.0, 0.0),
                ..Actor::default()
            }]),
            ..Framework::default()
        };
        framework.player_sense.position = Vec3::new(3.0, 0.0, 4.0);
        let actor = ActorIndex(0);
        assert_eq!(squared_distance_to_player(&framework, actor), 25);
        assert_eq!(distance_to_player(&framework, actor), 5);
        // The square root is of the integer, truncated: 6.9... is 6.
        framework.player_sense.position = Vec3::new(6.0, 0.0, 4.0);
        assert_eq!(squared_distance_to_player(&framework, actor), 52);
        assert_eq!(distance_to_player(&framework, actor), 7);
        framework.player_sense.position = Vec3::new(5.0, 0.0, 5.0);
        assert_eq!(distance_to_player(&framework, actor), 7);
        framework.player_sense.position = Vec3::new(0.0, 0.0, 10.0);
        assert_eq!(yaw_to_player(&framework, actor), 0.0);
        // Due east is 90 degrees, the pitch of a player level with the actor is
        // 360 minus 0.
        framework.player_sense.position = Vec3::new(10.0, 0.0, 0.0);
        assert_eq!(yaw_to_player(&framework, actor), 90.0);
        let (pitch, yaw) = pitch_and_yaw_to_player(&framework, actor);
        assert_eq!((pitch, yaw), (360.0, 90.0));
        // The actor's yaw is exactly right, its pitch 10 degrees off.
        assert!(faces_player(&framework, actor, 11.0, 1.0));
        assert!(!faces_player(&framework, actor, 10.0, 1.0));
        assert!(!faces_player(&framework, actor, 11.0, 0.0));
    }

    #[test]
    #[should_panic(expected = "floating-point exception")]
    fn a_squared_distance_from_two_to_the_31_stops() {
        use crate::actors::framework::array::{Actor, Actors};
        let framework = Framework {
            actors: Actors::from_actors(vec![Actor {
                position: Vec3::new(46342.0, 0.0, 0.0),
                ..Actor::default()
            }]),
            ..Framework::default()
        };
        squared_distance_to_player(&framework, ActorIndex(0));
    }
}
