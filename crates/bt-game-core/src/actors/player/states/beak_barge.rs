//! `actors::player::states::beak_barge` (TU `bs/bbarge.c`): Banjo's beak barge (state 0x13), with the
//! services all six attack states of the pair ask of other owners' code ([`AttackServices`]).
//!
//! Equivalence decisions:
//! - The scratch words are views: the phase (word 1, +0x160) and the dash speed (float 0, +0x16C).
//! - The update is the matching body of the decomp (not its `NONMATCHING` alternative).
//! - `set_barge_phase` stores the phase last, as the original does; the other states of the group
//!   store theirs first (their originals do).
//! - The state table (`D_80800630_bsbbarge`) is the getter [`beak_barge_hook`]; its interrupt entry is
//!   `func_80099B94` ([`AttackServices::answer_interrupt`]).

use super::kazooie::hook_of;
use crate::actors::player::input::RumbleRequest;
use crate::actors::player::{
    AbilityId, PlayerAnimUpdateMode, PlayerFlagId, PlayerPhysicsMode, PlayerSlot, PlayerStateId,
    PlayersState, StateHook, StateScript, StepTimerId, TurnMode, YawUpdateMode,
};
use bt_assets::anim::AnimationSettings;
use bt_core::math::vec3::Vec3;
use bt_input::mapping::ControllerButton;
use bt_render::animation::controller::PlaybackType;

/// What the six attack states ask of other owners' code: one method per original callee (the
/// verification adapter answers each by a stub at the callee's address). A narrow trait of this
/// group (note 12); the player's own blocks are used directly.
pub trait AttackServices {
    /// `bakey_held`. Whether the button is down.
    fn button_held(&mut self, player: PlayerSlot, button: ControllerButton) -> bool;
    /// `func_800C6E38`. Whether an ability is learned.
    fn ability_learned(&mut self, ability: AbilityId) -> bool;
    /// `_bswalk_entrypoint_1`. Sets the target speed from the stick's zone (the pair's walk).
    fn apply_walk_speed(&mut self, player: PlayerSlot);
    /// `baphysics_reset_gravity`. The gravity back to the default.
    fn reset_gravity(&mut self, player: PlayerSlot);
    /// `baphysics_reset_terminal_velocity`. The terminal velocity back to the default.
    fn reset_terminal_velocity(&mut self, player: PlayerSlot);
    /// `_bashake_entrypoint_1`. A quiet impact shake of a strength and a duration.
    fn impact_shake_quiet(&mut self, player: PlayerSlot, strength: i32, duration: i32);
    /// `func_800A2EEC`. A step of a kind.
    fn step(&mut self, player: PlayerSlot, kind: i8);
    /// `_badust_entrypoint_10`. The rings of dust of a landing at a height.
    fn landing_rings(&mut self, player: PlayerSlot, height: f32);
    /// `func_8008DF8C`. Whether the player lands within `max_height`.
    fn about_to_land(&mut self, player: PlayerSlot, max_height: i32) -> bool;
    /// `func_8009DE38`. A sound on the voice source.
    fn play_voice(&mut self, player: PlayerSlot, sound: i32, pitch: f32);
    /// `_bamotor_entrypoint_0` to `_3`. Rumble on the player's controller.
    fn rumble(&mut self, player: PlayerSlot, request: RumbleRequest);
    /// `func_800954E8`. The fall's damage and kind so far.
    fn fall_damage(&mut self, player: PlayerSlot) -> (i32, i32);
    /// `bakey_pressed`. Whether the button went down in this frame.
    fn button_pressed(&mut self, player: PlayerSlot, button: ControllerButton) -> bool;
    /// `bs_getTypeOfJump`. The state a jump begins in.
    fn jump_state(&mut self, player: PlayerSlot) -> PlayerStateId;
    /// `func_8009FE58`. The footsteps' refresh on landing.
    fn refresh_footsteps(&mut self, player: PlayerSlot);
    /// `func_800A0CF4`. The face's expression.
    fn set_expression(&mut self, player: PlayerSlot, expression: i32);
    /// `_badust_entrypoint_12`. The dust's mode.
    fn set_dust_mode(&mut self, player: PlayerSlot, mode: i32);
    /// `func_8009E4AC`. Saves the hit spheres.
    fn save_hit_spheres(&mut self, player: PlayerSlot);
    /// `func_8009E474`. Restores the saved hit spheres.
    fn restore_hit_spheres(&mut self, player: PlayerSlot);
    /// `func_8009E55C`. A hit sphere's radius.
    fn set_hit_radius(&mut self, player: PlayerSlot, sphere: i32, radius: f32);
    /// `func_8009E5A4`. A hit sphere's bone.
    fn set_hit_bone(&mut self, player: PlayerSlot, sphere: i32, bone: i32);
    /// `func_8009E53C`. A hit sphere's height.
    fn set_hit_height(&mut self, player: PlayerSlot, sphere: i32, height: f32);
    /// `func_8009E4FC`. A hit sphere's orbit (pitch, angle, radius).
    fn set_hit_orbit(
        &mut self,
        player: PlayerSlot,
        sphere: i32,
        pitch: f32,
        angle: f32,
        radius: f32,
    );
    /// `func_8009E4E0` with no hook. A hit sphere without an anchor.
    fn clear_hit_anchor(&mut self, player: PlayerSlot, sphere: i32);
    /// `bs_getPreviousState`. The state before the current one.
    fn previous_state(&mut self, player: PlayerSlot) -> PlayerStateId;
    /// `func_8009557C`. The fall damage's mode.
    fn fall_mode(&mut self, player: PlayerSlot) -> i32;
    /// `func_80095588`. Sets the fall damage's mode.
    fn set_fall_mode(&mut self, player: PlayerSlot, mode: i32);
    /// `func_80096394`. The frame's whole move.
    fn displacement(&mut self, player: PlayerSlot) -> Vec3;
    /// `func_8009BD44`. The invulnerability's state byte.
    fn invulnerability_state(&mut self, player: PlayerSlot) -> u8;
    /// `func_8009BDAC`. Makes the player invulnerable for some seconds.
    fn make_invulnerable(&mut self, player: PlayerSlot, time: f32);
    /// `func_8009C128`. The player's position.
    fn position(&mut self, player: PlayerSlot) -> Vec3;
    /// `bakey_released`. Whether the button went up in this frame.
    fn button_released(&mut self, player: PlayerSlot, button: ControllerButton) -> bool;
    /// `func_800D9004`. The frame's time step.
    fn frame_delta(&mut self) -> f32;
    /// `EngineWorld::animation_settings`: a copy of the animation settings.
    fn animation_settings(&mut self) -> AnimationSettings;
    /// `func_8009FFD8`. The animation's, the yaw's, the turn's and the physics' mode.
    fn set_modes(
        &mut self,
        player: PlayerSlot,
        animation: PlayerAnimUpdateMode,
        yaw: YawUpdateMode,
        turn: TurnMode,
        physics: PlayerPhysicsMode,
    );
    /// `bs_setState`. Asks for a state; [`PlayerStateId::NONE`] stays.
    fn set_state(&mut self, player: PlayerSlot, state: PlayerStateId);
    /// `player_isStable`. Whether the player stands on a floor.
    fn is_stable(&mut self, player: PlayerSlot) -> bool;
    /// `player_inWater`. Whether the player is in water.
    fn in_water(&mut self, player: PlayerSlot) -> bool;
    /// `func_800C6DA0`. Uses an ability.
    fn use_ability(&mut self, ability: AbilityId);
    /// `func_8009D874`. The squawk of a state's start.
    fn play_squawk(&mut self, player: PlayerSlot);
    /// `func_8009DF18`. A sound on the voice source at a volume.
    fn play_voice_with_volume(&mut self, player: PlayerSlot, sound: i32, pitch: f32, volume: i32);
    /// `func_8009DF94`. A sound on the effect source at a volume.
    fn play_effect_with_volume(&mut self, player: PlayerSlot, sound: i32, pitch: f32, volume: i32);
    /// `func_8008EE88`. The player's hit on everything within a radius of the player.
    fn area_hit_at_player(&mut self, player: PlayerSlot, radius: f32);
    /// `func_80099B94`. The default answer of an interrupt.
    fn answer_interrupt(&mut self, player: PlayerSlot);
}

