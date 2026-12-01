//! The common block of a player (`CommonState`), its tables and functions.
//!
//! This step (4c K0-a) ports the block's accessors: the getters [`CommonState::transformation`]
//! (`func_800A3274`), [`CommonState::hit_origin`] (`func_800A32C4`), [`CommonState::hit_kind`]
//! (`func_800A32EC`), [`CommonState::pushable`] (`func_800A3354`), [`CommonState::pushes_others`]
//! (`func_800A3360`), [`CommonState::casts_shadow`] (`func_800A336C`), [`CommonState::slip`]
//! (`func_800A3378`) and [`CommonState::first_person_by_interrupt`] (`func_800A3404`); the
//! setters [`CommonState::set_hit_origin`] (`func_800A34AC`), [`CommonState::set_hit_kind`]
//! (`func_800A34CC`), [`CommonState::set_throw_target`] (`func_800A3514`),
//! [`CommonState::set_wanted_transformation`] (`func_800A3538`),
//! [`CommonState::set_first_person_by_interrupt`] (`func_800A3544`),
//! [`CommonState::set_push_switches`] (`func_800A38F0`), [`CommonState::set_rejoined`]
//! (`func_800A3904`) and [`CommonState::set_boots_time`] (`func_800A391C`); and
//! [`CommonState::reset_slip`] (`func_800A380C`). The rest (wave 4c rest): the getters
//! (`func_800A3280`, `func_800A328C`, `func_800A32F8`, `func_800A3328`, `func_800A3394`,
//! `func_800A33A0`, `func_800A33CC`, `func_800A33F8`) and setters (`func_800A34A0`,
//! `func_800A34D8`, `func_800A34E4`, `func_800A34F0`, `func_800A3910`); the size functions
//! [`size_factor`], [`extent`], [`extent_box`], [`sphere_extent`] and [`height_above_water`]
//! with the tables [`CommonTables`] (the ROM tables are passed in, the port holds none of its
//! own); the hurt sound [`hurt_sound`]; the initialisation [`init_common`] and the frame's part
//! [`update_common`] with the slip's and the fall height's updates. What they ask of other groups
//! is [`CommonWorld`]. [`pair_together`] (`func_800A3304`) is here too, ahead of its step, because the
//! moves' conditions call it (no unit test: a `PartyWorld` mock has about seventy methods and the
//! stub macros are private to `actors::framework`; the oracle covers it).
//!
//! Equivalence decisions:
//!
//! * A byte setter stores the low byte of its `int` (O1, `as u8`); a getter hands the byte out as
//!   it is.
//! * The vector setters of the original (`func_800A34F0`, `func_800A3514`) and the float setter
//!   (`func_800A391C`) read their argument from the register of the second argument (\[D\]: the
//!   callers are K&R); the port takes it explicitly.
//! * [`CommonState::slip`] keeps the multiplication by the converted 1.5 (`1.5 as u32` is 1) that
//!   the original does (R-4.5a).

use crate::actors::framework::markers::MarkerId;
use crate::actors::player::abilities::egg_selection::EggOptions;
use crate::actors::player::party::PartyWorld;
use crate::actors::player::{
    AttackKind, InterruptId, MovementClass, PartyMode, Player, PlayerExtent, PlayerFlagId,
    PlayerSlot, PlayerStateTimerId, PlayersState, ShoesMode, StateClass, TransformationId,
};
use bt_core::math::float::truncate_to_u32;
use bt_core::math::scalar::{min_f32, remap_clamped};
use bt_core::math::vec3::{Vec3, clear};
use bt_core::time::FrameTime;
use bt_render::animation::AnimationEvaluator;
use std::cmp::Ordering;

