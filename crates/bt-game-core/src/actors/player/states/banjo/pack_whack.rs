//! `actors::player::states::banjo::pack_whack` (TU `bs/ban/packwhack.c`, overlay `bsbanpackwhack`): Banjo's
//! pack whack (state 0xE4), the swing of the backpack with an attack sphere, the impact particles and the
//! sounds.
//!
//! Equivalence decisions:
//! - The animation marks are `f32` literals; the original passes their bit patterns through functions without
//!   a prototype, which the callee reads as the floats.
//! - The scratch float 0 (+0x16C) is the swing's speed and counts down; float 1 (+0x170) is the flag "the
//!   hit sphere is still to be set" (0 or 1).
//! - The impact particles' record (`D_808004D0_bsbanpackwhack`, ROM data) is read through
//!   [`PackWhackTablesWorld`]; the emitter turns by the player's yaw, truncated as the original's `(s16)` cast
//!   does (a yaw the conversion cannot take stops the game, as the console does).
//! - The state table (`D_8080050C_bsbanpackwhack`) is the getter [`pack_whack_hook`]; its interrupt entry is
//!   `func_80099B94` ([`StateAnswers::answer_interrupt`]).

use super::super::beak_barge::BeakBargeBounds;
use super::super::breegull_bash::BashServices;
use super::super::kazooie::hook_of;
use crate::actors::player::appearance::backpack::BackpackState;
use crate::actors::player::states::answers::StateAnswers;
#[cfg(doc)]
use crate::actors::player::states::beak_barge::AttackServices;
use crate::actors::player::{
    PlayerAnimUpdateMode, PlayerFlagId, PlayerPhysicsMode, PlayerSlot, PlayerStateId, StateHook,
    StateScript, TurnMode, YawUpdateMode,
};
use bt_core::math::float::truncate_to_i32;
use bt_core::math::scalar::max_f32;
use bt_core::math::vec3::Vec3;
use bt_core::time::countdown_step;
use bt_input::mapping::ControllerButton;
use bt_render::particles::manager::EmitterId;

/// The ROM data of the pack whack's overlay (initialised data of `bs/ban/packwhack.c`).
#[derive(Clone, Debug, PartialEq)]
pub struct PackWhackTables {
    /// `D_808004D0_bsbanpackwhack`: the impact's particle script (15 words, read as halfwords).
    pub impact_script: [i16; 30],
}

/// The world's pack whack tables.
pub trait PackWhackTablesWorld {
    /// The tables read from the overlay's data.
    fn pack_whack_tables(&self) -> &PackWhackTables;
}

/// What the pack whack asks of other owners' code besides [`AttackServices`] and [`BashServices`]: one method
/// per callee.
pub trait PackWhackServices {
    /// `_babackpack_entrypoint_6`. The backpack's anchor point (the model's point 4).
    fn backpack_anchor(&mut self, player: PlayerSlot) -> Vec3;
    /// `func_800B5BE4`. The emitter of a move group's slot.
    fn slot_emitter(&mut self, slot: i32) -> EmitterId;
    /// `func_800BA77C`. Sets the rotation of a new particle.
    fn set_initial_rotation(&mut self, emitter: EmitterId, x: i16, y: i16, z: i16);
    /// `func_800BABB8`. Runs a particle script at a point; the emitter.
    fn run_particle_script(
        &mut self,
        emitter: EmitterId,
        point: &Vec3,
        scale: f32,
        script: &[i16],
    ) -> EmitterId;
    /// `func_800BA22C`. Spawns particles of the emitter.
    fn spawn_particles(&mut self, emitter: EmitterId, count: i32);
    /// `func_800A0CD0`. Shows (1) or hides (0) the backpack's model.
    fn show_pack(&mut self, player: PlayerSlot, shown: i32);
}

/// The bound of the pack whack's functions.
pub trait PackWhackBounds:
    BeakBargeBounds + BashServices + PackWhackServices + PackWhackTablesWorld
{
}

impl<W> PackWhackBounds for W where
    W: BeakBargeBounds + BashServices + PackWhackServices + PackWhackTablesWorld
{
}

/// The flags "the swing" (0x28) and 5 (the original's `BA_FLAG_5_HAS_PECKED`).
const SWING_FLAG: PlayerFlagId = PlayerFlagId(0x28);
const PECKED_FLAG: PlayerFlagId = PlayerFlagId(5);
/// The hit sphere the swing uses, its radius and its bone.
const WHACK_SPHERE: i32 = 2;
const WHACK_RADIUS: f32 = 50.0;
const WHACK_BONE: i32 = 4;
/// The slot of the particles' emitter.
const EMITTER_SLOT: i32 = 10;
/// The state after the end (row 1), the water's (0x4C).
const STAND_STATE: PlayerStateId = PlayerStateId(1);
const WATER_STATE: PlayerStateId = PlayerStateId(0x4C);

