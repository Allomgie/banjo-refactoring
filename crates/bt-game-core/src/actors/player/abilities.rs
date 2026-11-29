//! Attacks, carrying and egg ammunition.
//!
//! Nothing is ported here yet. The TUs this module receives are listed under
//! `bt_game::actors::player::abilities` in `docs/TU_MAP.md` and `docs/TU_MAP_OVERLAYS.md`.

pub mod ammo;
pub mod carry;
pub mod deathmatch_ammo;
pub mod egg_selection;
pub mod eggs;
pub mod first_person;
pub mod flamethrower;
pub mod shoes;
pub mod talon_torpedo;
pub mod taxi_pack;

use crate::actors::framework::array::ActorIndex;
use crate::actors::framework::markers::MarkerId;
use crate::actors::framework::world::ActorWorld;
use crate::actors::player::AttackKind;
use crate::actors::player::EggKind;
use crate::actors::player::FirstPersonMode;
use crate::actors::player::PlayerSlot;
use crate::actors::player::PlayerStateId;
use crate::actors::player::PlayersState;
use crate::actors::player::ShoesMode;
use crate::subsystems::collision::area::AreaFilter;
use crate::subsystems::collision::{Asker, CollisionQuerier, CollisionWorld};
use bt_core::math::vec3::Vec3;

/// The scratch block of the taxi pack's flight (`D_80136BC0`, 0x28 bytes;
/// one flight at a time). T3 of 4c-6's plan (`taxi_pack.md`).
///
/// Declared by wave 4a's step K0-D (4a's `BodyState` holds the block,
/// Q-4c6-22, P4-01) and completed by 4c-6's `abilities::taxi_pack`: the
/// burst's cursor is a signed halfword (`func_801078DC` reads an `s16 *`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TaxiFlight {
    /// Where the flight started (+0x00).
    pub start: bt_core::math::vec3::Vec3,
    /// Where it goes (+0x0C).
    pub target: bt_core::math::vec3::Vec3,
    /// The passenger's scale before the flight (+0x18).
    pub saved_scale: f32,
    /// The flight's timer (+0x1C).
    pub timer: f32,
    /// The next volume of the fade-in burst (+0x20; `func_801078DC`'s `s16 *`).
    pub burst_cursor: i16,
}

/// U1 T1. +0x18 (1 byte). Read by `attack_on` only.
#[derive(Default)]
pub struct AttackState {
    pub active: u8,
}

/// F13. `player::abilities`.
pub trait AbilitiesWorld {
    /// `func_8008F4F0`, `func_800F52E4`. The attack if it is one of the two that hit by touch and its flag is set; else none.
    fn touch_attack(&mut self, player: PlayerSlot) -> AttackKind;
    /// `func_8008ED88`. The interrupt 0x66's work: makes the player walk to an actor as a drone.
    fn walk_to_actor(&mut self, player: PlayerSlot, point: &Vec3, actor: MarkerId);
    /// `func_8008F568`. Hands the carried item to a receiver if it is the item asked for.
    fn hand_item(&mut self, player: PlayerSlot, item: i32, receiver: MarkerId) -> bool;
    /// `func_8008F6B8`, `func_8008F7B4`. Two different things done with the carried item (4c-6's F11, F12; P2-74).
    fn hold_item(&mut self, player: PlayerSlot, item: i32);
    fn use_held_item(&mut self, player: PlayerSlot, item: i32);
    /// `_bahold_entrypoint_4`. Lets go of what the player carries.
    fn release_held(&mut self, player: PlayerSlot);
    /// `func_80094574`. Selects an egg kind if the player has it, else the first it has.
    fn select_egg(&mut self, player: PlayerSlot, wanted: EggKind);
    /// `func_80094430`. Starts (a time) or ends (0) the unlimited eggs.
    fn set_unlimited_eggs(&mut self, player: PlayerSlot, time: f32);
    /// `_bashoes_entrypoint_6`. Changes the shoes' mode: the old mode's end, the new one's start and its hooks.
    fn set_shoes(&mut self, player: PlayerSlot, mode: ShoesMode);
    /// `_bafpctrl_entrypoint_14`, `_bafpctrl_entrypoint_16`, `_bafpctrl_entrypoint_17`, `_bafpctrl_entrypoint_19`. Sets the first person's mode; the three others are group 6's guarded forms.
    fn set_first_person(&mut self, player: PlayerSlot, mode: FirstPersonMode);
    /// `_bafpctrl_entrypoint_13`. Allows or forbids the first person and refreshes the egg cursor.
    fn allow_first_person(&mut self, player: PlayerSlot, allowed: i32);
    /// `_baeggfire_entrypoint_3`. Where a shot starts and where it goes, from the cursor through the view.
    fn shot_ray(&mut self, player: PlayerSlot) -> (Vec3, Vec3);
    /// `_badeathmatch_entrypoint_5`. Changes a deathmatch player's count of an egg kind; 1 for a kind without a limit. \[D\]
    fn change_ammo(&mut self, player: PlayerSlot, egg: EggKind, delta: i32) -> i16;
    /// `_suinv_entrypoint_0`. Spends an amount of an item for a state machine of a kind: the success state, or the "not enough" jingle and the failure state.
    fn spend_item(&mut self, state: &mut i32, failure: i32, success: i32, item: i32, amount: i32);
    /// `_suegg_entrypoint_7`. The player an egg belongs to.
    fn egg_owner(&mut self, egg: MarkerId) -> PlayerSlot;
    /// `_suegg_entrypoint_6`. An egg's position before its last step (the position less the last step's move), its kind, and its owner (the halfword). \[D\] (P2-161)
    fn egg_impact(&mut self, egg: MarkerId) -> (Vec3, EggKind, i16);
    /// `_sueggmisc_entrypoint_0`. Whether a marker is an egg (or an actor of an egg's own id).
    fn is_egg(&mut self, marker: MarkerId) -> bool;
    /// `_gcegg_entrypoint_7`. 1 outside a multiplayer game, else the egg kind's byte of the egg table.
    fn egg_hit_kind(&mut self, egg: EggKind) -> u8;
    /// `_subaddietaxi_entrypoint_4`, `_subaddietaxi_entrypoint_3`. The taxi pack at a map's start (its passengers of this map are put back) and end (nothing).
    fn init_taxi_pack(&mut self);
    fn free_taxi_pack(&mut self);
}

