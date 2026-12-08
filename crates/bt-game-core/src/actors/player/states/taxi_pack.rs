//! `actors::player::states::taxi_pack` (TU `bs/taxi.c`): Banjo's taxi pack states, the states of
//! class 14 in which Banjo alone carries a passenger in his open backpack or lets one out: the
//! open pack (0x122), standing (0x125), walking (0x123) and jumping (0x126) with it, closing it
//! (0x127), the pick-up (0x124), the drop-off where a passenger asked (0x128), letting the carried
//! passenger out anywhere (0x129) and the timed hover a passenger can ask for (0x6F).
//!
//! Equivalence decisions:
//! - The original's `PlayerState *` argument is a [`PlayerSlot`]; every hook takes the world and the
//!   slot, and the bound is [`TaxiPackBounds`] (the attack states' [`AttackServices`] plus
//!   [`TaxiPackServices`] and the tables).
//! - The player's own blocks (animation, physics, yaw, turn control, flags, step timers, scratch,
//!   stick, roll, pitch, the state machine and the interrupt's arguments) are used directly; what
//!   the original asks of other owners' code (the backpack, the sounds, the particles, the taxi
//!   slots of 4c-6, the hit test and the HUD) is [`TaxiPackServices`], one method per original
//!   callee (note 12: a narrow trait).
//! - The scratch (the four words at +0x15C) is read through views: byte 0 is the sub-state (the
//!   unload's [`TaxiUnloadStep`], the pick-up's [`TaxiPickUpStep`], the jump's phase), byte 1 of
//!   the unload "B queued", word 1 the passenger (a marker, stored as its number plus one; 0 is no
//!   passenger, as the hatch's egg), byte 8 the passenger's slot in the taxi table and float 0 the
//!   hover's time (interrupt 0x6E's value).
//! - Six calls of the C have no argument (`bstaxi_entrypoint_7`, `_19`, `_23` to `_0`, `_12` to
//!   `_1`, `func_808004A8_bstaxi`'s and `_29`'s `func_8009E6EC`, `_32`'s `func_80090A2C`): the
//!   register still holds the player, so the port passes it (category D).
//! - `bstaxi_entrypoint_0`, `_7`, `_19` and `_23` are one item, [`leave_taxi_pack_session`].
//! - The matching artefacts (`| 0` in [`taxi_button_state`], the masked zero of `_12`) are not
//!   ported; the pick-up's pad local and the idle's extra temporaries neither.
//! - The ROM records (the three drop sound scripts, the hover's particle script) are
//!   [`TaxiPackTables`], reached through [`TaxiPackTablesWorld`]; the plan's `SoloStateTables` is not
//!   on main (the bill drill and Kazooie do the same). No value of them is written here.
//! - A hover time from interrupt 0x6E of 2^31 or more (or a NaN) stops the console at the
//!   conversion of the HUD counter (O9): the port's `truncate_to_i32` panics.
//! - The pick-up hands the passenger of word 1 on as it is, also when there is none (the original
//!   passes the null word on; glitch candidate): the services take an `Option<MarkerId>`.

use super::beak_barge::AttackServices;
use super::kazooie::hook_of;
use crate::actors::framework::markers::MarkerId;
use crate::actors::framework::world::SoundScriptRef;
use crate::actors::player::input::stick::StickZone;
use crate::actors::player::{
    InterruptId, InterruptReply, PlayerAnimUpdateMode, PlayerFlagId, PlayerIntentId,
    PlayerPhysicsMode, PlayerSlot, PlayerStateId, PlayersState, StateClass, StateHook, StateScript,
    StepTimerId, TurnMode, YawUpdateMode,
};
use crate::subsystems::ui::HudItem;
use bt_core::math::float::truncate_to_i32;
use bt_core::math::scalar::{lerp, remap_clamped};
use bt_core::math::vec3::{Vec3, add_assign_xz_direction, set_xz_direction};
use bt_input::mapping::ControllerButton;
use bt_render::animation::controller::PlaybackType;
use bt_render::particles::manager::EmitterId;

/// The states the family sets, hands over to or tests (the numbers are the original's).
pub mod ids {
    use crate::actors::player::PlayerStateId;

    /// 0x01: the slide.
    pub const SLIDE: PlayerStateId = PlayerStateId(0x01);
    /// 0x20: the landing.
    pub const LANDING: PlayerStateId = PlayerStateId(0x20);
    /// 0x2F: the fall.
    pub const FALL: PlayerStateId = PlayerStateId(0x2F);
    /// 0x3D: the fall's damage.
    pub const FALL_DAMAGE: PlayerStateId = PlayerStateId(0x3D);
    /// 0x4C: the water.
    pub const WATER: PlayerStateId = PlayerStateId(0x4C);
    /// 0x6F: the timed hover.
    pub const TAXI_PACK_HOVER: PlayerStateId = PlayerStateId(0x6F);
    /// 0x122: opening the pack.
    pub const TAXI_PACK_OPEN: PlayerStateId = PlayerStateId(0x122);
    /// 0x123: walking with the pack open.
    pub const TAXI_PACK_WALK: PlayerStateId = PlayerStateId(0x123);
    /// 0x124: the pick-up.
    pub const TAXI_PACK_PICK_UP: PlayerStateId = PlayerStateId(0x124);
    /// 0x125: standing with the pack open.
    pub const TAXI_PACK_IDLE: PlayerStateId = PlayerStateId(0x125);
    /// 0x126: jumping with the pack open.
    pub const TAXI_PACK_JUMP: PlayerStateId = PlayerStateId(0x126);
    /// 0x127: closing the pack.
    pub const TAXI_PACK_CLOSE: PlayerStateId = PlayerStateId(0x127);
    /// 0x128: the drop-off where a passenger asked.
    pub const TAXI_PACK_DROP_OFF: PlayerStateId = PlayerStateId(0x128);
    /// 0x129: letting the carried passenger out anywhere.
    pub const TAXI_PACK_UNLOAD: PlayerStateId = PlayerStateId(0x129);
}
use ids::{
    FALL, FALL_DAMAGE, LANDING, SLIDE, TAXI_PACK_CLOSE, TAXI_PACK_HOVER, TAXI_PACK_IDLE,
    TAXI_PACK_JUMP, TAXI_PACK_PICK_UP, TAXI_PACK_WALK, WATER,
};

/// Flag 0x33: the pick-up's catch window (the mouth is open).
const TAXI_MOUTH_OPEN: PlayerFlagId = PlayerFlagId(0x33);
/// Step timer 0: the pick-up's flight and the hover's time.
const TAXI_TIMER: StepTimerId = StepTimerId(0);
/// Intent 0 (`bainput_enable`'s second argument): the one the open pack switches off.
const TAXI_INTENT: PlayerIntentId = PlayerIntentId(0);

/// T1. The sub-states of the unload (state 0x129; `func_80800A18_bstaxi`'s argument).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TaxiUnloadStep {
    /// 0: leaving the state.
    Leave = 0,
    /// 1: opening the pack.
    Open = 1,
    /// 2: waiting for B, the pack open.
    Aim = 2,
    /// 3: the passenger is let out.
    Drop = 3,
    /// 4: closing the pack again.
    Close = 4,
}

impl TaxiUnloadStep {
    /// The step a scratch byte holds; `None` for a byte beyond the five.
    #[must_use]
    pub fn from_byte(byte: u8) -> Option<Self> {
        Some(match byte {
            0 => Self::Leave,
            1 => Self::Open,
            2 => Self::Aim,
            3 => Self::Drop,
            4 => Self::Close,
            _ => return None,
        })
    }
}

/// T1. The sub-states of the pick-up (state 0x124; `func_80801600_bstaxi`'s argument).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TaxiPickUpStep {
    /// 0: leaving the state.
    Leave = 0,
    /// 1: the mouth opens and waits for a passenger.
    Open = 1,
    /// 2: a passenger is caught and flies in.
    Caught = 2,
    /// 3: nothing was caught.
    Missed = 3,
    /// 4: the passenger is swallowed.
    Swallow = 4,
    /// 5: the pack closes.
    Close = 5,
}

impl TaxiPickUpStep {
    /// The step a scratch byte holds; `None` for a byte beyond the six.
    #[must_use]
    pub fn from_byte(byte: u8) -> Option<Self> {
        Some(match byte {
            0 => Self::Leave,
            1 => Self::Open,
            2 => Self::Caught,
            3 => Self::Missed,
            4 => Self::Swallow,
            5 => Self::Close,
            _ => return None,
        })
    }
}

/// The ROM records of the overlay (initialised data of `bs/taxi.c`).
#[derive(Clone, Debug, PartialEq)]
pub struct TaxiPackTables {
    /// `D_808020D0_bstaxi`, `D_808020F0_bstaxi`, `D_80802110_bstaxi`: the drop-off's three sound
    /// scripts.
    pub drop_sounds: [SoundScriptRef; 3],
    /// `D_80802140_bstaxi`: the hover's particle script.
    pub hover_particles: [i16; 36],
}

/// The world's taxi pack tables.
pub trait TaxiPackTablesWorld {
    /// The tables read from the overlay's data.
    fn taxi_pack_tables(&self) -> &TaxiPackTables;
}

