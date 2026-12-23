//! Banjo and Kazooie and every other playable character, as one component
//! system (ARCHITECTURE §4.1).
//!
//! Nothing is ported here yet. The TUs this module receives are listed under
//! `bt_game::actors::player` in `docs/TU_MAP.md` and `docs/TU_MAP_OVERLAYS.md`.

pub mod abilities;
pub mod api;
pub mod appearance;
pub mod collision;
pub mod effects;
pub mod input;
pub mod lifecycle;
pub mod movement;
pub mod party;
pub mod state_machine;
pub mod states;
pub mod vitals;

use crate::actors::framework::markers::MarkerId;
use crate::actors::player::abilities::AttackState;
use crate::actors::player::abilities::carry::Carry;
use crate::actors::player::abilities::deathmatch_ammo::{DeathmatchAmmo, DeathmatchCycle};
use crate::actors::player::abilities::egg_selection::EggLists;
use crate::actors::player::abilities::egg_selection::EggSelection;
use crate::actors::player::abilities::eggs::aim::EggAim;
use crate::actors::player::abilities::eggs::cursor::EggCursor;
use crate::actors::player::abilities::eggs::firing::EggFire;
use crate::actors::player::abilities::eggs::spawn::EggSpawn;
use crate::actors::player::abilities::eggs::types::EggTypes;
use crate::actors::player::abilities::first_person::FirstPerson;
use crate::actors::player::abilities::flamethrower::FlameBeam;
use crate::actors::player::abilities::flamethrower::Flamethrower;
use crate::actors::player::abilities::shoes::Shoes;
use crate::actors::player::abilities::talon_torpedo::TalonTorpedo;
use crate::actors::player::abilities::taxi_pack::TaxiPack;
use crate::actors::player::appearance::AppearanceData;
use crate::actors::player::appearance::animation::PlayerAnimation;
use crate::actors::player::appearance::backpack::Backpack;
use crate::actors::player::appearance::backpack::BackpackPose;
use crate::actors::player::appearance::bone_overrides::BoneOverrides;
use crate::actors::player::appearance::face::Appearance;
use crate::actors::player::appearance::face::EyeBlink;
use crate::actors::player::appearance::face::FaceSequence;
use crate::actors::player::appearance::invisibility::Invisibility;
use crate::actors::player::appearance::model::PlayerModel;
use crate::actors::player::appearance::squash::Squash;
use crate::actors::player::appearance::wobble::Wobble;
use crate::actors::player::collision::PlayerCollision;
use crate::actors::player::collision::hit_spheres::HitSpheres;
use crate::actors::player::collision::knockback::Knockback;
use crate::actors::player::collision::knockback::reaction::HitReaction;
use crate::actors::player::collision::knockback::spin_out::SpinOut;
use crate::actors::player::collision::ledge_grab::LedgeGrab;
use crate::actors::player::collision::marker::PlayerMarker;
use crate::actors::player::effects::EffectsData;
use crate::actors::player::effects::breath::BreathBubbles;
use crate::actors::player::effects::cough::Cough;
use crate::actors::player::effects::dust::Dust;
use crate::actors::player::effects::footsteps::Footsteps;
use crate::actors::player::effects::sounds::PlayerSounds;
use crate::actors::player::effects::timer_alarm::TimerAlarm;
use crate::actors::player::input::buttons::Buttons;
use crate::actors::player::input::intents::ActionInput;
use crate::actors::player::input::stick::Stick;
use crate::actors::player::lifecycle::Lifecycle;
use crate::actors::player::lifecycle::attach::PlayerAttach;
use crate::actors::player::lifecycle::common::CommonState;
use crate::actors::player::lifecycle::flags::PlayerFlags;
use crate::actors::player::lifecycle::handover::PlayerHandover;
use crate::actors::player::lifecycle::spawn::SpawnState;
use crate::actors::player::lifecycle::switches::ComponentSwitches;
use crate::actors::player::movement::climb_target::ClimbTarget;
use crate::actors::player::movement::flight::Flight;
use crate::actors::player::movement::flight_boost::FlightBoost;
use crate::actors::player::movement::physics::Physics;
use crate::actors::player::movement::pitch::Pitch;
use crate::actors::player::movement::position::Position;
use crate::actors::player::movement::roll::Roll;
use crate::actors::player::movement::root_motion::RootMotion;
use crate::actors::player::movement::swim::Swim;
use crate::actors::player::movement::traction::TractionOverride;
use crate::actors::player::movement::turning::TurnControl;
use crate::actors::player::movement::water::WaterState;
use crate::actors::player::movement::yaw::Yaw;
use crate::actors::player::party::Party;
use crate::actors::player::party::duo::Duo;
use crate::actors::player::state_machine::StateMachine;
use crate::actors::player::state_machine::StateScratch;
use crate::actors::player::state_machine::control_locks::ControlLocks;
use crate::actors::player::state_machine::control_mask::ControlMaskStack;
use crate::actors::player::state_machine::death_trigger::DeathTrigger;
use crate::actors::player::state_machine::drone::Drone;
use crate::actors::player::state_machine::form_data::FormData;
use crate::actors::player::state_machine::helpers::StateHelpers;
use crate::actors::player::state_machine::interrupt::Interrupt;
use crate::actors::player::state_machine::state_timers::StateTimers;
use crate::actors::player::state_machine::timers::StepTimers;
use crate::actors::player::states::drone::DroneScratch;
use crate::actors::player::states::memory::DroneMemory;
use crate::actors::player::states::memory::StateMemory;
use crate::actors::player::vitals::air::AirMeter;
use crate::actors::player::vitals::fall_damage::FallDamage;
use crate::actors::player::vitals::health::HealthTable;
use crate::actors::player::vitals::health::SlotHealth;
use crate::actors::player::vitals::invulnerability::Invulnerability;
use crate::actors::transformations::bee::BeeBuzz;
use crate::actors::transformations::bee::BeeForm;
use crate::actors::transformations::clockwork_kazooie::ClockworkEggFuse;
use crate::actors::transformations::detonator::DetonatorPulse;
use crate::actors::transformations::mumbo::MumboForm;
use crate::actors::transformations::mumbo::wand_glow::WandGlow;
use crate::actors::transformations::snowball::SnowballForm;
use crate::actors::transformations::submarine::component::SubmarineForm;
use crate::actors::transformations::van::component::VanForm;
use crate::actors::transformations::washing_machine::component::WasherForm;
use crate::subsystems::camera::player_control::PlayerCameraControl;
use crate::subsystems::camera::region_tracker::RegionTracker;
use crate::world::spatial::world_bounds::WorldBoundsCheck;
use bt_core::math::vec3::Vec3;
use bt_render::animation::AnimationEvaluator;
use bt_render::lighting::player::FloorTint;
use bt_render::lighting::player::PlayerLightQuery;

/// A slot of the party's roster (`D_80135490`, eight entries): the original's
/// `int`. The framework only passes it to `PlayerWorld` (Q-4a-7; declared by
/// group 3 of wave 4a, here by step K0-D).
///
/// The value travels as the original's integer (O5): the main player's slot is
/// -1 before a player is controlled, and most callers pass the result on
/// without a test; [`PlayerSlot::NONE`] and [`PlayerSlot::is_none`] are the
/// one test.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PlayerSlot(pub i32);

impl PlayerSlot {
    /// The original's -1: no player.
    pub const NONE: PlayerSlot = PlayerSlot(-1);
    /// The roster's size where the original loops to a literal 8.
    pub const COUNT: i32 = 8;

    /// Whether the slot is the original's -1.
    pub fn is_none(self) -> bool {
        self.0 == -1
    }