/// The beak buster's state (`BBUSTER`, 0xF; not among the state constants yet).
const BEAK_BUSTER_STATE: PlayerStateId = PlayerStateId(0xF);

/// The filter of the player's area hits (`func_8008EE1C`; 4b's [`AreaFilter`]): the beak buster
/// (state 0xF) lets an actor through when its behaviour bit 19 is clear, the beak barge (0x13) when
/// the lowest bit of the halfword at +0x74 (bit 16 of the behaviour word: the halfword is the
/// word's high half) is clear, any other state lets all through. The caller's word is the player's
/// slot.
///
/// [`AreaFilter`]: crate::subsystems::collision::area::AreaFilter
///
/// # Panics
///
/// For a slot that holds no player (the original reads through a NULL pointer).
#[doc(alias = "func_8008EE1C")]
pub fn area_hit_filter<W: PlayersState + ActorWorld>(
    world: &mut W,
    actor: ActorIndex,
    player: i32,
) -> i32 {
    let state = world.player(PlayerSlot(player)).state.current();
    let behaviour = world.actors().get(actor).behaviour.0;
    match state {
        BEAK_BUSTER_STATE => i32::from(behaviour & 1 << 19 == 0),
        PlayerStateId::BEAK_BARGE => i32::from(behaviour & 1 << 16 == 0),
        _ => 1,
    }
}

/// The area hit as the collision's own query makes it (`func_80109C4C`, 4b's
/// `hit_markers_in_radius_as`), for the player's hit on everything within a radius.
pub trait AreaHitWorld: Sized {
    /// Strikes every marker within `radius` of `point` as `kind` by the attacker's marker, through
    /// the shot's contact slot; `filter` (with `filter_word`) decides which actors are spared.
    fn strike_area(
        &mut self,
        point: &Vec3,
        radius: f32,
        filter: AreaFilter<Self>,
        filter_word: i32,
        attacker: MarkerId,
        kind: u16,
    );
}

/// The player's hit on everything within a radius (`func_8008EEC4`): the collision is asked in the
/// player's name, every marker within `radius` of `point` is struck as `kind` by the player's own
/// marker, [`area_hit_filter`] decides which actors the hit spares, and the collision is no longer
/// asked in the player's name. The radius is a float throughout (Q-4c6-7).
///
/// # Panics
///
/// For a slot that holds no player, and for a player without a marker (the original hands the
/// marker word on as it is).
#[doc(alias = "func_8008EEC4")]
pub fn area_hit<W>(world: &mut W, player: PlayerSlot, point: &Vec3, radius: f32, kind: u16)
where
    W: PlayersState + ActorWorld + CollisionWorld + AreaHitWorld,
{
    let marker = world
        .player(player)
        .marker
        .marker()
        .unwrap_or_else(|| panic!("area_hit: the player of slot {} has no marker", player.0));
    world.set_querier(CollisionQuerier::PLAYER, Asker::Player(player));
    world.strike_area(point, radius, area_hit_filter::<W>, player.0, marker, kind);
    world.clear_querier();
}
