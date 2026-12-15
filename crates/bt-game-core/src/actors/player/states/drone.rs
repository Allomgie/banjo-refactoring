//! `actors::player::states::drone` (TU `bs/drone.c`): declared empty by wave 4d's step 4d-0 so that no unit edits a root;
//! the plan `plans/4d/s1/drone.md` fills it.
//!
//! Wave 4d's unit s1/drone_transform adds here what both of its modes share (the plan's F1 and
//! the particle services of its two modes); the rest of the root is the unit s1/drone's.
//!
//! Equivalence decisions of the sparkle items:
//! - The two modes' particle scripts are ROM content (`D_808011F0_bsdronexform` and the eight
//!   scripts after it, `D_80800560_bsdronevanish`, `D_8080056C_bsdronevanish`,
//!   `D_80800578_bsdronevanish`): they come through [`DroneSparkleTablesWorld`] as halfword
//!   lists; no value is written in the code.
//! - The two near copies `func_80800000_bsdronexform` and `func_8080019C_bsdronevanish` differ
//!   in the script only: [`start_emitter`] takes it as an argument (4d §6.1's form).

use super::kazooie::hook_of;
use crate::actors::framework::markers::MarkerId;
use crate::actors::framework::messages::Message;
use crate::actors::player::input::stick::StickZone;
use crate::actors::player::movement::physics::{GotoEasing, GotoStepHook};
use crate::actors::player::state_machine::form_data::{
    AnimationTable, FallDieProfile, JumpProfile, StateAnimation,
};
use crate::actors::player::{
    ControlMask, DroneMode, FirstPersonMode, InterruptId, InterruptReply, PlayerAnimUpdateMode,
    PlayerPhysicsMode, PlayerSlot, PlayerStateId, PlayersState, StateHook, StateScript,
    TransformationId, TransformationMask, TurnMode, YawUpdateMode,
};
use bt_core::math::vec3::Vec3;
use bt_input::mapping::ControllerButton;
use bt_render::particles::manager::EmitterId;
use transform::DroneTransformBounds;
use vanish::DroneVanishBounds;

pub mod bitten;
pub mod bubbled;
pub mod fall_die;
pub mod fired;
pub mod goto;
pub mod jump;
pub mod look;
pub mod slide;
pub mod suck_under;
pub mod transform;
pub mod vanish;
pub mod wait_clockwork_kazooie;

#[cfg(test)]
pub(crate) mod mode_probe;
#[cfg(test)]
mod other_probe;
#[cfg(test)]
pub(crate) mod walk_probe;

/// T1. +0x190 to +0x19B of a player: the scratch of the drone modes (`Player::drone_scratch`). The goto, the
/// fall-die, the jump, the dragged and the slide modes keep different widths in the same bytes and a change of
/// mode leaves them \[O3\]; each mode reads it only through its own views (`goto::goto_stage`, ...). The byte
/// order is the original's (big-endian), so a word's high byte is byte 0.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DroneScratch(pub [u8; 0xC]);

impl DroneScratch {
    /// The word `index` (0 to 2), big-endian.
    ///
    /// # Panics
    ///
    /// If `index` is beyond the three words.
    pub fn word(&self, index: usize) -> u32 {
        u32::from_be_bytes([
            self.0[4 * index],
            self.0[4 * index + 1],
            self.0[4 * index + 2],
            self.0[4 * index + 3],
        ])
    }

    /// Stores the word `index` (0 to 2), big-endian.
    ///
    /// # Panics
    ///
    /// If `index` is beyond the three words.
    pub fn set_word(&mut self, index: usize, value: u32) {
        self.0[4 * index..4 * index + 4].copy_from_slice(&value.to_be_bytes());
    }

    /// The byte `index` (0 to 11).
    pub fn byte(&self, index: usize) -> u8 {
        self.0[index]
    }

    /// Stores the byte `index` (0 to 11).
    pub fn set_byte(&mut self, index: usize, value: u8) {
        self.0[index] = value;
    }
}

/// T11 (part). The particle scripts of the transform and vanish modes, read from the ROM (D-11):
/// the halfwords of each table of the two overlays' data.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DroneSparkleScripts {
    /// `D_808011F0_bsdronexform` and the words after it: the script of the two spiral emitters.
    pub transform_emitter: Vec<i16>,
    /// `D_8080121C_bsdronexform`, `D_80801248_bsdronexform`, `D_80801274_bsdronexform`,
    /// `D_808012B8_bsdronexform`, `D_808012D0_bsdronexform`, `D_808012F0_bsdronexform`,
    /// `D_80801334_bsdronexform`, `D_8080134C_bsdronexform`: the scripts of the burst, in order.
    pub transform_burst: [Vec<i16>; 8],
    /// `D_80800578_bsdronevanish`: the script of the vanish's two emitters.
    pub vanish_emitter: Vec<i16>,
    /// `D_80800560_bsdronevanish`: the sparkles at the player's feet.
    pub vanish_low: Vec<i16>,
    /// `D_8080056C_bsdronevanish`: the sparkles above.
    pub vanish_high: Vec<i16>,
}

/// Where the world keeps the drone's particle scripts (the plan's `StateTablesWorld` of group S1
/// is not on main; this narrow trait stands for its `sparkles` field).
pub trait DroneSparkleTablesWorld {
    /// The scripts read from the two overlays' data.
    fn drone_sparkle_scripts(&self) -> &DroneSparkleScripts;
}

/// What the drone's two particle modes ask of other owners' code, one method per original
/// callee (the verification adapter answers each by a stub at the callee's address).
pub trait DroneSparkleServices {
    /// `func_800D8FF8`. The frame's time in seconds.
    fn frame_delta(&mut self) -> f32;
    /// `func_800B53A4`. Adds an emitter of a capacity.
    fn add_emitter(&mut self, capacity: i32) -> EmitterId;
    /// `func_800B5450`. Removes an emitter.
    fn remove_emitter(&mut self, emitter: EmitterId);
    /// `func_800BABB8`. Runs a particle script on an emitter (none: the script makes one) at a
    /// position (none: wherever the emitter is); the emitter the script ends on. The original's
    /// second pointer (the point of the radial velocity) is always none here.
    fn run_particle_script(
        &mut self,
        target: Option<EmitterId>,
        position: Option<&Vec3>,
        scale: f32,
        script: &[i16],
    ) -> Option<EmitterId>;
    /// `func_800BA3FC`. Sets the emitter's asset (the original's second argument is declared as a
    /// pointer in the vanish's copy of the setter; it carries the asset number, \[D\]).
    fn set_emitter_asset(&mut self, emitter: EmitterId, asset: i32);
}