/// The common block (+0xA0, 0x58 bytes; +0x51 to +0x53 and +0x56, +0x57 are padding \[O10\]).
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct CommonState {
    /// +0x00: where the last hit came from.
    pub hit_origin: Vec3,
    /// +0x0C: what the player talks to (`bs/talk`).
    pub talk_target: Vec3,
    /// +0x18: where a throw aims (the interface's `hand_over_to` stores it).
    pub throw_target: Vec3,
    /// +0x24: the wading boots' time, stored by the interrupt 0x1B.
    pub boots_time: f32,
    /// +0x28: the transformation the drone's transform state changes to \[O1: the byte as stored\].
    pub wanted_transformation: u8,
    pub transformation: TransformationId, // +0x29
    /// +0x2A: the first person's character \[O1: 4d's index\].
    pub first_person_character: u8,
    /// +0x2B: the kind of the last hit \[O1: the bounce and the spin test 3\].
    pub hit_kind: u8,
    /// +0x2C: where the player was last stable.
    pub last_stable_position: Vec3,
    /// +0x38: how far the slip on a slope has built up, 0 to 1 (4c-4's `slip`, Q-4c4-13).
    pub slip: f32,
    /// +0x3C: the player casts its shadow (0 while riding or in the first person) \[O1\].
    pub casts_shadow: u8,
    /// +0x3D: holds the slip for one update (no caller stores it; the update clears it) \[O1\].
    pub slip_hold: u8,
    /// +0x3E: the pair joined again (the init, the rejoin interrupt and the torpedo store 1;
    /// nothing reads it) \[O1\].
    pub rejoined: u8,
    /// +0x3F: the first person was entered by the hit reaction or by the first-person state
    /// itself (P) \[O1\].
    pub first_person_by_interrupt: u8,
    /// +0x40: the time until the next hurt sound may play.
    pub hurt_sound_cooldown: f32,
    /// +0x44: the actor id of the jiggy the player dances with.
    pub dance_jiggy: i32,
    /// +0x48: the height a fall started at; +0x4C: the height of the last update.
    pub fall_start_height: f32,
    pub last_height: f32,
    pub footing: Footing, // +0x50
    /// +0x54: others may push the player; +0x55: the player pushes others (group 1's
    /// `ParkedMember::pushable`, `pushes_others`) \[O1\].
    pub pushable: u8,
    pub pushes_others: u8,
}

/// Whether the player was last on the ground or in the air (the byte +0x50) [O2: closed; the
/// init stores 0, the update 1 or 2].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum Footing {
    #[default]
    Unknown = 0,
    Supported = 1,
    Airborne = 2,
}

/// Whether Banjo and Kazooie are together: the party's mode is 1. The player is not used.
#[doc(alias = "func_800A3304")]
pub fn pair_together<W: PartyWorld>(world: &mut W) -> bool {
    world.party_mode() == PartyMode::TOGETHER
}

/// A row of the extent table (`D_80119340`, 12 bytes): the cylinder others push a player of the
/// transformation out of.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ExtentRow {
    pub radius: f32,
    pub centre_y: f32,
    pub height: f32,
}

/// A row of the body table (`D_80119430`, 8 bytes): the sphere a player of the transformation is
/// pushed out of other spheres by, its radius and the lift of its centre (4b's sphere push-out).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BodyRow {
    pub radius: f32,
    pub lift: f32,
}

/// The ROM tables of the common block (T3), read at run time (D-11): 20 extent rows, 20 body rows
/// and 20 size factors (the table `D_801194D0` has 16; the original reads the four words after
/// its end for the transformations 0x10 to 0x13, and so does the port, P1-24).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CommonTables {
    pub extents: Vec<ExtentRow>,
    pub bodies: Vec<BodyRow>,
    pub size_factors: Vec<f32>,
}

/// What the common block's functions ask of other groups. One method per callee of the original
/// that is not a block or a pure function of the port (R-player): the cheat, the snowball's and
/// the first person's size (4d), the movement class and the attack (group 2's and 6's
/// `PlayerWorld`), the interrupt and the sound of a hit (the state table's and the dialog's
/// services). The concrete world forwards each to its owner's item.
pub trait CommonWorld: PlayersState {
    /// `func_800D8FF8` and `func_800D9078`. The frame's time (the delta and the timers' step).
    fn step_time(&self) -> &FrameTime;
    /// `func_800D3E40(7)`. Whether the cheat 7 (the size cheat) is on.
    fn size_cheat_on(&mut self) -> bool;
    /// `_basnowball_entrypoint_4`. The snowball's size factor.
    fn snowball_scale(&mut self) -> f32;
    /// `_bsfirstp_entrypoint_6`. The first person's own extent: it overwrites the row's values
    /// (the original's K&R call passes the player and the three results through).
    fn first_person_extent(&mut self, player: PlayerSlot, extent: &mut PlayerExtent);
    /// `func_800F3ED0`. How the player moves.
    fn movement_class(&mut self, player: PlayerSlot) -> MovementClass;
    /// `func_8008EF3C(player, 0)`. The player's attack without a target.
    fn attack_on(&mut self, player: PlayerSlot, target: Option<MarkerId>) -> AttackKind;
    /// `func_8009E7C8(player, 0x1F)`. Sends the interrupt 0x1F to the player's state.
    fn send_interrupt(&mut self, player: PlayerSlot, interrupt: InterruptId);
    /// `func_800C05B8(sound, 2, position, 0, 0, 0, 0)`. Starts a sound at a position; the word it
    /// returns.
    fn start_hurt_sound(&mut self, sound: i32, position: &Vec3) -> i32;
}

