//! The player's collision block, its per-frame update and the steps around it (`core2/1E6F080.c`).
//!
//! Wave 4c's K0-b and K1a ported the block's getters ([`queries`]); the rest of the plan
//! `4c/g4/collision.md` is here: the block's setters, the block's set-up ([`reset_collision`], the
//! lifecycle's step), the mode setter ([`set_collision_mode`]) and the update ([`update_collision`]),
//! which the original cuts into one function and the port into five helpers. The size of the
//! sweep, the skip mask and the medium are fields of the block; the original's globals in these
//! functions (none) and the heap block of the tracker (`func_800C5A38`/`func_800C5BA4`, dropped as
//! D-20, as are the block's size `func_80095790` and the defragmentation `func_80096728`) have no
//! counterpart.
//!
//! The original calls the mover, the ledge grab's update and the hit spline's leave function
//! directly; the port asks the world ([`CollisionBounds`]), so that the oracle can stub each of them
//! as the plan's §9 says; the concrete world forwards each method to the function its doc names.

pub mod hit_spheres;
pub mod hit_spline;
pub mod knockback;
pub mod ledge_grab;
pub mod marker;
pub mod queries;

use crate::actors::framework::markers::MarkerId;
use crate::actors::player::movement::GroundTrackerRef;
use crate::actors::player::movement::ground_tracker::GroundTracker;
use crate::actors::player::{ControlMask, Player, PlayerFlagId, PlayerSlot, PlayersState};
use crate::subsystems::collision::mover::MoverState;
use crate::subsystems::collision::queries::copy_triangle;
use crate::world::manager::MapId;
use crate::world::spatial::{CollisionTriangle, SurfaceFlags};
use bt_core::math::angle::{signed_angle_difference, yaw_towards_point};
use bt_core::math::scalar::{abs_f32, max_f32, min_f32, min_i32};
use bt_core::math::vec3::{self, Vec3};
use bt_render::animation::AnimationEvaluator;

/// T1. The collision block (+0x94).
pub struct PlayerCollision<W> {
    pub mover: MoverState<W>,
    pub tracker: GroundTracker,
    pub motion: Vec3,
    pub target_lift: f32,
    pub target_radius: f32,
    pub contact_copy: CollisionTriangle,
    pub position: Vec3,
    pub previous_position: Vec3,
    pub displacement: Vec3,
    pub mode: CollisionMode,
    pub below_water: bool,
    pub clamped: bool,
    pub keep_position: u8,
    pub hit_count: u8,
    pub active: bool,
    pub medium: Medium,
    pub contact_is_copy: bool,
}

impl<W> Default for PlayerCollision<W> {
    /// The block as the original's allocation leaves it (zeroed; step K0-E).
    fn default() -> Self {
        Self {
            mover: Default::default(),
            tracker: Default::default(),
            motion: Default::default(),
            target_lift: Default::default(),
            target_radius: Default::default(),
            contact_copy: Default::default(),
            position: Default::default(),
            previous_position: Default::default(),
            displacement: Default::default(),
            mode: Default::default(),
            below_water: Default::default(),
            clamped: Default::default(),
            keep_position: Default::default(),
            hit_count: Default::default(),
            active: Default::default(),
            // The zeroed word is no medium (the closed enum starts at 1, O2); the lifecycle's
            // init (`func_80095AD0`, C1) sets the medium 1 before anything reads it.
            medium: Medium::Air,
            contact_is_copy: Default::default(),
        }
    }
}

/// \[O2 newtype\].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct CollisionMode(pub i32);
impl CollisionMode {
    pub const SWEEP: Self = Self(1);
    pub const SWEEP_IN_WATER: Self = Self(3);
    pub const CLIMB: Self = Self(5);
    pub const LEDGE: Self = Self(7);
    pub const TRACKER_ONLY: Self = Self(8);
    pub const HIT_SPLINE: Self = Self(10);
}

/// \[O2: closed\].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum Medium {
    Air = 1,
    Ground = 2,
    Water = 3,
    SpecialGround = 4,
}

