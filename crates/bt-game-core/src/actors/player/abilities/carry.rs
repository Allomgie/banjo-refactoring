//! The carried item (`Carry`).
//!
//! Declared by wave 4c's step K0-D; the plan `4c/g6/shoes.md` fills it in. Step K0-c ports
//! [`Carry::held`] (`bahold_entrypoint_5`); step K0-G ports [`place_carried`]
//! (`func_808000E0_bahold` with its tail `func_80800088_bahold`, merged: plan F22).

use crate::actors::framework::markers::MarkerId;
use crate::actors::framework::world::ActorWorld;
use crate::actors::player::api::main_player::main_player_rotation;
use crate::actors::player::appearance::AppearanceWorld;
use crate::actors::player::{OptionalComponent, Player, PlayerSlot, PlayersState};
use bt_core::math::trig::normalize_degrees;
use bt_render::animation::AnimationEvaluator;

/// U2 T2. +0x9C (0x10 bytes).
#[derive(Default)]
pub struct Carry {
    pub height: f32,
    pub yaw_offset: f32,
    pub held: Option<MarkerId>,
    pub kept: bool,
}

impl Carry {
    /// The marker of what the player carries; none when the word is 0.
    #[must_use]
    #[doc(alias = "bahold_entrypoint_5")]
    #[doc(alias = "func_800F56D8")]
    pub fn held(&self) -> Option<MarkerId> {
        self.held
    }

    /// Sets the carried item's offsets: the height it is lifted by and the yaw it is turned by
    /// (`bahold_entrypoint_7`; the original calls the second parameter `unk_4`).
    #[doc(alias = "bahold_entrypoint_7")]
    #[doc(alias = "func_800F822C")]
    pub fn set_offsets(&mut self, height: f32, yaw_offset: f32) {
        self.height = height;
        self.yaw_offset = yaw_offset;
    }
}

impl<W: AnimationEvaluator> Player<W> {
    /// Sets what the player carries (none for 0) and switches the carry's component on
    /// exactly while something is carried (`func_80800008_bahold`).
    #[doc(alias = "func_80800008_bahold")]
    pub fn set_carried(&mut self, held: Option<MarkerId>) {
        self.carry.held = held;
        self.switches
            .set(OptionalComponent::Carry, u32::from(held.is_some()));
    }
}

/// Puts what the player carries over the player's model: at the middle of the model's points, a
/// height higher, turned by the main player's yaw plus the carry's yaw offset (the original takes
/// the main player's rotation, not the carrier's); the carried actor moves only while its
/// hand-over bit (lifecycle bit 23) is set (`func_808000E0_bahold`; its tail `func_80800088_bahold`
/// is the move).
///
/// # Panics
///
/// "place_carried: the player carries nothing" for a carry with no marker (the original looks the
/// marker 0 up: glitch candidate, DEVIATIONS row), and as [`normalize_degrees`] for a yaw beyond
/// about 7.7e11 degrees.
#[doc(alias = "func_808000E0_bahold")]
#[doc(alias = "func_80800088_bahold")]
pub fn place_carried<W: PlayersState + ActorWorld + AppearanceWorld>(
    world: &mut W,
    player: PlayerSlot,
) {
    let mut rotation = main_player_rotation(world);
    let mut position = world.model_mid_point(player);
    let carry = &world.player(player).carry;
    let (height, yaw_offset, held) = (carry.height, carry.yaw_offset, carry.held);
    rotation.y = normalize_degrees(rotation.y + yaw_offset);
    position.y += height;
    let held = held.expect("place_carried: the player carries nothing");
    let framework = world.framework_mut();
    let index = framework.actors.of_marker(&framework.markers, held);
    let actor = framework.actors.get_mut(index);
    if actor.lifecycle.hand_over_pending() {
        actor.position = position;
        actor.rotation.y = rotation.y;
    }
}

/// The lifecycle's init (`bahold_entrypoint_1`): nothing is carried, the item is not kept and the
/// offsets are 0.
#[doc(alias = "bahold_entrypoint_1")]
pub fn init_carry<W: PlayersState>(world: &mut W, player: PlayerSlot) {
    let player = world.player_mut(player);
    player.set_carried(None);
    player.carry.kept = false;
    player.carry.set_offsets(0.0, 0.0);
}

/// The lifecycle's free (`bahold_entrypoint_2`): the original's body is empty, the step is kept.
#[doc(alias = "bahold_entrypoint_2")]
pub fn free_carry<W: PlayersState>(_world: &mut W, _player: PlayerSlot) {}

/// The lifecycle's update (`bahold_entrypoint_3`): a carried item that was not kept since the
/// last update is let go of; a kept one is put where it is carried and the keeping ends.
///
/// # Panics
/// As [`place_carried`] for a marker without an actor.
#[doc(alias = "bahold_entrypoint_3")]
pub fn update_carry<W: PlayersState + ActorWorld + AppearanceWorld>(
    world: &mut W,
    player: PlayerSlot,
) {
    if world.player(player).carry.held.is_none() {
        return;
    }
    if !world.player(player).carry.kept {
        world.player_mut(player).set_carried(None);
        return;
    }
    place_carried(world, player);
    world.player_mut(player).carry.kept = false;
}

/// Lets go of what the player carries (`bahold_entrypoint_4`).
#[doc(alias = "bahold_entrypoint_4")]
pub fn release_held<W: PlayersState>(world: &mut W, player: PlayerSlot) {
    world.player_mut(player).set_carried(None);
}

/// Takes an actor in the player's hands: it is put where it is carried at once, and kept there
/// for the frame's update (`bahold_entrypoint_6`; the original takes the marker in the register
/// of its second argument, which its prototype does not declare).
///
/// # Panics
/// As [`place_carried`] for a marker without an actor.
#[doc(alias = "bahold_entrypoint_6")]
pub fn hold<W: PlayersState + ActorWorld + AppearanceWorld>(
    world: &mut W,
    player: PlayerSlot,
    held: MarkerId,
) {
    world.player_mut(player).set_carried(Some(held));
    place_carried(world, player);
    world.player_mut(player).carry.kept = true;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_held_marker_is_handed_out() {
        let mut carry = Carry {
            height: 0.0,
            yaw_offset: 0.0,
            held: None,
            kept: false,
        };
        assert_eq!(carry.held(), None);
        carry.held = Some(MarkerId(9));
        assert_eq!(carry.held(), Some(MarkerId(9)));
    }
}