    /// The slots 0 to 7 in ascending order, as the original's loops.
    pub fn all() -> impl Iterator<Item = PlayerSlot> {
        (0..Self::COUNT).map(PlayerSlot)
    }

    /// The index into the roster. Panics outside 0 to 7: the original reads
    /// beside the array there (new in 4c).
    pub fn index(self) -> usize {
        match usize::try_from(self.0) {
            Ok(index) if index < Self::COUNT as usize => index,
            _ => panic!("player slot {} is outside the roster of eight", self.0),
        }
    }
}

/// T2. What a player is at the moment (the byte +0x29 of the common block) \[O2\].
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct TransformationId(pub u8);
impl TransformationId {
    /// The common block's init stores 0 before the handed-over transformation (common.md).
    pub const NONE: Self = Self(0x0);
    pub const BANJO_KAZOOIE: Self = Self(0x1);
    pub const SNOWBALL: Self = Self(0x2);
    pub const BEE: Self = Self(0x6);
    pub const WASHING_MACHINE: Self = Self(0x7);
    pub const STONY: Self = Self(0x8);
    pub const FIRST_PERSON: Self = Self(0x9);
    pub const BANJO: Self = Self(0xA);
    pub const KAZOOIE: Self = Self(0xB);
    pub const SUBMARINE: Self = Self(0xC);
    pub const MUMBO: Self = Self(0xD);
    pub const GOLDEN_GOLIATH: Self = Self(0xE);
    pub const DETONATOR: Self = Self(0xF);
    pub const VAN: Self = Self(0x10);
    pub const CLOCKWORK_KAZOOIE: Self = Self(0x11);
    pub const TREX_SMALL: Self = Self(0x12);
    pub const TREX_LARGE: Self = Self(0x13);
    /// The number of ids the per-transformation tables cover (0 to 0x13).
    pub const TABLE_LEN: usize = 0x14;
}

/// T3. A set of transformations (`AllowedTransformation`) \[O3\]. `Default` is the empty set.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct TransformationMask(pub u32);
impl TransformationMask {
    /// `func_800F3930`'s refusal: the golden goliath and the clockwork Kazooie (0x12000).
    pub const GOLIATH_OR_CLOCKWORK: Self = Self(0x12000);
    /// `func_8008D3B0`: Banjo-Kazooie (id 1) or Kazooie (id 0xB), 0x401.
    pub const PAIR_OR_KAZOOIE: Self = Self(0x401);
    /// `func_80800394_basetup`: the clockwork Kazooie (id 0x11), 0x10000.
    pub const CLOCKWORK_KAZOOIE: Self = Self(0x10000);
}

/// T4. A state of the state machine (`BanjoStateId`; 0 is "no state") [O2;
/// O4: `bs_setState` ignores 0, the one test].
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct PlayerStateId(pub i32);
impl PlayerStateId {
    pub const JUMP: Self = Self(0x05);
    pub const CLAW_SWIPE: Self = Self(0x06);
    pub const FLAP_FLIP: Self = Self(0x12);
    pub const BEAK_BARGE: Self = Self(0x13);
    pub const TALON_TROT: Self = Self(0x14);
    pub const TAKE_OFF: Self = Self(0x23);
    pub const FLY: Self = Self(0x24);
    pub const WADING_BOOTS: Self = Self(0x25);
    pub const DIVE_IDLE: Self = Self(0x2B);
    pub const SWIM: Self = Self(0x2D);
    pub const TWIRL: Self = Self(0x31);
    pub const JIGGY_DANCE: Self = Self(0x34);
    pub const TALK: Self = Self(0x3C);
    pub const SILO_WAIT: Self = Self(0x42);
    pub const JIGGY_DANCE_HELD: Self = Self(0x44);
    pub const KAZOOIE_WADING_BOOTS: Self = Self(0x47);
    pub const CLIMB: Self = Self(0x4F);
    pub const TIMEOUT: Self = Self(0x53);
    pub const DROWN: Self = Self(0x54);
    pub const REBOUND: Self = Self(0x56);
    pub const REMOVED: Self = Self(0x5A);
    pub const REST_LOCKED: Self = Self(0x73);
    pub const REST_LISTENING: Self = Self(0x74);
    pub const REST_WAITING: Self = Self(0x75);
    pub const RIDE_CHUFFY: Self = Self(0x7C);
    pub const DIVE_BOUNCE: Self = Self(0xA2);
    pub const STONY_KICKED: Self = Self(0xB5);
    pub const RIDE: Self = Self(0xB7);
    pub const PACK_WHACK: Self = Self(0xE4);
    pub const CRASH_OUT: Self = Self(0x11F);
    pub const CHOKE_DIE: Self = Self(0x120);
    pub const RIDE_THIRD: Self = Self(0x12A);
    pub const RIDE_FOURTH: Self = Self(0x12B);
    pub const FLAMETHROWER: Self = Self(0x18A);
    /// The original's 0: no change of state.
    pub const NONE: Self = Self(0);
}

/// T5. The class of a state: the family that shares a session (the halfword
/// +0x02 of a row of the state table, `func_8009CBDC`) \[O2\].
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct StateClass(pub i16);
impl StateClass {
    pub const PAIR: Self = Self(0);
    pub const BEE: Self = Self(1);
    pub const LEDGE_HANG: Self = Self(2);
    pub const STONY: Self = Self(3);
    pub const FIRST_PERSON: Self = Self(5);
    pub const MUMBO: Self = Self(6);
    pub const GOLDEN_GOLIATH: Self = Self(7);
    pub const WADING_BOOTS: Self = Self(8);
    pub const FLY: Self = Self(9);
    pub const CLIMB: Self = Self(10);
    pub const DIVE: Self = Self(11);
    pub const DETONATOR: Self = Self(12);
    pub const VAN: Self = Self(13);
    pub const TAXI_PACK: Self = Self(14);
    pub const SUBMARINE: Self = Self(15);
    pub const TREX_SMALL: Self = Self(16);
    pub const TREX_LARGE: Self = Self(17);
    pub const SACK_PACK: Self = Self(18);
    pub const SHACK_PACK: Self = Self(19);
    pub const SNOOZE_PACK: Self = Self(20);
    pub const WASHING_MACHINE: Self = Self(21);
    pub const SNOWBALL: Self = Self(22);
}

/// T6. The properties of a state (the word +0x04 of a row, `func_8009CA70`)
/// \[O3; R-bit names the bits, §7\].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct StateTraits(pub u32);
impl StateTraits {
    pub const UNDERWATER: Self = Self(0x2);
    pub const HIDDEN_FROM_ACTORS: Self = Self(0x4);
    pub const DRONE: Self = Self(0x8);
    pub const NO_MELT: Self = Self(0x10);
    pub const CLOCKWORK_KAZOOIE: Self = Self(0x20);
    pub const TALON_TROT: Self = Self(0x40);
    pub const KAZOOIE_GLIDE: Self = Self(0x200);
    pub const CARRYING: Self = Self(0x400);
    pub const BEE_FLYING: Self = Self(0x4000);
    pub const IN_WATER: Self = Self(0x1);
    pub const WALL_WALK: Self = Self(0x800);
}

/// T7. Which of a state's four hooks the state table's getter hands out
/// (`BsScriptType`) \[O2: closed, every caller passes a literal\].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum StateScript {
    Exit = 0,
    Enter = 1,
    Update = 2,
    Interrupt = 3,
}

/// T8. A hook of a state (`BsScript`).
pub type StateHook<W> = fn(&mut W, PlayerSlot);

/// T8. A row of the state table (`D_80117F30`, 12 bytes): ROM content
/// (R-1.10), loaded at run time; the getter's column is `StateTableWorld`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StateRow {
    pub id: i16,             // +0x00: the state's own id
    pub class: StateClass,   // +0x02
    pub traits: StateTraits, // +0x04
}