/// F10. `player::collision`.
pub trait PlayerCollisionWorld {
    /// `func_8008E938` (outside). The player's marker.
    fn player_marker(&mut self, player: PlayerSlot) -> Option<MarkerId>;
    /// `func_8008E974`. Whether the player's marker is collidable.
    fn marker_collidable(&mut self, player: PlayerSlot) -> bool;
    /// `func_800964DC`, `func_80096544`, `func_800966E0` (outside). The water surface's height; whether water was found; the water triangle under the player (`func_800C67E8`; P2-66, P2-81).
    fn water_height(&mut self, player: PlayerSlot) -> f32;
    fn water_found(&mut self, player: PlayerSlot) -> bool;
    fn water_triangle_of(&mut self, player: PlayerSlot) -> CollisionTriangle;
    /// `func_80096694`. The kind of surface under the player (`subsystems::collision`'s `func_800C84B0` of the floor's flags).
    fn surface_kind(&mut self, player: PlayerSlot) -> i32;
    /// `func_8009E154`. Where a hit sphere is: its hook's point, or the bone's with the offset, the height and the orbit.
    fn hit_sphere_position(&mut self, player: PlayerSlot, sphere: usize) -> Vec3;
    /// `func_800976DC`. Whether the player can grab a ledge now.
    fn can_grab_ledge(&mut self, player: PlayerSlot) -> bool;
    /// The water's flags at the player, as the word the original hands out
    /// (`func_800966E0`; 4c's `PlayerCollision::water_flags`).
    /// `g4/effects.md` F142, D-4b-5; owner: 4c group 4.
    fn water_flags(&mut self, slot: PlayerSlot) -> u32;
}

/// The services the collision block's steps ask of the rest of the game; the oracle stubs each
/// (plan §9: stubs in the original's order). The concrete world forwards each method to the
/// function its doc names. Owner: `g4/collision` (a narrow trait, not a method on a wide one).
pub trait CollisionBounds: PlayersState {
    /// `func_8008E454`. Whether the player may move: outside a cutscene, or in a loaded map section.
    fn player_may_move(&mut self, player: PlayerSlot) -> bool;
    /// `func_800BEAAC`. The map's value at a point (the fixed water height), if the point lies in a section.
    fn section_value_at(&mut self, point: &Vec3) -> Option<f32>;
    /// `func_800CB840` with the mode 1. The collision queries are made by the player.
    fn begin_player_queries(&mut self, player: PlayerSlot);
    /// `func_800CB870`. Nobody asks the collision queries.
    fn end_queries(&mut self);
    /// `func_800D4584` on the player's block. The mover: sweeps the player from `previous` to
    /// `position` by `motion`, moving both (`MoverAt::Player`).
    fn resolve_player_move(
        &mut self,
        player: PlayerSlot,
        previous: &mut Vec3,
        position: &mut Vec3,
        motion: &Vec3,
    );
    /// `func_800D4D5C` on the player's block. A frame of the tracker alone, from `position`.
    fn refresh_player_tracker(&mut self, player: PlayerSlot, position: &Vec3);
    /// `func_800978A4`. One step of the ledge grab (the collision mode 7).
    fn update_ledge_grab(&mut self, player: PlayerSlot);
    /// `_bahitspline_entrypoint_0`. Leaves the hit spline: pushes the player out of the geometry.
    fn leave_hit_spline(&mut self, player: PlayerSlot);
    /// `_bahitspline_entrypoint_1` with the mode (10). Enters the hit spline (the original does nothing).
    fn enter_hit_spline(&mut self, player: PlayerSlot, mode: CollisionMode);
    /// `_bahitspline_entrypoint_2`. One step of the hit spline (the original does nothing).
    fn update_hit_spline(&mut self, player: PlayerSlot);
    /// `func_800C84B0`. The kind of surface the flags of a triangle say.
    fn surface_kind_of(&mut self, flags: SurfaceFlags) -> i32;
    /// `func_8010114C` with the message 0x91. Tells the actor of a marker that the player stands on it.
    fn notify_stood_on(&mut self, marker: MarkerId, player: PlayerSlot);
    /// `func_800EA05C`. The map the world is in.
    fn current_map_id(&mut self) -> MapId;
    /// `func_800C6C94`. Whether a sphere touches the geometry the mask `skip` does not skip.
    fn sphere_touches(&mut self, centre: &Vec3, radius: f32, skip: SurfaceFlags) -> bool;
}

