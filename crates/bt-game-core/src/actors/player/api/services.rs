//! The services the by-slot items of the rest call in other modules (wave 4c's rest of
//! `g1/api_by_slot`).
//!
//! One narrow trait: each method is a call the original makes into a leaf that another unit owns
//! (the push family of 4b-2, the abilities' hand-over, the camera, the model, the duo) or into an
//! overlay of a later layer. The concrete world implements it by calling that unit's item (the
//! method's doc names the original's function); the oracle's adapter stubs the calls and logs
//! them, which is how the arguments the by-slot item builds are compared.

use crate::actors::framework::flags::ActorIds;
use crate::actors::framework::markers::MarkerId;
use crate::actors::framework::markers::MarkerPacked;
use crate::actors::player::AbilityId;
use crate::actors::player::DuoState;
use crate::actors::player::PlayerSlot;
use crate::actors::player::TransformationId;
use crate::subsystems::camera::FirstPersonState;
use bt_core::math::vec3::Vec3;

/// The calls of the by-slot items into other units.
pub trait BySlotServices {
    /// `_badata_entrypoint_14` (4d's overlay `badata`): the byte of the walk table
    /// (`D_80801640`) for the player's form profile; 0 where the form does not walk on the ground.
    fn form_walks_on_ground(&mut self, player: PlayerSlot) -> i32;
    /// `func_800A3048`. The player's size factor.
    fn size_factor(&mut self, player: PlayerSlot) -> f32;
    /// `func_8009F678`. Pushes the player out of the box between `min` and `max`; whether it pushed.
    fn push_out_of_box_at(
        &mut self,
        player: PlayerSlot,
        min: &Vec3,
        max: &Vec3,
        speed: f32,
    ) -> bool;
    /// `func_8009F440`. Pushes the player out of a box turned by `rotation` about `position`; whether it pushed.
    fn push_out_of_turned_box_at(
        &mut self,
        player: PlayerSlot,
        position: &Vec3,
        rotation: &Vec3,
        min: &Vec3,
        max: &Vec3,
        speed: f32,
    ) -> bool;
    /// `func_8009F860`. Pushes the player out of a cylinder; whether it pushed.
    fn push_out_of_cylinder_at(
        &mut self,
        player: PlayerSlot,
        centre: &Vec3,
        top: f32,
        bottom: f32,
        radius: f32,
        speed: f32,
    ) -> bool;
    /// `func_8009FA20`. Pushes the player out of a sphere; whether it pushed.
    fn push_out_of_sphere_at(
        &mut self,
        player: PlayerSlot,
        centre: &Vec3,
        lift: f32,
        radius: f32,
        speed: f32,
    ) -> bool;
    /// `_bsbabykaz_entrypoint_14` (4d's overlay): whether the clockwork Kazooie fits at a point.
    fn clockwork_fits(&mut self, position: &Vec3) -> bool;
    /// `func_800A1718`. The player's health.
    fn health_of_player(&mut self, player: PlayerSlot) -> i32;
    /// `_ncba1p_entrypoint_10(func_800A4CA8(player))`. The first-person state of the player's
    /// camera.
    fn first_person_camera(&mut self, player: PlayerSlot) -> FirstPersonState;
    /// `_basnowball_entrypoint_4`. The snowball's scale.
    fn snowball_scale_of(&mut self, player: PlayerSlot) -> f32;
    /// `func_800A8264`. Whether a warp is asked for.
    fn warp_pending(&mut self) -> bool;
    /// `func_800F6478`, `func_800F424C`. Whether the actors may notice the player.
    fn noticeable(&mut self, player: PlayerSlot) -> bool;
    /// `func_80106790`. The ids word of the actor of a marker (its word +0x6C).
    fn actor_ids_of_marker(&mut self, marker: MarkerId) -> ActorIds;
    /// The packed words of a marker (+0x24: the kind, the rotation and the draw options).
    fn marker_packed(&mut self, marker: MarkerId) -> MarkerPacked;
    /// `func_8008F568`. The player hands the item to the receiver; whether it was taken.
    fn hand_item(&mut self, player: PlayerSlot, item: i32, receiver: MarkerId) -> bool;
    /// `func_800C7074`. Marks the ability learned and announces it.
    fn learn_ability_announced(&mut self, ability: AbilityId, learned: i32);
    /// `func_800A3410`. Gives the player the transformation.
    fn set_transformation_of(&mut self, player: PlayerSlot, transformation: TransformationId);
    /// `func_80092778`. Loads the model of the player's transformation.
    fn reload_model_of(&mut self, player: PlayerSlot);
    /// `func_800A4E74`. Puts the player's camera into the spline mode.
    fn enter_spline_mode_of(&mut self, player: PlayerSlot);
    /// `_baduo_entrypoint_7`. Sets the duo's state and runs its entry actions.
    fn set_duo_state_of(&mut self, player: PlayerSlot, state: DuoState);
}
