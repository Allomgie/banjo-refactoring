//! The taxi pack (`TaxiPack`) and the passengers' library.
//!
//! Kazooie's taxi pack carries up to fifteen passengers from one map to another (slot 0 is never
//! put back). A slot keeps the passenger's handler table, its state, its event bits and two poses:
//! the current one and the committed one (position, yaw, map and a nine-bit field of the
//! passenger). At a map's start the passengers whose committed map is the current one are put back
//! through their own handler ([`init_taxi_pack`]). The passengers' library (`su/baddie/taxi`) flies
//! a passenger into the pack ([`start_flight`], [`fly`], [`enter_pack`], [`fly_into_pack`]), drops
//! it out ([`start_drop`], [`drop`]), restores it ([`restore`]) and spawns it ([`spawn_passenger`]).
//!
//! Ported from `core2/1EA4CD0.c` (the slot table, 15 functions) and `overlays/su/baddie/taxi.c`
//! (the library, 20 functions of the overlay `subaddietaxi`). The 17 eight-byte jump stubs of the
//! overlay are not ported (D-20).
//!
//! * The slot's byte +0x00 (the slot's number, written by the reset only, read nowhere) has no
//!   field (O10).
//! * The passengers' functions are free functions here, not methods of
//!   [`AbilitiesWorld`](super::AbilitiesWorld): no world implements that trait yet, and the
//!   passengers of wave 5 call them with their own world (`bt_game` wires them in wave 5).
//! * The drop keeps its time and the saved scale in the passenger's [`Motion`]
//!   (`anchor.x`, `anchor.y`): the passenger's kind state is the block the movement steps take, so the
//!   caller hands it in (Q-5b1-2), as to [`move_actor`](crate::subsystems::physics::PhysicsWorld).
//! * The yaw travels as a word in the original (the rotation's bits); the port passes the `f32`.
//! * The records of the overlay's data (the sounds, the particle script, the table of the
//!   passengers' actor ids) are ROM content: the world hands them out ([`TaxiContent`]).

use crate::actors::framework::array::ActorIndex;
use crate::actors::framework::components::AnimationId;
use crate::actors::framework::kind::ActorId;
use crate::actors::framework::kit::audio::SoundDesc;
use crate::actors::framework::markers::MarkerId;
use crate::actors::framework::messages::Message;
use crate::actors::framework::world::{ActorWorld, MusicWorld, ParticleScriptRef};
use crate::actors::player::appearance::bone_overrides::PoseAccess;
use crate::actors::player::{AttackKind, PlayersState};
use crate::subsystems::camera::shakes::ShakeAxis;
use crate::subsystems::physics::steps::{Motion, MoveResult, MoveSteps};
use crate::world::manager::ManagerWorld;
use crate::world::spatial::SurfaceFlags;
use bt_core::math::angle::{angle_difference_magnitude, pitch_of_vector, yaw_between_points};
use bt_core::math::float::{float_trap, truncate_to_i32};
use bt_core::math::geometry::lerp as lerp_points;
use bt_core::math::scalar::{lerp, remap_clamped};
use bt_core::math::trig::sin_radians;
use bt_core::math::vec3::{Vec3, set_xz_direction};
use bt_render::animation::PoseBuffers;

/// The number of slots (`D_8012AB70`, 16 of 0x30 bytes).
pub const SLOT_COUNT: usize = 16;

/// T1. The taxi pack (`D_8012AB70`).
#[derive(Default)]
pub struct TaxiPack {
    pub slots: [TaxiSlot; SLOT_COUNT],
}

/// One slot (0x30 bytes).
#[derive(Default)]
pub struct TaxiSlot {
    // +0x00: O10 (the slot's number, written by the reset only)
    /// +0x01.
    pub state: TaxiState,
    /// +0x02 (an s16).
    pub events: TaxiEvents,
    /// +0x04 \[O4; R-4.3 by Q-5a1-9 (b)\]: the passenger's handler table, by id.
    pub passenger: Option<PassengerRef>,
    /// +0x08: where the passenger is now.
    pub current: TaxiPose,
    /// +0x1C: where it is put back after a map change.
    pub committed: TaxiPose,
}

/// T2. A passenger's handler table, by id (`bt_game` maps it to the content's table).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PassengerRef(pub u16);

/// The event bits of a slot \[O3\]: [`SPARKLE`](Self::SPARKLE) 1, [`POP`](Self::POP) 2,
/// [`SHAKE`](Self::SHAKE) 4.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TaxiEvents(pub i16);

impl TaxiEvents {
    /// A sparkle each frame of the flight.
    pub const SPARKLE: i16 = 1;
    /// A pop (particles and sound) when the flight ends.
    pub const POP: i16 = 2;
    /// A shake of the camera when the flight ends.
    pub const SHAKE: i16 = 4;

    /// Whether any of the bits is set.
    pub fn has(self, bits: i16) -> bool {
        self.0 & bits != 0
    }
}

/// A slot's pose: 0x14 bytes.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TaxiPose {
    pub position: Vec3,
    pub yaw: f32,
    /// The map (a halfword; the original reads it sign-extended).
    pub map: i16,
    /// The passenger's nine-bit field of the behaviour word (a halfword).
    pub extra: i16,
}

/// A slot's state \[O2 not closed: the passengers store their own values; one call passes none\].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TaxiState(pub u8);

impl TaxiState {
    pub const FREE: Self = Self(0);
    pub const STORED: Self = Self(1);
    pub const CARRIED: Self = Self(2);
    /// Let out anywhere.
    pub const DROPPED: Self = Self(3);
    /// Dropped where asked.
    pub const DELIVERED: Self = Self(4);
    pub const LANDING: Self = Self(5);
    pub const FLYING: Self = Self(6);
}

