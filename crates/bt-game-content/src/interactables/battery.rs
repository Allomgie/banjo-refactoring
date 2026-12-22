//! The batteries of Grunty Industries (TU `ch/factory/battery.c`, overlay `chfactorybattery`, the
//! 22 functions of its battery part; the four functions of the floors' doors belong to
//! `battery_door`). A battery (actor 0x28C) is a carriable kind: it wanders its territory on a
//! route, shocks the player who touches it, can be stunned with an egg, can be possessed and driven
//! (Bottles' revenge, wave 6), is picked up into the taxi pack as a passenger (a slot 3 to 6, by
//! its placement) and is dropped at its floor's socket, where it sets the floor's flag that opens
//! the battery door of the floor.
//!
//! The kind's state is its animation entry (the number the territory's state bits keep): the
//! constants of [`states`].
//!
//! | Original | Rust |
//! |---|---|
//! | `chfactorybattery_entrypoint_0` | [`passenger_handlers`] |
//! | `chfactorybattery_entrypoint_1` | [`battery_info`] (with the registration [`battery_kinds`]) |
//! | `func_8080000C_chfactorybattery` | [`snap_to_placement`] |
//! | `func_80800050_chfactorybattery` | [`on_taxi_event`] |
//! | `func_8080019C_chfactorybattery` | [`place_passenger`] |
//! | `func_808001F8_chfactorybattery` | [`activate`] |
//! | `func_808003C0_chfactorybattery` | [`pick_passenger`] |
//! | `func_80800444_chfactorybattery` | [`floor_done`] |
//! | `func_80800480_chfactorybattery` | [`floor_flag`] |
//! | `func_808004E8_chfactorybattery` | [`on_battery_floor`] |
//! | `func_80800558_chfactorybattery` | [`slot_delivered`] |
//! | `func_80800580_chfactorybattery` | [`socket`] |
//! | `func_80800678_chfactorybattery` | [`taxi_slot`] |
//! | `func_808006E4_chfactorybattery` | [`make_light`] |
//! | `func_80800760_chfactorybattery` | [`update_light`] |
//! | `func_808008C8_chfactorybattery` | [`update_spark_part`] |
//! | `func_80800948_chfactorybattery` | [`update_sounds`] |
//! | `func_808009C8_chfactorybattery` | [`push_player_out`] |
//! | `func_80800AB8_chfactorybattery` | [`update`] |
//! | `func_80801040_chfactorybattery` | [`on_message`] |
//! | `func_8080130C_chfactorybattery` | [`enter_state`] |
//! | `func_808014C0_chfactorybattery` | [`on_remove`] |
//!
//! # Equivalence decisions
//!
//! - **\[D\] The results the C never sets.** `floor_flag` answers `Option<GameFlag>` (the original's
//!   0 is no flag; the battery door's module calls it), `socket` returns the point with its yaw
//!   and `None` for a map that has no socket, and `slot_delivered` returns the flag test the
//!   machine code leaves in the result register. `snap_to_placement` returns nothing (no caller
//!   reads its result).
//! - **\[O\] A panic where the original reads an unwritten stack word.** `snap_to_placement` panics
//!   when the node prop search finds nothing (the original copies a point the search did not
//!   write), and a battery delivered on a map that has no socket panics (the same read).
//! - **The route's block as the variant.** The original keeps the last steering step's block bits
//!   in the actor's nine-bit variant (`placement_value`); the port does the same (a block of more
//!   than nine bits does not exist).
//! - **The leak.** No hook frees the light; the list is cleared with the map (as the original).
//! - **The standard slots.** The descriptor's other slots hold the framework's functions
//!   (`func_80105834`, `func_801018A4`, `func_80108ED0`, `func_80107C2C`).

use crate::interactables::kind_data;
use crate::kind::{ActorInfo, KindEntry, KindState, block, float_of_word, set_block, word_of};
use crate::state::ContentWorld;
use bt_core::math::angle::yaw_between_points;
use bt_core::math::color::{IntRgb, lerp_int_rgb};
use bt_core::math::curve_lookup::{CurvePoint, evaluate};
use bt_core::math::float::truncate_to_i32;
use bt_core::math::trig::sin_degrees;
use bt_core::math::vec3::{ShortVec3, Vec3, distance};
use bt_game_core::actors::framework::animation::playback::AnimationIndex;
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::kind::{ActorId, KindDataRef};
use bt_game_core::actors::framework::kit::audio::SoundDesc;
use bt_game_core::actors::framework::kit::route::{
    Headings, SteerBlock, SteerOptions, SteerResult,
};
use bt_game_core::actors::framework::kit::stun_fx::StunFx;
use bt_game_core::actors::framework::markers::set_collidable;
use bt_game_core::actors::framework::messages::{Message, send_message};
use bt_game_core::actors::framework::respawn::RespawnState;
use bt_game_core::actors::framework::world::ActorWorld;
use bt_game_core::actors::player::PlayerSlot;
use bt_game_core::actors::player::abilities::taxi_pack::{
    PassengerHandlers, PassengerRef, TaxiEvents, TaxiState,
};
use bt_game_core::subsystems::effects::lights::LightServices;
use bt_game_core::subsystems::physics::steps::{Motion, MoveResult, MoveSteps};
use bt_game_core::subsystems::progress::GameFlag;
use bt_game_core::world::manager::MapId;
use bt_game_core::world::spatial::ZoneVolume;
use bt_render::lighting::light_list::LightId;

/// The overlay `chfactorybattery`'s place in the overlay table.
pub const OVERLAY: u16 = 577;
/// Where the descriptor lies: `D_80801BA8_chfactorybattery`.
pub const BATTERY_DATA: KindDataRef = kind_data(OVERLAY, 0x8080_1BA8);
/// The actor id the kind is registered under.
pub const BATTERY: ActorId = ActorId(0x28C);
/// The passenger's reference in the taxi pack (the id of its handler table: the battery's).
pub const PASSENGER: PassengerRef = PassengerRef(0x28C);

/// The states of the battery: the animation entries of its table (the number feeds
/// [`enter_state`]).
pub mod states {
    use bt_game_core::actors::framework::animation::playback::AnimationIndex;

    /// Stunned by an egg, standing.
    pub const STUNNED: AnimationIndex = AnimationIndex(1);
    /// Carried in the pack's hands (the pick-up).
    pub const CARRIED: AnimationIndex = AnimationIndex(2);
    /// Flying into the pack.
    pub const FLYING: AnimationIndex = AnimationIndex(3);
    /// Falling out of the pack.
    pub const FALLING: AnimationIndex = AnimationIndex(4);
    /// Delivered into its socket.
    pub const DELIVERED: AnimationIndex = AnimationIndex(5);
    /// Wandering its territory.
    pub const WANDERING: AnimationIndex = AnimationIndex(6);
    /// Shocking the player who touched it.
    pub const SHOCKING: AnimationIndex = AnimationIndex(7);
    /// Driven by the player.
    pub const DRIVEN: AnimationIndex = AnimationIndex(8);
    /// Driven and stunned.
    pub const DRIVEN_STUNNED: AnimationIndex = AnimationIndex(9);
    /// Driven and shocking.
    pub const DRIVEN_SHOCKING: AnimationIndex = AnimationIndex(10);
    /// Delivered, and at rest in its socket (the map was left and entered again).
    pub const SOCKET: AnimationIndex = AnimationIndex(13);
}