/// Runs the impact's particle script at a point, the emitter turned by a yaw
/// (`func_80800000_bsbanpackwhack`).
///
/// # Panics
///
/// If the yaw is NaN or beyond the `i32` range (the console stops at that conversion).
#[doc(alias = "func_80800000_bsbanpackwhack")]
pub fn whack_emitter<W: PackWhackBounds>(world: &mut W, at: &Vec3, yaw: f32) -> EmitterId {
    let emitter = world.slot_emitter(EMITTER_SLOT);
    world.set_initial_rotation(emitter, 0, truncate_to_i32(yaw) as i16, 0);
    let script = world.pack_whack_tables().impact_script;
    world.run_particle_script(emitter, at, 1.0, &script)
}

/// One particle of the impact at a point, turned by the player's yaw (`func_80800074_bsbanpackwhack`).
#[doc(alias = "func_80800074_bsbanpackwhack")]
pub fn whack_particles<W: PackWhackBounds>(world: &mut W, player: PlayerSlot, at: &Vec3) {
    let yaw = world.player(player).yaw.get();
    let emitter = whack_emitter(world, at, yaw);
    world.spawn_particles(emitter, 1);
}

/// The pack whack's exit hook (`bsbanpackwhack_entrypoint_0`).
#[doc(alias = "bsbanpackwhack_entrypoint_0")]
pub fn pack_whack_exit<W: PackWhackBounds>(world: &mut W, player: PlayerSlot) {
    world.player_mut(player).flags.clear(SWING_FLAG);
    world.set_backpack_state(player, BackpackState::EMPTY);
    world.show_pack(player, 1);
    world.reset_terminal_velocity(player);
    world.restore_hit_spheres(player);
}

/// The pack whack's enter hook (`bsbanpackwhack_entrypoint_1`).
#[doc(alias = "bsbanpackwhack_entrypoint_1")]
pub fn pack_whack_enter<W: PackWhackBounds>(world: &mut W, player: PlayerSlot) {
    let settings = world.animation_settings();
    world
        .player_mut(player)
        .animation
        .play_once_smooth(&settings, 0xAF, 1.7);
    world.set_modes(
        player,
        PlayerAnimUpdateMode::NORMAL,
        YawUpdateMode(1),
        TurnMode(3),
        PlayerPhysicsMode(6),
    );
    let mut speed = world.player(player).physics.target_speed();
    world.player_mut(player).scratch.floats[0] = speed;
    if world.is_stable(player) {
        speed *= 0.7;
        world.player_mut(player).scratch.floats[0] = speed;
    }
    let this = world.player_mut(player);
    let speed = this.scratch.floats[0];
    this.physics.set_target_speed(speed);
    let ideal = this.yaw.ideal();
    this.physics.set_target_yaw(ideal);
    this.physics.set_terminal_velocity(-100.0);
    this.flags.set(PECKED_FLAG);
    world.save_hit_spheres(player);
    world.player_mut(player).scratch.floats[1] = 0.0;
}

/// The pack whack's update hook (`bsbanpackwhack_entrypoint_2`): the speed's decay, the sounds, the particles,
/// the hit sphere and the backpack at the marks of the animation, in the original's order.
#[doc(alias = "bsbanpackwhack_entrypoint_2")]
pub fn pack_whack_update<W: PackWhackBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    let rate = if world.is_stable(player) { 0.08 } else { 0.04 };
    let this = world.player_mut(player);
    let step = max_f32(this.scratch.floats[0] * rate, 3.0);
    countdown_step(&mut this.scratch.floats[0], step);
    let speed = this.scratch.floats[0];
    this.physics.set_target_speed(speed);

    if world.player(player).animation.is_at(0.23) {
        world.play_voice(player, 0x587, 1.0);
    }
    if world.player(player).animation.is_at(0.25) {
        world.play_effect_with_volume(player, 0x3FF, 1.0, 22000);
    }
    if world.player(player).animation.is_at(0.5) {
        world.play_effect_with_volume(player, 0x3FF, 0.8, 22000);
    }
    if world.backpack_state(player) == BackpackState::OPEN {
        let time = world.player(player).animation.timer();
        if 0.23 < time && time < 0.695 {
            let anchor = world.backpack_anchor(player);
            whack_particles(world, player, &anchor);
        }
    }
    if world.player(player).scratch.floats[1] != 0.0 {
        world.player_mut(player).scratch.floats[1] = 0.0;
        world.set_hit_radius(player, WHACK_SPHERE, WHACK_RADIUS);
        world.set_backpack_anchor(player, WHACK_SPHERE);
        world.set_hit_bone(player, WHACK_SPHERE, WHACK_BONE);
    }
    if world.player(player).animation.is_at(0.1649) {
        world.player_mut(player).flags.set(SWING_FLAG);
        world.set_backpack_state(player, BackpackState::OPEN);
        world.show_pack(player, 0);
        world.player_mut(player).scratch.floats[1] = 1.0;
    }
    if world.player(player).animation.is_at(0.8247) {
        world.player_mut(player).flags.clear(SWING_FLAG);
        world.clear_hit_anchor(player, WHACK_SPHERE);
        world.set_backpack_state(player, BackpackState::EMPTY);
        world.show_pack(player, 1);
    }
    if world.player(player).animation.is_at(0.695) {
        world.reset_terminal_velocity(player);
    }
    if world.player(player).animation.is_stopped() {
        next = STAND_STATE;
    }
    if world.in_water(player) {
        next = WATER_STATE;
    }
    if world.button_pressed(player, ControllerButton::A) {
        next = world.jump_state(player);
    }
    world.set_state(player, next);
}