/// Starts an emitter: the script runs on it and its asset is set (`func_80800000_bsdronexform`,
/// `func_8080019C_bsdronevanish`; they differ in the script only). The original's first argument
/// (the player) is not used.
#[doc(alias = "func_80800000_bsdronexform")]
#[doc(alias = "func_8080019C_bsdronevanish")]
pub fn start_emitter<W: DroneSparkleServices>(
    world: &mut W,
    emitter: EmitterId,
    script: &[i16],
    asset: i32,
) {
    world.run_particle_script(Some(emitter), None, 1.0, script);
    world.set_emitter_asset(emitter, asset);
}

/// What the family's thin hooks ask of 4c's interrupt answers (one method per original callee; the
/// verification of the hooks is the unit drone's: they stand here because 4d's T8 places them in
/// `states::drone`).
pub trait DroneInterruptServices {
    /// `func_80099B94`. The answer most states give to an interrupt.
    fn answer_interrupt(&mut self, player: PlayerSlot);
    /// `func_80099AA8`. The answer of the states that take none now.
    fn answer_interrupt_later(&mut self, player: PlayerSlot);
}

/// T8. The family's interrupt hook for 4c's default answer (the table's `func_80099B94`; the
/// original's `bsdronelook_entrypoint_4` and `bsdronebubbled_entrypoint_6` are the same hook).
/// The copies are aliases of this one hook.
#[doc(alias = "bsdronelook_entrypoint_4")]
#[doc(alias = "bsdronebubbled_entrypoint_6")]
pub fn drone_answer_interrupt<W: DroneInterruptServices>(world: &mut W, player: PlayerSlot) {
    world.answer_interrupt(player);
}

/// T8. The family's interrupt hook for 4c's deferring answer (the table's `func_80099AA8`; the
/// original's `bsdronefired_entrypoint_2`, `bsdronejump_entrypoint_3` and
/// `bsdronebitten_entrypoint_2` and `_8` are the same hook). The copies are aliases of this one hook.
#[doc(alias = "bsdronefired_entrypoint_2")]
#[doc(alias = "bsdronejump_entrypoint_3")]
#[doc(alias = "bsdronebitten_entrypoint_2")]
#[doc(alias = "bsdronebitten_entrypoint_8")]
pub fn drone_answer_interrupt_later<W: DroneInterruptServices>(world: &mut W, player: PlayerSlot) {
    world.answer_interrupt_later(player);
}

/// What the four walking modes (goto, bitten and dragged, slide, bubbled) ask of other owners'
/// code, one method per original callee (the verification adapter answers each by a stub at the
/// callee's address). The player's own blocks (the drone block, the flags, the step timers and
/// the scratch) are used directly.
pub trait DroneWalkServices: PlayersState {
    // -- shared by several modes
    /// `func_800A3274`. What the player is at the moment.
    fn transformation(&mut self, player: PlayerSlot) -> TransformationId;
    /// `player_inWater`. Whether the player is in water.
    fn in_water(&mut self, player: PlayerSlot) -> bool;
    /// `_badata_entrypoint_0` ([`AnimationTable::Bubbled`]), `_badata_entrypoint_1`
    /// ([`AnimationTable::Walk`]) and `_badata_entrypoint_4` ([`AnimationTable::Bitten`]): the
    /// animation and its duration of a table (the original writes them through two pointers).
    fn state_animation(&mut self, player: PlayerSlot, table: AnimationTable) -> StateAnimation;
    /// `baanim_playForDuration_loopSmooth`. Plays an animation in a loop.
    fn play_loop_smooth(&mut self, player: PlayerSlot, animation: i32, duration: f32);
    /// `func_8009FFD8`. Sets the modes of the update.
    fn set_modes(
        &mut self,
        player: PlayerSlot,
        animation: PlayerAnimUpdateMode,
        yaw: YawUpdateMode,
        turn: TurnMode,
        physics: PlayerPhysicsMode,
    );
    /// `bs_setState`. Changes the state (the state 0 changes nothing).
    fn set_state(&mut self, player: PlayerSlot, state: PlayerStateId);
    /// `_badata_entrypoint_34`. The state the player rests in.
    fn resting_state(&mut self, player: PlayerSlot) -> PlayerStateId;
    /// `_badata_entrypoint_24`. The state in which the player's transformation falls.
    fn falling_state(&mut self, player: PlayerSlot) -> PlayerStateId;
    /// `func_8009D9D4`. Plays the step sound.
    fn play_step_sound(&mut self, player: PlayerSlot);
    /// `baphysics_set_target_horizontal_velocity`. Sets the speed the player aims at.
    fn set_target_speed(&mut self, player: PlayerSlot, speed: f32);
    /// `func_800961A0`. Sets whether the player keeps its position on the ground.
    fn set_keep_position(&mut self, player: PlayerSlot, value: i32);
    /// `func_800D8FF8`. The frame's time in seconds.
    fn frame_delta(&mut self) -> f32;
    /// `yaw_setIdeal`. Sets the yaw the player turns to.
    fn set_ideal_yaw(&mut self, player: PlayerSlot, yaw: f32);
    /// `func_8009E6EC`. The code of the interrupt that is answered.
    fn interrupt_code(&mut self, player: PlayerSlot) -> InterruptId;
    /// `func_8009E830`. Sets the reply to the interrupt.
    fn set_reply(&mut self, player: PlayerSlot, reply: InterruptReply);
    /// `func_8008E124`. Whether the player is under a control lock.
    fn is_locked(&mut self, player: PlayerSlot) -> bool;
    /// `_badata_entrypoint_32`. The state the player rests in under a control lock.
    fn locked_rest_state(&mut self, player: PlayerSlot) -> PlayerStateId;
    /// `func_8008E944`. The player's marker not collidable.
    fn disable_marker_collision(&mut self, player: PlayerSlot);
    /// `func_8008E95C`. The player's marker collidable.
    fn enable_marker_collision(&mut self, player: PlayerSlot);