use states::{
    CARRIED, DELIVERED, DRIVEN, DRIVEN_SHOCKING, DRIVEN_STUNNED, FALLING, FLYING, SHOCKING, SOCKET,
    STUNNED, WANDERING,
};

/// The id of the node props the battery snaps to (its own actor id).
const SNAP_PROP: i32 = 0x28C;
/// The scale of a battery and its collision scale.
const SCALE: f32 = 0.45;
const COLLISION_SCALE: f32 = 0.6;
/// The animation a drop starts with, and the one a flight into the pack starts with.
const DROP_ANIMATION: i32 = 4;
const FLIGHT_ANIMATION: i32 = 3;
/// The pack's events of a claimed battery: the sparkle and the pop.
const CLAIM_EVENTS: TaxiEvents = TaxiEvents(3);
/// The flag of the first floor's battery; the delivered slots' flags follow it (`0x1B1 + slot`).
const SLOT_FLAG_BASE: u16 = 0x1B1;
/// The floors: the map each lies in, the flag that opens its door and its socket (the point and the
/// yaw of the battery standing in it).
const FLOORS: [(u16, u16); 4] = [
    (0x101, 0x1B0),
    (0x106, 0x1B1),
    (0x109, 0x1B2),
    (0x10B, 0x1B3),
];
/// The sockets: the points as the original's float bits, and the yaws.
const SOCKETS: [(u16, [u32; 3], f32); 4] = [
    (0x101, [0x451D_9000, 0x443B_8000, 0xC51E_1000], 310.0),
    (0x106, [0x45C4_F800, 0x44C1_C000, 0xC476_8000], 180.0),
    (0x109, [0xC392_8000, 0x4248_0000, 0x4524_A000], 180.0),
    (0x10B, [0x4565_E000, 0x43AF_0000, 0xC4F9_4000], 90.0),
];
/// The placements that name a slot: the batteries the map's setup places (0x51, 0x5C, 0x63 and
/// 0x65 for the slots 3 to 6).
const PLACED_SLOTS: [(u32, i32); 4] = [(0x51, 3), (0x5C, 4), (0x63, 5), (0x65, 6)];
/// The distance within which a battery counts as brought to its socket.
const SOCKET_RANGE: f32 = 1000.0;
/// The bone the stun effect and the light follow.
const STUN_BONE: i32 = 4;
/// The shock the player takes: the kind of the hit.
const SHOCK_KIND: i32 = 5;
/// The seconds of the stun, of the shock and of a drive's burst.
const STUN_SECONDS: f32 = 6.0;
const SHOCK_SECONDS: f32 = 1.0;
const BURST_SECONDS: f32 = 2.0;
/// The speed of a wanderer (before the curve), and of the drive's stick.
const WANDER_SPEED: f32 = 800.0;
const STICK_SPEED: f32 = 600.0;
/// The route steps: the move word, the steer's options and distance, and the turn's limits.
const WANDER_MOVE: MoveSteps = MoveSteps(0x30_5425);
const STEER_OPTIONS: SteerOptions = SteerOptions(0x4803);
const STEER_DISTANCE: f32 = 200.0;
const TURN_MASK: u32 = 0x3F;
const TURN_CHANCE: f32 = 0.4;
const TURN_MIN: i32 = 0x14;
const TURN_MAX: i32 = 0x28;
const AFTER_STEP_LIMIT: f32 = 0.3;
const AFTER_STEP_SPEED: f32 = 1.0;
const AFTER_STEP_ACCELERATION: f32 = 300.0;
/// How far the aim may stray from the direction of the territory's volume, in degrees.
const AIM_WINDOW: f32 = 90.0;
/// The drive's hop: the move word, the bits that undo a step, the animation time from which the
/// battery hops, and the yaw's damping.
const DRIVE_MOVE: MoveSteps = MoveSteps(0x20_1005);
const DRIVE_UNDO: MoveResult = MoveResult(0x20);
const HOP_FROM: f32 = 0.5;
const DAMP_FACTOR: f32 = 1.5;
const DAMP_DEAD_ZONE: f32 = 1.0;
const DAMP_MAX_STEP: f32 = 20.0;
/// The button of the drive's burst (`kit::joy`'s button number).
const BURST_BUTTON: i32 = 1;
/// The marker's size on the plan: the collision scale times this is stored as the centre's height.
const CENTRE_PER_SCALE: f32 = 120.0;
/// The light: its flags and the lit flag, and the blending range of a spark.
const LIGHT_FLAGS: i32 = 3;
const SPARK_LIGHT_FROM: f32 = 0.7;
const SPARK_LIGHT_TO: f32 = 1.0;
/// The sound's time and the model part the spark shows.
const STEP_SOUND_TIME: f32 = 0.5;
const SPARK_PART: i32 = 3;
/// The pushing cylinder: its factor of the model's radius.
const PUSH_RADIUS_FACTOR: f32 = 0.25;
/// The touch the shock sends itself: by the player standing in the cylinder.
const NO_ARGUMENT: i32 = 0;

/// The ROM content of the module: the lights' colours, the sounds and the speed curve of the
/// wanderer (`D_80801B3C_chfactorybattery` to `D_80801B88_chfactorybattery`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BatteryData {
    /// The light of a stunned battery (`D_80801B3C`).
    pub stunned_light: IntRgb,
    /// The dark end of a spark's light (`D_80801B48`).
    pub spark_light_dark: IntRgb,
    /// The bright end of a spark's light (`D_80801B54`).
    pub spark_light_bright: IntRgb,
    /// The step's sound (`D_80801B60`).
    pub step_sound: SoundDesc,
    /// The sound of a spark's loop (`D_80801B78`).
    pub spark_sound: SoundDesc,
    /// The curve of the wanderer's speed over its animation (`D_80801B88`, four points).
    pub speed_curve: [CurvePoint; 4],
}

/// The local block of a battery: its motion (the speed the route and the drive set).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BatteryLocal {
    /// The block's 0x20 bytes.
    pub motion: Motion,
}

impl KindState for BatteryLocal {}

/// The data block 0 of a battery: the stun effect (8 bytes).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BatteryStun(pub StunFx);

impl KindState for BatteryStun {}

/// The data block 1 of a battery: the route's result (12 bytes).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BatteryRoute(pub SteerResult);

impl KindState for BatteryRoute {}

