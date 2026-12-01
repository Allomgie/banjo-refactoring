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
use crate::actors::player::PlayerFlagId;
use crate::actors::player::PlayerSlot;
use crate::actors::player::PlayerStateId;
use crate::actors::player::PlayersState;
use crate::actors::player::ShoesMode;
use crate::actors::player::TransformationId;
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

/// What the player's attacks, carrying and hand-overs ask of other subsystems and no narrower
/// trait carries: one call of the original each (the original's callee in the method's doc).
pub trait AbilityActionsWorld {
    /// `func_80106790`. The marker word and the position of the actor of a marker.
    fn actor_marker_and_position(&mut self, marker: MarkerId) -> (MarkerId, Vec3);
    /// `func_80106790`. The position of the actor of a marker.
    fn actor_position(&mut self, marker: MarkerId) -> Vec3;
    /// `func_80106790`. The item id of the actor of a marker (bits 9 to 20 of the word at +0x6C).
    fn actor_item(&mut self, marker: MarkerId) -> i32;
    /// `func_800F497C`. Ends the player's drone walk.
    fn drone_reset(&mut self, player: PlayerSlot);
    /// `func_800F49A8`. Sets the drone's byte.
    fn drone_set_byte(&mut self, player: PlayerSlot, value: i32);
    /// `func_800F49D4` with the arrival hook `func_8010D5DC`. Sets what the drone does on arrival,
    /// with the marker of the actor it walks to.
    fn drone_set_arrival(&mut self, player: PlayerSlot, marker: MarkerId);
    /// `func_800F4A58`. Makes the drone walk to a point at a speed.
    fn drone_walk_to(&mut self, player: PlayerSlot, position: &Vec3, speed: f32);
    /// `baphysics_get_vertical_velocity`.
    fn vertical_velocity(&mut self, player: PlayerSlot) -> f32;
    /// `player_isStable`.
    fn is_stable(&mut self, player: PlayerSlot) -> bool;
    /// `func_8008DAE8`. Whether the player faces away from the point within a tolerance.
    fn faces_away_from_point(&mut self, player: PlayerSlot, point: &Vec3, tolerance: f32) -> bool;
    /// `func_8008DC90`. Whether the player's pitch and yaw point at the point within a tolerance.
    fn aims_at_point(&mut self, player: PlayerSlot, point: &Vec3, tolerance: f32) -> bool;
    /// `_bstrexsmall_entrypoint_7`. Whether the small T-Rex's roar reaches the point.
    fn small_trex_roar_reaches(&mut self, player: PlayerSlot, point: &Vec3) -> bool;
    /// `_bstrexlarge_entrypoint_7`. Whether the large T-Rex's roar reaches the point.
    fn large_trex_roar_reaches(&mut self, player: PlayerSlot, point: &Vec3) -> bool;
    /// `_bahold_entrypoint_5`. The marker of what the player carries.
    fn held_marker(&mut self, player: PlayerSlot) -> Option<MarkerId>;
    /// `_bahold_entrypoint_6`. Takes the actor of a marker in the player's hands.
    fn hold_marker(&mut self, player: PlayerSlot, marker: MarkerId);
    /// `_bahold_entrypoint_4`. Lets go of what the player carries.
    fn let_go_of_held(&mut self, player: PlayerSlot);
    /// `func_8008E9A0`. Stores the item the player carries.
    fn set_carried_item(&mut self, player: PlayerSlot, item: i32);
    /// `func_8008E9AC`. The item the player carries.
    fn carried_item(&mut self, player: PlayerSlot) -> i32;
    /// `func_800D1B34`. The counter an item is counted in.
    fn counter_of_item(&mut self, item: i32) -> i32;
    /// `func_800D1C38`. Whether a counter is empty.
    fn counter_is_empty(&mut self, counter: i32) -> bool;
    /// `func_800D1844`. A word of a counter.
    fn counter_word(&mut self, counter: i32) -> i32;
    /// `func_800D1A04`. How many a counter holds.
    fn counter_count(&mut self, counter: i32) -> i32;
    /// `func_800D1824`. Shows a counter.
    fn show_counter_of(&mut self, counter: i32);
    /// `func_800D1804`. Uses one of a counter.
    fn use_counter(&mut self, counter: i32);
    /// `func_800904C8(0x12)`. Tells the main player the item was handed over.
    fn send_hand_over_interrupt(&mut self);
    /// `func_80092D44`. The point between the model's hands.
    fn hand_point(&mut self, player: PlayerSlot) -> Vec3;
    /// `yaw_get`. The player's yaw.
    fn player_yaw(&mut self, player: PlayerSlot) -> f32;
    /// `func_80108474`, then the spawned actor's local flag (bit 23 of the word at +0x64) set.
    /// Spawns the item's actor at a point with a yaw; its marker.
    fn spawn_held_item(&mut self, item: i32, point: &Vec3, yaw: i32) -> MarkerId;
    /// `func_8009E674(player, 0x400)`. Whether the player's current state has the carrying trait.
    fn state_is_carrying(&mut self, player: PlayerSlot) -> bool;
    /// `bs_setState`. Changes the player's state.
    fn change_state(&mut self, player: PlayerSlot, state: PlayerStateId);
    /// `_chbaddiesetup_entrypoint_2(func_8008F62C, slot, item)`. Queues [`hold_spawned_item`] for
    /// after the actor loop.
    fn defer_hold_spawned_item(&mut self, player: PlayerSlot, item: i32);
    /// `_gccubesearch_entrypoint_0` and `_gspropctrl_entrypoint_11`. The position of the first
    /// prop with the id near the actor; `None` when there is none.
    fn first_prop_position(&mut self, prop_id: i32, actor: Option<ActorIndex>) -> Option<Vec3>;
    /// `func_800A3514`. Sets where the player's throw aims.
    fn set_throw_target(&mut self, player: PlayerSlot, target: &Vec3);
}