/// The bound of the beak barge's functions.
pub trait BeakBargeBounds: PlayersState + AttackServices {}

impl<W> BeakBargeBounds for W where W: PlayersState + AttackServices {}

/// The phase (+0x160).
fn barge_phase(scratch: &crate::actors::player::StateScratch) -> u32 {
    scratch.words[1]
}

/// The dash speed (+0x16C).
fn dash_speed(scratch: &crate::actors::player::StateScratch) -> f32 {
    scratch.floats[0]
}

/// The player released the button (flag 0x0A): the dash is the shorter one.
const BUTTON_RELEASED: PlayerFlagId = PlayerFlagId(0x0A);
/// The charge's sound was played (flag 0x0B).
const CHARGE_SOUND_PLAYED: PlayerFlagId = PlayerFlagId(0x0B);
/// The dash is the long one (flag 0x0C).
const LONG_DASH: PlayerFlagId = PlayerFlagId(0x0C);
/// The attack hits (flag 0x20).
const ATTACK_ACTIVE: PlayerFlagId = PlayerFlagId(0x20);
/// The dash's timer (step timer 1) and the slow-down's (step timer 0).
const WAIT_TIMER: StepTimerId = StepTimerId(1);
const SLOW_TIMER: StepTimerId = StepTimerId(0);
/// The ability the barge uses up.
const BARGE_ABILITY: AbilityId = AbilityId(0x41);
/// The animation of the barge (`ASSET_1C_ANIM_BSBBARGE`).
const BARGE_ANIMATION: i16 = 0x1C;
/// The fall's state (row 0x2F), the landing's (0x20) and the water's (0x4C).
const FALL_STATE: PlayerStateId = PlayerStateId(0x2F);
const LANDING_STATE: PlayerStateId = PlayerStateId(0x20);
const WATER_STATE: PlayerStateId = PlayerStateId(0x4C);