/// What the battery asks of the world besides the actors: one method per original callee that
/// leaves the content and whose port item's bound lies outside `ActorWorld` (rule 19a).
pub trait BatteryServices: ActorWorld {
    /// `_gccubesearch_entrypoint_12`: the position of the nearest node prop of an id
    /// (`nearest_prop_position_by_id`; bound `SpatialState + ActorWorld`).
    fn nearest_prop_position_by_id(&mut self, id: i32, reference: &Vec3) -> Option<Vec3>;
    /// `func_800CB3E0`: the state of a slot of the taxi pack (`TaxiPack::state`; bound
    /// `PlayersState`).
    fn taxi_state(&mut self, slot: usize) -> TaxiState;
    /// `_subaddietaxi_entrypoint_10`: starts a passenger's fall out of the pack (`start_drop`;
    /// bound `TaxiServices`).
    fn taxi_start_drop(&mut self, actor: ActorIndex, motion: &mut Motion, animation: i32);
    /// `_subaddietaxi_entrypoint_0`: starts a passenger's flight into the pack (`start_flight`;
    /// bound `TaxiServices`).
    fn taxi_start_flight(&mut self, actor: ActorIndex, target: &Vec3, animation: i32);
    /// `_subaddietaxi_entrypoint_1`: a frame of the flight; whether it is over (`fly`; bound
    /// `TaxiServices`).
    fn taxi_fly(&mut self, actor: ActorIndex, slot: usize) -> bool;
    /// `_subaddietaxi_entrypoint_11`: a frame of the fall; whether it is over (`drop`; bound
    /// `TaxiServices`).
    fn taxi_drop(&mut self, actor: ActorIndex, motion: &mut Motion, slot: usize) -> bool;
    /// `_subaddietaxi_entrypoint_2`: whether the player can pick the passenger up
    /// (`can_pick_up`; bound `TaxiServices`).
    fn taxi_can_pick_up(&mut self, actor: ActorIndex, slot: usize) -> bool;
    /// `_subaddietaxi_entrypoint_5`: puts a passenger back at its pose (`restore`; bound
    /// `TaxiServices + ManagerWorld`).
    fn taxi_restore(&mut self, actor: ActorIndex, slot: usize) -> bool;
    /// `_subaddietaxi_entrypoint_9`: keeps the passenger's pose in its slot (`store_position`;
    /// bound `PassengersWorld + ActorWorld + ManagerWorld`).
    fn taxi_store_position(&mut self, actor: ActorIndex, slot: usize);
    /// `_subaddietaxi_entrypoint_13`: claims a slot for the passenger (`claim`; bound
    /// `PassengersWorld + ActorWorld + ManagerWorld`).
    fn taxi_claim(
        &mut self,
        actor: ActorIndex,
        slot: usize,
        passenger: PassengerRef,
        events: TaxiEvents,
    ) -> bool;
    /// `_chbaddiesetup_entrypoint_6` with `_subaddietaxi_entrypoint_16`: queues the spawn of a
    /// passenger from six words (`DeferredWorld::deferred_mut().push(spawn_passenger::<Self>,
    /// words)`; bound `DeferredWorld + TaxiServices`).
    fn queue_spawn_passenger(&mut self, words: &[u32; 6]);
    /// `func_800EA05C`: the map the world is in (`ManagerWorld::current_map`; bound
    /// `ManagerWorld`).
    fn current_map(&mut self) -> MapId;
    /// `func_800DA298`: whether a progress flag is set (`ProgressWorld::progress_flag`; the same
    /// method as `SwitchServices`').
    fn progress_flag(&mut self, flag: GameFlag) -> bool;
    /// `func_800DA544`: sets a progress flag (`ProgressWorld::set_progress_flag`; the same method as
    /// `SwitchServices`').
    fn set_progress_flag(&mut self, flag: GameFlag);
    /// `func_80103EAC`: the radius of the actor's model, scaled (`scaled_model_radius`; bound
    /// `ActorWorld + ModelWorld`).
    fn scaled_model_radius(&mut self, actor: ActorIndex) -> f32;
    /// `func_80103EF4`: the height of the actor's model, scaled (`scaled_model_height`; bound
    /// `ActorWorld + ModelWorld`).
    fn scaled_model_height(&mut self, actor: ActorIndex) -> f32;
    /// `_subaddieskeleton_entrypoint_2`: the point of a bone of the drawn model (`drawn_point`;
    /// bound `ActorWorld + EngineWorld`).
    fn drawn_point(&mut self, actor: ActorIndex, point: i32) -> Option<Vec3>;
    /// `func_800DC128`: a random integer in a range (`Rng::next_int_in`; the generator is the
    /// engine's).
    fn next_int_in(&mut self, low: i32, high: i32) -> i32;
    /// `func_800DC178`: a random float in a range (`Rng::next_float_in`).
    fn next_float_in(&mut self, low: f32, high: f32) -> f32;
    /// `func_800D90A4`: counts a timer down by the frame's time; true when it has run out
    /// (`FrameTime::step_timer_or_expire`; the frame time is the host's).
    fn step_timer(&mut self, timer: &mut f32) -> bool;
    /// `func_80101F24`: the animation's time as a fraction (`animation::playback::timer`; bound
    /// `AnimationWorld`).
    fn animation_timer(&mut self, actor: ActorIndex) -> f32;
    /// `func_80102424`: plays an entry of the actor's animations and makes it the actor's state
    /// (`play_animation`; bound `AnimationWorld + EngineWorld`).
    fn play_animation(&mut self, actor: ActorIndex, index: AnimationIndex);
    /// `_subaddiefx_entrypoint_0`: a frame of the stun effect around a bone (`update_stun_fx`;
    /// bound `ModelWorld + EngineWorld + ParticleWorld + SoundWorld + ViewWorld`).
    fn update_stun_fx(&mut self, actor: ActorIndex, bone: Option<i32>, state: &mut StunFx);
    /// `_subaddiefx_entrypoint_1`: stops the stun effect (`stop_stun_fx`; bound
    /// `ActorWorld + SoundWorld`).
    fn stop_stun_fx(&mut self, state: &mut StunFx);
    /// `_subaddieaudioquick_entrypoint_3`: plays a sound once at a point of the actor
    /// (`play_one_shot_at`; bound `AnimationWorld + SoundWorld`).
    fn play_one_shot_at(
        &mut self,
        actor: ActorIndex,
        position: Option<&Vec3>,
        sound: SoundDesc,
        time: f32,
    ) -> bool;
    /// `_subaddieaudioloop_entrypoint_4`: keeps the actor's loop sound going (`update_loop_sound`;
    /// bound `ActorWorld + SoundWorld`).
    fn update_loop_sound(
        &mut self,
        actor: ActorIndex,
        position: &Vec3,
        enable: bool,
        sound: SoundDesc,
    ) -> bool;
    /// `func_800F54E4`: the main player (`Roster::main`; bound `PartyWorld`).
    fn main_player(&mut self) -> PlayerSlot;
    /// `func_800F4EC8`: pushes a player out of a cylinder (`push_out_of_cylinder`; bound
    /// `PlayersState + BySlotServices`).
    fn push_out_of_cylinder(
        &mut self,
        player: PlayerSlot,
        centre: &Vec3,
        top: f32,
        bottom: f32,
        radius: f32,
    ) -> bool;
    /// `func_8010CD50`: the yaw from the actor to a player (`yaw_to_player_of`; bound
    /// `ActorWorld + PlayerWorld`).
    fn yaw_to_player_of(&mut self, actor: ActorIndex, player: PlayerSlot) -> f32;
    /// `func_800CC63C`: a volume of a territory group (`ZoneBounds::territory_volume`; bound
    /// `SpatialState`).
    fn territory_volume(&mut self, group: i32, volume: i32) -> ZoneVolume;
    /// `func_8010C500`: whether the player is in the actor's territory (`player_in_territory`;
    /// bound `ActorWorld + SpatialWorld`).
    fn player_in_territory(&mut self, actor: ActorIndex) -> bool;
    /// `func_8010C9FC`: whether a player the actor can notice is in a cylinder
    /// (`PlayerSense::noticeable_player_within_cylinder`; bound `PlayerWorld`).
    fn noticeable_player_within_cylinder(
        &mut self,
        centre: &Vec3,
        radius: i32,
        top: i32,
        bottom: i32,
    ) -> bool;
    /// `_subaddierouteDll_entrypoint_4`: whether this frame is the actor's turn frame
    /// (`is_turn_frame`; bound `ActorWorld + EngineWorld`).
    fn is_turn_frame(&mut self, actor: ActorIndex) -> bool;
    /// `_subaddierouteDll_entrypoint_6`: turns the actor to a random yaw unless the last step was
    /// blocked (`turn_randomly_unless_blocked`; bound `ActorWorld + EngineWorld`).
    fn turn_randomly_unless_blocked(
        &mut self,
        actor: ActorIndex,
        block: SteerBlock,
        mask: u32,
        chance: f32,
        min_offset: i32,
        max_offset: i32,
    ) -> bool;
    /// `_subaddierouteDll_entrypoint_7`: steers the actor (`steer`; bound `SteerWorld`).
    fn steer(
        &mut self,
        actor: ActorIndex,
        result: &mut SteerResult,
        headings: Headings,
        distance: f32,
        options: SteerOptions,
        anchor: Option<&Vec3>,
    ) -> bool;
    /// `_subaddierouteDll_entrypoint_5`: turns the actor after a steering step (`turn_after_step`;
    /// bound `ActorWorld + EngineWorld`).
    fn turn_after_step(
        &mut self,
        actor: ActorIndex,
        obstacle: &ShortVec3,
        block: SteerBlock,
        limit: f32,
        speed: f32,
        acceleration: f32,
    );
    /// `_subaddierouteDll_entrypoint_1`: gives the actor a route in its territory
    /// (`acquire_route`; bound `ActorWorld + SpatialWorld`).
    fn acquire_route(&mut self, actor: ActorIndex);
    /// `_subaddieDll_entrypoint_1`: gives the actor the territory it stands in
    /// (`assign_territory_here`; bound `ActorWorld + SpatialWorld`).
    fn assign_territory_here(&mut self, actor: ActorIndex) -> bool;
    /// `func_8010C3A8`: moves the actor by a move word with a speed scale (`move_actor_scaled`;
    /// bound `StepsEnv`).
    fn move_actor_scaled(
        &mut self,
        actor: ActorIndex,
        motion: &mut Motion,
        steps: MoveSteps,
        speed_scale: f32,
    ) -> MoveResult;
    /// `func_8010BA80`: moves the actor, undoing a step that ends in given bits
    /// (`move_actor_or_stay`; bound `StepsEnv`).
    fn move_actor_or_stay(
        &mut self,
        actor: ActorIndex,
        motion: &mut Motion,
        steps: MoveSteps,
        undo_on: MoveResult,
    ) -> MoveResult;
    /// `_subaddiejoy_entrypoint_6`: the frames a button of the actor's controller has been held
    /// (`kit::joy::button_frames`; bound `JoyWorld`).
    fn button_frames(&mut self, actor: ActorIndex, button: i32) -> i32;
    /// `_subaddiejoy_entrypoint_3`: the stick's strength, and the steering it gives
    /// (`kit::joy::steer_by_stick`; bound `JoyWorld`).
    fn steer_by_stick(&mut self, actor: ActorIndex) -> f32;
    /// `func_800F7A2C`: hits a player from a point (`hit_from_point`; bound `SendBounds`).
    fn hit_from_point(&mut self, player: PlayerSlot, kind: i32, point: &Vec3) -> bool;
    /// `func_80107070`: sets the respawn state of an actor (`set_respawn_state`; bound
    /// `PhysicsWorld + AnimationWorld + EngineWorld + ManagerWorld + SoundWorld + SpatialWorld +
    /// TriggerWorld`).
    fn set_respawn_state(&mut self, actor: ActorIndex, state: RespawnState) -> bool;
    /// `func_801015D0`: the standard pre-draw of the actor's model (`standard_pre_draw`; bound
    /// `DrawWorld`).
    fn standard_pre_draw(&mut self, actor: ActorIndex);
    /// `func_800DF744`: sets the shown state of a part of the model (`set_part_selector`; bound
    /// `ModelRenderWorld`).
    fn set_part_selector(&mut self, index: i32, value: i32);
}