    // -- the goto mode and the movement it starts
    /// `player_isStable`. Whether the player stands on stable ground.
    fn is_stable(&mut self, player: PlayerSlot) -> bool;
    /// `_badata_entrypoint_14`. Whether the player's state walks on the ground.
    fn walks_on_ground(&mut self, player: PlayerSlot) -> bool;
    /// `func_8009B7C0`. Stops the horizontal movement.
    fn stop_horizontal(&mut self, player: PlayerSlot);
    /// `func_8009BB24`. The player's velocity.
    fn velocity(&mut self, player: PlayerSlot) -> Vec3;
    /// `func_8009FF00`. Chooses the walk's animation from the speed.
    fn update_speed_animation(&mut self, player: PlayerSlot);
    /// `func_80095898`. Whether the player keeps its position on the ground (the raw word).
    fn keep_position(&mut self, player: PlayerSlot) -> i32;
    /// `_gcgoto_entrypoint_14`. Locks or unlocks the warps.
    fn set_warp_lock(&mut self, locked: i32);
    /// `func_80091E48`. Pushes a mask of the controls.
    fn push_control_mask(&mut self, player: PlayerSlot, mask: ControlMask);
    /// `func_80091E6C`. Pops the mask of the controls.
    fn pop_control_mask(&mut self, player: PlayerSlot);
    /// `_badrone_entrypoint_6`. Calls the hook of the arrival.
    fn call_on_arrival(&mut self, player: PlayerSlot);
    /// `_bamovegoto_entrypoint_0`. Resets the goto movement.
    fn goto_reset(&mut self, player: PlayerSlot);
    /// `_bamovegoto_entrypoint_12`. Sets the point the goto movement goes to.
    fn goto_set_destination(&mut self, player: PlayerSlot, point: &Vec3);
    /// `_bamovegoto_entrypoint_9`. Sets whether the goto movement is timed (1) or at speed (2).
    fn goto_set_timed(&mut self, player: PlayerSlot, timed: u8);
    /// `_bamovegoto_entrypoint_7`. Sets the duration of the timed goto movement.
    fn goto_set_duration(&mut self, player: PlayerSlot, duration: f32);
    /// `_bamovegoto_entrypoint_8`. Sets the speed of the goto movement.
    fn goto_set_speed(&mut self, player: PlayerSlot, speed: f32);
    /// `_bamovegoto_entrypoint_10`. Sets whether the goto movement has gravity.
    fn goto_set_gravity(&mut self, player: PlayerSlot, gravity: u8);
    /// `_bamovegoto_entrypoint_13`. Starts the goto movement.
    fn goto_start(&mut self, player: PlayerSlot);
    /// `_bamovegoto_entrypoint_1`. Puts the player at the destination (the walk has arrived).
    fn goto_arrive(&mut self, player: PlayerSlot);
    /// `_bamovegoto_entrypoint_4`. Whether the goto movement has arrived.
    fn goto_arrived(&mut self, player: PlayerSlot) -> bool;
    /// `_bamovegoto_entrypoint_3`. How far the goto movement has still to go.
    fn goto_distance_left(&mut self, player: PlayerSlot) -> f32;
    /// `_bamovegoto_entrypoint_11`. Sets the easing and the step hook of the goto movement (the
    /// hooks are `bitten::drag_easing` and `bitten::drag_arc`, passed as addresses).
    fn goto_set_hooks(
        &mut self,
        player: PlayerSlot,
        easing: Option<GotoEasing<Self>>,
        on_step: Option<GotoStepHook<Self>>,
    );

    // -- the bitten and the dragged mode
    /// `bastick_getZonePosition`. How far the stick is pushed inside its zone.
    fn stick_zone_position(&mut self, player: PlayerSlot) -> f32;
    /// `bastick_getZone`. The zone of the stick.
    fn stick_zone(&mut self, player: PlayerSlot) -> StickZone;
    /// `bastick_pushZone`. Pushes the stick's zones.
    fn push_stick_zones(&mut self, player: PlayerSlot);
    /// `bastick_popZone`. Pops the stick's zones.
    fn pop_stick_zones(&mut self, player: PlayerSlot);
    /// `bastick_setZoneMax`. Sets the upper end of a zone.
    fn set_stick_zone_max(&mut self, player: PlayerSlot, zone: i32, value: f32);
    /// `baphysics_set_vertical_velocity`. Sets the vertical velocity.
    fn set_vertical_velocity(&mut self, player: PlayerSlot, velocity: f32);
    /// `baphysics_get_vertical_velocity`. The vertical velocity.
    fn vertical_velocity(&mut self, player: PlayerSlot) -> f32;
    /// `baphysics_set_gravity`. Sets the gravity.
    fn set_gravity(&mut self, player: PlayerSlot, gravity: f32);
    /// `func_800F64A4`. Whether the player is one of the transformations of a mask.
    fn has_transformation_in(&mut self, player: PlayerSlot, mask: TransformationMask) -> bool;
    /// `func_8008DA24`. Whether the player may grip a ledge.
    fn can_grip_grab(&mut self, player: PlayerSlot) -> bool;
    /// `func_8008DF8C`. Whether the player is about to land within a height.
    fn about_to_land(&mut self, player: PlayerSlot, height: i32) -> bool;
    /// `func_8009C128`. The player's position.
    fn player_position(&mut self, player: PlayerSlot) -> Vec3;
    /// `func_8009DB04`. Plays a sound at the player with a pitch and a volume.
    fn play_sound(&mut self, player: PlayerSlot, sound: i32, pitch: f32, volume: i32);
    /// `_bashake_entrypoint_0`. Shakes the screen on an impact.
    fn impact_shake(&mut self, player: PlayerSlot, strength: i32, duration: i32);
    /// `_badust_entrypoint_8`. A burst of puffs of dust.
    fn puff_burst(&mut self, player: PlayerSlot);
    /// `func_800A1718`. The player's health.
    fn health(&mut self, player: PlayerSlot) -> i32;
    /// `_badata_entrypoint_20`. The state in which the player dies.
    fn death_state(&mut self, player: PlayerSlot) -> PlayerStateId;
    /// `baanim_isStopped`. Whether the player's animation has stopped.
    fn animation_is_stopped(&mut self, player: PlayerSlot) -> bool;
    /// `baanim_getAnimCtrlPtr` with `anctrl_reset`, `anctrl_setIndex`, `anctrl_setDuration`,
    /// `anctrl_setPlaybackType` (once), `anctrl_setSmoothTransition` (off) and `anctrl_start`: plays
    /// an animation once, from the start.
    fn start_animation_once(&mut self, player: PlayerSlot, animation: i32, duration: f32);
    /// `_bafpctrl_entrypoint_19`. Leaves the first person if it is active.
    fn first_person_off_if_active(&mut self, player: PlayerSlot);

    // -- the slide mode
    /// `_badata_entrypoint_13` (uphill) and `_badata_entrypoint_12` (downhill). The animation of
    /// the slide.
    fn slide_animation(&mut self, player: PlayerSlot, downhill: bool) -> StateAnimation;
    /// `func_8009BFE4`. Sets the limit and the rate of the pitch's follow.
    fn set_pitch_rate(&mut self, player: PlayerSlot, limit: f32, rate: f32);
    /// `func_8009D658`. Plays the slide's loop.
    fn play_slide_loop(&mut self, player: PlayerSlot);
    /// `func_8008E148`. Whether the player slips.
    fn slip_requested(&mut self, player: PlayerSlot) -> bool;
    /// `func_800963C0`. The normal of the floor.
    fn floor_normal(&mut self, player: PlayerSlot) -> Vec3;
    /// `yaw_get`. The player's yaw.
    fn player_yaw(&mut self, player: PlayerSlot) -> f32;
    /// `baphysics_set_target_yaw`. Sets the yaw the movement aims at.
    fn set_target_yaw(&mut self, player: PlayerSlot, yaw: f32);
    /// `func_8009BB18`. The yaw the movement aims at.
    fn target_yaw(&mut self, player: PlayerSlot) -> f32;
    /// `bastick_distance`. How far the stick is pushed.
    fn stick_distance(&mut self, player: PlayerSlot) -> f32;
    /// `bastick_getAngleRelativeToBanjo`. The stick's angle turned by the camera's view.
    fn stick_angle_in_view(&mut self, player: PlayerSlot) -> f32;
    /// `func_8009BF5C`. Sets the pitch the player turns to.
    fn set_ideal_pitch(&mut self, player: PlayerSlot, pitch: f32);
    /// `_badust_entrypoint_7`. A puff of dust of a skid.
    fn skid_puff(&mut self, player: PlayerSlot);
    /// `bakey_pressed`. Whether a button went down this frame.
    fn button_pressed(&mut self, player: PlayerSlot, button: ControllerButton) -> bool;
    /// `_badata_entrypoint_25`. The state in which the player's transformation jumps.
    fn jumping_state(&mut self, player: PlayerSlot) -> PlayerStateId;
    /// `func_800A4DA4`. Forces a camera mode.
    fn force_camera(&mut self, player: PlayerSlot, mode: u8);
    /// `func_800A4E30`. Gives the camera back.
    fn clear_forced_camera(&mut self, player: PlayerSlot);