/// The pack whack's state table (`bsbanpackwhack_entrypoint_3`).
#[doc(alias = "bsbanpackwhack_entrypoint_3")]
#[must_use]
pub fn pack_whack_hook<W: PackWhackBounds>(script: StateScript) -> StateHook<W> {
    hook_of(
        script,
        pack_whack_exit::<W>,
        pack_whack_enter::<W>,
        pack_whack_update::<W>,
        <W as StateAnswers>::answer_interrupt,
    )
}

#[cfg(test)]
mod tests {
    use super::super::super::beak_barge::probe::{AttackProbe, SLOT};
    use super::*;
    use bt_render::animation::controller::PlaybackType;

    static TABLES: PackWhackTables = PackWhackTables {
        impact_script: [7; 30],
    };

    impl PackWhackTablesWorld for AttackProbe {
        fn pack_whack_tables(&self) -> &PackWhackTables {
            &TABLES
        }
    }

    impl PackWhackServices for AttackProbe {
        fn backpack_anchor(&mut self, _: PlayerSlot) -> Vec3 {
            self.log.push("backpack_anchor".to_string());
            Vec3::new(1.0, 2.0, 3.0)
        }
        fn slot_emitter(&mut self, slot: i32) -> EmitterId {
            self.log.push(format!("slot_emitter{:?}", (slot,)));
            EmitterId(4)
        }
        fn set_initial_rotation(&mut self, emitter: EmitterId, x: i16, y: i16, z: i16) {
            self.log
                .push(format!("set_initial_rotation{:?}", (emitter, x, y, z)));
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
                (emitter, point, scale, script.len())
            ));
            emitter
        }
        fn spawn_particles(&mut self, emitter: EmitterId, count: i32) {
            self.log
                .push(format!("spawn_particles{:?}", (emitter, count)));
        }
        fn show_pack(&mut self, _: PlayerSlot, shown: i32) {
            self.log.push(format!("show_pack{:?}", (shown,)));
        }
    }

    fn at(probe: &mut AttackProbe, mark: f32) {
        let controller = probe.me().animation.controller_mut();
        controller.set_timer(mark - 0.001);
        controller.set_animation_timer(mark + 0.001);
    }

    fn timer(probe: &mut AttackProbe, time: f32) {
        let controller = probe.me().animation.controller_mut();
        controller.set_timer(time);
        controller.set_animation_timer(time);
    }

    #[test]
    fn the_emitter_turns_by_the_truncated_yaw_and_runs_the_record() {
        let mut probe = AttackProbe::new();
        let at = Vec3::new(5.0, 6.0, 7.0);
        whack_emitter(&mut probe, &at, 123.9);
        assert_eq!(probe.log[0], "slot_emitter(10,)");
        assert_eq!(
            probe.log[1],
            "set_initial_rotation(EmitterId(4), 0, 123, 0)"
        );
        assert!(probe.log[2].starts_with("run_particle_script(EmitterId(4)"));
        assert!(probe.log[2].ends_with("1.0, 30)"));
    }

    #[test]
    #[should_panic]
    fn a_yaw_the_conversion_cannot_take_stops() {
        let mut probe = AttackProbe::new();
        whack_emitter(&mut probe, &Vec3::new(0.0, 0.0, 0.0), f32::NAN);
    }

    #[test]
    fn the_particles_spawn_one_at_the_players_yaw() {
        let mut probe = AttackProbe::new();
        probe.me().yaw.angle = 90.0;
        whack_particles(&mut probe, SLOT, &Vec3::new(0.0, 0.0, 0.0));
        assert!(probe.log[1].contains(", 90, 0)"));
        assert_eq!(
            probe.calls("spawn_particles"),
            ["spawn_particles(EmitterId(4), 1)"]
        );
    }

    #[test]
    fn the_exit_clears_the_swing_and_restores_the_spheres() {
        let mut probe = AttackProbe::new();
        probe.me().flags.set(SWING_FLAG);
        pack_whack_exit(&mut probe, SLOT);
        assert!(probe.me().flags.is_clear(SWING_FLAG));
        assert_eq!(probe.calls("set_backpack_state").len(), 1);
        assert_eq!(probe.calls("show_pack"), ["show_pack(1,)"]);
        assert_eq!(probe.calls("restore_hit_spheres").len(), 1);
    }

    #[test]
    fn the_enter_slows_the_swing_on_stable_ground_and_arms_the_flags() {
        for (stable, speed) in [(0, 100.0_f32), (1, 100.0_f32 * 0.7)] {
            let mut probe = AttackProbe::new();
            probe.set("is_stable", stable);
            probe.me().physics.set_target_speed(100.0);
            probe.me().scratch.floats[1] = 5.0;
            pack_whack_enter(&mut probe, SLOT);
            assert_eq!(probe.me().scratch.floats[0], speed);
            assert_eq!(probe.me().physics.target_speed(), speed);
            assert_eq!(probe.me().scratch.floats[1], 0.0);
            assert!(!probe.me().flags.is_clear(PECKED_FLAG));
            assert_eq!(probe.calls("save_hit_spheres").len(), 1);
        }
    }

    #[test]
    fn the_speed_counts_down_by_at_least_three() {
        let mut probe = AttackProbe::new();
        probe.me().scratch.floats[0] = 10.0;
        timer(&mut probe, 0.9);
        pack_whack_update(&mut probe, SLOT);
        assert_eq!(probe.me().scratch.floats[0], 7.0);
        assert_eq!(probe.me().physics.target_speed(), 7.0);
    }

    #[test]
    fn the_swing_sets_the_flag_and_the_sphere_follows_one_frame_later() {
        let mut probe = AttackProbe::new();
        at(&mut probe, 0.1649);
        pack_whack_update(&mut probe, SLOT);
        assert!(!probe.me().flags.is_clear(SWING_FLAG));
        assert_eq!(probe.me().scratch.floats[1], 1.0);
        assert_eq!(probe.calls("show_pack"), ["show_pack(0,)"]);
        timer(&mut probe, 0.5);
        probe.log.clear();
        pack_whack_update(&mut probe, SLOT);
        assert_eq!(probe.me().scratch.floats[1], 0.0);
        assert_eq!(probe.calls("set_hit_radius"), ["set_hit_radius(2, 50.0)"]);
        assert_eq!(
            probe.calls("set_backpack_anchor"),
            ["set_backpack_anchor(2,)"]
        );
        assert_eq!(probe.calls("set_hit_bone"), ["set_hit_bone(2, 4)"]);
    }

    #[test]
    fn the_particles_fly_only_with_the_open_pack_inside_the_window() {
        for (state, time, count) in [(2, 0.5, 1), (2, 0.2, 0), (2, 0.7, 0), (1, 0.5, 0)] {
            let mut probe = AttackProbe::new();
            probe.set("backpack_state", state);
            timer(&mut probe, time);
            pack_whack_update(&mut probe, SLOT);
            assert_eq!(probe.calls("spawn_particles").len(), count);
        }
    }

    #[test]
    fn the_water_state_is_asked_for_when_the_player_is_in_water() {
        let mut probe = AttackProbe::new();
        probe.set("in_water", 1);
        probe
            .me()
            .animation
            .controller_mut()
            .set_playback_type(PlaybackType::Once);
        pack_whack_update(&mut probe, SLOT);
        assert_eq!(
            probe.calls("set_state"),
            [format!("set_state{:?}", (WATER_STATE,))]
        );
    }

    #[test]
    fn the_hook_hands_out_the_four_functions_of_the_state() {
        type P = AttackProbe;
        let is = |script: StateScript, expected: StateHook<P>| {
            std::ptr::fn_addr_eq(pack_whack_hook::<P>(script), expected)
        };
        assert!(is(StateScript::Exit, pack_whack_exit::<P>));
        assert!(is(StateScript::Enter, pack_whack_enter::<P>));
        assert!(is(StateScript::Update, pack_whack_update::<P>));
        assert!(is(
            StateScript::Interrupt,
            <P as StateAnswers>::answer_interrupt
        ));
    }
}