/// What the battery's functions need of the world.
pub trait BatteryWorld: ActorWorld + BatteryServices + LightServices + ContentWorld {}

impl<W> BatteryWorld for W where W: ActorWorld + BatteryServices + LightServices + ContentWorld {}

/// The kind of the family: the battery.
pub fn battery_kinds<W: BatteryWorld>() -> Vec<(ActorId, KindEntry<W>)> {
    vec![(
        BATTERY,
        KindEntry {
            data: BATTERY_DATA,
            info: battery_info::<W>,
        },
    )]
}

/// The descriptor of the battery (`chfactorybattery_entrypoint_1`): the update, the removal and
/// the message hook of the overlay.
#[doc(alias = "chfactorybattery_entrypoint_1")]
pub fn battery_info<W: BatteryWorld>() -> ActorInfo<W> {
    ActorInfo {
        update: Some(update::<W>),
        on_remove: Some(on_remove::<W>),
        on_message: Some(on_message::<W>),
        ..ActorInfo::default()
    }
}

/// The passenger's handler table (`chfactorybattery_entrypoint_0`): the pick-up and the placement.
#[doc(alias = "chfactorybattery_entrypoint_0")]
pub fn passenger_handlers<W: BatteryWorld>() -> PassengerHandlers<W> {
    PassengerHandlers {
        pick: pick_passenger::<W>,
        place: place_passenger::<W>,
    }
}

/// Snaps the battery to the nearest node prop of its kind.
///
/// # Panics
///
/// If there is none (the original copies a point the search did not write).
#[doc(alias = "func_8080000C_chfactorybattery")]
pub fn snap_to_placement<W: BatteryServices>(world: &mut W, actor: ActorIndex) {
    let position = world.actors().get(actor).position;
    let snap = world
        .nearest_prop_position_by_id(SNAP_PROP, &position)
        .expect("battery: no node prop to snap to");
    world.actors_mut().get_mut(actor).position = snap;
}