/// T9. An interrupt's code (`func_8009E7C8`'s second argument) \[O2\].
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct InterruptId(pub i32);
impl InterruptId {
    pub const PAIR_PAD_LEFT: Self = Self(0x04);
    pub const TALK: Self = Self(0x08);
    pub const TRANSFORM: Self = Self(0x0A);
    pub const CODE_94: Self = Self(0x94);
    pub const HURT_SOUND: Self = Self(0x84);
}

/// T9. What the state answered (the halfword +0x0E of the state block) [O2:
/// `func_8009E830` stores what it gets; the senders compare with 2].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub struct InterruptReply(pub i16);
impl InterruptReply {
    /// The value `func_8009E7C8` stores before the handler runs.
    pub const IGNORED: Self = Self(1);
    pub const ACCEPTED: Self = Self(2);
}

/// T10. The arguments of an interrupt (the first 0x24 bytes of the block
/// +0xC0; a queued interrupt is a copy of them) [O3: one storage, read by
/// the handler of whatever interrupt arrives; O10: all bytes travel into
/// the queue].
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct InterruptArgs {
    pub values: [f32; 2],         // +0x00, +0x04
    pub position: Vec3,           // +0x08
    pub marker: Option<MarkerId>, // +0x14
    pub words: [i32; 3],          // +0x18, +0x1C, +0x20
}

/// T10. One entry of the deferred queue (0x28 bytes): the arguments and the
/// code (+0x24; 0 is a free entry).
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct QueuedInterrupt {
    pub args: InterruptArgs,
    pub id: InterruptId,
}

/// T11. A flag of a player (`BaFlagId`, an index into the flag block) \[O2\].
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PlayerFlagId(pub u8);
impl PlayerFlagId {
    /// The flag block's size (`BA_FLAG_NUM`).
    pub const COUNT: usize = 0x42;
    pub const ON_FLIGHT_PAD: Self = Self(0x01);
    pub const ON_SPRING_PAD: Self = Self(0x02);
    pub const DAMAGE_FLOOR_SAFE: Self = Self(0x03);
    pub const SLIPPERY_FLOOR_SAFE: Self = Self(0x04);
    pub const HAS_PECKED: Self = Self(0x05);
    pub const TOUCHING_WADING_BOOTS: Self = Self(0x0E);
    /// The flag the answers' fall check sets once (`func_8009F354`).
    pub const FALL_HANDLED: Self = Self(0x0F);
    pub const TOUCHING_TURBO_TRAINERS: Self = Self(0x10);
    pub const HAS_FLAPPED: Self = Self(0x12);
    pub const LOSE_BOGGY_RACE: Self = Self(0x14);
    pub const LOADZONE: Self = Self(0x15);
    pub const FIRST_PERSON_VIEW: Self = Self(0x17);
    pub const SQUASH_IMMUNE: Self = Self(0x19);
    pub const TRANSFORMING: Self = Self(0x1B);
    pub const CLOCKWORK_LAUNCH: Self = Self(0x34);
    pub const BEAK_BOMB_BLOCKED: Self = Self(0x39);
    pub const NO_TALK: Self = Self(0x3F);
    pub const GOLIATH_EXPIRED: Self = Self(0x40);
}

/// T12. One of the ten state timers (`BaStateTimerId`) \[O2\].
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PlayerStateTimerId(pub u8);
impl PlayerStateTimerId {
    pub const CARRY_COOLDOWN: Self = Self(0);
    pub const WADING_BOOTS: Self = Self(2);
    pub const TURBO_TRAINERS: Self = Self(3);
    pub const COUNT: usize = 10;
    /// Timer 4: the time of invulnerability (`func_8009BDAC`).
    pub const INVULNERABILITY: Self = Self(4);
    /// Timer 7: the ledge grab's cooldown (`func_800976DC`).
    pub const LEDGE_COOLDOWN: Self = Self(7);
    /// Timer 9: the time of invisibility (`_bainvisible_entrypoint_5`).
    pub const INVISIBILITY: Self = Self(9);
}

/// T13. One of the stepped timers of `ba/timer` (`BaTimer`) \[O2\].
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct StepTimerId(pub u8);

/// T14. An intent of `bainput` that can be switched off (`BA_INPUT_…`) \[O2\].
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PlayerIntentId(pub u8);
impl PlayerIntentId {
    pub const ROTATE_CAMERA_LEFT: Self = Self(0);
    pub const ROTATE_CAMERA_RIGHT: Self = Self(1);
    pub const ENTER_FIRST_PERSON: Self = Self(2);
    /// Switched by the first-person state; no function of the game reads the bit.
    pub const FIRST_PERSON_3: Self = Self(3);
    pub const EXIT_FIRST_PERSON: Self = Self(5);
    /// Set by the init, cleared by every update: blocks the R taps in a new player's first frame.
    pub const R_TAP_BLOCKED: Self = Self(6);
}

/// T15. The physics' integrator (`BaPhysicsType`, the word +0x00 of the
/// physics block) [O2: `baphysics_set_type` stores any value].
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct PlayerPhysicsMode(pub i32);

/// T15. How the yaw follows its ideal (`YawType`) \[O2\].
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct YawUpdateMode(pub i32);

/// T15. How the stick turns the player (the word +0x00 of the block +0xFC) \[O2\].
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct TurnMode(pub i32);

/// T15. How the animation's time advances (`BaAnimUpdateType`) \[O2\].
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct PlayerAnimUpdateMode(pub i32);
impl PlayerAnimUpdateMode {
    /// T3. `BaAnimUpdateType`'s values (the update's switch has no default).
    pub const NONE: Self = Self(0);
    pub const NORMAL: Self = Self(1);
    pub const SCALE_TO_HORIZONTAL_SPEED: Self = Self(2);
    pub const SCALE_TO_VERTICAL_SPEED: Self = Self(3);
    pub const DUAL: Self = Self(4);
}

/// T16. How the player moves, 0 to 0x10 (`func_800F3ED0`) \[O2\].
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct MovementClass(pub i32);
impl MovementClass {
    pub const NONE: Self = Self(0x0);
    /// The player flag 9.
    pub const FLAG_9: Self = Self(0x1);
    pub const FIRST_PERSON: Self = Self(0x4);
    pub const CLIMBING: Self = Self(0x5);
    /// Shoes of the kinds 3, 5 and 4 (`ShoesMode`; group 6 names the kinds).
    pub const SHOES_3: Self = Self(0x6);
    pub const WADING_BOOTS: Self = Self(0x9);
    pub const FLYING: Self = Self(0xA);
    pub const ATTACKING: Self = Self(0xB);
    pub const SACK_PACK: Self = Self(0xC);
    pub const TRANSFORMING: Self = Self(0xD);
    pub const SHACK_PACK: Self = Self(0xE);
    pub const SHOES_5: Self = Self(0xF);
    pub const SHOES_4: Self = Self(0x10);
}

/// T16. Whether the player is in the air or under water (`func_800F40EC`) \[O2\].
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct MediumClass(pub i32);
impl MediumClass {
    pub const GROUND: Self = Self(0);
    pub const AIR: Self = Self(1);
    pub const UNDERWATER: Self = Self(2);
}

/// T17. One of the points of a player others ask for (`func_800F3BD0`) [O2: a `default:`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct AnchorId(pub i32);
impl AnchorId {
    /// The anchor that is the position raised by the transformation's head height.
    pub const HEAD: Self = Self(5);
}