/// Where the player is, for the hit at the player (`func_8009C128`).
pub trait PlayerPositionWorld {
    /// `func_8009C128`. Where the player is.
    fn player_position(&mut self, player: PlayerSlot) -> Vec3;
}

/// The speed the drone walks to an actor at (`0x43FA0000`).
const DRONE_SPEED: f32 = 500.0;

/// The interrupt 0x66's work: makes the player walk to an actor as a drone. The point is not read
/// (Q-4c6-6); the actor's own position is the goal (`func_8008ED88`).
#[doc(alias = "func_8008ED88")]
pub fn walk_to_actor<W: AbilityActionsWorld>(
    world: &mut W,
    player: PlayerSlot,
    _point: &Vec3,
    actor: MarkerId,
) {
    let (marker, position) = world.actor_marker_and_position(actor);
    world.drone_reset(player);
    world.drone_set_byte(player, 1);
    world.drone_set_arrival(player, marker);
    world.drone_walk_to(player, &position, DRONE_SPEED);
}

/// The kind if the flag is set, else none (`func_8008EE04`; K&R without a declared type).
#[doc(alias = "func_8008EE04")]
pub fn if_flag(set: bool, kind: AttackKind) -> AttackKind {
    if set { kind } else { AttackKind::NONE }
}

/// The kind of hit [`area_hit_at_player`] makes (`0x270`).
const PLAYER_HIT_KIND: u16 = 0x270;

/// The player's hit on everything within a radius of the player (`func_8008EE88`).
///
/// # Panics
///
/// As [`area_hit`].
#[doc(alias = "func_8008EE88")]
pub fn area_hit_at_player<W>(world: &mut W, player: PlayerSlot, radius: f32)
where
    W: PlayersState + ActorWorld + CollisionWorld + AreaHitWorld + PlayerPositionWorld,
{
    let position = world.player_position(player);
    area_hit(world, player, &position, radius, PLAYER_HIT_KIND);
}

/// Whether a flag of the player's flag block is set (`baflag_isTrue`).
fn flag_set<W: PlayersState>(world: &W, player: PlayerSlot, flag: u8) -> bool {
    world.player(player).flags.get(PlayerFlagId(flag)) != 0
}