/// The slot's reaction to the taxi pack's event: the battery is stored (state 1 of the slot: the
/// battery wanders), dropped (3: it falls out of the pack) or delivered (4: it flies to its
/// socket). A placed battery keeps the slot in its ids.
///
/// # Panics
///
/// For a delivery on a map that has no socket (the original copies an unwritten stack point).
#[doc(alias = "func_80800050_chfactorybattery")]
pub fn on_taxi_event<W: BatteryServices>(world: &mut W, actor: ActorIndex, slot: i32) {
    match world.taxi_state(slot as usize) {
        TaxiState::STORED => {
            let this = world.actors_mut().get_mut(actor);
            this.ids.set_kind_value(slot as u32);
            this.set_scale(SCALE);
            enter_state(world, actor, WANDERING);
            world
                .actors_mut()
                .get_mut(actor)
                .lifecycle
                .set_lifecycle_bit_24(true);
        }
        TaxiState::DROPPED => {
            let this = world.actors_mut().get_mut(actor);
            this.ids.set_kind_value(slot as u32);
            this.set_scale(SCALE);
            let mut local = local_of(world, actor);
            world.taxi_start_drop(actor, &mut local.motion, DROP_ANIMATION);
            set_block_local(world, actor, local);
        }
        TaxiState::DELIVERED => {
            let (point, yaw) = socket(world).expect("battery: delivered off a battery floor");
            let this = world.actors_mut().get_mut(actor);
            this.rotation.y = yaw;
            this.ids.set_kind_value(slot as u32);
            this.set_scale(SCALE);
            world.taxi_start_flight(actor, &point, FLIGHT_ANIMATION);
        }
        _ => {}
    }
    let this = world.actors_mut().get_mut(actor);
    if this.ids.placement() == 0 {
        this.ids.set_kind_value(slot as u32);
    }
}

/// Puts the passenger back (the handler's `place`): queues the spawn of the passenger with the
/// slot, the point, the yaw and the slot's extra field.
#[doc(alias = "func_8080019C_chfactorybattery")]
pub fn place_passenger<W: BatteryServices>(
    world: &mut W,
    slot: i32,
    point: &Vec3,
    yaw: f32,
    extra: i16,
) {
    world.queue_spawn_passenger(&[
        slot as u32,
        point.x.to_bits(),
        point.y.to_bits(),
        point.z.to_bits(),
        yaw.to_bits(),
        i32::from(extra) as u32,
    ]);
}

/// The activation of a battery (the message): scales it, finds out whether it is a passenger, and
/// where; a battery that is not wanted (the slot's flag is set, or the map's is) is removed.
/// Returns whether the battery stays.
#[doc(alias = "func_808001F8_chfactorybattery")]
pub fn activate<W: BatteryWorld>(world: &mut W, actor: ActorIndex) -> bool {
    let this = world.actors_mut().get_mut(actor);
    this.set_scale(SCALE);
    this.set_collision_scale(COLLISION_SCALE);
    if world.actors().get(actor).presentation.overlay_resident() {
        let slot = taxi_slot(world, actor);
        if slot != 0 {
            if slot_delivered(world, actor) {
                world.framework_mut().mark_for_deletion(actor);
                return false;
            }
            if world.taxi_claim(actor, slot as usize, PASSENGER, CLAIM_EVENTS) {
                world
                    .actors_mut()
                    .get_mut(actor)
                    .lifecycle
                    .set_lifecycle_bit_24(true);
            } else {
                world.framework_mut().mark_for_deletion(actor);
                return false;
            }
        } else {
            let lifecycle = &mut world.actors_mut().get_mut(actor).lifecycle;
            lifecycle.set_lifecycle_bit_24(false);
            lifecycle.set_controller(0);
            if floor_done(world) {
                enter_state(world, actor, SOCKET);
            } else {
                world.framework_mut().mark_for_deletion(actor);
                return false;
            }
        }
    } else if taxi_slot(world, actor) != 0 {
        if slot_delivered(world, actor) {
            world.framework_mut().mark_for_deletion(actor);
            return false;
        }
    } else {
        world.framework_mut().mark_for_deletion(actor);
        return false;
    }
    make_light(world, actor);
    let state = kind_state(world, actor);
    enter_state(world, actor, state);
    if !keeps_place(state) {
        let territory = world.actors().get(actor).territory;
        if territory.territory_group() == -1 || territory.territory_volume() == -1 {
            snap_to_placement(world, actor);
            world.assign_territory_here(actor);
        }
        world.acquire_route(actor);
    }
    true
}

/// The handler's pick-up: whether the battery is brought to the socket of its floor, and the
/// socket's point. Answers 2 within the socket's range, else 1.
#[doc(alias = "func_808003C0_chfactorybattery")]
pub fn pick_passenger<W: BatteryServices>(
    world: &mut W,
    _slot: i32,
    target: &Vec3,
    out: &mut Vec3,
) -> i32 {
    if !floor_done(world) && on_battery_floor(world) {
        if let Some((point, _)) = socket(world) {
            *out = point;
        }
        if distance(out, target) < SOCKET_RANGE {
            return 2;
        }
        return 1;
    }
    1
}

/// Whether the floor's flag is set.
#[doc(alias = "func_80800444_chfactorybattery")]
pub fn floor_done<W: BatteryServices>(world: &mut W) -> bool {
    match floor_flag(world) {
        Some(flag) => world.progress_flag(flag),
        None => false,
    }
}

/// The flag that opens the door of the floor the world is on; `None` off the four floors.
#[doc(alias = "func_80800480_chfactorybattery")]
pub fn floor_flag<W: BatteryServices>(world: &mut W) -> Option<GameFlag> {
    floor_flag_of(world.current_map())
}

/// The flag of the floor a map is; `None` for a map that is none of the four floors (the door of
/// the floor asks the map through its own world).
pub fn floor_flag_of(map: MapId) -> Option<GameFlag> {
    FLOORS
        .iter()
        .find(|(floor_map, _)| *floor_map == map.0)
        .map(|&(_, flag)| GameFlag(flag))
}

/// Whether the world is on one of the four floors (the map is asked up to four times, as the
/// original does).
#[doc(alias = "func_808004E8_chfactorybattery")]
pub fn on_battery_floor<W: BatteryServices>(world: &mut W) -> bool {
    world.current_map().0 == FLOORS[0].0
        || world.current_map().0 == FLOORS[1].0
        || world.current_map().0 == FLOORS[2].0
        || world.current_map().0 == FLOORS[3].0
}

/// Whether the battery's slot has been delivered already (its flag `0x1B1 + slot`).
#[doc(alias = "func_80800558_chfactorybattery")]
pub fn slot_delivered<W: BatteryServices>(world: &mut W, actor: ActorIndex) -> bool {
    let slot = taxi_slot(world, actor);
    world.progress_flag(slot_flag(slot))
}

