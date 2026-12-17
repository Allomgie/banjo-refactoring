//! `actors::player::states::state_hook` (TU `core2/1E76360.c`, the getter column of the player's state table):
//! the hook a state hands out for one of its four scripts, as one `match` over the 391 states that have a
//! getter (4d §4.1, case 4).
//!
//! The original's table `D_80117F30` has one 12-byte row per state (id, class, traits, getter). The getter
//! is a function of the state's overlay that returns the state's hook for a script number, and four small
//! functions of the TU call it with the state's row and a fixed script: `func_8009CAAC` (0, the exit),
//! `func_8009CAF8` (1, the enter), `func_8009CB90` (2, the update) and `func_8009CB44` (3, the interrupt);
//! each hands back the getter's answer, or 0 for a row without a getter. The class and traits columns and
//! the accessors that read them are `state_machine`'s; the getter column holds function pointers into the
//! overlays and is code here: [`state_hook`] has one arm per row with a getter, in the table's order, each
//! calling the getter the family module ported (its `#[doc(alias)]` names the table's pointer), and the four
//! callers are one function over the script.
//!
//! Equivalence decisions:
//! - The four callers differ only in the script number: they are one function whose second argument is the
//!   [`StateScript`] (`StateTableWorld::state_hook` forwards to it, as the concrete world does).
//! - The original walks to the row by the state's number and reads whatever the table holds there; the
//!   port answers `None` for the ten rows without a getter (ids 0, 0x0B, 0x52, 0x5A, 0xD3 to 0xD5, 0xE2,
//!   0xE3 and the terminator row 0xFFFF) and for every id the table lacks (a number beyond it, or a negative
//!   one), which the original never asks for.
//! - A getter that cannot hand out NULL returns the hook itself; its arm wraps it in `Some`. A getter that can
//!   (an `Option`) is passed through unchanged.
//!
//! Names: a row's id is the family module's own constant where the module names it, the associated constants
//! of [`PlayerStateId`] otherwise; the constants this module adds are for rows no module named.

use crate::actors::player::{PlayerStateId, StateHook, StateScript};
use crate::actors::{player::states, transformations};

pub trait AllStateBounds:
    states::banjo::flip::BanjoFlipBounds
    + states::banjo::pack_whack::PackWhackBounds
    + states::banjo::sack_pack::SackPackBounds
    + states::banjo::shack_pack::ShackSnoozeBounds
    + states::banjo::snooze_pack::SnoozePackBounds
    + states::banjo::swim::BanjoSwimBounds
    + states::beak_barge::BeakBargeBounds
    + states::bill_drill::BillDrillBounds
    + states::breegull_bash::BreegullBashBounds
    + states::carry::CarryBounds
    + states::climb::ClimbBounds
    + states::crouch::CrouchBounds
    + states::die::DieBounds
    + states::egg_fire::EggFireBounds
    + states::feathery_flap::FeatheryFlapBounds
    + states::first_person::FirstPersonRestBounds
    + states::first_person::FirstPersonStatesBounds
    + states::flamethrower::FlamethrowerBounds
    + states::flap_flip::FlapFlipBounds
    + states::fly::FlightBounds
    + states::jiggy_dance::JiggyDanceBounds
    + states::jump::JumpBounds
    + states::kazooie::KazooieBounds
    + states::kazooie::die::KazooieMovesBounds
    + states::kazooie::fly::KazooieFlightBounds
    + states::kazooie::glide::KazooieGlideBounds
    + states::kazooie::swim::KazooieSwimBounds
    + states::kazooie::talon_torpedo::TalonTorpedoBounds
    + states::ledge_hang::LedgeBounds
    + states::ow::BounceBounds
    + states::rest::RestBounds
    + states::ride::RideBounds
    + states::shock_jump::ShockJumpBounds
    + states::silo_wait::SiloWaitBounds
    + states::splat::SplatBounds
    + states::split_up::SplitUpBounds
    + states::stand::StandBounds
    + states::swim::SwimBounds
    + states::swim_underwater::DiveBounds
    + states::talk::TalkBounds
    + states::talon_trot::TalonTrotBounds
    + states::talon_trot::shoes::TalonTrotShoesBounds
    + states::talon_trot::situations::TalonTrotSituationBounds
    + states::taxi_pack::TaxiPackBounds
    + states::throw::ThrowBounds
    + states::timeout::TimeoutBounds
    + states::turn::TurnBounds
    + states::twirl::TwirlBounds
    + states::wading_boots::WadingBootsBounds
    + states::walk::WalkBounds
    + states::wonderwing::WonderwingBounds
    + transformations::bee::states::BeeBounds
    + transformations::clockwork_kazooie::states::ClockworkBounds
    + transformations::detonator::states::DetonatorBounds
    + transformations::golden_goliath::GoliathBounds
    + transformations::mumbo::states::common::MumboBounds
    + transformations::mumbo::states::swim::MumboSwimBounds
    + transformations::snowball::states::SnowballBounds
    + transformations::stony::StonyBounds
    + transformations::submarine::states::SubmarineBounds
    + transformations::trex::states::TrexBounds
    + transformations::trex::states::large::TrexLargeBounds
    + transformations::van::states::VanBounds
    + transformations::vehicle_swim::SwimBounds
    + transformations::washing_machine::states::WasherBounds
{
}

impl<W> AllStateBounds for W where
    W: states::banjo::flip::BanjoFlipBounds
        + states::banjo::pack_whack::PackWhackBounds
        + states::banjo::sack_pack::SackPackBounds
        + states::banjo::shack_pack::ShackSnoozeBounds
        + states::banjo::snooze_pack::SnoozePackBounds
        + states::banjo::swim::BanjoSwimBounds
        + states::beak_barge::BeakBargeBounds
        + states::bill_drill::BillDrillBounds
        + states::breegull_bash::BreegullBashBounds
        + states::carry::CarryBounds
        + states::climb::ClimbBounds
        + states::crouch::CrouchBounds
        + states::die::DieBounds
        + states::egg_fire::EggFireBounds
        + states::feathery_flap::FeatheryFlapBounds
        + states::first_person::FirstPersonRestBounds
        + states::first_person::FirstPersonStatesBounds
        + states::flamethrower::FlamethrowerBounds
        + states::flap_flip::FlapFlipBounds
        + states::fly::FlightBounds
        + states::jiggy_dance::JiggyDanceBounds
        + states::jump::JumpBounds
        + states::kazooie::KazooieBounds
        + states::kazooie::die::KazooieMovesBounds
        + states::kazooie::fly::KazooieFlightBounds
        + states::kazooie::glide::KazooieGlideBounds
        + states::kazooie::swim::KazooieSwimBounds
        + states::kazooie::talon_torpedo::TalonTorpedoBounds
        + states::ledge_hang::LedgeBounds
        + states::ow::BounceBounds
        + states::rest::RestBounds
        + states::ride::RideBounds
        + states::shock_jump::ShockJumpBounds
        + states::silo_wait::SiloWaitBounds
        + states::splat::SplatBounds
        + states::split_up::SplitUpBounds
        + states::stand::StandBounds
        + states::swim::SwimBounds
        + states::swim_underwater::DiveBounds
        + states::talk::TalkBounds
        + states::talon_trot::TalonTrotBounds
        + states::talon_trot::shoes::TalonTrotShoesBounds
        + states::talon_trot::situations::TalonTrotSituationBounds
        + states::taxi_pack::TaxiPackBounds
        + states::throw::ThrowBounds
        + states::timeout::TimeoutBounds
        + states::turn::TurnBounds
        + states::twirl::TwirlBounds
        + states::wading_boots::WadingBootsBounds
        + states::walk::WalkBounds
        + states::wonderwing::WonderwingBounds
        + transformations::bee::states::BeeBounds
        + transformations::clockwork_kazooie::states::ClockworkBounds
        + transformations::detonator::states::DetonatorBounds
        + transformations::golden_goliath::GoliathBounds
        + transformations::mumbo::states::common::MumboBounds
        + transformations::mumbo::states::swim::MumboSwimBounds
        + transformations::snowball::states::SnowballBounds
        + transformations::stony::StonyBounds
        + transformations::submarine::states::SubmarineBounds
        + transformations::trex::states::TrexBounds
        + transformations::trex::states::large::TrexLargeBounds
        + transformations::van::states::VanBounds
        + transformations::vehicle_swim::SwimBounds
        + transformations::washing_machine::states::WasherBounds
{
}

