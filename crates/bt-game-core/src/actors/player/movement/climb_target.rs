//! The climb target (`ClimbTarget`).
//!
//! Declared by wave 4c's step K0-D; the plan `4c/g4/movement_ground.md` fills it in step by step.
//! Step K0-b (core, level 0) ported the six getters of the block (`func_80098590`, `func_800985B8`,
//! `func_80098610`, `func_8009861C`, `func_80098628`, `func_8009864C`); the plan's rest adds the
//! other two getters, the reset, the offer, the release (`func_80098538`, `func_80098634`,
//! `func_80098640`, `func_80098658`, `func_80098730`, `func_80098778`, `func_80098840`), the
//! frame's update (`func_800987CC`) and the search for a prop to step onto (`func_800985C4`).
//! `func_80098530` (the block's size) is dropped: the block is a value of the player (D-20).

use crate::actors::framework::props::node::NodePropRef;
use crate::actors::player::movement::MovementDataAccess;
use crate::actors::player::state_machine::StateMachineWorld;
use crate::actors::player::{AbilityId, InterruptId, PlayerSlot, PlayersState};
use crate::subsystems::progress::ProgressWorld;
use bt_core::math::scalar::max_f32;
use bt_core::math::vec3::Vec3;

/// T4. +0xE0.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ClimbTarget {
    pub bottom: Vec3,
    pub top: Vec3,
    pub radius: f32,
    pub released_bottom: Vec3,
    pub cooldown: f32,
    pub offered: bool,
    pub top_exit: u8,
    pub kind: ClimbKind,
    pub surface: u8,
    pub facing: f32,
}

/// T3. The prop kinds the climb search looks for (`D_80117EB0`, four words: a kind, then the list's
/// end and padding; ROM content, R-1.10).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ClimbPropList(pub [i32; 4]);

/// What the climb target's search for a prop to step onto asks of the world (D-4b-5: the owners'
/// traits are not on main; the world answers with the owners' functions).
pub trait PropSearchWorld {
    /// `_gccubesearch_entrypoint_6` (owner: 4d L7 `prop_search`, the nearest prop of the listed
    /// kinds near a point). The prop, if one is near.
    fn nearest_prop_with_ids_nearby(
        &mut self,
        kinds: &ClimbPropList,
        point: &Vec3,
    ) -> Option<NodePropRef>;
    /// `_gspropctrl_entrypoint_11` (owner: 4a `prop_control`, the point the prop moves a target
    /// at `point` to). The original writes it into the caller's vector.
    fn prop_exit_point(&mut self, prop: NodePropRef, point: &Vec3) -> Vec3;
}

/// T4's kind \[O2 newtype\].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ClimbKind(pub u8);
impl ClimbKind {
    pub const POLE: Self = Self(1);
    pub const WALL: Self = Self(2);
}

/// The interrupt that sends the player into the climb (`func_800987CC`).
const CLIMB_INTERRUPT: InterruptId = InterruptId(0xC);
/// How long (seconds) a released target is not offered again at the same bottom.
const RELEASE_COOLDOWN: f32 = 0.6;

impl ClimbTarget {
    /// Clears the target: the two points, the offer, the cooldown and the sound row (`func_80098538`;
    /// the released bottom, the radius, the exit, the kind and the facing stay).
    #[doc(alias = "func_80098538")]
    pub fn reset(&mut self) {
        self.bottom = Vec3::ZERO;
        self.top = Vec3::ZERO;
        self.offered = false;
        self.cooldown = 0.0;
        self.surface = 0;
    }

    /// Takes a target unless it is the one just released and the cooldown still runs (`func_80098658`;
    /// the exit and the sound row are stored as their low bytes).
    #[doc(alias = "func_80098658")]
    #[allow(clippy::neg_cmp_op_on_partial_ord)]
    pub fn offer_inner(
        &mut self,
        bottom: &Vec3,
        top: &Vec3,
        radius: f32,
        top_exit: i32,
        surface: i32,
    ) {
        // `!(cooldown > 0.0)`: a NaN cooldown counts as run out, as in the original.
        if !(self.cooldown > 0.0)
            || self.released_bottom.x != bottom.x
            || self.released_bottom.y != bottom.y
            || self.released_bottom.z != bottom.z
        {
            self.bottom = *bottom;
            self.top = *top;
            self.radius = radius;
            self.top_exit = top_exit as u8;
            self.surface = surface as u8;
            self.offered = true;
        }
    }

    /// Offers a pole (`func_80098730`): the kind is stored whether the offer was taken or not.
    #[doc(alias = "func_80098730")]
    #[doc(alias = "func_800F7F50")]
    pub fn offer(&mut self, bottom: &Vec3, top: &Vec3, radius: f32, top_exit: i32, surface: i32) {
        self.offer_inner(bottom, top, radius, top_exit, surface);
        self.kind = ClimbKind::POLE;
    }

    /// Offers a wall (`func_80098778`): the kind and the facing are stored whether the offer was
    /// taken or not.
    #[doc(alias = "func_80098778")]
    #[doc(alias = "func_800F7F00")]
    pub fn offer_with(
        &mut self,
        bottom: &Vec3,
        top: &Vec3,
        radius: f32,
        top_exit: i32,
        surface: i32,
        facing: f32,
    ) {
        self.offer_inner(bottom, top, radius, top_exit, surface);
        self.kind = ClimbKind::WALL;
        self.facing = facing;
    }