/// T2. What a passenger's handler table holds (`bt_game` maps a [`PassengerRef`] to it).
pub struct PassengerHandlers<W> {
    /// Word 0 (C10): the passenger's pick-up, given the slot and two points; answers 2 for a
    /// passenger that has a jingle.
    pub pick: fn(&mut W, i32, &Vec3, &Vec3) -> i32,
    /// Word 1 (C4): puts the passenger back, given the slot, the point, the yaw and the slot's
    /// extra field.
    pub place: fn(&mut W, i32, &Vec3, f32, i16),
}

/// T4. `D_80800DB4`: the passengers' actor ids (22 entries; ROM content).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PassengerIds {
    pub ids: Vec<ActorId>,
}

impl PassengerIds {
    /// The actor id of a passenger (`func_80800CF0_subaddietaxi`).
    ///
    /// # Panics
    ///
    /// If the passenger lies beyond the table (the original reads beside it; N-5).
    #[doc(alias = "func_80800CF0_subaddietaxi")]
    pub fn actor_of(&self, passenger: i32) -> ActorId {
        usize::try_from(passenger)
            .ok()
            .and_then(|index| self.ids.get(index))
            .copied()
            .expect("taxi pack: passenger beyond the table")
    }
}

/// The overlay's data records (`D_80800D50`, `D_80800D5C`, `D_80800D68`, `D_80800D74`) and the
/// table of passengers: ROM content, handed out by the world.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TaxiContent {
    /// The passengers' actor ids.
    pub passenger_ids: PassengerIds,
    /// The sound of the pop (`D_80800D50`).
    pub pop_sound: SoundDesc,
    /// The sound of a restored passenger (`D_80800D5C`).
    pub restore_sound: SoundDesc,
    /// The sound of the drop's fade (`D_80800D68`).
    pub drop_sound: SoundDesc,
    /// The particle script of the pop (`D_80800D74`).
    pub pop_particles: ParticleScriptRef,
}

/// What the taxi pack needs from the content: the passengers' handler tables and the overlay's
/// data records (a narrow trait: both are wave 5's).
pub trait PassengersWorld: PlayersState {
    /// The handlers of a passenger (the original calls the getter in the slot's word +4).
    fn passenger_handlers(&mut self, passenger: PassengerRef) -> PassengerHandlers<Self>;
    /// The overlay's data records and the table of the passengers.
    fn taxi_content(&self) -> &TaxiContent;
}

/// A pose callback of an animation controller (`func_8008AEE4`).
pub type PoseCallback<W> = fn(&mut W, <W as PoseBuffers>::Buffer, i32);

/// The up-calls of the passengers' library (`su/baddie/taxi`): one method per callee the overlay
/// reaches that is not state of the pack, named by the callee's original in the doc. The world
/// implements each by calling the function it names (`bt_game` wires them in wave 5); the
/// oracle's adapter answers each as the stub of the callee. The actor's fade functions
/// (`subaddiefade_entrypoint_0` to `_2`) are methods of the actor and not up-calls.
pub trait TaxiServices: PassengersWorld + ActorWorld {
    /// `func_800D9078`: counts a timer down by the frame's time step; true when it reaches 0.
    fn step_timer(&mut self, timer: &mut f32) -> bool;
    /// `func_80102424`: plays an animation (the index is not negative).
    fn play_animation(&mut self, actor: ActorIndex, animation: i32);
    /// `func_80106790`: the actor of a marker.
    fn actor_of_marker(&mut self, marker: MarkerId) -> ActorIndex;
    /// `func_80104248`: the actor's animation controller; `None` for an actor without one.
    fn pose_controller(&mut self, actor: ActorIndex) -> Option<AnimationId>;
    /// `func_8008AEE4`: sets the pose callback of a controller.
    fn set_pose_callback(&mut self, controller: AnimationId, callback: PoseCallback<Self>);
    /// `func_8008AF04`: sets the argument the pose callback gets.
    fn set_pose_callback_argument(&mut self, controller: AnimationId, argument: i32);
    /// `func_80104580`: marks the actor's floor record as holding no floor.
    fn invalidate_floor(&mut self, actor: ActorIndex);
    /// `func_8010D254`: where the main player is (the framework's player sense).
    fn player_position(&mut self) -> Vec3;
    /// `func_80090010`: the main player's yaw.
    fn main_player_yaw(&mut self) -> f32;
    /// `func_8008FCC8`: the main player's attack on a target (the original's marker word).
    fn main_player_attack_on(&mut self, target: Option<MarkerId>) -> AttackKind;
    /// `func_800905C4`: the interrupt 0x48 of the main player with a marker and a word (the C
    /// declares no result; the machine code answers the interrupt's, \[D\]).
    fn main_player_interrupt_48(&mut self, target: Option<MarkerId>, word: i32) -> bool;
    /// `_fxsparkle_entrypoint_1`: a sparkle of a colour at a point.
    fn sparkle(&mut self, at: &Vec3, colour: i32);
    /// `func_800E1610`: starts a shake with a source at a point.
    fn start_shake_at(&mut self, axis: ShakeAxis, amplitude: f32, decay: f32, at: &Vec3);
    /// `func_800BBCB8`: a particle script run at a point with a count.
    fn create_from_script(
        &mut self,
        position: &Vec3,
        point: &Vec3,
        scale: f32,
        count: i32,
        script: ParticleScriptRef,
    );
    /// `_subaddieaudioquick_entrypoint_2`: plays a one-shot sound of an actor at a point.
    fn play_one_shot(&mut self, actor: ActorIndex, at: &Vec3, sound: SoundDesc);
    /// `func_8010B990`: the steps of the move word in row order, on the actor and its motion.
    fn move_actor(
        &mut self,
        actor: ActorIndex,
        motion: &mut Motion,
        steps: MoveSteps,
    ) -> MoveResult;
    /// `func_8010AA54`: the normal of the last wall a move step hit.
    fn last_wall_normal(&mut self) -> Vec3;
    /// `func_800C696C`: the height of the floor between two heights around a position.
    fn floor_height_between(
        &mut self,
        position: &Vec3,
        above: f32,
        below: f32,
        skip: SurfaceFlags,
    ) -> Option<f32>;
    /// `_subaddieDll_entrypoint_4`: the activity radius is everywhere, or the kind's.
    fn reset_activity_radius(&mut self, actor: ActorIndex, everywhere: bool);
    /// `func_801078DC`: a burst of particles over the actor's volumes; the cursor is the
    /// original's `s16 *` (here the flight block's).
    fn emit_burst(&mut self, actor: ActorIndex, cursor: &mut i16);
    /// `func_80108474`: spawns an actor at a point with a yaw; `None` where no actor results.
    fn spawn_at_point(&mut self, actor_id: ActorId, at: &Vec3, yaw: i32) -> Option<ActorIndex>;
    /// `func_8010108C`: sends a message with an argument to an actor.
    fn send_message(&mut self, actor: ActorIndex, message: Message, argument: i32);
}

