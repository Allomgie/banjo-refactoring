//! The player's shadow (`core2/1E7F6A0.c`, the nine functions of the mapping; plan
//! `4c/g5/effect_actors.md`, F1 to F6).
//!
//! The shadow is an actor that follows its owner's position and floor and draws a blob or the
//! projected shadows when the owner may cast one. The model spawns and despawns it and sets its
//! owner, scale and switch by the marker.
//!
//! - **\[E\]** The shadow's fields are the flag bits and words of its actor record (+0x24 the
//!   floor, +0x58 the scale, +0x64 bit 20 `blob`, +0x65 bit 0 `enabled`, +0x74 bit 29 `blocked`,
//!   bit 30 `owner_drawn`, +0x76 the owner's nine high bits). The port keeps them as the typed view
//!   [`ShadowFields`] behind [`ShadowView`] (how the world stores it is the framework's, as the egg's
//!   [`KindStates`](crate::actors::player::abilities::eggs::common::KindStates)); the view's
//!   `position` is the record's position.
//! - **\[E\]** What the group asks of others is the narrow trait [`ShadowServices`] (D-4b-5): one
//!   method per original callee, each naming the original and the owner of the item the world
//!   forwards it to. The plan's `ShadowBounds` stand-in is [`ShadowBounds`].
//! - **\[A\]** The blob and the projected shadows (`func_800A5DB0`, `func_800A6B24`) are not ported
//!   (they append the model's commands to the list: `bt_render::effects::shadow`, Deferred); the
//!   service takes the frame's list. In the original the callees take only the shadow (the list
//!   register is not set before the call), so the oracle compares the shadow's reference.
//! - **\[D\]** `func_800A7088` is declared `int` and has no `return`; `func_800A70B0` is declared
//!   without parameters and its caller's marker in `a0` reaches the deletion: the port takes the
//!   marker. `func_800A7108` has no `return` either. The switch takes the argument's low bit.

use crate::actors::framework::array::ActorIndex;
use crate::actors::framework::draw::DrawHook;
use crate::actors::framework::kind::{ActorId, ActorInfo};
use crate::actors::framework::markers::MarkerId;
use crate::actors::framework::world::ActorWorld;
use crate::actors::player::{PlayerSlot, TransformationId};
use crate::session::SessionWorld;
use crate::world::manager::MapId;
use crate::world::scene::DrawLayer;
use bt_core::math::vec3::Vec3;
use bt_render::gfx::display_list::DisplayList;

/// T2. The maps without a projected shadow (`D_8011A2E0`, ended by -1: ROM content).
#[derive(Clone, Debug, Default)]
pub struct ShadowTables {
    pub blob_only_maps: Vec<i16>,
}

/// T1. The fields of a shadow actor (flag bits and words of its record, \[O1, O3\]).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ShadowFields {
    /// Where the shadow is (+0x04): the owner's position.
    pub position: Vec3,
    /// The owner's floor height (+0x24).
    pub floor_height: f32,
    /// The scale (+0x58; one after the first update).
    pub scale: f32,
    /// Draw the blob, not the projected shadows (+0x64 bit 20).
    pub blob: bool,
    /// The switch the model sets (+0x65 bit 0).
    pub enabled: bool,
    /// The owner's model was drawn this frame (+0x74 bit 30).
    pub owner_drawn: bool,
    /// The map or the mode allows no projected shadow (+0x74 bit 29).
    pub blocked: bool,
    /// The owner's slot (+0x76, the nine high bits).
    pub owner: u16,
}

impl ShadowFields {
    /// The owner as a slot.
    pub fn owner_slot(&self) -> PlayerSlot {
        PlayerSlot(i32::from(self.owner))
    }
}

/// The world's typed view of a shadow actor's fields and the shadow's table; how the world
/// stores them is the framework's.
pub trait ShadowView {
    /// The shadow actor's fields.
    fn shadow_fields(&self, actor: ActorIndex) -> &ShadowFields;
    /// The shadow actor's fields, to change.
    fn shadow_fields_mut(&mut self, actor: ActorIndex) -> &mut ShadowFields;
    /// The maps without a projected shadow (S2, [`ShadowTables`]).
    fn shadow_tables(&self) -> &ShadowTables;
}