/// What the player's current attack is: per transformation first (the pair and the others go on
/// to the attack byte and then to the state), each attack with the flag of its move; the
/// attacks that need a target (the claw swipe's and the first person's 90 degrees, the detonator's
/// 60, the roars) have none when `target` is `None` (`func_8008EF3C`).
///
/// The original's `switch` on the state falls through from the states 5 and 0x3D into the test of
/// 0x2F and from that into the state 0x124's (DEVIATIONS G-1); the port keeps the order.
#[doc(alias = "func_8008EF3C")]
#[doc(alias = "func_800F52B8")]
pub fn attack_on<W: PlayersState + AbilityActionsWorld>(
    world: &mut W,
    player: PlayerSlot,
    target: Option<MarkerId>,
) -> AttackKind {
    let state = world.player(player).state.current;
    let flag =
        |world: &W, number: u8, kind: AttackKind| if_flag(flag_set(world, player, number), kind);
    match world.player(player).common.transformation() {
        TransformationId::SNOWBALL => return flag(world, 0x3C, AttackKind::SNOWBALL),
        TransformationId::MUMBO => {
            return if state == PlayerStateId(0xF7) {
                flag(world, 0x2C, AttackKind::MUMBO)
            } else {
                AttackKind::NONE
            };
        }
        TransformationId::GOLDEN_GOLIATH => {
            return match state {
                PlayerStateId(0xFC) => flag(world, 0x2B, AttackKind::GOLIATH_FIRST),
                PlayerStateId(0xFB) => flag(world, 0x2D, AttackKind::GOLIATH_SECOND),
                _ => AttackKind::NONE,
            };
        }
        TransformationId::DETONATOR => {
            return if state == PlayerStateId(0x10E) {
                flag(world, 0x32, AttackKind::DETONATOR)
            } else {
                AttackKind::NONE
            };
        }
        TransformationId::VAN => return AttackKind::VAN,
        TransformationId::KAZOOIE => {
            match state {
                PlayerStateId(0xC2 | 0xC4) => {
                    return flag(world, 0x36, AttackKind::KAZOOIE_C2_C4);
                }
                PlayerStateId(0x18A | 0x18B) => return AttackKind::FLAMETHROWER,
                _ => {}
            }
            if !flag_set(world, player, 0x35) {
                return AttackKind::NONE;
            }
            return match target {
                Some(target) => {
                    let point = world.actor_position(target);
                    if world.aims_at_point(player, &point, 90.0) {
                        AttackKind::KAZOOIE_PECK
                    } else {
                        AttackKind::NONE
                    }
                }
                None => AttackKind::KAZOOIE_PECK,
            };
        }
        TransformationId::FIRST_PERSON => {
            let set = flag_set(world, player, 0x3B);
            // The hit sphere is -1 when none is being handled: only the sphere 0 passes.
            let sphere_zero = world.player(player).marker.hit_sphere() == Some(0);
            return if set && sphere_zero {
                AttackKind::FIRST_PERSON_FORM
            } else {
                AttackKind::NONE
            };
        }
        TransformationId::TREX_SMALL => {
            return match target {
                Some(target) => {
                    let point = world.actor_position(target);
                    if world.small_trex_roar_reaches(player, &point) {
                        AttackKind::TREX_SMALL_ROAR
                    } else {
                        AttackKind::NONE
                    }
                }
                None => AttackKind::NONE,
            };
        }
        TransformationId::TREX_LARGE => {
            return match target {
                Some(target) => {
                    let point = world.actor_position(target);
                    if world.large_trex_roar_reaches(player, &point) {
                        AttackKind::TREX_LARGE_ROAR
                    } else {
                        AttackKind::NONE
                    }
                }
                None => AttackKind::NONE,
            };
        }
        _ => {}
    }
    if world.player(player).attack.active != 0 {
        return AttackKind::STATE_2A;
    }
    // The states the transformations above do not decide.
    match state.0 {
        0x189 => flag(world, 0x3E, AttackKind::STATE_189),
        0xE4 => flag(world, 0x28, AttackKind::PACK_WHACK),
        0xA9 => AttackKind::STATE_11_A9,
        0xB6 => flag(world, 0x22, AttackKind::BILL_DRILL),
        0xF => flag(world, 0x21, AttackKind::BEAK_BUSTER),
        0x13 | 0xB4 => flag(world, 0x20, AttackKind::BEAK_BARGE),
        0x2A => flag(world, 0x1C, AttackKind::STATE_2A),
        0x6 => {
            if let Some(target) = target {
                let point = world.actor_position(target);
                if !world.faces_away_from_point(player, &point, 90.0) {
                    return AttackKind::NONE;
                }
            }
            let swipe = flag(world, 0x1F, AttackKind::CLAW_SWIPE);
            if swipe == AttackKind::NONE {
                AttackKind::PLAIN_CLAW_SWIPE
            } else {
                swipe
            }
        }
        0x11 => {
            if let Some(target) = target {
                let point = world.actor_position(target);
                if !world.faces_away_from_point(player, &point, 60.0) {
                    return AttackKind::NONE;
                }
            }
            flag(world, 0x2A, AttackKind::STATE_11_A9)
        }
        0x1A..=0x1E | 0xA4 | 0xA5 => AttackKind::ROLL,
        0x31 => flag(world, 0x29, AttackKind::TWIRL),
        0x5 | 0x3D | 0x2F => falling_attack(world, player, state),
        0x124 => flag(world, 0x33, AttackKind::STATE_124),
        0x18A => AttackKind::FLAMETHROWER,
        _ => AttackKind::NONE,
    }
}