    // -- the bubbled mode
    /// `func_8010114C`. Sends a message to the actor of a marker.
    fn send_to_marker(&mut self, marker: MarkerId, message: Message, argument: i32);
    /// `baanim_getAnimCtrlPtr` and `anctrl_setDuration`. Sets the duration of the running
    /// animation.
    fn set_animation_duration(&mut self, player: PlayerSlot, duration: f32);
}

/// The bound of the four walking modes.
pub trait DroneWalkBounds: DroneWalkServices + DroneInterruptServices {}

impl<W> DroneWalkBounds for W where W: DroneWalkServices + DroneInterruptServices {}

/// T8. The family's hook that does nothing (the original's `bsdronebubbled_entrypoint_4` and
/// `_7`, among others).
#[doc(alias = "bsdronewaitbabykaz_entrypoint_0")]
#[doc(alias = "bsdronebubbled_entrypoint_4")]
#[doc(alias = "bsdronebubbled_entrypoint_7")]
pub fn drone_do_nothing<W>(_world: &mut W, _player: PlayerSlot) {}

/// What the six small modes (look, fired, suck under, wait for the clockwork Kazooie, fall to
/// death and jump) ask of other owners' code, one method per original callee (the verification
/// adapter answers each by a stub at the callee's address). The player's own blocks (the drone
/// block, the step timers, the yaw, the animation controller, the scratch) are used directly.
pub trait DroneModeServices {
    // -- shared by several modes
    /// `func_800A3274`. What the player is at the moment.
    fn transformation(&mut self, player: PlayerSlot) -> TransformationId;
    /// `_badata_entrypoint_3` ([`AnimationTable::Look`]), `_badata_entrypoint_4`
    /// ([`AnimationTable::Bitten`]) and `_badata_entrypoint_7` ([`AnimationTable::Fired`]): the
    /// animation and its duration of a table.
    fn state_animation(&mut self, player: PlayerSlot, table: AnimationTable) -> StateAnimation;
    /// `baanim_playForDuration_loopSmooth`. Plays an animation in a loop.
    fn play_loop_smooth(&mut self, player: PlayerSlot, animation: i32, duration: f32);
    /// `func_8009FFD8`. Sets the modes of the update.
    fn set_modes(
        &mut self,
        player: PlayerSlot,
        animation: PlayerAnimUpdateMode,
        yaw: YawUpdateMode,
        turn: TurnMode,
        physics: PlayerPhysicsMode,
    );
    /// `bs_setState`. Changes the state (the state 0 changes nothing).
    fn set_state(&mut self, player: PlayerSlot, state: PlayerStateId);
    /// `_badata_entrypoint_34`. The state the player rests in.
    fn resting_state(&mut self, player: PlayerSlot) -> PlayerStateId;
    /// `_badata_entrypoint_24`. The state in which the player's transformation falls.
    fn falling_state(&mut self, player: PlayerSlot) -> PlayerStateId;
    /// `func_800961A0`. Sets whether the player keeps its position on the ground.
    fn set_keep_position(&mut self, player: PlayerSlot, value: i32);
    /// `func_8009BA9C`. Sets the player's velocity; `None` stops it.
    fn set_velocity(&mut self, player: PlayerSlot, velocity: Option<Vec3>);
    /// `func_8009E6EC`. The code of the interrupt that is answered.
    fn interrupt_code(&mut self, player: PlayerSlot) -> InterruptId;
    /// `func_800D8FF8`. The frame's time in seconds.
    fn frame_delta(&mut self) -> f32;
    /// `yaw_setIdeal`. Sets the facing the player turns to.
    fn set_ideal_yaw(&mut self, player: PlayerSlot, yaw: f32);

    // -- the look mode
    /// `baphysics_set_target_horizontal_velocity`. Sets the speed the player aims at.
    fn set_target_speed(&mut self, player: PlayerSlot, speed: f32);
    /// `_bafpctrl_entrypoint_4`. The first-person control's mode.
    fn first_person_mode(&mut self, player: PlayerSlot) -> FirstPersonMode;
    /// `_bafpctrl_entrypoint_13`. Allows or forbids the first person.
    fn allow_first_person(&mut self, player: PlayerSlot, allowed: i32);
    /// `_bafpctrl_entrypoint_6`. Whether the first person is allowed.
    fn first_person_allowed(&mut self, player: PlayerSlot) -> bool;
    /// `func_800A4EC8`. The camera leaves the first person.
    fn leave_first_person_camera(&mut self, player: PlayerSlot);
    /// `_bafpctrl_entrypoint_17`. Leaves the first person.
    fn leave_first_person(&mut self, player: PlayerSlot);
    /// `func_800A4E94`. The camera enters the first person.
    fn enter_first_person_camera(&mut self, player: PlayerSlot);
    /// `_bafpctrl_entrypoint_11`. Sets the first person's options.
    fn set_first_person_options(&mut self, player: PlayerSlot, first: i32, second: i32);
    /// `_bafpctrl_entrypoint_16`. Sets the first-person control's mode.
    fn set_first_person_mode(&mut self, player: PlayerSlot, mode: FirstPersonMode);
    /// `func_800A3404`. Whether an interrupt puts the player in the first person.
    fn first_person_by_interrupt(&mut self, player: PlayerSlot) -> bool;