/// The flag of a delivered slot.
fn slot_flag(slot: i32) -> GameFlag {
    GameFlag(SLOT_FLAG_BASE.wrapping_add(slot as u16))
}

/// The socket of the floor the world is on, as its point and the yaw the battery stands in; `None`
/// off the four floors.
#[doc(alias = "func_80800580_chfactorybattery")]
pub fn socket<W: BatteryServices>(world: &mut W) -> Option<(Vec3, f32)> {
    let map = world.current_map();
    SOCKETS
        .iter()
        .find(|(socket_map, _, _)| *socket_map == map.0)
        .map(|&(_, [x, y, z], yaw)| {
            (
                Vec3::new(f32::from_bits(x), f32::from_bits(y), f32::from_bits(z)),
                yaw,
            )
        })
}

/// The battery's slot in the taxi pack: 3 to 6 by the placement the map's setup gave it, the ids'
/// own slot for a battery without a placement (one that was dropped from the pack), else 0.
#[doc(alias = "func_80800678_chfactorybattery")]
pub fn taxi_slot<W: ActorWorld>(world: &W, actor: ActorIndex) -> i32 {
    let ids = world.actors().get(actor).ids;
    let placement = ids.placement();
    if placement == 0 {
        return ids.kind_value() as i32;
    }
    PLACED_SLOTS
        .iter()
        .find(|(placed, _)| *placed == placement)
        .map_or(0, |&(_, slot)| slot)
}

/// Makes the battery's light: a point light around the battery that is not lit yet (its number is
/// kept in the actor's `target_pitch`, as the bits of the float).
#[doc(alias = "func_808006E4_chfactorybattery")]
pub fn make_light<W: BatteryWorld>(world: &mut W, actor: ActorIndex) {
    let radius = world.scaled_model_radius(actor);
    let outer = world.scaled_model_radius(actor) * 4.0;
    let light = world.allocate_light();
    world.actors_mut().get_mut(actor).target_pitch = float_of_word(light.0);
    world.set_light_flags(light, LIGHT_FLAGS);
    world.set_light_radii(light, [radius + radius, outer]);
    world.set_light_lit(light, 0);
}

/// The light of the battery.
fn light_of<W: ActorWorld>(world: &W, actor: ActorIndex) -> Option<LightId> {
    let word = word_of(world.actors().get(actor).target_pitch);
    (word != 0).then_some(LightId(word))
}

/// Keeps the light at the model's bone and colours it: the stunned batteries' fixed colour, a
/// random blend while it sparks, else unlit.
#[doc(alias = "func_80800760_chfactorybattery")]
pub fn update_light<W: BatteryWorld>(world: &mut W, actor: ActorIndex) {
    let Some(position) = world.drawn_point(actor, STUN_BONE) else {
        return;
    };
    let Some(light) = light_of(world, actor) else {
        return;
    };
    let state = kind_state(world, actor);
    if state == STUNNED || state == DRIVEN_STUNNED {
        let colour = world.content().interactables.battery.stunned_light;
        world.set_light_position(light, &position);
        world.set_light_colour(light, &colour);
        world.set_light_lit(light, 1);
        return;
    }
    if spark_part(world, actor) != 0 {
        let data = world.content().interactables.battery.clone();
        let mut colour = IntRgb::default();
        let blend = world.next_float_in(SPARK_LIGHT_FROM, SPARK_LIGHT_TO);
        lerp_int_rgb(
            &mut colour,
            &data.spark_light_dark,
            &data.spark_light_bright,
            blend,
        );
        world.set_light_position(light, &position);
        world.set_light_colour(light, &colour);
        world.set_light_lit(light, 1);
        return;
    }
    world.set_light_lit(light, 0);
}

/// Whether the battery sparks: a random part (1 to 4) of the model while it is driven, shocking or
/// wandering and shocked; none in the quiet states.
#[doc(alias = "func_808008C8_chfactorybattery")]
pub fn update_spark_part<W: BatteryServices>(world: &mut W, actor: ActorIndex) {
    let state = kind_state(world, actor);
    if state == STUNNED
        || state == CARRIED
        || state == FLYING
        || state == FALLING
        || state == WANDERING
        || state == DRIVEN_STUNNED
    {
        set_spark_part(world, actor, 0);
    } else if state == DELIVERED || state == SHOCKING || state == DRIVEN_SHOCKING || state == SOCKET
    {
        let part = world.next_int_in(1, 4);
        set_spark_part(world, actor, part as u32);
    }
}

/// The sounds: the step while it wanders, drives or shocks, and the spark's loop.
#[doc(alias = "func_80800948_chfactorybattery")]
pub fn update_sounds<W: BatteryWorld>(world: &mut W, actor: ActorIndex) {
    let state = kind_state(world, actor);
    if state == WANDERING || state == DRIVEN || state == DRIVEN_SHOCKING {
        let position = world.actors().get(actor).position;
        let sound = world.content().interactables.battery.step_sound;
        world.play_one_shot_at(actor, Some(&position), sound, STEP_SOUND_TIME);
    }
    if spark_part(world, actor) != 0 {
        let position = world.actors().get(actor).position;
        let sound = world.content().interactables.battery.spark_sound;
        world.update_loop_sound(actor, &position, true, sound);
    }
}

/// Pushes the main player out of the battery's cylinder.
#[doc(alias = "func_808009C8_chfactorybattery")]
pub fn push_player_out<W: BatteryServices>(world: &mut W, actor: ActorIndex) {
    let state = kind_state(world, actor);
    let pushes = state == STUNNED
        || state == FALLING
        || state == DELIVERED
        || state == DRIVEN_STUNNED
        || state == SOCKET
        || ((state == DRIVEN || state == DRIVEN_SHOCKING) && spark_part(world, actor) == 0);
    if pushes {
        let player = world.main_player();
        let position = world.actors().get(actor).position;
        let height = world.scaled_model_height(actor);
        let radius = world.scaled_model_radius(actor) * PUSH_RADIUS_FACTOR;
        world.push_out_of_cylinder(player, &position, height, 0.0, radius);
    }
}