/// What the shadow asks of the rest of the game, one method per original callee (R-lower, form 2;
/// step `effect_actors`, D-4b-5). The methods by slot are group 1's interface (`PlayerWorld`,
/// `PartyWorld` and the player's blocks); the others are named with their owner.
pub trait ShadowServices {
    /// `func_800F6438` != 0 (`PlayerWorld::is_present`). Whether the slot holds a player in play.
    fn owner_is_present(&mut self, owner: PlayerSlot) -> bool;
    /// `func_800F6640` != 0 (`PlayerWorld::is_drawn`). Whether the owner's model is shown.
    fn owner_is_drawn(&mut self, owner: PlayerSlot) -> bool;
    /// `func_800F6E80` != 0 (`PlayerWorld::common_byte_3c_of`). The common state's byte +0x3C.
    fn owner_byte_3c(&mut self, owner: PlayerSlot) -> bool;
    /// `func_800F55FC`. The floor's surface flags under the owner (the player's collision block).
    fn owner_floor_flags(&mut self, owner: PlayerSlot) -> u32;
    /// `func_800F65D0` != 0 (`PartyWorld::is_controlled`). Whether the owner is the main player.
    fn owner_is_controlled(&mut self, owner: PlayerSlot) -> bool;
    /// `func_800F8B88` (`PartyWorld::party_mode`). The party's mode, the byte as it is.
    fn party_mode(&mut self) -> u8;
    /// `func_800F5410` (`PlayerWorld::transformation_of`). The owner's transformation.
    fn owner_transformation(&mut self, owner: PlayerSlot) -> TransformationId;
    /// `_plsu_entrypoint_1` (`PartyWorld::slot_of_transformation`). The first slot with the
    /// transformation, `NONE` (-1) for none.
    fn slot_of_transformation(&mut self, transformation: TransformationId) -> PlayerSlot;
    /// `func_800F5A00` (`PlayerWorld::player_position_of`). Where the owner is.
    fn owner_position(&mut self, owner: PlayerSlot) -> Vec3;
    /// `func_800F5628` (the player's collision block). The owner's floor height.
    fn owner_floor_height(&mut self, owner: PlayerSlot) -> f32;
    /// `func_800F8874` (`PlayerModel::drawn`). Whether the owner's model was drawn this frame.
    fn owner_model_drawn(&mut self, owner: PlayerSlot) -> bool;
    /// `func_800F7364` (`api::queries::clear_model_word_84`). The owner forgets its shadow.
    fn forget_shadow(&mut self, owner: PlayerSlot);
    /// `func_8010A800` (`markers::set_draw_layer`). Puts the actor into a draw layer.
    fn set_draw_layer(&mut self, actor: ActorIndex, layer: DrawLayer);
    /// `func_800EA05C` (`world::manager`). The current map.
    fn current_map(&mut self) -> MapId;
    /// `func_800BCC84` (`bt_render::effects::mirror`). Whether the mirror is set up.
    fn mirror_is_set_up(&mut self) -> bool;
    /// `func_800A946C` (`subsystems::camera`). The number of panes.
    fn pane_count(&mut self) -> i32;
    /// `func_800A5DB0`, deferred (`bt_render::effects::shadow`). Draws the shadow's blob.
    fn draw_blob_shadow(&mut self, shadow: ActorIndex, list: &mut DisplayList);
    /// `func_800A6B24`, deferred (`bt_render::effects::shadow`). Draws the projected shadows.
    fn draw_projected_shadows(&mut self, shadow: ActorIndex, list: &mut DisplayList);
}

/// What the shadow functions need of the world (plan §4, the stand-in `ShadowBounds`).
pub trait ShadowBounds: ActorWorld + ShadowView + ShadowServices + SessionWorld {}

impl<W> ShadowBounds for W where W: ActorWorld + ShadowView + ShadowServices + SessionWorld {}

/// The layer the shadow is drawn in.
const SHADOW_LAYER: DrawLayer = DrawLayer(5);

/// The type of transformation (`func_800F5410` answers it) that draws a shadow in a split party.
const KAZOOIE: TransformationId = TransformationId::KAZOOIE;

/// The transformation `_plsu_entrypoint_1` is asked for.
const SHADOW_PARTNER: TransformationId = TransformationId(0x11);

/// Draws the shadow (`func_800A6DAC`; the kind's draw hook): when the owner is present, shown, has
/// its byte, stands on a floor without the top flag, and is the main player or the shadow is
/// switched on by the owner's drawn model in a party of fewer than two (or the Kazooie of a
/// pair), it takes the owner's position and floor and draws the blob or the projected shadows.
#[doc(alias = "func_800A6DAC")]
pub fn draw_shadow<W: ShadowBounds>(world: &mut W, shadow: ActorIndex, list: &mut DisplayList) {
    let owner = world.shadow_fields(shadow).owner_slot();
    if !(world.owner_is_present(owner)
        && world.owner_is_drawn(owner)
        && world.owner_byte_3c(owner)
        && world.owner_floor_flags(owner) & 0x8000_0000 == 0
        && (world.owner_is_controlled(owner)
            || (world.shadow_fields(shadow).owner_drawn
                && (world.party_mode() < 2
                    || (world.owner_transformation(owner) == KAZOOIE
                        && world.slot_of_transformation(SHADOW_PARTNER) != PlayerSlot::NONE)))))
    {
        return;
    }
    let position = world.owner_position(owner);
    let floor_height = world.owner_floor_height(owner);
    let fields = world.shadow_fields_mut(shadow);
    fields.position = position;
    fields.floor_height = floor_height;
    if fields.blob {
        world.draw_blob_shadow(shadow, list);
    } else {
        world.draw_projected_shadows(shadow, list);
    }
}