    // -- the fired mode
    /// `yaw_getIdeal`. The facing the player turns to.
    fn ideal_yaw(&mut self, player: PlayerSlot) -> f32;
    /// `yaw_applyIdeal`. Makes the facing the player turns to the player's own.
    fn apply_ideal_yaw(&mut self, player: PlayerSlot);
    /// `_babounce_entrypoint_4`. Starts a knockback.
    fn start_knockback(&mut self, player: PlayerSlot, mode: i32);
    /// `_babounce_entrypoint_3`. Ends the knockback.
    fn end_knockback(&mut self, player: PlayerSlot);
    /// `_babounce_entrypoint_10`. Whether the knockback has landed.
    fn knockback_landed(&mut self, player: PlayerSlot) -> bool;
    /// `_badata_entrypoint_18`. The pitch offset of the player's steps.
    fn step_pitch_offset(&mut self, player: PlayerSlot) -> f32;
    /// `func_8009DF18`. Plays a voice with a pitch and a volume.
    fn play_voice_with_volume(&mut self, player: PlayerSlot, sound: i32, pitch: f32, volume: i32);

    // -- the clockwork wait mode
    /// `func_8009E830`. Sets the reply to the interrupt.
    fn set_reply(&mut self, player: PlayerSlot, reply: InterruptReply);
    /// `_plsu_entrypoint_1` with the clockwork Kazooie (0x11). The slot of the player that is
    /// the clockwork, `PlayerSlot::NONE` if there is none.
    fn clockwork_slot(&mut self) -> PlayerSlot;
    /// `func_800F7B9C`. Delivers an interrupt to the player in a slot.
    fn send_interrupt(&mut self, player: PlayerSlot, interrupt: InterruptId);

    // -- the fall-die mode
    /// `_basudie_entrypoint_0`. Sets the death trigger.
    fn trigger_death(&mut self, player: PlayerSlot);
    /// `_basudie_entrypoint_1`. The party's death announcement.
    fn announce_death(&mut self, player: PlayerSlot);
    /// `_badata_entrypoint_6`. The animation, the duration and the range of the fall to death.
    fn fall_die_profile(&mut self, player: PlayerSlot) -> FallDieProfile;
    /// `baanim_getAnimCtrlPtr` with `anctrl_reset`, `anctrl_setIndex`, `anctrl_setDuration`,
    /// `anctrl_setStart`, `anctrl_setSubrange`, `anctrl_setPlaybackType` (once) and `anctrl_start`:
    /// plays an animation once over a range, from the range's start.
    fn play_range_once(
        &mut self,
        player: PlayerSlot,
        animation: i32,
        duration: f32,
        start: f32,
        end: f32,
    );
    /// `baanim_getAnimCtrlPtr` with `anctrl_reset`, `anctrl_setIndex`, `anctrl_setDuration`,
    /// `anctrl_setSubrange`, `anctrl_setPlaybackType` (loop the subrange) and `anctrl_start`:
    /// loops an animation over a range.
    fn play_range_loop(
        &mut self,
        player: PlayerSlot,
        animation: i32,
        duration: f32,
        start: f32,
        end: f32,
    );
    /// `func_800961AC`. Sets the collision mode.
    fn set_collision_mode(&mut self, player: PlayerSlot, mode: i32);
    /// `func_800A0180`. Starts the death music.
    fn play_death_music(&mut self, player: PlayerSlot);
    /// `func_800A4DFC`. Sets the camera's mode for the state.
    fn set_state_camera(&mut self, player: PlayerSlot, mode: i32);
    /// `func_80098B4C`. Sets whether the world's bounds are checked for the player.
    fn set_bounds_check(&mut self, player: PlayerSlot, enabled: i32);
    /// `func_80092880`. Sets whether the shadow shows.
    fn set_shadow_enabled(&mut self, player: PlayerSlot, enabled: i32);
    /// `func_800FCCD4`. Whether a music track plays.
    fn track_is_playing(&mut self, track: i32) -> bool;

    // -- the jump mode
    /// `_badata_entrypoint_8`. The animation and the range of the jump's animation.
    fn jump_profile(&mut self, player: PlayerSlot) -> JumpProfile;
    /// `func_8008C990`. Sets the timer of the player's animation.
    fn set_animation_timer(&mut self, player: PlayerSlot, timer: f32);
    /// `baanim_playForDuration_loopStartingAt`. Plays an animation in a loop from a point.
    fn play_loop_starting_at(
        &mut self,
        player: PlayerSlot,
        animation: i32,
        duration: f32,
        start: f32,
    );
    /// `func_8009C128`. The player's position.
    fn player_position(&mut self, player: PlayerSlot) -> Vec3;
    /// `_bamovegoto_entrypoint_0`. Resets the goto movement.
    fn goto_reset(&mut self, player: PlayerSlot);
    /// `_bamovegoto_entrypoint_7`. Sets the duration of the goto movement.
    fn goto_set_duration(&mut self, player: PlayerSlot, duration: f32);
    /// `_bamovegoto_entrypoint_12`. Sets the point the goto movement goes to.
    fn goto_set_destination(&mut self, player: PlayerSlot, point: &Vec3);
    /// `_bamovegoto_entrypoint_11`. Sets the easing and the step hook of the goto movement.
    fn goto_set_hooks(
        &mut self,
        player: PlayerSlot,
        easing: Option<GotoEasing<Self>>,
        on_step: Option<GotoStepHook<Self>>,
    );
    /// `_bamovegoto_entrypoint_13`. Starts the goto movement.
    fn goto_start(&mut self, player: PlayerSlot);
    /// `_bamovegoto_entrypoint_4`. Whether the goto movement has arrived.
    fn goto_arrived(&mut self, player: PlayerSlot) -> bool;
    /// `_bamovegoto_entrypoint_3`. How far the goto movement has still to go.
    fn goto_distance_left(&mut self, player: PlayerSlot) -> f32;
}

/// The bound of the six small modes.
pub trait DroneModeBounds: DroneModeServices + DroneInterruptServices + PlayersState {}

impl<W> DroneModeBounds for W where W: DroneModeServices + DroneInterruptServices + PlayersState {}

/// The bound of the dispatcher (T3): every mode of the table.
pub trait DroneModesBounds:
    DroneWalkBounds + DroneTransformBounds + DroneVanishBounds + DroneModeBounds
{
}

impl<W> DroneModesBounds for W where
    W: DroneWalkBounds + DroneTransformBounds + DroneVanishBounds + DroneModeBounds
{
}

/// T2. A row of the drone's mode table (`D_80800180_bsdrone`), the discriminant the row's index.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum DroneModeEntry {
    Goto = 0,
    Look = 1,
    SuckUnder = 2,
    Transform = 3,
    /// The row of the mode 5: no hook at all.
    Unused5 = 4,
    Vanish = 5,
    Bitten = 6,
    Dragged = 7,
    Slide = 8,
    Jump = 9,
    Fired = 10,
    Bubbled = 11,
    BubbledAgain = 12,
    WaitForClockwork = 13,
    FallToDeath = 14,
}

