//! `actors::player::states::breegull_bash` (TU `bs/breegullbash.c`): the Breegull bash (state
//! 0x189), Banjo pulling Kazooie out of the backpack to slam her into the ground.
//!
//! Equivalence decisions:
//! - The animation marks are `f32` literals; the original passes their bit patterns through
//!   functions without a prototype, which the callee reads as the floats.
//! - Four originals are called without the player (`func_808001D4`'s backpack state test, the
//!   exit's `restore`): the player is still in the register, so they act on the player.
//! - The hit sphere 2's anchor is the backpack's point function ([`BashServices::backpack_point`]).
//! - The state table (`D_80800560_bsbreegullbash`) is the getter [`breegull_bash_hook`].

use super::beak_barge::BeakBargeBounds;
use super::kazooie::hook_of;
use crate::actors::player::appearance::backpack::BackpackState;
use crate::actors::player::states::answers::StateAnswers;
#[cfg(doc)]
use crate::actors::player::states::beak_barge::AttackServices;
use crate::actors::player::{
    PlayerAnimUpdateMode, PlayerFlagId, PlayerPhysicsMode, PlayerSlot, PlayerStateId, StateHook,
    StateScript, TurnMode, YawUpdateMode,
};
use bt_core::math::trig::normalize_degrees;
use bt_core::math::vec3::{Vec3, set_xz_direction_keep_y};

/// What the bash asks of other owners' code besides [`AttackServices`]: one method per callee.
pub trait BashServices {
    /// `_babackpack_entrypoint_5`. A point of the backpack's model (also the hit sphere's anchor).
    fn backpack_point(&mut self, player: PlayerSlot, point: i16) -> Vec3;
    /// `babackpack_get_state`. What hangs on the back.
    fn backpack_state(&mut self, player: PlayerSlot) -> BackpackState;
    /// `func_8009E4E0` with the backpack's point function: the hit sphere follows the backpack.
    fn set_backpack_anchor(&mut self, player: PlayerSlot, sphere: i32);
    /// `_babackpack_set_state`. Changes what hangs on the back.
    fn set_backpack_state(&mut self, player: PlayerSlot, state: BackpackState);
    /// `_badust_entrypoint_2`. One puff of dust.
    fn spawn_puff(
        &mut self,
        player: PlayerSlot,
        position: &Vec3,
        velocity: &Vec3,
        start_size: f32,
        end_size: f32,
        lifetime: f32,
    );
    /// `_bashake_entrypoint_0`. An impact shake of a strength and a duration.
    fn impact_shake(&mut self, player: PlayerSlot, strength: i32, duration: i32);
    /// `func_8009DFD4`. A sound on the effect source at a random pitch and volume.
    fn play_effect_random(
        &mut self,
        player: PlayerSlot,
        sound: i32,
        pitch_min: f32,
        pitch_max: f32,
        volume_min: i32,
        volume_max: i32,
    );
    /// `func_8009DB04`. A sound at the player.
    fn play_sound(&mut self, player: PlayerSlot, sound: i32, pitch: f32, volume: i32);
}

/// The bound of the Breegull bash's functions.
pub trait BreegullBashBounds: BeakBargeBounds + BashServices {}

impl<W> BreegullBashBounds for W where W: BeakBargeBounds + BashServices {}

/// The flag of the bash's hit (0x3E).
const HIT_FLAG: PlayerFlagId = PlayerFlagId(0x3E);
/// The hit sphere the bash uses.
const BASH_SPHERE: i32 = 2;
/// The state after the end (row 1), and the water's (0x4C).
const STAND_STATE: PlayerStateId = PlayerStateId(1);
const WATER_STATE: PlayerStateId = PlayerStateId(0x4C);

/// One puff of dust at the backpack, flying out along an angle (`func_80800000_bsbreegullbash`).
#[doc(alias = "func_80800000_bsbreegullbash")]
pub fn bash_dust_puff<W: BreegullBashBounds>(
    world: &mut W,
    player: PlayerSlot,
    angle: f32,
    speed: f32,
    vertical: f32,
) {
    let speed = speed * 0.51;
    let mut point = world.backpack_point(player, 2);
    point.y -= 20.0;
    let mut velocity = Vec3::new(0.0, 0.0, 0.0);
    set_xz_direction_keep_y(&mut velocity, angle, speed);
    velocity.y = vertical;
    world.spawn_puff(player, &point, &velocity, 0.1, 0.8, 0.7);
}