/// Sets the phase (`bsbbarge_setSubstate`): 2 chooses the dash's speed by the button, 3 starts the
/// dash, 4 the slow-down and 5 the recovery; the phase is stored last.
#[doc(alias = "bsbbarge_setSubstate")]
pub fn set_barge_phase<W: BeakBargeBounds>(world: &mut W, player: PlayerSlot, phase: u32) {
    match phase {
        2 => {
            let this = world.player_mut(player);
            if this.flags.is_clear(BUTTON_RELEASED) {
                this.flags.set(LONG_DASH);
                this.scratch.floats[0] = 850.0;
            } else {
                this.scratch.floats[0] = 500.0;
            }
            this.step_timers.set(WAIT_TIMER, 0.01);
        }
        3 => {
            let this = world.player_mut(player);
            this.turn_control.set_mode(TurnMode(1));
            this.animation.set_end_and_duration(0.565, 1.0);
            let speed = dash_speed(&this.scratch);
            this.physics.set_target_speed(speed);
            let ideal = this.yaw.ideal();
            let target = this.physics.target_speed();
            this.physics.set_horizontal_velocity(ideal, target);
            world.play_voice_with_volume(player, 0x3FF, 0.558, 0x55F0);
            world.set_dust_mode(player, 2);
            world.player_mut(player).flags.set(ATTACK_ACTIVE);
        }
        4 => {
            let this = world.player_mut(player);
            this.animation.set_end_and_duration(0.6, 2.0);
            this.step_timers.set(SLOW_TIMER, 0.1);
        }
        5 => {
            world
                .player_mut(player)
                .animation
                .set_end_and_duration(1.0, 1.5);
            world.set_dust_mode(player, 1);
        }
        _ => {}
    }
    world.player_mut(player).scratch.words[1] = phase;
}

/// The barge's exit hook (`bsbbarge_end`): the hit spheres back, the ability used, the plain face,
/// the attack off and the dust of the walk.
#[doc(alias = "bsbbarge_end")]
pub fn beak_barge_exit<W: BeakBargeBounds>(world: &mut W, player: PlayerSlot) {
    world.restore_hit_spheres(player);
    world.use_ability(BARGE_ABILITY);
    world.set_expression(player, 0);
    world.player_mut(player).flags.clear(ATTACK_ACTIVE);
    world.set_dust_mode(player, 1);
}

/// The barge's enter hook (`bsbbarge_init`): the charging animation, the modes, a slowed walk, the
/// flags cleared and the beak's hit sphere; phase 1.
#[doc(alias = "bsbbarge_init")]
pub fn beak_barge_enter<W: BeakBargeBounds>(world: &mut W, player: PlayerSlot) {
    let settings = world.animation_settings();
    let controller = world.player_mut(player).animation.controller_mut();
    controller.reset(&settings);
    controller.set_smooth_transition(false);
    controller.set_animation_index(BARGE_ANIMATION);
    controller.set_duration(1.0);
    controller.set_subrange(0.0, 0.375);
    controller.set_playback_type(PlaybackType::Once);
    controller.start();
    world.set_modes(
        player,
        PlayerAnimUpdateMode::NORMAL,
        YawUpdateMode(3),
        TurnMode(3),
        PlayerPhysicsMode(14),
    );
    let this = world.player_mut(player);
    this.yaw.set_bounded_speed(300.0, 6.5);
    let ideal = this.yaw.ideal();
    this.physics.set_target_yaw(ideal);
    let slowed = this.physics.target_speed() * 0.3;
    this.physics.set_target_speed(slowed);
    let ideal = this.yaw.ideal();
    let target = this.physics.target_speed();
    this.physics.set_horizontal_velocity(ideal, target);
    world.set_expression(player, 1);
    let this = world.player_mut(player);
    this.flags.clear(ATTACK_ACTIVE);
    this.flags.clear(BUTTON_RELEASED);
    this.flags.clear(CHARGE_SOUND_PLAYED);
    this.flags.clear(LONG_DASH);
    world.save_hit_spheres(player);
    world.set_hit_bone(player, 2, 3);
    world.set_hit_radius(player, 2, 40.0);
    world.player_mut(player).scratch.words[1] = 0;
    set_barge_phase(world, player, 1);
}