/// The collision flags of the player's flag block the update clears every frame.
const COLLISION_FLAGS: [PlayerFlagId; 2] = [PlayerFlagId(1), PlayerFlagId(2)];
/// The skip mask the set-up gives the mover (the original's literal 0x400005).
const DEFAULT_SKIP: SurfaceFlags = SurfaceFlags(0x40_0005);
/// The probe top the tracker gets when the caller passes 0 (the original's literal).
const DEFAULT_PROBE_TOP: f32 = 56.0;
/// The surface kind of the special ground (the medium 4).
const SPECIAL_GROUND_KIND: i32 = 0x18;
/// The size the sweep returns to: `(lift, radius)`.
const DEFAULT_SIZE: (f32, f32) = (80.0, 35.0);
/// How far the sweep's size moves toward its target in a frame.
const SIZE_STEP: f32 = 1.0;
/// A climb mode's yaw is set only when it differs from the player's by more than this (degrees).
const CLIMB_YAW_TOLERANCE: f32 = 1.0;

impl<W> PlayerCollision<W> {
    /// Sets the size of the sweep and its target to the same values (`func_800959C8`; the original's
    /// parameters are named radius and height, its first is the `lift` of the mover state).
    #[doc(alias = "func_800959C8")]
    pub fn set_size(&mut self, lift: f32, radius: f32) {
        self.target_lift = lift;
        self.mover.lift = self.target_lift;
        self.target_radius = radius;
        self.mover.radius = self.target_radius;
    }

    /// Sets the size of the sweep to its default, 80 high and 35 wide (`func_80095A40`).
    #[doc(alias = "func_80095A40")]
    pub fn reset_size(&mut self) {
        self.set_size(DEFAULT_SIZE.0, DEFAULT_SIZE.1);
    }

    /// Sets how high the tracker looks for a step; 0 (or -0) is the default 56
    /// (`func_8009590C`).
    #[doc(alias = "func_8009590C")]
    pub fn set_probe_top(&mut self, height: f32) {
        self.tracker.set_probe_top(if height == 0.0 {
            DEFAULT_PROBE_TOP
        } else {
            height
        });
    }

    /// Sets the surfaces the mover skips (`func_800959FC`).
    #[doc(alias = "func_800959FC")]
    pub fn set_skip(&mut self, skip: SurfaceFlags) {
        self.mover.skip = skip;
    }

    /// Adds or removes bits of the skip mask: any `on` other than 0 adds (`func_80095A08`).
    #[doc(alias = "func_80095A08")]
    pub fn set_skip_bits(&mut self, bits: SurfaceFlags, on: bool) {
        if on {
            self.mover.skip.0 |= bits.0;
        } else {
            self.mover.skip.0 &= !bits.0;
        }
    }

    /// Makes the mover skip the water surfaces (bit 3 added, bit 2 removed) or see them again
    /// (the reverse) (`func_80095964`).
    #[doc(alias = "func_80095964")]
    pub fn skip_water_surfaces(&mut self, on: bool) {
        if on {
            self.set_skip_bits(SurfaceFlags(8), true);
            self.set_skip_bits(SurfaceFlags(4), false);
        } else {
            self.set_skip_bits(SurfaceFlags(8), false);
            self.set_skip_bits(SurfaceFlags(4), true);
        }
    }

    /// Sets the byte that makes the update put the player back where it started
    /// (`func_800961A0`; the original stores the low byte of a word).
    #[doc(alias = "func_800961A0")]
    pub fn set_keep_position(&mut self, value: u8) {
        self.keep_position = value;
    }

    /// Keeps the triangle the sweep touched: it is copied into the block and the contact refers to the
    /// copy from then on (the update's end, `func_800FB508`). Without a contact nothing changes.
    fn keep_contact(&mut self) {
        if let Some(hit) = self.mover.contact {
            self.contact_copy = copy_triangle(&hit.triangle);
            self.contact_is_copy = true;
        }
    }

    /// Sets the medium (`func_80096254`).
    #[doc(alias = "func_80096254")]
    pub fn set_medium(&mut self, medium: Medium) {
        self.medium = medium;
    }
}

/// Adds or removes the water bit of the skip mask, only in the map 0xB8 (`func_80095A74`).
#[doc(alias = "func_80095A74")]
pub fn skip_in_map_b8<W: CollisionBounds>(world: &mut W, player: PlayerSlot, on: bool) {
    if world.current_map_id() == MapId(0xB8) {
        world
            .player_mut(player)
            .collision
            .set_skip_bits(SurfaceFlags(8), on);
    }
}

/// The refresh hook of the mover state: the player stands on nothing (`func_80095A64`).
#[doc(alias = "func_80095A64")]
pub fn clear_standing_on<W>(_: &mut W, state: &mut MoverState<W>) {
    state.standing_on = None;
}