/// Two rings of six puffs, the second turned by 30 degrees (`func_808000A4_bsbreegullbash`).
#[doc(alias = "func_808000A4_bsbreegullbash")]
pub fn bash_dust_rings<W: BreegullBashBounds>(world: &mut W, player: PlayerSlot) {
    let mut angle = 0.0_f32;
    while angle < 359.0 {
        bash_dust_puff(world, player, angle, 730.0, 100.0);
        angle += 60.0;
    }
    let mut angle = 0.0_f32;
    while angle < 359.0 {
        bash_dust_puff(world, player, normalize_degrees(angle + 30.0), 430.0, 40.0);
        angle += 60.0;
    }
}

/// Puts Kazooie on the back (`func_808001B4_bsbreegullbash`).
#[doc(alias = "func_808001B4_bsbreegullbash")]
pub fn raise_backpack<W: BreegullBashBounds>(world: &mut W, player: PlayerSlot) {
    world.set_backpack_state(player, BackpackState::BREEGULL);
}

/// Takes her off the back again unless the pack is empty already: the state, the sphere's anchor
/// and its radius (`func_808001D4_bsbreegullbash`).
#[doc(alias = "func_808001D4_bsbreegullbash")]
pub fn lower_backpack<W: BreegullBashBounds>(world: &mut W, player: PlayerSlot) {
    if world.backpack_state(player) != BackpackState::EMPTY {
        world.set_backpack_state(player, BackpackState::EMPTY);
        world.clear_hit_anchor(player, BASH_SPHERE);
        world.set_hit_radius(player, BASH_SPHERE, 0.0);
    }
}

/// The bash's exit hook (`bsbreegullbash_entrypoint_0`).
#[doc(alias = "bsbreegullbash_entrypoint_0")]
pub fn breegull_bash_exit<W: BreegullBashBounds>(world: &mut W, player: PlayerSlot) {
    world.restore_hit_spheres(player);
    lower_backpack(world, player);
    world.player_mut(player).flags.clear(HIT_FLAG);
}

/// The bash's enter hook (`bsbreegullbash_entrypoint_1`).
#[doc(alias = "bsbreegullbash_entrypoint_1")]
pub fn breegull_bash_enter<W: BreegullBashBounds>(world: &mut W, player: PlayerSlot) {
    let settings = world.animation_settings();
    world
        .player_mut(player)
        .animation
        .play_once_smooth(&settings, 0x20, 1.75);
    world.set_modes(
        player,
        PlayerAnimUpdateMode::NORMAL,
        YawUpdateMode(1),
        TurnMode(3),
        PlayerPhysicsMode(6),
    );
    let this = world.player_mut(player);
    let ideal = this.yaw.ideal();
    this.physics.set_target_yaw(ideal);
    world.save_hit_spheres(player);
    world.clear_hit_anchor(player, BASH_SPHERE);
    world.set_hit_radius(player, BASH_SPHERE, 0.0);
    world.player_mut(player).physics.set_target_speed(0.0);
}

/// The bash's update hook (`bsbreegullbash_entrypoint_2`): the hit sphere, the sounds, the shake and
/// the dust at nine marks of the animation, in the original's order.
#[doc(alias = "bsbreegullbash_entrypoint_2")]
pub fn breegull_bash_update<W: BreegullBashBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    if world.player(player).animation.is_at(0.22)
        && world.backpack_state(player) == BackpackState::BREEGULL
    {
        world.player_mut(player).flags.set(HIT_FLAG);
        world.set_hit_radius(player, BASH_SPHERE, 60.0);
        world.set_backpack_anchor(player, BASH_SPHERE);
        world.set_hit_bone(player, BASH_SPHERE, 2);
    }
    if world.player(player).animation.is_at(0.1188) {
        raise_backpack(world, player);
    }
    if world.player(player).animation.is_at(0.21) {
        world.play_effect_random(player, 0x4595, 1.0, 1.1, 0x55F0, 0x55F0);
    }
    if world.player(player).animation.is_at(0.36) {
        world.play_sound(player, 0x416, 1.0, 0x55F0);
    }
    if world.player(player).animation.is_at(0.37) {
        world.play_effect_random(player, 0x4596, 1.0, 1.1, 0x7FFF, 0x7FFF);
    }
    if world.player(player).animation.is_at(0.6714) {
        world.play_voice_with_volume(player, 0x3EA, 1.0, 0x55F0);
    }
    if world.player(player).animation.is_at(0.335) {
        world.impact_shake(player, 3, 2);
        world.set_hit_radius(player, BASH_SPHERE, 180.0);
        bash_dust_rings(world, player);
    }
    if world.player(player).animation.is_at(0.38) {
        world.set_hit_radius(player, BASH_SPHERE, 0.0);
        world.player_mut(player).flags.clear(HIT_FLAG);
    }
    if world.player(player).animation.is_at(0.8911) {
        lower_backpack(world, player);
    }
    if world.player(player).animation.is_stopped() {
        next = STAND_STATE;
    }
    if world.in_water(player) {
        next = WATER_STATE;
    }
    world.set_state(player, next);
}