/// The id of a transformation as an index into the 20-row tables.
///
/// # Panics
/// "common: the transformation has no table row" for an id of 20 or more, where the original
/// reads past the tables.
fn row_index(id: TransformationId) -> usize {
    let index = usize::from(id.0);
    assert!(index < 20, "common: the transformation has no table row");
    index
}

/// The size factor of the player (`func_800A3048`): 1 unless the size cheat is on, 1.2 with the
/// claw clamber boots, else the transformation's entry of the table.
///
/// # Panics
/// As `row_index`, for a transformation past the table's 20 values.
#[doc(alias = "func_800A3048")]
pub fn size_factor<W: CommonWorld>(
    world: &mut W,
    player: PlayerSlot,
    tables: &CommonTables,
) -> f32 {
    if !world.size_cheat_on() {
        return 1.0;
    }
    if world.player(player).shoes.mode() == ShoesMode::CLAW_CLAMBER_BOOTS {
        return 1.2;
    }
    tables.size_factors[row_index(world.player(player).common.transformation())]
}

/// The cylinder others push the player out of (`func_800A3148`): the transformation's row; the
/// snowball scales all three, the first person asks its own state.
///
/// # Panics
/// As `row_index`.
#[doc(alias = "func_800A3148")]
#[doc(alias = "func_800F551C")]
pub fn extent<W: CommonWorld>(
    world: &mut W,
    player: PlayerSlot,
    tables: &CommonTables,
) -> PlayerExtent {
    let id = world.player(player).common.transformation();
    let row = tables.extents[row_index(id)];
    let mut extent = PlayerExtent {
        radius: row.radius,
        centre_y: row.centre_y,
        height: row.height,
    };
    if id == TransformationId::SNOWBALL {
        let scale = world.snowball_scale();
        extent.radius *= scale;
        extent.centre_y *= scale;
        extent.height *= scale;
    } else if id == TransformationId::FIRST_PERSON {
        world.first_person_extent(player, &mut extent);
    }
    extent
}

/// The box of the cylinder as two corners relative to the player (`func_800A30B4`).
#[doc(alias = "func_800A30B4")]
pub fn extent_box<W: CommonWorld>(
    world: &mut W,
    player: PlayerSlot,
    tables: &CommonTables,
) -> (Vec3, Vec3) {
    let extent = extent(world, player, tables);
    let half = extent.height * 0.5;
    (
        Vec3::new(-extent.radius, extent.centre_y - half, -extent.radius),
        Vec3::new(extent.radius, extent.centre_y + half, extent.radius),
    )
}

/// The sphere of the player (`func_800A3200`): the radius and the lift of its centre, scaled by
/// the snowball.
///
/// # Panics
/// As `row_index`.
#[doc(alias = "func_800A3200")]
pub fn sphere_extent<W: CommonWorld>(
    world: &mut W,
    player: PlayerSlot,
    tables: &CommonTables,
) -> (f32, f32) {
    let id = world.player(player).common.transformation();
    let row = tables.bodies[row_index(id)];
    let (mut radius, mut lift) = (row.radius, row.lift);
    if id == TransformationId::SNOWBALL {
        let scale = world.snowball_scale();
        radius *= scale;
        lift *= scale;
    }
    (radius, lift)
}

/// How far the height a fall started at is above the water (`func_800A3298`).
#[doc(alias = "func_800A3298")]
pub fn height_above_water<W: PlayersState>(world: &W, player: PlayerSlot) -> f32 {
    let player = world.player(player);
    player.common.fall_start_height - player.collision.water_height()
}