/// What the taxi pack states ask of other owners' code besides [`AttackServices`]: one method per
/// original callee (the verification adapter answers each by a stub at the callee's address).
pub trait TaxiPackServices {
    /// `func_8009D3A8`. The ideal pitch and roll follow the floor; the mode is the C's argument.
    fn align_to_floor(&mut self, player: PlayerSlot, mode: i32);
    /// `func_800A0CD0`. Shows or hides the backpack's model.
    fn set_pack_shown(&mut self, player: PlayerSlot, shown: i32);
    /// `_babackpack_set_state`. The backpack's state.
    fn set_backpack_state(&mut self, player: PlayerSlot, state: i32);
    /// `_bapackctrl_entrypoint_5`. The backpack's pose.
    fn set_backpack_pose(&mut self, player: PlayerSlot, pose: i32);
    /// `_babackpack_entrypoint_6`. Where the backpack's opening is.
    fn backpack_anchor(&mut self, player: PlayerSlot) -> Vec3;
    /// `_bapackctrl_entrypoint_1`. What rides in the backpack (a slot of the taxi table).
    fn pack_passenger(&mut self, player: PlayerSlot) -> i32;
    /// `_bapackctrl_entrypoint_4`. Sets what rides in the backpack.
    fn set_pack_passenger(&mut self, player: PlayerSlot, passenger: i32);
    /// `func_8008E0C8`. What the backpack holds (zero for nothing).
    fn backpack_busy(&mut self, player: PlayerSlot) -> i32;
    /// `bainput_enable`. Switches an intent on or off.
    fn enable_intent(&mut self, player: PlayerSlot, intent: PlayerIntentId, on: bool);
    /// `func_800A2CE8`. A step of a kind once the animation has passed a frame.
    fn step_at_frame(&mut self, player: PlayerSlot, frame: f32, kind: i8);
    /// `func_8009D454` with the source 0. Starts a sound script at the player.
    fn start_sound_script(&mut self, player: PlayerSlot, script: SoundScriptRef);
    /// `func_8009DB04`. A sound at a pitch and a volume.
    fn play_sound(&mut self, player: PlayerSlot, sound: i32, pitch: f32, volume: i32);
    /// `func_8009DBB0`. A sound at a random pitch and a volume.
    fn play_sound_random_pitch(
        &mut self,
        player: PlayerSlot,
        sound: i32,
        pitch_min: f32,
        pitch_max: f32,
        volume: i32,
    );
    /// `func_8009DC98`. A sound at a random pitch.
    fn play_sound_random_pitch_plain(
        &mut self,
        player: PlayerSlot,
        sound: i32,
        pitch_min: f32,
        pitch_max: f32,
    );
    /// `func_8009DEC0`. A voice at a random pitch and volume.
    fn play_voice_random(
        &mut self,
        player: PlayerSlot,
        sound: i32,
        pitch_min: f32,
        pitch_max: f32,
        volume_min: i32,
        volume_max: i32,
    );
    /// `func_8009DFD4`. An effect at a random pitch and volume.
    fn play_effect_random(
        &mut self,
        player: PlayerSlot,
        sound: i32,
        pitch_min: f32,
        pitch_max: f32,
        volume_min: i32,
        volume_max: i32,
    );
    /// `func_8009D7A4`. The next sound of the hop cycle at a random pitch.
    fn play_hop_cycle(&mut self, player: PlayerSlot, pitch_min: f32, pitch_max: f32);
    /// `bastick_getAngleRelativeToBanjo`. The stick's angle turned by the player's view.
    fn stick_angle_in_view(&mut self, player: PlayerSlot) -> f32;
    /// `_bamovehover_entrypoint_3`. Sets the point the hover aims at.
    fn set_hover_anchor(&mut self, player: PlayerSlot, point: &Vec3);
    /// `_bamovehover_entrypoint_4`. Sets the hover's velocity (none for standing still).
    fn set_hover_velocity(&mut self, player: PlayerSlot, velocity: Option<&Vec3>);
    /// `func_80096364`. The floor's height.
    fn floor_height(&mut self, player: PlayerSlot) -> f32;
    /// `func_800F3BB0`. The player's position.
    fn object_position(&mut self, player: PlayerSlot) -> Vec3;
    /// `func_800D2498`. Shows a counter of the HUD.
    fn show_counter(&mut self, item: HudItem, value: u32, extra: u32);
    /// `func_8001210C`. The frame counter masked.
    fn frame_masked(&mut self, mask: i32) -> i32;
    /// `func_800B5BE4`. The emitter of a move group's slot.
    fn slot_emitter(&mut self, slot: i32) -> EmitterId;
    /// `func_800BABB8`. Runs a particle script at a point.
    fn run_particle_script(
        &mut self,
        emitter: EmitterId,
        point: &Vec3,
        scale: f32,
        script: &[i16],
    ) -> EmitterId;
    /// `func_800BA22C`. Spawns particles of the emitter.
    fn spawn_particles(&mut self, emitter: EmitterId, count: i32);
    /// `func_800C6C94`. Whether a sphere hits the level's walls.
    fn sphere_hit(&mut self, point: &Vec3, radius: f32, mask: i32) -> bool;
    /// `func_800FC6B0`. Starts a jingle unless it plays already.
    fn start_track_if_free(&mut self, track: i32);
    /// `func_800FFA88`. Marks a marker for deletion.
    fn mark_marker_for_deletion(&mut self, marker: Option<MarkerId>);
    /// `func_800CB598`. Puts a slot's passenger where it was dropped, as delivered.
    fn drop_off(&mut self, slot: i32, at: &Vec3, yaw: f32);
    /// `func_800CB5D4`. Lets a slot's passenger out at a point, as dropped.
    fn drop_off_carried(&mut self, slot: i32, at: &Vec3, yaw: f32);
    /// `_subaddietaxi_entrypoint_7`. The passenger starts to fly into the pack.
    fn enter_pack(&mut self, passenger: Option<MarkerId>);
    /// `_subaddietaxi_entrypoint_8`. One step of the passenger's flight into the pack.
    fn fly_into_pack(
        &mut self,
        passenger: Option<MarkerId>,
        target: &Vec3,
        time: f32,
        progress: f32,
        slot: i32,
    );
    /// `func_800CB698`. Sets a slot's state in the taxi table.
    fn set_taxi_state(&mut self, slot: i32, state: i32);
    /// `func_8009E4E0` with the backpack's anchor. A hit sphere follows the backpack.
    fn anchor_hit_sphere_to_backpack(&mut self, player: PlayerSlot, sphere: i32);
    /// `func_8008E148`. Whether a slide is requested.
    fn slip_requested(&mut self, player: PlayerSlot) -> bool;
    /// `func_8008E260`. Whether the player will take damage from the fall.
    fn will_take_fall_damage(&mut self, player: PlayerSlot) -> bool;
    /// `func_800A02DC`. The state the player's flags ask for.
    fn state_from_flags(&mut self, player: PlayerSlot, state: PlayerStateId) -> PlayerStateId;
    /// `func_80090A2C`. Stops the idle's sound sequence.
    fn stop_idle_sequence(&mut self, player: PlayerSlot);
    /// `func_800909CC`. Starts the idle's sound sequence.
    fn start_idle_sequence(&mut self, player: PlayerSlot);
}

/// The bound of the taxi pack's functions.
pub trait TaxiPackBounds:
    PlayersState + AttackServices + TaxiPackServices + TaxiPackTablesWorld
{
}

impl<W> TaxiPackBounds for W where
    W: PlayersState + AttackServices + TaxiPackServices + TaxiPackTablesWorld
{
}

/// The marker a passenger word holds (the number plus one; 0 is none).
fn passenger_of(word: u32) -> Option<MarkerId> {
    let number = word.checked_sub(1)?;
    Some(MarkerId(
        u8::try_from(number).expect("taxi pack: the passenger word is not a marker"),
    ))
}

/// The word of a passenger.
fn word_of_passenger(passenger: Option<MarkerId>) -> u32 {
    passenger.map_or(0, |marker| u32::from(marker.0) + 1)
}

/// The passenger of word 1.
fn passenger<W: PlayersState>(world: &W, player: PlayerSlot) -> Option<MarkerId> {
    passenger_of(world.player(player).scratch.words[1])
}

/// Sets the passenger word.
fn set_passenger<W: PlayersState>(world: &mut W, player: PlayerSlot, marker: Option<MarkerId>) {
    world.player_mut(player).scratch.words[1] = word_of_passenger(marker);
}

/// The yaw of the player.
fn yaw_of<W: PlayersState>(world: &W, player: PlayerSlot) -> f32 {
    world.player(player).yaw.get()
}

fn pressed<W: TaxiPackBounds>(world: &mut W, player: PlayerSlot, button: ControllerButton) -> bool {
    world.button_pressed(player, button)
}

fn released<W: TaxiPackBounds>(
    world: &mut W,
    player: PlayerSlot,
    button: ControllerButton,
) -> bool {
    world.button_released(player, button)
}

/// Whether the stick is out of its dead zone (`bastick_getZone` above 0).
fn stick_out<W: PlayersState>(world: &W, player: PlayerSlot) -> bool {
    world.player(player).stick.zone() > StickZone::Dead
}

/// Hides the pack and opens the backpack's mouth: the pair `_babackpack_set_state(3)` and
/// `func_800A0CD0(0)` (the states' first step).
fn open_backpack<W: TaxiPackBounds>(world: &mut W, player: PlayerSlot) {
    world.set_backpack_state(player, 3);
    world.set_pack_shown(player, 0);
}

/// Closes the backpack and shows the pack: the pair `_babackpack_set_state(1)` and
/// `func_800A0CD0(1)` (the states' last step; the session's leave calls the two in the other
/// order).
fn close_backpack<W: TaxiPackBounds>(world: &mut W, player: PlayerSlot) {
    world.set_backpack_state(player, 1);
    world.set_pack_shown(player, 1);
}

/// Plays an animation once with the smooth transition (`baanim_playForDuration_onceSmooth`).
fn play_once<W: TaxiPackBounds>(world: &mut W, player: PlayerSlot, animation: i32, duration: f32) {
    let settings = world.animation_settings();
    world
        .player_mut(player)
        .animation
        .play_once_smooth(&settings, animation, duration);
}

/// Plays an animation in a loop with the smooth transition (`baanim_playForDuration_loopSmooth`).
fn play_loop<W: TaxiPackBounds>(world: &mut W, player: PlayerSlot, animation: i32, duration: f32) {
    let settings = world.animation_settings();
    world
        .player_mut(player)
        .animation
        .play_loop_smooth(&settings, animation, duration);
}

/// Sets the four modes the states share (`func_8009FFD8`).
fn modes<W: TaxiPackBounds>(world: &mut W, player: PlayerSlot, modes: (i32, i32, i32, i32)) {
    world.set_modes(
        player,
        PlayerAnimUpdateMode(modes.0),
        YawUpdateMode(modes.1),
        TurnMode(modes.2),
        PlayerPhysicsMode(modes.3),
    );
}

/// Sets the walking speed to 0 (`baphysics_set_target_horizontal_velocity(0)`).
fn stand_still<W: PlayersState>(world: &mut W, player: PlayerSlot) {
    world.player_mut(player).physics.set_target_speed(0.0);
}

/// The speed the stick asks (`func_80800000_bstaxi`): none in the dead zone, else the stick's place
/// in its zone between 30 and 200.
#[doc(alias = "func_80800000_bstaxi")]
pub fn taxi_walk_speed<W: TaxiPackBounds>(world: &mut W, player: PlayerSlot) {
    let this = world.player_mut(player);
    let position = this.stick.zone_position();
    if this.stick.zone() == StickZone::Dead {
        this.physics.set_target_speed(0.0);
    } else {
        this.physics.set_target_speed(lerp(position, 30.0, 200.0));
    }
}

/// The state the buttons ask for (`func_80800064_bstaxi`): Z released closes the pack, B picks up
/// and A jumps; the last that holds wins, else `next`.
#[doc(alias = "func_80800064_bstaxi")]
pub fn taxi_button_state<W: TaxiPackBounds>(
    world: &mut W,
    player: PlayerSlot,
    next: PlayerStateId,
) -> PlayerStateId {
    let mut next = next;
    if released(world, player, ControllerButton::Z) {
        next = TAXI_PACK_CLOSE;
    }
    if pressed(world, player, ControllerButton::B) {
        next = TAXI_PACK_PICK_UP;
    }
    if pressed(world, player, ControllerButton::A) {
        next = TAXI_PACK_JUMP;
    }
    next
}

/// The end of a taxi pack state (`bstaxi_entrypoint_0`, and the argument-less `_7`, `_19`, `_23`
/// that only call it): when the next state is not a taxi pack state, the pack is shown, the
/// backpack at rest, pitch and roll upright, the stick's zones and the hit spheres back.
#[doc(alias = "bstaxi_entrypoint_0")]
#[doc(alias = "bstaxi_entrypoint_7")]
#[doc(alias = "bstaxi_entrypoint_19")]
#[doc(alias = "bstaxi_entrypoint_23")]
pub fn leave_taxi_pack_session<W: TaxiPackBounds>(world: &mut W, player: PlayerSlot) {
    let table = &world.players().state_table;
    if !world
        .player(player)
        .state
        .next_is(table, StateClass::TAXI_PACK)
    {
        world.set_pack_shown(player, 1);
        world.set_backpack_state(player, 1);
        let this = world.player_mut(player);
        this.pitch.set_ideal(0.0);
        this.roll.set_ideal(0.0);
        this.stick.pop_zones();
        world.restore_hit_spheres(player);
    }
}