/// The barge's update hook (`bsbbarge_update`): the charge, the wait, the dash, the slow-down and
/// the recovery, then the hit while the attack is on and the water.
#[doc(alias = "bsbbarge_update")]
pub fn beak_barge_update<W: BeakBargeBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    if world.button_released(player, ControllerButton::B) {
        world.player_mut(player).flags.set(BUTTON_RELEASED);
    }
    match barge_phase(&world.player(player).scratch) {
        1 => {
            if world.player(player).animation.is_at(0.1392) {
                world.play_squawk(player);
            }
            if world.player(player).animation.is_stopped() {
                set_barge_phase(world, player, 2);
            }
        }
        2 => {
            let delta = world.frame_delta();
            let this = world.player_mut(player);
            this.step_timers.count_down(WAIT_TIMER, delta);
            if this.flags.is_clear(CHARGE_SOUND_PLAYED)
                && this.step_timers.is_below(WAIT_TIMER, 0.1)
            {
                let long = !this.flags.is_clear(LONG_DASH);
                let sound = if long { 0x4400 } else { 0x442D };
                world.play_effect_with_volume(player, sound, 1.0, 0x7530);
                world.player_mut(player).flags.set(CHARGE_SOUND_PLAYED);
            }
            if world.player(player).step_timers.is_zero(WAIT_TIMER) {
                set_barge_phase(world, player, 3);
            }
        }
        3 => {
            let this = world.player_mut(player);
            let speed = dash_speed(&this.scratch);
            this.physics.set_target_speed(speed);
            if this.animation.is_stopped() {
                set_barge_phase(world, player, 4);
            }
        }
        4 => {
            let delta = world.frame_delta();
            let this = world.player_mut(player);
            this.step_timers.count_down(SLOW_TIMER, delta);
            if this.flags.is_clear(LONG_DASH) || this.step_timers.is_zero(SLOW_TIMER) {
                this.scratch.floats[0] -= 80.0;
            }
            let speed = dash_speed(&this.scratch);
            this.physics.set_target_speed(speed);
            if speed < 200.0 {
                set_barge_phase(world, player, 5);
            }
        }
        5 => {
            if !world.is_stable(player) {
                next = FALL_STATE;
            }
            let this = world.player_mut(player);
            if this.animation.is_at(0.7) {
                this.scratch.floats[0] = 0.0;
                this.flags.clear(ATTACK_ACTIVE);
            }
            let speed = dash_speed(&this.scratch);
            this.physics.set_target_speed(speed);
            if this.animation.is_at(0.9193) {
                next = LANDING_STATE;
            }
        }
        _ => {}
    }
    if !world.player(player).flags.is_clear(ATTACK_ACTIVE) {
        world.area_hit_at_player(player, 50.0);
    }
    if world.in_water(player) {
        next = WATER_STATE;
    }
    world.set_state(player, next);
}

/// The barge's state table (`D_80800630_bsbbarge`, `bsbbarge_entrypoint_0`): the interrupt entry is
/// the default answer.
#[doc(alias = "bsbbarge_entrypoint_0")]
#[must_use]
pub fn beak_barge_hook<W: BeakBargeBounds>(script: StateScript) -> StateHook<W> {
    hook_of(
        script,
        beak_barge_exit::<W>,
        beak_barge_enter::<W>,
        beak_barge_update::<W>,
        <W as AttackServices>::answer_interrupt,
    )
}

/// A world for the unit tests of the six attack states: a roster with one player, a log of every
/// service call and scripted answers.
#[cfg(test)]
pub(crate) mod probe {
    use super::*;
    use crate::actors::framework::world::SoundScriptRef;
    use crate::actors::player::appearance::backpack::BackpackState;
    use crate::actors::player::states::bill_drill::{
        BillDrillServices, BillDrillTables, BillDrillTablesWorld,
    };
    use crate::actors::player::states::breegull_bash::BashServices;
    use crate::actors::player::{Player, Players};
    use bt_audio::sfx::SourceId;
    use bt_render::animation::controller::AnimationController;
    use bt_render::animation::pose_cache::PoseCache;
    use bt_render::animation::{AnimationEvaluator, PoseBuffers, PoseHandle};
    use bt_render::lighting::light_list::LightId;
    use bt_render::particles::manager::EmitterId;
    use std::collections::BTreeMap;

    /// The only player of a probe.
    pub(crate) const SLOT: PlayerSlot = PlayerSlot(0);

    #[derive(Default)]
    pub(crate) struct AttackProbe {
        pub(crate) players: Players<AttackProbe>,
        /// Every service call, in order, with its arguments.
        pub(crate) log: Vec<String>,
        /// The buttons that answer yes: `(query, button)`.
        pub(crate) buttons: Vec<(&'static str, ControllerButton)>,
        /// The abilities that are learned.
        pub(crate) learned: Vec<i32>,
        ints: BTreeMap<&'static str, i64>,
        floats: BTreeMap<&'static str, f32>,
        vectors: BTreeMap<&'static str, Vec3>,
    }

    impl AttackProbe {
        /// A probe whose player has a controller.
        pub(crate) fn new() -> Self {
            let mut probe = AttackProbe::default();
            let mut player = Player::new(SLOT);
            player.animation.controller = Some(AnimationController::new(
                &mut PoseCache::new(),
                &AnimationSettings::new(0),
            ));
            probe.players.slots[SLOT.index()] = Some(Box::new(player));
            probe
        }

        pub(crate) fn set(&mut self, key: &'static str, value: i64) {
            self.ints.insert(key, value);
        }

        pub(crate) fn set_float(&mut self, key: &'static str, value: f32) {
            self.floats.insert(key, value);
        }

        pub(crate) fn set_vector(&mut self, key: &'static str, value: Vec3) {
            self.vectors.insert(key, value);
        }

        fn int(&self, key: &'static str) -> i64 {
            self.ints.get(key).copied().unwrap_or(0)
        }

        fn float(&self, key: &'static str) -> f32 {
            self.floats.get(key).copied().unwrap_or(0.0)
        }

        fn vector(&self, key: &'static str) -> Vec3 {
            self.vectors
                .get(key)
                .copied()
                .unwrap_or_else(|| Vec3::new(0.0, 0.0, 0.0))
        }

        fn log(&mut self, text: String) {
            self.log.push(text);
        }

        /// The logged calls whose text starts with `name`.
        pub(crate) fn calls(&self, name: &str) -> Vec<&str> {
            self.log
                .iter()
                .filter(|line| line.starts_with(name))
                .map(String::as_str)
                .collect()
        }