/// The battery's frame: by state; then the pushing, the sounds, the spark part and the light, and
/// the pose kept in the slot.
#[doc(alias = "func_80800AB8_chfactorybattery")]
pub fn update<W: BatteryWorld>(world: &mut W, actor: ActorIndex) {
    let state = kind_state(world, actor);
    if state == STUNNED || state == DRIVEN_STUNNED {
        update_stun(world, actor);
        let mut timer = world.actors().get(actor).timer;
        let expired = world.step_timer(&mut timer);
        world.actors_mut().get_mut(actor).timer = timer;
        if expired {
            enter_state(
                world,
                actor,
                if state == STUNNED { WANDERING } else { DRIVEN },
            );
        }
    } else if state == FLYING {
        let slot = taxi_slot(world, actor);
        if world.taxi_fly(actor, slot as usize) {
            enter_state(world, actor, DELIVERED);
        }
    } else if state == FALLING {
        let slot = taxi_slot(world, actor);
        let mut local = local_of(world, actor);
        let over = world.taxi_drop(actor, &mut local.motion, slot as usize);
        set_block_local(world, actor, local);
        if over && world.taxi_restore(actor, slot as usize) {
            enter_state(world, actor, WANDERING);
        }
    } else if state == WANDERING {
        wander(world, actor);
    } else if state == SHOCKING {
        let mut timer = world.actors().get(actor).timer;
        let expired = world.step_timer(&mut timer);
        world.actors_mut().get_mut(actor).timer = timer;
        if expired {
            enter_state(world, actor, WANDERING);
        }
    } else if state == DRIVEN || state == DRIVEN_SHOCKING {
        if state == DRIVEN_SHOCKING {
            let mut timer = world.actors().get(actor).timer;
            let expired = world.step_timer(&mut timer);
            world.actors_mut().get_mut(actor).timer = timer;
            if expired {
                enter_state(world, actor, DRIVEN);
            }
        }
        drive(world, actor);
    } else if state == DELIVERED || state == SOCKET {
        let position = world.actors().get(actor).position;
        let radius = world.scaled_model_radius(actor);
        let height = world.scaled_model_height(actor);
        if world.noticeable_player_within_cylinder(
            &position,
            truncate_to_i32(radius),
            truncate_to_i32(height),
            0,
        ) {
            send_message(world, actor, Message::TOUCHED, NO_ARGUMENT);
        }
    }
    push_player_out(world, actor);
    update_sounds(world, actor);
    update_spark_part(world, actor);
    update_light(world, actor);
    let slot = taxi_slot(world, actor);
    world.taxi_store_position(actor, slot as usize);
}

/// The frame of a stunned battery's effect (block 0).
fn update_stun<W: BatteryServices>(world: &mut W, actor: ActorIndex) {
    let mut fx = stun_of(world, actor);
    world.update_stun_fx(actor, Some(STUN_BONE), &mut fx);
    set_block(world, actor, 0, BatteryStun(fx));
}

/// The wanderer: the speed from the curve at the animation's time; on a turn frame a new aim
/// (towards away from the player inside the territory, else a random turn), then the steer, the
/// turn and the scaled move.
fn wander<W: BatteryWorld>(world: &mut W, actor: ActorIndex) {
    let animation_time = world.animation_timer(actor);
    let scale = evaluate(
        &world.content().interactables.battery.speed_curve.clone(),
        animation_time,
    );
    let mut route = route_of(world, actor);
    let mut local = local_of(world, actor);
    if world.is_turn_frame(actor) {
        if world.player_in_territory(actor) {
            let territory = world.actors().get(actor).territory;
            let volume =
                world.territory_volume(territory.territory_group(), territory.territory_volume());
            let position = world.actors().get(actor).position;
            let toward = yaw_between_points(&volume.centre, &position);
            let player = world.main_player();
            let away = world.yaw_to_player_of(actor, player) - 180.0;
            let aim = if toward + AIM_WINDOW < away {
                toward + AIM_WINDOW
            } else if away < toward - AIM_WINDOW {
                toward - AIM_WINDOW
            } else {
                away
            };
            world.actors_mut().get_mut(actor).target_yaw = aim;
        } else {
            let variant = world.actors().get(actor).behaviour.placement_value();
            world.turn_randomly_unless_blocked(
                actor,
                SteerBlock(variant as u16),
                TURN_MASK,
                TURN_CHANCE,
                TURN_MIN,
                TURN_MAX,
            );
        }
        let this = world.actors().get(actor);
        let headings = Headings {
            wanted: this.rotation.y,
            goal: this.target_yaw,
        };
        world.steer(
            actor,
            &mut route.0,
            headings,
            STEER_DISTANCE,
            STEER_OPTIONS,
            None,
        );
        world
            .actors_mut()
            .get_mut(actor)
            .behaviour
            .set_placement_value(u32::from(route.0.block.0));
    }
    let variant = world.actors().get(actor).behaviour.placement_value();
    world.turn_after_step(
        actor,
        &route.0.obstacle_position,
        SteerBlock(variant as u16),
        AFTER_STEP_LIMIT,
        AFTER_STEP_SPEED,
        AFTER_STEP_ACCELERATION * scale,
    );
    world.move_actor_scaled(actor, &mut local.motion, WANDER_MOVE, scale);
    set_block(world, actor, 1, route);
    set_block_local(world, actor, local);
}

/// The drive: the burst (bit 20 of the lifecycle) with the button, the stick's speed and the hop
/// in the second half of the animation.
fn drive<W: BatteryWorld>(world: &mut W, actor: ActorIndex) {
    if world.actors().get(actor).lifecycle.kind_latch() {
        if world.button_frames(actor, BURST_BUTTON) != 0 {
            let mut timer = world.actors().get(actor).timer;
            let expired = world.step_timer(&mut timer);
            world.actors_mut().get_mut(actor).timer = timer;
            if expired {
                let this = world.actors_mut().get_mut(actor);
                this.lifecycle.set_kind_latch(false);
                this.presentation.set_kind_index(0);
                this.timer = SHOCK_SECONDS;
            } else {
                let part = world.next_int_in(1, 4);
                set_spark_part(world, actor, part as u32);
            }
        } else {
            set_spark_part(world, actor, 0);
        }
    } else {
        let mut timer = world.actors().get(actor).timer;
        let expired = world.step_timer(&mut timer);
        world.actors_mut().get_mut(actor).timer = timer;
        if expired && world.button_frames(actor, BURST_BUTTON) != 0 {
            world
                .actors_mut()
                .get_mut(actor)
                .lifecycle
                .set_kind_latch(true);
            world.actors_mut().get_mut(actor).timer = BURST_SECONDS;
            let part = world.next_int_in(1, 4);
            set_spark_part(world, actor, part as u32);
        }
    }
    let speed = STICK_SPEED * world.steer_by_stick(actor);
    if HOP_FROM < world.animation_timer(actor) {
        if !world.actors().get(actor).yaw_reached() {
            world.actors_mut().get_mut(actor).turn_yaw_damped(
                DAMP_FACTOR,
                DAMP_DEAD_ZONE,
                DAMP_MAX_STEP,
            );
        } else {
            let time = world.animation_timer(actor);
            let progress = if HOP_FROM < time {
                (world.animation_timer(actor) - HOP_FROM) * 2.0
            } else {
                0.0
            };
            let mut local = local_of(world, actor);
            local.motion.speed = sin_degrees(progress * 180.0) * speed;
            world.move_actor_or_stay(actor, &mut local.motion, DRIVE_MOVE, DRIVE_UNDO);
            set_block_local(world, actor, local);
        }
    }
}