/// T18. What the player's current attack is, 0 for none (`func_8008EF3C`) \[O2\].
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct AttackKind(pub i32);
impl AttackKind {
    pub const NONE: Self = Self(0);
    pub const BEAK_BUSTER: Self = Self(1);
    pub const BEAK_BARGE: Self = Self(2);
    pub const CLAW_SWIPE: Self = Self(4);
    pub const TWIRL: Self = Self(7);
    pub const SNOWBALL: Self = Self(9);
    pub const FALLING: Self = Self(0xA);
    pub const BILL_DRILL: Self = Self(0xB);
    pub const PACK_WHACK: Self = Self(0xC);
    pub const MUMBO: Self = Self(0xF);
    pub const DETONATOR: Self = Self(0x11);
    pub const VAN: Self = Self(0x12);
    pub const KAZOOIE_PECK: Self = Self(0x14);
    pub const FIRST_PERSON_FORM: Self = Self(0x16);
    pub const TREX_LARGE_ROAR: Self = Self(0x17);
    pub const TREX_SMALL_ROAR: Self = Self(0x18);
    pub const FLAMETHROWER: Self = Self(0x19);
    /// The nine values `attack_on` returns besides the named ones (§8, P2-96; provisional names).
    pub const STATE_2A: Self = Self(3);
    pub const STATE_11_A9: Self = Self(5);
    pub const ROLL: Self = Self(6);
    pub const PLAIN_CLAW_SWIPE: Self = Self(8);
    pub const STATE_189: Self = Self(0xD);
    pub const GOLIATH_FIRST: Self = Self(0xE);
    pub const GOLIATH_SECOND: Self = Self(0x10);
    pub const STATE_124: Self = Self(0x13);
    pub const KAZOOIE_C2_C4: Self = Self(0x15);
}

/// T19. A kind of control lock (the first byte of a lock request, 1 to 4;
/// 0 is none) \[O2\].
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct ControlLock(pub u8);
impl ControlLock {
    pub const NONE: Self = Self(0);
    pub const LOCKED: Self = Self(1);
    pub const LISTENING: Self = Self(2);
    pub const WAITING: Self = Self(3);
    pub const FACING: Self = Self(4);
}

/// T20. The bits of the control mask (the block +0x48) \[O3; R-bit, §7\].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub struct ControlMask(pub u8);
impl ControlMask {
    /// The reset: all seven bits.
    pub const ALL: Self = Self(0x7F);
    /// 0x01: the model is drawn.
    pub const DRAWN: Self = Self(0x01);
    /// 0x02: the movement's updates (physics, pitch, roll, turn).
    pub const MOVEMENT: Self = Self(0x02);
    /// 0x04: the collision's update.
    pub const COLLISION: Self = Self(0x04);
    /// 0x08: the marker's hits.
    pub const MARKER_HITS: Self = Self(0x08);
    /// 0x10: the animation's update.
    pub const ANIMATION: Self = Self(0x10);
    /// 0x20: the update as a whole.
    pub const UPDATE: Self = Self(0x20);
    /// 0x40: the R button's taps (`bainput`).
    pub const R_TAPS: Self = Self(0x40);

    /// Whether every bit of `bit` is set in the mask.
    pub fn has(self, bit: ControlMask) -> bool {
        self.0 & bit.0 == bit.0
    }
}

/// T21. A request to the drone state (the bytes +0x00 and +0x01 of the drone
/// block) \[O2\].
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct DroneMode(pub u8);
impl DroneMode {
    pub const COUNT: usize = 16;
    pub const NONE: Self = Self(0x0);
    pub const WALK: Self = Self(0x1);
    pub const LOOK: Self = Self(0x2);
    pub const SUCKED_UNDER: Self = Self(0x3);
    pub const TRANSFORM: Self = Self(0x4);
    pub const VANISH: Self = Self(0x6);
    pub const BITTEN: Self = Self(0x7);
    pub const DRAGGED: Self = Self(0x8);
    pub const SLIDE: Self = Self(0x9);
    pub const JUMP: Self = Self(0xA);
    pub const FIRED: Self = Self(0xB);
    pub const BUBBLED: Self = Self(0xC);
    pub const BUBBLED_AGAIN: Self = Self(0xD);
    pub const WAIT_FOR_CLOCKWORK: Self = Self(0xE);
    pub const FALL_TO_DEATH: Self = Self(0xF);
}

/// T22. The shoes' mode: 1 none, 2 available, 3 to 5 worn (one per kind) \[O2\].
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct ShoesMode(pub u8);
impl ShoesMode {
    pub const UNSET: Self = Self(0);
    pub const NONE: Self = Self(1);
    pub const AVAILABLE: Self = Self(2);
    pub const TURBO_TRAINERS: Self = Self(3);
    pub const CLAW_CLAMBER_BOOTS: Self = Self(4);
    pub const SPRINGY_STEP_SHOES: Self = Self(5);
}

/// T23. The first-person control's mode: 1 off, 2 available, 3 active \[O2\].
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct FirstPersonMode(pub u8);

/// T24. The party's mode (`D_801354F8`; 2 is split up) [O2: the byte is
/// handed out as it is].
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct PartyMode(pub u8);
impl PartyMode {
    /// 1: together (the default `init` sets).
    pub const TOGETHER: Self = Self(1);
    /// 3: swapping (the air's timer pauses).
    pub const SWAPPING: Self = Self(3);
}

/// T25. Banjo's and Kazooie's link: 1 together, 2 split, 3 can rejoin,
/// 4 rejoining (the byte +0x00 of the duo block) \[O2\].
#[derive(Default, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct DuoState(pub u8);
impl DuoState {
    pub const NONE: Self = Self(0);
    pub const TOGETHER: Self = Self(1);
    pub const SPLIT: Self = Self(2);
    pub const CAN_REJOIN: Self = Self(3);
    pub const REJOINING: Self = Self(4);
}

/// T26. A component of the player that runs only while it is switched on \[O2: closed\].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum OptionalComponent {
    Duo = 2,
    Dust = 3,
    FaceSequence = 4,
    Mumbo = 5,
    RootMotion = 6,
    FirstPerson = 7,
    EggCursor = 8,
    Cough = 9,
    Squash = 10,
    FirstPersonDraw = 11,
    Invisibility = 12,
    Shoes = 13,
    Carry = 14,
}
impl OptionalComponent {
    /// The switch block's size: 15 bytes (index 0 and 1 have no component).
    pub const SLOTS: usize = 15;
}

/// T27. The kind of an egg (`gc/egg`'s index; `func_80094510`) \[O2\].
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct EggKind(pub u8);
impl EggKind {
    /// (P) from the kinds' uses (U4 §8, U5).
    pub const NONE: Self = Self(0);
    pub const BLUE: Self = Self(1);
    pub const FIRE: Self = Self(2);
    pub const ICE: Self = Self(3);
    pub const GRENADE: Self = Self(4);
    pub const CLOCKWORK: Self = Self(5);
    pub const PROXIMITY: Self = Self(6);
    pub const GOLDEN: Self = Self(7);
}

/// T28. An ability the player can learn (`func_800C6E38`'s argument) \[O2\].
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct AbilityId(pub i32);
impl AbilityId {
    pub const BEAK_BARGE: Self = Self(0x00);
    pub const BEAK_BOMB: Self = Self(0x01);
    pub const BEAK_BUSTER: Self = Self(0x02);
    pub const UNKNOWN_03: Self = Self(0x03);
    pub const STANDING_PECK: Self = Self(0x04);
    pub const CLIMB_TREES: Self = Self(0x05);
    pub const USE_EGGS: Self = Self(0x06);
    pub const FEATHERY_FLAP: Self = Self(0x07);
    pub const FLAP_FLIP: Self = Self(0x08);
    pub const FLYING: Self = Self(0x09);
    pub const FULL_JUMP_HEIGHT: Self = Self(0x0A);
    pub const RAT_A_TAT_RAP: Self = Self(0x0B);
    pub const ROLL: Self = Self(0x0C);
    pub const SHOCK_SPRING_JUMP: Self = Self(0x0D);
    pub const WADING_BOOTS: Self = Self(0x0E);
    pub const DIVING: Self = Self(0x0F);
    pub const TALON_TROT: Self = Self(0x10);
    pub const WONDERWING: Self = Self(0x12);
    pub const GRIP_GRAB: Self = Self(0x14);
    pub const BREEGULL_BLASTER: Self = Self(0x15);
    pub const WING_WHACK: Self = Self(0x1D);
    pub const TALON_TORPEDO: Self = Self(0x1E);
    pub const GLIDE: Self = Self(0x22);
    pub const PACK_WHACK: Self = Self(0x29);
}