        /// The player.
        pub(crate) fn me(&mut self) -> &mut Player<AttackProbe> {
            self.player_mut(SLOT)
        }
    }

    impl PoseBuffers for AttackProbe {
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

    impl AnimationEvaluator for AttackProbe {
        type Asset = ();
        fn animation_asset(&mut self, _: i16) -> Self::Asset {
            unreachable!()
        }
        fn evaluate_animation(&mut self, _: Self::Asset, _: f32, _: bool, _: Self::Buffer) {
            unreachable!()
        }
    }

    impl PlayersState for AttackProbe {
        fn players(&self) -> &Players<Self> {
            &self.players
        }
        fn players_mut(&mut self) -> &mut Players<Self> {
            &mut self.players
        }
    }

    impl BillDrillTablesWorld for AttackProbe {
        fn bill_drill_tables(&self) -> &BillDrillTables {
            &TABLES
        }
    }

    /// The drill's tables as the probe has them.
    static TABLES: BillDrillTables = BillDrillTables {
        light_colors: [[1, 2, 3], [4, 5, 6]],
        dust_script: [0; 36],
        spin_sound: SoundScriptRef(1),
        spin_sound_dragon: SoundScriptRef(2),
        impact_sound: SoundScriptRef(3),
    };

    impl AttackServices for AttackProbe {
        fn button_held(&mut self, _player: PlayerSlot, button: ControllerButton) -> bool {
            self.log(format!("button_held{:?}", (button,)));
            self.buttons.contains(&("button_held", button))
        }
        fn ability_learned(&mut self, ability: AbilityId) -> bool {
            self.log(format!("ability_learned{:?}", (ability,)));
            self.learned.contains(&ability.0)
        }
        fn apply_walk_speed(&mut self, _player: PlayerSlot) {
            self.log("apply_walk_speed".to_string());
        }
        fn reset_gravity(&mut self, _player: PlayerSlot) {
            self.log("reset_gravity".to_string());
        }
        fn reset_terminal_velocity(&mut self, _player: PlayerSlot) {
            self.log("reset_terminal_velocity".to_string());
        }
        fn impact_shake_quiet(&mut self, _player: PlayerSlot, strength: i32, duration: i32) {
            self.log(format!("impact_shake_quiet{:?}", (strength, duration,)));
        }
        fn step(&mut self, _player: PlayerSlot, kind: i8) {
            self.log(format!("step{:?}", (kind,)));
        }
        fn landing_rings(&mut self, _player: PlayerSlot, height: f32) {
            self.log(format!("landing_rings{:?}", (height,)));
        }
        fn about_to_land(&mut self, _player: PlayerSlot, max_height: i32) -> bool {
            self.log(format!("about_to_land{:?}", (max_height,)));
            i64::from(max_height) >= self.int("about_to_land")
        }
        fn play_voice(&mut self, _player: PlayerSlot, sound: i32, pitch: f32) {
            self.log(format!("play_voice{:?}", (sound, pitch,)));
        }
        fn rumble(&mut self, _player: PlayerSlot, request: RumbleRequest) {
            self.log(format!("rumble{:?}", (request,)));
        }
        fn fall_damage(&mut self, _player: PlayerSlot) -> (i32, i32) {
            self.log("fall_damage".to_string());
            (
                self.int("fall_damage") as i32,
                self.int("fall_damage_kind") as i32,
            )
        }
        fn button_pressed(&mut self, _player: PlayerSlot, button: ControllerButton) -> bool {
            self.log(format!("button_pressed{:?}", (button,)));
            self.buttons.contains(&("button_pressed", button))
        }
        fn jump_state(&mut self, _player: PlayerSlot) -> PlayerStateId {
            self.log("jump_state".to_string());
            PlayerStateId(self.int("jump_state") as i32)
        }
        fn refresh_footsteps(&mut self, _player: PlayerSlot) {
            self.log("refresh_footsteps".to_string());
        }
        fn set_expression(&mut self, _player: PlayerSlot, expression: i32) {
            self.log(format!("set_expression{:?}", (expression,)));
        }
        fn set_dust_mode(&mut self, _player: PlayerSlot, mode: i32) {
            self.log(format!("set_dust_mode{:?}", (mode,)));
        }
        fn save_hit_spheres(&mut self, _player: PlayerSlot) {
            self.log("save_hit_spheres".to_string());
        }
        fn restore_hit_spheres(&mut self, _player: PlayerSlot) {
            self.log("restore_hit_spheres".to_string());
        }
        fn set_hit_radius(&mut self, _player: PlayerSlot, sphere: i32, radius: f32) {
            self.log(format!("set_hit_radius{:?}", (sphere, radius,)));
        }
        fn set_hit_bone(&mut self, _player: PlayerSlot, sphere: i32, bone: i32) {
            self.log(format!("set_hit_bone{:?}", (sphere, bone,)));
        }
        fn set_hit_height(&mut self, _player: PlayerSlot, sphere: i32, height: f32) {
            self.log(format!("set_hit_height{:?}", (sphere, height,)));
        }
        fn set_hit_orbit(
            &mut self,
            _player: PlayerSlot,
            sphere: i32,
            pitch: f32,
            angle: f32,
            radius: f32,
        ) {
            self.log(format!(
                "set_hit_orbit{:?}",
                (sphere, pitch, angle, radius,)
            ));
        }
        fn clear_hit_anchor(&mut self, _player: PlayerSlot, sphere: i32) {
            self.log(format!("clear_hit_anchor{:?}", (sphere,)));
        }
        fn previous_state(&mut self, _player: PlayerSlot) -> PlayerStateId {
            self.log("previous_state".to_string());
            PlayerStateId(self.int("previous_state") as i32)
        }
        fn fall_mode(&mut self, _player: PlayerSlot) -> i32 {
            self.log("fall_mode".to_string());
            self.int("fall_mode") as i32
        }
        fn set_fall_mode(&mut self, _player: PlayerSlot, mode: i32) {
            self.log(format!("set_fall_mode{:?}", (mode,)));
        }
        fn displacement(&mut self, _player: PlayerSlot) -> Vec3 {
            self.log("displacement".to_string());
            self.vector("displacement")
        }
        fn invulnerability_state(&mut self, _player: PlayerSlot) -> u8 {
            self.log("invulnerability_state".to_string());
            self.int("invulnerability_state") as u8
        }
        fn make_invulnerable(&mut self, _player: PlayerSlot, time: f32) {
            self.log(format!("make_invulnerable{:?}", (time,)));
        }
        fn position(&mut self, _player: PlayerSlot) -> Vec3 {
            self.log("position".to_string());
            self.vector("position")
        }
        fn button_released(&mut self, _player: PlayerSlot, button: ControllerButton) -> bool {
            self.log(format!("button_released{:?}", (button,)));
            self.buttons.contains(&("button_released", button))
        }
        fn frame_delta(&mut self) -> f32 {
            self.float("frame_delta")
        }
        fn animation_settings(&mut self) -> AnimationSettings {
            AnimationSettings::new(0)
        }
        fn set_modes(
            &mut self,
            _player: PlayerSlot,
            animation: PlayerAnimUpdateMode,
            yaw: YawUpdateMode,
            turn: TurnMode,
            physics: PlayerPhysicsMode,
        ) {
            self.log(format!("set_modes{:?}", (animation, yaw, turn, physics,)));
        }
        fn set_state(&mut self, _player: PlayerSlot, state: PlayerStateId) {
            self.log(format!("set_state{:?}", (state,)));
        }
        fn is_stable(&mut self, _player: PlayerSlot) -> bool {
            self.log("is_stable".to_string());
            self.int("is_stable") != 0
        }
        fn in_water(&mut self, _player: PlayerSlot) -> bool {
            self.log("in_water".to_string());
            self.int("in_water") != 0
        }
        fn use_ability(&mut self, ability: AbilityId) {
            self.log(format!("use_ability{:?}", (ability,)));
        }
        fn play_squawk(&mut self, _player: PlayerSlot) {
            self.log("play_squawk".to_string());
        }
        fn play_voice_with_volume(
            &mut self,
            _player: PlayerSlot,
            sound: i32,
            pitch: f32,
            volume: i32,
        ) {
            self.log(format!(
                "play_voice_with_volume{:?}",
                (sound, pitch, volume,)
            ));
        }
        fn play_effect_with_volume(
            &mut self,
            _player: PlayerSlot,
            sound: i32,
            pitch: f32,
            volume: i32,
        ) {
            self.log(format!(
                "play_effect_with_volume{:?}",
                (sound, pitch, volume,)
            ));
        }
        fn area_hit_at_player(&mut self, _player: PlayerSlot, radius: f32) {
            self.log(format!("area_hit_at_player{:?}", (radius,)));
        }
        fn answer_interrupt(&mut self, _player: PlayerSlot) {
            self.log("answer_interrupt".to_string());
        }
    }