/// The start of a taxi pack state (`bstaxi_entrypoint_1`): when the state before was not a taxi
/// pack state, the stick's zones are pushed and narrowed and the hit spheres saved.
#[doc(alias = "bstaxi_entrypoint_1")]
pub fn enter_taxi_pack_session<W: TaxiPackBounds>(world: &mut W, player: PlayerSlot) {
    let table = &world.players().state_table;
    if !world
        .player(player)
        .state
        .previous_is(table, StateClass::TAXI_PACK)
    {
        let this = world.player_mut(player);
        this.stick.push_zones();
        this.stick.set_zone_max(0, 0.12);
        this.stick.set_zone_max(1, 1.0);
        world.save_hit_spheres(player);
    }
}

/// The drop-off's exit hook (`bstaxi_entrypoint_2`): no passenger, then the session's end.
#[doc(alias = "bstaxi_entrypoint_2")]
pub fn taxi_pack_drop_off_exit<W: TaxiPackBounds>(world: &mut W, player: PlayerSlot) {
    world.player_mut(player).scratch.words[1] = 0;
    leave_taxi_pack_session(world, player);
}

/// The drop-off's enter hook (`bstaxi_entrypoint_3`): the animation, the modes, no walking and the
/// intent off.
#[doc(alias = "bstaxi_entrypoint_3")]
pub fn taxi_pack_drop_off_enter<W: TaxiPackBounds>(world: &mut W, player: PlayerSlot) {
    enter_taxi_pack_session(world, player);
    play_once(world, player, 0x129, 5.0);
    modes(world, player, (1, 1, 3, 2));
    stand_still(world, player);
    world.enable_intent(player, TAXI_INTENT, false);
}

/// The drop-off's update hook (`bstaxi_entrypoint_4`): the backpack opens, three sounds play, at
/// 0.5662 the passenger is put down in front of the pack, then the pack closes; the walk follows
/// when the stick is out after 0.8153.
#[doc(alias = "bstaxi_entrypoint_4")]
pub fn taxi_pack_drop_off_update<W: TaxiPackBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    world.enable_intent(player, TAXI_INTENT, true);
    world.align_to_floor(player, 0);
    if world.player(player).animation.is_at(0.0161) {
        open_backpack(world, player);
    }
    let sounds = world.taxi_pack_tables().drop_sounds;
    for (frame, script) in [0.33, 0.435, 0.545].into_iter().zip(sounds) {
        if world.player(player).animation.is_at(frame) {
            world.start_sound_script(player, script);
        }
    }
    if world.player(player).animation.is_at(0.5662) {
        let anchor = world.backpack_anchor(player);
        let slot = world.pack_passenger(player);
        world.set_pack_passenger(player, 0);
        world.play_sound(player, 0x5C2, 1.8, 0x7FFF);
        let yaw = yaw_of(world, player);
        world.drop_off(slot, &anchor, yaw);
    }
    if world.player(player).animation.is_at(0.8153) {
        close_backpack(world, player);
    }
    if world.player(player).animation.is_stopped() {
        next = PlayerStateId(1);
    }
    if world.player(player).animation.timer() > 0.8153 && stick_out(world, player) {
        next = PlayerStateId(2);
    }
    world.set_state(player, next);
}

/// The drop-off's state table (`D_80802130_bstaxi`, `bstaxi_entrypoint_5`).
#[doc(alias = "bstaxi_entrypoint_5")]
#[must_use]
pub fn taxi_pack_drop_off_hook<W: TaxiPackBounds>(script: StateScript) -> StateHook<W> {
    hook_of(
        script,
        taxi_pack_drop_off_exit::<W>,
        taxi_pack_drop_off_enter::<W>,
        taxi_pack_drop_off_update::<W>,
        <W as AttackServices>::answer_interrupt,
    )
}

/// Puts the passenger down in front of the player (`func_80800420_bstaxi`): 50 above the
/// position, as delivered.
#[doc(alias = "func_80800420_bstaxi")]
pub fn drop_off_here<W: TaxiPackBounds>(world: &mut W, player: PlayerSlot) {
    let mut at = world.position(player);
    at.y += 50.0;
    let slot = world.pack_passenger(player);
    world.set_pack_passenger(player, 0);
    world.play_sound(player, 0x5C2, 1.8, 0x7FFF);
    let yaw = yaw_of(world, player);
    world.drop_off(slot, &at, yaw);
}

/// The hover's interrupt hook (`func_808004A8_bstaxi`): a hit or a touch lets the passenger out
/// first; the default answer follows either way.
#[doc(alias = "func_808004A8_bstaxi")]
pub fn taxi_hover_interrupt<W: TaxiPackBounds>(world: &mut W, player: PlayerSlot) {
    match world.player(player).state.interrupt() {
        InterruptId(
            0x1F | 0x20 | 0x21 | 0x24 | 0x2D | 0x2E | 0x45 | 0x4E | 0x51 | 0x52 | 0x59 | 0x5A
            | 0x5B | 0x5C | 0x15 | 0x1C | 0x1D | 0x1E | 0x25 | 0x43,
        ) => {
            drop_off_here(world, player);
            world.answer_interrupt(player);
        }
        _ => world.answer_interrupt(player),
    }
}

/// The hover's steering (`func_80800524_bstaxi`): the stick out asks the hover along its angle at
/// a speed of up to 400, else nothing.
#[doc(alias = "func_80800524_bstaxi")]
pub fn steer_hover<W: TaxiPackBounds>(world: &mut W, player: PlayerSlot) {
    let distance = world.player(player).stick.distance();
    if distance == 0.0 {
        world.set_hover_velocity(player, None);
    } else {
        let angle = world.stick_angle_in_view(player);
        let speed = remap_clamped(distance, 0.0, 1.0, 0.0, 400.0);
        let mut velocity = Vec3::new(0.0, 0.0, 0.0);
        set_xz_direction(&mut velocity, angle, speed);
        world.set_hover_velocity(player, Some(&velocity));
    }
}

/// The hover's exit hook (`func_808005B8_bstaxi`): roll and pitch upright, the session's end.
#[doc(alias = "func_808005B8_bstaxi")]
pub fn taxi_pack_hover_exit<W: TaxiPackBounds>(world: &mut W, player: PlayerSlot) {
    let this = world.player_mut(player);
    this.roll.set_ideal(0.0);
    this.pitch.set_ideal(0.0);
    leave_taxi_pack_session(world, player);
}

/// The hover's enter hook (`func_808005F0_bstaxi`): the timer takes the hover's time, the hover
/// animation plays and the hover aims 200 above the floor (or the position, when that is higher).
#[doc(alias = "func_808005F0_bstaxi")]
pub fn taxi_pack_hover_enter<W: TaxiPackBounds>(world: &mut W, player: PlayerSlot) {
    enter_taxi_pack_session(world, player);
    let time = world.player(player).scratch.floats[0];
    world.player_mut(player).step_timers.set(TAXI_TIMER, time);
    let settings = world.animation_settings();
    let controller = world.player_mut(player).animation.controller_mut();
    controller.reset(&settings);
    controller.set_animation_index(0x24A);
    controller.set_duration(3.0);
    controller.set_transition_duration(0.6);
    controller.set_playback_type(PlaybackType::Loop);
    controller.start();
    modes(world, player, (1, 3, 1, 0x13));
    world.player_mut(player).yaw.set_bounded_speed(300.0, 3.5);
    let mut point = world.position(player);
    let mut height = world.floor_height(player) + 200.0;
    if height < point.y {
        height = point.y + 200.0;
    }
    point.y = height;
    world.set_hover_anchor(player, &point);
}

/// The hover's update hook (`func_808006F4_bstaxi`): the timer counts down and shows on the HUD, the
/// stick steers, particles fly every other frame; the passenger is let out and the fall follows
/// when the time is up or B is pressed.
///
/// # Panics
///
/// If the timer does not fit an `i32` (the console stops at the conversion of the counter).
#[doc(alias = "func_808006F4_bstaxi")]
pub fn taxi_pack_hover_update<W: TaxiPackBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    let mut done = false;
    let delta = world.frame_delta();
    world
        .player_mut(player)
        .step_timers
        .count_down(TAXI_TIMER, delta);
    let timer = world.player(player).step_timers.get(TAXI_TIMER);
    world.show_counter(HudItem(0x100), truncate_to_i32(timer) as u32, 0);
    steer_hover(world, player);
    if world.frame_masked(1) != 0 {
        let emitter = world.slot_emitter(0x1C);
        let point = world.object_position(player);
        let script = world.taxi_pack_tables().hover_particles;
        world.run_particle_script(emitter, &point, 1.0, &script);
        world.spawn_particles(emitter, 1);
    }
    if world.player(player).step_timers.is_zero(TAXI_TIMER)
        || pressed(world, player, ControllerButton::B)
    {
        done = true;
        next = FALL;
    }
    if done {
        drop_off_here(world, player);
    }
    world.set_state(player, next);
}

/// The hover's state table (`D_80802188_bstaxi`, `bstaxi_entrypoint_6`).
#[doc(alias = "bstaxi_entrypoint_6")]
#[must_use]
pub fn taxi_pack_hover_hook<W: TaxiPackBounds>(script: StateScript) -> StateHook<W> {
    hook_of(
        script,
        taxi_pack_hover_exit::<W>,
        taxi_pack_hover_enter::<W>,
        taxi_pack_hover_update::<W>,
        taxi_hover_interrupt::<W>,
    )
}

/// The open pack's enter hook (`bstaxi_entrypoint_8`): the opening animation, the modes, no
/// walking and the intent off.
#[doc(alias = "bstaxi_entrypoint_8")]
pub fn taxi_pack_open_enter<W: TaxiPackBounds>(world: &mut W, player: PlayerSlot) {
    enter_taxi_pack_session(world, player);
    play_once(world, player, 0xF3, 1.1);
    modes(world, player, (1, 1, 3, 2));
    stand_still(world, player);
    world.enable_intent(player, TAXI_INTENT, false);
}

/// The open pack's update hook (`bstaxi_entrypoint_9`): a voice, the backpack opens; the idle
/// follows when the animation stops, and later the walk, the close or the pick-up by the controls.
#[doc(alias = "bstaxi_entrypoint_9")]
pub fn taxi_pack_open_update<W: TaxiPackBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    world.enable_intent(player, TAXI_INTENT, true);
    if world.player(player).animation.is_at(0.3) {
        world.play_voice_random(player, 0x588, 0.95, 1.05, 20000, 22000);
    }
    world.align_to_floor(player, 0);
    if world.player(player).animation.is_at(0.084) {
        open_backpack(world, player);
    }
    if world.player(player).animation.is_stopped() {
        next = TAXI_PACK_IDLE;
    }
    let time = world.player(player).animation.timer();
    if time > 0.6723 {
        if stick_out(world, player) {
            next = TAXI_PACK_WALK;
        }
        if released(world, player, ControllerButton::Z) {
            next = TAXI_PACK_CLOSE;
        }
    }
    if time > 0.2 && pressed(world, player, ControllerButton::B) {
        next = TAXI_PACK_PICK_UP;
    }
    world.set_state(player, next);
}