/// The cylinder others push a player out of (`func_800A3148`'s three results;
/// T33 of 4c's interface plan, O6: returned). **Provisional declaration of wave
/// 4b's step `rest_collision_volumes`** (D-4b-5: `PlayerWorld::extent` needs
/// it; the owner is 4c's group 2, which may complete it).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PlayerExtent {
    /// The cylinder's radius.
    pub radius: f32,
    /// The height of the cylinder's centre above the player's position.
    pub centre_y: f32,
    /// The cylinder's height.
    pub height: f32,
}

/// T40. A player (`PlayerState`, 0x19C bytes and its 86 blocks). The fields
/// are the blocks in the original's order (§3.2), then the header's words.
pub struct Player<W: AnimationEvaluator> {
    pub alarm: TimerAlarm,                   //  0 +0x000
    pub animation: PlayerAnimation<W>,       //  1 +0x004 [the controller's hook; P1-13]
    pub attach: PlayerAttach<W>,             //  2 +0x008
    pub marker: PlayerMarker,                //  3 +0x00C
    pub egg_fuse: ClockworkEggFuse,          //  4 +0x010 (4d)
    pub backpack: Backpack<W>,               //  5 +0x014 [holds a controller; P1-13]
    pub attack: AttackState,                 //  6 +0x018
    pub bee: BeeForm,                        //  7 +0x01C (4d)
    pub face_sequence: FaceSequence,         //  8 +0x020
    pub boost: FlightBoost,                  //  9 +0x024
    pub knockback: Knockback,                // 10 +0x028
    pub region_tracker: RegionTracker,       // 11 +0x02C (4b)
    pub breath_bubbles: BreathBubbles,       // 12 +0x030
    pub buzz: BeeBuzz,                       // 13 +0x034 (4d)
    pub camera: PlayerCameraControl,         // 14 +0x038 (4b)
    pub state_timers: StateTimers,           // 15 +0x03C
    pub buttons: Buttons,                    // 16 +0x040
    pub cough: Cough,                        // 17 +0x044
    pub control_mask: ControlMaskStack,      // 18 +0x048
    pub death_trigger: DeathTrigger,         // 19 +0x04C
    pub model: PlayerModel,                  // 20 +0x050
    pub drone: Drone<W>,                     // 21 +0x054
    pub duo: Duo,                            // 22 +0x058
    pub dust: Dust,                          // 23 +0x05C
    pub egg_aim: EggAim,                     // 24 +0x060
    pub egg_selection: EggSelection,         // 25 +0x064
    pub egg_cursor: EggCursor,               // 26 +0x068
    pub egg_fire: EggFire,                   // 27 +0x06C
    pub egg_spawn: EggSpawn,                 // 28 +0x070
    pub traction_override: TractionOverride, // 29 +0x074
    pub eye_blink: EyeBlink,                 // 30 +0x078
    pub fall_damage: FallDamage,             // 31 +0x07C
    pub flags: PlayerFlags,                  // 32 +0x080
    pub flame_beam: FlameBeam,               // 33 +0x084
    pub flamethrower: Flamethrower,          // 34 +0x088
    pub flight: Flight,                      // 35 +0x08C
    pub first_person: FirstPerson,           // 36 +0x090
    pub collision: PlayerCollision<W>,       // 37 +0x094
    pub ledge_grab: LedgeGrab,               // 38 +0x098
    pub carry: Carry,                        // 39 +0x09C
    pub common: CommonState,                 // 40 +0x0A0
    pub action_input: ActionInput,           // 41 +0x0A4
    pub invisibility: Invisibility,          // 42 +0x0A8
    pub bone_overrides: BoneOverrides,       // 43 +0x0AC
    pub talon_torpedo: TalonTorpedo,         // 44 +0x0B0
    pub light_query: PlayerLightQuery,       // 45 +0x0B4 (`bt_render`)
    pub lifecycle: Lifecycle<W>,             // 46 +0x0B8
    pub world_bounds: WorldBoundsCheck,      // 47 +0x0BC (4b)
    pub interrupt: Interrupt,                // 48 +0x0C0
    pub switches: ComponentSwitches,         // 49 +0x0C4
    pub physics: Physics<W>,                 // 50 +0x0C8 [the goto mode's two hooks; P2-68]
    //                                                     51 +0x0CC no field (O10; P2-70: nothing reads or writes the block, only its size function exists)
    pub mumbo: MumboForm,                 // 52 +0x0D0 (4d)
    pub invulnerability: Invulnerability, // 53 +0x0D4
    pub backpack_pose: BackpackPose,      // 54 +0x0D8
    pub pitch: Pitch,                     // 55 +0x0DC
    pub climb_target: ClimbTarget,        // 56 +0x0E0
    pub position: Position,               // 57 +0x0E4
    pub pulse: DetonatorPulse,            // 58 +0x0E8 (4d)
    pub hit_reaction: HitReaction,        // 59 +0x0EC
    pub control_locks: ControlLocks,      // 60 +0x0F0
    pub roll: Roll,                       // 61 +0x0F4
    pub yaw: Yaw,                         // 62 +0x0F8
    pub turn_control: TurnControl,        // 63 +0x0FC
    pub spawn: SpawnState,                // 64 +0x100
    pub sounds: PlayerSounds,             // 65 +0x104
    pub floor_tint: FloorTint,            // 66 +0x108 (`bt_render`)
    pub shoes: Shoes<W>,                  // 67 +0x10C
    pub snowball: SnowballForm,           // 68 +0x110 (4d)
    pub hit_spheres: HitSpheres<W>,       // 69 +0x114
    pub spin_out: SpinOut,                // 70 +0x118
    pub squash: Squash,                   // 71 +0x11C
    pub state: StateMachine,              // 72 +0x120
    pub footsteps: Footsteps<W>,          // 73 +0x124
    pub stick: Stick,                     // 74 +0x128
    pub state_helpers: StateHelpers,      // 75 +0x12C
    pub submarine: SubmarineForm,         // 76 +0x130 (4d)
    pub swim: Swim,                       // 77 +0x134
    pub appearance: Appearance,           // 78 +0x138
    pub step_timers: StepTimers,          // 79 +0x13C
    pub root_motion: RootMotion,          // 80 +0x140
    pub van: VanForm,                     // 81 +0x144 (4d)
    pub wand_glow: WandGlow,              // 82 +0x148 (4d)
    pub washer: WasherForm,               // 83 +0x14C (4d)
    pub water: WaterState,                // 84 +0x150
    pub wobble: Wobble,                   // 85 +0x154
    /// +0x158: the ammunition of a deathmatch; `None` in every other map [O4: one test, `!= 0`].
    pub deathmatch: Option<Box<DeathmatchAmmo>>,
    /// +0x15C to +0x177.
    pub scratch: StateScratch,
    /// +0x178: 4d S3's plunge, its only reader and writer (P4-08, Q-4dS3-9).
    pub plunge_speed: f32,
    /// +0x17C: in play [O1: `func_800F44DC` stores its argument].
    pub active: i32,
    /// +0x180: the player is in a transition between maps [O1: `func_800F4524` stores its argument]; the roster's update skips a player whose word is not 0. Named by group 2 (N1).
    pub in_transition: i32,
    /// +0x184: the slot the player is in.
    pub slot: PlayerSlot,
    /// +0x188: the memory of the running state's family (`ba/statemem`); 4d declares the type.
    pub state_memory: Option<StateMemory>,
    /// +0x18C: the memory of the running drone mode (`ba/dronemem`); 4d declares the type.
    pub drone_memory: Option<DroneMemory>,
    /// +0x190 to +0x19B: the drone modes' scratch (drone T1); each mode reads it through its own views.
    pub drone_scratch: DroneScratch,
}