/// The movement class of a player that is flying (`func_800A355C`'s test of 0xA) and of one that
/// climbs (5).
const FLYING_CLASS: MovementClass = MovementClass::FLYING;
const CLIMBING_CLASS: MovementClass = MovementClass::CLIMBING;
/// The attack the flying player is not in for its footing to be supported.
const FLYING_HIT: AttackKind = AttackKind(3);

/// Keeps the height the fall started at (`func_800A355C`): the footing is supported when the
/// player is stable, in water, flying without the attack 3 or climbing, else airborne; the
/// heights move unless the player is still falling (the footing airborne and the height not
/// above the last one: the test is a negated `<=`, so a NaN moves them).
#[doc(alias = "func_800A355C")]
fn update_fall_height<W: CommonWorld>(world: &mut W, player: PlayerSlot) {
    let height = world.player(player).position.y();
    let class = world.movement_class(player);
    let state = world.player(player);
    let supported = state.is_stable()
        || state.in_water() != 0
        || (class == FLYING_CLASS && world.attack_on(player, None) != FLYING_HIT)
        || class == CLIMBING_CLASS;
    let common = &mut world.player_mut(player).common;
    common.set_footing(if supported {
        Footing::Supported
    } else {
        Footing::Airborne
    });
    if common.footing != Footing::Airborne
        || !matches!(
            height.partial_cmp(&common.last_height),
            Some(Ordering::Less | Ordering::Equal)
        )
    {
        common.fall_start_height = common.last_height;
        common.last_height = height;
    }
}

/// The floor flags of the two slippery kinds (0x10 and 0x40, together 0x50).
const SLIPPERY: u32 = 0x50;
const SLIPPERY_ICE: u32 = 0x10;
const SLIPPERY_SAND: u32 = 0x40;
const ICE_TIMER: PlayerStateTimerId = PlayerStateTimerId(5);
const SAND_TIMER: PlayerStateTimerId = PlayerStateTimerId(6);

/// The slip of a player whose slip is held: 1 above a slope of 35 degrees, else 0.
fn held_slip(slope: f32) -> f32 {
    if slope > 35.0 { 1.0 } else { 0.0 }
}

/// The slip grown by a frame on a slippery floor: with the frame's time and a factor from 0.6 at
/// a slope of 20 degrees to 1.3 at 60, at most 1.
fn grown_slip(slip: f32, delta: f32, slope: f32) -> f32 {
    let factor = remap_clamped(slope, 20.0, 60.0, 0.6, 1.3);
    min_f32(slip + delta * factor, 1.0)
}

/// Builds up the slip on a slope (`func_800A3644`): while held, `held_slip`; otherwise it grows
/// on a slippery floor out of water (the contact's flags count when the player is not stable and
/// the floor is not slippery), else 0, and at 1 the state timer of the floor's kind starts with
/// 0.18. The hold ends.
#[doc(alias = "func_800A3644")]
fn update_slip<W: CommonWorld>(world: &mut W, player: PlayerSlot) {
    let delta = world.step_time().delta();
    let state = world.player(player);
    let slope = state.collision.floor_slope();
    let mut floor = state.collision.floor_flags().0;
    if state.common.slip_hold != 0 {
        let common = &mut world.player_mut(player).common;
        common.slip = held_slip(slope);
    } else {
        if state.collision.stable() == 0 && floor & SLIPPERY == 0 {
            let second = state.collision.contact_flags().0;
            if state.collision.contact() != 0 && second & SLIPPERY != 0 {
                floor = second;
            }
        }
        let in_water = state.in_water() != 0;
        let state = world.player_mut(player);
        if floor & SLIPPERY != 0 && !in_water {
            state.common.slip = grown_slip(state.common.slip, delta, slope);
        } else {
            state.common.slip = 0.0;
        }
        if state.common.slip == 1.0 {
            if floor & SLIPPERY_ICE != 0 {
                state.state_timers.set(ICE_TIMER, 0.18);
            } else if floor & SLIPPERY_SAND != 0 {
                state.state_timers.set(SAND_TIMER, 0.18);
            }
        }
    }
    world.player_mut(player).common.slip_hold = 0;
}