impl DroneModeEntry {
    /// The row of a mode: the table is searched for the mode's number and a mode the table does
    /// not list gets the first row (`func_80800000_bsdrone`).
    #[doc(alias = "func_80800000_bsdrone")]
    #[must_use]
    pub fn of(mode: DroneMode) -> Self {
        match mode {
            DroneMode::LOOK => Self::Look,
            DroneMode::SUCKED_UNDER => Self::SuckUnder,
            DroneMode::TRANSFORM => Self::Transform,
            DroneMode(5) => Self::Unused5,
            DroneMode::VANISH => Self::Vanish,
            DroneMode::BITTEN => Self::Bitten,
            DroneMode::DRAGGED => Self::Dragged,
            DroneMode::SLIDE => Self::Slide,
            DroneMode::JUMP => Self::Jump,
            DroneMode::FIRED => Self::Fired,
            DroneMode::BUBBLED => Self::Bubbled,
            DroneMode::BUBBLED_AGAIN => Self::BubbledAgain,
            DroneMode::WAIT_FOR_CLOCKWORK => Self::WaitForClockwork,
            DroneMode::FALL_TO_DEATH => Self::FallToDeath,
            _ => Self::Goto,
        }
    }
}

/// The hook of a row of the mode table for a script; `None` for the row of the mode 5 (all four
/// words of that row are 0).
#[must_use]
pub fn drone_mode_hook<W: DroneModesBounds>(
    entry: DroneModeEntry,
    script: StateScript,
) -> Option<StateHook<W>> {
    let hooks: [StateHook<W>; 4] = match entry {
        DroneModeEntry::Goto => [
            goto::drone_goto_exit::<W>,
            goto::drone_goto_enter::<W>,
            goto::drone_goto_update::<W>,
            goto::drone_goto_interrupt::<W>,
        ],
        DroneModeEntry::Look => [
            look::drone_look_exit::<W>,
            look::drone_look_enter::<W>,
            look::drone_look_update::<W>,
            drone_answer_interrupt::<W>,
        ],
        DroneModeEntry::SuckUnder => [
            drone_release_position::<W>,
            suck_under::drone_suck_under_enter::<W>,
            suck_under::drone_suck_under_update::<W>,
            suck_under::drone_suck_under_interrupt::<W>,
        ],
        DroneModeEntry::Transform => [
            transform::drone_transform_exit::<W>,
            transform::drone_transform_enter::<W>,
            transform::drone_transform_update::<W>,
            drone_answer_interrupt_later::<W>,
        ],
        DroneModeEntry::Unused5 => return None,
        DroneModeEntry::Vanish => [
            vanish::drone_vanish_exit::<W>,
            vanish::drone_vanish_enter::<W>,
            vanish::drone_vanish_update::<W>,
            drone_answer_interrupt_later::<W>,
        ],
        DroneModeEntry::Bitten => [
            bitten::drone_bitten_exit::<W>,
            bitten::drone_bitten_enter::<W>,
            bitten::drone_bitten_update::<W>,
            drone_answer_interrupt_later::<W>,
        ],
        DroneModeEntry::Dragged => [
            bitten::drone_dragged_exit::<W>,
            bitten::drone_dragged_enter::<W>,
            bitten::drone_dragged_update::<W>,
            drone_answer_interrupt_later::<W>,
        ],
        DroneModeEntry::Slide => [
            slide::drone_slide_exit::<W>,
            slide::drone_slide_enter::<W>,
            slide::drone_slide_update::<W>,
            drone_answer_interrupt::<W>,
        ],
        DroneModeEntry::Jump => [
            drone_release_position::<W>,
            jump::drone_jump_enter::<W>,
            jump::drone_jump_update::<W>,
            drone_answer_interrupt_later::<W>,
        ],
        DroneModeEntry::Fired => [
            fired::drone_fired_exit::<W>,
            fired::drone_fired_enter::<W>,
            fired::drone_fired_update::<W>,
            drone_answer_interrupt_later::<W>,
        ],
        DroneModeEntry::Bubbled => [
            bubbled::drone_bubbled_exit::<W>,
            bubbled::drone_bubbled_enter::<W>,
            bubbled::drone_bubbled_update::<W>,
            bubbled::drone_bubbled_interrupt::<W>,
        ],
        DroneModeEntry::BubbledAgain => [
            drone_do_nothing::<W>,
            bubbled::drone_bubbled_again_enter::<W>,
            drone_do_nothing::<W>,
            drone_answer_interrupt::<W>,
        ],
        DroneModeEntry::WaitForClockwork => [
            drone_do_nothing::<W>,
            wait_clockwork_kazooie::drone_wait_clockwork_enter::<W>,
            wait_clockwork_kazooie::drone_wait_clockwork_update::<W>,
            wait_clockwork_kazooie::drone_wait_clockwork_interrupt::<W>,
        ],
        DroneModeEntry::FallToDeath => [
            fall_die::drone_fall_die_exit::<W>,
            fall_die::drone_fall_die_enter::<W>,
            fall_die::drone_fall_die_update::<W>,
            fall_die::drone_fall_die_interrupt::<W>,
        ],
    };
    Some(hook_of(script, hooks[0], hooks[1], hooks[2], hooks[3]))
}

/// Runs the hook of the running mode for a script; the row of the mode 5 has none and the
/// original calls through the null pointer, which faults on the console.
fn run_mode_hook<W: DroneModesBounds>(world: &mut W, player: PlayerSlot, script: StateScript) {
    let entry = DroneModeEntry::of(world.player(player).drone.mode());
    let Some(hook) = drone_mode_hook::<W>(entry, script) else {
        panic!("drone: the mode table's row of the mode 5 has no {script:?} hook");
    };
    hook(world, player);
}

/// The drone state's enter hook: the waiting request becomes the running mode, then the mode's
/// enter hook (`bsdrone_entrypoint_0`).
#[doc(alias = "bsdrone_entrypoint_0")]
pub fn drone_enter<W: DroneModesBounds>(world: &mut W, player: PlayerSlot) {
    world.player_mut(player).drone.take_request();
    run_mode_hook(world, player, StateScript::Enter);
}

/// The drone state's update hook: the running mode's update hook (`bsdrone_entrypoint_1`).
#[doc(alias = "bsdrone_entrypoint_1")]
pub fn drone_update<W: DroneModesBounds>(world: &mut W, player: PlayerSlot) {
    run_mode_hook(world, player, StateScript::Update);
}

/// The drone state's exit hook: the running mode's exit hook (`bsdrone_entrypoint_2`).
#[doc(alias = "bsdrone_entrypoint_2")]
pub fn drone_exit<W: DroneModesBounds>(world: &mut W, player: PlayerSlot) {
    run_mode_hook(world, player, StateScript::Exit);
}

/// The drone state's interrupt hook: the running mode's interrupt hook, if it has one
/// (`bsdrone_entrypoint_3`).
#[doc(alias = "bsdrone_entrypoint_3")]
pub fn drone_interrupt<W: DroneModesBounds>(world: &mut W, player: PlayerSlot) {
    let entry = DroneModeEntry::of(world.player(player).drone.mode());
    if let Some(hook) = drone_mode_hook::<W>(entry, StateScript::Interrupt) {
        hook(world, player);
    }
}