/// T41. The roster and everything else `actors::player` owns (S1).
pub struct Players<W: AnimationEvaluator> {
    /// `D_80135490`: the eight slots.
    pub slots: [Option<Box<Player<W>>>; 8],
    /// `D_801354B0`: the slots whose player leaves at the end of the update \[O1\].
    pub leaving: [bool; 8],
    /// `D_801354B8`, `D_801354D8`: the players drawn in the second pass, and their number.
    pub drawn_last: [PlayerSlot; 8],
    pub drawn_last_count: u8,
    /// `D_801354D9`: the update of the players runs.
    pub updating: u8,
    /// `D_801354DA`: every player is being removed (`func_800F6B34` hands the byte out).
    pub removing_all: u8,
    /// `D_801354DC`: the main player.
    pub main: PlayerSlot,
    /// `D_801354E0`, `D_801354E2`: the main player and its transformation at the last update.
    pub previous_main: i16,
    pub previous_transformation: i16,
    /// `D_801354F0` to `D_80135521` (`core2/1ED2190.c`): group 1.
    pub party: Party,
    /// `D_80127040` to `D_80127080` (`core2/1E78170.c`): group 2.
    pub handover: PlayerHandover,
    /// `D_8011B640`, `D_8012B420` (`core2/1EAE6C0.c`): group 2.
    pub health: HealthTable,
    /// The air of `core2/1EA78C0.c`: group 2.
    pub air: AirMeter,
    /// The tables of `ba/data` and the drone's mode table (ROM content, loaded at run time): group 3.
    pub form_data: FormData,
    /// The egg lists per mode (`D_80117E30`; ROM content): group 6.
    pub egg_lists: EggLists,
    /// The kind after a kind in the deathmatch's cycle (`D_80800550_badeathmatch`; ROM content): group 6.
    pub deathmatch_cycle: DeathmatchCycle,
    /// `gc/egg`'s table of the egg kinds (ROM content): group 6 (`eggs.md` T4; P2-77).
    pub egg_types: EggTypes,
    /// The taxi pack `D_8012AB70`, kept across maps: group 6 (`taxi_pack.md` T1; P2-77).
    pub taxi_pack: TaxiPack,
    /// `D_80135530`: the deathmatch healths per slot: group 2 (`vitals.md` T1; P2-64).
    pub slot_health: [SlotHealth; 8],
    /// The class and traits of every state (`D_80117F30`; ROM content): group 3.
    pub state_table: Vec<StateRow>,
    /// S1 of group 5 (`4c/g5/animation.md`): the appearance's ROM tables, loaded at run time, and the
    /// bottles bonus's cheat word.
    pub appearance: AppearanceData,
    /// S2 of group 5 (`4c/g5/animation.md`): the effects' ROM tables.
    pub effects: EffectsData,
}

impl<W: AnimationEvaluator> Default for Player<W> {
    /// A player as the original's allocation leaves it, before any block's
    /// init function runs: every block zeroed (K0-E).
    fn default() -> Self {
        Self {
            alarm: Default::default(),
            animation: Default::default(),
            attach: Default::default(),
            marker: Default::default(),
            egg_fuse: Default::default(),
            backpack: Default::default(),
            attack: Default::default(),
            bee: Default::default(),
            face_sequence: Default::default(),
            boost: Default::default(),
            knockback: Default::default(),
            region_tracker: Default::default(),
            breath_bubbles: Default::default(),
            buzz: Default::default(),
            camera: Default::default(),
            state_timers: Default::default(),
            buttons: Default::default(),
            cough: Default::default(),
            control_mask: Default::default(),
            death_trigger: Default::default(),
            model: Default::default(),
            drone: Default::default(),
            duo: Default::default(),
            dust: Default::default(),
            egg_aim: Default::default(),
            egg_selection: Default::default(),
            egg_cursor: Default::default(),
            egg_fire: Default::default(),
            egg_spawn: Default::default(),
            traction_override: Default::default(),
            eye_blink: Default::default(),
            fall_damage: Default::default(),
            flags: Default::default(),
            flame_beam: Default::default(),
            flamethrower: Default::default(),
            flight: Default::default(),
            first_person: Default::default(),
            collision: Default::default(),
            ledge_grab: Default::default(),
            carry: Default::default(),
            common: Default::default(),
            action_input: Default::default(),
            invisibility: Default::default(),
            bone_overrides: Default::default(),
            talon_torpedo: Default::default(),
            light_query: Default::default(),
            lifecycle: Default::default(),
            world_bounds: Default::default(),
            interrupt: Default::default(),
            switches: Default::default(),
            physics: Default::default(),
            mumbo: Default::default(),
            invulnerability: Default::default(),
            backpack_pose: Default::default(),
            pitch: Default::default(),
            climb_target: Default::default(),
            position: Default::default(),
            pulse: Default::default(),
            hit_reaction: Default::default(),
            control_locks: Default::default(),
            roll: Default::default(),
            yaw: Default::default(),
            turn_control: Default::default(),
            spawn: Default::default(),
            sounds: Default::default(),
            floor_tint: Default::default(),
            shoes: Default::default(),
            snowball: Default::default(),
            hit_spheres: Default::default(),
            spin_out: Default::default(),
            squash: Default::default(),
            state: Default::default(),
            footsteps: Default::default(),
            stick: Default::default(),
            state_helpers: Default::default(),
            submarine: Default::default(),
            swim: Default::default(),
            appearance: Default::default(),
            step_timers: Default::default(),
            root_motion: Default::default(),
            van: Default::default(),
            wand_glow: Default::default(),
            washer: Default::default(),
            water: Default::default(),
            wobble: Default::default(),
            deathmatch: Default::default(),
            scratch: Default::default(),
            plunge_speed: Default::default(),
            active: Default::default(),
            in_transition: Default::default(),
            slot: Default::default(),
            state_memory: Default::default(),
            drone_memory: Default::default(),
            drone_scratch: Default::default(),
        }
    }
}

impl<W: AnimationEvaluator> Player<W> {
    /// A new player for `slot`, in the state `func_800F43A8` finds after the
    /// allocation and before the lifecycle's init steps: every block zeroed,
    /// not in play, only the slot word set.
    #[doc(alias = "func_800F43A8")]
    pub fn new(slot: PlayerSlot) -> Self {
        Self {
            slot,
            ..Self::default()
        }
    }
}

impl<W: AnimationEvaluator> Default for Players<W> {
    /// The roster's globals as the program starts: all in the zeroed bss, no
    /// player in any slot (K0-E). The ROM tables are empty until the game
    /// loads them.
    fn default() -> Self {
        Self {
            slots: Default::default(),
            leaving: Default::default(),
            drawn_last: Default::default(),
            drawn_last_count: Default::default(),
            updating: Default::default(),
            removing_all: Default::default(),
            main: Default::default(),
            previous_main: Default::default(),
            previous_transformation: Default::default(),
            party: Default::default(),
            handover: Default::default(),
            health: Default::default(),
            air: Default::default(),
            form_data: Default::default(),
            egg_lists: Default::default(),
            deathmatch_cycle: Default::default(),
            egg_types: Default::default(),
            taxi_pack: Default::default(),
            slot_health: Default::default(),
            state_table: Default::default(),
            appearance: Default::default(),
            effects: Default::default(),
        }
    }
}