/// The states 5, 0x3D, 0x2F and 0x124 of [`attack_on`] with the original's fall-through (G-1): 5
/// and 0x3D test a fall (vertical velocity below 0) and go on to 0x2F's test (below -1400),
/// which goes on to the state 0x124's flag 0x33.
fn falling_attack<W: PlayersState + AbilityActionsWorld>(
    world: &mut W,
    player: PlayerSlot,
    state: PlayerStateId,
) -> AttackKind {
    if matches!(state.0, 0x5 | 0x3D)
        && world.vertical_velocity(player) < 0.0
        && !world.is_stable(player)
    {
        return AttackKind::FALLING;
    }
    if world.vertical_velocity(player) < -1400.0 && !world.is_stable(player) {
        return AttackKind::FALLING;
    }
    if_flag(flag_set(world, player, 0x33), AttackKind::STATE_124)
}

/// The attack if it is one of the two that hit by touch and its flag is set; else none
/// (`func_8008F4F0`). The original calls [`attack_on`] without arguments: the player stays in the
/// register and the target is whatever the caller's second register held, taken as none (Q-4c6-4).
#[doc(alias = "func_8008F4F0")]
#[doc(alias = "func_800F52E4")]
pub fn touch_attack<W: PlayersState + AbilityActionsWorld>(
    world: &mut W,
    player: PlayerSlot,
) -> AttackKind {
    let attack = attack_on(world, player, None);
    if attack == AttackKind::BILL_DRILL && flag_set(world, player, 0x26)
        || attack == AttackKind::BEAK_BUSTER && flag_set(world, player, 0x27)
    {
        return attack;
    }
    AttackKind::NONE
}

/// Hands the carried item to a receiver if it is the item asked for: not when the player carries
/// another item, and not when the item is used up; tells the main player and answers `true`
/// otherwise (`func_8008F568`). The original also looks the receiver's actor up again after the
/// hand-over, to refresh its caller's pointer: that is the heap's, and not ported (D-20).
#[doc(alias = "func_8008F568")]
pub fn hand_item<W: AbilityActionsWorld>(
    world: &mut W,
    player: PlayerSlot,
    item: i32,
    _receiver: MarkerId,
) -> bool {
    if let Some(held) = world.held_marker(player)
        && world.actor_item(held) != item
    {
        return false;
    }
    world.set_carried_item(player, item);
    let counter = world.counter_of_item(item);
    if world.counter_is_empty(counter) {
        return false;
    }
    world.send_hand_over_interrupt();
    true
}