/// The exit of the modes that keep the player's position while they run: the player is let go
/// (`bsdronejump_entrypoint_1` and `bsdronesuckunder_entrypoint_0`).
#[doc(alias = "bsdronejump_entrypoint_1")]
#[doc(alias = "bsdronesuckunder_entrypoint_0")]
pub fn drone_release_position<W: DroneModeBounds>(world: &mut W, player: PlayerSlot) {
    world.set_keep_position(player, 0);
}

#[cfg(test)]
mod tests {
    use super::transform::probe::{DroneProbe, SLOT};
    use super::*;
    use crate::actors::player::StateHook;

    #[test]
    fn each_thin_hook_asks_its_own_answer_once() {
        let mut probe = DroneProbe::new();
        drone_answer_interrupt(&mut probe, SLOT);
        assert_eq!(probe.log, ["answer_interrupt"]);
        probe.log.clear();
        drone_answer_interrupt_later(&mut probe, SLOT);
        assert_eq!(probe.log, ["answer_interrupt_later"]);
    }

    #[test]
    fn the_two_thin_hooks_are_two_functions() {
        let now: StateHook<DroneProbe> = drone_answer_interrupt::<DroneProbe>;
        let later: StateHook<DroneProbe> = drone_answer_interrupt_later::<DroneProbe>;
        assert!(std::ptr::fn_addr_eq(
            now,
            drone_answer_interrupt::<DroneProbe> as StateHook<DroneProbe>
        ));
        assert!(std::ptr::fn_addr_eq(
            later,
            drone_answer_interrupt_later::<DroneProbe> as StateHook<DroneProbe>
        ));
        assert!(!std::ptr::fn_addr_eq(now, later));
    }

    #[test]
    fn the_scratch_words_are_big_endian_and_do_not_overlap() {
        let mut scratch = DroneScratch::default();
        scratch.set_word(1, 0x0102_0304);
        assert_eq!(scratch.word(0), 0);
        assert_eq!(scratch.byte(4), 1);
        assert_eq!(scratch.byte(7), 4);
        assert_eq!(scratch.word(2), 0);
        scratch.set_word(0, 0xAABB_CCDD);
        scratch.set_word(2, 0x1122_3344);
        assert_eq!(scratch.word(0), 0xAABB_CCDD);
        assert_eq!(scratch.word(1), 0x0102_0304);
        assert_eq!(scratch.word(2), 0x1122_3344);
        assert_eq!(scratch.byte(0), 0xAA);
        assert_eq!(scratch.byte(11), 0x44);
    }

    #[test]
    fn a_scratch_byte_is_one_byte_of_the_first_word() {
        let mut scratch = DroneScratch::default();
        scratch.set_byte(1, 7);
        assert_eq!(scratch.word(0), 0x0007_0000);
        assert_eq!(scratch.byte(1), 7);
        assert_eq!(scratch.byte(0), 0);
        assert_eq!(scratch.byte(2), 0);
    }

    #[test]
    fn the_do_nothing_hook_is_a_hook_of_its_own() {
        let nothing: StateHook<DroneProbe> = drone_do_nothing::<DroneProbe>;
        let mut probe = DroneProbe::new();
        nothing(&mut probe, SLOT);
        assert!(probe.log.is_empty());
        assert!(!std::ptr::fn_addr_eq(
            nothing,
            drone_answer_interrupt::<DroneProbe> as StateHook<DroneProbe>
        ));
    }
}

#[cfg(test)]
mod dispatch_tests {
    use super::mode_probe::{ModeProbe, SLOT};
    use super::*;

    type Hook = StateHook<ModeProbe>;

    fn hooked(entry: DroneModeEntry, script: StateScript) -> Option<Hook> {
        drone_mode_hook::<ModeProbe>(entry, script)
    }

    /// The four hooks of a row in the order exit, enter, update, interrupt.
    fn row(entry: DroneModeEntry) -> [Option<Hook>; 4] {
        [
            hooked(entry, StateScript::Exit),
            hooked(entry, StateScript::Enter),
            hooked(entry, StateScript::Update),
            hooked(entry, StateScript::Interrupt),
        ]
    }

    fn same(found: Option<Hook>, expected: Hook) -> bool {
        found.is_some_and(|hook| std::ptr::fn_addr_eq(hook, expected))
    }

    #[test]
    fn every_mode_number_has_its_row() {
        use DroneModeEntry::*;
        let listed = [
            (0x1, Goto),
            (0x2, Look),
            (0x3, SuckUnder),
            (0x4, Transform),
            (0x5, Unused5),
            (0x6, Vanish),
            (0x7, Bitten),
            (0x8, Dragged),
            (0x9, Slide),
            (0xA, Jump),
            (0xB, Fired),
            (0xC, Bubbled),
            (0xD, BubbledAgain),
            (0xE, WaitForClockwork),
            (0xF, FallToDeath),
        ];
        for (mode, entry) in listed {
            assert_eq!(DroneModeEntry::of(DroneMode(mode)), entry, "mode {mode}");
        }
        for mode in (0..=0xFF).filter(|m| !(1..=0xF).contains(m)) {
            assert_eq!(DroneModeEntry::of(DroneMode(mode)), Goto, "mode {mode}");
        }
    }

    #[test]
    fn the_discriminant_is_the_rows_index() {
        use DroneModeEntry::*;
        for (index, entry) in [
            Goto,
            Look,
            SuckUnder,
            Transform,
            Unused5,
            Vanish,
            Bitten,
            Dragged,
            Slide,
            Jump,
            Fired,
            Bubbled,
            BubbledAgain,
            WaitForClockwork,
            FallToDeath,
        ]
        .into_iter()
        .enumerate()
        {
            assert_eq!(entry as usize, index);
        }
    }

    #[test]
    fn the_row_of_the_mode_5_has_no_hook() {
        assert!(row(DroneModeEntry::Unused5).iter().all(Option::is_none));
    }