impl<W: AnimationEvaluator> Players<W> {
    /// An empty roster (see [`Players::default`]).
    pub fn new() -> Self {
        Self::default()
    }
}

/// F1. The state trait of `actors::player` (all eleven modules). The bound
/// `AnimationEvaluator` comes with the animation controller's world hook
/// (P1-13; `Player<W>` and `Players<W>` carry it too).
pub trait PlayersState: Sized + AnimationEvaluator {
    fn players(&self) -> &Players<Self>;
    fn players_mut(&mut self) -> &mut Players<Self>;
    /// The player of a slot. Panics on an empty slot, where the original
    /// reads through a NULL pointer, and on a slot outside 0 to 7 (see
    /// [`PlayerSlot::index`]).
    fn player(&self, slot: PlayerSlot) -> &Player<Self> {
        self.players().slots[slot.index()]
            .as_deref()
            .unwrap_or_else(|| panic!("player slot {} holds no player", slot.0))
    }

    /// The player of a slot, mutably; panics as [`PlayersState::player`].
    fn player_mut(&mut self, slot: PlayerSlot) -> &mut Player<Self> {
        self.players_mut().slots[slot.index()]
            .as_deref_mut()
            .unwrap_or_else(|| panic!("player slot {} holds no player", slot.0))
    }
}

impl TransformationId {
    /// The mask bit of the transformation (`func_800F543C`: 1 shifted left by
    /// the id minus one). The shift count is taken modulo 32, as the MIPS
    /// shift does, so the ids 0 and above 0x20 wrap as the original's do.
    #[doc(alias = "func_800F543C")]
    pub fn mask(self) -> TransformationMask {
        TransformationMask(1u32 << (u32::from(self.0).wrapping_sub(1) & 31))
    }
}

impl TransformationMask {
    /// Whether the transformation's bit is set (the caller's test of
    /// `func_800F543C`'s result).
    pub fn contains(self, transformation: TransformationId) -> bool {
        self.0 & transformation.mask().0 != 0
    }
}

impl PlayerStateId {
    /// Whether the id is the original's 0 (`bs_setState` ignores it; O4: the
    /// one test).
    pub fn is_none(self) -> bool {
        self.0 == 0
    }
}

impl StateTraits {
    /// Whether any bit of `mask` is set (`func_8009CA70`).
    #[doc(alias = "func_8009CA70")]
    pub fn has(self, mask: StateTraits) -> bool {
        self.0 & mask.0 != 0
    }
}

impl InterruptReply {
    /// Whether the state accepted the interrupt: the reply is 2 (the senders
    /// compare with 2).
    pub fn is_accepted(self) -> bool {
        self == Self::ACCEPTED
    }
}

/// A world for the unit tests of the player's modules: a roster and nothing else.
#[cfg(test)]
pub(crate) mod test_world {
    use super::{Players, PlayersState};
    use crate::actors::framework::kind::{ActorId, ActorInfo, KindRef};
    use crate::actors::framework::world::{ActorWorld, Framework};
    use bt_render::animation::{AnimationEvaluator, PoseBuffers, PoseHandle};

    /// The world of a unit test: it holds the roster and the actor framework's state; its
    /// animation services and its kinds are never called.
    #[derive(Default)]
    pub(crate) struct TestWorld {
        pub(crate) players: Players<TestWorld>,
        pub(crate) framework: Framework,
    }

    impl ActorWorld for TestWorld {
        fn framework(&self) -> &Framework {
            &self.framework
        }
        fn framework_mut(&mut self) -> &mut Framework {
            &mut self.framework
        }
        fn kind_info(&mut self, _: KindRef) -> &ActorInfo<Self> {
            unreachable!("the test world has no kinds")
        }
        fn kind_of(&mut self, _: ActorId) -> Option<KindRef> {
            unreachable!("the test world has no kinds")
        }
    }