/// The jump into the pack: the flight's scale at its end and during it, and the pop's scale.
const FLIGHT_SECONDS: f32 = 0.5;
/// The scale of a passenger inside the pack.
const SMALL_SCALE: f32 = 0.05;
/// The height of the flight's arc.
const ARC_HEIGHT: f32 = 200.0;
/// The sparkle's colour.
const SPARKLE_COLOUR: i32 = 0xB;
/// The bone the pack's pose callback scales.
const SCALED_BONE: usize = 0x12;
/// The smallest scale of a passenger flying into the pack.
const MINIMUM_SCALE: f32 = 0.01;
/// The progress at which the callback's argument stops following the reciprocal.
const REACH: f32 = 0.45;

/// The particles of a pop.
const POP_PARTICLES: i32 = 6;
/// The shake the end of a flight starts: the axis, the amplitude and the decay.
const SHAKE_AXIS: ShakeAxis = ShakeAxis(0);
const SHAKE_AMPLITUDE: f32 = 20.0;
const SHAKE_DECAY: f32 = 0.9;
/// The attack the main player must be in for a pick-up.
const PICK_UP_ATTACK: AttackKind = AttackKind(0x13);
/// The least alpha of a passenger that can be picked up.
const PICK_UP_ALPHA: u8 = 0x78;
/// The window in which the player faces a passenger, in degrees.
const PICK_UP_WINDOW: f32 = 90.0;
/// The fall's gravity (the vertical speed per frame).
const DROP_GRAVITY: f32 = -6800.0;
/// The drop's speed out of the pack.
const DROP_SPEED: f32 = 300.0;
/// Its lift.
const DROP_LIFT: f32 = 1800.0;
/// The drop's time, in seconds.
const DROP_SECONDS: f32 = 8.0;
/// The move word of the drop.
const DROP_MOVE: MoveSteps = MoveSteps(0x204024);
/// The result bits that end the fall: the floor and a wall.
const DROP_HITS: MoveResult = MoveResult(0x28);
/// The wall that counts as landed: the angle of its normal to the vertical differs from 90 by less
/// than this.
const WALL_TOLERANCE: f32 = 45.0;
/// The drop ends below this height.
const DROP_FLOOR: f32 = -30000.0;
/// The floor filter a claimed passenger gets (`+0x14`).
const CLAIMED_FILTER: u32 = 0x420021;
/// The message that tells a new passenger which one it is.
const PASSENGER_MESSAGE: Message = Message(0x44);

impl TaxiPack {
    fn slot(&self, slot: usize) -> &TaxiSlot {
        self.slots
            .get(slot)
            .expect("taxi pack: slot beyond the table")
    }

    fn slot_mut(&mut self, slot: usize) -> &mut TaxiSlot {
        self.slots
            .get_mut(slot)
            .expect("taxi pack: slot beyond the table")
    }

    /// The slot's state.
    ///
    /// # Panics
    ///
    /// If the slot lies beyond the table (the original reads beside it; N-1).
    #[doc(alias = "func_800CB3E0")]
    pub fn state(&self, slot: usize) -> TaxiState {
        self.slot(slot).state
    }

    /// The slot's event bits.
    ///
    /// # Panics
    ///
    /// As [`state`](Self::state).
    #[doc(alias = "func_800CB518")]
    pub fn events(&self, slot: usize) -> TaxiEvents {
        self.slot(slot).events
    }

    /// The pose the slot is put back at (the original copies position, yaw and map to its
    /// caller's variables, O6).
    ///
    /// # Panics
    ///
    /// As [`state`](Self::state).
    #[doc(alias = "func_800CB3FC")]
    pub fn committed(&self, slot: usize) -> &TaxiPose {
        &self.slot(slot).committed
    }

    /// The slot's current pose (O6).
    ///
    /// # Panics
    ///
    /// As [`state`](Self::state).
    #[doc(alias = "func_800CB45C")]
    pub fn current(&self, slot: usize) -> &TaxiPose {
        &self.slot(slot).current
    }

    /// Claims a free slot for a passenger: the state becomes stored, the passenger and the events
    /// are kept; false for a slot that is not free.
    ///
    /// # Panics
    ///
    /// As [`state`](Self::state).
    #[doc(alias = "func_800CB4D0")]
    pub fn claim(&mut self, slot: usize, passenger: PassengerRef, events: TaxiEvents) -> bool {
        let slot = self.slot_mut(slot);
        if slot.state != TaxiState::FREE {
            return false;
        }
        slot.state = TaxiState::STORED;
        slot.passenger = Some(passenger);
        slot.events = events;
        true
    }

    /// Empties all slots: state free, no passenger, the current yaw and position zero. The events,
    /// the map, the extra field and the committed pose stay.
    #[doc(alias = "func_800CB618")]
    pub fn reset(&mut self) {
        for slot in &mut self.slots {
            slot.state = TaxiState::FREE;
            slot.passenger = None;
            slot.current.yaw = 0.0;
            slot.current.position = Vec3::default();
        }
    }