/// The open pack's state table (`D_80802198_bstaxi`, `bstaxi_entrypoint_10`): the exit is the
/// session's end.
#[doc(alias = "bstaxi_entrypoint_10")]
#[must_use]
pub fn taxi_pack_open_hook<W: TaxiPackBounds>(script: StateScript) -> StateHook<W> {
    hook_of(
        script,
        leave_taxi_pack_session::<W>,
        taxi_pack_open_enter::<W>,
        taxi_pack_open_update::<W>,
        <W as AttackServices>::answer_interrupt,
    )
}

/// Sets the unload's step (`func_80800A18_bstaxi`): what a step starts is done first, the step is
/// stored last.
#[doc(alias = "func_80800A18_bstaxi")]
pub fn set_unload_step<W: TaxiPackBounds>(world: &mut W, player: PlayerSlot, step: TaxiUnloadStep) {
    match step {
        TaxiUnloadStep::Leave => {
            if world.player(player).scratch.byte(0) == TaxiUnloadStep::Drop as u8 {
                world.set_backpack_pose(player, 2);
            }
        }
        TaxiUnloadStep::Open => {
            world.player_mut(player).scratch.set_byte(1, 0);
            play_once(world, player, 0x121, 1.1);
            world.enable_intent(player, TAXI_INTENT, false);
        }
        TaxiUnloadStep::Aim => play_loop(world, player, 0x12B, 4.5),
        TaxiUnloadStep::Drop => play_once(world, player, 0x12D, 2.8),
        TaxiUnloadStep::Close => play_once(world, player, 0x12C, 1.4),
    }
    world.player_mut(player).scratch.set_byte(0, step as u8);
}

/// The unload's exit hook (`bstaxi_entrypoint_11`): the step 0, the session's end.
#[doc(alias = "bstaxi_entrypoint_11")]
pub fn taxi_pack_unload_exit<W: TaxiPackBounds>(world: &mut W, player: PlayerSlot) {
    set_unload_step(world, player, TaxiUnloadStep::Leave);
    leave_taxi_pack_session(world, player);
}

/// The unload's enter hook (`bstaxi_entrypoint_12`): the modes, no walking, the step 1.
#[doc(alias = "bstaxi_entrypoint_12")]
pub fn taxi_pack_unload_enter<W: TaxiPackBounds>(world: &mut W, player: PlayerSlot) {
    enter_taxi_pack_session(world, player);
    modes(world, player, (1, 1, 3, 2));
    stand_still(world, player);
    set_unload_step(world, player, TaxiUnloadStep::Open);
}

/// The unload's step 2 once B is pressed (or was queued): the passenger is let out when nothing
/// blocks the point in front of the pack, else the blocked jingle plays.
fn aim_drop<W: TaxiPackBounds>(world: &mut W, player: PlayerSlot) {
    if pressed(world, player, ControllerButton::B) || world.player(player).scratch.byte(1) != 0 {
        world.player_mut(player).scratch.set_byte(1, 0);
        let mut point = world.position(player);
        let yaw = yaw_of(world, player);
        add_assign_xz_direction(&mut point, yaw, 45.0);
        point.y += 80.0;
        if world.sphere_hit(&point, 40.0, 0x42_0020) {
            world.start_track_if_free(0xF);
        } else {
            set_unload_step(world, player, TaxiUnloadStep::Drop);
        }
    }
}

/// The state the unload's step 4 asks for (the closing's update does the same in the other
/// order): a voice at 0.48, the backpack closes at 0.5053 and the landing follows after it.
fn close_pack_step<W: TaxiPackBounds>(world: &mut W, player: PlayerSlot) -> PlayerStateId {
    let mut next = PlayerStateId::NONE;
    if world.player(player).animation.is_at(0.48) {
        world.play_voice_random(player, 0x584, 0.95, 1.05, 0x55F0, 0x55F0);
    }
    if world.player(player).animation.is_at(0.5053) {
        close_backpack(world, player);
    }
    if world.player(player).animation.timer() > 0.5053 {
        next = LANDING;
    }
    next
}

/// The unload's update hook (`bstaxi_entrypoint_13`): by the step, the pack opens and waits for B,
/// the passenger is let out, or the pack closes.
#[doc(alias = "bstaxi_entrypoint_13")]
pub fn taxi_pack_unload_update<W: TaxiPackBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    let time = world.player(player).animation.timer();
    world.align_to_floor(player, 0);
    match TaxiUnloadStep::from_byte(world.player(player).scratch.byte(0)) {
        Some(TaxiUnloadStep::Open) => {
            world.enable_intent(player, TAXI_INTENT, true);
            if world.player(player).animation.is_at(0.084) {
                open_backpack(world, player);
            }
            if pressed(world, player, ControllerButton::B) {
                world.player_mut(player).scratch.set_byte(1, 1);
            }
            if (time > 0.3883 && world.player(player).scratch.byte(1) != 0)
                || world.player(player).animation.is_stopped()
            {
                set_unload_step(world, player, TaxiUnloadStep::Aim);
            }
        }
        Some(TaxiUnloadStep::Aim) => {
            aim_drop(world, player);
            if released(world, player, ControllerButton::Z) {
                set_unload_step(world, player, TaxiUnloadStep::Close);
            }
        }
        Some(TaxiUnloadStep::Drop) => {
            if world.player(player).animation.is_at(0.16) {
                let anchor = world.backpack_anchor(player);
                let slot = world.pack_passenger(player);
                world.set_pack_passenger(player, 0);
                world.play_voice_random(player, 0x53C, 0.95, 1.05, 0x6978, 0x6D60);
                let yaw = yaw_of(world, player);
                world.drop_off_carried(slot, &anchor, yaw);
            }
            if world.player(player).animation.is_at(0.6511) {
                close_backpack(world, player);
            }
            if time > 0.6511 {
                next = LANDING;
            }
        }
        Some(TaxiUnloadStep::Close) => next = close_pack_step(world, player),
        Some(TaxiUnloadStep::Leave) | None => {}
    }
    world.set_state(player, next);
}

/// The unload's state table (`D_808021A8_bstaxi`, `bstaxi_entrypoint_14`).
#[doc(alias = "bstaxi_entrypoint_14")]
#[must_use]
pub fn taxi_pack_unload_hook<W: TaxiPackBounds>(script: StateScript) -> StateHook<W> {
    hook_of(
        script,
        taxi_pack_unload_exit::<W>,
        taxi_pack_unload_enter::<W>,
        taxi_pack_unload_update::<W>,
        <W as AttackServices>::answer_interrupt,
    )
}

/// The jump's enter hook (`bstaxi_entrypoint_15`): the jump animation from 0.1522 to 0.3824, the
/// modes, the yaw from the stick, the speed of the stick, the take-off and a hop sound; the phase
/// 0.
#[doc(alias = "bstaxi_entrypoint_15")]
pub fn taxi_pack_jump_enter<W: TaxiPackBounds>(world: &mut W, player: PlayerSlot) {
    enter_taxi_pack_session(world, player);
    let settings = world.animation_settings();
    let controller = world.player_mut(player).animation.controller_mut();
    controller.reset(&settings);
    controller.set_smooth_transition(false);
    controller.set_animation_index(0x125);
    controller.set_start(0.1522);
    controller.set_subrange(0.0, 0.3824);
    controller.set_duration(1.0);
    controller.set_playback_type(PlaybackType::Once);
    controller.start();
    modes(world, player, (1, 1, 3, 6));
    if world.player(player).stick.distance() != 0.0 {
        let angle = world.stick_angle_in_view(player);
        world.player_mut(player).yaw.set_ideal(angle);
    }
    let this = world.player_mut(player);
    let ideal = this.yaw.ideal();
    this.physics.set_target_yaw(ideal);
    taxi_walk_speed(world, player);
    let this = world.player_mut(player);
    let ideal = this.yaw.ideal();
    let speed = this.physics.target_speed();
    this.physics.set_horizontal_velocity(ideal, speed);
    this.physics.set_vertical_velocity(500.0);
    this.physics.set_gravity(-1900.0);
    world.play_hop_cycle(player, 0.91, 1.09);
    world.player_mut(player).scratch.set_byte(0, 0);
}

/// The jump's update hook (`bstaxi_entrypoint_16`): the speed of the stick, a short hop when A is
/// let go while rising, then by the phase the animation's end, the landing's footsteps and the walk
/// or the idle; water, a new jump, a slide and the fall's damage override.
#[doc(alias = "bstaxi_entrypoint_16")]
pub fn taxi_pack_jump_update<W: TaxiPackBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    taxi_walk_speed(world, player);
    let velocity = world.player(player).physics.velocity();
    if released(world, player, ControllerButton::A) && 0.0 < velocity.y {
        world.reset_gravity(player);
    }
    match world.player(player).scratch.byte(0) {
        0 => {
            if world.about_to_land(player, 0x82) {
                world
                    .player_mut(player)
                    .animation
                    .set_end_and_duration(1.0, 0.7);
                world.player_mut(player).scratch.set_byte(0, 2);
            } else if world.player(player).animation.is_stopped() {
                world
                    .player_mut(player)
                    .animation
                    .set_end_and_duration(0.472, 3.0);
                world.player_mut(player).scratch.set_byte(0, 1);
            }
        }
        1 => {
            if world.about_to_land(player, 0x82) {
                world
                    .player_mut(player)
                    .animation
                    .set_end_and_duration(1.0, 1.0);
                world.player_mut(player).scratch.set_byte(0, 2);
            }
        }
        2 => {
            world.align_to_floor(player, 0);
            if world.is_stable(player) {
                world.refresh_footsteps(player);
                world
                    .player_mut(player)
                    .animation
                    .set_end_and_duration(1.0, 1.0);
                world.player_mut(player).scratch.set_byte(0, 3);
            }
        }
        3 => {
            let this = world.player_mut(player);
            let speed = this.physics.horizontal_speed() * 0.25;
            this.physics.set_target_speed(speed);
            this.turn_control.set_mode(TurnMode(3));
            world.align_to_floor(player, 0);
            if 0.0 < world.player(player).physics.horizontal_speed() {
                next = TAXI_PACK_WALK;
            } else if world.player(player).animation.is_stopped() {
                next = TAXI_PACK_IDLE;
            }
            if pressed(world, player, ControllerButton::B) {
                next = TAXI_PACK_PICK_UP;
            }
        }
        _ => {}
    }
    if world.player(player).physics.velocity().y < 0.0 && world.in_water(player) {
        next = WATER;
    }
    if world.is_stable(player) && pressed(world, player, ControllerButton::A) {
        next = TAXI_PACK_JUMP;
    }
    if world.slip_requested(player) {
        next = SLIDE;
    }
    if world.will_take_fall_damage(player) {
        next = FALL_DAMAGE;
    }
    world.set_state(player, next);
}

/// The jump's exit hook (`bstaxi_entrypoint_17`): gravity back, pitch and roll upright, the
/// session's end.
#[doc(alias = "bstaxi_entrypoint_17")]
pub fn taxi_pack_jump_exit<W: TaxiPackBounds>(world: &mut W, player: PlayerSlot) {
    world.reset_gravity(player);
    let this = world.player_mut(player);
    this.pitch.set_ideal(0.0);
    this.roll.set_ideal(0.0);
    leave_taxi_pack_session(world, player);
}

/// The jump's state table (`D_808021B8_bstaxi`, `bstaxi_entrypoint_18`).
#[doc(alias = "bstaxi_entrypoint_18")]
#[must_use]
pub fn taxi_pack_jump_hook<W: TaxiPackBounds>(script: StateScript) -> StateHook<W> {
    hook_of(
        script,
        taxi_pack_jump_exit::<W>,
        taxi_pack_jump_enter::<W>,
        taxi_pack_jump_update::<W>,
        <W as AttackServices>::answer_interrupt,
    )
}