/// The message hook: the touch, the shot, the possession and its end, the draw, the passenger's
/// event, the resources, the activation and the fall out of the world.
///
/// [`Message::POSSESSED`] hands a stunned, wandering or shocking battery to the player (it is
/// driven from then on); [`Message::RELEASED`] leaves it behind (respawn record 1).
#[doc(alias = "func_80801040_chfactorybattery")]
pub fn on_message<W: BatteryWorld>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    argument: i32,
) -> i32 {
    let state = kind_state(world, actor);
    match message {
        Message::TOUCHED => {
            if state == STUNNED || state == FALLING || state == DRIVEN_STUNNED {
                let slot = taxi_slot(world, actor);
                if world.taxi_can_pick_up(actor, slot as usize) {
                    enter_state(world, actor, CARRIED);
                }
            } else if state == WANDERING || state == SHOCKING {
                enter_state(world, actor, SHOCKING);
            } else if state == DRIVEN || state == DRIVEN_SHOCKING {
                if spark_part(world, actor) != 0 {
                    enter_state(world, actor, DRIVEN_SHOCKING);
                }
            } else if state == DELIVERED || state == SOCKET {
                let player = world.main_player();
                let position = world.actors().get(actor).position;
                world.hit_from_point(player, SHOCK_KIND, &position);
            }
            1
        }
        Message::SHOT => {
            if state == STUNNED || state == WANDERING {
                enter_state(world, actor, STUNNED);
            } else if state == DRIVEN || state == DRIVEN_STUNNED || state == DRIVEN_SHOCKING {
                enter_state(world, actor, DRIVEN_STUNNED);
            }
            1
        }
        Message::POSSESSED => {
            if state == STUNNED || state == WANDERING || state == SHOCKING {
                enter_state(world, actor, DRIVEN);
            }
            1
        }
        Message::RELEASED => {
            world.set_respawn_state(actor, RespawnState::RELOCATING);
            1
        }
        Message::PRE_DRAW => {
            world.standard_pre_draw(actor);
            let part = spark_part(world, actor);
            world.set_part_selector(SPARK_PART, part as i32);
            1
        }
        Message::PASSENGER_ID => {
            on_taxi_event(world, actor, argument);
            1
        }
        Message::RESOURCES_ACQUIRED => {
            let scale = world.actors().get(actor).collision_scale();
            let marker = world
                .actors()
                .get(actor)
                .marker
                .expect("the actor has a marker");
            let height = truncate_to_i32(scale * CENTRE_PER_SCALE);
            world.markers_mut().get_mut(marker).centre.y = height as i16;
            1
        }
        Message::ACTIVATED => {
            activate(world, actor);
            1
        }
        Message::FELL_OUT => {
            snap_to_placement(world, actor);
            if !keeps_place(state) {
                world.assign_territory_here(actor);
                world.acquire_route(actor);
            }
            1
        }
        _ => 0,
    }
}

/// Enters a state: the state's own set-up, then its animation (which makes it the actor's state).
#[doc(alias = "func_8080130C_chfactorybattery")]
pub fn enter_state<W: BatteryServices>(world: &mut W, actor: ActorIndex, state: AnimationIndex) {
    if state == STUNNED || state == DRIVEN_STUNNED {
        set_spark_part(world, actor, 0);
        world.actors_mut().get_mut(actor).timer = STUN_SECONDS;
    } else if state == WANDERING {
        let mut local = local_of(world, actor);
        local.motion.speed = WANDER_SPEED;
        set_block_local(world, actor, local);
        if world.actors().get(actor).local_data[0].is_empty() {
            set_block(world, actor, 0, BatteryStun::default());
        }
        if world.actors().get(actor).local_data[1].is_empty() {
            let mut route = BatteryRoute::default();
            route.0.reset();
            set_block(world, actor, 1, route);
        }
        stop_stun(world, actor);
    } else if state == SHOCKING || state == DRIVEN_SHOCKING {
        let player = world.main_player();
        let position = world.actors().get(actor).position;
        world.hit_from_point(player, SHOCK_KIND, &position);
        world.actors_mut().get_mut(actor).timer = SHOCK_SECONDS;
    } else if state == DRIVEN {
        let this = world.actors_mut().get_mut(actor);
        this.lifecycle.set_kind_latch(false);
        this.presentation.set_kind_index(0);
        this.timer = 0.0;
        stop_stun(world, actor);
    } else if state == DELIVERED || state == SOCKET {
        if state == DELIVERED
            && let Some(flag) = floor_flag(world)
        {
            world.set_progress_flag(flag);
            let slot = taxi_slot(world, actor);
            world.set_progress_flag(slot_flag(slot));
        }
        set_collidable(world, actor, false);
    }
    world.play_animation(actor, state);
}

/// Stops the stun effect when the battery has one.
fn stop_stun<W: BatteryServices>(world: &mut W, actor: ActorIndex) {
    if world.actors().get(actor).local_data[0].is_empty() {
        return;
    }
    let mut fx = stun_of(world, actor);
    world.stop_stun_fx(&mut fx);
    set_block(world, actor, 0, BatteryStun(fx));
}

/// The removal of the battery: the stun effect stops (the light is not freed).
#[doc(alias = "func_808014C0_chfactorybattery")]
pub fn on_remove<W: BatteryServices>(world: &mut W, actor: ActorIndex) {
    stop_stun(world, actor);
}

/// The kinds' state: the animation entry the actor plays.
fn kind_state<W: ActorWorld>(world: &W, actor: ActorIndex) -> AnimationIndex {
    AnimationIndex(world.actors().get(actor).territory.kind_state())
}

/// Whether a battery in the state stays where it is (no territory is assigned): the pack's states.
fn keeps_place(state: AnimationIndex) -> bool {
    state == FLYING || state == FALLING || state == DELIVERED || state == SOCKET
}

/// The spark part of the model: presentation bits 23 to 20.
fn spark_part<W: ActorWorld>(world: &W, actor: ActorIndex) -> u32 {
    world.actors().get(actor).presentation.kind_index()
}

fn set_spark_part<W: ActorWorld>(world: &mut W, actor: ActorIndex, part: u32) {
    world
        .actors_mut()
        .get_mut(actor)
        .presentation
        .set_kind_index(part);
}

/// The battery's local block, copied out.
fn local_of<W: ActorWorld>(world: &W, actor: ActorIndex) -> BatteryLocal {
    world
        .actors()
        .get(actor)
        .local
        .get::<BatteryLocal>()
        .copied()
        .unwrap_or_default()
}

/// Stores the local block back.
fn set_block_local<W: ActorWorld>(world: &mut W, actor: ActorIndex, local: BatteryLocal) {
    world.actors_mut().get_mut(actor).local.set(local);
}

fn stun_of<W: ActorWorld>(world: &W, actor: ActorIndex) -> StunFx {
    block::<W, BatteryStun>(world, actor, 0).0
}

fn route_of<W: ActorWorld>(world: &W, actor: ActorIndex) -> BatteryRoute {
    *block::<W, BatteryRoute>(world, actor, 1)
}