    impl BillDrillServices for AttackProbe {
        fn map_light_state(&mut self) -> i32 {
            self.log("map_light_state".to_string());
            self.int("map_light_state") as i32
        }
        fn allocate_light(&mut self) -> LightId {
            self.log("allocate_light".to_string());
            LightId(self.int("allocate_light") as i32)
        }
        fn set_light_radii(&mut self, light: LightId, inner: f32, outer: f32) {
            self.log(format!("set_light_radii{:?}", (light, inner, outer,)));
        }
        fn set_light_flags(&mut self, light: LightId, flags: i32) {
            self.log(format!("set_light_flags{:?}", (light, flags,)));
        }
        fn set_light_position(&mut self, light: LightId, position: &Vec3) {
            self.log(format!("set_light_position{:?}", (light, position,)));
        }
        fn set_light_color(&mut self, light: LightId, color: &[u32; 3]) {
            self.log(format!("set_light_color{:?}", (light, color,)));
        }
        fn frame_masked(&mut self, mask: i32) -> i32 {
            self.log(format!("frame_masked{:?}", (mask,)));
            self.int("frame_masked") as i32
        }
        fn fade_out_light(&mut self, light: LightId, duration: f32, flags: i32) -> i32 {
            self.log(format!("fade_out_light{:?}", (light, duration, flags,)));
            self.int("fade_out_light") as i32
        }
        fn next_unit(&mut self) -> f32 {
            self.log("next_unit".to_string());
            self.float("next_unit")
        }
        fn slot_emitter(&mut self, slot: i32) -> EmitterId {
            self.log(format!("slot_emitter{:?}", (slot,)));
            EmitterId(self.int("slot_emitter") as u32)
        }
        fn run_particle_script(
            &mut self,
            emitter: EmitterId,
            point: &Vec3,
            scale: f32,
            script: &[i16],
        ) -> EmitterId {
            self.log(format!(
                "run_particle_script{:?}",
                (emitter, point, scale, script,)
            ));
            EmitterId(self.int("run_particle_script") as u32)
        }
        fn set_start_size_range(&mut self, emitter: EmitterId, min: f32, max: f32) {
            self.log(format!("set_start_size_range{:?}", (emitter, min, max,)));
        }
        fn set_end_size_range(&mut self, emitter: EmitterId, min: f32, max: f32) {
            self.log(format!("set_end_size_range{:?}", (emitter, min, max,)));
        }
        fn spawn_particles(&mut self, emitter: EmitterId, count: i32) {
            self.log(format!("spawn_particles{:?}", (emitter, count,)));
        }
        fn spawn_smoke_puff(&mut self, point: &Vec3) -> EmitterId {
            self.log(format!("spawn_smoke_puff{:?}", (point,)));
            EmitterId(self.int("spawn_smoke_puff") as u32)
        }
        fn start_source(
            &mut self,
            _player: PlayerSlot,
            source: Option<SourceId>,
            script: SoundScriptRef,
        ) -> SourceId {
            self.log(format!("start_source{:?}", (source, script,)));
            SourceId(self.int("start_source") as u8)
        }
        fn is_dragon_kazooie(&mut self) -> bool {
            self.log("is_dragon_kazooie".to_string());
            self.int("is_dragon_kazooie") != 0
        }
        fn set_neck_stretch(&mut self, _player: PlayerSlot, factor: f32) {
            self.log(format!("set_neck_stretch{:?}", (factor,)));
        }
        fn pivot_height(&mut self, _player: PlayerSlot) -> f32 {
            self.log("pivot_height".to_string());
            self.float("pivot_height")
        }
        fn set_pivot_height(&mut self, _player: PlayerSlot, height: f32) {
            self.log(format!("set_pivot_height{:?}", (height,)));
        }
        fn set_drawn_yaw(&mut self, _player: PlayerSlot, yaw: f32) {
            self.log(format!("set_drawn_yaw{:?}", (yaw,)));
        }
        fn set_model_facing(&mut self, _player: PlayerSlot, facing: i32) {
            self.log(format!("set_model_facing{:?}", (facing,)));
        }
        fn set_pending(&mut self, _player: PlayerSlot, displacement: &Vec3) {
            self.log(format!("set_pending{:?}", (displacement,)));
        }
        fn height_above_floor(&mut self, _player: PlayerSlot) -> f32 {
            self.log("height_above_floor".to_string());
            self.float("height_above_floor")
        }
    }