/// The hit hook of the mover state: the player stands on the marker its probe hit
/// (`func_80095A6C`). The argument is the state's `hook_argument`, the player's slot.
#[doc(alias = "func_80095A6C")]
pub fn record_standing_on<W: PlayersState>(world: &mut W, marker: Option<MarkerId>, argument: i32) {
    world
        .player_mut(PlayerSlot(argument))
        .collision
        .mover
        .standing_on = marker;
}

/// Sets the medium from the floor under the player: the special ground for the surface kind 0x18,
/// else the ground (`func_80096260`).
#[doc(alias = "func_80096260")]
pub fn set_ground_medium<W: CollisionBounds>(world: &mut W, player: PlayerSlot) {
    let flags = world.player(player).collision.floor_flags();
    let medium = if world.surface_kind_of(flags) == SPECIAL_GROUND_KIND {
        Medium::SpecialGround
    } else {
        Medium::Ground
    };
    world.player_mut(player).collision.set_medium(medium);
}

/// Whether the player's sphere, raised by `raise`, touches the geometry within `radius`
/// (`func_800958A4`).
#[doc(alias = "func_800958A4")]
pub fn touches_wall<W: CollisionBounds>(
    world: &mut W,
    player: PlayerSlot,
    raise: f32,
    radius: f32,
) -> bool {
    let state = world.player(player);
    let mut centre = state.position.get();
    centre.y += raise;
    let skip = state.collision.skip();
    world.sphere_touches(&centre, radius, skip)
}

/// Moves a value toward its target by at most `step`, not past it (`func_80095C34`).
#[doc(alias = "func_80095C34")]
pub fn approach(target: f32, current: f32, step: f32) -> f32 {
    if current < target {
        min_f32(target, current + step)
    } else if target < current {
        max_f32(target, current - step)
    } else {
        current
    }
}

/// Sets the collision mode: the old mode's leave function (the ledge grab 7, the hit spline 10), the
/// store, the new mode's enter function; no test whether the mode is the same (`func_800961AC`).
#[doc(alias = "func_800961AC")]
pub fn set_collision_mode<W: CollisionBounds>(
    world: &mut W,
    player: PlayerSlot,
    mode: CollisionMode,
) {
    match world.player(player).collision.mode {
        CollisionMode::LEDGE => world.player_mut(player).leave_ledge_grab(),
        CollisionMode::HIT_SPLINE => world.leave_hit_spline(player),
        _ => {}
    }
    world.player_mut(player).collision.mode = mode;
    match mode {
        CollisionMode::LEDGE => world.player_mut(player).ledge_grab.enter(),
        CollisionMode::HIT_SPLINE => world.enter_hit_spline(player, mode),
        _ => {}
    }
}

/// Sets up the collision block of a player (`func_80095AD0`, the lifecycle's step): the bytes
/// cleared, the skip mask, a new tracker, the vectors cleared, no contact, the default size, the
/// air, the probe top, the mode 0 and then the sweep (1), the flags 1 and 2 cleared, the two hooks
/// of the mover state, inactive.
#[doc(alias = "func_80095AD0")]
pub fn reset_collision<W: CollisionBounds>(world: &mut W, player: PlayerSlot) {
    let block = &mut world.player_mut(player).collision;
    block.hit_count = 0;
    block.mover.stuck = 0;
    block.clamped = false;
    block.mover.was_on_ground = 0;
    block.mover.on_ground = 0;
    block.below_water = false;
    block.set_skip(DEFAULT_SKIP);
    block.mover.ground_tracker = Some(GroundTrackerRef(player));
    block.mover.hook_argument = player.0;
    block.tracker = GroundTracker::new();
    block.displacement = Vec3::ZERO;
    block.position = Vec3::ZERO;
    block.previous_position = Vec3::ZERO;
    block.mover.contact_normal = Vec3::ZERO;
    block.mover.contact = None;
    block.contact_is_copy = false;
    block.keep_position = 0;
    // The original copies the targets into the sweep's size once more; `reset_size` has set both.
    block.reset_size();
    block.set_medium(Medium::Air);
    block.set_probe_top(0.0);
    block.mode = CollisionMode(0);
    set_collision_mode(world, player, CollisionMode::SWEEP);
    let state = world.player_mut(player);
    for flag in COLLISION_FLAGS {
        state.flags.clear(flag);
    }
    let block = &mut state.collision;
    block.mover.on_hit = Some(record_standing_on::<W>);
    block.mover.refresh = Some(clear_standing_on::<W>);
    block.active = false;
}