/// Sets the common block of a new player (`func_800A3820`), in the original's order: the two
/// vectors cleared, the position as the last stable one, no hold, the slip 0 and then its
/// literal, the shadow on, no hurt cooldown, the footing unknown, the heights the position's,
/// the transformation 0 and then the hand-over's, the push switches and the rejoin on.
#[doc(alias = "func_800A3820")]
pub fn init_common<W: PlayersState>(world: &mut W, player: PlayerSlot) {
    let starting = i32::from(world.players().handover.transformation().0);
    let state = world.player_mut(player);
    clear(&mut state.common.hit_origin);
    clear(&mut state.common.talk_target);
    state.common.last_stable_position = state.position.get();
    state.common.slip_hold = 0;
    state.common.slip = 0.0;
    state.common.reset_slip();
    state.common.casts_shadow = 1;
    state.common.hurt_sound_cooldown = 0.0;
    state.common.footing = Footing::Unknown;
    let height = state.position.y();
    state.common.fall_start_height = height;
    state.common.last_height = height;
    state.common.transformation = TransformationId(0);
    state.set_transformation(starting);
    state.common.pushable = 1;
    state.common.pushes_others = 1;
    state.common.rejoined = 1;
}

/// Plays a hurt sound at the player's position (`func_800A392C`); the word the sound's start
/// returns.
fn play_hurt_sound<W: CommonWorld>(world: &mut W, player: PlayerSlot, sound: i32) -> i32 {
    let position = world.player(player).position.get();
    world.start_hurt_sound(sound, &position)
}

/// The hurt sound (`func_800A3970`): nothing while the cooldown runs; else the cooldown starts
/// with 10, the clockwork Kazooie (0x11) gets the interrupt 0x1F, and the sound (the argument, or
/// the transformation's own: Banjo 0x1212, Mumbo 0x1213, 0xD 0x1214, 0x11 0x1216, any other
/// 0x1217) is played. True when the sound's start returned something other than 0 (the only
/// reader tests that).
#[doc(alias = "func_800A3970")]
#[doc(alias = "func_800A392C")]
pub fn hurt_sound<W: CommonWorld>(world: &mut W, player: PlayerSlot, sound: i32) -> bool {
    if world.player(player).common.hurt_sound_cooldown != 0.0 {
        return false;
    }
    world.player_mut(player).common.hurt_sound_cooldown = 10.0;
    let transformation = world.player(player).common.transformation();
    if transformation.0 == 0x11 {
        world.send_interrupt(player, InterruptId(0x1F));
    }
    let sound = if sound != 0 {
        sound
    } else {
        match world.player(player).common.transformation().0 {
            10 => 0x1212,
            11 => 0x1213,
            13 => 0x1214,
            17 => 0x1216,
            _ => 0x1217,
        }
    };
    play_hurt_sound(world, player, sound) != 0
}

/// The common block's part of a frame (`func_800A3A80`): the hurt cooldown counts down, a stable
/// player's position is kept, flags 5 and 0x12 are cleared when stable, in a state of the climbing class or in water, then
/// the slip and the fall height update, and on a floor of the material 0x600 the step's scale
/// is 0.75.
#[doc(alias = "func_800A3A80")]
pub fn update_common<W: CommonWorld>(world: &mut W, player: PlayerSlot) {
    let frame = *world.step_time();
    let common = &mut world.player_mut(player).common;
    if common.hurt_sound_cooldown != 0.0 {
        frame.step_timer(&mut common.hurt_sound_cooldown);
    }
    let state = world.player(player);
    if state.is_stable() {
        let position = state.position.get();
        world.player_mut(player).common.last_stable_position = position;
    }
    let table = &world.players().state_table;
    let state = world.player(player);
    if state.is_stable() || state.state.current_is(table, StateClass::CLIMB) {
        let flags = &mut world.player_mut(player).flags;
        flags.clear(PlayerFlagId(5));
        flags.clear(PlayerFlagId(0x12));
    }
    if world.player(player).in_water() != 0 {
        let flags = &mut world.player_mut(player).flags;
        flags.clear(PlayerFlagId(5));
        flags.clear(PlayerFlagId(0x12));
    }
    update_slip(world, player);
    update_fall_height(world, player);
    if world.player(player).collision.floor_material_is(0x600) {
        world.player_mut(player).physics.set_scale(0.75);
    }
}

