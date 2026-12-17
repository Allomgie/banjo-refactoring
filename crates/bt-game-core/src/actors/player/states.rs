//! The player's states that the overlays add, grouped into families that
//! share one parameterised implementation (ARCHITECTURE §4.2, §4.13).
//!
//! Nothing is ported here yet. The TUs this module receives are listed under
//! `bt_game::actors::player::states` in `docs/TU_MAP.md` and
//! `docs/TU_MAP_OVERLAYS.md`.

pub mod answers;
pub mod banjo;
pub mod beak_barge;
pub mod beak_buster;
pub mod bill_drill;
pub mod breegull_bash;
pub mod carry;
pub mod choke_die;
pub mod claw_swipe;
pub mod climb;
pub mod crash_out;
pub mod crouch;
pub mod die;
pub mod drone;
pub mod egg_fire;
pub mod feathery_flap;
pub mod first_person;
pub mod flamethrower;
pub mod flap_flip;
pub mod fly;
pub mod jiggy_dance;
pub mod jump;
pub mod kazooie;
pub mod ledge_hang;
pub mod memory;
pub mod ow;
pub mod rat_a_tat_rap;
pub mod rebound;
pub mod rest;
pub mod ride;
pub mod shock_jump;
pub mod silo_wait;
pub mod solo_tables;
pub mod splat;
pub mod split_up;
pub mod stand;
pub mod state_hook;
pub mod swim;
pub mod swim_underwater;
pub mod talk;
pub mod talon_trot;
pub mod taxi_pack;
pub mod throw;
pub mod timeout;
pub mod turn;
pub mod twirl;
pub mod wading_boots;
pub mod walk;
pub mod wonderwing;