/// The states of the table that no module named: the id of a row whose getter this module calls.
impl PlayerStateId {
    /// The ow state (the hurt reaction), family `states::ow` (state 0xE).
    pub const OW: Self = Self(0xE);
    /// The jump family's drop state, `states::jump::drop_hook` (state 0x3F).
    pub const DROP: Self = Self(0x3F);
    /// The carry family's drone (an actor or a cutscene drives the player) (state 0x40).
    pub const CARRY_DRONE: Self = Self(0x40);
    /// The Shack Pack's drone (an actor or a cutscene drives the player) (state 0x5E).
    pub const SHACK_PACK_DRONE: Self = Self(0x5E);
    /// The Shack Pack's rest (standing still) (state 0x5F).
    pub const SHACK_PACK_REST: Self = Self(0x5F);
    /// The Snooze Pack's drone (an actor or a cutscene drives the player) (state 0x60).
    pub const SNOOZE_PACK_DRONE: Self = Self(0x60);
    /// The Snooze Pack's rest (standing still) (state 0x61).
    pub const SNOOZE_PACK_REST: Self = Self(0x61);
    /// Kazooie's swim, rest (floating still) (state 0x65).
    pub const KAZOOIE_SWIM_REST: Self = Self(0x65);
    /// Kazooie's swim, drone (an actor or a cutscene drives the player) (state 0x66).
    pub const KAZOOIE_SWIM_DRONE: Self = Self(0x66);
    /// The flight family's locked state (a drone or a cutscene holds it) (state 0x76).
    pub const FLIGHT_LOCKED: Self = Self(0x76);
    /// The underwater swim's (dive) locked state (a drone or a cutscene holds it) (state 0x78).
    pub const DIVE_LOCKED: Self = Self(0x78);
    /// The underwater swim's (dive) hurt state (state 0x7F).
    pub const DIVE_HURT: Self = Self(0x7F);
    /// The underwater swim's (dive) drone (an actor or a cutscene drives the player) (state 0x97).
    pub const DIVE_DRONE: Self = Self(0x97);
    /// The stand family's drone (an actor or a cutscene drives the player) (state 0x98).
    pub const DRONE: Self = Self(0x98);
    /// The flight family's drone (an actor or a cutscene drives the player) (state 0x99).
    pub const FLIGHT_DRONE: Self = Self(0x99);
    /// The climb family's locked state (a drone or a cutscene holds it) (state 0x9E).
    pub const CLIMB_LOCKED: Self = Self(0x9E);
    /// The carry family's rest (standing still with the thing) (state 0xA0).
    pub const CARRY_REST: Self = Self(0xA0);
    /// The underwater swim's (dive) spin (state 0xBF).
    pub const DIVE_SPIN: Self = Self(0xBF);
    /// Mumbo's swim, rest (floating still) (state 0xF2).
    pub const MUMBO_SWIM_REST: Self = Self(0xF2);
    /// Mumbo's swim, drone (an actor or a cutscene drives the player) (state 0xF3).
    pub const MUMBO_SWIM_DRONE: Self = Self(0xF3);
    /// Kazooie's ow (the hurt reaction) (state 0x100).
    pub const KAZOOIE_OW: Self = Self(0x100);
    /// The death family's landing state (state 0x102).
    pub const DIE_LANDING: Self = Self(0x102);
    /// The death family's falling state (state 0x103).
    pub const DIE_FALLING: Self = Self(0x103);
    /// Kazooie's ow, the heavy hurt reaction (state 0x13A).
    pub const KAZOOIE_OW_HEAVY: Self = Self(0x13A);
    /// Kazooie's flight, locked (a drone or a cutscene holds it) (state 0x178).
    pub const KAZOOIE_FLIGHT_LOCKED: Self = Self(0x178);
    /// Kazooie's flight, drone (an actor or a cutscene drives the player) (state 0x17A).
    pub const KAZOOIE_FLIGHT_DRONE: Self = Self(0x17A);
    /// The ledge hang's rest (hanging still) (state 0x18F).
    pub const LEDGE_REST: Self = Self(0x18F);
}