impl<W: AnimationEvaluator> Player<W> {
    /// Makes the player a transformation (`func_800A3410`; the byte takes the low byte of the id
    /// \[O1\]). Leaving Banjo (0xA) clears the egg selection's "no cycle" option and the
    /// appearance's "Banjo alone" switch; entering Banjo sets both; Banjo to Banjo clears and
    /// sets again (the same end state).
    #[doc(alias = "func_800A3410")]
    pub fn set_transformation(&mut self, id: i32) {
        let banjo = |player: &mut Self, on: bool| {
            player.egg_selection.set_option(EggOptions::NO_CYCLE, on);
            player.appearance.set_banjo_alone(i32::from(on));
        };
        if self.common.transformation() == TransformationId::BANJO {
            banjo(self, false);
        }
        self.common.transformation = TransformationId(id as u8);
        if self.common.transformation() == TransformationId::BANJO {
            banjo(self, true);
        }
    }
}

impl CommonState {
    /// What the player is at the moment.
    #[doc(alias = "func_800A3274")]
    #[doc(alias = "func_800F5410")]
    pub fn transformation(&self) -> TransformationId {
        self.transformation
    }

    /// Where the last hit came from.
    #[doc(alias = "func_800A32C4")]
    pub fn hit_origin(&self) -> Vec3 {
        self.hit_origin
    }

    /// The kind of the last hit.
    #[doc(alias = "func_800A32EC")]
    pub fn hit_kind(&self) -> u8 {
        self.hit_kind
    }

    /// Whether others may push the player.
    #[doc(alias = "func_800A3354")]
    #[doc(alias = "func_800F58F8")]
    pub fn pushable(&self) -> u8 {
        self.pushable
    }

    /// Whether the player pushes others.
    #[doc(alias = "func_800A3360")]
    #[doc(alias = "func_800F5924")]
    pub fn pushes_others(&self) -> u8 {
        self.pushes_others
    }

    /// Whether the player casts its shadow.
    #[doc(alias = "func_800A336C")]
    #[doc(alias = "func_800F6E80")]
    pub fn casts_shadow(&self) -> u8 {
        self.casts_shadow
    }

    /// How far the slip on a slope has built up: the field times the original's `(unsigned) 1.5`,
    /// which is 1.
    #[doc(alias = "func_800A3378")]
    pub fn slip(&self) -> f32 {
        self.slip * truncate_to_u32(1.5) as f32
    }

    /// Whether the first person was entered by the hit reaction or by its own state.
    #[doc(alias = "func_800A3404")]
    pub fn first_person_by_interrupt(&self) -> u8 {
        self.first_person_by_interrupt
    }

    /// Sets where the last hit came from.
    #[doc(alias = "func_800A34AC")]
    pub fn set_hit_origin(&mut self, origin: &Vec3) {
        self.hit_origin = *origin;
    }

    /// Sets the kind of the last hit (the low byte).
    #[doc(alias = "func_800A34CC")]
    pub fn set_hit_kind(&mut self, value: i32) {
        self.hit_kind = value as u8;
    }

    /// Sets where a throw aims.
    #[doc(alias = "func_800A3514")]
    #[doc(alias = "func_800F83B8")]
    pub fn set_throw_target(&mut self, target: &Vec3) {
        self.throw_target = *target;
    }

    /// Sets the transformation the drone's transform state changes to (the low byte).
    #[doc(alias = "func_800A3538")]
    pub fn set_wanted_transformation(&mut self, value: i32) {
        self.wanted_transformation = value as u8;
    }

    /// Sets whether the first person was entered by an interrupt (the low byte).
    #[doc(alias = "func_800A3544")]
    pub fn set_first_person_by_interrupt(&mut self, value: i32) {
        self.first_person_by_interrupt = value as u8;
    }

    /// Resets the slip to its start value.
    #[doc(alias = "func_800A380C")]
    pub fn reset_slip(&mut self) {
        self.slip = 0.98;
    }

    /// Sets whether others may push the player and whether it pushes others.
    #[doc(alias = "func_800A38F0")]
    #[doc(alias = "func_800F8268")]
    pub fn set_push_switches(&mut self, pushable: u8, pushes_others: u8) {
        self.pushable = pushable;
        self.pushes_others = pushes_others;
    }

    /// Sets whether the pair joined again.
    #[doc(alias = "func_800A3904")]
    pub fn set_rejoined(&mut self, value: u8) {
        self.rejoined = value;
    }

    /// Sets the wading boots' time.
    #[doc(alias = "func_800A391C")]
    pub fn set_boots_time(&mut self, time: f32) {
        self.boots_time = time;
    }