/// What the walk and the idle end with (their updates' equal tails): a slide, the fall's damage
/// and the water override, then the state the flags ask for is set.
fn taxi_ground_tail<W: TaxiPackBounds>(world: &mut W, player: PlayerSlot, next: PlayerStateId) {
    let mut next = next;
    if world.slip_requested(player) {
        next = SLIDE;
    }
    if world.will_take_fall_damage(player) {
        next = FALL_DAMAGE;
    }
    if world.in_water(player) {
        next = WATER;
    }
    let state = world.state_from_flags(player, next);
    world.set_state(player, state);
}

/// The walk's enter hook (`bstaxi_entrypoint_20`): the walk loop, the modes and the speed ranges
/// the animation follows.
#[doc(alias = "bstaxi_entrypoint_20")]
pub fn taxi_pack_walk_enter<W: TaxiPackBounds>(world: &mut W, player: PlayerSlot) {
    enter_taxi_pack_session(world, player);
    play_loop(world, player, 0xF4, 1.0);
    modes(world, player, (2, 1, 1, 2));
    let animation = &mut world.player_mut(player).animation;
    animation.set_duration_range(0.3, 1.5);
    animation.set_speed_range(30.0, 200.0, 1.1, 0.53);
    animation.set_duration_scale(1.0);
}

/// The walk's update hook (`bstaxi_entrypoint_21`): two footsteps, the stick's speed; the idle
/// when the stick rests, the controls' states, then the ground tail.
#[doc(alias = "bstaxi_entrypoint_21")]
pub fn taxi_pack_walk_update<W: TaxiPackBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    world.align_to_floor(player, 0);
    world.step_at_frame(player, 0.1, 4);
    world.step_at_frame(player, 0.6, 3);
    taxi_walk_speed(world, player);
    if world.player(player).stick.zone() == StickZone::Dead {
        next = TAXI_PACK_IDLE;
    }
    next = taxi_button_state(world, player, next);
    taxi_ground_tail(world, player, next);
}

/// The walk's state table (`D_808021C8_bstaxi`, `bstaxi_entrypoint_22`): the exit is the session's
/// end.
#[doc(alias = "bstaxi_entrypoint_22")]
#[must_use]
pub fn taxi_pack_walk_hook<W: TaxiPackBounds>(script: StateScript) -> StateHook<W> {
    hook_of(
        script,
        leave_taxi_pack_session::<W>,
        taxi_pack_walk_enter::<W>,
        taxi_pack_walk_update::<W>,
        <W as AttackServices>::answer_interrupt,
    )
}

/// The closing's enter hook (`bstaxi_entrypoint_24`): the closing animation, the modes, no walking.
#[doc(alias = "bstaxi_entrypoint_24")]
pub fn taxi_pack_close_enter<W: TaxiPackBounds>(world: &mut W, player: PlayerSlot) {
    enter_taxi_pack_session(world, player);
    play_once(world, player, 0x128, 1.4);
    modes(world, player, (1, 1, 3, 2));
    stand_still(world, player);
}

/// The closing's update hook (`bstaxi_entrypoint_25`): the floor, then the closing step.
#[doc(alias = "bstaxi_entrypoint_25")]
pub fn taxi_pack_close_update<W: TaxiPackBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    world.align_to_floor(player, 0);
    if world.player(player).animation.is_at(0.5053) {
        close_backpack(world, player);
    }
    if world.player(player).animation.is_at(0.48) {
        world.play_voice_random(player, 0x584, 0.95, 1.05, 0x55F0, 0x55F0);
    }
    if world.player(player).animation.timer() > 0.5053 {
        next = LANDING;
    }
    world.set_state(player, next);
}

/// The closing's state table (`D_808021D8_bstaxi`, `bstaxi_entrypoint_26`): the exit is the
/// session's end.
#[doc(alias = "bstaxi_entrypoint_26")]
#[must_use]
pub fn taxi_pack_close_hook<W: TaxiPackBounds>(script: StateScript) -> StateHook<W> {
    hook_of(
        script,
        leave_taxi_pack_session::<W>,
        taxi_pack_close_enter::<W>,
        taxi_pack_close_update::<W>,
        <W as AttackServices>::answer_interrupt,
    )
}

/// Sets the pick-up's step (`func_80801600_bstaxi`): what a step starts is done first, the step is
/// stored last.
#[doc(alias = "func_80801600_bstaxi")]
pub fn set_pick_up_step<W: TaxiPackBounds>(
    world: &mut W,
    player: PlayerSlot,
    step: TaxiPickUpStep,
) {
    match step {
        TaxiPickUpStep::Leave => {
            if world.backpack_busy(player) != 0 {
                world.set_backpack_pose(player, 1);
            }
            world.player_mut(player).flags.clear(TAXI_MOUTH_OPEN);
            world.set_hit_radius(player, 2, 0.0);
            if let Some(marker) = passenger(world, player) {
                world.mark_marker_for_deletion(Some(marker));
                set_passenger(world, player, None);
            }
        }
        TaxiPickUpStep::Open => {
            let this = world.player_mut(player);
            this.scratch.words[1] = 0;
            this.scratch.floats[0] = 0.0;
            world.set_hit_radius(player, 2, 50.0);
            world.anchor_hit_sphere_to_backpack(player, 2);
        }
        TaxiPickUpStep::Caught => {
            let slot = i32::from(world.player(player).scratch.byte(8));
            world.set_pack_passenger(player, slot);
            let this = world.player_mut(player);
            this.flags.clear(TAXI_MOUTH_OPEN);
            this.step_timers.set(TAXI_TIMER, 0.5);
            // The original reads the position into a local it never uses.
            world.position(player);
            let marker = passenger(world, player);
            world.enter_pack(marker);
        }
        TaxiPickUpStep::Missed => {
            world.play_sound_random_pitch(player, 0x5AD, 0.9, 1.1, 0x3E80);
        }
        TaxiPickUpStep::Swallow => {
            let slot = i32::from(world.player(player).scratch.byte(8));
            world.set_taxi_state(slot, 2);
            let marker = passenger(world, player);
            world.mark_marker_for_deletion(marker);
            set_passenger(world, player, None);
        }
        TaxiPickUpStep::Close => play_once(world, player, 0x126, 2.5),
    }
    world.player_mut(player).scratch.set_byte(0, step as u8);
}

/// The pick-up's exit hook (`bstaxi_entrypoint_27`): the step 0, the session's end.
#[doc(alias = "bstaxi_entrypoint_27")]
pub fn taxi_pack_pick_up_exit<W: TaxiPackBounds>(world: &mut W, player: PlayerSlot) {
    set_pick_up_step(world, player, TaxiPickUpStep::Leave);
    leave_taxi_pack_session(world, player);
}

/// The pick-up's enter hook (`bstaxi_entrypoint_28`): the animation, the modes, the step 1.
#[doc(alias = "bstaxi_entrypoint_28")]
pub fn taxi_pack_pick_up_enter<W: TaxiPackBounds>(world: &mut W, player: PlayerSlot) {
    enter_taxi_pack_session(world, player);
    play_once(world, player, 0xF5, 0.7);
    modes(world, player, (1, 1, 3, 2));
    world.player_mut(player).scratch.set_byte(0, 0);
    set_pick_up_step(world, player, TaxiPickUpStep::Open);
}

/// The pick-up's interrupt hook (`bstaxi_entrypoint_29`): a hit or a touch with a hover time set
/// goes to the hover's hook; a hit without a passenger gets the default answer; 0x48 takes a
/// passenger in (the marker and the slot from the interrupt's arguments) and 0x6E sets the hover's
/// time.
#[doc(alias = "bstaxi_entrypoint_29")]
pub fn taxi_pick_up_interrupt<W: TaxiPackBounds>(world: &mut W, player: PlayerSlot) {
    match world.player(player).state.interrupt() {
        InterruptId(
            0x1F | 0x20 | 0x21 | 0x24 | 0x2D | 0x2E | 0x45 | 0x4E | 0x51 | 0x52 | 0x59 | 0x5A
            | 0x5B | 0x5C,
        ) => {
            if world.player(player).scratch.floats[0] > 0.0 {
                taxi_hover_interrupt(world, player);
                return;
            }
            if world.player(player).scratch.words[1] == 0 {
                world.answer_interrupt(player);
            }
        }
        InterruptId(0x15 | 0x1C | 0x1D | 0x1E | 0x25 | 0x43) => {
            if world.player(player).scratch.floats[0] > 0.0 {
                taxi_hover_interrupt(world, player);
            }
        }
        InterruptId(0x48) => {
            if world.player(player).scratch.words[1] != 0 {
                world.player_mut(player).state.set_reply(InterruptReply(1));
                return;
            }
            let this = world.player_mut(player);
            let marker = this.interrupt.marker();
            let slot = this.interrupt.word(0);
            this.scratch.words[1] = word_of_passenger(marker);
            this.scratch.set_byte(8, slot as u8);
            set_pick_up_step(world, player, TaxiPickUpStep::Caught);
            world.player_mut(player).state.set_reply(InterruptReply(2));
        }
        InterruptId(0x6E) => {
            let this = world.player_mut(player);
            this.scratch.floats[0] = this.interrupt.value(0);
            this.state.set_reply(InterruptReply(2));
        }
        _ => world.answer_interrupt(player),
    }
}

/// The pick-up's step 2 (a passenger was caught and flies in): a sound, the speed 0 at 0.64, one
/// step of the flight by the timer, the swallow when the timer runs out.
fn pick_up_flight<W: TaxiPackBounds>(world: &mut W, player: PlayerSlot) {
    if world.player(player).animation.is_at(0.44) {
        world.play_sound_random_pitch_plain(player, 0x5AC, 0.95, 1.05);
    }
    if world.player(player).animation.is_at(0.64) {
        stand_still(world, player);
    }
    let anchor = world.backpack_anchor(player);
    let timer = world.player(player).step_timers.get(TAXI_TIMER);
    let progress = remap_clamped(timer, 0.0, 0.5, 0.0, 1.0);
    let timer = world.player(player).step_timers.get(TAXI_TIMER);
    let time = remap_clamped(timer, 0.199_999_99, 0.5, 0.0, 1.0);
    let marker = passenger(world, player);
    let slot = world.pack_passenger(player);
    world.fly_into_pack(marker, &anchor, time, progress, slot);
    let delta = world.frame_delta();
    if world
        .player_mut(player)
        .step_timers
        .count_down(TAXI_TIMER, delta)
    {
        set_pick_up_step(world, player, TaxiPickUpStep::Swallow);
    }
}

/// The pick-up's step 5 (the pack closes): the gulp's sounds, the backpack at rest at 0.707; the
/// hover when a time was set, else the slide's state 1.
fn close_after_pick_up<W: TaxiPackBounds>(world: &mut W, player: PlayerSlot) -> PlayerStateId {
    let mut next = PlayerStateId::NONE;
    if world.player(player).animation.is_at(0.1) {
        world.play_voice_with_volume(player, 0x5AF, 1.0, 0x6D60);
    }
    if world.player(player).animation.is_at(0.3) {
        world.play_voice_with_volume(player, 0x5AF, 0.9, 0x6D60);
    }
    if world.player(player).animation.is_at(0.5) {
        world.play_effect_random(player, 0x5AE, 0.95, 1.05, 0x4E20, 0x55F0);
    }
    if world.player(player).animation.is_at(0.707) {
        close_backpack(world, player);
        world.set_backpack_pose(player, 5);
        world.set_hit_radius(player, 2, 0.0);
    }
    if world.player(player).animation.is_stopped() {
        if world.player(player).scratch.floats[0] != 0.0 {
            next = TAXI_PACK_HOVER;
        } else {
            next = SLIDE;
        }
    }
    next
}