/// The hook the state's getter hands out for `script` (the state table's getter column). `None` for a row
/// without a getter, for a getter that hands out NULL, and for any id the table lacks.
#[doc(alias = "func_8009CAAC")]
#[doc(alias = "func_8009CAF8")]
#[doc(alias = "func_8009CB90")]
#[doc(alias = "func_8009CB44")]
#[allow(clippy::too_many_lines)] // the table's length is data: one arm per row, in the table's order
pub fn state_hook<W: AllStateBounds>(
    state: PlayerStateId,
    script: StateScript,
) -> Option<StateHook<W>> {
    match state {
        states::rebound::STAND_STATE => Some(states::stand::stand_hook::<W>(script)),
        states::walk::WALK_STATE => Some(states::walk::walk_hook::<W>(script)),
        states::walk::FAST_WALK_STATE => Some(states::walk::walk_fast_hook::<W>(script)),
        states::walk::RUN_STATE => Some(states::walk::run_hook::<W>(script)),
        PlayerStateId::JUMP => Some(states::jump::jump_hook::<W>(script)),
        PlayerStateId::CLAW_SWIPE => Some(states::claw_swipe::claw_swipe_hook::<W>(script)),
        states::crouch::ids::CROUCH => Some(states::crouch::crouch_hook::<W>(script)),
        PlayerStateId::TALON_TROT_JUMP => {
            states::talon_trot::movement::talon_trot_jump_hook::<W>(script)
        }
        states::crouch::ids::EGG_BEAK => Some(states::egg_fire::egg_head_hook::<W>(script)),
        states::crouch::ids::EGG_REAR => Some(states::egg_fire::egg_ass_hook::<W>(script)),
        states::walk::TURN_AROUND_STATE => Some(states::turn::turn_hook::<W>(script)),
        states::swim::ids::TIME_UP => states::timeout::timeout_wait_hook::<W>(script),
        PlayerStateId::OW => Some(states::ow::ow_hook::<W>(script)),
        states::flap_flip::BEAK_BUSTER_STATE => {
            Some(states::beak_buster::beak_buster_hook::<W>(script))
        }
        states::shock_jump::FEATHERY_FLAP_STATE => {
            Some(states::feathery_flap::feathery_flap_hook::<W>(script))
        }
        states::shock_jump::RAT_A_TAT_RAP_STATE => {
            Some(states::rat_a_tat_rap::rat_a_tat_rap_hook::<W>(script))
        }
        PlayerStateId::FLAP_FLIP => Some(states::flap_flip::flap_flip_hook::<W>(script)),
        PlayerStateId::BEAK_BARGE => Some(states::beak_barge::beak_barge_hook::<W>(script)),
        PlayerStateId::TALON_TROT => states::talon_trot::movement::talon_trot_hook::<W>(script),
        PlayerStateId::TALON_TROT_IDLE => {
            states::talon_trot::movement::talon_trot_idle_hook::<W>(script)
        }
        PlayerStateId::TALON_TROT_WALK => {
            states::talon_trot::movement::talon_trot_walk_hook::<W>(script)
        }
        PlayerStateId::TALON_TROT_END => {
            states::talon_trot::movement::talon_trot_end_hook::<W>(script)
        }
        states::fly::ids::BOUNCE => Some(states::fly::flight_bounce_hook::<W>(script)),
        states::swim_underwater::ids::DIVE_FAST => states::swim_underwater::fast::hook::<W>(script),
        PlayerStateId::WONDERWING_START => states::wonderwing::wonderwing_start_hook::<W>(script),
        PlayerStateId::WONDERWING_IDLE => states::wonderwing::wonderwing_idle_hook::<W>(script),
        PlayerStateId::WONDERWING_WALK => states::wonderwing::wonderwing_walk_hook::<W>(script),
        PlayerStateId::WONDERWING_JUMP => states::wonderwing::wonderwing_jump_hook::<W>(script),
        PlayerStateId::WONDERWING_END => states::wonderwing::wonderwing_end_hook::<W>(script),
        states::walk::CREEP_STATE => Some(states::walk::creep_hook::<W>(script)),
        states::taxi_pack::ids::LANDING => Some(states::stand::landing_hook::<W>(script)),
        states::jump::FLAP_STATE => Some(states::shock_jump::shock_jump_charge_hook::<W>(script)),
        states::shock_jump::SHOCK_JUMP => Some(states::shock_jump::shock_jump_hook::<W>(script)),
        PlayerStateId::TAKE_OFF => Some(states::fly::take_off_hook::<W>(script)),
        PlayerStateId::FLY => Some(states::fly::fly_hook::<W>(script)),
        PlayerStateId::WADING_BOOTS => Some(states::wading_boots::put_on_hook::<W>(script)),
        states::wading_boots::ids::WADING_BOOTS_IDLE => {
            Some(states::wading_boots::idle_hook::<W>(script))
        }
        states::wading_boots::ids::WADING_BOOTS_WALK => {
            Some(states::wading_boots::walk_hook::<W>(script))
        }
        states::wading_boots::ids::WADING_BOOTS_JUMP => {
            Some(states::wading_boots::jump_hook::<W>(script))
        }
        states::wading_boots::ids::WADING_BOOTS_TAKE_OFF => {
            Some(states::wading_boots::take_off_hook::<W>(script))
        }
        states::fly::ids::BEAK_BOMB => Some(states::fly::beak_bomb_hook::<W>(script)),
        PlayerStateId::DIVE_IDLE => states::swim_underwater::idle::hook::<W>(script),
        states::swim_underwater::ids::DIVE_PADDLE => {
            states::swim_underwater::paddle::hook::<W>(script)
        }
        PlayerStateId::SWIM => Some(states::swim::tread_hook::<W>(script)),
        states::swim::ids::SWIM_PADDLE => Some(states::swim::paddle_hook::<W>(script)),
        states::jump::FALL_STATE => Some(states::jump::fall_hook::<W>(script)),
        states::swim::ids::SURFACE_DIVE => states::swim_underwater::dive::hook::<W>(script),
        PlayerStateId::TWIRL => Some(states::twirl::twirl_hook::<W>(script)),
        PlayerStateId::WASHER_IDLE => {
            transformations::washing_machine::states::idle::idle_hook::<W>(script)
        }
        PlayerStateId::WASHER_WALK => {
            transformations::washing_machine::states::walk::walk_hook::<W>(script)
        }
        PlayerStateId::JIGGY_DANCE => states::jiggy_dance::jiggy_dance_hook::<W>(script),
        PlayerStateId::WASHER_JUMP => {
            transformations::washing_machine::states::jump::jump_hook::<W>(script)
        }
        PlayerStateId::WASHER_FALL => {
            transformations::washing_machine::states::fall::fall_hook::<W>(script)
        }
        PlayerStateId::WASHER_WASH_WORKER => {
            transformations::washing_machine::states::wash_worker::wash_worker_hook::<W>(script)
        }
        PlayerStateId::WASHER_SHOOT => {
            transformations::washing_machine::states::shoot::shoot_hook::<W>(script)
        }
        states::swim_underwater::ids::DIVE_GLIDE => {
            states::swim_underwater::glide::hook::<W>(script)
        }
        states::carry::CARRY_IDLE => Some(states::carry::carry_idle_hook::<W>(script)),
        states::carry::CARRY_RUN => Some(states::carry::carry_run_hook::<W>(script)),
        PlayerStateId::TALK => states::talk::talk_hook::<W>(script),
        states::jump::FALL_DAMAGE_STATE => Some(states::jump::tumble_hook::<W>(script)),
        PlayerStateId::WASHER_SPIN_OUT => {
            transformations::washing_machine::states::spin::spin_out_hook::<W>(script)
        }
        PlayerStateId::DROP => Some(states::jump::drop_hook::<W>(script)),
        PlayerStateId::CARRY_DRONE => Some(states::carry::carry_drone_hook::<W>(script)),
        states::splat::DEATH_STATE => Some(states::die::die_knocked_hook::<W>(script)),
        PlayerStateId::SILO_WAIT => states::silo_wait::silo_wait_hook::<W>(script),
        PlayerStateId::WASHER_DIE => {
            transformations::washing_machine::states::die::die_hook::<W>(script)
        }
        PlayerStateId::JIGGY_DANCE_HELD => states::jiggy_dance::jiggy_dance_held_hook::<W>(script),
        PlayerStateId::TALON_TROT_SLIDE => {
            states::talon_trot::movement::talon_trot_slide_hook::<W>(script)
        }
        PlayerStateId::SUBMARINE_KNOCKBACK => {
            transformations::submarine::states::knockback_hook::<W>(script)
        }
        PlayerStateId::KAZOOIE_WADING_BOOTS => Some(
            states::kazooie::wading_boots::kazooie_put_on_hook::<W>(script),
        ),
        states::kazooie::wading_boots::ids::KAZOOIE_WADING_BOOTS_IDLE => Some(
            states::kazooie::wading_boots::kazooie_idle_hook::<W>(script),
        ),
        states::kazooie::wading_boots::ids::KAZOOIE_WADING_BOOTS_WALK => Some(
            states::kazooie::wading_boots::kazooie_walk_hook::<W>(script),
        ),
        states::kazooie::wading_boots::ids::KAZOOIE_WADING_BOOTS_JUMP => Some(
            states::kazooie::wading_boots::kazooie_jump_hook::<W>(script),
        ),
        states::kazooie::wading_boots::ids::KAZOOIE_WADING_BOOTS_TAKE_OFF => Some(
            states::kazooie::wading_boots::kazooie_take_off_hook::<W>(script),
        ),
        states::swim_underwater::ids::DIVE_PLUNGE => {
            states::swim_underwater::plunge::hook::<W>(script)
        }
        states::kazooie::wading_boots::ids::KAZOOIE_WADING_BOOTS_SLIDE => Some(
            states::kazooie::wading_boots::kazooie_slide_hook::<W>(script),
        ),
        states::kazooie::wading_boots::ids::KAZOOIE_WADING_BOOTS_REST => Some(
            states::kazooie::wading_boots::kazooie_rest_hook::<W>(script),
        ),
        PlayerStateId::CLIMB => Some(states::climb::climb_idle_hook::<W>(script)),
        states::climb::MOVE_STATE => Some(states::climb::climb_move_hook::<W>(script)),
        states::climb::FORCED_JUMP_STATE => Some(states::jump::forced_jump_hook::<W>(script)),
        PlayerStateId::TIMEOUT => states::timeout::timeout_hook::<W>(script),
        PlayerStateId::DROWN => states::swim_underwater::drown::hook::<W>(script),
        states::wading_boots::ids::WADING_BOOTS_SLIDE => {
            Some(states::wading_boots::slide_hook::<W>(script))
        }
        PlayerStateId::REBOUND => Some(states::rebound::rebound_hook::<W>(script)),
        states::fly::ids::RECOVERY => Some(states::fly::recovery_hook::<W>(script)),
        states::fly::ids::CRASH => Some(states::fly::crash_hook::<W>(script)),
        states::fly::ids::BONK => Some(states::fly::bonk_hook::<W>(script)),
        states::carry::THROW_STATE => Some(states::throw::throw_hook::<W>(script)),
        states::kazooie::wading_boots::ids::KAZOOIE_WADING_BOOTS_DRONE => Some(
            states::kazooie::wading_boots::kazooie_drone_hook::<W>(script),
        ),
        PlayerStateId::WASHER_DRONE => {
            transformations::washing_machine::states::drone::drone_hook::<W>(script)
        }
        PlayerStateId::SHACK_PACK_DRONE => Some(
            states::banjo::shack_pack::shack_pack_drone_hook::<W>(script),
        ),
        PlayerStateId::SHACK_PACK_REST => {
            Some(states::banjo::shack_pack::shack_pack_rest_hook::<W>(script))
        }
        PlayerStateId::SNOOZE_PACK_DRONE => Some(
            states::banjo::snooze_pack::snooze_pack_drone_hook::<W>(script),
        ),
        PlayerStateId::SNOOZE_PACK_REST => Some(
            states::banjo::snooze_pack::snooze_pack_rest_hook::<W>(script),
        ),
        states::wading_boots::ids::WADING_BOOTS_REST => {
            Some(states::wading_boots::rest_hook::<W>(script))
        }
        PlayerStateId::DETONATOR_SWIM_DRONE => {
            transformations::vehicle_swim::detonator_swim_drone_hook::<W>(script)
        }
        PlayerStateId::DETONATOR_SWIM_REST => {
            transformations::vehicle_swim::detonator_swim_rest_hook::<W>(script)
        }
        PlayerStateId::KAZOOIE_SWIM_REST => Some(states::kazooie::swim::rest_hook::<W>(script)),
        PlayerStateId::KAZOOIE_SWIM_DRONE => Some(states::kazooie::swim::drone_hook::<W>(script)),
        states::crouch::ids::KAZOOIE_EGG_BEAK => Some(
            states::kazooie::egg_fire::kazooie_egg_head_hook::<W>(script),
        ),
        states::crouch::ids::KAZOOIE_EGG_REAR => {
            Some(states::kazooie::egg_fire::kazooie_egg_ass_hook::<W>(script))
        }
        PlayerStateId::SPLIT_UP_RECOIL_FORWARD => {
            states::split_up::recoil_forward_hook::<W>(script)
        }
        PlayerStateId::SPLIT_UP_RECOIL_BACK => states::split_up::recoil_back_hook::<W>(script),
        PlayerStateId::BEE_REST => transformations::bee::states::ground::rest_hook::<W>(script),
        states::crouch::ids::PACK_JUMP => Some(states::banjo::flip::banjo_flip_hook::<W>(script)),
        states::banjo::swim::ids::BANJO_DIVE => states::banjo::swim::dive_hook::<W>(script),
        states::banjo::sack_pack::ids::SACK_PACK_DRONE => {
            Some(states::banjo::sack_pack::sack_pack_drone_hook::<W>(script))
        }
        states::taxi_pack::ids::TAXI_PACK_HOVER => {
            Some(states::taxi_pack::taxi_pack_hover_hook::<W>(script))
        }
        PlayerStateId::GOLDEN_GOLIATH_REST => {
            transformations::golden_goliath::rest_hook::<W>(script)
        }
        PlayerStateId::TALON_TROT_FALL => {
            states::talon_trot::movement::talon_trot_fall_hook::<W>(script)
        }
        states::jump::SPLAT_STATE => Some(states::splat::splat_hook::<W>(script)),
        PlayerStateId::REST_LOCKED => Some(states::rest::rest_locked_hook::<W>(script)),
        PlayerStateId::REST_LISTENING => Some(states::rest::rest_listening_hook::<W>(script)),
        PlayerStateId::REST_WAITING => Some(states::rest::rest_waiting_hook::<W>(script)),
        PlayerStateId::FLIGHT_LOCKED => Some(states::fly::flight_locked_hook::<W>(script)),
        states::swim::ids::SWIM_REST => Some(states::swim::swim_rest_hook::<W>(script)),
        PlayerStateId::DIVE_LOCKED => states::swim_underwater::locked::hook::<W>(script),
        PlayerStateId::TALON_TROT_REST => {
            states::talon_trot::situations::talon_trot_rest_hook::<W>(script)
        }
        states::walk::STICKY_STATE => Some(states::walk::walk_sticky_hook::<W>(script)),
        PlayerStateId::TALON_TROT_KNOCKED => {
            states::talon_trot::situations::talon_trot_knocked_hook::<W>(script)
        }
        PlayerStateId::RIDE_CHUFFY => states::ride::ride_hook::<W>(script),
        states::banjo::sack_pack::ids::SACK_PACK_OW => {
            Some(states::banjo::sack_pack::sack_pack_ow_hook::<W>(script))
        }
        states::banjo::sack_pack::ids::SACK_PACK_OW_HEAVY => Some(
            states::banjo::sack_pack::sack_pack_ow_heavy_hook::<W>(script),
        ),
        PlayerStateId::DIVE_HURT => states::swim_underwater::hurt::hook::<W>(script),
        states::banjo::sack_pack::ids::SACK_PACK_REST => {
            Some(states::banjo::sack_pack::sack_pack_rest_hook::<W>(script))
        }
        states::swim_underwater::ids::BANJO_DIVE_PADDLE => {
            states::banjo::swim::paddle_hook::<W>(script)
        }
        states::banjo::swim::ids::BANJO_DIVE_FASTER => {
            states::banjo::swim::paddle_faster_hook::<W>(script)
        }
        PlayerStateId::SUBMARINE_KNOCKED => {
            transformations::submarine::states::knocked_hook::<W>(script)
        }
        states::kazooie::talon_torpedo::BANJO_AFTER_REJOIN => {
            states::swim_underwater::pose::hook::<W>(script)
        }
        PlayerStateId::BEE_IDLE => transformations::bee::states::ground::idle_hook::<W>(script),
        PlayerStateId::BEE_WALK => transformations::bee::states::ground::walk_hook::<W>(script),
        PlayerStateId::BEE_JUMP => transformations::bee::states::ground::jump_hook::<W>(script),
        PlayerStateId::BEE_FALL => transformations::bee::states::ground::fall_hook::<W>(script),
        PlayerStateId::BEE_OW => transformations::bee::states::ground::ow_hook::<W>(script),
        PlayerStateId::BEE_DIE => transformations::bee::states::ground::die_hook::<W>(script),
        PlayerStateId::BEE_TAKE_OFF => {
            transformations::bee::states::fly::take_off_hook::<W>(script)
        }
        PlayerStateId::BEE_FLY => transformations::bee::states::fly::fly_hook::<W>(script),
        PlayerStateId::BEE_FLY_REST => {
            transformations::bee::states::fly::fly_rest_hook::<W>(script)
        }
        PlayerStateId::WASHER_BOUNCE => {
            transformations::washing_machine::states::bounce::bounce_hook::<W>(script)
        }
        states::kazooie::ids::KAZOOIE_REST => {
            Some(states::kazooie::idle::kazooie_rest_hook::<W>(script))
        }
        states::banjo::swim::ids::BANJO_DIVE_FASTEST => {
            states::banjo::swim::paddle_fastest_hook::<W>(script)
        }
        states::fly::ids::FLIGHT_HIT => Some(states::fly::flight_hit_hook::<W>(script)),
        PlayerStateId::WASHER_REST => {
            transformations::washing_machine::states::rest::rest_hook::<W>(script)
        }
        states::kazooie::ids::KAZOOIE_DRONE => {
            Some(states::kazooie::idle::kazooie_drone_hook::<W>(script))
        }
        PlayerStateId::CLOCKWORK_DETONATE => {
            transformations::clockwork_kazooie::states::detonate_hook::<W>(script)
        }
        PlayerStateId::CLAW_CLAMBER_JUMP => {
            states::talon_trot::shoes::claw_clamber_jump_hook::<W>(script)
        }
        states::swim::ids::SWIM_DRONE => Some(states::swim::swim_drone_hook::<W>(script)),
        PlayerStateId::DIVE_DRONE => states::swim_underwater::drone::hook::<W>(script),
        PlayerStateId::DRONE => Some(states::stand::stand_drone_hook::<W>(script)),
        PlayerStateId::FLIGHT_DRONE => Some(states::fly::flight_drone_hook::<W>(script)),
        PlayerStateId::TALON_TROT_DRONE => {
            states::talon_trot::situations::talon_trot_drone_hook::<W>(script)
        }
        states::wading_boots::ids::WADING_BOOTS_DRONE => {
            Some(states::wading_boots::drone_hook::<W>(script))
        }
        PlayerStateId::SPRINGY_STEP_JUMP => {
            states::talon_trot::shoes::springy_step_jump_hook::<W>(script)
        }
        PlayerStateId::BEE_DRONE => {
            transformations::bee::states::ground::bee_drone_hook::<W>(script)
        }
        PlayerStateId::CLIMB_LOCKED => Some(states::climb::climb_locked_hook::<W>(script)),
        states::carry::CARRY_WALK => Some(states::carry::carry_walk_hook::<W>(script)),
        PlayerStateId::CARRY_REST => Some(states::carry::carry_rest_hook::<W>(script)),
        states::first_person::states::DETONATE => states::first_person::detonate_hook::<W>(script),
        PlayerStateId::DIVE_BOUNCE => states::swim_underwater::bounce::hook::<W>(script),
        PlayerStateId::BEE_BUMP => transformations::bee::states::ground::bump_hook::<W>(script),
        PlayerStateId::WONDERWING_DRONE => states::wonderwing::wonderwing_drone_hook::<W>(script),
        PlayerStateId::WONDERWING_REST => states::wonderwing::wonderwing_rest_hook::<W>(script),
        states::ledge_hang::HANG_STATE => Some(states::ledge_hang::ledge_hang_hook::<W>(script)),
        states::ledge_hang::SHIMMY_STATE => Some(states::ledge_hang::shimmy_hook::<W>(script)),
        states::flap_flip::LEDGE_GRIP_STATE => {
            Some(states::ledge_hang::ledge_grab_hook::<W>(script))
        }
        states::ledge_hang::ATTACK_STATE => {
            Some(states::ledge_hang::ledge_attack_hook::<W>(script))
        }
        states::ledge_hang::PULL_UP_STATE => Some(states::ledge_hang::pull_up_hook::<W>(script)),
        PlayerStateId::STONY_DEATH => transformations::stony::death_hook::<W>(script),
        PlayerStateId::STONY_DRONE => transformations::stony::drone_hook::<W>(script),
        PlayerStateId::STONY_FALL => transformations::stony::fall_hook::<W>(script),
        PlayerStateId::STONY_JUMP => transformations::stony::jump_hook::<W>(script),
        PlayerStateId::STONY_SPIN_OUT => transformations::stony::spin_out_hook::<W>(script),
        PlayerStateId::STONY_KNOCKBACK => transformations::stony::knockback_hook::<W>(script),
        PlayerStateId::STONY_REST => transformations::stony::rest_hook::<W>(script),
        PlayerStateId::STONY_WALK => transformations::stony::walk_hook::<W>(script),
        PlayerStateId::STONY_IDLE => transformations::stony::idle_hook::<W>(script),
        PlayerStateId::STONY_DASH => transformations::stony::dash_hook::<W>(script),
        PlayerStateId::STONY_KICKED => transformations::stony::kicked_hook::<W>(script),
        states::beak_buster::BILL_DRILL_STATE => {
            Some(states::bill_drill::bill_drill_hook::<W>(script))
        }
        PlayerStateId::RIDE => states::ride::ride_hand_cart_hook::<W>(script),
        PlayerStateId::SPLIT_UP_HANDOVER => states::split_up::split_up_handover_hook::<W>(script),
        PlayerStateId::SPLIT_UP_BANJO => states::split_up::split_up_banjo_hook::<W>(script),
        PlayerStateId::SPLIT_UP_KAZOOIE => states::split_up::split_up_kazooie_hook::<W>(script),
        states::kazooie::ids::KAZOOIE_IDLE => {
            Some(states::kazooie::idle::kazooie_idle_hook::<W>(script))
        }
        states::kazooie::ids::KAZOOIE_WALK => {
            Some(states::kazooie::walk::kazooie_walk_hook::<W>(script))
        }
        states::kazooie::ids::KAZOOIE_JUMP => {
            Some(states::kazooie::jump::kazooie_jump_hook::<W>(script))
        }
        states::kazooie::ids::KAZOOIE_GLIDE => {
            Some(states::kazooie::glide::glide_hook::<W>(script))
        }
        PlayerStateId::DIVE_SPIN => states::swim_underwater::spin::hook::<W>(script),
        PlayerStateId::BEE_FLY_OW => transformations::bee::states::fly::fly_ow_hook::<W>(script),
        states::kazooie::shock_jump::KAZOOIE_SHOCK_JUMP => Some(
            states::kazooie::shock_jump::kazooie_shock_jump_hook::<W>(script),
        ),
        states::kazooie::ids::KAZOOIE_WING_WHACK => Some(
            states::kazooie::wing_whack::kazooie_wing_whack_hook::<W>(script),
        ),
        states::kazooie::ids::KAZOOIE_SHOCK_BOUNCE => Some(
            states::kazooie::shock_jump::kazooie_shock_bounce_hook::<W>(script),
        ),
        states::kazooie::ids::KAZOOIE_AIR_WING_WHACK => {
            Some(states::kazooie::wing_whack::kazooie_air_wing_whack_hook::<W>(script))
        }
        states::crouch::ids::KAZOOIE_WING_WHACK => {
            Some(states::kazooie::hatch::kazooie_hatch_hook::<W>(script))
        }
        states::kazooie::ids::KAZOOIE_LEG_SPRING => Some(
            states::kazooie::leg_spring::kazooie_leg_spring_hook::<W>(script),
        ),
        states::kazooie::ids::KAZOOIE_RUN => {
            Some(states::kazooie::walk::kazooie_run_hook::<W>(script))
        }
        states::first_person::states::RAISE => states::first_person::raise_hook::<W>(script),
        crate::actors::player::lifecycle::spawn::ARRIVAL_STATE_FIRST_PERSON => {
            states::first_person::lower_hook::<W>(script)
        }
        states::first_person::states::IDLE => states::first_person::idle_hook::<W>(script),
        crate::actors::player::lifecycle::spawn::ARRIVAL_STATE_FIRST_PERSON_SWITCH => {
            states::first_person::raised_hook::<W>(script)
        }
        states::first_person::states::BEGIN => states::first_person::begin_hook::<W>(script),
        states::first_person::states::DRONE => states::first_person::drone_hook::<W>(script),
        states::first_person::states::DRONE_LOWERED => {
            states::first_person::drone_lowered_hook::<W>(script)
        }
        states::first_person::states::REST => states::first_person::rest_hook::<W>(script),
        states::first_person::states::LOCKED => states::first_person::locked_hook::<W>(script),
        states::first_person::states::WALK => states::first_person::walk_hook::<W>(script),
        states::first_person::states::DASH => states::first_person::dash_hook::<W>(script),
        states::first_person::states::HEAVY_FIRE => {
            states::first_person::heavy_fire_hook::<W>(script)
        }
        states::first_person::states::CLOCKWORK_WAIT => {
            states::first_person::clockwork_wait_hook::<W>(script)
        }
        states::first_person::states::FIRE => states::first_person::fire_hook::<W>(script),
        states::first_person::states::FROZEN => states::first_person::frozen_hook::<W>(script),
        states::first_person::states::HURT => states::first_person::hurt_hook::<W>(script),
        states::first_person::states::DIE => states::first_person::die_hook::<W>(script),
        states::first_person::states::DIE_HEAVY => {
            states::first_person::die_heavy_hook::<W>(script)
        }
        states::crouch::ids::KAZOOIE_CROUCH => {
            Some(states::kazooie::crouch::kazooie_crouch_hook::<W>(script))
        }
        states::kazooie::ids::KAZOOIE_LAND => {
            Some(states::kazooie::idle::kazooie_land_hook::<W>(script))
        }
        states::crouch::ids::KAZOOIE_FALL => {
            Some(states::kazooie::jump::kazooie_fall_hook::<W>(script))
        }
        states::kazooie::ids::KAZOOIE_TUMBLE => {
            Some(states::kazooie::jump::kazooie_tumble_hook::<W>(script))
        }
        states::kazooie::ids::KAZOOIE_DROP => {
            Some(states::kazooie::jump::kazooie_drop_hook::<W>(script))
        }
        PlayerStateId::PACK_WHACK => Some(states::banjo::pack_whack::pack_whack_hook::<W>(script)),
        PlayerStateId::MUMBO_IDLE => transformations::mumbo::states::idle::idle_hook::<W>(script),
        PlayerStateId::MUMBO_WALK => transformations::mumbo::states::walk::walk_hook::<W>(script),
        PlayerStateId::MUMBO_RUN => transformations::mumbo::states::walk::run_hook::<W>(script),
        PlayerStateId::MUMBO_JUMP => transformations::mumbo::states::jump::jump_hook::<W>(script),
        PlayerStateId::MUMBO_FALL => transformations::mumbo::states::fall::fall_hook::<W>(script),
        PlayerStateId::MUMBO_OW => transformations::mumbo::states::ow::ow_hook::<W>(script),
        PlayerStateId::MUMBO_DIE => transformations::mumbo::states::die::die_hook::<W>(script),
        PlayerStateId::MUMBO_BUMP => transformations::mumbo::states::ow::bump_hook::<W>(script),
        states::swim_underwater::ids::DIVE_WAIT => states::swim_underwater::wait::hook::<W>(script),
        PlayerStateId::MUMBO_SOMERSAULT => {
            transformations::mumbo::states::somersault::somersault_hook::<W>(script)
        }
        PlayerStateId::MUMBO_LAND => transformations::mumbo::states::idle::land_hook::<W>(script),
        PlayerStateId::MUMBO_SWIM_IDLE => {
            transformations::mumbo::states::swim::idle_hook::<W>(script)
        }
        transformations::mumbo::states::swim::MUMBO_SWIM_PADDLE => {
            transformations::mumbo::states::swim::paddle_hook::<W>(script)
        }
        PlayerStateId::MUMBO_SWIM_REST => {
            transformations::mumbo::states::swim::rest_hook::<W>(script)
        }
        PlayerStateId::MUMBO_SWIM_DRONE => {
            transformations::mumbo::states::swim::drone_hook::<W>(script)
        }
        PlayerStateId::MUMBO_SWIM_ENTRY => {
            transformations::mumbo::states::swim::entry_hook::<W>(script)
        }
        PlayerStateId::MUMBO_DRONE => {
            transformations::mumbo::states::drone::drone_hook::<W>(script)
        }
        PlayerStateId::MUMBO_REST => transformations::mumbo::states::rest::rest_hook::<W>(script),
        PlayerStateId::MUMBO_WAND_ATTACK => {
            transformations::mumbo::states::wand_attack::attack_hook::<W>(script)
        }
        PlayerStateId::GOLDEN_GOLIATH_RETURN => {
            transformations::golden_goliath::return_hook::<W>(script)
        }
        PlayerStateId::GOLDEN_GOLIATH_IDLE => {
            transformations::golden_goliath::idle_hook::<W>(script)
        }
        PlayerStateId::GOLDEN_GOLIATH_WALK => {
            transformations::golden_goliath::walk_hook::<W>(script)
        }
        PlayerStateId::GOLDEN_GOLIATH_JUMP => {
            transformations::golden_goliath::jump_hook::<W>(script)
        }
        PlayerStateId::GOLDEN_GOLIATH_KICK => {
            transformations::golden_goliath::kick_hook::<W>(script)
        }
        PlayerStateId::GOLDEN_GOLIATH_TIMEOUT => {
            transformations::golden_goliath::timeout_hook::<W>(script)
        }
        PlayerStateId::GOLDEN_GOLIATH_DRONE => {
            transformations::golden_goliath::drone_hook::<W>(script)
        }
        PlayerStateId::MUMBO_SPLAT => {
            transformations::mumbo::states::splat::splat_hook::<W>(script)
        }
        PlayerStateId::KAZOOIE_OW => Some(states::kazooie::ow::kazooie_ow_hook::<W>(script)),
        states::kazooie::fly::flight_ids::KAZOOIE_KNOCKED_OUT => {
            Some(states::kazooie::die::kazooie_die_hook::<W>(script))
        }
        PlayerStateId::DIE_LANDING => Some(states::die::die_landing_hook::<W>(script)),
        PlayerStateId::DIE_FALLING => Some(states::die::die_falling_hook::<W>(script)),
        PlayerStateId::DETONATOR_DIE => transformations::detonator::states::die_hook::<W>(script),
        PlayerStateId::DETONATOR_DRONE => {
            transformations::detonator::states::drone_hook::<W>(script)
        }
        PlayerStateId::DETONATOR_FALL => transformations::detonator::states::fall_hook::<W>(script),
        PlayerStateId::DETONATOR_JUMP => transformations::detonator::states::jump_hook::<W>(script),
        PlayerStateId::DETONATOR_HOP => transformations::detonator::states::hop_hook::<W>(script),
        PlayerStateId::DETONATOR_KNOCKBACK => {
            transformations::detonator::states::knockback_hook::<W>(script)
        }
        PlayerStateId::DETONATOR_BOUNCE => {
            transformations::detonator::states::bounce_hook::<W>(script)
        }
        PlayerStateId::DETONATOR_REST => transformations::detonator::states::rest_hook::<W>(script),
        PlayerStateId::DETONATOR_IDLE => transformations::detonator::states::idle_hook::<W>(script),
        PlayerStateId::DETONATOR_DETONATE_AT_TARGET => {
            transformations::detonator::states::detonate_at_target_hook::<W>(script)
        }
        PlayerStateId::DETONATOR_DETONATE => {
            transformations::detonator::states::detonate_hook::<W>(script)
        }
        PlayerStateId::DETONATOR_TREAD_WATER => {
            transformations::vehicle_swim::detonator_tread_hook::<W>(script)
        }
        PlayerStateId::DETONATOR_SWIM => {
            transformations::vehicle_swim::detonator_swim_hook::<W>(script)
        }
        PlayerStateId::DETONATOR_SINK => {
            transformations::vehicle_swim::detonator_sink_hook::<W>(script)
        }
        PlayerStateId::VAN_DIE => transformations::van::states::die_hook::<W>(script),
        PlayerStateId::VAN_DRONE => transformations::van::states::drone_hook::<W>(script),
        PlayerStateId::VAN_FALL => transformations::van::states::fall_hook::<W>(script),
        PlayerStateId::VAN_JUMP => transformations::van::states::jump_hook::<W>(script),
        PlayerStateId::VAN_DRIVE => transformations::van::states::drive_hook::<W>(script),
        PlayerStateId::VAN_KNOCKBACK => transformations::van::states::knockback_hook::<W>(script),
        PlayerStateId::VAN_BOUNCE => transformations::van::states::bounce_hook::<W>(script),
        PlayerStateId::VAN_REST => transformations::van::states::rest_hook::<W>(script),
        PlayerStateId::VAN_IDLE => transformations::van::states::idle_hook::<W>(script),
        PlayerStateId::VAN_TREAD_WATER => {
            transformations::vehicle_swim::van_tread_hook::<W>(script)
        }
        PlayerStateId::VAN_SWIM => transformations::vehicle_swim::van_swim_hook::<W>(script),
        PlayerStateId::VAN_SINK => transformations::vehicle_swim::van_sink_hook::<W>(script),
        PlayerStateId::MUMBO_CAST_SPELL => {
            transformations::mumbo::states::cast_spell::cast_hook::<W>(script)
        }
        PlayerStateId::CRASH_OUT => Some(states::crash_out::crash_out_hook::<W>(script)),
        PlayerStateId::CHOKE_DIE => Some(states::choke_die::choke_die_hook::<W>(script)),
        PlayerStateId::VAN_FEED_COIN_BOX => {
            transformations::van::states::feed_coin_box_hook::<W>(script)
        }
        states::taxi_pack::ids::TAXI_PACK_OPEN => {
            Some(states::taxi_pack::taxi_pack_open_hook::<W>(script))
        }
        states::taxi_pack::ids::TAXI_PACK_WALK => {
            Some(states::taxi_pack::taxi_pack_walk_hook::<W>(script))
        }
        states::taxi_pack::ids::TAXI_PACK_PICK_UP => {
            Some(states::taxi_pack::taxi_pack_pick_up_hook::<W>(script))
        }
        states::taxi_pack::ids::TAXI_PACK_IDLE => {
            Some(states::taxi_pack::taxi_pack_idle_hook::<W>(script))
        }
        states::taxi_pack::ids::TAXI_PACK_JUMP => {
            Some(states::taxi_pack::taxi_pack_jump_hook::<W>(script))
        }
        states::taxi_pack::ids::TAXI_PACK_CLOSE => {
            Some(states::taxi_pack::taxi_pack_close_hook::<W>(script))
        }
        states::taxi_pack::ids::TAXI_PACK_DROP_OFF => {
            Some(states::taxi_pack::taxi_pack_drop_off_hook::<W>(script))
        }
        states::taxi_pack::ids::TAXI_PACK_UNLOAD => {
            Some(states::taxi_pack::taxi_pack_unload_hook::<W>(script))
        }
        PlayerStateId::RIDE_THIRD => states::ride::ride_scripted_hook::<W>(script),
        PlayerStateId::RIDE_FOURTH => states::ride::ride_flying_saucer_hook::<W>(script),
        PlayerStateId::SUBMARINE_CRUISE => {
            transformations::submarine::states::cruise_hook::<W>(script)
        }
        PlayerStateId::SUBMARINE_SPIN_OUT => {
            transformations::submarine::states::spin_out_hook::<W>(script)
        }
        PlayerStateId::SUBMARINE_DEATH => {
            transformations::submarine::states::death_hook::<W>(script)
        }
        PlayerStateId::SUBMARINE_REST => transformations::submarine::states::rest_hook::<W>(script),
        PlayerStateId::SUBMARINE_DRONE => {
            transformations::submarine::states::drone_hook::<W>(script)
        }
        PlayerStateId::SUBMARINE_IDLE => transformations::submarine::states::idle_hook::<W>(script),
        PlayerStateId::CLOCKWORK_LAND => {
            transformations::clockwork_kazooie::states::land_hook::<W>(script)
        }
        PlayerStateId::CLOCKWORK_FALL => {
            transformations::clockwork_kazooie::states::fall_hook::<W>(script)
        }
        PlayerStateId::CLOCKWORK_JUMP => {
            transformations::clockwork_kazooie::states::jump_hook::<W>(script)
        }
        PlayerStateId::CLOCKWORK_WALK => {
            transformations::clockwork_kazooie::states::walk_hook::<W>(script)
        }
        PlayerStateId::CLOCKWORK_IDLE => {
            transformations::clockwork_kazooie::states::idle_hook::<W>(script)
        }
        PlayerStateId::CLOCKWORK_REST => {
            transformations::clockwork_kazooie::states::rest_hook::<W>(script)
        }
        PlayerStateId::CLOCKWORK_DRONE => {
            transformations::clockwork_kazooie::states::drone_hook::<W>(script)
        }
        states::first_person::states::CLOCKWORK => {
            states::first_person::clockwork_hook::<W>(script)
        }
        PlayerStateId::KAZOOIE_OW_HEAVY => {
            Some(states::kazooie::ow::kazooie_ow_heavy_hook::<W>(script))
        }
        PlayerStateId::TREX_SMALL_LANDING => {
            transformations::trex::states::small::landing_hook::<W>(script)
        }
        PlayerStateId::TREX_SMALL_DEATH => {
            transformations::trex::states::small::death_hook::<W>(script)
        }
        PlayerStateId::TREX_SMALL_DRONE => {
            transformations::trex::states::small::drone_hook::<W>(script)
        }
        PlayerStateId::TREX_SMALL_FALL => {
            transformations::trex::states::small::fall_hook::<W>(script)
        }
        PlayerStateId::TREX_SMALL_JUMP => {
            transformations::trex::states::small::jump_hook::<W>(script)
        }
        PlayerStateId::TREX_SMALL_FLINCH => {
            transformations::trex::states::small::flinch_hook::<W>(script)
        }
        PlayerStateId::TREX_SMALL_KNOCKBACK => {
            transformations::trex::states::small::knockback_hook::<W>(script)
        }
        PlayerStateId::TREX_SMALL_REST => {
            transformations::trex::states::small::rest_hook::<W>(script)
        }
        PlayerStateId::TREX_SMALL_ROAR => {
            transformations::trex::states::small::roar_hook::<W>(script)
        }
        PlayerStateId::TREX_SMALL_RUN => {
            transformations::trex::states::small::run_hook::<W>(script)
        }
        PlayerStateId::TREX_SMALL_IDLE => {
            transformations::trex::states::small::idle_hook::<W>(script)
        }
        PlayerStateId::TREX_SMALL_WALK => {
            transformations::trex::states::small::walk_hook::<W>(script)
        }
        PlayerStateId::TREX_LARGE_LANDING => {
            transformations::trex::states::large::landing_hook::<W>(script)
        }
        PlayerStateId::TREX_LARGE_DEATH => {
            transformations::trex::states::large::death_hook::<W>(script)
        }
        PlayerStateId::TREX_LARGE_DRONE => {
            transformations::trex::states::large::drone_hook::<W>(script)
        }
        PlayerStateId::TREX_LARGE_FALL => {
            transformations::trex::states::large::fall_hook::<W>(script)
        }
        PlayerStateId::TREX_LARGE_JUMP => {
            transformations::trex::states::large::jump_hook::<W>(script)
        }
        PlayerStateId::TREX_LARGE_FLINCH => {
            transformations::trex::states::large::flinch_hook::<W>(script)
        }
        PlayerStateId::TREX_LARGE_KNOCKBACK => {
            transformations::trex::states::large::knockback_hook::<W>(script)
        }
        PlayerStateId::TREX_LARGE_REST => {
            transformations::trex::states::large::rest_hook::<W>(script)
        }
        PlayerStateId::TREX_LARGE_ROAR => {
            transformations::trex::states::large::roar_hook::<W>(script)
        }
        PlayerStateId::TREX_LARGE_RUN => {
            transformations::trex::states::large::run_hook::<W>(script)
        }
        PlayerStateId::TREX_LARGE_IDLE => {
            transformations::trex::states::large::idle_hook::<W>(script)
        }
        PlayerStateId::TREX_LARGE_WALK => {
            transformations::trex::states::large::walk_hook::<W>(script)
        }
        states::kazooie::talon_torpedo::ids::KAZOOIE_TORPEDO_START => {
            Some(states::kazooie::talon_torpedo::talon_torpedo_start_hook::<W>(script))
        }
        states::kazooie::talon_torpedo::ids::KAZOOIE_TORPEDO => Some(
            states::kazooie::talon_torpedo::talon_torpedo_hook::<W>(script),
        ),
        states::kazooie::talon_torpedo::ids::KAZOOIE_TORPEDO_REST => {
            Some(states::kazooie::talon_torpedo::talon_torpedo_rest_hook::<W>(script))
        }
        states::kazooie::talon_torpedo::ids::KAZOOIE_TORPEDO_DRONE => {
            Some(states::kazooie::talon_torpedo::talon_torpedo_drone_hook::<W>(script))
        }
        states::swim_underwater::ids::DIVE_SPLIT_UP => {
            states::swim_underwater::split_up::hook::<W>(script)
        }
        states::kazooie::talon_torpedo::ids::KAZOOIE_TORPEDO_RETURN => {
            Some(states::kazooie::talon_torpedo::talon_torpedo_return_hook::<W>(script))
        }
        states::kazooie::talon_torpedo::ids::KAZOOIE_TORPEDO_BOOST => {
            Some(states::kazooie::talon_torpedo::talon_torpedo_boost_hook::<W>(script))
        }
        states::kazooie::talon_torpedo::ids::KAZOOIE_TORPEDO_SPIN => {
            Some(states::kazooie::talon_torpedo::talon_torpedo_spin_hook::<W>(script))
        }
        states::kazooie::glide::glide_ids::KAZOOIE_GLIDE_KNOCKBACK => {
            Some(states::kazooie::glide::knockback_hook::<W>(script))
        }
        states::kazooie::ids::FEATHERY_FLAP => {
            Some(states::kazooie::glide::feathery_flap_hook::<W>(script))
        }
        states::crouch::ids::KAZOOIE_SWIM => Some(states::kazooie::swim::idle_hook::<W>(script)),
        states::kazooie::swim::swim_ids::KAZOOIE_SWIM_PADDLE => {
            Some(states::kazooie::swim::paddle_hook::<W>(script))
        }
        states::kazooie::swim::swim_ids::KAZOOIE_SWIM_ONE_SHOT => {
            Some(states::kazooie::swim::one_shot_hook::<W>(script))
        }
        states::kazooie::ids::FALL_INTO_WATER => {
            Some(states::kazooie::swim::entry_hook::<W>(script))
        }
        states::kazooie::ids::KAZOOIE_TAKE_OFF => {
            Some(states::kazooie::fly::take_off_hook::<W>(script))
        }
        states::kazooie::fly::flight_ids::KAZOOIE_FLY => {
            Some(states::kazooie::fly::fly_hook::<W>(script))
        }
        states::banjo::sack_pack::ids::SACK_PACK_ENTER => {
            Some(states::banjo::sack_pack::sack_pack_enter_hook::<W>(script))
        }
        states::banjo::sack_pack::ids::SACK_PACK_LEAVE => {
            Some(states::banjo::sack_pack::sack_pack_leave_hook::<W>(script))
        }
        states::banjo::sack_pack::ids::SACK_PACK_IDLE => {
            Some(states::banjo::sack_pack::sack_pack_idle_hook::<W>(script))
        }
        states::banjo::sack_pack::ids::SACK_PACK_HOP => {
            Some(states::banjo::sack_pack::sack_pack_hop_hook::<W>(script))
        }
        states::banjo::sack_pack::ids::SACK_PACK_FLOAT => {
            Some(states::banjo::sack_pack::sack_pack_float_hook::<W>(script))
        }
        states::kazooie::talon_torpedo::ids::KAZOOIE_TORPEDO_HURT => {
            Some(states::kazooie::talon_torpedo::talon_torpedo_hurt_hook::<W>(script))
        }
        states::banjo::sack_pack::ids::SACK_PACK_JUMP => {
            Some(states::banjo::sack_pack::sack_pack_jump_hook::<W>(script))
        }
        states::banjo::shack_pack::ids::SHACK_PACK_ENTER => Some(
            states::banjo::shack_pack::shack_pack_enter_hook::<W>(script),
        ),
        states::banjo::shack_pack::ids::SHACK_PACK_LEAVE => Some(
            states::banjo::shack_pack::shack_pack_leave_hook::<W>(script),
        ),
        states::banjo::shack_pack::ids::SHACK_PACK_IDLE => {
            Some(states::banjo::shack_pack::shack_pack_idle_hook::<W>(script))
        }
        states::banjo::shack_pack::ids::SHACK_PACK_WALK => {
            Some(states::banjo::shack_pack::shack_pack_walk_hook::<W>(script))
        }
        states::banjo::shack_pack::ids::SHACK_PACK_JUMP => {
            Some(states::banjo::shack_pack::shack_pack_jump_hook::<W>(script))
        }
        states::banjo::snooze_pack::ids::SNOOZE_PACK_SLEEP => Some(
            states::banjo::snooze_pack::snooze_pack_sleep_hook::<W>(script),
        ),
        states::banjo::snooze_pack::ids::SNOOZE_PACK_CRAWL => Some(
            states::banjo::snooze_pack::snooze_pack_crawl_hook::<W>(script),
        ),
        states::banjo::snooze_pack::ids::SNOOZE_PACK_ENTER => Some(
            states::banjo::snooze_pack::snooze_pack_enter_hook::<W>(script),
        ),
        states::banjo::snooze_pack::ids::SNOOZE_PACK_LEAVE => Some(
            states::banjo::snooze_pack::snooze_pack_leave_hook::<W>(script),
        ),
        states::kazooie::fly::flight_ids::KAZOOIE_FLIGHT_BOUNCE => {
            Some(states::kazooie::fly::flight_bounce_hook::<W>(script))
        }
        states::kazooie::fly::flight_ids::KAZOOIE_BEAK_BOMB => {
            Some(states::kazooie::fly::beak_bomb_hook::<W>(script))
        }
        states::kazooie::fly::flight_ids::KAZOOIE_RECOVERY => {
            Some(states::kazooie::fly::recovery_hook::<W>(script))
        }
        states::kazooie::ids::AFTER_TUMBLE => Some(states::kazooie::fly::crash_hook::<W>(script)),
        states::kazooie::fly::flight_ids::KAZOOIE_BONK => {
            Some(states::kazooie::fly::bonk_hook::<W>(script))
        }
        PlayerStateId::KAZOOIE_FLIGHT_LOCKED => {
            Some(states::kazooie::fly::flight_locked_hook::<W>(script))
        }
        states::kazooie::fly::flight_ids::KAZOOIE_FLIGHT_HIT => {
            Some(states::kazooie::fly::flight_hit_hook::<W>(script))
        }
        PlayerStateId::KAZOOIE_FLIGHT_DRONE => {
            Some(states::kazooie::fly::flight_drone_hook::<W>(script))
        }
        PlayerStateId::CLAW_CLAMBER_IDLE => {
            states::talon_trot::shoes::claw_clamber_idle_hook::<W>(script)
        }
        PlayerStateId::CLAW_CLAMBER_WALK => {
            states::talon_trot::shoes::claw_clamber_walk_hook::<W>(script)
        }
        PlayerStateId::SNOWBALL_IDLE => {
            transformations::snowball::states::idle::idle_hook::<W>(script)
        }
        PlayerStateId::SNOWBALL_ROLL => {
            transformations::snowball::states::roll::roll_hook::<W>(script)
        }
        PlayerStateId::SNOWBALL_JUMP => {
            transformations::snowball::states::jump::jump_hook::<W>(script)
        }
        PlayerStateId::SNOWBALL_FALL => {
            transformations::snowball::states::fall::fall_hook::<W>(script)
        }
        PlayerStateId::SNOWBALL_SPIN_OUT => {
            transformations::snowball::states::spin_out::spin_out_hook::<W>(script)
        }
        PlayerStateId::SNOWBALL_DIE => {
            transformations::snowball::states::die::die_hook::<W>(script)
        }
        PlayerStateId::SNOWBALL_DRONE => {
            transformations::snowball::states::drone::drone_hook::<W>(script)
        }
        PlayerStateId::SNOWBALL_BOUNCE => {
            transformations::snowball::states::bounce::bounce_hook::<W>(script)
        }
        PlayerStateId::SNOWBALL_REST => {
            transformations::snowball::states::rest::rest_hook::<W>(script)
        }
        states::kazooie::ids::KAZOOIE_SPRINGY_STEP_JUMP => {
            Some(states::kazooie::springy_step_shoes::kazooie_springy_jump_hook::<W>(script))
        }
        states::kazooie::claw_clamber_boots::KAZOOIE_CLAMBER_IDLE => {
            Some(states::kazooie::claw_clamber_boots::kazooie_clamber_idle_hook::<W>(script))
        }
        states::kazooie::claw_clamber_boots::KAZOOIE_CLAMBER_WALK => {
            Some(states::kazooie::claw_clamber_boots::kazooie_clamber_walk_hook::<W>(script))
        }
        states::flamethrower::BREEGULL_BASH => {
            Some(states::breegull_bash::breegull_bash_hook::<W>(script))
        }
        PlayerStateId::FLAMETHROWER => Some(states::flamethrower::flamethrower_hook::<W>(script)),
        states::flamethrower::KAZOOIE_FLAMETHROWER => {
            Some(states::kazooie::flamethrower::kazooie_flamethrower_hook::<W>(script))
        }
        PlayerStateId::BEE_FLY_BONK => {
            transformations::bee::states::fly::fly_bonk_hook::<W>(script)
        }
        states::kazooie::glide::glide_ids::KAZOOIE_GLIDE_LOCKED => {
            Some(states::kazooie::glide::glide_locked_hook::<W>(script))
        }
        states::kazooie::glide::glide_ids::KAZOOIE_GLIDE_DRONE => {
            Some(states::kazooie::glide::glide_drone_hook::<W>(script))
        }
        PlayerStateId::LEDGE_REST => Some(states::ledge_hang::ledge_rest_hook::<W>(script)),
        // The rows without a getter (0, 0x0B, 0x52, 0x5A, 0xD3 to 0xD5, 0xE2, 0xE3, the terminator 0xFFFF)
        // and the ids the table lacks.
        _ => None,
    }
}