    /// The first person's character (4d's index).
    #[doc(alias = "func_800A3280")]
    pub fn first_person_character(&self) -> u8 {
        self.first_person_character
    }

    /// The height a fall started at.
    #[doc(alias = "func_800A328C")]
    pub fn fall_start_height(&self) -> f32 {
        self.fall_start_height
    }

    /// The actor id of the jiggy the player dances with.
    #[doc(alias = "func_800A32F8")]
    pub fn dance_jiggy(&self) -> i32 {
        self.dance_jiggy
    }

    /// Where the player was last stable (the original copies it into the caller's buffer).
    #[doc(alias = "func_800A3328")]
    pub fn last_stable_position(&self) -> Vec3 {
        self.last_stable_position
    }

    /// The wading boots' time.
    #[doc(alias = "func_800A3394")]
    pub fn boots_time(&self) -> f32 {
        self.boots_time
    }

    /// What the player talks to (the original copies it into the caller's buffer).
    #[doc(alias = "func_800A33A0")]
    pub fn talk_target(&self) -> Vec3 {
        self.talk_target
    }

    /// Where a throw aims (the original copies it into the caller's buffer).
    #[doc(alias = "func_800A33CC")]
    #[doc(alias = "func_800F5D44")]
    pub fn throw_target(&self) -> Vec3 {
        self.throw_target
    }

    /// The transformation the drone's transform state changes to.
    #[doc(alias = "func_800A33F8")]
    pub fn wanted_transformation(&self) -> u8 {
        self.wanted_transformation
    }

    /// Sets the first person's character (the low byte of the `int`).
    #[doc(alias = "func_800A34A0")]
    pub fn set_first_person_character(&mut self, value: i32) {
        self.first_person_character = value as u8;
    }

    /// Sets the jiggy the player dances with.
    #[doc(alias = "func_800A34D8")]
    pub fn set_dance_jiggy(&mut self, actor: i32) {
        self.dance_jiggy = actor;
    }

    /// Sets whether the player casts its shadow (the low byte of the `int`).
    #[doc(alias = "func_800A34E4")]
    pub fn set_casts_shadow(&mut self, value: i32) {
        self.casts_shadow = value as u8;
    }

    /// Sets what the player talks to (the original takes the vector from the register of its
    /// second argument, \[D\]).
    #[doc(alias = "func_800A34F0")]
    pub fn set_talk_target(&mut self, target: &Vec3) {
        self.talk_target = *target;
    }

    /// Sets the footing (`func_800A3550`; the frame's update is the only caller).
    #[doc(alias = "func_800A3550")]
    fn set_footing(&mut self, footing: Footing) {
        self.footing = footing;
    }