/// The pick-up's update hook (`bstaxi_entrypoint_30`): by the step, the mouth opens and waits for a
/// passenger, the passenger flies in, nothing was caught, the passenger is swallowed or the pack
/// closes.
#[doc(alias = "bstaxi_entrypoint_30")]
pub fn taxi_pack_pick_up_update<W: TaxiPackBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    world.align_to_floor(player, 0);
    match TaxiPickUpStep::from_byte(world.player(player).scratch.byte(0)) {
        Some(TaxiPickUpStep::Open) => {
            taxi_walk_speed(world, player);
            if !world.player(player).flags.is_clear(TAXI_MOUTH_OPEN) {
                world.player_mut(player).flags.clear(TAXI_MOUTH_OPEN);
            }
            if world.player(player).animation.is_at(0.2) {
                world.player_mut(player).flags.set(TAXI_MOUTH_OPEN);
            }
            if world.player(player).animation.is_at(0.35) {
                set_pick_up_step(world, player, TaxiPickUpStep::Missed);
            }
        }
        Some(TaxiPickUpStep::Caught) => pick_up_flight(world, player),
        Some(TaxiPickUpStep::Missed) => {
            if world.player(player).animation.is_at(0.64) {
                stand_still(world, player);
            }
            if world.player(player).animation.is_stopped() {
                next = TAXI_PACK_IDLE;
            }
        }
        Some(TaxiPickUpStep::Swallow) => {
            if world.player(player).animation.is_stopped() {
                set_pick_up_step(world, player, TaxiPickUpStep::Close);
            }
        }
        Some(TaxiPickUpStep::Close) => next = close_after_pick_up(world, player),
        Some(TaxiPickUpStep::Leave) | None => {}
    }
    world.set_state(player, next);
}

/// The pick-up's state table (`D_808021E8_bstaxi`, `bstaxi_entrypoint_31`): its own interrupt hook.
#[doc(alias = "bstaxi_entrypoint_31")]
#[must_use]
pub fn taxi_pack_pick_up_hook<W: TaxiPackBounds>(script: StateScript) -> StateHook<W> {
    hook_of(
        script,
        taxi_pack_pick_up_exit::<W>,
        taxi_pack_pick_up_enter::<W>,
        taxi_pack_pick_up_update::<W>,
        taxi_pick_up_interrupt::<W>,
    )
}

/// The idle's exit hook (`bstaxi_entrypoint_32`): the idle's sound sequence stops, the session's
/// end.
#[doc(alias = "bstaxi_entrypoint_32")]
pub fn taxi_pack_idle_exit<W: TaxiPackBounds>(world: &mut W, player: PlayerSlot) {
    world.stop_idle_sequence(player);
    leave_taxi_pack_session(world, player);
}

/// The idle's enter hook (`bstaxi_entrypoint_33`): the idle loop, the modes, no walking and the
/// idle's sound sequence.
#[doc(alias = "bstaxi_entrypoint_33")]
pub fn taxi_pack_idle_enter<W: TaxiPackBounds>(world: &mut W, player: PlayerSlot) {
    enter_taxi_pack_session(world, player);
    play_loop(world, player, 0x124, 6.0);
    modes(world, player, (1, 1, 1, 2));
    stand_still(world, player);
    world.start_idle_sequence(player);
}

/// The idle's update hook (`bstaxi_entrypoint_34`): the walk when the stick is out, the controls'
/// states, then the ground tail.
#[doc(alias = "bstaxi_entrypoint_34")]
pub fn taxi_pack_idle_update<W: TaxiPackBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    world.align_to_floor(player, 0);
    if stick_out(world, player) {
        next = TAXI_PACK_WALK;
    }
    next = taxi_button_state(world, player, next);
    taxi_ground_tail(world, player, next);
}