/// The collision update of a frame (`func_80095C94`): the player is moved through the mover by its
/// mode, the medium and the vertical speed are settled and the actor the player stands on is told.
/// It stops early, with the block active and standing on nothing, when the collision's control
/// mask or the player's leave to move says no.
#[doc(alias = "func_80095C94")]
pub fn update_collision<W: CollisionBounds>(world: &mut W, player: PlayerSlot) {
    if !begin_update(world, player) {
        return;
    }
    let saved_position = world.player(player).position.get();
    move_by_mode(world, player);
    settle_medium(world, player);
    finish_update(world, player, &saved_position);
}

/// The first part of the update: the block's flags, the two tests, the fixed water of the map's
/// section, the byte resets, the size moving toward its target. `false` at the early stop.
fn begin_update<W: CollisionBounds>(world: &mut W, player: PlayerSlot) -> bool {
    {
        let block = &mut world.player_mut(player).collision;
        block.active = true;
        block.mover.standing_on = None;
    }
    if !world
        .player(player)
        .control_mask
        .allows(ControlMask::COLLISION)
    {
        return false;
    }
    if !world.player_may_move(player) {
        return false;
    }
    let position = world.player(player).position.get();
    let section = world.section_value_at(&position);
    let block = &mut world.player_mut(player).collision;
    block
        .tracker
        .set_fixed_water(section.is_some(), section.unwrap_or_default());
    block.clamped = false;
    block.mover.stuck = 0;
    block.mover.contact_count = 0;
    block.mover.contact = None;
    block.contact_is_copy = false;
    block.mover.was_on_ground = block.mover.on_ground;
    world.begin_player_queries(player);
    let block = &mut world.player_mut(player).collision;
    block.mover.lift = approach(block.target_lift, block.mover.lift, SIZE_STEP);
    block.mover.radius = approach(block.target_radius, block.mover.radius, SIZE_STEP);
    true
}

/// Moves the player by the collision mode. The sweep modes 1, 3, 4 and 9 sweep from the position
/// before to the position now (mode 3 first holds the player below the water's surface); 5 sweeps
/// and holds on the climb target; 7 is the ledge grab, 8 the tracker alone; 10 runs the hit spline's
/// update and, like 2 and 6, clears the on-ground byte. Any other value does nothing (the original has
/// no default).
fn move_by_mode<W: CollisionBounds>(world: &mut W, player: PlayerSlot) {
    match world.player(player).collision.mode.0 {
        1 | 3 | 4 | 9 => {
            load_positions(world, player);
            if world.player(player).collision.mode == CollisionMode::SWEEP_IN_WATER {
                hold_below_surface(world, player);
            }
            sweep(world, player);
        }
        5 => {
            load_positions(world, player);
            sweep_without_store(world, player);
            world.player_mut(player).hold_on_climb_target();
            let position = world.player(player).collision.position;
            world.player_mut(player).position.set(&position);
        }
        7 => world.update_ledge_grab(player),
        8 => refresh_tracker_only(world, player),
        10 => {
            world.update_hit_spline(player);
            clear_on_ground(world, player);
        }
        2 | 6 => clear_on_ground(world, player),
        _ => {}
    }
}

/// The collision mode 8: the tracker alone is updated from the player's position
/// (`func_80096768`).
#[doc(alias = "func_80096768")]
pub fn refresh_tracker_only<W: CollisionBounds>(world: &mut W, player: PlayerSlot) {
    let position = world.player(player).position.get();
    world.refresh_player_tracker(player, &position);
}

/// The block's position and the one before it, from the player's.
fn load_positions<W: CollisionBounds>(world: &mut W, player: PlayerSlot) {
    let state = world.player_mut(player);
    let position = state.position.get();
    let previous = state.position.previous();
    state.collision.position = position;
    state.collision.previous_position = previous;
}

/// Mode 3: with water found, the block's position is kept `float_depth` below the surface, the
/// vertical velocity becomes 1.
fn hold_below_surface<W: CollisionBounds>(world: &mut W, player: PlayerSlot) {
    let state = world.player_mut(player);
    if state.collision.tracker.water_found() {
        let target = state.collision.tracker.water_height() - state.water.float_depth();
        if target < state.collision.position.y {
            state.collision.position.y = target;
            state.collision.clamped = true;
            state.physics.set_vertical_velocity(1.0);
        }
    }
}