    impl PoseBuffers for TestWorld {
        type Buffer = ();
        fn allocate_pose(&mut self) -> PoseHandle {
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

    impl AnimationEvaluator for TestWorld {
        type Asset = ();
        fn animation_asset(&mut self, _: i16) -> Self::Asset {
            unreachable!()
        }
        fn evaluate_animation(&mut self, _: Self::Asset, _: f32, _: bool, _: Self::Buffer) {
            unreachable!()
        }
    }

    impl PlayersState for TestWorld {
        fn players(&self) -> &Players<Self> {
            &self.players
        }
        fn players_mut(&mut self) -> &mut Players<Self> {
            &mut self.players
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn minus_one_is_no_player() {
        assert!(PlayerSlot::NONE.is_none());
        assert!(PlayerSlot(-1).is_none());
        assert!(!PlayerSlot(0).is_none());
        assert!(!PlayerSlot(-2).is_none());
        assert!(!PlayerSlot(7).is_none());
    }

    #[test]
    fn the_roster_has_eight_slots() {
        let all: Vec<_> = PlayerSlot::all().collect();
        assert_eq!(all.len(), 8);
        assert_eq!(all.first(), Some(&PlayerSlot(0)));
        assert_eq!(all.last(), Some(&PlayerSlot(7)));
        assert_eq!(PlayerSlot::COUNT, 8);
    }

    #[test]
    fn slot_index_is_the_roster_index() {
        assert_eq!(PlayerSlot(0).index(), 0);
        assert_eq!(PlayerSlot(7).index(), 7);
    }

    #[test]
    #[should_panic(expected = "player slot -1 is outside the roster of eight")]
    fn slot_index_of_none_panics() {
        let _ = PlayerSlot::NONE.index();
    }

    #[test]
    #[should_panic(expected = "player slot 8 is outside the roster of eight")]
    fn slot_index_of_eight_panics() {
        let _ = PlayerSlot(8).index();
    }

    #[test]
    fn transformation_mask_is_one_shifted_by_the_id_minus_one() {
        assert_eq!(
            TransformationId::BANJO_KAZOOIE.mask(),
            TransformationMask(0x1)
        );
        assert_eq!(TransformationId::SNOWBALL.mask(), TransformationMask(0x2));
        assert_eq!(TransformationId::KAZOOIE.mask(), TransformationMask(0x400));
        assert_eq!(
            TransformationId::CLOCKWORK_KAZOOIE.mask(),
            TransformationMask(0x10000)
        );
        assert_eq!(
            TransformationId::TREX_LARGE.mask(),
            TransformationMask(0x40000)
        );
        // The masks of the plan's named sets (func_800F3930, func_8008D3B0).
        assert_eq!(
            TransformationId::GOLDEN_GOLIATH.mask().0
                | TransformationId::CLOCKWORK_KAZOOIE.mask().0,
            TransformationMask::GOLIATH_OR_CLOCKWORK.0
        );
        assert_eq!(
            TransformationId::BANJO_KAZOOIE.mask().0 | TransformationId::KAZOOIE.mask().0,
            TransformationMask::PAIR_OR_KAZOOIE.0
        );
    }

    #[test]
    fn transformation_mask_wraps_like_the_mips_shift() {
        // Id 0 shifts by -1, which the hardware takes as 31; id 33 as 0.
        assert_eq!(TransformationId(0).mask(), TransformationMask(0x8000_0000));
        assert_eq!(TransformationId(33).mask(), TransformationMask(1));
    }

    #[test]
    fn mask_contains_tests_the_ids_bit() {
        let pair_or_kazooie = TransformationMask::PAIR_OR_KAZOOIE;
        assert!(pair_or_kazooie.contains(TransformationId::BANJO_KAZOOIE));
        assert!(pair_or_kazooie.contains(TransformationId::KAZOOIE));
        assert!(!pair_or_kazooie.contains(TransformationId::BANJO));
        assert!(!pair_or_kazooie.contains(TransformationId::SNOWBALL));
        let refusal = TransformationMask::GOLIATH_OR_CLOCKWORK;
        assert!(refusal.contains(TransformationId::GOLDEN_GOLIATH));
        assert!(refusal.contains(TransformationId::CLOCKWORK_KAZOOIE));
        assert!(!refusal.contains(TransformationId::VAN));
    }

    #[test]
    fn state_id_zero_is_none() {
        assert!(PlayerStateId::NONE.is_none());
        assert!(PlayerStateId(0).is_none());
        assert!(!PlayerStateId(1).is_none());
        assert!(!PlayerStateId(-1).is_none());
    }

    #[test]
    fn traits_has_is_an_any_bit_test() {
        let traits = StateTraits(0b1010);
        assert!(traits.has(StateTraits(0b0010)));
        assert!(traits.has(StateTraits(0b0110)));
        assert!(!traits.has(StateTraits(0b0101)));
        assert!(!traits.has(StateTraits(0)));
    }

    /// INTERFACE §7: the bit of each named trait, as the callers pass it.
    #[test]
    fn the_named_traits_have_the_masks_of_the_plan() {
        let rows = [
            (StateTraits::IN_WATER, 0x1),
            (StateTraits::UNDERWATER, 0x2),
            (StateTraits::HIDDEN_FROM_ACTORS, 0x4),
            (StateTraits::DRONE, 0x8),
            (StateTraits::NO_MELT, 0x10),
            (StateTraits::CLOCKWORK_KAZOOIE, 0x20),
            (StateTraits::TALON_TROT, 0x40),
            (StateTraits::KAZOOIE_GLIDE, 0x200),
            (StateTraits::CARRYING, 0x400),
            (StateTraits::WALL_WALK, 0x800),
            (StateTraits::BEE_FLYING, 0x4000),
        ];
        for (named, mask) in rows {
            assert_eq!(named.0, mask);
            assert_eq!(named.0.count_ones(), 1, "{mask:#x} is one bit");
        }
    }

    /// INTERFACE §7: the control mask's seven bits, one each, and the reset.
    #[test]
    fn the_control_mask_bits_are_the_seven_of_the_reset() {
        let bits = [
            ControlMask::DRAWN,
            ControlMask::MOVEMENT,
            ControlMask::COLLISION,
            ControlMask::MARKER_HITS,
            ControlMask::ANIMATION,
            ControlMask::UPDATE,
            ControlMask::R_TAPS,
        ];
        for (index, bit) in bits.iter().enumerate() {
            assert_eq!(bit.0, 1 << index);
            assert!(ControlMask::ALL.has(*bit));
        }
        assert_eq!(
            bits.iter().fold(0, |all, bit| all | bit.0),
            ControlMask::ALL.0
        );
        assert!(!ControlMask(0x7D).has(ControlMask::MOVEMENT));
        assert!(ControlMask(0x03).has(ControlMask(0x03)));
        assert!(!ControlMask(0x01).has(ControlMask(0x03)));
    }

    /// INTERFACE §6.3 and §7: the ten state timers and the named ones.
    #[test]
    fn the_state_timers_named_so_far_are_inside_the_ten() {
        for id in [
            PlayerStateTimerId::CARRY_COOLDOWN,
            PlayerStateTimerId::WADING_BOOTS,
            PlayerStateTimerId::TURBO_TRAINERS,
            PlayerStateTimerId::INVULNERABILITY,
            PlayerStateTimerId::LEDGE_COOLDOWN,
            PlayerStateTimerId::INVISIBILITY,
        ] {
            assert!(usize::from(id.0) < PlayerStateTimerId::COUNT);
        }
        assert_eq!(PlayerStateTimerId::INVULNERABILITY.0, 4);
        assert_eq!(PlayerStateTimerId::LEDGE_COOLDOWN.0, 7);
        assert_eq!(PlayerStateTimerId::INVISIBILITY.0, 9);
    }

    /// INTERFACE §6.3: 22 classes are in use, class 0 is the pair's.
    #[test]
    fn the_state_classes_run_from_the_pair_to_the_snowball() {
        assert_eq!(StateClass::PAIR.0, 0);
        assert_eq!(StateClass::SNOWBALL.0, 22);
        assert_eq!(StateClass::CLIMB.0, 0xA);
        assert_eq!(StateClass::WADING_BOOTS.0, 8);
        assert_eq!(StateClass::FLY.0, 9);
    }

    #[test]
    fn only_a_reply_of_two_is_accepted() {
        assert!(InterruptReply::ACCEPTED.is_accepted());
        assert!(InterruptReply(2).is_accepted());
        assert!(!InterruptReply::IGNORED.is_accepted());
        assert!(!InterruptReply(0).is_accepted());
        assert!(!InterruptReply(3).is_accepted());
    }
}

#[cfg(test)]
mod constructor_tests {
    use super::test_world::TestWorld;
    use super::*;

    #[test]
    fn a_new_player_is_zeroed_but_for_its_slot() {
        let player = Player::<TestWorld>::new(PlayerSlot(5));
        assert_eq!(player.slot, PlayerSlot(5));
        assert_eq!(player.active, 0);
        assert_eq!(player.in_transition, 0);
        assert_eq!(player.plunge_speed, 0.0);
        assert!(player.deathmatch.is_none());
        assert!(player.state_memory.is_none());
        assert!(player.drone_memory.is_none());
        assert_eq!(player.drone_scratch, DroneScratch::default());
        assert_eq!(player.common.transformation, TransformationId::NONE);
        assert!(player.flags.bytes.iter().all(|&byte| byte == 0));
        assert!(player.lifecycle.deferred.is_none());
    }

    #[test]
    fn the_collision_block_starts_in_the_air_for_want_of_a_zero_medium() {
        let player = Player::<TestWorld>::new(PlayerSlot(0));
        assert_eq!(
            player.collision.medium,
            crate::actors::player::collision::Medium::Air
        );
    }

    #[test]
    fn two_players_of_a_slot_are_equal_in_every_block_but_the_header() {
        let a = Player::<TestWorld>::new(PlayerSlot(1));
        let b = Player::<TestWorld>::new(PlayerSlot(1));
        assert_eq!(a.slot, b.slot);
        assert_eq!(a.position, b.position);
        assert_eq!(a.state, b.state);
        assert_eq!(a.scratch, b.scratch);
    }

    #[test]
    fn a_new_roster_is_empty_and_zeroed() {
        let players = Players::<TestWorld>::new();
        assert!(players.slots.iter().all(Option::is_none));
        assert_eq!(players.leaving, [false; 8]);
        assert_eq!(players.drawn_last, [PlayerSlot(0); 8]);
        assert_eq!(
            (
                players.drawn_last_count,
                players.updating,
                players.removing_all
            ),
            (0, 0, 0)
        );
        assert_eq!(players.main, PlayerSlot(0));
        assert_eq!(
            (players.previous_main, players.previous_transformation),
            (0, 0)
        );
        assert!(players.party.members.is_none());
        assert!(players.state_table.is_empty());
        assert!(players.form_data.step_sound_sets.is_empty());
        assert!(
            players
                .form_data
                .knocked_states
                .iter()
                .all(|&state| state == 0)
        );
        assert_eq!(players.slot_health, [SlotHealth::default(); 8]);
    }
}