/// The shadow's first update (`func_800A6EF4`): draw layer 5, scale one, and blocked on the maps
/// of [`ShadowTables::blob_only_maps`] (the list ends at -1 \[O14\]), in a special sequence that is
/// not the one the demo starts (2), with the mirror, in multiplayer and with two panes or more.
#[doc(alias = "func_800A6EF4")]
pub fn init_shadow<W: ShadowBounds>(world: &mut W, shadow: ActorIndex) {
    let map = world.current_map();
    world.set_draw_layer(shadow, SHADOW_LAYER);
    let in_list = world
        .shadow_tables()
        .blob_only_maps
        .iter()
        .take_while(|&&entry| entry != -1)
        .any(|&entry| u16::try_from(entry).is_ok_and(|entry| entry == map.0));
    let fields = world.shadow_fields_mut(shadow);
    fields.blocked = false;
    fields.scale = 1.0;
    if in_list {
        fields.blocked = true;
    }
    if (world.in_special_sequence() && world.special_sequence() != 2)
        || world.mirror_is_set_up()
        || world.in_multiplayer()
        || world.pane_count() >= 2
    {
        world.shadow_fields_mut(shadow).blocked = true;
    }
}

/// The shadow's update (`func_800A6FF0`): takes the owner's position and floor; the blob is the
/// blocked flag, and the owner's drawn flag is the owner's model's.
#[doc(alias = "func_800A6FF0")]
pub fn update_shadow<W: ShadowBounds>(world: &mut W, shadow: ActorIndex) {
    let owner = world.shadow_fields(shadow).owner_slot();
    let position = world.owner_position(owner);
    let floor_height = world.owner_floor_height(owner);
    let blocked = world.shadow_fields(shadow).blocked;
    let drawn = world.owner_model_drawn(owner);
    let fields = world.shadow_fields_mut(shadow);
    fields.position = position;
    fields.floor_height = floor_height;
    fields.blob = blocked;
    fields.owner_drawn = drawn;
}

/// The shadow's removal (`func_800A7088`): its owner forgets it.
#[doc(alias = "func_800A7088")]
pub fn remove_shadow<W: ShadowBounds>(world: &mut W, shadow: ActorIndex) {
    let owner = world.shadow_fields(shadow).owner_slot();
    world.forget_shadow(owner);
}

/// Marks the shadow of a marker for deletion (`func_800A70B0`; \[D\]: the original is declared
/// without a parameter and its caller's marker reaches the deletion in `a0`).
#[doc(alias = "func_800A70B0")]
pub fn despawn_shadow<W: ShadowBounds>(world: &mut W, marker: MarkerId) {
    world.framework_mut().mark_marker_for_deletion(marker);
}

/// Sets the owner of the shadow of a marker (`func_800A70D0`; the halfword keeps the argument's
/// nine low bits \[O3\]).
#[doc(alias = "func_800A70D0")]
pub fn set_shadow_owner<W: ShadowBounds>(world: &mut W, marker: MarkerId, owner: i32) {
    let shadow = world.actors().of_marker(world.markers(), marker);
    world.shadow_fields_mut(shadow).owner = (owner & 0x1FF) as u16;
}

/// Sets the scale of the shadow of a marker (`func_800A7108`; no `return` in the original).
#[doc(alias = "func_800A7108")]
pub fn set_shadow_scale<W: ShadowBounds>(world: &mut W, marker: MarkerId, scale: f32) {
    let shadow = world.actors().of_marker(world.markers(), marker);
    world.shadow_fields_mut(shadow).scale = scale;
}

/// Switches the shadow of a marker on or off (`func_800A7130`; the switch takes the argument's low
/// bit \[O1\]).
#[doc(alias = "func_800A7130")]
pub fn set_shadow_enabled<W: ShadowBounds>(world: &mut W, marker: MarkerId, enabled: i32) {
    let shadow = world.actors().of_marker(world.markers(), marker);
    world.shadow_fields_mut(shadow).enabled = enabled & 1 != 0;
}

/// The shadow's descriptor (`func_800A7168`, `D_8011A3A0`): its hooks. The descriptor's data (id,
/// flags) is initialised data of the build (`bt_game`'s registration, as the shadow kind's).
#[doc(alias = "func_800A7168")]
pub fn shadow_info<W: ShadowBounds>() -> ActorInfo<W> {
    let draw: DrawHook<W> = draw_shadow::<W>;
    ActorInfo {
        marker_kind: 0x32,
        actor_id: ActorId(0x215),
        model: ActorInfo::<W>::NO_MODEL,
        initial_state: 1,
        update: Some(update_shadow::<W>),
        draw: Some(draw),
        first_update: Some(init_shadow::<W>),
        on_remove: Some(remove_shadow::<W>),
        ..ActorInfo::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn owner_is_the_slot() {
        let fields = ShadowFields {
            owner: 3,
            ..ShadowFields::default()
        };
        assert_eq!(fields.owner_slot(), PlayerSlot(3));
    }

    #[test]
    fn default_shadow_is_off() {
        let fields = ShadowFields::default();
        assert!(!fields.blob && !fields.enabled && !fields.blocked && !fields.owner_drawn);
        assert!(ShadowTables::default().blob_only_maps.is_empty());
    }
}