/// The bash's state table (`bsbreegullbash_entrypoint_3`).
#[doc(alias = "bsbreegullbash_entrypoint_3")]
#[must_use]
pub fn breegull_bash_hook<W: BreegullBashBounds>(script: StateScript) -> StateHook<W> {
    hook_of(
        script,
        breegull_bash_exit::<W>,
        breegull_bash_enter::<W>,
        breegull_bash_update::<W>,
        <W as StateAnswers>::answer_interrupt,
    )
}

#[cfg(test)]
mod tests {
    use super::super::beak_barge::probe::{AttackProbe, SLOT};
    use super::*;

    fn asked(state: PlayerStateId) -> Vec<String> {
        vec![format!("set_state{:?}", (state,))]
    }

    #[test]
    fn the_backpack_is_lowered_only_when_something_hangs_on_it() {
        let mut probe = AttackProbe::new();
        probe.set("backpack_state", i64::from(BackpackState::EMPTY.0));
        lower_backpack(&mut probe, SLOT);
        assert!(
            probe
                .log
                .iter()
                .all(|line| line.starts_with("backpack_state"))
        );
        for state in [BackpackState::BREEGULL, BackpackState(2)] {
            let mut probe = AttackProbe::new();
            probe.set("backpack_state", i64::from(state.0));
            lower_backpack(&mut probe, SLOT);
            assert_eq!(
                probe.calls("set_backpack_state"),
                [format!("set_backpack_state{:?}", (BackpackState::EMPTY,))]
            );
            assert_eq!(
                probe.calls("clear_hit_anchor"),
                [format!("clear_hit_anchor{:?}", (2,))]
            );
            assert_eq!(
                probe.calls("set_hit_radius"),
                [format!("set_hit_radius{:?}", (2, 0.0_f32))]
            );
        }
    }

    #[test]
    fn raising_the_backpack_puts_kazooie_on_the_back() {
        let mut probe = AttackProbe::new();
        raise_backpack(&mut probe, SLOT);
        assert_eq!(
            probe.calls("set_backpack_state"),
            [format!(
                "set_backpack_state{:?}",
                (BackpackState::BREEGULL,)
            )]
        );
    }

    #[test]
    fn the_exit_restores_the_spheres_lowers_the_pack_and_ends_the_hit() {
        let mut probe = AttackProbe::new();
        probe.me().flags.set(HIT_FLAG);
        probe.set("backpack_state", i64::from(BackpackState::BREEGULL.0));
        breegull_bash_exit(&mut probe, SLOT);
        assert_eq!(probe.log[0], "restore_hit_spheres");
        assert!(probe.me().flags.is_clear(HIT_FLAG));
        assert_eq!(probe.calls("set_backpack_state").len(), 1);
    }

    #[test]
    fn the_enter_hook_stops_the_walk_and_closes_the_sphere() {
        let mut probe = AttackProbe::new();
        probe.me().physics.set_target_speed(300.0);
        breegull_bash_enter(&mut probe, SLOT);
        assert_eq!(probe.me().physics.target_speed(), 0.0);
        assert_eq!(
            probe.calls("set_hit_radius"),
            [format!("set_hit_radius{:?}", (2, 0.0_f32))]
        );
        assert_eq!(probe.calls("save_hit_spheres").len(), 1);
    }

    #[test]
    fn the_water_wins_over_the_stand() {
        let mut probe = AttackProbe::new();
        probe
            .me()
            .animation
            .controller_mut()
            .set_playback_type(bt_render::animation::controller::PlaybackType::Once);
        breegull_bash_update(&mut probe, SLOT);
        assert_eq!(probe.calls("set_state").len(), 1);
        let mut probe = AttackProbe::new();
        probe.set("in_water", 1);
        breegull_bash_update(&mut probe, SLOT);
        assert_eq!(
            probe.calls("set_state"),
            asked(WATER_STATE)
                .iter()
                .map(String::as_str)
                .collect::<Vec<_>>()
        );
    }

    #[test]
    fn the_hook_hands_out_the_four_functions_of_the_state() {
        type P = AttackProbe;
        let is = |script: StateScript, expected: StateHook<P>| {
            std::ptr::fn_addr_eq(breegull_bash_hook::<P>(script), expected)
        };
        assert!(is(StateScript::Exit, breegull_bash_exit::<P>));
        assert!(is(StateScript::Enter, breegull_bash_enter::<P>));
        assert!(is(StateScript::Update, breegull_bash_update::<P>));
        assert!(is(
            StateScript::Interrupt,
            <P as StateAnswers>::answer_interrupt
        ));
    }
}