/// The hook that puts the item's actor in the player's hands (`func_8008F62C`; a deferred call with
/// the player's slot and the item as its words): spawns the item's actor at the hands, takes it
/// and puts the player in the carrying state unless it is in a state with that trait.
///
/// # Panics
///
/// For fewer than two words.
#[doc(alias = "func_8008F62C")]
pub fn hold_spawned_item<W: AbilityActionsWorld>(world: &mut W, args: &[u32]) {
    let player = PlayerSlot(args[0] as i32);
    let item = args[1] as i32;
    let point = world.hand_point(player);
    // The original truncates the yaw to a whole number.
    let yaw = world.player_yaw(player) as i32;
    let marker = world.spawn_held_item(item, &point, yaw);
    world.hold_marker(player, marker);
    if !world.state_is_carrying(player) {
        world.change_state(player, CARRYING_STATE);
    }
}

/// The state the player carries something in (`bs_setState(player, 0x3A)`).
const CARRYING_STATE: PlayerStateId = PlayerStateId(0x3A);

/// Takes the carried actor in the hands again when it is the item, else queues the spawn of one
/// (`func_8008F6B8`).
#[doc(alias = "func_8008F6B8")]
pub fn hold_item<W: AbilityActionsWorld>(world: &mut W, player: PlayerSlot, item: i32) {
    if let Some(held) = world.held_marker(player)
        && world.actor_item(held) == item
    {
        world.hold_marker(player, held);
        return;
    }
    let carried = world.carried_item(player);
    world.defer_hold_spawned_item(player, carried);
}

/// Lets go of the carried actor when it is the item, and uses one of the item (`func_8008F7B4`;
/// the original calls `_bahold_entrypoint_5` without arguments: the player stays in the register).
#[doc(alias = "func_8008F7B4")]
#[doc(alias = "func_800F63B4")]
pub fn use_held_item<W: AbilityActionsWorld>(world: &mut W, player: PlayerSlot, item: i32) {
    if let Some(held) = world.held_marker(player)
        && world.actor_item(held) == item
    {
        world.let_go_of_held(player);
    }
    let counter = world.counter_of_item(item);
    world.use_counter(counter);
}

/// Sets where the player's throw aims: at the first prop with the id near the actor
/// (`func_8008F748`).
///
/// # Panics
///
/// "abilities: no prop for move_to_prop" when there is none (the original reads through NULL; N-1,
/// glitch candidate).
#[doc(alias = "func_8008F748")]
#[doc(alias = "func_800F838C")]
pub fn move_to_prop<W: AbilityActionsWorld>(
    world: &mut W,
    player: PlayerSlot,
    prop_id: i32,
    actor: Option<ActorIndex>,
) {
    let position = world
        .first_prop_position(prop_id, actor)
        .unwrap_or_else(|| panic!("abilities: no prop for move_to_prop"));
    world.set_throw_target(player, &position);
}

/// A word of the item's counter (`func_8008F788`; the original is declared `s32` without a
/// `return` and hands the callee's word on).
#[doc(alias = "func_8008F788")]
#[doc(alias = "func_800F6388")]
pub fn item_word<W: AbilityActionsWorld>(world: &mut W, _player: PlayerSlot, item: i32) -> i32 {
    let counter = world.counter_of_item(item);
    world.counter_word(counter)
}

/// How many of an item the player has (`func_8008F828`; as [`item_word`]).
#[doc(alias = "func_8008F828")]
#[doc(alias = "func_800F640C")]
pub fn item_count<W: AbilityActionsWorld>(world: &mut W, _player: PlayerSlot, item: i32) -> i32 {
    let counter = world.counter_of_item(item);
    world.counter_count(counter)
}

/// Shows the item's counter (`func_8008F854`).
#[doc(alias = "func_8008F854")]
#[doc(alias = "func_800F63E0")]
pub fn show_item<W: AbilityActionsWorld>(world: &mut W, _player: PlayerSlot, item: i32) {
    let counter = world.counter_of_item(item);
    world.show_counter_of(counter);
}

/// Where the actor of a marker is (`func_8008F880`; the original copies it to an out-pointer).
#[doc(alias = "func_8008F880")]
pub fn marker_position<W: AbilityActionsWorld>(world: &mut W, marker: MarkerId) -> Vec3 {
    world.actor_position(marker)
}

#[cfg(test)]
mod attack_tests {
    use super::*;

    #[test]
    fn a_flag_gives_its_kind_or_none() {
        assert_eq!(if_flag(true, AttackKind::TWIRL), AttackKind::TWIRL);
        assert_eq!(if_flag(false, AttackKind::TWIRL), AttackKind::NONE);
    }
}