/// The sweep of the modes 1, 3, 4, 9: the motion, the mover, the player's new position.
fn sweep<W: CollisionBounds>(world: &mut W, player: PlayerSlot) {
    sweep_without_store(world, player);
    let position = world.player(player).collision.position;
    world.player_mut(player).position.set(&position);
}

/// The motion of the frame and the mover's sweep of the block's positions.
fn sweep_without_store<W: CollisionBounds>(world: &mut W, player: PlayerSlot) {
    let block = &mut world.player_mut(player).collision;
    let mut motion = Vec3::ZERO;
    vec3::subtract(&mut motion, &block.position, &block.previous_position);
    block.motion = motion;
    let mut previous = block.previous_position;
    let mut position = block.position;
    world.resolve_player_move(player, &mut previous, &mut position, &motion);
    let block = &mut world.player_mut(player).collision;
    block.previous_position = previous;
    block.position = position;
}

/// The modes that do not sweep clear what the sweep reports. The original also writes the stuck and
/// contact-count bytes, which the update's start has cleared and these modes do not touch.
fn clear_on_ground<W: CollisionBounds>(world: &mut W, player: PlayerSlot) {
    world.player_mut(player).collision.mover.on_ground = 0;
}

/// Settles whether the player is below the water and the medium, and the vertical velocity the
/// medium sets (water and ground both stop a fall at -1).
fn settle_medium<W: CollisionBounds>(world: &mut W, player: PlayerSlot) {
    let state = world.player_mut(player);
    let block = &mut state.collision;
    if block.tracker.water_found() {
        block.below_water = block.position.y < block.tracker.water_height();
    }
    if block.hit_three_times() {
        block.mover.on_ground = 1;
    }
    let surface = block.tracker.water_height() - state.water.float_depth();
    if block.below_water && block.position.y < surface {
        block.set_medium(Medium::Water);
        if block.mover.on_ground != 0 && state.physics.vertical_velocity() < 0.0 {
            state.physics.set_vertical_velocity(-1.0);
        }
    } else if block.mover.on_ground != 0 {
        set_ground_medium(world, player);
        let state = world.player_mut(player);
        if state.physics.vertical_velocity() < 0.0
            && state.collision.floor_flags().0 & SurfaceFlags::BOUNCY.0 == 0
        {
            state.physics.set_vertical_velocity(-1.0);
        }
    } else {
        block.set_medium(Medium::Air);
    }
}

/// The end of the update: the player back at its start when the block says so, the queries off,
/// the hit count, the frame's move, the contact copied into the block, the two flags cleared and
/// the actor the player stands on told.
fn finish_update<W: CollisionBounds>(world: &mut W, player: PlayerSlot, saved: &Vec3) {
    if world.player(player).collision.keep_position != 0 {
        world.player_mut(player).position.set(saved);
    }
    world.end_queries();
    let state = world.player_mut(player);
    let block = &mut state.collision;
    block.hit_count = if block.mover.stuck != 0 {
        u8::try_from(min_i32(i32::from(block.hit_count) + 1, 3)).unwrap_or(3)
    } else {
        0
    };
    let previous = state.position.previous();
    let position = state.position.get();
    vec3::subtract(&mut state.collision.displacement, &position, &previous);
    state.collision.keep_contact();
    for flag in COLLISION_FLAGS {
        state.flags.clear(flag);
    }
    if let Some(marker) = state.collision.mover.standing_on
        && state.is_stable()
    {
        world.notify_stood_on(marker, player);
    }
}