    /// Sets whether the slip is held (the low byte of the `int`).
    #[doc(alias = "func_800A3910")]
    pub fn set_slip_hold(&mut self, value: i32) {
        self.slip_hold = value as u8;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn common() -> CommonState {
        CommonState {
            hit_origin: Vec3::new(1.0, 2.0, 3.0),
            talk_target: Vec3::ZERO,
            throw_target: Vec3::ZERO,
            boots_time: 0.0,
            wanted_transformation: 0,
            transformation: TransformationId::BANJO,
            first_person_character: 0,
            hit_kind: 0,
            last_stable_position: Vec3::ZERO,
            slip: 0.5,
            casts_shadow: 1,
            slip_hold: 0,
            rejoined: 0,
            first_person_by_interrupt: 0,
            hurt_sound_cooldown: 0.0,
            dance_jiggy: 0,
            fall_start_height: 0.0,
            last_height: 0.0,
            footing: Footing::Unknown,
            pushable: 1,
            pushes_others: 1,
        }
    }

    #[test]
    fn the_byte_setters_store_the_low_byte() {
        let mut common = common();
        common.set_hit_kind(0x1_03);
        common.set_wanted_transformation(-1);
        common.set_first_person_by_interrupt(0x100);
        assert_eq!(common.hit_kind(), 3);
        assert_eq!(common.wanted_transformation, 0xFF);
        assert_eq!(common.first_person_by_interrupt(), 0);
    }

    #[test]
    fn the_vectors_and_the_float_are_stored_as_given() {
        let mut common = common();
        assert_eq!(common.hit_origin(), Vec3::new(1.0, 2.0, 3.0));
        common.set_hit_origin(&Vec3::new(4.0, 5.0, 6.0));
        common.set_throw_target(&Vec3::new(7.0, 8.0, 9.0));
        common.set_boots_time(2.5);
        assert_eq!(common.hit_origin(), Vec3::new(4.0, 5.0, 6.0));
        assert_eq!(common.throw_target, Vec3::new(7.0, 8.0, 9.0));
        assert_eq!(common.boots_time, 2.5);
    }

    #[test]
    fn the_slip_resets_to_its_literal_and_reads_back_unchanged() {
        let mut common = common();
        assert_eq!(common.slip(), 0.5);
        common.reset_slip();
        assert_eq!(common.slip(), 0.98);
    }

    #[test]
    fn the_rest_of_the_setters_store_as_the_original_does() {
        let mut common = common();
        common.set_first_person_character(0x1_07);
        common.set_dance_jiggy(0x1_00);
        common.set_casts_shadow(-1);
        common.set_talk_target(&Vec3::new(1.0, 2.0, 3.0));
        common.set_slip_hold(0x1_02);
        assert_eq!(common.first_person_character(), 7);
        assert_eq!(common.dance_jiggy(), 0x1_00);
        assert_eq!(common.casts_shadow(), 0xFF);
        assert_eq!(common.talk_target(), Vec3::new(1.0, 2.0, 3.0));
        assert_eq!(common.slip_hold, 2);
    }

    #[test]
    fn the_rest_of_the_getters_hand_the_fields_out() {
        let mut common = common();
        common.fall_start_height = -3.5;
        common.last_stable_position = Vec3::new(4.0, 5.0, 6.0);
        common.boots_time = 1.25;
        common.throw_target = Vec3::new(7.0, 8.0, 9.0);
        common.wanted_transformation = 0xA;
        assert_eq!(common.fall_start_height(), -3.5);
        assert_eq!(common.last_stable_position(), Vec3::new(4.0, 5.0, 6.0));
        assert_eq!(common.boots_time(), 1.25);
        assert_eq!(common.throw_target(), Vec3::new(7.0, 8.0, 9.0));
        assert_eq!(common.wanted_transformation(), 0xA);
    }

    #[test]
    fn a_held_slip_is_one_above_a_slope_of_35() {
        assert_eq!(held_slip(35.0), 0.0);
        assert_eq!(held_slip(35.000_004), 1.0);
        assert_eq!(held_slip(0.0), 0.0);
        assert_eq!(held_slip(90.0), 1.0);
    }

    #[test]
    fn the_slip_grows_by_the_delta_times_a_factor_of_the_slope() {
        // The factor is 0.6 up to a slope of 20 and 1.3 from 60.
        assert_eq!(grown_slip(0.0, 0.1, 20.0), 0.1 * 0.6);
        assert_eq!(grown_slip(0.0, 0.1, 60.0), 0.1 * 1.3);
        assert_eq!(grown_slip(0.0, 0.1, 0.0), 0.1 * 0.6);
        assert_eq!(grown_slip(0.0, 0.1, 90.0), 0.1 * 1.3);
        assert_eq!(grown_slip(0.5, 0.1, 40.0), 0.5 + 0.1 * 0.95);
        // It stops at 1.
        assert_eq!(grown_slip(0.99, 0.1, 40.0), 1.0);
        assert_eq!(grown_slip(1.0, 0.0, 40.0), 1.0);
    }

    #[test]
    fn the_tables_have_a_row_for_each_of_the_twenty_transformations() {
        assert_eq!(row_index(TransformationId(0)), 0);
        assert_eq!(row_index(TransformationId(19)), 19);
    }

    #[test]
    #[should_panic(expected = "common: the transformation has no table row")]
    fn a_transformation_past_the_tables_has_no_row() {
        row_index(TransformationId(20));
    }

    #[test]
    fn the_switches_and_the_rejoin_byte_are_plain_bytes() {
        let mut common = common();
        common.set_push_switches(0, 7);
        common.set_rejoined(9);
        assert_eq!((common.pushable(), common.pushes_others()), (0, 7));
        assert_eq!(common.rejoined, 9);
        assert_eq!(common.casts_shadow(), 1);
        assert_eq!(common.transformation(), TransformationId::BANJO);
    }
}