    /// Lets the target go: it is no longer offered, its bottom is the one not offered again for
    /// 0.6 seconds (`func_80098840`).
    #[doc(alias = "func_80098840")]
    pub fn release(&mut self) {
        self.offered = false;
        self.released_bottom = self.bottom;
        self.cooldown = RELEASE_COOLDOWN;
    }

    /// The sound row of the target's surface (`func_80098634`).
    #[doc(alias = "func_80098634")]
    pub fn surface(&self) -> u8 {
        self.surface
    }

    /// The byte the climb state tests for 2: how the climb ends at the top (`func_80098640`).
    #[doc(alias = "func_80098640")]
    pub fn top_exit(&self) -> u8 {
        self.top_exit
    }

    /// The bottom of the target (`func_80098590`).
    #[doc(alias = "func_80098590")]
    #[doc(alias = "func_800F5470")]
    pub fn bottom(&self) -> Vec3 {
        self.bottom
    }

    /// The height of the bottom (`func_800985B8`).
    #[doc(alias = "func_800985B8")]
    pub fn bottom_y(&self) -> f32 {
        self.bottom.y
    }

    /// The facing a wall target stores (`func_80098610`).
    #[doc(alias = "func_80098610")]
    pub fn facing(&self) -> f32 {
        self.facing
    }

    /// Whether it is a pole or a wall (`func_8009861C`).
    #[doc(alias = "func_8009861C")]
    pub fn kind(&self) -> ClimbKind {
        self.kind
    }

    /// The radius around the target's line (`func_80098628`).
    #[doc(alias = "func_80098628")]
    pub fn radius(&self) -> f32 {
        self.radius
    }

    /// The height of the top (`func_8009864C`).
    #[doc(alias = "func_8009864C")]
    pub fn top_y(&self) -> f32 {
        self.top.y
    }
}

/// Ticks the cooldown by the frame's time; a target that was offered sends the player the climb
/// interrupt when the climb ability is learned, and is no longer offered (`func_800987CC`).
#[doc(alias = "func_800987CC")]
pub fn update_climb_target<W: PlayersState + ProgressWorld + StateMachineWorld>(
    world: &mut W,
    player: PlayerSlot,
    delta: f32,
) {
    let target = &mut world.player_mut(player).climb_target;
    target.cooldown = max_f32(target.cooldown - delta, 0.0);
    if target.offered && world.ability_learned(AbilityId::CLIMB_TREES) {
        world.send_interrupt(player, CLIMB_INTERRUPT);
    }
    world.player_mut(player).climb_target.offered = false;
}

/// The point the player steps to when it climbs onto a prop near it, or `None` when no prop of the
/// listed kinds is near (`func_800985C4`; the original fills the caller's vector with the player's
/// position and, with a prop, replaces it by the prop's answer).
#[doc(alias = "func_800985C4")]
pub fn climb_exit_point<W: PlayersState + PropSearchWorld + MovementDataAccess>(
    world: &mut W,
    player: PlayerSlot,
) -> Option<Vec3> {
    let point = world.player(player).position.get();
    let kinds = world.movement_data().climb_props;
    let prop = world.nearest_prop_with_ids_nearby(&kinds, &point)?;
    Some(world.prop_exit_point(prop, &point))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn offer(target: &mut ClimbTarget, bottom: Vec3) {
        target.offer_inner(&bottom, &Vec3::new(0.0, 9.0, 0.0), 4.0, 0x102, 0x203);
    }

    #[test]
    fn a_released_bottom_is_not_offered_again_during_the_cooldown() {
        let mut target = ClimbTarget::default();
        let bottom = Vec3::new(1.0, 2.0, 3.0);
        offer(&mut target, bottom);
        assert!(target.offered);
        assert_eq!((target.top_exit, target.surface), (2, 3));
        target.release();
        assert_eq!(target.cooldown, 0.6);
        offer(&mut target, bottom);
        assert!(!target.offered);
        // One component differs: taken.
        offer(&mut target, Vec3::new(1.0, 2.0, 3.5));
        assert!(target.offered);
        // The cooldown is over: taken at the released bottom.
        target.offered = false;
        target.cooldown = 0.0;
        offer(&mut target, bottom);
        assert!(target.offered);
    }

    #[test]
    fn the_kind_is_stored_whether_the_offer_was_taken_or_not() {
        let mut target = ClimbTarget::default();
        let bottom = Vec3::ZERO;
        target.release();
        target.offer(&bottom, &bottom, 1.0, 0, 0);
        assert!(!target.offered);
        assert_eq!(target.kind, ClimbKind::POLE);
        target.offer_with(&bottom, &bottom, 1.0, 0, 0, 90.0);
        assert_eq!((target.kind, target.facing), (ClimbKind::WALL, 90.0));
    }

    #[test]
    fn reset_clears_the_offer_but_keeps_the_released_bottom() {
        let mut target = ClimbTarget::default();
        target.offer(
            &Vec3::new(1.0, 1.0, 1.0),
            &Vec3::new(2.0, 2.0, 2.0),
            1.0,
            1,
            1,
        );
        target.release();
        target.reset();
        assert_eq!((target.bottom, target.top), (Vec3::ZERO, Vec3::ZERO));
        assert_eq!(
            (target.offered, target.cooldown, target.surface),
            (false, 0.0, 0)
        );
        assert_eq!(target.released_bottom, Vec3::new(1.0, 1.0, 1.0));
    }
}