    /// The passenger a slot carries: the id of its handler table.
    ///
    /// # Panics
    ///
    /// If the slot has no passenger (the original calls through the NULL word; N-2), and as
    /// [`state`](Self::state).
    pub fn passenger(&self, slot: usize) -> PassengerRef {
        self.slot(slot)
            .passenger
            .expect("taxi pack: slot without passenger")
    }

    /// Sets the slot's state (the original's `volatile char` function has no `return`; \[D\]).
    ///
    /// # Panics
    ///
    /// As [`state`](Self::state).
    #[doc(alias = "func_800CB698")]
    pub fn set_state(&mut self, slot: usize, state: TaxiState) {
        self.slot_mut(slot).state = state;
    }

    /// Sets the pose the slot is put back at: position, yaw and map (the extra field stays).
    ///
    /// # Panics
    ///
    /// As [`state`](Self::state).
    #[doc(alias = "func_800CB6B4")]
    pub fn store_committed(&mut self, slot: usize, position: &Vec3, yaw: f32, map: i16) {
        let committed = &mut self.slot_mut(slot).committed;
        committed.position = *position;
        committed.yaw = yaw;
        committed.map = map;
    }

    /// Commits the current pose: all four fields are copied.
    ///
    /// # Panics
    ///
    /// As [`state`](Self::state).
    #[doc(alias = "func_800CB70C")]
    pub fn commit(&mut self, slot: usize) {
        let slot = self.slot_mut(slot);
        slot.committed = slot.current;
    }

    /// Sets the slot's current pose.
    ///
    /// # Panics
    ///
    /// As [`state`](Self::state).
    #[doc(alias = "func_800CB764")]
    pub fn store_current(&mut self, slot: usize, pose: TaxiPose) {
        self.slot_mut(slot).current = pose;
    }
}

/// Puts a slot's passenger at a point through its own handler: the slot's extra field goes with it
/// (`func_800CB534`).
///
/// # Panics
///
/// If the slot has no passenger (the original calls through NULL; N-2), and as
/// [`TaxiPack::state`].
#[doc(alias = "func_800CB534")]
pub fn place_passenger<W: PlayersState + PassengersWorld>(
    world: &mut W,
    slot: usize,
    at: &Vec3,
    yaw: f32,
) {
    let pack = &world.players().taxi_pack;
    let (passenger, extra) = (pack.passenger(slot), pack.current(slot).extra);
    let handlers = world.passenger_handlers(passenger);
    (handlers.place)(world, slot as i32, at, yaw, extra);
}

/// Puts a slot's passenger where it was dropped, as delivered (state 4; `func_800CB598`; \[D\] the
/// original's `int` has no `return`).
///
/// # Panics
///
/// As [`place_passenger`].
#[doc(alias = "func_800CB598")]
pub fn drop_off<W: PlayersState + PassengersWorld>(
    world: &mut W,
    slot: usize,
    at: &Vec3,
    yaw: f32,
) {
    world
        .players_mut()
        .taxi_pack
        .set_state(slot, TaxiState::DELIVERED);
    place_passenger(world, slot, at, yaw);
}

/// Lets a slot's passenger out at a point, as dropped (state 3; `func_800CB5D4`; \[D\] the
/// original's `int` has no `return`).
///
/// # Panics
///
/// As [`place_passenger`].
#[doc(alias = "func_800CB5D4")]
pub fn drop_off_carried<W: PlayersState + PassengersWorld>(
    world: &mut W,
    slot: usize,
    at: &Vec3,
    yaw: f32,
) {
    world
        .players_mut()
        .taxi_pack
        .set_state(slot, TaxiState::DROPPED);
    place_passenger(world, slot, at, yaw);
}

/// The end of a map: nothing (`func_800CB610` is empty).
#[doc(alias = "func_800CB610")]
pub fn taxi_pack_map_end<W>(_world: &mut W) {}

/// The track the pick-up's jingle plays.
const PICK_UP_TRACK: i32 = 0xE;
/// Its volume.
const PICK_UP_VOLUME: i32 = 0x7FFF;

/// Picks a passenger up through its own handler; for the answer 2 the jingle starts. Returns the
/// handler's answer.
///
/// # Panics
///
/// If the slot has no passenger (N-2), and as [`TaxiPack::state`].
#[doc(alias = "func_800CB7C4")]
pub fn pick_passenger<W: PlayersState + PassengersWorld + MusicWorld>(
    world: &mut W,
    slot: usize,
    a: &Vec3,
    b: &Vec3,
) -> i32 {
    let passenger = world.players().taxi_pack.passenger(slot);
    let handlers = world.passenger_handlers(passenger);
    let answer = (handlers.pick)(world, slot as i32, a, b);
    if answer == 2 {
        world.start_track_at(PICK_UP_TRACK, PICK_UP_VOLUME);
    }
    answer
}

/// The pop of a passenger that arrives or lands: the particles and the sound at its position
/// (`func_80800C00_subaddietaxi`).
#[doc(alias = "func_80800C00_subaddietaxi")]
pub fn pop<W: TaxiServices>(world: &mut W, actor: ActorIndex) {
    let position = world.actors().get(actor).position;
    let (script, sound) = {
        let content = world.taxi_content();
        (content.pop_particles, content.pop_sound)
    };
    world.create_from_script(&position, &position, 1.0, POP_PARTICLES, script);
    world.play_one_shot(actor, &position, sound);
}

/// Starts a flight into the pack: the flight block holds where the passenger is and where it goes
/// and its scale, the scale becomes small and the timer half a second. With an animation (not
/// negative) it plays first (`subaddietaxi_entrypoint_0`; the original's second argument is not
/// read).
#[doc(alias = "subaddietaxi_entrypoint_0")]
pub fn start_flight<W: TaxiServices>(
    world: &mut W,
    actor: ActorIndex,
    target: &Vec3,
    animation: i32,
) {
    if animation >= 0 {
        world.play_animation(actor, animation);
    }
    let this = world.actors_mut().get_mut(actor);
    let (position, scale) = (this.position, this.scale);
    this.scale = SMALL_SCALE;
    let flight = &mut world.framework_mut().body.taxi_flight;
    flight.start = position;
    flight.target = *target;
    flight.saved_scale = scale;
    flight.timer = FLIGHT_SECONDS;
}