#[cfg(test)]
mod probe_tests {
    use super::*;

    /// A world that has no prop and answers nothing else.
    struct NoProp;

    impl AbilityActionsWorld for NoProp {
        fn actor_marker_and_position(&mut self, _: MarkerId) -> (MarkerId, Vec3) {
            unreachable!()
        }
        fn actor_position(&mut self, _: MarkerId) -> Vec3 {
            unreachable!()
        }
        fn actor_item(&mut self, _: MarkerId) -> i32 {
            unreachable!()
        }
        fn drone_reset(&mut self, _: PlayerSlot) {
            unreachable!()
        }
        fn drone_set_byte(&mut self, _: PlayerSlot, _: i32) {
            unreachable!()
        }
        fn drone_set_arrival(&mut self, _: PlayerSlot, _: MarkerId) {
            unreachable!()
        }
        fn drone_walk_to(&mut self, _: PlayerSlot, _: &Vec3, _: f32) {
            unreachable!()
        }
        fn vertical_velocity(&mut self, _: PlayerSlot) -> f32 {
            unreachable!()
        }
        fn is_stable(&mut self, _: PlayerSlot) -> bool {
            unreachable!()
        }
        fn faces_away_from_point(&mut self, _: PlayerSlot, _: &Vec3, _: f32) -> bool {
            unreachable!()
        }
        fn aims_at_point(&mut self, _: PlayerSlot, _: &Vec3, _: f32) -> bool {
            unreachable!()
        }
        fn small_trex_roar_reaches(&mut self, _: PlayerSlot, _: &Vec3) -> bool {
            unreachable!()
        }
        fn large_trex_roar_reaches(&mut self, _: PlayerSlot, _: &Vec3) -> bool {
            unreachable!()
        }
        fn held_marker(&mut self, _: PlayerSlot) -> Option<MarkerId> {
            unreachable!()
        }
        fn hold_marker(&mut self, _: PlayerSlot, _: MarkerId) {
            unreachable!()
        }
        fn let_go_of_held(&mut self, _: PlayerSlot) {
            unreachable!()
        }
        fn set_carried_item(&mut self, _: PlayerSlot, _: i32) {
            unreachable!()
        }
        fn carried_item(&mut self, _: PlayerSlot) -> i32 {
            unreachable!()
        }
        fn counter_of_item(&mut self, _: i32) -> i32 {
            unreachable!()
        }
        fn counter_is_empty(&mut self, _: i32) -> bool {
            unreachable!()
        }
        fn counter_word(&mut self, _: i32) -> i32 {
            unreachable!()
        }
        fn counter_count(&mut self, _: i32) -> i32 {
            unreachable!()
        }
        fn show_counter_of(&mut self, _: i32) {
            unreachable!()
        }
        fn use_counter(&mut self, _: i32) {
            unreachable!()
        }
        fn send_hand_over_interrupt(&mut self) {
            unreachable!()
        }
        fn hand_point(&mut self, _: PlayerSlot) -> Vec3 {
            unreachable!()
        }
        fn player_yaw(&mut self, _: PlayerSlot) -> f32 {
            unreachable!()
        }
        fn spawn_held_item(&mut self, _: i32, _: &Vec3, _: i32) -> MarkerId {
            unreachable!()
        }
        fn state_is_carrying(&mut self, _: PlayerSlot) -> bool {
            unreachable!()
        }
        fn change_state(&mut self, _: PlayerSlot, _: PlayerStateId) {
            unreachable!()
        }
        fn defer_hold_spawned_item(&mut self, _: PlayerSlot, _: i32) {
            unreachable!()
        }
        fn first_prop_position(&mut self, _: i32, _: Option<ActorIndex>) -> Option<Vec3> {
            None
        }
        fn set_throw_target(&mut self, _: PlayerSlot, _: &Vec3) {
            unreachable!()
        }
    }

    #[test]
    #[should_panic(expected = "abilities: no prop for move_to_prop")]
    fn moving_to_a_prop_that_does_not_exist_panics() {
        move_to_prop(&mut NoProp, PlayerSlot(0), 7, None);
    }
}