/// The idle's state table (`D_808021F8_bstaxi`, `bstaxi_entrypoint_35`).
#[doc(alias = "bstaxi_entrypoint_35")]
#[must_use]
pub fn taxi_pack_idle_hook<W: TaxiPackBounds>(script: StateScript) -> StateHook<W> {
    hook_of(
        script,
        taxi_pack_idle_exit::<W>,
        taxi_pack_idle_enter::<W>,
        taxi_pack_idle_update::<W>,
        <W as AttackServices>::answer_interrupt,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::actors::player::states::beak_barge::probe::{AttackProbe, SLOT};
    use crate::actors::player::{StateRow, StateTraits};
    use bt_core::math::trig::{SINE_TABLE_LEN, SineTable};
    use std::cell::RefCell;
    use std::collections::BTreeMap;

    thread_local! {
        /// The probe's answers by name: integers and floats.
        static ANSWERS: RefCell<BTreeMap<&'static str, f32>> = const { RefCell::new(BTreeMap::new()) };
    }

    fn answer(key: &'static str, value: f32) {
        ANSWERS.with(|answers| answers.borrow_mut().insert(key, value));
    }

    fn asked(key: &'static str) -> f32 {
        ANSWERS.with(|answers| answers.borrow().get(key).copied().unwrap_or(0.0))
    }

    static TABLES: TaxiPackTables = TaxiPackTables {
        drop_sounds: [SoundScriptRef(1), SoundScriptRef(2), SoundScriptRef(3)],
        hover_particles: [7; 36],
    };

    impl TaxiPackTablesWorld for AttackProbe {
        fn taxi_pack_tables(&self) -> &TaxiPackTables {
            &TABLES
        }
    }

    impl TaxiPackServices for AttackProbe {
        fn align_to_floor(&mut self, _: PlayerSlot, mode: i32) {
            self.log.push(format!("align_to_floor{mode}"));
        }
        fn set_pack_shown(&mut self, _: PlayerSlot, shown: i32) {
            self.log.push(format!("set_pack_shown{shown}"));
        }
        fn set_backpack_state(&mut self, _: PlayerSlot, state: i32) {
            self.log.push(format!("set_backpack_state{state}"));
        }
        fn set_backpack_pose(&mut self, _: PlayerSlot, pose: i32) {
            self.log.push(format!("set_backpack_pose{pose}"));
        }
        fn backpack_anchor(&mut self, _: PlayerSlot) -> Vec3 {
            self.log.push("backpack_anchor".to_string());
            Vec3::new(1.0, 2.0, 3.0)
        }
        fn pack_passenger(&mut self, _: PlayerSlot) -> i32 {
            self.log.push("pack_passenger".to_string());
            asked("pack_passenger") as i32
        }
        fn set_pack_passenger(&mut self, _: PlayerSlot, passenger: i32) {
            self.log.push(format!("set_pack_passenger{passenger}"));
        }
        fn backpack_busy(&mut self, _: PlayerSlot) -> i32 {
            self.log.push("backpack_busy".to_string());
            asked("backpack_busy") as i32
        }
        fn enable_intent(&mut self, _: PlayerSlot, intent: PlayerIntentId, on: bool) {
            self.log.push(format!("enable_intent{:?}", (intent.0, on)));
        }
        fn step_at_frame(&mut self, _: PlayerSlot, frame: f32, kind: i8) {
            self.log.push(format!("step_at_frame{:?}", (frame, kind)));
        }
        fn start_sound_script(&mut self, _: PlayerSlot, script: SoundScriptRef) {
            self.log.push(format!("start_sound_script{}", script.0));
        }
        fn play_sound(&mut self, _: PlayerSlot, sound: i32, pitch: f32, volume: i32) {
            self.log
                .push(format!("play_sound{:?}", (sound, pitch, volume)));
        }
        fn play_sound_random_pitch(
            &mut self,
            _: PlayerSlot,
            sound: i32,
            min: f32,
            max: f32,
            volume: i32,
        ) {
            self.log.push(format!(
                "play_sound_random_pitch{:?}",
                (sound, min, max, volume)
            ));
        }
        fn play_sound_random_pitch_plain(&mut self, _: PlayerSlot, sound: i32, min: f32, max: f32) {
            self.log.push(format!(
                "play_sound_random_pitch_plain{:?}",
                (sound, min, max)
            ));
        }
        fn play_voice_random(
            &mut self,
            _: PlayerSlot,
            sound: i32,
            min: f32,
            max: f32,
            volume_min: i32,
            volume_max: i32,
        ) {
            self.log.push(format!(
                "play_voice_random{:?}",
                (sound, min, max, volume_min, volume_max)
            ));
        }
        fn play_effect_random(
            &mut self,
            _: PlayerSlot,
            sound: i32,
            min: f32,
            max: f32,
            volume_min: i32,
            volume_max: i32,
        ) {
            self.log.push(format!(
                "play_effect_random{:?}",
                (sound, min, max, volume_min, volume_max)
            ));
        }
        fn play_hop_cycle(&mut self, _: PlayerSlot, min: f32, max: f32) {
            self.log.push(format!("play_hop_cycle{:?}", (min, max)));
        }
        fn stick_angle_in_view(&mut self, _: PlayerSlot) -> f32 {
            self.log.push("stick_angle_in_view".to_string());
            asked("stick_angle")
        }
        fn set_hover_anchor(&mut self, _: PlayerSlot, point: &Vec3) {
            self.log
                .push(format!("set_hover_anchor{:?}", (point.x, point.y, point.z)));
        }
        fn set_hover_velocity(&mut self, _: PlayerSlot, velocity: Option<&Vec3>) {
            self.log.push(format!(
                "set_hover_velocity({:?})",
                velocity.map(|v| ((v.x * 100.0).round(), v.y, (v.z * 100.0).round()))
            ));
        }
        fn floor_height(&mut self, _: PlayerSlot) -> f32 {
            self.log.push("floor_height".to_string());
            asked("floor_height")
        }
        fn object_position(&mut self, _: PlayerSlot) -> Vec3 {
            self.log.push("object_position".to_string());
            Vec3::new(4.0, 5.0, 6.0)
        }
        fn show_counter(&mut self, item: HudItem, value: u32, extra: u32) {
            self.log
                .push(format!("show_counter{:?}", (item.0, value, extra)));
        }
        fn frame_masked(&mut self, mask: i32) -> i32 {
            self.log.push(format!("frame_masked{mask}"));
            asked("frame_masked") as i32
        }
        fn slot_emitter(&mut self, slot: i32) -> EmitterId {
            self.log.push(format!("slot_emitter{slot}"));
            EmitterId(9)
        }
        fn run_particle_script(
            &mut self,
            emitter: EmitterId,
            point: &Vec3,
            scale: f32,
            script: &[i16],
        ) -> EmitterId {
            self.log.push(format!(
                "run_particle_script{:?}",
                (emitter.0, point.x, scale, script.len(), script[0])
            ));
            EmitterId(10)
        }
        fn spawn_particles(&mut self, emitter: EmitterId, count: i32) {
            self.log
                .push(format!("spawn_particles{:?}", (emitter.0, count)));
        }
        fn sphere_hit(&mut self, point: &Vec3, radius: f32, mask: i32) -> bool {
            self.log.push(format!(
                "sphere_hit{:?}",
                (point.x.round(), point.y, point.z.round(), radius, mask)
            ));
            asked("sphere_hit") != 0.0
        }
        fn start_track_if_free(&mut self, track: i32) {
            self.log.push(format!("start_track_if_free{track}"));
        }
        fn mark_marker_for_deletion(&mut self, marker: Option<MarkerId>) {
            self.log.push(format!(
                "mark_marker_for_deletion({:?})",
                marker.map(|m| m.0)
            ));
        }
        fn drop_off(&mut self, slot: i32, at: &Vec3, yaw: f32) {
            self.log
                .push(format!("drop_off{:?}", (slot, at.x, at.y, at.z, yaw)));
        }
        fn drop_off_carried(&mut self, slot: i32, at: &Vec3, yaw: f32) {
            self.log.push(format!(
                "drop_off_carried{:?}",
                (slot, at.x, at.y, at.z, yaw)
            ));
        }
        fn enter_pack(&mut self, passenger: Option<MarkerId>) {
            self.log
                .push(format!("enter_pack({:?})", passenger.map(|m| m.0)));
        }
        fn fly_into_pack(
            &mut self,
            passenger: Option<MarkerId>,
            target: &Vec3,
            time: f32,
            progress: f32,
            slot: i32,
        ) {
            self.log.push(format!(
                "fly_into_pack{:?}",
                (passenger.map(|m| m.0), target.x, time, progress, slot)
            ));
        }
        fn set_taxi_state(&mut self, slot: i32, state: i32) {
            self.log.push(format!("set_taxi_state{:?}", (slot, state)));
        }
        fn anchor_hit_sphere_to_backpack(&mut self, _: PlayerSlot, sphere: i32) {
            self.log
                .push(format!("anchor_hit_sphere_to_backpack{sphere}"));
        }
        fn slip_requested(&mut self, _: PlayerSlot) -> bool {
            self.log.push("slip_requested".to_string());
            asked("slip") != 0.0
        }
        fn will_take_fall_damage(&mut self, _: PlayerSlot) -> bool {
            self.log.push("will_take_fall_damage".to_string());
            asked("fall_damage") != 0.0
        }
        fn state_from_flags(&mut self, _: PlayerSlot, state: PlayerStateId) -> PlayerStateId {
            self.log.push(format!("state_from_flags{}", state.0));
            state
        }
        fn stop_idle_sequence(&mut self, _: PlayerSlot) {
            self.log.push("stop_idle_sequence".to_string());
        }
        fn start_idle_sequence(&mut self, _: PlayerSlot) {
            self.log.push("start_idle_sequence".to_string());
        }
    }

    type Hook = StateHook<AttackProbe>;

    fn fresh() -> AttackProbe {
        let words: Vec<u32> = (0..SINE_TABLE_LEN)
            .map(|k| match k {
                0 | 1024 => 0.0f32.to_bits(),
                512 => 1.0f32.to_bits(),
                1536 => (-1.0f32).to_bits(),
                _ => (k as f32 * std::f32::consts::TAU / SINE_TABLE_LEN as f32)
                    .sin()
                    .to_bits(),
            })
            .collect();
        SineTable::from_words(&words).expect("2048 words").install();
        ANSWERS.with(|answers| answers.borrow_mut().clear());
        let mut probe = AttackProbe::new();
        probe.players.state_table = (0..0x130)
            .map(|id| StateRow {
                id,
                class: if id == 0x6F || (0x122..=0x129).contains(&id) {
                    StateClass::TAXI_PACK
                } else {
                    StateClass(0)
                },
                traits: StateTraits(0),
            })
            .collect();
        probe
    }

    /// The names the hook table of a state holds, one for each script.
    fn names_the_four(
        getter: fn(StateScript) -> Hook,
        exit: Hook,
        enter: Hook,
        update: Hook,
        interrupt: Hook,
    ) {
        for (script, expected) in [
            (StateScript::Exit, exit),
            (StateScript::Enter, enter),
            (StateScript::Update, update),
            (StateScript::Interrupt, interrupt),
        ] {
            assert!(std::ptr::fn_addr_eq(getter(script), expected));
        }
        for (script, other) in [
            (StateScript::Exit, enter),
            (StateScript::Enter, update),
            (StateScript::Update, exit),
        ] {
            assert!(!std::ptr::fn_addr_eq(getter(script), other));
        }
    }

    #[test]
    fn every_hook_table_names_its_four_hooks() {
        let default: Hook = <AttackProbe as AttackServices>::answer_interrupt;
        names_the_four(
            taxi_pack_drop_off_hook::<AttackProbe>,
            taxi_pack_drop_off_exit::<AttackProbe>,
            taxi_pack_drop_off_enter::<AttackProbe>,
            taxi_pack_drop_off_update::<AttackProbe>,
            default,
        );
        names_the_four(
            taxi_pack_hover_hook::<AttackProbe>,
            taxi_pack_hover_exit::<AttackProbe>,
            taxi_pack_hover_enter::<AttackProbe>,
            taxi_pack_hover_update::<AttackProbe>,
            taxi_hover_interrupt::<AttackProbe>,
        );
        names_the_four(
            taxi_pack_open_hook::<AttackProbe>,
            leave_taxi_pack_session::<AttackProbe>,
            taxi_pack_open_enter::<AttackProbe>,
            taxi_pack_open_update::<AttackProbe>,
            default,
        );
        names_the_four(
            taxi_pack_unload_hook::<AttackProbe>,
            taxi_pack_unload_exit::<AttackProbe>,
            taxi_pack_unload_enter::<AttackProbe>,
            taxi_pack_unload_update::<AttackProbe>,
            default,
        );
        names_the_four(
            taxi_pack_jump_hook::<AttackProbe>,
            taxi_pack_jump_exit::<AttackProbe>,
            taxi_pack_jump_enter::<AttackProbe>,
            taxi_pack_jump_update::<AttackProbe>,
            default,
        );
        names_the_four(
            taxi_pack_walk_hook::<AttackProbe>,
            leave_taxi_pack_session::<AttackProbe>,
            taxi_pack_walk_enter::<AttackProbe>,
            taxi_pack_walk_update::<AttackProbe>,
            default,
        );
        names_the_four(
            taxi_pack_close_hook::<AttackProbe>,
            leave_taxi_pack_session::<AttackProbe>,
            taxi_pack_close_enter::<AttackProbe>,
            taxi_pack_close_update::<AttackProbe>,
            default,
        );
        names_the_four(
            taxi_pack_pick_up_hook::<AttackProbe>,
            taxi_pack_pick_up_exit::<AttackProbe>,
            taxi_pack_pick_up_enter::<AttackProbe>,
            taxi_pack_pick_up_update::<AttackProbe>,
            taxi_pick_up_interrupt::<AttackProbe>,
        );
        names_the_four(
            taxi_pack_idle_hook::<AttackProbe>,
            taxi_pack_idle_exit::<AttackProbe>,
            taxi_pack_idle_enter::<AttackProbe>,
            taxi_pack_idle_update::<AttackProbe>,
            default,
        );
    }

    #[test]
    fn the_walk_speed_follows_the_stick_zone() {
        let mut probe = fresh();
        probe.me().stick.zones.zone = StickZone::Dead;
        probe.me().physics.set_target_speed(5.0);
        taxi_walk_speed(&mut probe, SLOT);
        assert_eq!(probe.me().physics.target_speed(), 0.0);
        probe.me().stick.zones.zone = StickZone::Second;
        probe.me().stick.zones.position = 0.5;
        taxi_walk_speed(&mut probe, SLOT);
        assert_eq!(probe.me().physics.target_speed(), lerp(0.5, 30.0, 200.0));
    }

    #[test]
    fn the_buttons_choose_the_last_state_that_holds() {
        let mut probe = fresh();
        let next = PlayerStateId(7);
        assert_eq!(taxi_button_state(&mut probe, SLOT, next), next);
        probe.buttons.push(("button_released", ControllerButton::Z));
        assert_eq!(taxi_button_state(&mut probe, SLOT, next), TAXI_PACK_CLOSE);
        probe.buttons.push(("button_pressed", ControllerButton::B));
        assert_eq!(taxi_button_state(&mut probe, SLOT, next), TAXI_PACK_PICK_UP);
        probe.buttons.push(("button_pressed", ControllerButton::A));
        assert_eq!(taxi_button_state(&mut probe, SLOT, next), TAXI_PACK_JUMP);
    }

    #[test]
    fn the_session_ends_only_for_a_state_outside_the_class() {
        let mut probe = fresh();
        probe.me().state.next = ids::TAXI_PACK_WALK;
        leave_taxi_pack_session(&mut probe, SLOT);
        assert!(probe.log.is_empty());
        probe.me().state.next = PlayerStateId(0x20);
        probe.me().pitch.set_ideal(30.0);
        probe.me().roll.set_ideal(20.0);
        probe.me().stick.saved_count = 1;
        leave_taxi_pack_session(&mut probe, SLOT);
        assert_eq!(
            probe.log,
            [
                "set_pack_shown1",
                "set_backpack_state1",
                "restore_hit_spheres"
            ]
        );
        assert_eq!(
            (probe.me().pitch.ideal(), probe.me().roll.ideal()),
            (0.0, 0.0)
        );
        assert_eq!(probe.me().stick.saved_count, 0);
    }

    #[test]
    fn the_session_starts_only_after_a_state_outside_the_class() {
        let mut probe = fresh();
        probe.me().state.previous = ids::TAXI_PACK_IDLE;
        enter_taxi_pack_session(&mut probe, SLOT);
        assert!(probe.log.is_empty());
        probe.me().state.previous = PlayerStateId(0x20);
        enter_taxi_pack_session(&mut probe, SLOT);
        assert_eq!(probe.log, ["save_hit_spheres"]);
        assert_eq!(probe.me().stick.saved_count, 1);
        assert_eq!(probe.me().stick.zones.upper[0], 0.12);
        assert_eq!(probe.me().stick.zones.upper[1], 1.0);
    }

    #[test]
    fn dropping_off_here_puts_the_passenger_fifty_above() {
        let mut probe = fresh();
        probe.set_vector("position", Vec3::new(1.0, 10.0, 3.0));
        answer("pack_passenger", 4.0);
        probe.me().yaw.angle = 90.0;
        drop_off_here(&mut probe, SLOT);
        assert_eq!(
            probe.log,
            [
                "position",
                "pack_passenger",
                "set_pack_passenger0",
                "play_sound(1474, 1.8, 32767)",
                "drop_off(4, 1.0, 60.0, 3.0, 90.0)"
            ]
        );
    }

    #[test]
    fn the_hover_lets_the_passenger_out_on_hits_and_touches() {
        for (code, lets_out) in [
            (0x1F, true),
            (0x5C, true),
            (0x15, true),
            (0x43, true),
            (0x20 + 0x30, false),
            (0x48, false),
        ] {
            let mut probe = fresh();
            probe.me().state.interrupt = code;
            taxi_hover_interrupt(&mut probe, SLOT);
            assert_eq!(
                probe.log.iter().any(|line| line.starts_with("drop_off")),
                lets_out
            );
        }
    }

    #[test]
    fn the_hover_counter_stops_at_the_conversion_limit() {
        let mut probe = fresh();
        probe.set_float("frame_delta", 0.0);
        probe.me().step_timers.set(TAXI_TIMER, 2_147_483_520.0);
        taxi_pack_hover_update(&mut probe, SLOT);
        assert!(
            probe
                .log
                .contains(&"show_counter(256, 2147483520, 0)".to_string())
        );
        let result = std::panic::catch_unwind(|| {
            let mut probe = fresh();
            probe.set_float("frame_delta", 0.0);
            probe.me().step_timers.set(TAXI_TIMER, 2_147_483_648.0);
            taxi_pack_hover_update(&mut probe, SLOT);
        });
        assert!(result.is_err());
    }

    #[test]
    fn the_hover_ends_when_the_time_is_up_or_b_is_pressed() {
        let mut probe = fresh();
        probe.set_float("frame_delta", 0.5);
        probe.me().step_timers.set(TAXI_TIMER, 3.0);
        taxi_pack_hover_update(&mut probe, SLOT);
        assert_eq!(probe.log.last().unwrap(), "set_state(PlayerStateId(0),)");
        probe.me().step_timers.set(TAXI_TIMER, 3.0);
        probe.buttons.push(("button_pressed", ControllerButton::B));
        probe.log.clear();
        taxi_pack_hover_update(&mut probe, SLOT);
        assert_eq!(probe.log.last().unwrap(), "set_state(PlayerStateId(47),)");
        assert!(probe.log.iter().any(|line| line.starts_with("drop_off")));
    }

    #[test]
    fn the_hover_steers_along_the_stick() {
        let mut probe = fresh();
        probe.me().stick.distance = 0.0;
        steer_hover(&mut probe, SLOT);
        assert_eq!(probe.log, ["set_hover_velocity(None)"]);
        probe.log.clear();
        probe.me().stick.distance = 0.5;
        answer("stick_angle", 90.0);
        steer_hover(&mut probe, SLOT);
        assert_eq!(
            probe.log,
            [
                "stick_angle_in_view",
                "set_hover_velocity(Some((20000.0, 0.0, 0.0)))"
            ]
        );
    }

    #[test]
    fn the_unload_steps_store_themselves_last() {
        let mut probe = fresh();
        probe.me().scratch.set_byte(0, 3);
        set_unload_step(&mut probe, SLOT, TaxiUnloadStep::Leave);
        assert_eq!(probe.log, ["set_backpack_pose2"]);
        probe.me().scratch.set_byte(1, 1);
        set_unload_step(&mut probe, SLOT, TaxiUnloadStep::Open);
        assert_eq!(probe.me().scratch.byte(1), 0);
        assert_eq!(probe.me().scratch.byte(0), 1);
        assert!(probe.log.contains(&"enable_intent(0, false)".to_string()));
        set_unload_step(&mut probe, SLOT, TaxiUnloadStep::Close);
        assert_eq!(probe.me().scratch.byte(0), 4);
    }

    #[test]
    fn a_blocked_drop_plays_the_jingle() {
        let mut probe = fresh();
        probe.me().scratch.set_byte(0, 2);
        probe.me().scratch.set_byte(1, 1);
        answer("sphere_hit", 1.0);
        taxi_pack_unload_update(&mut probe, SLOT);
        assert!(probe.log.contains(&"start_track_if_free15".to_string()));
        assert_eq!(probe.me().scratch.byte(0), 2);
        assert_eq!(probe.me().scratch.byte(1), 0);
        answer("sphere_hit", 0.0);
        probe.me().scratch.set_byte(1, 1);
        probe.set_vector("position", Vec3::new(0.0, 1.0, 0.0));
        taxi_pack_unload_update(&mut probe, SLOT);
        assert_eq!(probe.me().scratch.byte(0), 3);
        assert!(
            probe
                .log
                .contains(&"sphere_hit(0.0, 81.0, 45.0, 40.0, 4325408)".to_string())
        );
    }

    #[test]
    fn the_pick_up_takes_the_passenger_from_the_interrupt() {
        let mut probe = fresh();
        probe.me().state.interrupt = 0x48;
        probe.me().interrupt.args.marker = Some(MarkerId(6));
        probe.me().interrupt.args.words[0] = 0x1_02;
        taxi_pick_up_interrupt(&mut probe, SLOT);
        assert_eq!(probe.me().scratch.words[1], 7);
        assert_eq!(probe.me().scratch.byte(8), 2);
        assert_eq!(probe.me().scratch.byte(0), TaxiPickUpStep::Caught as u8);
        assert_eq!(probe.me().state.reply, InterruptReply(2));
        assert!(probe.log.contains(&"enter_pack(Some(6))".to_string()));
        assert!(probe.log.contains(&"set_pack_passenger2".to_string()));
        probe.log.clear();
        taxi_pick_up_interrupt(&mut probe, SLOT);
        assert_eq!(probe.me().state.reply, InterruptReply(1));
        assert!(probe.log.is_empty());
    }

    #[test]
    fn the_pick_up_takes_the_hover_time_and_hits() {
        let mut probe = fresh();
        probe.me().state.interrupt = 0x6E;
        probe.me().interrupt.args.values[0] = 12.5;
        taxi_pick_up_interrupt(&mut probe, SLOT);
        assert_eq!(probe.me().scratch.floats[0], 12.5);
        assert_eq!(probe.me().state.reply, InterruptReply(2));
        probe.me().state.interrupt = 0x1F;
        probe.log.clear();
        taxi_pick_up_interrupt(&mut probe, SLOT);
        assert!(probe.log.iter().any(|line| line.starts_with("drop_off")));
        probe.me().scratch.floats[0] = 0.0;
        probe.log.clear();
        taxi_pick_up_interrupt(&mut probe, SLOT);
        assert!(!probe.log.iter().any(|line| line.starts_with("drop_off")));
        probe.me().scratch.words[1] = 3;
        probe.log.clear();
        taxi_pick_up_interrupt(&mut probe, SLOT);
        assert!(probe.log.is_empty());
    }

    #[test]
    fn the_pick_up_steps_do_what_the_original_does() {
        let mut probe = fresh();
        probe.me().scratch.words[1] = 4;
        answer("backpack_busy", 1.0);
        probe.me().flags.set(TAXI_MOUTH_OPEN);
        set_pick_up_step(&mut probe, SLOT, TaxiPickUpStep::Leave);
        assert_eq!(
            probe.log,
            [
                "backpack_busy",
                "set_backpack_pose1",
                "set_hit_radius(2, 0.0)",
                "mark_marker_for_deletion(Some(3))"
            ]
        );
        assert!(probe.me().flags.is_clear(TAXI_MOUTH_OPEN));
        assert_eq!(probe.me().scratch.words[1], 0);
        probe.log.clear();
        probe.me().scratch.floats[0] = 3.0;
        set_pick_up_step(&mut probe, SLOT, TaxiPickUpStep::Open);
        assert_eq!(probe.me().scratch.floats[0], 0.0);
        assert_eq!(
            probe.log,
            ["set_hit_radius(2, 50.0)", "anchor_hit_sphere_to_backpack2"]
        );
        probe.log.clear();
        probe.me().scratch.set_byte(8, 5);
        probe.me().scratch.words[1] = 9;
        set_pick_up_step(&mut probe, SLOT, TaxiPickUpStep::Caught);
        assert_eq!(probe.me().step_timers.get(TAXI_TIMER), 0.5);
        assert_eq!(
            probe.log,
            ["set_pack_passenger5", "position", "enter_pack(Some(8))"]
        );
        probe.log.clear();
        set_pick_up_step(&mut probe, SLOT, TaxiPickUpStep::Swallow);
        assert_eq!(
            probe.log,
            ["set_taxi_state(5, 2)", "mark_marker_for_deletion(Some(8))"]
        );
        assert_eq!(probe.me().scratch.words[1], 0);
        set_pick_up_step(&mut probe, SLOT, TaxiPickUpStep::Missed);
        assert!(
            probe
                .log
                .contains(&"play_sound_random_pitch(1453, 0.9, 1.1, 16000)".to_string())
        );
    }

    #[test]
    fn the_pick_up_flight_ends_in_the_swallow() {
        let mut probe = fresh();
        probe.me().scratch.set_byte(0, 2);
        probe.me().scratch.words[1] = 2;
        probe.me().step_timers.set(TAXI_TIMER, 0.25);
        probe.set_float("frame_delta", 0.5);
        taxi_pack_pick_up_update(&mut probe, SLOT);
        assert_eq!(probe.me().scratch.byte(0), TaxiPickUpStep::Swallow as u8);
        assert!(
            probe
                .log
                .iter()
                .any(|line| line.starts_with("fly_into_pack(Some(1), 1.0, "))
        );
    }

    #[test]
    fn the_pick_up_closing_goes_to_the_hover_or_the_slide() {
        for (time, state) in [(0.0, 1), (4.0, 0x6F)] {
            let mut probe = fresh();
            probe.me().scratch.set_byte(0, 5);
            probe.me().scratch.floats[0] = time;
            let controller = probe.me().animation.controller_mut();
            controller.set_playback_type(PlaybackType::Stopped);
            taxi_pack_pick_up_update(&mut probe, SLOT);
            assert_eq!(
                probe.log.last().unwrap(),
                &format!("set_state(PlayerStateId({state}),)")
            );
        }
    }

    #[test]
    fn the_idle_and_the_walk_end_with_the_ground_tail() {
        let mut probe = fresh();
        answer("slip", 1.0);
        taxi_pack_idle_update(&mut probe, SLOT);
        assert_eq!(probe.log.last().unwrap(), "set_state(PlayerStateId(1),)");
        assert!(probe.log.contains(&"state_from_flags1".to_string()));
        answer("fall_damage", 1.0);
        probe.log.clear();
        taxi_pack_idle_update(&mut probe, SLOT);
        assert!(probe.log.contains(&"state_from_flags61".to_string()));
        assert_eq!(
            probe
                .log
                .iter()
                .filter(|line| line.starts_with("set_state"))
                .count(),
            1
        );
    }

    #[test]
    fn the_idle_starts_and_stops_its_sequence() {
        let mut probe = fresh();
        probe.me().state.next = PlayerStateId(0x20);
        probe.me().stick.saved_count = 1;
        taxi_pack_idle_exit(&mut probe, SLOT);
        assert_eq!(probe.log[0], "stop_idle_sequence");
        probe.log.clear();
        probe.me().state.previous = PlayerStateId(0x20);
        taxi_pack_idle_enter(&mut probe, SLOT);
        assert_eq!(probe.log.last().unwrap(), "start_idle_sequence");
    }

    #[test]
    fn the_jump_phases_follow_the_landing() {
        let mut probe = fresh();
        probe.me().scratch.set_byte(0, 3);
        probe.me().physics.set_target_speed(0.0);
        probe
            .me()
            .animation
            .controller_mut()
            .set_playback_type(PlaybackType::Stopped);
        taxi_pack_jump_update(&mut probe, SLOT);
        assert_eq!(probe.log.last().unwrap(), "set_state(PlayerStateId(293),)");
        assert_eq!(probe.me().turn_control.mode, TurnMode(3));
    }

    #[test]
    fn a_falling_jump_in_the_water_goes_to_the_water() {
        let mut probe = fresh();
        probe.me().physics.set_vertical_velocity(-5.0);
        probe.log.clear();
        taxi_pack_jump_update(&mut probe, SLOT);
        assert_eq!(probe.log.last().unwrap(), "set_state(PlayerStateId(0),)");
    }
}