/// A frame of the flight along an arc: the scale, the position and the events; true when the
/// flight has ended (`subaddietaxi_entrypoint_1`). The slot's state becomes flying. With the timer
/// at 0 on entry the flight is over at once.
///
/// # Panics
///
/// As [`TaxiPack::state`].
#[doc(alias = "subaddietaxi_entrypoint_1")]
pub fn fly<W: TaxiServices>(world: &mut W, actor: ActorIndex, slot: usize) -> bool {
    let events = world.players().taxi_pack.events(slot);
    world
        .players_mut()
        .taxi_pack
        .set_state(slot, TaxiState::FLYING);
    if world.framework().body.taxi_flight.timer == 0.0 {
        return true;
    }
    if events.has(TaxiEvents::SPARKLE) {
        let position = world.actors().get(actor).position;
        world.sparkle(&position, SPARKLE_COLOUR);
    }
    let mut timer = world.framework().body.taxi_flight.timer;
    world.step_timer(&mut timer);
    world.framework_mut().body.taxi_flight.timer = timer;
    let flight = world.framework().body.taxi_flight;
    let t = remap_clamped(flight.timer, 0.0, FLIGHT_SECONDS, 0.0, 1.0);
    let this = world.actors_mut().get_mut(actor);
    this.scale = lerp(t, flight.saved_scale, SMALL_SCALE);
    lerp_points(&mut this.position, &flight.target, &flight.start, t);
    this.position.y += sin_radians(t * std::f32::consts::PI) * ARC_HEIGHT;
    world.invalidate_floor(actor);
    if flight.timer != 0.0 {
        return false;
    }
    let flight = &mut world.framework_mut().body.taxi_flight;
    flight.saved_scale = flight.timer;
    flight.start = Vec3::default();
    flight.target = Vec3::default();
    let position = world.actors().get(actor).position;
    if events.has(TaxiEvents::SHAKE) {
        world.start_shake_at(SHAKE_AXIS, SHAKE_AMPLITUDE, SHAKE_DECAY, &position);
    }
    if events.has(TaxiEvents::POP) {
        pop(world, actor);
    }
    true
}

/// Whether the main player faces the actor within `bound` degrees (strictly)
/// (`func_80800220_subaddietaxi`).
#[doc(alias = "func_80800220_subaddietaxi")]
pub fn player_faces<W: TaxiServices>(world: &mut W, actor: ActorIndex, bound: f32) -> bool {
    let player = world.player_position();
    let towards = yaw_between_points(&player, &world.actors().get(actor).position);
    angle_difference_magnitude(world.main_player_yaw(), towards) < bound
}

/// Whether the player can pick the passenger up: the slot is stored or landing, the player faces
/// it, it shows (alpha 0x78 or more), the main player is in the taxi attack and takes the
/// interrupt 0x48 (`subaddietaxi_entrypoint_2`). Each test runs only after the one before.
///
/// # Panics
///
/// As [`TaxiPack::state`].
#[doc(alias = "subaddietaxi_entrypoint_2")]
pub fn can_pick_up<W: TaxiServices>(world: &mut W, actor: ActorIndex, slot: usize) -> bool {
    let state = world.players().taxi_pack.state(slot);
    if state != TaxiState::STORED && state != TaxiState::LANDING {
        return false;
    }
    if !player_faces(world, actor, PICK_UP_WINDOW) {
        return false;
    }
    let this = world.actors().get(actor);
    if this.alpha() < PICK_UP_ALPHA {
        return false;
    }
    let marker = this.marker;
    world.main_player_attack_on(marker) == PICK_UP_ATTACK
        && world.main_player_interrupt_48(marker, slot as i32)
}

/// The pack's map end for a passenger: nothing (`subaddietaxi_entrypoint_3`, the interface
/// `free_taxi_pack`).
#[doc(alias = "subaddietaxi_entrypoint_3")]
pub fn free_taxi_pack<W>(_world: &mut W) {}

/// The start of a map: the passengers stored or flying whose committed map is the current one are
/// put back through their handler; a landing one first becomes stored with its pose committed
/// (`subaddietaxi_entrypoint_4`, the interface `init_taxi_pack`). Slot 0 is skipped.
///
/// # Panics
///
/// If a slot that is put back has no passenger (N-2).
#[doc(alias = "subaddietaxi_entrypoint_4")]
pub fn init_taxi_pack<W: PassengersWorld + ManagerWorld>(world: &mut W) {
    let map = i32::from(world.current_map().0);
    for slot in 1..SLOT_COUNT {
        match world.players().taxi_pack.state(slot) {
            TaxiState::LANDING => {
                let pack = &mut world.players_mut().taxi_pack;
                pack.commit(slot);
                pack.set_state(slot, TaxiState::STORED);
            }
            TaxiState::STORED | TaxiState::FLYING => {}
            _ => continue,
        }
        let pose = *world.players().taxi_pack.committed(slot);
        if i32::from(pose.map) == map {
            place_passenger(world, slot, &pose.position, pose.yaw);
        }
    }
}

/// Puts a passenger back at its current pose if that is on this map, else deletes it; the slot
/// becomes stored and commits (`subaddietaxi_entrypoint_5`). Returns whether it was put back.
///
/// # Panics
///
/// As [`TaxiPack::state`].
#[doc(alias = "subaddietaxi_entrypoint_5")]
pub fn restore<W: TaxiServices + ManagerWorld>(
    world: &mut W,
    actor: ActorIndex,
    slot: usize,
) -> bool {
    let pose = *world.players().taxi_pack.current(slot);
    let placed = i32::from(world.current_map().0) == i32::from(pose.map);
    if placed {
        let this = world.actors_mut().get_mut(actor);
        this.rotation.y = pose.yaw;
        this.position = pose.position;
        this.behaviour
            .set_placement_value(i32::from(pose.extra) as u32);
        this.start_fade_in();
        let sound = world.taxi_content().restore_sound;
        world.play_one_shot(actor, &pose.position, sound);
    } else {
        world.framework_mut().mark_for_deletion(actor);
    }
    let pack = &mut world.players_mut().taxi_pack;
    pack.set_state(slot, TaxiState::STORED);
    pack.commit(slot);
    placed
}