    impl BashServices for AttackProbe {
        fn backpack_point(&mut self, _player: PlayerSlot, point: i16) -> Vec3 {
            self.log(format!("backpack_point{:?}", (point,)));
            self.vector("backpack_point")
        }
        fn backpack_state(&mut self, _player: PlayerSlot) -> BackpackState {
            self.log("backpack_state".to_string());
            BackpackState(self.int("backpack_state") as i32)
        }
        fn set_backpack_anchor(&mut self, _player: PlayerSlot, sphere: i32) {
            self.log(format!("set_backpack_anchor{:?}", (sphere,)));
        }
        fn set_backpack_state(&mut self, _player: PlayerSlot, state: BackpackState) {
            self.log(format!("set_backpack_state{:?}", (state,)));
        }
        fn spawn_puff(
            &mut self,
            _player: PlayerSlot,
            position: &Vec3,
            velocity: &Vec3,
            start_size: f32,
            end_size: f32,
            lifetime: f32,
        ) {
            self.log(format!(
                "spawn_puff{:?}",
                (position, velocity, start_size, end_size, lifetime,)
            ));
        }
        fn impact_shake(&mut self, _player: PlayerSlot, strength: i32, duration: i32) {
            self.log(format!("impact_shake{:?}", (strength, duration,)));
        }
        fn play_effect_random(
            &mut self,
            _player: PlayerSlot,
            sound: i32,
            pitch_min: f32,
            pitch_max: f32,
            volume_min: i32,
            volume_max: i32,
        ) {
            self.log(format!(
                "play_effect_random{:?}",
                (sound, pitch_min, pitch_max, volume_min, volume_max,)
            ));
        }
        fn play_sound(&mut self, _player: PlayerSlot, sound: i32, pitch: f32, volume: i32) {
            self.log(format!("play_sound{:?}", (sound, pitch, volume,)));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::probe::{AttackProbe, SLOT};
    use super::*;

    fn in_phase(phase: u32) -> AttackProbe {
        let mut probe = AttackProbe::new();
        probe.me().scratch.words[1] = phase;
        probe
    }

    fn state_asked(probe: &AttackProbe) -> Vec<String> {
        probe
            .calls("set_state")
            .iter()
            .map(|line| line.to_string())
            .collect()
    }

    fn asked(state: PlayerStateId) -> Vec<String> {
        vec![format!("set_state{:?}", (state,))]
    }

    #[test]
    fn the_recovery_falls_when_the_player_is_not_on_a_floor() {
        let mut probe = in_phase(5);
        beak_barge_update(&mut probe, SLOT);
        assert_eq!(state_asked(&probe), asked(FALL_STATE));
    }

    #[test]
    fn the_recovery_stays_on_a_floor() {
        let mut probe = in_phase(5);
        probe.set("is_stable", 1);
        beak_barge_update(&mut probe, SLOT);
        assert_eq!(state_asked(&probe), asked(PlayerStateId::NONE));
    }

    #[test]
    fn the_water_wins_over_the_fall() {
        let mut probe = in_phase(5);
        probe.set("in_water", 1);
        beak_barge_update(&mut probe, SLOT);
        assert_eq!(state_asked(&probe), asked(WATER_STATE));
    }

    #[test]
    fn the_slow_down_takes_80_off_the_short_dash_each_frame_and_ends_below_200() {
        let mut probe = in_phase(4);
        probe.me().scratch.floats[0] = 270.0;
        probe.me().step_timers.set(SLOW_TIMER, 1.0);
        beak_barge_update(&mut probe, SLOT);
        assert_eq!(probe.me().scratch.floats[0], 190.0);
        assert_eq!(probe.me().physics.target_speed(), 190.0);
        assert_eq!(barge_phase(&probe.me().scratch), 5);
        assert_eq!(
            probe.calls("set_dust_mode"),
            [format!("set_dust_mode{:?}", (1,))]
        );
    }

    #[test]
    fn the_long_dash_slows_down_only_when_the_timer_ran_out() {
        let mut probe = in_phase(4);
        probe.me().flags.set(LONG_DASH);
        probe.me().scratch.floats[0] = 500.0;
        probe.me().step_timers.set(SLOW_TIMER, 1.0);
        beak_barge_update(&mut probe, SLOT);
        assert_eq!(probe.me().scratch.floats[0], 500.0);
        assert_eq!(barge_phase(&probe.me().scratch), 4);
        probe.me().step_timers.set(SLOW_TIMER, 0.0);
        beak_barge_update(&mut probe, SLOT);
        assert_eq!(probe.me().scratch.floats[0], 420.0);
    }

    #[test]
    fn the_charge_picks_the_long_dash_unless_the_button_went_up() {
        let mut probe = in_phase(1);
        set_barge_phase(&mut probe, SLOT, 2);
        assert!(!probe.me().flags.is_clear(LONG_DASH));
        assert_eq!(probe.me().scratch.floats[0], 850.0);
        let mut probe = in_phase(1);
        probe.me().flags.set(BUTTON_RELEASED);
        set_barge_phase(&mut probe, SLOT, 2);
        assert!(probe.me().flags.is_clear(LONG_DASH));
        assert_eq!(probe.me().scratch.floats[0], 500.0);
        assert_eq!(barge_phase(&probe.me().scratch), 2);
    }

    #[test]
    fn the_charge_sound_follows_the_dash_and_plays_once() {
        for (long, sound) in [(true, 0x4400), (false, 0x442D)] {
            let mut probe = in_phase(2);
            probe.me().step_timers.set(WAIT_TIMER, 0.05);
            if long {
                probe.me().flags.set(LONG_DASH);
            }
            beak_barge_update(&mut probe, SLOT);
            beak_barge_update(&mut probe, SLOT);
            assert_eq!(
                probe.calls("play_effect_with_volume"),
                [format!(
                    "play_effect_with_volume{:?}",
                    (sound, 1.0_f32, 0x7530)
                )]
            );
            assert!(!probe.me().flags.is_clear(CHARGE_SOUND_PLAYED));
        }
    }

    #[test]
    fn the_hit_is_asked_for_only_while_the_attack_is_on() {
        let mut probe = in_phase(0);
        beak_barge_update(&mut probe, SLOT);
        assert!(probe.calls("area_hit_at_player").is_empty());
        probe.me().flags.set(ATTACK_ACTIVE);
        beak_barge_update(&mut probe, SLOT);
        assert_eq!(
            probe.calls("area_hit_at_player"),
            [format!("area_hit_at_player{:?}", (50.0_f32,))]
        );
    }

    #[test]
    fn the_released_button_is_remembered_in_the_flag() {
        let mut probe = in_phase(0);
        probe.buttons.push(("button_released", ControllerButton::B));
        beak_barge_update(&mut probe, SLOT);
        assert!(!probe.me().flags.is_clear(BUTTON_RELEASED));
        let mut probe = in_phase(0);
        probe.buttons.push(("button_released", ControllerButton::A));
        beak_barge_update(&mut probe, SLOT);
        assert!(probe.me().flags.is_clear(BUTTON_RELEASED));
    }

    #[test]
    fn the_hook_hands_out_the_four_functions_of_the_state() {
        type P = AttackProbe;
        let is = |script: StateScript, expected: StateHook<P>| {
            std::ptr::fn_addr_eq(beak_barge_hook::<P>(script), expected)
        };
        assert!(is(StateScript::Exit, beak_barge_exit::<P>));
        assert!(is(StateScript::Enter, beak_barge_enter::<P>));
        assert!(is(StateScript::Update, beak_barge_update::<P>));
        assert!(is(
            StateScript::Interrupt,
            <P as AttackServices>::answer_interrupt
        ));
    }
}