    #[test]
    fn the_six_small_modes_hand_out_their_hooks() {
        use DroneModeEntry::*;
        let rows: [(DroneModeEntry, [Hook; 4]); 6] = [
            (
                Look,
                [
                    look::drone_look_exit::<ModeProbe>,
                    look::drone_look_enter::<ModeProbe>,
                    look::drone_look_update::<ModeProbe>,
                    drone_answer_interrupt::<ModeProbe>,
                ],
            ),
            (
                SuckUnder,
                [
                    drone_release_position::<ModeProbe>,
                    suck_under::drone_suck_under_enter::<ModeProbe>,
                    suck_under::drone_suck_under_update::<ModeProbe>,
                    suck_under::drone_suck_under_interrupt::<ModeProbe>,
                ],
            ),
            (
                Jump,
                [
                    drone_release_position::<ModeProbe>,
                    jump::drone_jump_enter::<ModeProbe>,
                    jump::drone_jump_update::<ModeProbe>,
                    drone_answer_interrupt_later::<ModeProbe>,
                ],
            ),
            (
                Fired,
                [
                    fired::drone_fired_exit::<ModeProbe>,
                    fired::drone_fired_enter::<ModeProbe>,
                    fired::drone_fired_update::<ModeProbe>,
                    drone_answer_interrupt_later::<ModeProbe>,
                ],
            ),
            (
                WaitForClockwork,
                [
                    drone_do_nothing::<ModeProbe>,
                    wait_clockwork_kazooie::drone_wait_clockwork_enter::<ModeProbe>,
                    wait_clockwork_kazooie::drone_wait_clockwork_update::<ModeProbe>,
                    wait_clockwork_kazooie::drone_wait_clockwork_interrupt::<ModeProbe>,
                ],
            ),
            (
                FallToDeath,
                [
                    fall_die::drone_fall_die_exit::<ModeProbe>,
                    fall_die::drone_fall_die_enter::<ModeProbe>,
                    fall_die::drone_fall_die_update::<ModeProbe>,
                    fall_die::drone_fall_die_interrupt::<ModeProbe>,
                ],
            ),
        ];
        for (entry, expected) in rows {
            let found = row(entry);
            for (position, (found, expected)) in found.into_iter().zip(expected).enumerate() {
                assert!(same(found, expected), "{entry:?} hook {position}");
            }
        }
    }

    #[test]
    fn the_walking_modes_hand_out_their_hooks() {
        use DroneModeEntry::*;
        let rows: [(DroneModeEntry, [Hook; 4]); 8] = [
            (
                Goto,
                [
                    goto::drone_goto_exit::<ModeProbe>,
                    goto::drone_goto_enter::<ModeProbe>,
                    goto::drone_goto_update::<ModeProbe>,
                    goto::drone_goto_interrupt::<ModeProbe>,
                ],
            ),
            (
                Transform,
                [
                    transform::drone_transform_exit::<ModeProbe>,
                    transform::drone_transform_enter::<ModeProbe>,
                    transform::drone_transform_update::<ModeProbe>,
                    drone_answer_interrupt_later::<ModeProbe>,
                ],
            ),
            (
                Vanish,
                [
                    vanish::drone_vanish_exit::<ModeProbe>,
                    vanish::drone_vanish_enter::<ModeProbe>,
                    vanish::drone_vanish_update::<ModeProbe>,
                    drone_answer_interrupt_later::<ModeProbe>,
                ],
            ),
            (
                Bitten,
                [
                    bitten::drone_bitten_exit::<ModeProbe>,
                    bitten::drone_bitten_enter::<ModeProbe>,
                    bitten::drone_bitten_update::<ModeProbe>,
                    drone_answer_interrupt_later::<ModeProbe>,
                ],
            ),
            (
                Dragged,
                [
                    bitten::drone_dragged_exit::<ModeProbe>,
                    bitten::drone_dragged_enter::<ModeProbe>,
                    bitten::drone_dragged_update::<ModeProbe>,
                    drone_answer_interrupt_later::<ModeProbe>,
                ],
            ),
            (
                Slide,
                [
                    slide::drone_slide_exit::<ModeProbe>,
                    slide::drone_slide_enter::<ModeProbe>,
                    slide::drone_slide_update::<ModeProbe>,
                    drone_answer_interrupt::<ModeProbe>,
                ],
            ),
            (
                Bubbled,
                [
                    bubbled::drone_bubbled_exit::<ModeProbe>,
                    bubbled::drone_bubbled_enter::<ModeProbe>,
                    bubbled::drone_bubbled_update::<ModeProbe>,
                    bubbled::drone_bubbled_interrupt::<ModeProbe>,
                ],
            ),
            (
                BubbledAgain,
                [
                    drone_do_nothing::<ModeProbe>,
                    bubbled::drone_bubbled_again_enter::<ModeProbe>,
                    drone_do_nothing::<ModeProbe>,
                    drone_answer_interrupt::<ModeProbe>,
                ],
            ),
        ];
        for (entry, expected) in rows {
            let found = row(entry);
            for (position, (found, expected)) in found.into_iter().zip(expected).enumerate() {
                assert!(same(found, expected), "{entry:?} hook {position}");
            }
        }
    }

    #[test]
    fn the_enter_takes_the_request_before_it_looks_the_mode_up() {
        let mut probe = ModeProbe::new();
        probe.me().drone.mode = DroneMode::WALK;
        probe.me().drone.requested = DroneMode::FIRED;
        probe.set("knockback_landed", 0);
        drone_enter(&mut probe, SLOT);
        assert_eq!(probe.me().drone.mode, DroneMode::FIRED);
        assert_eq!(probe.log[0], "state_animation(Fired,)");
    }

    #[test]
    fn the_update_exit_and_interrupt_run_the_running_mode_not_the_waiting_one() {
        let mut probe = ModeProbe::new();
        probe.me().drone.mode = DroneMode::FIRED;
        probe.me().drone.requested = DroneMode::JUMP;
        drone_update(&mut probe, SLOT);
        assert_eq!(probe.log, ["knockback_landed"]);
        probe.log.clear();
        drone_exit(&mut probe, SLOT);
        assert_eq!(probe.log, ["end_knockback"]);
        probe.log.clear();
        drone_interrupt(&mut probe, SLOT);
        assert_eq!(probe.log, ["answer_interrupt_later"]);
        assert_eq!(probe.me().drone.mode, DroneMode::FIRED);
    }

    #[test]
    fn the_mode_5_ignores_an_interrupt() {
        let mut probe = ModeProbe::new();
        probe.me().drone.mode = DroneMode(5);
        drone_interrupt(&mut probe, SLOT);
        assert!(probe.log.is_empty());
    }

    #[test]
    #[should_panic(expected = "row of the mode 5 has no Enter hook")]
    fn the_mode_5_faults_on_enter() {
        let mut probe = ModeProbe::new();
        probe.me().drone.requested = DroneMode(5);
        drone_enter(&mut probe, SLOT);
    }

    #[test]
    #[should_panic(expected = "row of the mode 5 has no Update hook")]
    fn the_mode_5_faults_on_update() {
        let mut probe = ModeProbe::new();
        probe.me().drone.mode = DroneMode(5);
        drone_update(&mut probe, SLOT);
    }

    #[test]
    #[should_panic(expected = "row of the mode 5 has no Exit hook")]
    fn the_mode_5_faults_on_exit() {
        let mut probe = ModeProbe::new();
        probe.me().drone.mode = DroneMode(5);
        drone_exit(&mut probe, SLOT);
    }

    #[test]
    fn the_release_hook_lets_the_player_go() {
        let mut probe = ModeProbe::new();
        drone_release_position(&mut probe, SLOT);
        assert_eq!(probe.log, ["set_keep_position(0,)"]);
    }
}