/// The pose callback of a passenger in the pack: the bone 0x12 gets the scale of the argument's
/// bits in all three axes (`subaddietaxi_entrypoint_6`).
#[doc(alias = "subaddietaxi_entrypoint_6")]
pub fn pack_scale_pose<W: PoseAccess>(
    world: &mut W,
    pose: <W as PoseBuffers>::Buffer,
    argument: i32,
) {
    let scale = f32::from_bits(argument.cast_unsigned());
    let scale = Vec3::new(scale, scale, scale);
    world.bone_pose_mut(pose).set_scale(SCALED_BONE, &scale);
}

/// The controller of a passenger's animation.
///
/// # Panics
///
/// If the actor has no controller (the original writes through NULL; N-3).
fn controller_of<W: TaxiServices>(world: &mut W, actor: ActorIndex) -> AnimationId {
    world
        .pose_controller(actor)
        .expect("taxi pack: passenger without animation")
}

/// Starts a passenger's flight into the pack by marker: the flight block holds its position and
/// scale, the pose callback of the pack is set with the argument 1.0, the passenger is opaque
/// (`subaddietaxi_entrypoint_7`).
///
/// # Panics
///
/// If the actor has no controller (N-3).
#[doc(alias = "subaddietaxi_entrypoint_7")]
pub fn enter_pack<W: TaxiServices + PoseAccess>(world: &mut W, marker: MarkerId) {
    let actor = world.actor_of_marker(marker);
    let this = world.actors().get(actor);
    let (position, scale) = (this.position, this.scale);
    let flight = &mut world.framework_mut().body.taxi_flight;
    flight.start = position;
    flight.saved_scale = scale;
    let controller = controller_of(world, actor);
    world.set_pose_callback(controller, pack_scale_pose::<W>);
    world.set_pose_callback_argument(controller, 1.0f32.to_bits().cast_signed());
    world
        .actors_mut()
        .get_mut(actor)
        .set_alpha_and_stop_fade(0xFF);
}

/// The reciprocal of a flight's progress.
///
/// # Panics
///
/// If the progress is 0: the original divides by zero, which raises a floating-point exception on
/// the console (the message starts with the float trap's; N-6).
fn reciprocal(progress: f32) -> f32 {
    if progress == 0.0 {
        float_trap(format_args!("taxi pack: flight progress of zero"));
    }
    1.0 / progress
}

/// A frame of a passenger's flight into the pack: its sparkle, its place between the flight's
/// start and `target` (`t`), its scale and the pose callback's argument from the `progress`
/// (`subaddietaxi_entrypoint_8`).
///
/// # Panics
///
/// If the actor has no controller (N-3), if the progress is 0 (the reciprocal's division by zero;
/// N-6), and as [`TaxiPack::state`].
#[doc(alias = "subaddietaxi_entrypoint_8")]
pub fn fly_into_pack<W: TaxiServices>(
    world: &mut W,
    marker: MarkerId,
    target: &Vec3,
    t: f32,
    progress: f32,
    slot: usize,
) {
    let actor = world.actor_of_marker(marker);
    let flight = world.framework().body.taxi_flight;
    if world
        .players()
        .taxi_pack
        .events(slot)
        .has(TaxiEvents::SPARKLE)
    {
        let position = world.actors().get(actor).position;
        world.sparkle(&position, SPARKLE_COLOUR);
    }
    let this = world.actors_mut().get_mut(actor);
    lerp_points(&mut this.position, target, &flight.start, t);
    this.scale = remap_clamped(progress, 0.0, 1.0, MINIMUM_SCALE, flight.saved_scale);
    let argument = if REACH < progress {
        reciprocal(progress)
    } else {
        remap_clamped(progress, 0.0, REACH, MINIMUM_SCALE, reciprocal(progress))
    };
    let controller = controller_of(world, actor);
    world.set_pose_callback_argument(controller, argument.to_bits() as i32);
}

/// Stores the passenger's position in its slot's committed pose unless the actor is marked for
/// deletion (the lifecycle's bit 17; `subaddietaxi_entrypoint_9`): position, yaw and the current
/// map.
///
/// # Panics
///
/// As [`TaxiPack::state`].
#[doc(alias = "subaddietaxi_entrypoint_9")]
pub fn store_position<W: PassengersWorld + ActorWorld + ManagerWorld>(
    world: &mut W,
    actor: ActorIndex,
    slot: usize,
) {
    let this = world.actors().get(actor);
    if this.lifecycle.pending_delete() {
        return;
    }
    let (position, yaw) = (this.position, this.rotation.y);
    let map = world.current_map().0 as i16;
    world
        .players_mut()
        .taxi_pack
        .store_committed(slot, &position, yaw, map);
}

/// Starts a passenger's drop out of the pack: gravity, a velocity along its yaw with a lift, the
/// time and the scale saved in the motion, the scale small, the activity radius everywhere and the
/// burst's cursor at 0 (`subaddietaxi_entrypoint_10`; \[D\] the original's `int` has no `return`).
/// With an animation (not negative) it plays first.
///
/// # Panics
///
/// If the yaw's turns do not fit an `i32` (the sine's trap).
#[doc(alias = "subaddietaxi_entrypoint_10")]
pub fn start_drop<W: TaxiServices>(
    world: &mut W,
    actor: ActorIndex,
    motion: &mut Motion,
    animation: i32,
) {
    if animation >= 0 {
        world.play_animation(actor, animation);
    }
    let this = world.actors_mut().get_mut(actor);
    motion.vertical = DROP_GRAVITY;
    set_xz_direction(&mut motion.velocity, this.rotation.y, DROP_SPEED);
    motion.velocity.y = DROP_LIFT;
    motion.anchor.x = DROP_SECONDS;
    motion.anchor.y = this.scale;
    this.scale = SMALL_SCALE;
    world.reset_activity_radius(actor, true);
    world.framework_mut().body.taxi_flight.burst_cursor = 0;
}