/// F14. The states and the transformations (4d), as far as the player's core
/// calls them directly (beside the state table's hooks). 4d names the methods (R-up).
pub trait PlayerStatesWorld {
    // -- Wave 4d's step 4d-0 (INTERFACE 5.2.1): the methods 4d adds, each required; the owner's plan names the rest (R-up).
    /// `_bsdrone_entrypoint_0`. The drone state's enter hook: tells the drone block that the request is taken, then the enter hook of the wanted mode.
    fn drone_enter(&mut self, player: crate::actors::player::PlayerSlot);
    /// `_bsdrone_entrypoint_1`. The drone state's update hook: the update hook of the mode.
    fn drone_update(&mut self, player: crate::actors::player::PlayerSlot);
    /// `_bsdrone_entrypoint_2`. The drone state's exit hook: the exit hook of the mode.
    fn drone_exit(&mut self, player: crate::actors::player::PlayerSlot);
    /// `_bsdrone_entrypoint_3`. The drone state's interrupt hook: the mode's, if it has one.
    fn drone_interrupt(&mut self, player: crate::actors::player::PlayerSlot);
    /// `_bsdronelook_entrypoint_2`. A first-person pitch held inside the look limits.
    fn clamp_look_pitch(&mut self, pitch: f32) -> f32;
    /// `_bsrest_entrypoint_13`. The state a rest ends in: the drone state while the first person is active, else the transformation's resting state.
    fn state_after_rest(
        &mut self,
        player: crate::actors::player::PlayerSlot,
    ) -> crate::actors::player::PlayerStateId;
    /// `_bsrest_entrypoint_14`. The end of a family's rest state: the pitch and roll targets to 0, the first-person look released.
    fn leave_rest(&mut self, player: crate::actors::player::PlayerSlot);
    /// `_bsrest_entrypoint_16`. The start of a family's rest state: the animation of the control lock in force, the modes, the stop, the turn to the lock's target.
    fn enter_rest(&mut self, player: crate::actors::player::PlayerSlot);
    /// `_bsrest_entrypoint_18`. As `enter_rest` without the animation.
    fn enter_rest_pose(&mut self, player: crate::actors::player::PlayerSlot);
    /// `_bsrest_entrypoint_20`. A frame of a family's rest state; `true` once no control lock is in force.
    fn update_rest(&mut self, player: crate::actors::player::PlayerSlot) -> bool;
    /// `_basudie_entrypoint_0`. Sets the death trigger.
    fn trigger_death(&mut self, player: crate::actors::player::PlayerSlot);
    /// `_basudie_entrypoint_1`. With no other member of the party left: the message 0x9F to the actors, the party's death byte, the dialog's end.
    fn announce_death(&mut self, player: crate::actors::player::PlayerSlot);
    /// `_basudie_entrypoint_2`. Starts a death with a knock away from the attacker (the camera's height 30, 3.5 seconds).
    fn start_death(
        &mut self,
        player: crate::actors::player::PlayerSlot,
        speed: f32,
        vertical_velocity: f32,
        gravity: f32,
    );
    /// `_basudie_entrypoint_3`. As `start_death` with the death camera's height given.
    fn start_death_with_camera(
        &mut self,
        player: crate::actors::player::PlayerSlot,
        speed: f32,
        vertical_velocity: f32,
        gravity: f32,
        camera_height: f32,
    );
    /// `_basudie_entrypoint_5`. A frame of a death: steps timer 9 and triggers the death when it runs out.
    fn update_death(&mut self, player: crate::actors::player::PlayerSlot);
    /// `_basudie_entrypoint_6`. The end of a death state: the gravity, the camera and the collision back.
    fn leave_death(&mut self, player: crate::actors::player::PlayerSlot);
    /// `_basudie_entrypoint_9`. Starts a death on the spot, with a camera shake (3.6 seconds).
    fn start_death_in_place(
        &mut self,
        player: crate::actors::player::PlayerSlot,
        camera_height: f32,
    );
    /// `_basudie_entrypoint_10`. A frame of a death on the spot.
    fn update_death_in_place(&mut self, player: crate::actors::player::PlayerSlot);
    /// `_basudie_entrypoint_8`. The end of a death on the spot.
    fn leave_death_in_place(&mut self, player: crate::actors::player::PlayerSlot);
    /// `_basudie_entrypoint_11`. The interrupt hook of a death state: the deferring default answer.
    fn answer_death_interrupt(&mut self, player: crate::actors::player::PlayerSlot);
    /// `_basudie_entrypoint_12`. In water the death's own terminal velocity, else the default.
    fn set_death_terminal_velocity(&mut self, player: crate::actors::player::PlayerSlot);
    /// `_bssplat_entrypoint_0`. A hard landing: the fall's damage, the sound, the dust, the camera shake.
    fn land_hard(&mut self, player: crate::actors::player::PlayerSlot);
    /// `_bscrouch_entrypoint_4`. The state a crouch goes on to, from the buttons, the abilities and whether Banjo is alone; `next` if nothing asks.
    fn crouch_next_state(
        &mut self,
        player: crate::actors::player::PlayerSlot,
        next: crate::actors::player::PlayerStateId,
    ) -> crate::actors::player::PlayerStateId;
    /// `_bsstand_entrypoint_8`. The state standing goes on to (the callee takes the caller's arguments as they are) \[D\].
    fn stand_next_state(
        &mut self,
        player: crate::actors::player::PlayerSlot,
        next: crate::actors::player::PlayerStateId,
    ) -> crate::actors::player::PlayerStateId;
    /// `_bswalk_entrypoint_1`. Sets the target speed from the stick's zone (the pair's walk) \[D: called without arguments\].
    fn apply_walk_speed(&mut self, player: crate::actors::player::PlayerSlot);
    /// `_bswalk_entrypoint_0`. The pair's fastest walk.
    fn walk_max_speed(&mut self, player: crate::actors::player::PlayerSlot) -> f32;
    /// `_bsjump_entrypoint_16`. The second scratch word of the jump state, as it is (`medium_class` tests it).
    fn jump_scratch_word(&mut self, player: crate::actors::player::PlayerSlot) -> i32;
    /// `_bskaz_entrypoint_1`. What every state of Kazooie alone does on entry: the shoes' hooks, the stick, flag 3, the model's scale.
    fn enter_kazooie_state(&mut self, player: crate::actors::player::PlayerSlot);
    /// `_bskaz_entrypoint_2`. What every state of Kazooie alone does on exit.
    fn leave_kazooie_state(&mut self, player: crate::actors::player::PlayerSlot);
    /// `_bskazmove_entrypoint_0`. Sets the target speed from the stick's zone (Kazooie's walk, with or without shoes).
    fn apply_kazooie_walk_speed(&mut self, player: crate::actors::player::PlayerSlot);
    /// `_bskaz_entrypoint_3`. The state a jump of Kazooie alone begins in (four cases: the shoes, the carried thing, Z with the ability, the plain jump).
    fn kazooie_jump_state(
        &mut self,
        player: crate::actors::player::PlayerSlot,
    ) -> crate::actors::player::PlayerStateId;
    /// `_bskazstill_entrypoint_4`. The state Kazooie's standing goes on to: the standing decision's result for `next` (P4-13) \[D: no `return`; the assembly gives the decision's result\].
    fn kazooie_stand_next_state(
        &mut self,
        player: crate::actors::player::PlayerSlot,
        next: crate::actors::player::PlayerStateId,
    ) -> crate::actors::player::PlayerStateId;
    /// `_bsfirstp_entrypoint_26`. The interrupt hook of the first-person states.
    fn answer_first_person_interrupt(&mut self, player: crate::actors::player::PlayerSlot);
    /// `_bsfirstp_entrypoint_28`. Links a player and its clockwork Kazooie: this player's `clockwork_child`, the other's `clockwork_owner` (both memories; P2-120).
    fn link_clockwork(
        &mut self,
        player: crate::actors::player::PlayerSlot,
        other: crate::actors::player::PlayerSlot,
    );
    /// `_bsfirstp_entrypoint_6`. Three values of the first-person profile; the first times 0.67 outside multiplayer (P: the values).
    fn first_person_profile_values(
        &mut self,
        player: crate::actors::player::PlayerSlot,
    ) -> (f32, f32, f32);
    /// `_bsfirstp_entrypoint_7`. Two further values of the profile (+0x0C, +0x10) (P).
    fn first_person_aim_values(&mut self, player: crate::actors::player::PlayerSlot) -> (f32, f32);
    /// `_bsfirstp_entrypoint_2`. Places the player's first-person camera from the state (position, angles, zoom).
    fn apply_first_person_camera(&mut self, player: crate::actors::player::PlayerSlot);
    /// `_bsfirstp_entrypoint_14`. Sends interrupt 0x6D to every other player whose hit spheres 1 or 2 touch this player's sphere 0.
    fn touch_other_players(&mut self, player: crate::actors::player::PlayerSlot);
    /// `_bsfirstp_entrypoint_27`. A frame of the first-person movement, by the memory's mode.
    fn update_first_person_movement(&mut self, player: crate::actors::player::PlayerSlot);
    /// `_bsfirstp_entrypoint_25`. Paces both first-person animations from a speed (P2-121).
    fn pace_first_person_animation(
        &mut self,
        player: crate::actors::player::PlayerSlot,
        speed: f32,
    );
    /// `_bsfirstp_entrypoint_0`. The view model's position and a second vector, from the profile and the memory (P: `second`).
    fn first_person_view_model_placement(
        &mut self,
        player: crate::actors::player::PlayerSlot,
    ) -> (bt_core::math::vec3::Vec3, bt_core::math::vec3::Vec3);
    /// `_bsfirstp_entrypoint_1`. Evaluates the first-person animation: 0 the body's, 1 the view model's (P: `which`).
    fn evaluate_first_person_animation(
        &mut self,
        player: crate::actors::player::PlayerSlot,
        which: i32,
    );
    /// `_bsfirstp_entrypoint_37`. Draws the first-person overlay if the pane being drawn is this player's.
    fn draw_first_person_overlay(&mut self, player: crate::actors::player::PlayerSlot);
}
