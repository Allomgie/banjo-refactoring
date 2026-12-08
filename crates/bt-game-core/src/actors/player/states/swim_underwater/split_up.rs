//! The underwater split-up (`bsbswim_entrypoint_12`): the partner leaves as the talon torpedo,
//! the wait takes over.

use super::*;
use scratch::{partner_launched, set_partner_launched};

const SPLIT_ANIMATION: i32 = 0x131;
/// The drowning's interrupt code.
const DROWNING: InterruptId = InterruptId(0x11);
/// The split-up's bubble script (`D_80801F20_bsbswim`, 88 bytes of ROM content: the world names
/// the place).
#[doc(alias = "D_80801F20_bsbswim")]
pub const SPLIT_UP_BUBBLES: ParticleScriptRef = ParticleScriptRef(0);

/// The split-up's interrupt hook (`func_808018EC_bsbswim`): drowning gets the default answer,
/// every other code the later one.
#[doc(alias = "func_808018EC_bsbswim")]
pub fn interrupt<W: DiveBounds>(world: &mut W, player: PlayerSlot) {
    if interrupt_is(world, player, DROWNING) {
        world.answer_interrupt(player);
    } else {
        world.answer_interrupt_later(player);
    }
}

/// The split-up's exit hook (`func_80801930_bsbswim`): the pair may rejoin when the partner was
/// launched, the session's end.
#[doc(alias = "func_80801930_bsbswim")]
pub fn exit<W: DiveBounds>(world: &mut W, player: PlayerSlot) {
    if partner_launched(&world.player(player).scratch) != 0 {
        world.set_duo_state(player, DuoState::CAN_REJOIN);
    }
    leave_dive_session(world, player);
}

/// The split-up's enter hook (`func_8080196C_bsbswim`): the session, the animation, the modes, no
/// velocity, the pitch and the roll level, the partner not launched.
#[doc(alias = "func_8080196C_bsbswim")]
pub fn enter<W: DiveBounds>(world: &mut W, player: PlayerSlot) {
    enter_dive_session(world, player);
    let settings = world.animation_settings();
    world
        .player_mut(player)
        .animation
        .play_once_smooth(&settings, SPLIT_ANIMATION, 1.5);
    set_swim_modes(world, player);
    let this = world.player_mut(player);
    this.physics.set_target_velocity(None);
    this.physics.set_velocity(None);
    this.pitch.set_ideal(0.0);
    this.roll.set_ideal(0.0);
    set_partner_launched(&mut this.scratch, 0);
}

/// The split-up's update hook (`func_808019E0_bsbswim`): at the animation's point the expression
/// back, the partner launched as the torpedo, the form changed, the bubbles with their script, the
/// sound, the wait's state.
#[doc(alias = "func_808019E0_bsbswim")]
pub fn update<W: DiveBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    if world.player(player).animation.is_at(0.21) {
        world.set_expression(player, 0);
        world.launch_torpedo_partner(player);
        world.set_transformation(player, 10);
        let this = world.player_mut(player);
        set_partner_launched(&mut this.scratch, 1);
        let mut point = this.position.get();
        point.y += 60.0;
        let emitter = world.air_bubbles_at(player, &point, 70.0);
        world.run_particle_script(emitter, &point, &point, 1.0, SPLIT_UP_BUBBLES);
        world.play_voice_with_volume(player, 0x4592, 1.0, 0x55F0);
        next = ids::DIVE_WAIT;
    }
    world.set_state(player, next);
}

/// The split-up's table (`D_80801F78_bsbswim`, `bsbswim_entrypoint_12`).
#[doc(alias = "bsbswim_entrypoint_12")]
#[must_use]
pub fn hook<W: DiveBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(script, exit::<W>, enter::<W>, update::<W>, interrupt::<W>)
}