/// A frame of a passenger's drop: the slot becomes landing; while the fall lasts the move, the
/// landing test and the floor; then the fade and the scale from the drop's time; true when it has
/// ended (`subaddietaxi_entrypoint_11`).
///
/// # Panics
///
/// As [`TaxiPack::state`].
#[doc(alias = "subaddietaxi_entrypoint_11")]
pub fn drop<W: TaxiServices>(
    world: &mut W,
    actor: ActorIndex,
    motion: &mut Motion,
    slot: usize,
) -> bool {
    world
        .players_mut()
        .taxi_pack
        .set_state(slot, TaxiState::LANDING);
    world.step_timer(&mut motion.anchor.x);
    if motion.vertical != 0.0 {
        fall(world, actor, motion, slot);
    }
    fade(world, actor, motion)
}

/// The fall of [`drop`]: the sparkle, the move, the landing and the floor.
fn fall<W: TaxiServices>(world: &mut W, actor: ActorIndex, motion: &mut Motion, slot: usize) {
    let events = world.players().taxi_pack.events(slot);
    if events.has(TaxiEvents::SPARKLE) {
        let position = world.actors().get(actor).position;
        world.sparkle(&position, SPARKLE_COLOUR);
    }
    let hit = world.move_actor(actor, motion, DROP_MOVE);
    if !hit.any(DROP_HITS) {
        return;
    }
    let mut landed = hit.any(MoveResult::LANDED);
    if hit.any(MoveResult::HIT_WALL) {
        let normal = world.last_wall_normal();
        landed |= match pitch_of_vector(&normal) {
            Some(angle) => angle_difference_magnitude(angle, 90.0) < WALL_TOLERANCE,
            None => normal.y > 0.0,
        };
    }
    if !landed {
        return;
    }
    motion.velocity = Vec3::default();
    motion.vertical = 0.0;
    let this = world.actors().get(actor);
    let (position, mask) = (this.position, SurfaceFlags(this.collision_filter));
    if let Some(floor) = world.floor_height_between(&position, 50.0, -50.0, mask)
        && position.y < floor
    {
        world.actors_mut().get_mut(actor).position.y = floor;
    }
    let position = world.actors().get(actor).position;
    if events.has(TaxiEvents::SHAKE) {
        world.start_shake_at(SHAKE_AXIS, SHAKE_AMPLITUDE, SHAKE_DECAY, &position);
    }
    if events.has(TaxiEvents::POP) {
        pop(world, actor);
    }
}

/// The fade of [`drop`]: the alpha and the scale from the drop's time, the sound at the first
/// frame the alpha is below full, the burst while it is, and the end.
fn fade<W: TaxiServices>(world: &mut W, actor: ActorIndex, motion: &Motion) -> bool {
    let before = world.actors().get(actor).alpha();
    let time = motion.anchor.x;
    let this = world.actors_mut().get_mut(actor);
    this.set_alpha_and_stop_fade(
        truncate_to_i32(remap_clamped(time, 0.0, 1.0, 0.0, 255.0)).cast_unsigned(),
    );
    this.scale = remap_clamped(time, 7.7, DROP_SECONDS, motion.anchor.y, SMALL_SCALE);
    let position = this.position;
    if before == 255 && this.alpha() != 255 {
        let sound = world.taxi_content().drop_sound;
        world.play_one_shot(actor, &position, sound);
    }
    if world.actors().get(actor).alpha() != 255 {
        burst(world, actor);
    }
    if time == 0.0 || world.actors().get(actor).position.y < DROP_FLOOR {
        world.reset_activity_radius(actor, false);
        return true;
    }
    false
}

/// The fade-in's burst over the actor's volumes with the cursor of the flight block
/// (`func_801078DC(actor, flight + 0x20)`).
fn burst<W: TaxiServices>(world: &mut W, actor: ActorIndex) {
    let mut cursor = world.framework().body.taxi_flight.burst_cursor;
    world.emit_burst(actor, &mut cursor);
    world.framework_mut().body.taxi_flight.burst_cursor = cursor;
}

/// Whether the fall of a passenger is over: its vertical speed is 0 (`subaddietaxi_entrypoint_12`).
#[doc(alias = "subaddietaxi_entrypoint_12")]
pub fn landed(motion: &Motion) -> bool {
    motion.vertical == 0.0
}

/// Claims a slot for a passenger: when it was free, its current pose becomes the passenger's
/// (position, yaw, the current map and the nine-bit field of its behaviour word) and is committed;
/// the passenger's floor filter is set either way (`subaddietaxi_entrypoint_13`).
///
/// # Panics
///
/// As [`TaxiPack::state`].
#[doc(alias = "subaddietaxi_entrypoint_13")]
pub fn claim<W: PassengersWorld + ActorWorld + ManagerWorld>(
    world: &mut W,
    actor: ActorIndex,
    slot: usize,
    passenger: PassengerRef,
    events: TaxiEvents,
) -> bool {
    let claimed = world.players_mut().taxi_pack.claim(slot, passenger, events);
    if claimed {
        let map = world.current_map().0 as i16;
        let this = world.actors().get(actor);
        let pose = TaxiPose {
            position: this.position,
            yaw: this.rotation.y,
            map,
            extra: this.behaviour.placement_value() as i16,
        };
        let pack = &mut world.players_mut().taxi_pack;
        pack.store_current(slot, pose);
        pack.commit(slot);
    }
    world.actors_mut().get_mut(actor).collision_filter = CLAIMED_FILTER;
    claimed
}