impl<W: AnimationEvaluator> Player<W> {
    /// The climbing mode's hold: the block's position is kept between the bottom and the top of the
    /// climb target, and the player turns to face the target's bottom unless it already does within
    /// a degree (`func_80095798`).
    #[doc(alias = "func_80095798")]
    pub fn hold_on_climb_target(&mut self) {
        let lowest = self.climb_target.bottom_y();
        let highest = self.climb_target.top_y();
        let height = &mut self.collision.position.y;
        if highest < *height {
            *height = highest;
        }
        if *height < lowest {
            *height = lowest;
        }
        let bottom = self.climb_target.bottom();
        let target = yaw_towards_point(&self.collision.position, &bottom).unwrap_or(0.0);
        if abs_f32(signed_angle_difference(target, self.yaw.get())) > CLIMB_YAW_TOLERANCE {
            self.yaw.set_ideal(target);
            self.yaw.apply_ideal();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::actors::player::Players;
    use crate::actors::player::test_world::TestWorld;
    use crate::world::spatial::TriangleHit;
    use bt_render::animation::{PoseBuffers, PoseHandle};

    /// A world with one player in slot 1 whose services answer from fields: the mover sets the
    /// state it is told to set, and the messages to the actor the player stands on are recorded.
    #[derive(Default)]
    struct Bounds {
        players: Players<Bounds>,
        map: u16,
        mover_stuck: u8,
        mover_standing_on: Option<MarkerId>,
        mover_contact: Option<TriangleHit>,
        told: Vec<(MarkerId, PlayerSlot)>,
    }

    impl PoseBuffers for Bounds {
        type Buffer = ();
        fn allocate_pose(&mut self) -> bt_render::animation::PoseHandle {
            unreachable!()
        }
        fn release_pose(&mut self, _: PoseHandle) {
            unreachable!()
        }
        fn pose_buffer(&mut self, _: PoseHandle) -> Self::Buffer {
            unreachable!()
        }
        fn reset_pose_to_identity(&mut self, _: Self::Buffer) {
            unreachable!()
        }
        fn blend_poses(&mut self, _: Self::Buffer, _: Self::Buffer, _: Self::Buffer, _: f32) {
            unreachable!()
        }
    }

    impl AnimationEvaluator for Bounds {
        type Asset = ();
        fn animation_asset(&mut self, _: i16) -> Self::Asset {
            unreachable!()
        }
        fn evaluate_animation(&mut self, _: Self::Asset, _: f32, _: bool, _: Self::Buffer) {
            unreachable!()
        }
    }

    impl PlayersState for Bounds {
        fn players(&self) -> &Players<Self> {
            &self.players
        }
        fn players_mut(&mut self) -> &mut Players<Self> {
            &mut self.players
        }
    }

    impl CollisionBounds for Bounds {
        fn player_may_move(&mut self, _: PlayerSlot) -> bool {
            true
        }
        fn section_value_at(&mut self, _: &Vec3) -> Option<f32> {
            None
        }
        fn begin_player_queries(&mut self, _: PlayerSlot) {}
        fn end_queries(&mut self) {}
        fn resolve_player_move(
            &mut self,
            player: PlayerSlot,
            _: &mut Vec3,
            _: &mut Vec3,
            _: &Vec3,
        ) {
            let (stuck, standing_on, contact) =
                (self.mover_stuck, self.mover_standing_on, self.mover_contact);
            let mover = &mut self.player_mut(player).collision.mover;
            mover.stuck = stuck;
            mover.standing_on = standing_on;
            mover.contact = contact;
        }
        fn refresh_player_tracker(&mut self, _: PlayerSlot, _: &Vec3) {}
        fn update_ledge_grab(&mut self, _: PlayerSlot) {}
        fn leave_hit_spline(&mut self, _: PlayerSlot) {}
        fn enter_hit_spline(&mut self, _: PlayerSlot, _: CollisionMode) {}
        fn update_hit_spline(&mut self, _: PlayerSlot) {}
        fn surface_kind_of(&mut self, _: SurfaceFlags) -> i32 {
            0
        }
        fn notify_stood_on(&mut self, marker: MarkerId, player: PlayerSlot) {
            self.told.push((marker, player));
        }
        fn current_map_id(&mut self) -> MapId {
            MapId(self.map)
        }
        fn sphere_touches(&mut self, _: &Vec3, _: f32, _: SurfaceFlags) -> bool {
            false
        }
    }

    const SLOT: PlayerSlot = PlayerSlot(1);

    fn bounds() -> Bounds {
        let mut world = Bounds::default();
        let mut player = Player::new(SLOT);
        player.control_mask.masks[0] = ControlMask::ALL;
        player.control_mask.count = 1;
        world.players.slots[SLOT.index()] = Some(Box::new(player));
        world
    }

    #[test]
    fn the_set_up_links_the_block_to_its_player_and_installs_the_hooks() {
        let mut world = bounds();
        let block = &mut world.player_mut(SLOT).collision;
        block.contact_is_copy = true;
        block.mover.hook_argument = -7;
        block.mover.lift = 3.0;
        block.target_radius = 4.0;
        reset_collision(&mut world, SLOT);
        let block = &world.player(SLOT).collision;
        assert_eq!(block.mover.ground_tracker, Some(GroundTrackerRef(SLOT)));
        assert_eq!(block.mover.hook_argument, 1);
        assert!(!block.contact_is_copy);
        assert!(block.mover.on_hit.is_some() && block.mover.refresh.is_some());
        assert_eq!(block.size(), (80.0, 35.0));
        assert_eq!(block.mode(), CollisionMode::SWEEP);
        assert!(!block.active());
    }

    #[test]
    fn the_update_copies_the_contact_and_tells_the_actor_the_player_stands_on() {
        let triangle = CollisionTriangle {
            vertices: [4, 5, 6],
            unknown_06: 1,
            flags: SurfaceFlags(0x20),
        };
        let mut world = bounds();
        world.mover_contact = Some(TriangleHit { index: 3, triangle });
        world.mover_standing_on = Some(MarkerId(5));
        let state = world.player_mut(SLOT);
        state.water.contact = 1;
        state.physics.set_vertical_velocity(-5.0);
        state.collision.contact_is_copy = true;
        state.collision.mode = CollisionMode::SWEEP;
        update_collision(&mut world, SLOT);
        let block = &world.player(SLOT).collision;
        assert!(block.contact_is_copy);
        assert_eq!(block.contact_copy, copy_triangle(&triangle));
        assert_eq!(world.told, vec![(MarkerId(5), SLOT)]);
        // Standing on nothing, or not stable: nobody is told, and a contact that is gone is gone.
        world.told.clear();
        world.mover_contact = None;
        world.player_mut(SLOT).water.contact = 0;
        update_collision(&mut world, SLOT);
        assert!(world.told.is_empty());
        assert!(!world.player(SLOT).collision.contact_is_copy);
    }

    #[test]
    fn the_climb_hold_turns_the_player_only_past_a_degree() {
        let mut state = Player::<Bounds>::new(SLOT);
        state.climb_target.bottom = Vec3::new(0.0, 0.0, 10.0);
        state.climb_target.top = Vec3::new(0.0, 50.0, 10.0);
        state.collision.position = Vec3::ZERO;
        state.yaw.angle = 1.0;
        state.yaw.ideal = 33.0;
        state.hold_on_climb_target();
        assert_eq!(
            (state.yaw.angle, state.yaw.ideal),
            (1.0, 33.0),
            "a degree off: not turned"
        );
        state.yaw.angle = 1.5;
        state.hold_on_climb_target();
        assert_eq!(
            (state.yaw.angle, state.yaw.ideal),
            (0.0, 0.0),
            "more than a degree: turned"
        );
    }

    #[test]
    fn the_contact_is_copied_into_the_block() {
        let triangle = CollisionTriangle {
            vertices: [1, 2, 3],
            unknown_06: -4,
            flags: SurfaceFlags(0x8000),
        };
        let mut block = PlayerCollision::<()>::default();
        block.keep_contact();
        assert!(!block.contact_is_copy);
        assert_eq!(block.contact_copy, CollisionTriangle::default());
        block.mover.contact = Some(TriangleHit { index: 9, triangle });
        block.keep_contact();
        assert!(block.contact_is_copy);
        assert_eq!(block.contact_copy, copy_triangle(&triangle));
        assert_eq!(block.contact_flags(), SurfaceFlags(0x8000));
    }

    #[test]
    fn the_hit_hook_stores_the_marker_in_the_player_of_its_argument() {
        let mut world = TestWorld::default();
        world.players.slots[3] = Some(Box::new(Player::new(PlayerSlot(3))));
        record_standing_on(&mut world, Some(MarkerId(4)), 3);
        assert_eq!(
            world.player(PlayerSlot(3)).collision.standing_on(),
            Some(MarkerId(4))
        );
        record_standing_on(&mut world, None, 3);
        assert_eq!(world.player(PlayerSlot(3)).collision.standing_on(), None);
    }

    #[test]
    fn the_refresh_hook_clears_the_marker_of_the_state_it_is_given() {
        let mut world = TestWorld::default();
        let mut state = MoverState::<TestWorld> {
            standing_on: Some(MarkerId(7)),
            ..MoverState::default()
        };
        clear_standing_on(&mut world, &mut state);
        assert_eq!(state.standing_on, None);
    }

    #[test]
    fn the_size_moves_toward_its_target_by_one_and_stops_there() {
        assert_eq!(approach(80.0, 35.0, 1.0), 36.0);
        assert_eq!(approach(80.0, 79.5, 1.0), 80.0);
        assert_eq!(approach(35.0, 80.0, 1.0), 79.0);
        assert_eq!(approach(35.0, 35.5, 1.0), 35.0);
        assert_eq!(approach(35.0, 35.0, 1.0), 35.0);
    }
}