/// Starts a passenger's fade-in: the burst's cursor at 0 and the activity radius everywhere
/// (`subaddietaxi_entrypoint_14`).
#[doc(alias = "subaddietaxi_entrypoint_14")]
pub fn start_fade_in<W: TaxiServices>(world: &mut W, actor: ActorIndex) {
    world.framework_mut().body.taxi_flight.burst_cursor = 0;
    world.reset_activity_radius(actor, true);
}

/// A frame of the fade-in: the burst; at full alpha the activity radius is the kind's again and
/// the fade is over (`subaddietaxi_entrypoint_15`).
#[doc(alias = "subaddietaxi_entrypoint_15")]
pub fn fade_in<W: TaxiServices>(world: &mut W, actor: ActorIndex) -> bool {
    burst(world, actor);
    if world.actors().get(actor).alpha() == 0xFF {
        world.reset_activity_radius(actor, false);
        return true;
    }
    false
}

/// Spawns a passenger from the words of a deferred call: its number, the point's three floats (as
/// bits), the yaw's float (as bits) and the nine-bit field (`subaddietaxi_entrypoint_16`). The
/// actor gets the field and the message 0x44 with the number.
///
/// # Panics
///
/// If the number lies beyond the table (N-5), if the spawn answers no actor (the original reads
/// through NULL; N-4), and if there are fewer than six words.
#[doc(alias = "subaddietaxi_entrypoint_16")]
pub fn spawn_passenger<W: TaxiServices>(world: &mut W, args: &[u32]) {
    let passenger = args[0] as i32;
    let point = Vec3::new(
        f32::from_bits(args[1]),
        f32::from_bits(args[2]),
        f32::from_bits(args[3]),
    );
    let yaw = f32::from_bits(args[4]);
    let actor_id = world.taxi_content().passenger_ids.actor_of(passenger);
    let actor = world
        .spawn_at_point(actor_id, &point, truncate_to_i32(yaw))
        .expect("taxi pack: no actor for the passenger");
    world
        .actors_mut()
        .get_mut(actor)
        .behaviour
        .set_placement_value(args[5]);
    world.send_message(actor, PASSENGER_MESSAGE, passenger);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_free_slot_is_claimed_once() {
        let mut pack = TaxiPack::default();
        assert!(pack.claim(3, PassengerRef(7), TaxiEvents(5)));
        assert_eq!(pack.state(3), TaxiState::STORED);
        assert_eq!(pack.events(3), TaxiEvents(5));
        assert!(!pack.claim(3, PassengerRef(8), TaxiEvents(0)));
        assert_eq!(pack.slots[3].passenger, Some(PassengerRef(7)));
    }

    #[test]
    fn the_reset_keeps_the_events_and_the_committed_pose() {
        let mut pack = TaxiPack::default();
        pack.claim(2, PassengerRef(1), TaxiEvents(3));
        pack.store_current(
            2,
            TaxiPose {
                position: Vec3::new(1.0, 2.0, 3.0),
                yaw: 90.0,
                map: 5,
                extra: 9,
            },
        );
        pack.commit(2);
        pack.reset();
        assert_eq!(pack.state(2), TaxiState::FREE);
        assert_eq!(pack.slots[2].passenger, None);
        assert_eq!(pack.events(2), TaxiEvents(3));
        assert_eq!(pack.current(2).position, Vec3::default());
        assert_eq!(pack.current(2).yaw, 0.0);
        assert_eq!(pack.current(2).map, 5);
        assert_eq!(pack.committed(2).map, 5);
    }

    #[test]
    fn the_commit_copies_the_whole_pose_and_the_store_leaves_the_extra_field() {
        let mut pack = TaxiPack::default();
        let pose = TaxiPose {
            position: Vec3::new(4.0, 5.0, 6.0),
            yaw: 10.0,
            map: -2,
            extra: 7,
        };
        pack.store_current(1, pose);
        pack.commit(1);
        assert_eq!(*pack.committed(1), pose);
        pack.store_committed(1, &Vec3::new(1.0, 1.0, 1.0), 20.0, 3);
        assert_eq!(pack.committed(1).extra, 7);
        assert_eq!(pack.committed(1).map, 3);
    }

    #[test]
    #[should_panic(expected = "taxi pack: slot without passenger")]
    fn a_slot_without_passenger_panics_when_its_passenger_is_asked_for() {
        TaxiPack::default().passenger(4);
    }

    #[test]
    fn the_passenger_of_a_claimed_slot_is_its_own() {
        let mut pack = TaxiPack::default();
        pack.claim(4, PassengerRef(9), TaxiEvents(0));
        assert_eq!(pack.passenger(4), PassengerRef(9));
    }

    #[test]
    #[should_panic(expected = "floating-point exception: taxi pack: flight progress of zero")]
    fn a_flight_progress_of_zero_is_the_floating_point_exception() {
        reciprocal(0.0);
    }

    #[test]
    #[should_panic(expected = "floating-point exception: taxi pack: flight progress of zero")]
    fn a_flight_progress_of_negative_zero_is_the_floating_point_exception() {
        reciprocal(-0.0);
    }

    #[test]
    fn the_reciprocal_of_a_progress_is_one_over_it() {
        assert_eq!(reciprocal(0.5), 2.0);
        assert_eq!(reciprocal(-0.25), -4.0);
    }

    #[test]
    #[should_panic(expected = "taxi pack: slot beyond the table")]
    fn a_slot_beyond_the_table_panics() {
        TaxiPack::default().state(16);
    }

    #[test]
    #[should_panic(expected = "taxi pack: passenger beyond the table")]
    fn a_passenger_beyond_the_table_panics() {
        PassengerIds {
            ids: vec![ActorId(1)],
        }
        .actor_of(1);
    }

    #[test]
    fn a_passenger_of_the_table_has_its_id() {
        let ids = PassengerIds {
            ids: vec![ActorId(0xFFFF), ActorId(0x142)],
        };
        assert_eq!(ids.actor_of(1), ActorId(0x142));
    }
}
